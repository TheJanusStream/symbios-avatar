//! One axis for how fast a body is going, and everything that follows from it.
//!
//! The defect this axis exists to remove is a walk driven by a `pace` — a free
//! multiplier on the stride with no units and no relation to anything, which
//! everything downstream then inherits: the trunk lean scales with pace, the
//! crouch scales with the stride, the gait is chosen by hand, and the cadence
//! is whatever the caller advances the cycle by. A caller that pins the stride
//! and expresses speed by bending the cadence alone gets a sprinting avatar
//! taking the same length of step more often — which is not what a body does,
//! and leaves the trunk lean a constant because the lean is scaled by exactly
//! the ratio that never moves.
//!
//! What replaces it is one number with a physical meaning, and the rest derived:
//!
//! * **[`Speed`] is the Froude number** `v² / (g·L)`, the dimensionless speed
//!   from the gait literature. Dimensionless is the point: two bodies at the
//!   same Froude number are doing the same thing at their own scale, so a
//!   toddler and a giant get the same walk without either being special-cased,
//!   and a quadruped is covered by the same relation as a biped.
//! * **Walk or run is a threshold on it**, at `Fr ≈ 0.5`, which is where people
//!   spontaneously change over and where the inverted pendulum stops working:
//!   above it the centripetal demand of vaulting over a straight leg exceeds
//!   what gravity can supply.
//! * **Step length comes from Grieve's relation**, stated in the form that
//!   normalises per body — `step/L = 1.22 · (v/√(gL))^0.54` — so it is the
//!   *relative* step that is fitted and the metres fall out of the leg.
//! * **Cadence is then arithmetic**, not a second fit: a body covering a known
//!   distance per cycle at a known speed takes cycles per second at the rate
//!   that makes those agree.
//! * **A four-legged body moves in a [`Pattern`]** (#370) - a walk, a trot, a
//!   canter, a gallop, chosen on the same axis - with its cycle from
//!   Alexander's relation for quadrupeds rather than Grieve's for a biped, so
//!   its stance holds near a leg's length while the flight grows.
//!
//! Nothing here is tuned against how a body looks. Every constant is a
//! published figure or a consequence of one, and the two that are neither —
//! the duty at each end of a walk — are named and anchored rather than dialled.

use crate::det::DetMath;
use glam::Vec3;

use super::gait::{Gait, RUN_DUTY, Stride};
use super::winged::{self, ground::BirdGait};
use super::{Lead, Pattern, Way};
use crate::plan::FootKind;
use crate::rig::Rig;

/// Acceleration due to gravity, in metres per second squared.
///
/// Earth's. A body on another world would want this to be a parameter, and the
/// whole point of expressing speed as a Froude number is that changing it here
/// changes every relation below correctly and at once.
pub const GRAVITY: f32 = 9.81;

/// The Froude number at which a body stops walking and starts running.
///
/// **One half, and it is a prediction rather than a measurement.** Walking is
/// an inverted pendulum: the body vaults over a straight leg, which needs
/// centripetal acceleration `v²/L` pointing down at the hip, and gravity is all
/// there is to supply it. At `v² = gL` — Froude 1 — the foot would have to pull
/// the body down, and in practice people change over at about half that,
/// because the useful limit arrives before the impossible one. The literature
/// puts the preferred transition at `Fr` between 0.4 and 0.6 across a wide
/// range of leg lengths, which is the check that matters: it is the same number
/// for a child and an adult, and it would not be if it were a speed in metres.
pub const FROUDE_TRANSITION: f32 = 0.5;

/// The Froude number by which a run carries its full heel tuck.
///
/// The band from the transition to here is where a jog's character arrives —
/// the heel kicking up and back after toe-off ([`Stride::tuck`]). One and a
/// half sits a plain jog's speed on the default body; the consuming app's
/// default travel (4.0 m/s, Froude ≈ 1.8) lands past it, fully tucked.
const TUCK_FROUDE: f32 = 1.5;

/// Grieve's coefficient: relative step length at unit dimensionless speed.
pub const GRIEVE_ALPHA: f32 = 1.22;

/// Grieve's exponent, against `v/√(gL)` rather than against the Froude number
/// itself.
///
/// **Which of the two the exponent applies to is the whole difference between a
/// stride and a shuffle**, since `Fr` is the square of `v/√(gL)` and a 0.54
/// power of one is a 0.27 power of the other. Checked against the body rather
/// than taken on trust: at 1.4 m/s on a 0.9 m leg the form used here gives a
/// 0.73 m step, and an adult's step at a normal walking speed is about 0.72.
/// The other reading gives 0.49 m, which is nobody's walk.
pub const GRIEVE_BETA: f32 = 0.54;

/// Duty factor of a walk as slow as walking gets.
///
/// A body barely moving spends nearly all of the cycle on both feet. Anchored
/// at 0.65, which is about a 0.30 double-support share on two legs — the figure
/// the literature reports for a slow walk.
pub const WALK_DUTY_SLOW: f32 = 0.65;

/// Duty factor of a walk on the point of becoming a run.
///
/// 0.55, a 0.10 double-support share: the overlap has nearly closed, which is
/// what makes the change to a run available rather than violent.
pub const WALK_DUTY_FAST: f32 = 0.55;

/// Duty factor of a run at the top of the range this models.
///
/// 0.22 at `Fr = 4`, the sprint end of the literature's band. [`RUN_DUTY`] is
/// the other end, at the transition.
pub const SPRINT_DUTY: f32 = 0.22;

/// The Froude number [`SPRINT_DUTY`] is anchored at.
pub const FROUDE_SPRINT: f32 = 4.0;

/// A four-legged body's cycle, as a share of its hip height, at Froude one
/// (#370, #378).
///
/// Provenance: **the literature, and then the rig**. Alexander and Jayes (1983)
/// put mammals from rodents to rhinoceroses on one line: a stride of 2.3 hip
/// heights times the Froude number to the [`QUADRUPED_STRIDE_POWER`], the
/// number itself on that height too (`measure_of`). Its stance - the cycle
/// times the duty - then holds near a leg's length from a walk to a gallop
/// while the flight grows, which is how a quadruped goes faster.
///
/// **2.05 here, not 2.3** (#378). This rig's hip joint stands at 0.73 to 0.87 of
/// the withers where the dossier's horse has 0.65, and 2.3 on it swept a trot's
/// legs through 60 degrees against a dog's measured 40 to 48 (research-08 fact
/// 3), landing and leaving a long way from under the body. 2.05 gives a horse
/// the dossier's own check, 2.8 m at 1.4 Hz at 4 m/s. The sweep is high
/// confidence and the 2.3 is recalled, so the sweep won, by render too.
pub const QUADRUPED_STRIDE: f32 = 2.05;

/// The power of the Froude number a four-legged body's cycle grows with. See
/// [`QUADRUPED_STRIDE`].
pub const QUADRUPED_STRIDE_POWER: f32 = 0.3;

/// How fast a body is travelling, as a number that means the same thing on any
/// body.
///
/// Constructed from metres per second and a body, or directly from a Froude
/// number when the caller is already thinking dimensionlessly. Everything a
/// gait needs comes off it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speed {
    froude: f32,
    /// The order a four-legged body's feet land in at this speed (#370), or
    /// none for any other body - whose gait is its shape's, and whose
    /// arithmetic is a person's to the bit.
    pattern: Option<Pattern>,
    /// How a bird goes at this speed (#424) - a walk that turns into a
    /// grounded run, or a hop - or none for any other body.
    bird: Option<BirdGait>,
    /// Whose way of going the body has, which its gaits and their timing are
    /// then read from ([`super::manner`]), or none for any other body.
    way: Option<Way>,
}

impl Speed {
    /// Standing still.
    pub const STILL: Self = Self {
        froude: 0.0,
        pattern: None,
        bird: None,
        way: None,
    };

    /// From a ground speed in metres per second, on this body.
    ///
    /// Negative speeds are travel, not a different gait: the sign belongs to
    /// the stride's direction, and how fast a body is going is how fast it is
    /// going either way.
    #[must_use]
    pub fn new(rig: &Rig, metres_per_second: f32) -> Self {
        let leg = measure_of(rig);
        if leg <= f32::EPSILON {
            return Self::STILL;
        }
        let speed = metres_per_second.abs();
        let froude = speed * speed / (GRAVITY * leg);
        Self {
            froude,
            pattern: rig
                .stands_as_beast()
                .then(|| pattern_at(rig, froude, Lead::Right)),
            bird: winged::ground::bird_gait(rig, froude, None),
            way: rig.way,
        }
    }

    /// From the dimensionless number itself.
    ///
    /// It knows no body, so it carries no [`Pattern`]: everything that takes a
    /// four-legged body picks the one its Froude number does (#370), and
    /// [`Self::duty`], which takes none, is a person's.
    #[must_use]
    pub fn from_froude(froude: f32) -> Self {
        Self {
            froude: froude.max(0.0),
            pattern: None,
            bird: None,
            way: None,
        }
    }

    /// This speed with the pattern a body moving in `before` keeps at it
    /// (#370): see [`Pattern::held`]. A body that takes up a canter or a
    /// gallop from a walk, a trot or a standstill takes it on `lead`, and one
    /// already in one keeps its own. A speed with no pattern is unchanged.
    #[must_use]
    pub fn held(self, rig: &Rig, before: Option<Pattern>, lead: Lead) -> Self {
        let Some(now) = self.pattern else {
            return self;
        };
        Self {
            pattern: Some(match before {
                Some(before) if self.way.is_some() => self
                    .way
                    .map_or(before, |way| way.manner.held(self.froude, before, lead)),
                Some(before) if winged::bounds(rig) => {
                    Pattern::held_bounding(self.froude, before, lead)
                }
                Some(before) => Pattern::held(self.froude, before, rotary(rig), lead),
                None => now.on(lead),
            }),
            ..self
        }
    }

    /// This speed with the gait a bird going at `before` keeps at it (#424):
    /// a hop taken up is kept until the speed falls below four fifths of
    /// where it began. Any other body's speed is unchanged.
    #[must_use]
    pub(crate) fn hop_held(self, rig: &Rig, before: Option<Self>) -> Self {
        if self.bird.is_none() {
            return self;
        }
        Self {
            bird: winged::ground::bird_gait(
                rig,
                self.froude,
                before.and_then(|before| before.bird),
            ),
            ..self
        }
    }

    /// Whether a bird hops at this speed (#424).
    #[must_use]
    pub(crate) fn hops(self) -> bool {
        self.bird == Some(BirdGait::Hop)
    }

    /// Whether a bird hops at this speed on `rig`, once it has its gait - a
    /// speed made without a body, a standstill turned for a pivot, has none.
    #[must_use]
    pub(crate) fn hops_on(self, rig: &Rig) -> bool {
        self.resolved(rig).hops()
    }

    /// This speed on `rig`, in `pattern`.
    pub(crate) fn on(self, rig: &Rig, pattern: Pattern) -> Self {
        Self {
            pattern: Some(pattern),
            way: rig.way,
            ..self
        }
    }

    /// This speed in `pattern`, whatever the speed (#370): a gait asked for
    /// by name rather than by speed.
    #[must_use]
    pub fn in_pattern(self, pattern: Pattern) -> Self {
        Self {
            pattern: Some(pattern),
            ..self
        }
    }

    /// The order a four-legged body's feet land in at this speed, if it is
    /// one's (#370).
    #[must_use]
    pub fn pattern(self) -> Option<Pattern> {
        self.pattern
    }

    /// This speed on `rig`: a four-legged body's in the pattern its Froude
    /// number picks, if it was made without a body to pick one for -
    /// [`Self::from_froude`] knows none, and until it is handed one its
    /// [`Self::duty`] is a person's.
    fn resolved(self, rig: &Rig) -> Self {
        match self.pattern {
            None if rig.stands_as_beast() => Self {
                pattern: Some(pattern_at(rig, self.froude, Lead::Right)),
                way: rig.way,
                ..self
            },
            None if self.bird.is_none() => Self {
                bird: winged::ground::bird_gait(rig, self.froude, None),
                ..self
            },
            _ => self,
        }
    }

    /// The share of its cycle a contact spends down at this speed on `rig`:
    /// [`Self::duty`] once a body has its gait - a four-legged one its
    /// pattern (#415), which a speed made without one, a standstill turned
    /// for a pivot, lacks, and whose bare duty is then a person's. The duty
    /// its gait steps at.
    pub(crate) fn duty_on(self, rig: &Rig) -> f32 {
        self.resolved(rig).duty()
    }

    /// The order `rig`'s feet land in at this speed, once it has its gait: a
    /// four-legged body's pattern, which a speed made without one - a
    /// standstill turned for a pivot - is yet to be handed.
    pub(crate) fn pattern_on(self, rig: &Rig) -> Option<Pattern> {
        self.resolved(rig).pattern
    }

    /// This speed's pattern at another Froude number: a turn's working foot
    /// goes faster than the body without the body changing gait.
    pub(crate) fn at_froude(self, froude: f32) -> Self {
        Self {
            froude: froude.max(0.0),
            ..self
        }
    }

    /// The Froude number.
    #[must_use]
    pub fn froude(self) -> f32 {
        self.froude
    }

    /// What this is in metres per second, on this body.
    #[must_use]
    pub fn metres_per_second(self, rig: &Rig) -> f32 {
        (self.froude * GRAVITY * measure_of(rig)).sqrt()
    }

    /// Whether a body at this speed runs rather than walks.
    ///
    /// See [`FROUDE_TRANSITION`]. The threshold is on the dimensionless number
    /// and so is the same question for every body, which is the point of asking
    /// it here rather than against a speed in metres.
    ///
    /// A four-legged body runs once its feet have a moment all off the ground:
    /// a trot once its duty falls below a half, a canter and a gallop always
    /// (#370).
    #[must_use]
    pub fn is_running(self) -> bool {
        match self.pattern {
            Some(pattern) => pattern.flies() || self.duty() < 0.5,
            None if self.hops() => true,
            None => self.froude > FROUDE_TRANSITION,
        }
    }

    /// How long one step is on this body, in metres — one footfall to the next.
    ///
    /// Grieve's relation in its dimensionless form: the *relative* step length
    /// is what is fitted, and the metres come from the leg taking it. See
    /// [`GRIEVE_BETA`] for the reading of the exponent and the check on it.
    #[must_use]
    pub fn step_length(self, rig: &Rig) -> f32 {
        // A bird's from its stride, Alexander's (#424): see
        // `winged::ground::BIRD_STRIDE`.
        if let Some(bird) = self.resolved(rig).bird {
            return winged::ground::bird_step(rig, self.froude, bird == BirdGait::Hop);
        }
        let leg = leg_of(rig);
        if self.froude <= 0.0 || leg <= f32::EPSILON {
            return 0.0;
        }
        leg * GRIEVE_ALPHA * self.froude.sqrt().det_powf(GRIEVE_BETA)
    }

    /// What share of the cycle a contact spends on the ground at this speed.
    ///
    /// Falls with speed throughout, and **steps down at the transition**, which
    /// is not a discontinuity to be smoothed away: changing from a walk to a
    /// run is a change of mechanism, and the duty factor really does drop
    /// abruptly when it happens. Interpolated linearly between the anchors
    /// named on [`WALK_DUTY_SLOW`], [`WALK_DUTY_FAST`], [`RUN_DUTY`] and
    /// [`SPRINT_DUTY`] — the anchors are the literature and the straight lines
    /// between them are this crate's, said out loud rather than dialled in.
    #[must_use]
    pub fn duty(self) -> f32 {
        if self.froude <= 0.0 {
            return 1.0;
        }
        if let Some(pattern) = self.pattern {
            return match self.way {
                Some(way) => way.duty(pattern, self.froude),
                None => pattern.duty(self.froude),
            };
        }
        // A bird's walk runs on without a step, and its hop is a run's
        // (#424).
        match self.bird {
            Some(BirdGait::Walk) => return winged::ground::bird_duty(self.froude),
            Some(BirdGait::Hop) => return winged::ground::hop_duty(self.froude),
            None => {}
        }
        if !self.is_running() {
            let along = (self.froude / FROUDE_TRANSITION).clamp(0.0, 1.0);
            return WALK_DUTY_SLOW + (WALK_DUTY_FAST - WALK_DUTY_SLOW) * along;
        }
        let span = (FROUDE_SPRINT - FROUDE_TRANSITION).max(f32::EPSILON);
        let along = ((self.froude - FROUDE_TRANSITION) / span).clamp(0.0, 1.0);
        RUN_DUTY + (SPRINT_DUTY - RUN_DUTY) * along
    }

    /// The gait a body of this shape moves with at this speed.
    ///
    /// The pattern is the body's — a trot on four legs, a wave on anything
    /// else, both from [`Gait::natural`] — and the duty is this speed's. What
    /// the caller no longer does is choose between walking and running, which
    /// was never a preference: it is a threshold, and a body asked to walk
    /// above it either flails or slides.
    #[must_use]
    pub fn gait(self, rig: &Rig) -> Gait {
        if self.froude <= 0.0 {
            return Gait::standing(rig);
        }
        let this = self.resolved(rig);
        if let Some(pattern) = this.pattern {
            return Gait::pattern(rig, pattern, this.duty());
        }
        if this.hops() {
            return winged::ground::hop_gait(rig, this.duty());
        }
        Gait {
            duty: this.duty(),
            ..Gait::natural(rig)
        }
    }

    /// How far the body travels in one full cycle of that gait, in metres.
    ///
    /// One cycle is one step per **support transfer**, which is not the same as
    /// one per contact: a trot puts down diagonal pairs, so a four-legged body
    /// lands four feet in two events and covers two steps a cycle where a
    /// four-legged wave covers four. See [`Gait::footfalls`], which is where
    /// that is counted — taking the contact count instead gives a trotting body
    /// twice the cadence it needs.
    ///
    /// **A four-legged body's is Alexander's** (#370): [`QUADRUPED_STRIDE`] of
    /// its leg at Froude one, not a step per footfall - a gallop lands its four
    /// feet one at a time, and counting them would double its cycle.
    #[must_use]
    pub fn cycle_length(self, rig: &Rig) -> f32 {
        if let Some(pattern) = self.resolved(rig).pattern {
            if self.froude <= 0.0 {
                return 0.0;
            }
            if let Some(way) = rig.way {
                return measure_of(rig) * way.stride(self.froude);
            }
            let cycle =
                measure_of(rig) * QUADRUPED_STRIDE * self.froude.det_powf(QUADRUPED_STRIDE_POWER);
            // A bat's and a glider's bound is a longer leap (#424).
            return if winged::bounds(rig) && matches!(pattern, Pattern::Bound(_)) {
                cycle * winged::ground::BOUND_STRIDE
            } else {
                cycle
            };
        }
        self.step_length(rig) * self.gait(rig).footfalls() as f32
    }

    /// How many cycles of the gait pass per second at this speed.
    ///
    /// **Arithmetic, not a second fit.** A body covering [`Self::cycle_length`]
    /// per cycle at this many metres per second takes cycles per second at the
    /// only rate that makes those two agree — which is what stops the stride
    /// and the cadence from being able to disagree at all. Overlands used to
    /// hold the stride still and bend this alone; the result was a body taking
    /// a stroller's step at a sprinter's rate.
    #[must_use]
    pub fn cadence(self, rig: &Rig) -> f32 {
        let per_cycle = self.cycle_length(rig);
        if per_cycle <= f32::EPSILON {
            return 0.0;
        }
        self.metres_per_second(rig) / per_cycle
    }

    /// The stride a body of this shape takes at this speed.
    ///
    /// [`Stride::length`] is a contact's **excursion** — how far it travels
    /// backwards under the body across one stance — which is the body's travel
    /// per cycle times the share of the cycle the foot is down. That is the
    /// quantity [`super::gait::contact_offset`] slides the foot along, and
    /// stating it here from the speed is what ties it to the cadence.
    #[must_use]
    pub fn stride(self, rig: &Rig) -> Stride {
        let this = self.resolved(rig);
        let length = this.cycle_length(rig) * this.duty();
        Stride {
            direction: Vec3::Z,
            length,
            lift: length
                * if this.pattern.is_some() {
                    BEAST_LIFT_OF_STRIDE
                } else {
                    LIFT_OF_STRIDE
                },
            // A speed alone says nothing about a heading changing. `Turn`
            // is what fills this in, and it takes the speed as its argument
            // for exactly that reason.
            yaw: 0.0,
            // The heel tuck rises from nothing at the walk-run transition to
            // its whole self by a plain run's Froude — continuously, on the
            // same axis as everything else here, which is what keeps the run's
            // character from being a gait-label switch (#331). A person's
            // heel kicks up toward the glutes; a beast's feet do not, and a
            // tucked swing lifted a trotting dog's hind paw to its belly
            // (#370).
            tuck: if this.pattern.is_some() || this.hops() {
                0.0
            } else {
                ((self.froude - FROUDE_TRANSITION) / (TUCK_FROUDE - FROUDE_TRANSITION))
                    .clamp(0.0, 1.0)
            },
            split: 0.0,
        }
    }

    /// How fast a body taking this stride with this gait is going.
    ///
    /// **The inverse of [`Self::stride`], recovered rather than passed
    /// alongside it.** That is `super::gait::pace_of`'s argument applied to
    /// the whole speed axis: a caller that carries a speed *next to* a stride
    /// can tell one layer one thing and another layer something else, and the
    /// layers that want a speed here — the bank of a turn, an instrument's
    /// clock — must agree with the legs or they are describing a different
    /// body. Grieve's relation is invertible, so nothing has to be trusted.
    ///
    /// The gait is an argument because [`Self::stride`] took its duty and its
    /// footfall count from one, and a stride divided by a different gait's is
    /// not this stride's speed. Handing back the gait that produced the stride
    /// round-trips exactly - on four legs its [`Pattern`] too, read off the
    /// gait's footfalls.
    ///
    /// **The inversion amplifies.** Grieve's exponent is applied to the
    /// dimensionless speed rather than to the Froude number, so recovering the
    /// Froude number raises the relative step to the power `2/β`, about 3.7 —
    /// a one percent error in the stride is nearly four percent in the speed.
    /// That is fine for the quantities this feeds, which are all ratios that
    /// answer to speed gently, and it is the reason to invert *this* relation
    /// rather than re-fit a second one going the other way.
    #[must_use]
    pub fn of(rig: &Rig, gait: &Gait, stride: &Stride) -> Self {
        let leg = measure_of(rig);
        let duty = gait.duty.clamp(0.0, 1.0);
        let footfalls = gait.footfalls() as f32;
        if leg <= f32::EPSILON || duty <= f32::EPSILON {
            return Self::STILL;
        }
        // A bird's, by its feet - together a hop, apart a walk - and its
        // stride, Alexander's (#424).
        if winged::bird(rig).is_some() && gait.duty < 1.0 {
            let bird = if winged::ground::hops(gait) {
                BirdGait::Hop
            } else {
                BirdGait::Walk
            };
            return Self {
                froude: winged::ground::bird_froude(
                    rig,
                    stride.length / (duty * footfalls),
                    bird == BirdGait::Hop,
                ),
                pattern: None,
                bird: Some(bird),
                way: None,
            };
        }
        // A standing gait keeps every contact down for the whole cycle, so
        // there is no stance to divide by and no travel to recover — whatever
        // stride the caller is holding, a body that never lifts a foot is not
        // going anywhere (#230).
        if gait.duty >= 1.0 {
            return Self::STILL;
        }
        // A four-legged body's cycle is Alexander's (#370), inverted as
        // Grieve's is below.
        if rig.stands_as_beast() {
            let relative = stride.length / (duty * leg * QUADRUPED_STRIDE);
            if relative <= f32::EPSILON {
                return Self::STILL;
            }
            let found = Pattern::ALL
                .into_iter()
                .flat_map(|pattern| [pattern, pattern.on(Lead::Left)])
                .find(|&pattern| lands_as(&Gait::pattern(rig, pattern, duty), gait))
                // Two feet land alike in every pattern: which it is, its speed says.
                .filter(|_| !rig.strides());
            // A bat's and a glider's bound, its longer leap taken back off
            // (#424).
            let relative = match found {
                Some(Pattern::Bound(_)) if winged::bounds(rig) => {
                    relative / winged::ground::BOUND_STRIDE
                }
                _ => relative,
            };
            let froude = match rig.way {
                Some(way) => way.froude(stride.length / (duty * leg)),
                None => relative.det_powf(1.0 / QUADRUPED_STRIDE_POWER),
            };
            // The pattern whose footfalls these are, so a canter held below
            // its band or led on the left hands back what produced it; a gait
            // no pattern draws reads as the one its Froude number picks.
            let pattern = found.unwrap_or_else(|| pattern_at(rig, froude, Lead::Right));
            return Self {
                froude,
                pattern: Some(pattern),
                bird: None,
                way: rig.way,
            };
        }
        let step = stride.length / (duty * footfalls);
        if step <= f32::EPSILON {
            return Self::STILL;
        }
        let relative = step / (leg * GRIEVE_ALPHA);
        Self {
            froude: relative.det_powf(2.0 / GRIEVE_BETA),
            pattern: None,
            bird: None,
            way: None,
        }
    }
}

/// The pattern a four-legged body moves in at `froude`, from a standstill: a
/// beast's walk, trot, canter and gallop ([`Pattern::at`]), and a bat's and a
/// glider's walk and bound (#424).
fn pattern_at(rig: &Rig, froude: f32, lead: Lead) -> Pattern {
    if let Some(way) = rig.way {
        way.manner.pattern(froude, lead)
    } else if winged::bounds(rig) {
        Pattern::bounding_at(froude, lead)
    } else {
        Pattern::at(froude, rotary(rig), lead)
    }
}

/// Whether two gaits land the same feet at the same moments.
fn lands_as(a: &Gait, b: &Gait) -> bool {
    a.limbs == b.limbs
        && a.offsets.len() == b.offsets.len()
        && a.offsets
            .iter()
            .zip(&b.offsets)
            .all(|(a, b)| (a - b).abs() < 1.0e-4)
}

/// Whether a four-legged body gallops round itself - a dog's, a cat's - rather
/// than transverse, as a horse does: on paws rather than on hooves.
fn rotary(rig: &Rig) -> bool {
    rig.anatomy.feet != FootKind::Hooves
}

/// How high a contact lifts at the top of its swing, as a share of its
/// excursion.
///
/// Taken from the ratio [`Stride::for_body`] already used — a lift of 0.12 of
/// reach against a length of 0.70 of it — so a stride derived from speed lifts
/// its feet exactly as the crate's own walk always did, rather than acquiring a
/// second opinion about toe clearance along the way.
///
/// [`Stride::for_body`]: super::gait::Stride::for_body
pub(crate) const LIFT_OF_STRIDE: f32 = 0.12 / 0.70;

/// How high a beast's fore paw lifts at the top of its swing, as a share of its
/// excursion: its hind paw lifts less, see `quadruped::limb_stride` (#378).
///
/// Provenance: **derived** from research-08 2.6 and fact 10. A horse's fore
/// hoof rises 10 to 20 cm and its hind 5.4 at a withers height near 1.6 m, so
/// 6 to 12% and 3.4% of it, over an excursion near 0.8 of it.
pub(crate) const BEAST_LIFT_OF_STRIDE: f32 = 0.11;

/// The length a body's speed is measured against, in metres: a person's
/// [`leg_of`], and a beast's hip joint's height at rest (#378).
///
/// **Alexander's relations are in hip heights** (research-08 fact 10), and what
/// [`leg_of`] reads on a beast is a thigh and a shank, without the metatarsus
/// standing under them: on a horse 0.73 of the height the relation means, which
/// took 29% off its stride, and on a cat 0.95.
///
/// On six legs or eight it is how far out the feet stand from their hips: that is
/// the arm a leg lying flat swings on.
pub(crate) fn measure_of(rig: &Rig) -> f32 {
    if let Some(crawl) = &rig.crawl {
        return crawl.reach;
    }
    // A bird's too (#424): research-11 2.1 puts its stride and its Froude
    // number on its hip's height, as research-08 does a beast's.
    if rig.stands_as_beast() || winged::bird(rig).is_some() {
        super::quadruped::hip_height(rig).unwrap_or_else(|| leg_of(rig))
    } else {
        leg_of(rig)
    }
}

/// The reach of the longest leg a body stands on, in metres.
///
/// The same measure [`Stride::for_body`] and [`super::gait::crouch_for`] scale
/// by: the leg that takes the step, not the height of the body it is under,
/// since the same height can be mostly leg or mostly torso.
///
/// [`Stride::for_body`]: super::gait::Stride::for_body
pub(crate) fn leg_of(rig: &Rig) -> f32 {
    rig.ground_contacts()
        .into_iter()
        .filter_map(|limb| rig.limb_reach(limb))
        .fold(0.0f32, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::gait;
    use crate::anim::ground::Ground;
    use crate::anim::pose::Pose;
    use crate::plan::{BodyPlan, HumanoidParams, Zone};

    fn body(height: f32) -> Rig {
        Rig::from_skeleton(
            &HumanoidParams {
                height,
                ..Default::default()
            }
            .skeleton(&crate::Composites::default()),
        )
        .expect("rigs")
    }

    fn biped() -> Rig {
        body(1.75)
    }

    fn quadruped() -> Rig {
        Rig::from_skeleton(&crate::animal::named("wolf").skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    #[test]
    fn a_step_is_the_length_the_body_taking_it_would_take() {
        // **The check that catches the exponent being read against the wrong
        // quantity.** `Fr` is the square of `v/sqrt(gL)`, so a 0.54 power of one
        // is a 0.27 power of the other, and both readings look equally
        // plausible written down. On a 0.9 m leg at 1.4 m/s — an adult at a
        // normal walking speed — the form used here gives 0.73 m and an adult's
        // step is about 0.72. The other reading gives 0.49 m.
        let leg = 0.9f32;
        let froude = 1.4 * 1.4 / (GRAVITY * leg);
        let step = leg * GRIEVE_ALPHA * froude.sqrt().det_powf(GRIEVE_BETA);
        assert!(
            (step - 0.72).abs() < 0.05,
            "a 0.9 m leg at 1.4 m/s took a {step:.3} m step; an adult takes about 0.72"
        );
    }

    #[test]
    fn the_same_froude_number_is_the_same_walk_on_any_body() {
        // The whole reason speed is expressed dimensionlessly: two bodies at the
        // same Froude number are doing the same thing at their own scale. What
        // must match is every *relative* quantity — the step against the leg,
        // the excursion against the leg — and what must not is the metres.
        let (small, large) = (body(1.2), body(2.1));
        let speed = Speed::from_froude(0.25);
        let relative = |rig: &Rig| {
            let leg = leg_of(rig);
            (
                speed.step_length(rig) / leg,
                speed.stride(rig).length / leg,
                // Cadence has units of 1/time, so its dimensionless form carries
                // the body's own time scale, sqrt(L/g).
                speed.cadence(rig) * (leg / GRAVITY).sqrt(),
            )
        };
        let (a_step, a_stride, a_cadence) = relative(&small);
        let (b_step, b_stride, b_cadence) = relative(&large);
        assert!((a_step - b_step).abs() < 1e-4, "{a_step} against {b_step}");
        assert!((a_stride - b_stride).abs() < 1e-4);
        assert!((a_cadence - b_cadence).abs() < 1e-4);
        // And the metres differ, or nothing has been scaled at all.
        assert!(speed.step_length(&large) > speed.step_length(&small) * 1.3);
        assert!(leg_of(&small) < leg_of(&large));
    }

    #[test]
    fn the_transition_is_a_froude_number_and_not_a_speed() {
        // A child does not run at the same metres per second an adult does, and
        // a threshold written in metres would say otherwise. Written on the
        // dimensionless number, the changeover speed scales as the square root
        // of the leg for free — which is the check that the number is doing
        // physical work rather than being a magic constant.
        let (small, large) = (body(1.2), body(2.1));
        let changeover = |rig: &Rig| (FROUDE_TRANSITION * GRAVITY * leg_of(rig)).sqrt();
        let ratio = changeover(&large) / changeover(&small);
        let legs = (leg_of(&large) / leg_of(&small)).sqrt();
        assert!(
            (ratio - legs).abs() < 1e-4,
            "the transition speed should scale as sqrt(leg): {ratio:.4} against {legs:.4}"
        );

        for rig in [&small, &large] {
            let at = changeover(rig);
            assert!(!Speed::new(rig, at * 0.99).is_running());
            assert!(Speed::new(rig, at * 1.01).is_running());
        }
        // And on an adult-sized leg it lands where people actually change over.
        let human = (FROUDE_TRANSITION * GRAVITY * 0.9f32).sqrt();
        assert!(
            (human - 2.0).abs() < 0.2,
            "an adult should change to a run near 2 m/s, got {human:.2}"
        );
    }

    #[test]
    fn the_cadence_and_the_stride_cannot_disagree_about_the_speed() {
        // The defect this axis exists to remove: overlands pinned the stride and
        // bent the cadence, so the body took a stroller's step at a sprinter's
        // rate. Deriving one from the other makes that unrepresentable.
        let rig = biped();
        for metres in [0.5f32, 1.0, 1.4, 2.0, 3.0, 6.0] {
            let speed = Speed::new(&rig, metres);
            let travelled = speed.cadence(&rig) * speed.cycle_length(&rig);
            assert!(
                (travelled - metres).abs() < 1e-3,
                "at {metres} m/s the gait covers {travelled} m/s"
            );
            assert!((speed.metres_per_second(&rig) - metres).abs() < 1e-3);
        }
    }

    #[test]
    fn a_stride_says_how_fast_the_body_taking_it_is_going() {
        // The round trip, on both body plans and across the whole range,
        // because everything that recovers a speed from a stride — a turn's
        // bank, an instrument's clock — is only as good as this being exact.
        // Reintroducing the defect this guards means letting `of` take the
        // footfall count from the contacts rather than from the gait: on the
        // quadruped's trot that is 4 against 2 and the recovered speed lands a
        // factor of `2^3.7` out, which is the check the biped alone would have
        // passed.
        for rig in [biped(), quadruped()] {
            for froude in [0.02f32, 0.1, 0.3, 0.49, 0.6, 1.5, 3.0] {
                let speed = Speed::from_froude(froude);
                let gait = speed.gait(&rig);
                let back = Speed::of(&rig, &gait, &speed.stride(&rig));
                assert!(
                    (back.froude() - froude).abs() < froude * 1e-3 + 1e-4,
                    "a stride taken at Fr {froude} read back as Fr {}",
                    back.froude()
                );
            }
        }
    }

    #[test]
    fn a_stride_says_which_pattern_took_it() {
        // A canter held below its own band, a gallop on the left lead and a
        // pace are none of them what their Froude numbers pick, and the round
        // trip hands each back all the same (#370).
        let rig = quadruped();
        for (froude, pattern) in [
            (2.2, Pattern::Canter(Lead::Right)),
            (5.0, Pattern::RotaryGallop(Lead::Left)),
            (5.0, Pattern::Gallop(Lead::Right)),
            (1.0, Pattern::Pace),
            (0.3, Pattern::Walk),
        ] {
            let speed = Speed::from_froude(froude).in_pattern(pattern);
            let back = Speed::of(&rig, &speed.gait(&rig), &speed.stride(&rig));
            assert_eq!(back.pattern(), Some(pattern), "at Fr {froude}");
        }
    }

    #[test]
    fn a_body_that_never_lifts_a_foot_is_not_going_anywhere() {
        // Whatever stride it is holding. A standing gait has no stance to
        // divide by, and `Stride::for_body` will happily hand out a full-length
        // one at pace 1.0 — the same trap #230 found in `step` and `crouch_at`.
        let rig = biped();
        let standing = Gait::standing(&rig);
        let stride = gait::Stride::for_body(&rig, 1.0);
        assert!(
            stride.length > 0.0,
            "the stride under test must be a real one"
        );
        assert_eq!(Speed::of(&rig, &standing, &stride).froude(), 0.0);
    }

    #[test]
    fn a_body_at_speed_is_never_asked_which_gait_it_is_in() {
        // Walking above the transition is not a preference a caller should be
        // able to express: the pendulum has stopped working and the body either
        // flails or slides. The gait comes off the speed.
        let rig = biped();
        let at = |froude: f32| Speed::from_froude(froude).gait(&rig);
        assert!(!at(0.2).has_flight(), "a stroll must not leave the ground");
        assert!(!at(0.49).has_flight());
        assert!(at(0.51).has_flight(), "past the transition a body runs");
        assert!(at(3.0).has_flight());
        assert_eq!(Speed::STILL.gait(&rig).duty, 1.0, "a still body stands");
    }

    #[test]
    fn the_duty_falls_with_speed_and_steps_down_where_the_gait_changes() {
        // Falling throughout, because a faster body spends less of each cycle
        // on the ground — and stepping down at the transition, which is not a
        // discontinuity to be smoothed away but a change of mechanism.
        let mut last = f32::MAX;
        for sample in 1..400 {
            let froude = sample as f32 / 100.0;
            let duty = Speed::from_froude(froude).duty();
            assert!(duty <= last + 1e-6, "duty rose at Fr {froude}");
            last = duty;
        }
        let below = Speed::from_froude(FROUDE_TRANSITION - 1e-3).duty();
        let above = Speed::from_froude(FROUDE_TRANSITION + 1e-3).duty();
        assert!(
            below - above > 0.15,
            "the walk-run change should drop the duty sharply: {below:.3} to {above:.3}"
        );
        assert!((below - WALK_DUTY_FAST).abs() < 1e-2);
        assert!((above - RUN_DUTY).abs() < 1e-2);
    }

    #[test]
    fn the_body_the_gait_poses_travels_at_the_speed_it_was_given() {
        // **End to end, through the gait rather than around it.** Everything
        // above is arithmetic about the numbers; this checks that the pose the
        // numbers produce actually moves the body that far. A planted contact is
        // stationary in the world while the body travels over it, so how far it
        // slides back under the hip across one stance, divided by how long that
        // stance lasts, IS the ground speed.
        let rig = biped();
        let ground = |at: Vec3| Some(Ground::level(Vec3::new(at.x, 0.0, at.z)));
        // How far the extremity hangs below the joint the solve actually aims,
        // against the leg doing the aiming. It bounds the overshoot below: the
        // solve corrects for that hang with an offset it read before turning
        // the joint it read it from, so the foot travels further than the goal
        // by that ratio (#254). Measured at 1.123 on this body, constant across
        // the whole speed range — which is what says it is one systematic
        // factor and not an error in the axis.
        let hang = {
            let limb = rig.ground_contacts()[0];
            let chain = rig.limb_chain(limb).expect("a leg");
            let foot = rig.in_zone(Zone::Extremity(limb))[0];
            rig.joints[chain[2]]
                .position
                .distance(rig.joints[foot].position)
                / rig.limb_reach(limb).expect("reach")
        };
        let mut ratios = Vec::new();
        for metres in [0.8f32, 1.4, 2.5] {
            let speed = Speed::new(&rig, metres);
            let gait = speed.gait(&rig);
            let stride = speed.stride(&rig);
            let limb = gait.limbs[0];
            let foot = rig.in_zone(Zone::Extremity(limb))[0];

            // Just inside each end of that contact's stance, so neither sample
            // lands on the instant it changes state.
            let at = |cycle: f32| {
                let mut pose = Pose::rest(&rig);
                gait::step(&rig, &mut pose, &gait, &stride, cycle, ground);
                pose.forward(&rig).positions[foot].z
            };
            let (from, to) = (gait.duty * 0.25, gait.duty * 0.75);
            let slid = at(from) - at(to);
            let _ = stride;
            let seconds = (to - from) / speed.cadence(&rig);
            let travelled = slid / seconds;
            let ratio = travelled / metres;
            // **The bound is now nearly nothing, and that is #254 landing.**
            // Written when the solve missed its target by the extremity's hang,
            // this allowed the overshoot that hang can account for — 12.7% on
            // this body, and 12.3% was measured. With the solve iterated the
            // body travels within a third of a percent of the speed it was
            // asked for, so the allowance is a fiftieth of what it was.
            let _ = hang;
            assert!(
                (ratio - 1.0).abs() < 0.01,
                "asked {metres:.2} m/s and the body travelled {travelled:.2}"
            );
            ratios.push(ratio);
        }
        // **And it is the same factor at every speed**, across the walk and the
        // run alike. That is the axis's own claim: a body asked for twice the
        // speed goes twice as fast, whatever constant sits in front. An error
        // in the relation between stride, duty and cadence would show up here
        // as a ratio that moved with speed.
        let (low, high) = ratios
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), &at| {
                (low.min(at), high.max(at))
            });
        assert!(
            high - low < 0.01,
            "the travelled-to-asked ratio moved from {low:.4} to {high:.4} across the range"
        );
    }

    #[test]
    fn a_cycle_is_one_footfall_per_contact_and_the_distance_says_so() {
        // Why [`Speed::cycle_length`] multiplies a biped's step by the number
        // of footfalls. A step is one footfall to the next; a cycle is every
        // foot having taken one. Counting the footfalls off the gait rather
        // than asserting the arithmetic against itself is what makes this a
        // check.
        for rig in [biped(), quadruped()] {
            let speed = Speed::from_froude(0.25);
            let gait = speed.gait(&rig);
            const STEPS: usize = 2000;
            let footfalls = (0..STEPS)
                .filter(|&sample| {
                    let now = sample as f32 / STEPS as f32;
                    let then = (sample + STEPS - 1) as f32 / STEPS as f32;
                    (0..gait.len()).any(|index| {
                        gait.phase(index, now).is_stance() && !gait.phase(index, then).is_stance()
                    })
                })
                .count();
            assert_eq!(
                footfalls,
                gait.footfalls(),
                "the gait disagrees with itself about how often support transfers"
            );
        }
        // A biped's walk transfers support twice and covers a step each time.
        let (biped, quadruped) = (biped(), quadruped());
        let speed = Speed::from_froude(0.25);
        assert_eq!(speed.gait(&biped).footfalls(), 2);
        assert!(
            (speed.cycle_length(&biped) - speed.step_length(&biped) * 2.0).abs() < 1e-5,
            "the distance per cycle is not the steps taken in it"
        );
        // A four-legged body's walk lands its feet one at a time, and its
        // cycle is Alexander's rather than four steps (#370): counted in
        // steps, a gallop - four footfalls too - would have twice a trot's.
        assert_eq!(
            speed.gait(&quadruped).footfalls(),
            4,
            "a walk lands four times"
        );
        let alexander =
            measure_of(&quadruped) * QUADRUPED_STRIDE * 0.25f32.powf(QUADRUPED_STRIDE_POWER);
        assert!((speed.cycle_length(&quadruped) - alexander).abs() < 1e-4);
    }

    #[test]
    fn a_beasts_speed_and_stride_are_in_its_hip_height() {
        // Fact 10 (#378): measured against a thigh and a shank, a horse's stride
        // came out 27% short and every gait changed a band too soon.
        let rig = quadruped();
        let hip = rig
            .limb_chain(crate::plan::Limb::HindLeft)
            .map(|[hip, _, _]| rig.joints[hip].position.y)
            .expect("a hind leg");
        assert!(
            hip > leg_of(&rig) * 1.1,
            "the premise: {hip} over {}",
            leg_of(&rig)
        );
        let speed = Speed::new(&rig, 2.0);
        assert!((speed.froude() - 4.0 / (GRAVITY * hip)).abs() < 1e-5);
        assert!((speed.metres_per_second(&rig) - 2.0).abs() < 1e-4);
        let relative = speed.cycle_length(&rig) / hip;
        assert!(
            (relative - QUADRUPED_STRIDE * speed.froude().powf(QUADRUPED_STRIDE_POWER)).abs()
                < 1e-4
        );
    }

    #[test]
    fn standing_still_is_standing_still_and_not_a_very_slow_walk() {
        let rig = biped();
        let still = Speed::new(&rig, 0.0);
        assert_eq!(still.froude(), 0.0);
        assert_eq!(still.step_length(&rig), 0.0);
        assert_eq!(still.cadence(&rig), 0.0);
        assert_eq!(still.stride(&rig).length, 0.0);
        assert_eq!(still.duty(), 1.0);
        assert!(!still.gait(&rig).has_flight());
        // Backwards is a direction, not a different gait.
        assert_eq!(Speed::new(&rig, -1.4), Speed::new(&rig, 1.4));
    }
}
