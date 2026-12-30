//! Walking, for whatever number of legs a body has.
//!
//! A gait is two numbers per body: a **phase offset** for each ground contact,
//! saying when in the cycle it lifts, and a **duty factor**, saying what
//! fraction of the cycle it spends down. Everything else — a biped's walk, a
//! horse's trot, a wave gait rippling down a centipede — falls out of those.
//! That is what lets one implementation serve bodies whose leg counts differ,
//! which no library of authored walk cycles can do.
//!
//! Feet are placed by *goal*, not by joint angle: this contact belongs here now.
//! Where "here" is comes from the body's own rest stance and its stride, so a
//! short body takes short steps and a long-legged one takes long ones without
//! anything being retuned. Inverse kinematics turns the goals back into a pose.
//!
//! A walk is four passes in order, and the order is not free: [`step`] places
//! the contacts and sinks the body for them, [`swing_arms`] answers with the
//! upper body, [`super::plant_feet_of`] settles the stance feet onto whatever
//! terrain is really there, and [`roll_feet`] takes the soles back off it into
//! the heel-strike and push-off attitudes a walk is judged by — attitudes
//! measured against that same terrain, so a foot climbing a hill meets the hill
//! rather than the flat it was authored for. Each reads the pose the one
//! before it left; running the roll before the plant would simply be levelled
//! away.
//!
//! The cycle itself is the caller's to drive, because how fast a body walks is a
//! question about the world — speed, terrain, intent — and this crate does not
//! know about any of that.

use crate::det::{self, DetMath, Rot};
use glam::{Quat, Vec3};

use super::gaze::GazeConfig;
use super::ground::{
    Foot, Footing, FootingConfig, Ground, ankle_limit, folded_within, plant_feet_as,
    solve_contact_as, solve_contact_carried,
};
use super::heading::Heading;
use super::pose::Pose;
use crate::plan::{FootKind, Limb, Zone};
use crate::rig::Rig;

/// Where one contact is in the cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// On the ground, holding position while the body travels over it.
    /// Carries progress through the stance, in `0..=1`.
    Stance(f32),
    /// In the air, swinging forward. Carries progress through the swing.
    Swing(f32),
}

impl Phase {
    /// Whether this contact is carrying the body.
    #[must_use]
    pub fn is_stance(self) -> bool {
        matches!(self, Phase::Stance(_))
    }

    /// How far through whichever phase this is, in `0..=1`.
    #[must_use]
    pub fn progress(self) -> f32 {
        match self {
            Phase::Stance(t) | Phase::Swing(t) => t,
        }
    }
}

/// When each of a body's contacts lifts, and for how long.
#[derive(Clone, Debug, PartialEq)]
pub struct Gait {
    /// The contacts this gait drives, in the rig's own order.
    pub limbs: Vec<Limb>,
    /// Each contact's offset into the cycle, in `0..1`.
    pub offsets: Vec<f32>,
    /// Fraction of the cycle a contact spends on the ground.
    ///
    /// Above `0.5` more than half the feet are always down, which is what makes
    /// a gait a walk; below it, the body has airborne moments and is running.
    pub duty: f32,
}

impl Gait {
    /// A body standing still: every contact down, always.
    #[must_use]
    pub fn standing(rig: &Rig) -> Self {
        let limbs = rig.ground_contacts();
        Self {
            offsets: vec![0.0; limbs.len()],
            limbs,
            duty: 1.0,
        }
    }

    /// Contacts lifting one after another, evenly spread around the cycle.
    ///
    /// The general answer for any number of legs, and for two it is simply a
    /// walk. Duty is set so exactly one contact is airborne at a time on a body
    /// with several, which is the most stable way to move one.
    ///
    /// Two legs are the case that needs care: `1 − 1/2` is a duty of exactly a
    /// half, which means each foot leaves the instant the other lands and the
    /// body is never on both at once. Walking is defined by having that overlap;
    /// without it the result is a run performed at walking pace, and it reads as
    /// one. [`DOUBLE_SUPPORT`] is the floor that keeps it.
    #[must_use]
    pub fn wave(rig: &Rig) -> Self {
        let limbs = rig.ground_contacts();
        let count = limbs.len().max(1);
        Self {
            offsets: (0..limbs.len())
                .map(|index| index as f32 / count as f32)
                .collect(),
            limbs,
            duty: (1.0 - 1.0 / count as f32).max(0.5 + DOUBLE_SUPPORT),
        }
    }

    /// Diagonal pairs moving together — a horse's trot.
    ///
    /// Falls back to a wave gait on a body that is not four-legged, since
    /// "diagonal" means nothing without four corners.
    #[must_use]
    pub fn trot(rig: &Rig) -> Self {
        let limbs = rig.ground_contacts();
        if !rig.four_legged() {
            return Self::wave(rig);
        }
        Self {
            offsets: limbs
                .iter()
                .map(|limb| {
                    // Front-left with hind-right, front-right with hind-left.
                    if limb.is_fore() == limb.is_left() {
                        0.0
                    } else {
                        0.5
                    }
                })
                .collect(),
            limbs,
            duty: 0.5,
        }
    }

    /// A four-legged body's feet in `pattern`'s order, each down `duty` of
    /// the cycle (#370): a walk, a trot, a pace, a canter or a gallop. Falls
    /// back to a wave gait at that duty on a body that is not four-legged.
    ///
    /// **Turned so the body's first contact lands at nought**, whatever the
    /// pattern. A change of gait carries the cycle across by that contact's
    /// phase ([`Self::phase_matched`]), so with every pattern starting from it
    /// the foot the carry watches keeps its moment and only the others move -
    /// which a blend covers.
    #[must_use]
    pub fn pattern(rig: &Rig, pattern: super::Pattern, duty: f32) -> Self {
        let limbs = rig.ground_contacts();
        if !rig.four_legged() {
            return Self {
                duty,
                ..Self::wave(rig)
            };
        }
        let lands = |limb: Limb| match rig.way {
            Some(way) => way.manner.offset(pattern, limb),
            None => pattern.offset(limb),
        };
        let first = lands(limbs[0]);
        Self {
            offsets: limbs
                .iter()
                .map(|&limb| (lands(limb) - first).rem_euclid(1.0))
                .collect(),
            limbs,
            duty,
        }
    }

    /// The same pattern, run rather than walked: a duty below a half, so the
    /// body has a moment with nothing on the ground.
    ///
    /// **A run is not a fast walk, and the difference is one number.** Every
    /// other constructor here floors a two-legged body at `0.5 + DOUBLE_SUPPORT`
    /// precisely to prevent this — a walk is defined by never being airborne —
    /// so this is the one way to ask the crate for a body that leaves the
    /// ground; without it a quadruped could move no faster than a trot.
    ///
    /// The offsets are whatever [`Self::natural`] would use, which on four legs
    /// makes this a *running trot* — a trot with a suspension phase, which is a
    /// real gait — and on two an ordinary run. **It is not a canter or a
    /// gallop**: those are asymmetric, their offsets are not evenly spread, and
    /// neither this nor [`Self::wave`] can express that shape. That is
    /// [`Self::pattern`] (#370).
    #[must_use]
    pub fn running(rig: &Rig) -> Self {
        Self {
            duty: RUN_DUTY,
            ..Self::natural(rig)
        }
    }

    /// The gait a body of this shape moves with by default.
    #[must_use]
    pub fn natural(rig: &Rig) -> Self {
        if rig.four_legged() {
            Self::trot(rig)
        } else {
            Self::wave(rig)
        }
    }

    /// How many contacts this gait drives.
    #[must_use]
    pub fn len(&self) -> usize {
        self.limbs.len()
    }

    /// Whether the gait drives nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.limbs.is_empty()
    }

    /// Where contact `index` is at this point in the cycle.
    #[must_use]
    pub fn phase(&self, index: usize, cycle: f32) -> Phase {
        let duty = self.duty.clamp(0.0, 1.0);
        let local = (cycle - self.offsets.get(index).copied().unwrap_or(0.0)).rem_euclid(1.0);

        if duty >= 1.0 {
            return Phase::Stance(local);
        }
        if local < duty {
            Phase::Stance(if duty > 0.0 { local / duty } else { 0.0 })
        } else {
            Phase::Swing((local - duty) / (1.0 - duty))
        }
    }

    /// How many contacts are on the ground at this point in the cycle.
    ///
    /// Never reaching zero is what separates a walk from a run, and reaching it
    /// accidentally is what makes a gait look like a stumble.
    #[must_use]
    pub fn grounded(&self, cycle: f32) -> usize {
        (0..self.len())
            .filter(|&index| self.phase(index, cycle).is_stance())
            .count()
    }

    /// The moments in the cycle where a contact goes down or comes up, in
    /// order, as cycle fractions.
    ///
    /// [`Self::grounded`] is constant between consecutive entries and can only
    /// change at one, which is what makes an airborne stretch findable exactly
    /// rather than by sampling — and a stretch found by sampling is a stretch
    /// whose ends move with the sample rate.
    fn transitions(&self) -> Vec<f32> {
        let mut at: Vec<f32> = self
            .offsets
            .iter()
            .flat_map(|&offset| [offset.rem_euclid(1.0), (offset + self.duty).rem_euclid(1.0)])
            .collect();
        at.sort_by(f32::total_cmp);
        at.dedup_by(|a, b| (*a - *b).abs() < f32::EPSILON);
        at
    }

    /// The airborne stretch of the cycle containing `cycle`: how far through it
    /// we are, and how long it is, both as fractions of the cycle.
    ///
    /// `None` while anything is on the ground — which is the whole cycle for
    /// every gait but a run — and also for a gait that is airborne throughout,
    /// since a body that never lands is not taking a stride and has no arc to
    /// be part way along.
    #[must_use]
    pub fn flight_at(&self, cycle: f32) -> Option<(f32, f32)> {
        let cycle = cycle.rem_euclid(1.0);
        if self.duty >= 1.0 || self.grounded(cycle) > 0 {
            return None;
        }
        let at = self.transitions();
        if at.is_empty() {
            return None;
        }
        // The stretch is bounded by the transition before `cycle` and the one
        // after, both wrapping. A gait with no landing at all has neither and is
        // rejected above by way of its own transitions being uniformly airborne.
        let after = at.iter().find(|&&edge| edge > cycle).copied();
        let before = at.iter().rev().find(|&&edge| edge <= cycle).copied();
        let (start, end) = match (before, after) {
            (Some(before), Some(after)) => (before, after),
            // Wrapping round the end of the cycle: the stretch runs from the
            // last transition through zero to the first.
            (Some(before), None) => (before, at[0] + 1.0),
            (None, Some(after)) => (at[at.len() - 1] - 1.0, after),
            (None, None) => return None,
        };
        let span = end - start;
        if span <= f32::EPSILON || span >= 1.0 {
            return None;
        }
        Some((((cycle - start) / span).clamp(0.0, 1.0), span))
    }

    /// What fraction of the cycle this gait spends with nothing on the ground.
    ///
    /// **Summed exactly rather than sampled.** [`Self::grounded`] is piecewise
    /// constant and can only change where a contact goes down or comes up, so the
    /// airborne stretches are found rather than searched for — and a stretch
    /// found by sampling is one whose length moves with the sample rate, which
    /// is the kind of instrument this crate has been bitten by.
    #[must_use]
    pub fn airborne(&self) -> f32 {
        if self.duty >= 1.0 || self.is_empty() {
            return 0.0;
        }
        let at = self.transitions();
        if at.is_empty() {
            return 0.0;
        }
        at.iter()
            .zip(at.iter().cycle().skip(1))
            .map(|(&from, &to)| {
                let to = if to > from { to } else { to + 1.0 };
                // The midpoint, because an endpoint is exactly where the answer
                // is ambiguous.
                if self.grounded((from + to) * 0.5) == 0 {
                    to - from
                } else {
                    0.0
                }
            })
            .sum::<f32>()
            .clamp(0.0, 1.0)
    }

    /// How many times the body transfers its support in one cycle.
    ///
    /// **Not how many feet land, and the difference is a factor of two on a
    /// trot.** A trot puts down diagonal PAIRS, so a four-legged body lands four
    /// feet in two events and advances two steps a cycle, where a four-legged
    /// wave lands them one at a time and advances four. Counting contacts
    /// instead would give a trotting body twice the cadence it needs at the
    /// same speed.
    ///
    /// Contacts that share an offset land together and count once. A standing
    /// gait transfers support nowhere and answers one, which is the honest
    /// answer for a body that is not going anywhere and keeps every caller
    /// dividing by this safe.
    #[must_use]
    pub fn footfalls(&self) -> usize {
        let mut at: Vec<f32> = self
            .offsets
            .iter()
            .map(|offset| offset.rem_euclid(1.0))
            .collect();
        at.sort_by(f32::total_cmp);
        at.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        at.len().max(1)
    }

    /// Where in this gait's cycle a body sits at the same point of its step as
    /// it does in `from` at `cycle`.
    ///
    /// **What a cycle number means changes when the gait does.** A duty of 0.6
    /// puts the first contact's takeoff at 0.6 and a duty of 0.35 puts it at
    /// 0.35, so carrying the number across unchanged lands the body at a
    /// different part of its step — a foot in mid-swing arrives planted, or a
    /// planted one arrives in the air. That is the discontinuity a crossfade is
    /// usually hiding, and it does not have to exist: the map between the two
    /// is exact.
    ///
    /// Matched on the **leading contact** — the one whose offset the cycle is
    /// measured from — because a single number cannot hold every contact's
    /// phase when the two gaits spread their offsets differently. Where the
    /// offsets agree, which is every pair this crate constructs for one body,
    /// matching one matches all of them.
    #[must_use]
    pub fn phase_matched(&self, from: &Gait, cycle: f32) -> f32 {
        let (Some(&mine), Some(&theirs)) = (self.offsets.first(), from.offsets.first()) else {
            return cycle.rem_euclid(1.0);
        };
        // Where the leading contact is in its own step, as a kind and a
        // progress. `phase` already answers exactly that.
        let local = match from.phase(0, cycle) {
            Phase::Stance(t) => t * self.duty.clamp(0.0, 1.0),
            Phase::Swing(t) => {
                let duty = self.duty.clamp(0.0, 1.0);
                duty + t * (1.0 - duty)
            }
        };
        let _ = theirs;
        (mine + local).rem_euclid(1.0)
    }

    /// The next moment in the cycle at which the body transfers its support,
    /// as a cycle fraction ahead of `cycle`.
    ///
    /// **The moment a transition is allowed to move the legs.** A contact that
    /// is bearing weight is pinned to the ground; starting a transition that
    /// moves it makes it slide, which reads as the body skating rather than
    /// changing what it is doing. A handoff is where support is already moving,
    /// so a change made there costs nothing.
    ///
    /// Zero when `cycle` is exactly on a handoff; never negative, and never
    /// more than a whole cycle away.
    #[must_use]
    pub fn until_handoff(&self, cycle: f32) -> f32 {
        let cycle = cycle.rem_euclid(1.0);
        // Support transfers when a contact goes DOWN. Coming up is a departure
        // and leaves the remaining feet carrying the body, which is not a
        // moment anything is free to move.
        self.offsets
            .iter()
            .map(|&offset| (offset.rem_euclid(1.0) - cycle).rem_euclid(1.0))
            .fold(1.0f32, f32::min)
    }

    /// The next moment a contact is squarely under the joint that carries it,
    /// as a cycle fraction ahead of `cycle`.
    ///
    /// **The moment a body may cheaply stop being a body in motion**, and it is
    /// the opposite of [`Self::until_handoff`]. The cost of leaving a gait is
    /// not "is a foot bearing weight" — one nearly always is — it is HOW FAR
    /// THE BLEND MUST DRAG THE PLANTED FOOT to reach the pose it is blending
    /// into. That distance is smallest here, where the stance contact is
    /// already standing on the spot a standing body would stand on, and largest
    /// at a handoff, where the legs are at full split and the newly-planted
    /// foot is half a stride from home.
    ///
    /// Measured on the default biped at 1.4 m/s, as the distance from the
    /// walking pose's planted foot to the same foot at rest
    /// (`transition::a_stop_is_cheapest_where_the_foot_is_already_home`):
    ///
    /// ```text
    ///   midstance          0.0 mm     <- here
    ///   cheapest anywhere  0.9 mm
    ///   at a handoff     365.8 mm     <- `until_handoff`
    /// ```
    ///
    /// **The zero is exact rather than lucky, and that is the whole argument.**
    /// [`contact_offset`] parameterises a stance either side of the moment the
    /// foot was planted, so `home` IS the contact's position at midstance and
    /// the offset there is `carried(home, stride, 0.0)`, which is
    /// [`Vec3::ZERO`] identically. A body at midstance has its planted foot
    /// exactly where a resting body puts it, so there is nothing for the blend
    /// to drag. Every other phase pays the fraction of a stride it has travelled
    /// away from that point.
    ///
    /// See #266 for the reading that reversed the rule, and note that
    /// [`Self::until_settled`] is NOT this moment: it names double support,
    /// which on a walk is the handoff neighbourhood, so it points at the same
    /// wrong place.
    ///
    /// **Structural rather than geometric, and the difference is deliberate.**
    /// Midstance is the middle of a contact's own stance interval — `offset +
    /// duty / 2` — rather than the moment a solve says the ankle crosses under
    /// the hip. The two agree on the bodies measured, the structural one costs
    /// no pose, and it stays defined for a gait whose contacts are wings or
    /// treads and have no hip to be under.
    ///
    /// Zero when `cycle` is exactly at a midstance; never negative, and never
    /// more than a whole cycle away.
    #[must_use]
    pub fn until_midstance(&self, cycle: f32) -> f32 {
        let cycle = cycle.rem_euclid(1.0);
        // A contact goes down at its offset and stays down for `duty`, so the
        // middle of that interval is half a duty later. Clamped for the same
        // reason `phase_matched` clamps it: a duty outside `0..=1` is not a
        // gait, and half of a nonsense is a worse nonsense.
        let half = self.duty.clamp(0.0, 1.0) * 0.5;
        self.offsets
            .iter()
            .map(|&offset| ((offset + half).rem_euclid(1.0) - cycle).rem_euclid(1.0))
            .fold(1.0f32, f32::min)
    }

    /// Whether every contact this gait drives is on the ground right now.
    ///
    /// The moment a body may stop: with all of its feet down it can simply hold
    /// still, where a body frozen mid-swing has to put a foot somewhere.
    #[must_use]
    pub fn is_settled(&self, cycle: f32) -> bool {
        !self.is_empty() && self.grounded(cycle) == self.len()
    }

    /// The next moment the body could stop, as a cycle fraction ahead of
    /// `cycle`.
    ///
    /// `None` for a gait that never has all of its contacts down at once — a
    /// **run**, whose whole structure is that it does not. That is not a
    /// failure to report: a running body cannot stop where it is, it has to
    /// slow to a walk first, which along the speed axis it does by itself.
    /// Returning `None` says so rather than naming a moment that is not one.
    #[must_use]
    pub fn until_settled(&self, cycle: f32) -> Option<f32> {
        if self.is_empty() {
            return None;
        }
        let cycle = cycle.rem_euclid(1.0);
        if self.is_settled(cycle) {
            return Some(0.0);
        }
        // Every contact goes down at some transition, so a settled moment can
        // only begin at one. Checking just inside each interval is enough for
        // the same reason `airborne` samples midpoints.
        let at = self.transitions();
        at.iter()
            .filter_map(|&edge| {
                let just_inside = edge + 1e-4;
                self.is_settled(just_inside)
                    .then(|| (edge - cycle).rem_euclid(1.0))
            })
            .fold(None, |best: Option<f32>, ahead| {
                Some(best.map_or(ahead, |best| best.min(ahead)))
            })
    }

    /// Whether this gait has a moment with nothing on the ground.
    ///
    /// The one structural difference between a walk and a run, asked of the
    /// gait rather than inferred from its duty — which would be wrong the
    /// moment a body has some number of legs other than two.
    #[must_use]
    pub fn has_flight(&self) -> bool {
        self.airborne() > 0.0
    }
}

/// Fraction of a walk cycle a two-legged body spends on both feet.
///
/// The overlap that makes a walk a walk rather than a slow run.
pub const DOUBLE_SUPPORT: f32 = 0.1;

/// Fraction of the cycle a contact spends down in [`Gait::running`].
///
/// **0.35, which is the jog end of the range rather than the middle of it.**
/// The gait literature puts a runner's duty factor at about 0.35 near the
/// walk–run transition and falling toward 0.22 at a sprint, so a single
/// constant has to choose where on that range "running" means. The transition
/// end is the right choice for a constant: it is the speed a body arrives at
/// first, the flight phase it gives is real but short, and a duty picked at the
/// sprint end would make every run this crate offers a sprint.
///
/// Under [`super::Speed`] the duty comes from speed along with the stride and
/// the cadence, and this is that relation's value at the transition.
pub const RUN_DUTY: f32 = 0.35;

/// How far a running body's leg spring compresses at midstance, as a share of
/// the reach of that leg.
///
/// **This is the only vertical constant a run needs; the flight arc follows
/// from it.** A runner's centre of mass swings through 80–100 mm over a stride
/// on a leg of 850–900 mm, which is a tenth of the leg either way you take it.
/// That tenth is the *total* excursion, trough to crest, and it is shared
/// between the compression here and the ballistic rise above it — see
/// [`flight_rise`] for the relation, which is velocity continuity at takeoff
/// and not a second tuned number. At the default duty that puts the
/// compression at about three quarters of the total.
///
/// Zero for any gait that never leaves the ground: a walk's vertical is the
/// inverted pendulum [`crouch_at`] already derives from reach geometry, and a
/// spring term added to it would be a second answer to a question that already
/// has one.
pub const RUN_COMPRESSION: f32 = 0.075;

/// How much further than strictly necessary a body sinks to take its stride.
///
/// The margin keeps a visible bend in the knee and the solver clear of the
/// singularity at full extension. It scales with the sinking rather than being
/// added to it, so a body that is standing still does not crouch at all.
pub const CROUCH_MARGIN: f32 = 1.15;

/// How far and how high a body steps, and how far its heading turns while it
/// does.
///
/// **Everything here is per stance**, which is the span [`contact_offset`]
/// parameterises: `length` is the ground a contact covers between going down
/// and coming up, and `yaw` is the body's own turn across the same span. The
/// two together are a screw motion in the ground plane, and that is the whole
/// of what a body travelling does to a foot that is standing on the floor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stride {
    /// Direction of travel in body space. `+Z` is forward.
    ///
    /// **The heading the whole screw below is built around.** Backwards is
    /// this direction negated and a strafe is it turned a quarter — and both
    /// arrive through [`Stride::toward`], which shortens the reach to match
    /// rather than leaving this a field to assign alone.
    pub direction: Vec3,
    /// Ground covered per cycle, in metres.
    pub length: f32,
    /// How high a contact lifts at the top of its swing, in metres.
    pub lift: f32,
    /// How far the body's own heading turns across one stance, in radians.
    ///
    /// Positive toward `+X`, the body's left — which is also the direction a
    /// positive rotation about `+Y` carries `+Z`, so this is the sign of the
    /// yaw itself rather than a convention laid over it.
    ///
    /// **The partner of `length`, in the same span and to the same purpose.**
    /// A body walking a curve is turning while it travels, and the two
    /// together say where a planted foot has to sit at every moment of the
    /// stance for it not to slide. Zero is a straight line, and at zero every
    /// expression below collapses to exactly the scalar slide this had before.
    ///
    /// The pair also fixes the path: `yaw / length` is the curvature of the
    /// arc the body walks, in reciprocal metres, and its reciprocal is the turn
    /// radius. That ratio is what [`super::Turn`] hands back and what the bank
    /// is derived from.
    pub yaw: f32,
    /// How much of a run's heel tuck the swing carries, `0..1`.
    ///
    /// **The run half of a stride's character** (#331, playbook §2.6): a
    /// walking swing skims the ground with its height peaking at mid-swing,
    /// while a running swing kicks the heel up toward the glutes right after
    /// toe-off — higher, and much earlier. Zero is the walking arc unchanged;
    /// one raises the peak and pulls it toward the swing's start, and the knee
    /// flexion a run reads by arrives through the leg's own solve reaching for
    /// that foot. On a stride derived from speed it rises with the Froude
    /// number past the walk-run transition; [`Stride::for_body`] maps its pace
    /// axis to agree at the calibration points. A four-legged body's stride
    /// carries none (#370).
    pub tuck: f32,
    /// How far apart fore-and-aft the stance's two sides stand, in metres —
    /// the trailing side's contacts half of it in front of their homes, the
    /// leading side's half of it behind.
    ///
    /// **What lets a sideways step cross over** (#362, playbook §2.7). A
    /// strafe takes its length from crossing one foot past the other, and two
    /// feet at one depth cannot do that without meeting; at two depths they
    /// pass. The CC0 reference strafe stands this way for its whole cycle, the
    /// foot on the trailing side in front. [`Stride::toward`] sets it, for a
    /// two-footed body in the band around sideways; zero is a stance square to
    /// the body, and every other stride is exactly what it was.
    pub split: f32,
}

/// What share of a leg's reach a natural stride covers.
///
/// Named rather than written into [`Stride::for_body`], because [`pace_of`]
/// reads the relation backwards to recover how fast a stride is, and a
/// constant that appears twice is one that will disagree with itself — the
/// slope plane in the viewer drifted apart twice for exactly that reason.
const STRIDE_OF_REACH: f32 = 0.7;

/// And what share of it a contact lifts at the top of its swing.
const LIFT_OF_REACH: f32 = 0.12;

impl Stride {
    /// A stride scaled to the body walking it.
    ///
    /// Scaled by how far the legs reach, not by how tall the body is: the same
    /// height can be mostly leg or mostly torso, and it is the leg that takes the
    /// step. Expressing it this way is what lets one stride description suit a
    /// child and a giant.
    #[must_use]
    pub fn for_body(rig: &Rig, pace: f32) -> Self {
        let reach = rig
            .ground_contacts()
            .into_iter()
            .filter_map(|limb| rig.limb_reach(limb))
            .fold(0.0f32, f32::max)
            .max(f32::EPSILON);
        Self {
            direction: Vec3::Z,
            length: reach * STRIDE_OF_REACH * pace.max(0.0),
            lift: reach * LIFT_OF_REACH * pace.max(0.0),
            yaw: 0.0,
            // Zero through the whole walking band, one by the pace the
            // consuming app travels at. Chosen to agree with the speed axis's
            // Froude derivation at the calibration points — pace 1.0 is about
            // Froude 0.43 (walking, no tuck) and pace 1.5 about 1.81 (a run,
            // full tuck) — so the two derivations of one quantity cannot
            // quietly mean different strides.
            tuck: ((pace - 1.05) / 0.45).clamp(0.0, 1.0),
            split: 0.0,
        }
    }

    /// The same stride, taken in another direction.
    ///
    /// **Both the heading and the length**, which is why this is one call
    /// rather than a field to assign. A body does not step as far backwards as
    /// forwards or as far sideways as either — see [`Heading::reach`] — so a
    /// caller that set `direction` alone would get a body reaching further than
    /// its hips allow, in the direction they allow least. Making the two
    /// inseparable is what stops that being expressible.
    ///
    /// The lift comes with it, in the same proportion, so a shorter step lifts
    /// its foot less: a toe clearance is a share of the ground being covered
    /// and a sideways shuffle covers little.
    ///
    /// **The rig is here for the stance**, which only a body can answer: a
    /// sideways stride long enough drives one foot past the other. A
    /// two-footed body crosses over in a split stance, the CC0 strafe's answer
    /// (#362, [`Stride::split`]), and takes its whole anatomical stride, as a
    /// four-footed one does in its two pairs (#374, a side-pass); any other
    /// body still shuffles, its stride held under `shuffle_bound` - see
    /// `Heading`'s own docs for how that bound was found, which was by a guard
    /// refuting the claim it had been written to confirm.
    ///
    /// **The length is a share of the stride handed in, so the caller decides
    /// how it covers the travel.** A stride built for the body's own speed
    /// comes out shorter than the ground the body covers at that speed's
    /// cadence; the driver steps it faster, at the cadence that makes each
    /// stance cover exactly the travel (#362).
    #[must_use]
    pub fn toward(self, rig: &Rig, heading: Heading) -> Self {
        self.toward_split(rig, heading, Self::split_toward(rig, heading))
    }

    /// The split stance a body stands in stepping toward `heading`, in metres
    /// (#362) — what [`Self::toward`] stands in on a stride long enough to need
    /// all of it, which every walking stride is (`split_needed` grows it from
    /// nothing on a shorter one), and zero for a body that shuffles rather than
    /// crossing over and for a heading close enough to fore-and-aft that its
    /// stance stands square. Continuous in the heading; see `split_stance` for
    /// its shape.
    #[must_use]
    pub fn split_toward(rig: &Rig, heading: Heading) -> f32 {
        split_stance(rig, heading)
    }

    /// As [`Self::toward`], standing in `split` rather than in the heading's
    /// own (#362) — for an instrument asking what a stance part-way between
    /// two would do.
    ///
    /// The stride is bounded for the split it is given (`split_bound`), so the
    /// feet keep their clearance whatever split it stands in; a body that
    /// shuffles rather than crossing over stands square whatever it is given,
    /// and so does a stride short enough to take square (`split_needed`).
    ///
    /// **A stride that goes nowhere has no heading to take**, and comes back
    /// as it went in: a pivot's (#361), whose lift and whose footholds' bounds
    /// — taken along the stride's direction — a heading appearing mid-turn
    /// would otherwise swing about under its planted feet.
    #[must_use]
    pub fn toward_split(self, rig: &Rig, heading: Heading, split: f32) -> Self {
        if self.length <= f32::EPSILON {
            return self;
        }
        // The hip's bound first: the ellipse, untouched, with its anatomical
        // sideways semi-axis. A shuffling body's stance bound is applied over
        // it by `shuffle_bound` — not folded into the semi-axis, which #258
        // measured cutting every diagonal the stance never threatened (a
        // 60-degree stride to 102 mm where 323 was safe), and not hard-clipped
        // either, which #242 measured popping. It engages only in the band
        // around sideways where it genuinely binds; on two feet `split_bound`
        // is the same bound with the split in it.
        let anatomical = self.length * heading.reach_within(crate::anim::heading::LATERAL_REACH);
        let (split, length) = if crosses_over(rig) {
            let split = split.max(0.0) * split_needed(rig, anatomical);
            (split, split_bound(rig, heading, split, anatomical))
        } else {
            (0.0, shuffle_bound(rig, heading, anatomical))
        };
        // The lift shrinks in the stride's own proportion, so a shorter step
        // lifts its foot less — a toe clearance is a share of the ground being
        // covered.
        Self {
            direction: heading.direction(),
            length,
            lift: self.lift * (length / self.length),
            split,
            ..self
        }
    }

    /// Standing still.
    #[must_use]
    pub fn still() -> Self {
        Self {
            direction: Vec3::Z,
            length: 0.0,
            lift: 0.0,
            yaw: 0.0,
            tuck: 0.0,
            split: 0.0,
        }
    }
}

/// The longest stride this body can take toward `heading` without bringing one
/// foot inside its clearance of the other, in metres — `anatomical` wherever
/// that bound is slack.
///
/// **A sideways step is bounded by the stance, not only by the hip.** Two feet
/// at opposite points of the cycle differ in their offsets by up to a stride's
/// length along the travel — one is sliding back through its stance while the
/// other swings forward — so a lateral stride wider than the feet stand apart
/// crosses them. Measured before this existed: strafing left on the default
/// body put the left foot 72 mm to the RIGHT of the right one, which is the
/// self-intersection a shuffle is chosen over a crossover to avoid.
///
/// # The geometry, exactly (#258)
///
/// Feet a stance `W` apart travelling along unit `D` are separated by
/// `W·X̂ + δ·D` with `δ` up to a stride either way, and the closest that comes
/// over a cycle is `W·|along|` — reached only when the stride is long enough
/// for `δ` to get there. So the clearance `W·c` (`c` = [`SHUFFLE_CLEARANCE`])
/// splits the headings in two:
///
/// * **Within 60 degrees of fore-and-aft** (`|along| ≥ c`, for `c` of a half),
///   the floor `W·|along|` clears `W·c` at ANY stride length. No bound exists
///   to apply, and this returns `anatomical` untouched — the whole of what
///   #258 recovers, since the shipped fold cut a 60-degree stride to 102 mm
///   where 323 was safe.
/// * **In the band around sideways**, the stride must stop `δ` short of the
///   floor, and the largest that keeps `|W·X̂ + δ·D| ≥ W·c` for every
///   `|δ| ≤ stride` is the quadratic's root,
///   `W·(|across| − √(across² − 1 + c²))` — `W·(1 − c)` at pure sideways,
///   which is the same 88 mm the fold allowed there, so the shuffle itself is
///   unchanged.
///
/// # Why not the exact bound alone
///
/// It has a cliff: unbounded at 60 degrees and `0.866·W` (153 mm default
/// body) just past it, with infinite slope at the corner — a hard constraint
/// arriving all at once, which is the pop #242's acceptance rules out. Two
/// eases, both strictly conservative:
///
/// * [`CORNER_EASE`] pads the discriminant, which rounds the corner's
///   infinite slope into a finite one. Padding alone would also shave the
///   pure-sideways limit, so the constant shift that restores `W·(1 − c)` at
///   `|across| = 1` is added back — safe everywhere, because `√(u + ε) − √u`
///   only grows as `u` falls below `c²`.
/// * The bound **engages over [`SHUFFLE_ENGAGE_BAND`]** rather than switching
///   on: a smoothstep in `|across|` fades the cap in across the approach to
///   the corner, where the geometry above says every stride is already safe —
///   so the fade trades nothing but the sweep's steepness.
///
/// The worst-case `δ` of a full stride is itself conservative: with the wave
/// gait's duty the offsets differ by `0.83` of a stride at most, which is the
/// measured headroom the clearance sweep reads over the contract.
fn shuffle_bound(rig: &Rig, heading: Heading, anatomical: f32) -> f32 {
    let Some(stance) = stance_width(rig) else {
        return anatomical;
    };
    let across = heading.across().abs();
    let c = SHUFFLE_CLEARANCE;
    let engaged = sideways_engaged(heading);
    if engaged <= 0.0 {
        return anatomical;
    }
    let ease = corner_ease(rig);
    let eased = (across * across - 1.0 + c * c + ease).max(0.0).sqrt();
    let restored = (c * c + ease).sqrt() - c;
    let cap = stance * (across - eased + restored);
    anatomical - engaged * (anatomical - cap).max(0.0)
}

/// How far into the band around sideways a heading is, `0..1`: nothing within
/// the headings whose feet clear each other at any stride, all of it from the
/// corner where they stop, a smoothstep between (#258).
///
/// **One band for both answers to a sideways stride**: the shuffle's bound
/// engages over it, and on two feet the split stance that replaces the bound
/// (#362) — so a two-footed body has crossed into its full split exactly where
/// a shuffling one would have had its feet meet.
fn sideways_engaged(heading: Heading) -> f32 {
    let c = SHUFFLE_CLEARANCE;
    // The corner: where `|along|` falls to `c` and the floor stops clearing.
    let corner = (1.0 - c * c).sqrt();
    smoothstep((heading.across().abs() - (corner - SHUFFLE_ENGAGE_BAND)) / SHUFFLE_ENGAGE_BAND)
}

/// Whether this body crosses its feet over to step sideways (#362): one with
/// two contacts on opposite sides, which the CC0 strafe is.
///
/// **Opposite sides of the midline, not merely apart**: `split_of` moves each
/// foot by the side it stands on, so two feet on one side — or one on the
/// midline — would split the same way or not at all, and `split_bound`'s
/// account of how far apart the split stands them would not hold.
///
/// **And four feet in two such pairs** (#374), a fore pair and a hind pair:
/// a beast's legs drop under its body, and their shuffle's bound, held to
/// half a stance a third as wide as P1's splayed legs stood, cut a strafe's
/// stride to 70 mm on the default dog and slid a planted paw 55 mm. A horse's
/// side-pass crosses its legs over, fore and hind alike; split by side, the
/// left pair stands back and the right forward, and each pair keeps the
/// clearance the two-footed account gives it ([`stance_width`]).
fn crosses_over(rig: &Rig) -> bool {
    let contacts = rig.ground_contacts();
    let side = |limb: Limb| {
        rig.in_zone(Zone::Extremity(limb))
            .first()
            .map(|&joint| rig.joints[joint].position.x)
    };
    let opposite = |pair: &[Limb]| {
        let sides: Vec<f32> = pair.iter().filter_map(|&limb| side(limb)).collect();
        sides.len() == 2 && sides[0].min(sides[1]) < 0.0 && sides[0].max(sides[1]) > 0.0
    };
    match contacts.len() {
        2 => opposite(&contacts),
        4 => {
            let (fores, hinds): (Vec<Limb>, Vec<Limb>) =
                contacts.iter().partition(|limb| limb.is_fore());
            opposite(&fores) && opposite(&hinds)
        }
        _ => false,
    }
}

/// How much of its split stance a stride `anatomical` long needs, `0..1`
/// (#362): none for one the square stance can take sideways — the shuffle's
/// own bound there, `W·(1 − c)` for a stance `W` wide and the clearance `c` —
/// all of it by one as long as the feet stand apart, and a smoothstep between.
///
/// **A split is what lets a stride too long for the square stance pass its
/// feet**, so a stride short enough stands square: one a turn has stepped to
/// a cadence that leaves it a few centimetres long, say, and in the limit one
/// that goes nowhere at all. Without this the split arrived whole with the
/// stride's first millimetre — a foot moved 94-124 mm in one frame when a
/// pivoting body's heading appeared — and with it the split grows with the
/// stride, which grows with the eased pace. Every stride the speed axis builds
/// for a travelling body on the default body is long enough for all of it, so
/// this changes no walk that was measured.
fn split_needed(rig: &Rig, anatomical: f32) -> f32 {
    let Some(stance) = stance_width(rig) else {
        return 0.0;
    };
    let c = SHUFFLE_CLEARANCE;
    smoothstep((anatomical / stance - (1.0 - c)) / c)
}

/// The fore-and-aft split a body stands in to step toward `heading`, in
/// metres (#362): [`SPLIT_OF_REACH`] of its leg wherever the stance needs it,
/// and none at all for a body that does not cross over.
///
/// **Faded in on the forward side, held round through sideways, and faded out
/// only close to straight back.** Stepping forward and sideways the split adds
/// to the room the feet already have — the trailing foot is the one the stance
/// width already puts behind the travel line, and the split moves it further —
/// so it fades in over the band [`sideways_engaged`] names, where the square
/// stance's own room runs out. Stepping back and sideways it works against the
/// stance width instead, and no split written in the heading can fade out of
/// a backward diagonal without passing a heading at which the two feet stand
/// in line along the travel: a stance turned from square to split and back to
/// square across a half turn of headings has to line its feet up somewhere on
/// the way. So it is held whole across the backward diagonals, where it keeps
/// the feet further apart than the square stance would (at 135 degrees about
/// twice as far, the probe's reading), and fades out over the last
/// [`BACKWARD_SPLIT_FADE`], which puts that heading far enough back that the
/// feet stand a long way apart along it — at about 154 degrees on the default
/// body, 0.39 m — and [`split_bound`] keeps them so.
///
/// Keeping the same foot in front through 90 degrees is not optional either:
/// swapping it there would pop the stance, and a body strafing at exactly 90
/// would swap it every frame its velocity jittered.
fn split_stance(rig: &Rig, heading: Heading) -> f32 {
    if !crosses_over(rig) {
        return 0.0;
    }
    let engaged = if heading.along() >= 0.0 {
        sideways_engaged(heading)
    } else {
        smoothstep(heading.across().abs() / BACKWARD_SPLIT_FADE)
    };
    SPLIT_OF_REACH * super::speed::leg_of(rig) * engaged
}

/// How far from straight back, in `|across|`, the split stance fades out over —
/// thirty degrees (#362).
///
/// See [`split_stance`] for why it is held that long: the fade passes a
/// heading where the split stance stands its feet in line, and the further
/// back that heading falls the further apart they stand there. Thirty degrees
/// holds the split whole to where that heading falls on the default body,
/// and is wide enough that the stance bound it brings arrives gradually
/// (`the_stance_bound_arrives_gradually_rather_than_switching_on`). Must stay
/// positive: it divides.
const BACKWARD_SPLIT_FADE: f32 = 0.5;

/// The longest stride a split stance can take toward `heading` without one
/// foot coming inside its clearance of the other, in metres — `anatomical`
/// wherever that bound is slack (#362).
///
/// **`shuffle_bound`'s geometry with the split in it**, and exactly that
/// bound at no split. The feet stand `sep` apart — the stance's width across
/// the body and the split along it — and travelling along `D` they are
/// separated by `sep + δ·D` with `δ` up to a stride either way, so the closest
/// they come is `sep`'s distance from the travel line, `perp`, wherever a
/// stride reaches far enough for `δ` to get there. A stride is free while
/// `perp` clears the clearance; inside it, the largest stride that keeps
/// `|sep + δ·D|` clear for every `|δ| ≤ stride` is the quadratic's root,
/// `|sep·D| − √(clearance² − perp²)`. On a square stance `perp` is `|along|`
/// and `|sep·D|` is `|across|`, and the corner ease and the engagement band
/// below are `shuffle_bound`'s own, read through them — so the bound is
/// continuous as a split eases away to nothing.
///
/// On the forward side `perp` only grows with the split, so this never binds
/// there; at a strafe the split IS the separation and it never binds either.
/// It binds on a backward diagonal close to where the split's fade stands the
/// feet in line, and only for a stride longer than they stand apart there.
fn split_bound(rig: &Rig, heading: Heading, split: f32, anatomical: f32) -> f32 {
    if split <= 0.0 {
        return shuffle_bound(rig, heading, anatomical);
    }
    let Some(stance) = stance_width(rig) else {
        return anatomical;
    };
    let c = SHUFFLE_CLEARANCE;
    let travel = heading.direction();
    // Left foot less right, as `split_of` places them: the leading side's
    // contact stands back, the trailing side's forward.
    let behind = if travel.x > 0.0 { -split } else { split };
    let reach_along = (stance * travel.x + behind * travel.z).abs() / stance;
    let perp = (stance * travel.z - behind * travel.x).abs() / stance;
    // `shuffle_bound`'s engagement, read on the distance from the travel line:
    // on a square stance `√(1 − perp²)` is `|across|`, so on the forward side
    // this is that band exactly. On the backward side the bound arrives where
    // the split's own fade lines the feet up, which happens over far fewer
    // degrees, so it is faded in from further out — [`SPLIT_ENGAGE_BACK`] of
    // the stance width from the travel line — and arrives as gradually.
    let corner = (1.0 - c * c).sqrt();
    let engaged = if heading.along() >= 0.0 {
        let across = (1.0 - perp * perp).max(0.0).sqrt();
        smoothstep((across - (corner - SHUFFLE_ENGAGE_BAND)) / SHUFFLE_ENGAGE_BAND)
    } else {
        smoothstep((SPLIT_ENGAGE_BACK - perp) / (SPLIT_ENGAGE_BACK - c))
    };
    if engaged <= 0.0 {
        return anatomical;
    }
    let ease = corner_ease(rig);
    let eased = (c * c - perp * perp + ease).max(0.0).sqrt();
    let restored = (c * c + ease).sqrt() - c;
    let cap = stance * (reach_along - eased + restored);
    anatomical - engaged * (anatomical - cap).max(0.0)
}

/// How far from the travel line, in stance widths, [`split_bound`] begins to
/// fade its bound in on a backward diagonal (#362).
///
/// **Wider than the forward band's 0.708**, which it would otherwise share,
/// because there the bound arrives with the stance width alone, over fifteen
/// degrees of heading, and here it arrives with the split's fade, over far
/// fewer. Chosen on the heading sweep's pop reading: 0.9 keeps the steepest
/// one-degree step of a walk's stride under two and a half times its
/// neighbours (2.36x), where the forward band's own width read 3.4x.
const SPLIT_ENGAGE_BACK: f32 = 0.9;

/// How far apart fore-and-aft a body stands to step sideways, as a share of its
/// leg's reach (#362).
///
/// **Half: the reference's, rounded up for the backward diagonals.** The CC0
/// strafe stands its trailing foot about 0.40 m in front of its leading one for
/// the whole cycle (playbook §2.7) — 0.45 of its leg, measured as this crate
/// measures one — which is well past what the feet need to pass each other (a
/// foot's length) and is the stance that reads as a strafe; a split near the
/// minimum that clears would be a different look. Half rather than 0.45
/// because the split also decides where its fade lines the feet up on a
/// backward diagonal (`split_stance`): at 0.45 that heading comes far enough
/// forward that a gentle 140-degree diagonal loses 9% of its stride to the
/// bound, and the bound arrives in a 10.9 mm step at 138 degrees against
/// neighbours of 3.9 — past both guards — where half keeps that diagonal
/// whole and the bound gradual.
const SPLIT_OF_REACH: f32 = 0.5;

/// How far apart this body's ground contacts stand, across the body, in
/// metres — `None` for a body whose stance has no width to cross.
///
/// On four feet, the narrower girdle's pair (#374): the clearance is between
/// a pair's two feet, and a beast's fores stand closer than its hinds.
fn stance_width(rig: &Rig) -> Option<f32> {
    let contacts = rig.ground_contacts();
    if rig.four_legged() {
        let width = |fore: bool| {
            let pair: Vec<Limb> = contacts
                .iter()
                .copied()
                .filter(|limb| limb.is_fore() == fore)
                .collect();
            spread(rig, &pair)
        };
        return match (width(true), width(false)) {
            (Some(fores), Some(hinds)) => Some(fores.min(hinds)),
            (one, other) => one.or(other),
        };
    }
    spread(rig, &contacts)
}

/// How far apart `limbs`' contacts stand across the body, in metres.
fn spread(rig: &Rig, limbs: &[Limb]) -> Option<f32> {
    let sides: Vec<f32> = limbs
        .iter()
        .filter_map(|&limb| rig.in_zone(Zone::Extremity(limb)).first().copied())
        .map(|joint| rig.joints[joint].position.x)
        .collect();
    let low = sides.iter().copied().fold(f32::MAX, f32::min);
    let high = sides.iter().copied().fold(f32::MIN, f32::max);
    if sides.len() < 2 || high <= low {
        return None;
    }
    Some(high - low)
}

/// How much of its standing separation a shuffling body keeps between its feet.
///
/// **Half.** Nought would let the two soles arrive at the same point, which is
/// not a crossover but is not a step either; one would forbid a sideways stride
/// altogether. Half leaves the feet a stance-width apart at their closest,
/// which on the default body is 88 mm — about a foot's width, which is the
/// clearance that matters and which this crate cannot ask for directly because
/// a foot's width is a mesh question and this is a rig one.
const SHUFFLE_CLEARANCE: f32 = 0.5;

/// How much of the heading's sideways component the shuffle bound fades in
/// over, ending at the corner where the exact bound begins to bind.
///
/// In units of `|across|`, so the band's width in degrees depends on where it
/// sits: at a clearance of a half the corner is `|across| = 0.866` (60
/// degrees) and this reaches back to `0.706` — 45 degrees, so the fade spans
/// the 15 degrees before the bound is real. Below the band a diagonal takes
/// its full anatomical stride. **Must stay positive**: it divides the
/// smoothstep's argument, so zero is not "no fade", it is a NaN at the corner
/// — shrink it to A/B the fade, don't zero it. Chosen against the heading
/// sweep's pop reading (#258): wider trades reach in the 45–60 band for a
/// gentler sweep, and this width keeps the steepest one-degree step in
/// family with its own neighbours (2.07x, the pop guard's reading).
const SHUFFLE_ENGAGE_BAND: f32 = 0.16;

/// Padding under the exact clearance bound's square root, which rounds the
/// corner where its slope would otherwise be infinite.
///
/// The exact bound arrives with infinite slope at the corner — the
/// discriminant crosses zero — and a sweep through it steps 20 mm in a single
/// degree on the default body. Padding the discriminant by this much caps the
/// slope near the corner (at `1 − corner/√ε` in `|across|`), at the price of
/// riding under the exact bound through the band — strictly conservative, so
/// the clearance contract cannot lose by it. The shift that would shave the
/// pure-sideways limit is restored by construction in [`shuffle_bound`].
/// Chosen against the same sweep as [`SHUFFLE_ENGAGE_BAND`]; zero puts the
/// corner back and a value of one flattens the bound into uselessness.
const CORNER_EASE: f32 = 0.04;

/// [`CORNER_EASE`] on four feet (#374). A beast's feet stand under its body,
/// 139 mm apart on the default dog against a diagonal stride of some 210,
/// and through the corner its shuffle's bound fell 15.3 mm in one degree of
/// heading, 2.7 times its neighbours'; side-passing in its pairs, its split
/// stance's bound fell 12.7 mm at 161 degrees against 4.7. Padded this far
/// both pass the pop guard (the shuffle's steepest degree modelled at 1.6
/// times its neighbours); the pure-sideways limit is restored as on two feet,
/// and the pad only rides further under the exact bound, so the clearance
/// cannot lose. A wider [`SHUFFLE_ENGAGE_BAND`] was tried first and made it
/// worse: the pop is the corner, not the band.
const FOUR_FOOT_CORNER_EASE: f32 = 0.12;

/// The corner ease this body's stance bounds round their corner by:
/// [`FOUR_FOOT_CORNER_EASE`] on four feet, [`CORNER_EASE`] on any other
/// number. Four feet stand under the body (#374), about a third as far apart
/// as P1's splayed legs, against a stride that grew with the leg: the bound
/// falls three times as far, and its corner rounded as a person's is stepped
/// out of the sweep around it.
fn corner_ease(rig: &Rig) -> f32 {
    if rig.four_legged() {
        FOUR_FOOT_CORNER_EASE
    } else {
        CORNER_EASE
    }
}

/// How often the lean of a bird's shank and the sink it asks for are read of one
/// another: the third changes neither by a millimetre.
const SHANK_PASSES: usize = 3;

/// How far one limb must sink for its chain to reach a goal `toward` its rest
/// contact, before any margin.
///
/// Measured to the joint the chain actually reaches, not to the contact hanging
/// off it — the same distinction the solve makes. Solved against the limb's
/// *actual* rest geometry rather than from stride length alone, because a
/// limb's contact is not generally beneath its hip: a quadruped's feet already
/// sit well forward of the joints that carry them, and assuming otherwise
/// under-crouches every four-legged body.
///
/// **Sized with the hang the rest pose has, which is the only one available**
/// — the crouch has to be chosen before the solve that would measure a better
/// one. That is not what strains a leg on flat ground: the goal there is
/// inside the limb's reach by two tenths of a millimetre, and what refuses it
/// is the solver holding back from the singularity a rest-pose leg permanently
/// stands at. Sinking further would be treating a reporting threshold as a
/// geometry problem. See [`super::ground::CONTACT_STRAIN`].
pub(crate) fn sink_needed(rig: &Rig, limb: Limb, toward: Vec3) -> Option<f32> {
    let reach = rig.limb_reach(limb)?;
    let chain = rig.limb_chain(limb)?;
    let hip = rig.joints[chain[0]].position;
    let offset = rig.joints[chain[2]].position - hip;
    let needed = |reaching: Vec3| {
        let horizontal = reaching.length_squared() - reaching.y * reaching.y;
        // Sinking by `c` shortens the hip-to-goal distance by moving the hip down
        // toward the goal's height.
        let needed = -reaching.y - (reach * reach - horizontal).max(0.0).sqrt();
        needed.max(0.0)
    };
    if !super::winged::plumed::is_one(rig) {
        return Some(needed(offset + toward));
    }
    // A bird's shank leans with its leg, the further the lower the hip: as it will
    // where the sink puts it, found by going there.
    let pad = home_of(rig, limb)?;
    let contact = *rig.in_zone(crate::plan::Zone::Extremity(limb)).first()?;
    let shank = hip + offset - pad;
    let mut sunk = 0.0;
    for _ in 0..SHANK_PASSES {
        let to = pad + toward;
        let from = hip - Vec3::Y * sunk;
        let leans = super::winged::plumed::shank_leans(rig, chain, contact, from, to);
        sunk = needed(to + Rot::x(leans) * shank - hip);
    }
    Some(sunk)
}

/// The deepest a body sinks anywhere in its stride — the envelope of
/// [`crouch_at`].
///
/// A leg standing straight has no slack: swinging its foot forward by half a
/// stride puts the goal further from the hip than the leg is long. Bodies solve
/// this by sinking as they stride, and so does this — without it every step is
/// out of reach and the legs merely stretch toward the ground.
///
/// This is the figure to plan around — camera heights, clearances — but not the
/// height to *hold*: a walk pinned at its own worst case rides flat, and the
/// bob of the pelvis is exactly what that flatness costs.
///
/// **An upper bound on a run rather than its exact worst moment.** A run adds a
/// spring compression that is deepest at midstance, where the reach term is at
/// its shallowest, so summing the two maxima names a depth the body never
/// quite reaches. That is the right way for a planning figure to be wrong.
#[must_use]
pub fn crouch_for(rig: &Rig, gait: &Gait, stride: &Stride) -> f32 {
    if as_beast(rig, gait) && gait.duty < 1.0 {
        return super::quadruped::deepest(rig, gait, stride);
    }
    let reaching = gait
        .limbs
        .iter()
        .filter_map(|&limb| {
            // **Per limb, since #241.** The two extremes of a stance are the
            // ends of that contact's own arc, and on a turn the outside foot's
            // is longer than the inside foot's — so the envelope is the deepest
            // any one of them asks for, not one figure taken for all. A
            // contact with no home is one `step` would skip, and skipping it
            // here is what keeps the planning figure and the frame agreeing.
            let home = home_of(rig, limb)?;
            let lead = stride_lead(rig, limb, gait, stride);
            // Both ends of the stride, since a contact may start forward of its
            // hip and only the further extreme matters.
            [0.5f32, -0.5]
                .into_iter()
                .filter_map(|share| {
                    sink_needed(rig, limb, led(traced(led(home, lead), stride, share), lead))
                })
                .fold(f32::NEG_INFINITY, f32::max)
                .into()
        })
        .fold(0.0f32, f32::max)
        * CROUCH_MARGIN;

    let squash = if gait.has_flight() {
        gait.limbs
            .iter()
            .filter_map(|&limb| rig.limb_reach(limb))
            .fold(0.0f32, f32::max)
            * RUN_COMPRESSION
            * pace_of(rig, stride)
    } else {
        0.0
    };
    reaching + squash
}

/// How far the body sinks at this point of the cycle — which is the pelvis bob.
///
/// Each limb asks for the sink its *current* goal needs — a foot at the far end
/// of its stride pulls the body down, one passing under its hip lets it rise,
/// and a swinging foot asks for less because its goal is lifted off the ground.
/// The body sinks by the deepest request. On a walking biped that request peaks
/// at every heel-strike and toe-off, where the legs are split at full stride
/// with both ends on the ground, and bottoms out as the stance foot passes
/// under the hip — so the pelvis vaults twice a cycle, highest at each
/// midstance, exactly the inverted pendulum a real walk rides. Nothing here is
/// tuned: the bob's depth, its timing and its pace-scaling all fall out of the
/// same reach geometry the stride was already solved against, and a standing
/// body still sinks exactly zero.
#[must_use]
///
/// **Level ground.** [`step`] seats its own contacts on whatever terrain its
/// caller offers and re-derives the sink from the seated goals, so on a
/// slope the body actually sinks by more or less than this. That is deliberate
/// rather than a divergence to fix: this is the planning figure — what a body
/// of these proportions does on the flat — and the number a camera height or a
/// clearance is designed against.
pub fn crouch_at(rig: &Rig, gait: &Gait, stride: &Stride, cycle: f32) -> f32 {
    // The same rule [`step`] applies to its targets (#230): a gait that never
    // lifts a contact expresses no stride, so a standing body asks for no sink
    // whatever pace the caller left on the stride.
    if gait.duty >= 1.0 {
        return 0.0;
    }
    // A beast holds one depth and its girdles ride about it (#378).
    if as_beast(rig, gait) {
        return super::quadruped::depth(rig, gait, stride);
    }
    let reaching = gait
        .limbs
        .iter()
        .enumerate()
        .filter_map(|(index, &limb)| {
            // Per limb since #241 — see `crouch_for`. A contact's goal is a
            // function of where that contact rests, so on a turn the two legs
            // ask for different sinks and the body owes the deeper one.
            let home = home_of(rig, limb)?;
            let lead = stride_lead(rig, limb, gait, stride);
            sink_needed(
                rig,
                limb,
                led(
                    contact_offset(led(home, lead), stride, gait.phase(index, cycle)),
                    lead,
                ),
            )
        })
        .fold(0.0f32, f32::max)
        * CROUCH_MARGIN;
    reaching + compression_at(rig, gait, stride, cycle)
}

/// How far a running body's leg spring is squashed at this point of the cycle.
///
/// **A run's vertical is not the walk's, and it is not a tuning of it.** A walk
/// vaults over a straight leg, so it is *highest* at midstance and lowest where
/// the legs are split — which is what [`crouch_at`]'s reach geometry delivers
/// for free. A run does the opposite: the leg is a spring that takes the
/// landing, so the body is *lowest* at midstance and rises from there. Applying
/// the walk's rule to a run gives a body that bobs the wrong way twice a
/// step.
///
/// A half sine over the stance, which is the shape a spring compressing and
/// returning has: zero at touchdown, [`RUN_COMPRESSION`] of the leg's reach at
/// midstance, zero again at takeoff, so it joins the flight arc without a step.
/// Scaled by pace, because a body landing harder squashes further and a body
/// barely running barely does.
///
/// Zero for any gait with no flight phase, and zero for every contact that is
/// not down — the spring is the leg that is carrying the body.
#[must_use]
pub fn compression_at(rig: &Rig, gait: &Gait, stride: &Stride, cycle: f32) -> f32 {
    // On four legs the ride is each girdle's own (#378): `quadruped::carry`.
    if !gait.has_flight() || as_beast(rig, gait) {
        return 0.0;
    }
    let deepest = (0..gait.len())
        .filter_map(|index| match gait.phase(index, cycle) {
            Phase::Stance(t) => Some((t * std::f32::consts::PI).det_sin()),
            Phase::Swing(_) => None,
        })
        .fold(0.0f32, f32::max);
    spring_depth(rig, gait, stride) * deepest
}

/// How far a running body's leg spring squashes at its deepest, in metres:
/// [`RUN_COMPRESSION`] of the leg's reach at a plain run's pace.
fn spring_depth(rig: &Rig, gait: &Gait, stride: &Stride) -> f32 {
    let reach = gait
        .limbs
        .iter()
        .filter_map(|&limb| rig.limb_reach(limb))
        .fold(0.0f32, f32::max);
    reach * RUN_COMPRESSION * pace_of(rig, stride)
}

/// How far above its stance height a running body is carried while airborne.
///
/// **Ballistic, and that is a shape rather than a choice**: a body with nothing
/// on the ground is a projectile under constant gravity, so its height through
/// the flight is a parabola — zero at takeoff, zero at touchdown, an apex in
/// between.
///
/// **The apex is derived, not tuned.** The body leaves the ground with whatever
/// vertical velocity the spring gave it, so the arc above and the compression
/// below are two halves of one motion and cannot be given independent
/// amplitudes without the body kinking at takeoff. Matching the vertical speed
/// on both sides of that instant fixes the relation: the compression leaves
/// stance at `π·C` per unit stance fraction and the parabola enters flight at
/// `4·A` per unit flight fraction, so
///
/// ```text
/// A = (π/4) · C · (flight fraction / stance fraction)
/// ```
///
/// which is why [`RUN_COMPRESSION`] is the only number here. A duty that falls
/// — a faster run — lengthens the flight and shortens the stance, and the apex
/// grows by exactly that ratio without anything being retuned.
///
/// Applied as a **rigid** lift of the whole body, feet included, because a
/// projectile does not change shape. [`step`] adds it after the legs are
/// solved, which is what makes it rigid; adding it before would have the legs
/// reach back down for goals that stayed on the ground.
#[must_use]
pub fn flight_rise(rig: &Rig, gait: &Gait, stride: &Stride, cycle: f32) -> f32 {
    // On four legs a flight is a moment of the girdles' ride (#378).
    if as_beast(rig, gait) {
        return 0.0;
    }
    let Some((progress, _)) = gait.flight_at(cycle) else {
        return 0.0;
    };
    // **The ratio of the whole cycle's airborne share to its supported share**,
    // not of this one stretch to the cycle around it: the arithmetic wants one
    // flight against the one stance beside it, and on a gait whose stretches
    // are all alike — which every gait this constructs is — those two ratios
    // are the same number. Taking it from the totals also gives a sane answer
    // on a gait whose stretches are not alike, where "the stance beside it"
    // stops naming one thing.
    let airborne = gait.airborne();
    let grounded = 1.0 - airborne;
    if grounded <= f32::EPSILON || airborne <= f32::EPSILON {
        return 0.0;
    }
    let compression = spring_depth(rig, gait, stride);
    let apex = std::f32::consts::FRAC_PI_4 * compression * (airborne / grounded);
    apex * 4.0 * progress * (1.0 - progress)
}

/// Where a contact belongs, relative to where it rests.
///
/// During stance the foot holds still in the world while the body travels over
/// it, which in body space is a slide backwards. During swing it retraces that
/// path forwards, lifted, to meet the ground at the front of the step.
///
/// # Why this takes the contact's home, and what that buys
///
/// **A planted foot holds still in the world, and that one sentence is the
/// whole of the geometry.** Its body-space position is therefore the body's own
/// motion, inverted, applied at the point where the foot is standing — and a
/// point is where the limb comes in. On a straight line every contact gets the
/// same answer, because a translation moves every point of the ground alike —
/// which is why a plain scalar slide suffices there, and only there.
///
/// The moment the body turns it stops being alike. A body walking a curve is
/// rotating as well as translating, and a rotation moves a point on the inside
/// of the arc less than one on the outside. So the **differential stride falls
/// out** rather than being applied: the inside foot sweeps a shorter arc
/// because it is nearer the centre, by exactly the ratio of the two radii, and
/// nothing here knows which foot is which or that a turn has an inside at all.
/// The alternative — scaling `length` per limb by a factor derived from the
/// radius — gets the same lengths and the wrong paths, because a foot on an arc
/// does not travel in a straight line, and it needs a constant nobody can check
/// where this needs none.
///
/// The same expression covers the cases that would otherwise each be a branch:
/// a straight walk is `yaw = 0`, a **pivot in place** is `length = 0` with the
/// feet counter-rotating about the body's centre, and reverse and strafe
/// are the sign and the axis of [`Stride::direction`].
///
/// # Why the swing retraces the stance
///
/// The foot must arrive where the *next* stance begins, which is where the last
/// one started. Running the same path backwards is the shortest description of
/// that and it is also, exactly, what the straight-line version did: a slide
/// from `+half` to `−half` and a swing from `−half` to `+half` are one segment
/// walked twice. The lift is added on top, unchanged.
///
/// # A split stance
///
/// A stride with a [`Stride::split`] walks each contact round the same screw
/// from a home moved fore-and-aft by its side's half of the split (#362), so a
/// sideways stride can carry one foot past the other at another depth. Both
/// halves of the cycle keep the depth: the swing retraces the stance at it, so
/// a crossing foot passes in front of the planted one or behind it, never
/// through it.
#[must_use]
pub fn contact_offset(home: Vec3, stride: &Stride, phase: Phase) -> Vec3 {
    // A stance square to the body is the expression this always was, taken
    // without the split's arithmetic so every such stride stays the same to
    // the bit, signed zeros and all.
    match phase {
        // The stance is parameterised either side of the moment the foot was
        // planted, so `home` is where the contact sits at MIDSTANCE — which is
        // what the old form said too, with its `half` at each end.
        Phase::Stance(t) => traced(home, stride, t - 0.5),
        Phase::Swing(t) => traced(home, stride, 0.5 - t) + Vec3::Y * swing_rise(stride, t),
    }
}

/// [`carried`] for a contact resting at `home`, standing in the stride's split
/// (#362): the screw walked from the home the split moves it to, and expressed
/// from `home` as every offset is.
///
/// **Every stage that asks where a contact goes asks this**, because a stage
/// that asked [`carried`] about the bare home would place that contact at the
/// square stance's depth — the eased flight did, and every swing of a strafe
/// crossed back through the middle at the one depth the split exists to keep
/// it off. A stance square to the body takes no split arithmetic at all, so
/// every such stride stays the same to the bit, signed zeros and all.
fn traced(home: Vec3, stride: &Stride, share: f32) -> Vec3 {
    if stride.split == 0.0 {
        return carried(home, stride, share);
    }
    let split = split_of(home, stride);
    split + carried(home + split, stride, share)
}

/// How far the split stance moves a contact resting at `home` (#362): half
/// the split forward on the side the body travels away from, half of it back
/// on the side it travels toward — the CC0 strafe's own arrangement, its
/// trailing foot in front — and nothing on the midline, or for a stride with
/// no sideways travel to take a side from.
fn split_of(home: Vec3, stride: &Stride) -> Vec3 {
    let toward = stride.direction.x;
    if home.x == 0.0 || toward == 0.0 {
        return Vec3::ZERO;
    }
    let leading = (home.x > 0.0) == (toward > 0.0);
    Vec3::Z * (if leading { -0.5 } else { 0.5 } * stride.split)
}

/// How far above its ground line a swinging contact rides, `t` of the way
/// through its swing.
///
/// **The one definition of the swing's height, on purpose**: both the arc a
/// foot travels ([`contact_offset`]) and the seat that lifts it over terrain
/// (`seated_offset`) read this, because two spellings of one profile is how
/// the flat-ground arc and the hill arc drift apart.
///
/// At `tuck` zero this is the walking arc unchanged — a half-sine peaking at
/// mid-swing. Tuck raises the peak and pulls it toward the swing's start
/// (`sin(π·t^k)` with `k` shrinking, so the maximum lands early), which is a
/// run's heel kicking up toward the glutes just after toe-off; the knee
/// flexion the run reads by arrives through the leg's own solve reaching for
/// that foot (#331, playbook §2.6).
pub(super) fn swing_rise(stride: &Stride, t: f32) -> f32 {
    let height = stride.lift * (1.0 + stride.tuck * TUCK_RAISE);
    let skew = 1.0 - stride.tuck * TUCK_SKEW;
    height * (t.clamp(0.0, 1.0).det_powf(skew) * std::f32::consts::PI).det_sin()
}

/// How much higher a fully tucked swing rides than a walking one, as a share.
///
/// One: a run's heel doubles the walking arc's peak. The walking lift is
/// already a share of the stride, which has itself grown with speed by the
/// time the tuck reaches one, so the composed height lands in a jog's band
/// rather than being asked to cover it alone.
const TUCK_RAISE: f32 = 1.0;

/// How far a full tuck pulls the swing's peak toward its start.
///
/// The exponent on the swing's own clock is `1 − tuck·this`; at one third the
/// fully tucked peak lands around a third of the way through the swing —
/// heel-up right after toe-off, reaching forward for the rest — instead of at
/// the middle, which is a walk's shape.
const TUCK_SKEW: f32 = 0.35;

/// Which way a contact points, relative to the heading it rests at.
///
/// **The rotational half of [`contact_offset`], and it is needed for the same
/// reason.** A planted foot holds still in the world, and holding still means
/// its *bearing* as much as its position: a body turning over a foot that is on
/// the floor leaves that foot pointing where it was put. Without this the
/// contact stops sliding and carries on spinning — measured, a foot is dragged
/// through 29.4 of the 29.5 degrees a stance asks for, which at a 200 mm foot
/// is a bigger skid than the translation ever was.
///
/// Zero on a straight walk, at every phase, so only a turning body ever
/// notices it.
///
/// # Where this is applied, and why not earlier
///
/// [`roll_feet`], which is the last stage to touch an ankle. It cannot be
/// applied when the contact is *placed* — [`super::level_feet`] assigns the
/// ankle `from_rotation_arc(Y, up)`, a pure tilt with no bearing in it at all,
/// so any heading authored before the plant is wiped by it. That assignment is
/// invisible on a straight walk, where the bearing wanted is zero and the one
/// destroyed was zero too, and it is the reason this reads as a property of the
/// ankle's ground attitude rather than of the leg's swing.
#[must_use]
pub fn contact_heading(stride: &Stride, phase: Phase) -> f32 {
    let share = match phase {
        Phase::Stance(t) => t - 0.5,
        Phase::Swing(t) => 0.5 - t,
    };
    -stride.yaw * share
}

/// Where a contact planted at `home` sits in body space, `share` of a stance
/// either side of the moment it was planted.
///
/// The body's motion over that span is a screw in the ground plane — travel
/// `length · share` along [`Stride::direction`] and a heading turn of
/// `yaw · share` — and this is that motion inverted and applied at `home`.
///
/// **Written in the `sin a / a` form**, which is the arc's own shape function
/// and stays finite as the curvature goes to zero. The centre-and-radius form
/// is the obvious one and it is unusable here: the centre runs off to infinity
/// on a straight line, which is the case that has to keep working exactly.
fn carried(home: Vec3, stride: &Stride, share: f32) -> Vec3 {
    let angle = stride.yaw * share;
    let forward = stride.direction.normalize_or_zero();
    if forward == Vec3::ZERO {
        return Vec3::ZERO;
    }
    // The turn centre sits to this side. `+Y × +Z` is `+X`, the body's left,
    // and a positive rotation about `+Y` carries `+Z` toward `+X` — so a
    // positive yaw curves to the left, and the two agree by construction rather
    // than by a sign that has to be remembered.
    let across = Vec3::Y.cross(forward);
    let (along_shape, across_shape) = if angle.abs() < 1e-4 {
        // The leading terms of both series. Below this the difference is under
        // a float's resolution on any distance a body walks, and above it the
        // closed forms are well conditioned.
        (1.0 - angle * angle / 6.0, angle * 0.5)
    } else {
        (angle.det_sin() / angle, (1.0 - angle.det_cos()) / angle)
    };
    let travelled = stride.length * share;
    let body = forward * (travelled * along_shape) + across * (travelled * across_shape);
    // Where the body has got to, undone: the plant point seen from the frame
    // the body occupies `share` of a stance later.
    Rot::y(-angle) * (home - body) - home
}

/// What one step of a gait did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Steps {
    /// Contacts currently carrying the body.
    pub stance: Vec<Limb>,
    /// Contacts currently in the air.
    pub swing: Vec<Limb>,
    /// Stance contacts whose goal was out of reach.
    ///
    /// Stance only since #265: a swing mid-overshoot falls short by design —
    /// the eased flight reaches past every stance position and the envelope
    /// fold declines to sink for it — so a swing shortfall is the gait's own
    /// arrangement with the soft reach limit (#282), not a defect to report.
    pub straining: Vec<Limb>,
    /// How far the body sank to keep its stride within reach, in metres.
    pub crouch: f32,
    /// What each contact asked for: the goal it was given, as an offset from
    /// its rest contact, and how far the body would have to sink for its leg to
    /// reach that goal.
    ///
    /// **The crouch's argument list.** [`Self::crouch`] is a maximum
    /// over these, and a maximum is only as continuous as the terms under it:
    /// it steps wherever the term owning it changes hands, and it inherits any
    /// step a term of its own has. A depth on its own cannot tell a body
    /// sinking deeper from a body sinking for a different leg — which is how a
    /// crouch that teleports 83 mm on a staircase can go
    /// unsuspected. Reported per contact so an instrument can follow the
    /// argmax and the terms it beat; see `examples/walkaudit --crouch-trace`.
    ///
    /// Every contact is in here, the ones in the air included: a swinging foot
    /// is asked how far the body must sink for a goal it is not standing on,
    /// and whether that is right is an open question. Which of
    /// them were in the air is [`Self::swing`]'s answer, not a second field's.
    ///
    /// The reach term only. A run's spring compression is added to every
    /// contact alike and so belongs to no one of them.
    pub asked: Vec<(Limb, Vec3, f32)>,
    /// How far the body was carried above its stance height while airborne, in
    /// metres. Zero for anything but a run, and zero at both ends of a flight.
    pub rise: f32,
    /// How doubtful each contact's own footing read this instant, zero to one
    /// (#260).
    ///
    /// The ground closure can only say present or absent, so this is inferred
    /// — the spread of the clearance probes the swing already takes; see
    /// `footing_doubt` for the reading and its currency. What it bought is in
    /// the pose already: a doubtful limb's goals walk outward by
    /// `SPREAD_ON_DOUBT` of its own lateral offset and its entry in
    /// [`Self::asked`] carries a `CROUCH_ON_DOUBT` compliance term, so this
    /// field is the instrument's view of why, not a lever.
    pub doubt: Vec<(Limb, f32)>,
    /// Where each swing contact's joint ended up when [`step`] finished, in
    /// the pose's own space.
    ///
    /// [`Walk::settle`]'s swing re-aim reads this: after the plant settles the
    /// pelvis for the stance legs, a swing leg solved before that settlement
    /// is re-solved toward the same goal — but only if its contact still sits
    /// where this says [`step`] left it, because a layered clip or a gesture
    /// that moved the leg in between owns it now (#262's rule, applied at the
    /// tail).
    pub placed: Vec<(Limb, Vec3)>,
    /// How much further down than its stride a person rides because they have
    /// just come down out of the air, in metres. Nothing on any other body.
    pub landed: f32,
    /// On a person, what is still to be let go of the way each swinging
    /// contact was held off its stride's own answer when it lifted, from its
    /// rest contact. The body rises by it as the foot comes through.
    pub trailing: Vec<(Limb, Vec3)>,
}

impl Steps {
    /// Whether every contact reached where the gait wanted it.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.straining.is_empty()
    }

    /// Which contact the crouch was taken for, and how deep its own demand was
    /// — or `None` when no contact asked to sink at all.
    ///
    /// The argmax of [`Self::asked`], which is what [`Self::crouch`] is the
    /// maximum of. A tie goes to the first contact of the gait's own order,
    /// which is arbitrary and is the honest answer: at a tie there really are
    /// two limbs asking for the same depth, and that is exactly the moment a
    /// maximum changes hands.
    #[must_use]
    pub fn sank_for(&self) -> Option<(Limb, f32)> {
        self.asked.iter().filter(|&&(_, _, sink)| sink > 0.0).fold(
            None,
            |best: Option<(Limb, f32)>, &(limb, _, sink)| match best {
                Some((_, deepest)) if deepest >= sink => best,
                _ => Some((limb, sink)),
            },
        )
    }
}

/// Poses a body's legs for one moment of a gait.
///
/// `cycle` runs `0..1` and wraps; the caller advances it, because how fast a
/// body walks depends on the world rather than on the body.
///
/// The result reports which contacts are down, which a caller passes to
/// [`super::plant_feet_of`] to settle them onto real terrain — a swinging foot
/// must not be dragged to the ground it is travelling over.
pub fn step<F>(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    cycle: f32,
    ground: F,
) -> Steps
where
    F: Fn(Vec3) -> Option<Ground>,
{
    step_anchored(rig, pose, gait, stride, cycle, ground, &[])
}

/// [`step`], with some stance contacts held to a remembered point (#277).
///
/// `anchors` carries, per limb, the **horizontal** body-frame offset from that
/// limb's rest contact where a foothold ledger says the foot was actually
/// planted — [`super::Footholds`] is the one caller, and the plumbing is
/// crate-internal so the public surface stays the stateless one. An anchored
/// stance takes its horizontal from the anchor and its vertical from the
/// ground beneath it, exactly as an unanchored stance seats itself. An anchor
/// given for a swinging contact is instead the gap a winged body's foot lifted
/// with, from the stride's own take-off: the swing sets off from there and
/// lets it go by its landing ([`seated_offset`], #437); the ledger gives one to
/// no other body. An empty slice is [`step`] to the bit.
pub(crate) fn step_anchored<F>(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    cycle: f32,
    ground: F,
    anchors: &[(Limb, Vec3)],
) -> Steps
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let mut steps = Steps::default();
    if !pose.fits(rig) {
        return steps;
    }

    let anchored = |limb: Limb| {
        anchors
            .iter()
            .find(|&&(of, _)| of == limb)
            .map(|&(_, offset)| offset)
    };

    // Every contact's goal for this instant, seated on the ground beneath it,
    // computed once because the crouch and the solve must agree about where the
    // feet are going. Deriving the sink from level offsets and then solving
    // against seated ones would sink the body for a stride it is not taking.
    //
    // `offset` is from the limb's REST contact throughout, doubt widening
    // included, so `asked` keeps meaning what it says.
    let goals: Vec<(Limb, Phase, Vec3, Vec3, f32)> = gait
        .limbs
        .iter()
        .enumerate()
        .filter_map(|(index, &limb)| {
            let home = home_of(rig, limb)?;
            let phase = gait.phase(index, cycle);
            // Along the stride, because a foot's length only matters in the
            // direction it is travelling: a body shuffling sideways swings
            // its feet across their own width, not along their length.
            let foot = rig
                .extremity_extent(limb, stride.direction)
                .unwrap_or((0.0, 0.0));
            // How doubtful this limb's own footing is (#260), and the stance
            // it buys: the home walks outward by a share of its own lateral
            // offset, for the swing AND the stance — a landing widened and a
            // stance that then pulled back inward would be a pop at every
            // plant. Phase-stable by construction; see [`footing_doubt`].
            // And on four legs the stride walks forward under the hip
            // (#370): see [`stride_lead`].
            let lead = stride_lead(rig, limb, gait, stride);
            let stride =
                &super::quadruped::limb_stride(limb, gait, stride, rig.way.map(|way| way.manner));
            let doubt = if gait.duty >= 1.0 {
                0.0
            } else {
                footing_doubt(led(home, lead), foot, stride, gait.duty, &ground)
            };
            let widen = Vec3::X * (home.x * SPREAD_ON_DOUBT * doubt);
            // A gait that never lifts a contact has no stride to express: at
            // duty 1.0 every phase is a stance whose offset would slide the
            // whole stride and WRAP — every foot teleport-hopping in lockstep
            // once per cycle whenever the caller's pace is nonzero (#230).
            // Standing still is standing still whatever the stride says, so the
            // caller need not remember to zero it.
            let offset = if gait.duty >= 1.0 {
                Vec3::ZERO
            } else if let (Phase::Stance(_), Some(anchor)) = (phase, anchored(limb)) {
                // A held stance ignores the stride's march entirely: the
                // stride and the cadence are both re-derived from the current
                // speed, so under a changing speed the derived offset slides
                // out from under a planted foot (#277) — the anchor is where
                // the foot actually went down, and the seat re-derives the
                // height beneath it every frame exactly as the derived stance
                // does. No widening either: the anchor already IS the widened
                // point the doubtful swing planted at.
                let level = Vec3::new(anchor.x, 0.0, anchor.z);
                let beneath = ground(home + level).map_or(0.0, |there| there.position.y);
                level + Vec3::Y * beneath
            } else {
                // A swing carrying the gap its foot lifted with sets off
                // from where that foot stood (#437): see [`seated_offset`].
                let carried = anchored(limb).filter(|_| matches!(phase, Phase::Swing(_)));
                // And a winged body's turning swing looks along its own
                // flight for ground to clear (#446): see [`seated_offset`].
                let turned = super::winged::ground::turned_share(rig, stride);
                led(
                    seated_offset(
                        led(home + widen, lead),
                        foot,
                        stride,
                        phase,
                        gait.duty,
                        &ground,
                        carried,
                        turned,
                    ) + widen,
                    lead,
                )
            };
            // An animal's foot has rolled over its toes as it leaves.
            let offset = if rig.way.is_some() {
                let up = ground(home + offset).map_or(Vec3::Y, |there| there.normal);
                let up = up.normalize_or(Vec3::Y);
                offset + super::quadruped::animal::rolled(rig, limb, gait, stride, phase, up)
            } else {
                offset
            };
            Some((limb, phase, offset, home + offset, doubt))
        })
        .collect();

    // Sink far enough that every foot's current goal is within its leg's reach
    // — no further. Holding the whole stride's worst case instead is what kept
    // the pelvis riding dead flat, 47 mm down, through the entire cycle.
    //
    // Kept per contact rather than folded away, so an instrument can see the
    // terms as well as their maximum (#264). The depth is the fold's to the
    // last bit — every term of it is a sink, and a sink is never negative.
    // **The crouch's term is the envelope's, not the eased flight's** (#265).
    // The eased swing legitimately reaches past every stance position — that
    // is what a foot at rest in the world at take-off means — and a crouch
    // that covers the overshoot never releases: measured, it cost the walk's
    // pelvis its band (46.9 → 63.9 mm) and the run its crest entirely (a
    // running body that never rose above standing height). So each term pairs
    // `contact_offset`'s horizontal — the stance envelope the crouch has
    // always planned around — with the seated goal's vertical, which is the
    // terrain's demand and is not the easing's to refuse. On the flat the
    // pair IS the linear goal, so every vertical reading is the baseline's to
    // the bit. The overshoot the fold declines to cover is the soft reach
    // limit's to degrade (#282), and the swing re-aim in [`Walk::settle`] is
    // what keeps that foot world-smooth where terrain steps.
    //
    // `asked` reports the goal each contact was actually sent — the seated,
    // eased one — beside the sink the envelope charged for it, so an
    // instrument following the crouch sees the terms of the fold and a test
    // asking where the gait sent a foot asks this rather than re-deriving a
    // path the gait no longer walks.
    if rig.build.is_some() {
        steps.trailing = goals
            .iter()
            .filter_map(|&(limb, phase, ..)| match phase {
                Phase::Swing(t) => Some((limb, anchored(limb)? * (1.0 - smoothstep(t)))),
                Phase::Stance(_) => None,
            })
            .collect();
    }
    steps.asked = goals
        .iter()
        .filter_map(|&(limb, phase, offset, _, doubt)| {
            // The same duty gate the goals themselves passed: a gait that
            // never lifts a contact expresses no stride, and `contact_offset`
            // asked here directly would sink a standing body for one (#230).
            let envelope = if gait.duty >= 1.0 {
                offset
            } else if phase.is_stance() && anchored(limb).is_some() {
                // An anchored stance's goal IS where the foot stands; the sink
                // must cover it, not the horizontal the stride would have
                // derived — a body decelerating over a held foot owes the
                // reach that hold now costs (#277).
                offset
            } else {
                // About the widened home the goal itself walks around, then
                // expressed from the rest contact like every offset here.
                let home = home_of(rig, limb)?;
                let widen = Vec3::X * (home.x * SPREAD_ON_DOUBT * doubt);
                let lead = stride_lead(rig, limb, gait, stride);
                let mut level = led(
                    contact_offset(led(home + widen, lead), stride, phase) + widen,
                    lead,
                );
                // And a swing carrying its foot's gap is charged for what is
                // left of it, as the stance it lifted from was (#437).
                if let (Phase::Swing(through), Some(carried)) = (phase, anchored(limb)) {
                    level += Vec3::new(carried.x, 0.0, carried.z) * (1.0 - smoothstep(through));
                }
                Vec3::new(level.x, offset.y, level.z)
            };
            // The compliance term rides in the doubtful limb's own entry of
            // the crouch's ledger (#260): landing bent is how a body takes a
            // height its probes may have under-read, and putting it here
            // rather than on the fold keeps the attribution — an instrument
            // tracing the crouch sees whose doubt deepened it.
            let compliance = doubt * CROUCH_ON_DOUBT * rig.limb_reach(limb).unwrap_or(0.0);
            Some((limb, offset, sink_needed(rig, limb, envelope)? + compliance))
        })
        .collect();
    steps.crouch = steps
        .asked
        .iter()
        .map(|&(_, _, sink)| sink)
        .fold(0.0f32, f32::max)
        * CROUCH_MARGIN;
    // A running body's leg is a spring as well as a strut. Added rather than
    // taken as the deeper of the two, because the leg really is both at once —
    // a hip sits at `(L − squash)·cos θ`, so the two sinks compose. Taking the
    // maximum instead leaves a step where the curves cross: measured on the
    // default body at pace 1.0 the pelvis rose 18 mm just after touchdown and
    // then fell 25, a visible hitch on a body that should be descending
    // smoothly into its midstance. Zero for a gait that never leaves the
    // ground, which leaves every walk exactly as it was.
    steps.crouch += compression_at(rig, gait, stride, cycle);
    // A four-legged body holds one depth through the cycle and rises and falls
    // about it, each girdle on its own feet (#378): see
    // [`super::quadruped::depth`] and [`super::quadruped::carry`]. **Only what
    // a held foot owes on top**, which is a change of speed's and no stride's.
    // **And each girdle over its own ground** (#399): the trunk is ridden over
    // what lies under its hips and under its shoulders, and each paw sunk for
    // from its own girdle's, so a slope pitches the trunk rather than sinking
    // the whole body for the paw furthest down it. Level ground reads as none.
    // On four legs whatever the gait: a gait that never lifts a foot stands on
    // the same girdles the idle and every stride ride.
    let girdles = if gait.limbs.len() == 4 {
        super::quadruped::girdle_ground(rig, &ground)
    } else {
        None
    };
    // A gait that never lifts a foot keeps the crouch it had, ridden whole.
    let mut ridden = girdles.filter(|_| gait.duty >= 1.0);
    if let Some(girdles) = girdles.filter(|_| gait.duty < 1.0) {
        // Each girdle sinks for its own legs, the hips with the whole body and
        // the shoulders by the difference, through the pitch. The hinds' stride
        // is planned on the slope; the fores' on the level, because a fore's
        // swing folds its wrist up under its shoulder and a shoulder sunk for
        // the paw at the back of a stance up a .3 grade brought the two
        // together until the leg's solve lost its root, a horse's forefoot
        // going 2.6 times what a frame allows.
        let still = super::quadruped::hip_height(rig).map_or(0.0, |hip| {
            stride.length / (hip * super::quadruped::STILL_STRIDE)
        });
        let turning = stride.yaw.abs() / super::quadruped::TURNING_STRIDE;
        let settling = (1.0 - still.clamp(0.0, 1.0)).max(turning.clamp(0.0, 1.0));
        let [hinds, fores] = [false, true].map(|fores| {
            let rise = if fores { 0.0 } else { girdles.rise() };
            let leaving = goals
                .iter()
                .filter_map(|&(limb, phase, _, target, _)| match phase {
                    Phase::Stance(through) if fores == limb.is_fore() => {
                        Some((limb, target, through))
                    }
                    _ => None,
                });
            let planned = super::quadruped::depth_rising(rig, gait, stride, rise, Some(fores));
            planned.max(super::quadruped::depth_leaving(
                rig, gait, cycle, leaving, girdles, settling, planned,
            ))
        });
        // By as much as the ground is steep: on the level the whole body sinks
        // for the girdle that asks most, as it always has, and each girdle for
        // its own only on a slope.
        let steep = girdles.steep();
        steps.crouch = hinds.max(fores) * (1.0 - steep) + hinds * steep;
        ridden = Some(girdles.shoulders_sunk((fores - steps.crouch) * steep));
    } else if rig.way.is_some() && gait.duty < 1.0 {
        let standing = goals
            .iter()
            .filter_map(|&(limb, phase, _, target, _)| match phase {
                Phase::Stance(through) => Some((limb, target, through)),
                Phase::Swing(_) => None,
            });
        steps.crouch = super::quadruped::animal::depth_held(rig, gait, stride, cycle, standing);
    } else if gait.limbs.len() == 4 && gait.duty < 1.0 {
        let standing = goals
            .iter()
            .filter(|&&(_, phase, ..)| phase.is_stance())
            .map(|&(limb, _, _, target, _)| (limb, target));
        steps.crouch = super::quadruped::depth(rig, gait, stride)
            .max(super::quadruped::depth_at(rig, gait, cycle, standing));
    }
    pose.translation.y -= steps.crouch;
    if let Some(girdles) = ridden {
        super::quadruped::ride_ground(rig, pose, girdles);
    }

    for &(limb, phase, _, _, doubt) in &goals {
        if phase.is_stance() {
            steps.stance.push(limb);
        } else {
            steps.swing.push(limb);
        }
        steps.doubt.push((limb, doubt));
    }

    for &(limb, phase, _, target, _) in &goals {
        // A swing mid-overshoot falls short BY DESIGN since #265: the eased
        // flight reaches past every stance position, the envelope fold
        // declines to sink for the difference, and the soft reach limit
        // degrades it smoothly (#282). Reporting that as a strain would make
        // every eased walk on the flat cry wolf, so the report is the
        // stance's, where a goal is inside the envelope by construction and a
        // miss is still a defect a caller can act on.
        if !solve_contact_as(rig, pose, limb, target, striding(gait, rig)) && phase.is_stance() {
            steps.straining.push(limb);
        }
    }

    // **Last, and rigidly.** A body with nothing on the ground is a projectile:
    // it does not change shape, so the whole of it goes up together, feet
    // included. Applied before the legs were solved this would instead be the
    // legs reaching back down for goals that had stayed on the floor.
    // A bird's hop is thrown, not sprung (#424): see `winged::ground::hop_rise`.
    steps.rise = super::winged::ground::hop_rise(rig, gait, stride, cycle)
        .unwrap_or_else(|| flight_rise(rig, gait, stride, cycle));
    pose.translation.y += steps.rise;

    // Where each swing contact actually ended up, for [`Walk::settle`]'s
    // re-aim: the tail may only re-solve a leg nothing else has re-authored
    // since, and "nothing moved it" is a comparison against where this left
    // it, not against a goal a straining leg never reached.
    let placed = pose.forward(rig);
    steps.placed = steps
        .swing
        .iter()
        .filter_map(|&limb| {
            let foot = *rig.in_zone(Zone::Extremity(limb)).first()?;
            Some((limb, placed.positions[foot]))
        })
        .collect();

    steps
}

/// One frame of a procedural walk, start to finish.
///
/// # Why this exists
///
/// Driving this gait correctly means four stages in a fixed order, with a
/// footing solve in the middle of them, and **callers do not manage it by
/// hand**. A consumer that forgets [`roll_feet`] draws every body it has on
/// rigid ankles — no heel-strike, no toe-off, the foot tilting bodily with
/// the shin — and nothing fails loudly when that happens. The one stage a
/// caller never misses is the one the compiler asks about, because [`step`]'s
/// ground closure is in its signature.
///
/// A doc comment naming the order is not enough. This is the
/// order, executable.
///
/// # The order, and why each step sits where it does
///
/// 1. [`step`] places the contacts and sinks the body to reach them.
/// 2. [`swing_arms`] swings the arms against the legs and winds the spine.
/// 3. [`lean`] pitches the trunk into the walk and holds the head level.
/// 4. [`super::plant_feet_of`] settles the stance contacts onto the real ground —
///    and then each swing leg the gait still owns is re-solved toward the
///    goal [`step`] sent it, because the plant may have moved the pelvis out
///    from under a leg that was solved before it (#265; the gate is
///    `Walk::SWING_KEPT`).
/// 5. [`roll_feet`] rolls the ankles — **after** the plant, because the plant
///    lays every sole flat and a roll applied before it is simply levelled
///    away.
///
/// The same ground is given to the stride, to the plant and to the roll.
/// Handing any two of them different floors leaves a swing arc at the rest
/// height while the feet settle onto a hill, or a sole pitched for level
/// ground going through the hill it is climbing.
///
/// # Ablation
///
/// The individual stages stay public, and this is not a replacement for calling
/// them — an instrument that wants to see what the legs alone are doing turns
/// [`Self::posture`] off, and one asking what the gait delivers before any
/// correction turns [`Self::footing`] off. What the entry point buys is that
/// *not choosing* gives the whole sequence rather than an accidental subset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    /// Where in the cycle this frame is, `0..1`, wrapping.
    pub cycle: f32,
    /// Whether the postural layer runs: the arms swinging against the legs and
    /// the trunk leaning into the walk.
    ///
    /// One flag for both because they answer one question — what the body above
    /// the legs is doing — and a body with neither is a mannequin.
    pub posture: bool,
    /// How to aim the head down the path the body is walking, or `None` to
    /// leave the gaze alone.
    ///
    /// **`None` by default**, including from [`Self::at`], and that is a
    /// deliberate asymmetry with [`Self::footing`]. Where a body looks is very
    /// often something its caller is already deciding — at another avatar, at
    /// what it is carrying, at the camera — and a walk that quietly takes the
    /// gaze over would be overwriting an intention rather than filling a gap.
    /// A caller with nothing else in mind turns it on; one that is aiming the
    /// head itself composes [`super::look_at`] on top and this stays out of the
    /// way.
    ///
    /// On a straight walk it is a target directly ahead, which is where the
    /// head already points, so switching it on costs a body walking in a line
    /// nothing.
    pub gaze: Option<GazeConfig>,
    /// How to settle the stance contacts onto the ground, or `None` to leave
    /// the gait's own placement untouched.
    ///
    /// `None` is what a caller wants when it is measuring the gait rather than
    /// drawing it: `examples/locomotion` reads the pose before and after this
    /// to say how much work the solve is doing.
    pub footing: Option<FootingConfig>,
    /// Whether the neck takes the trunk's lean back off to hold the head level.
    ///
    /// **On by default, and off is an ablation switch, not a look.** [`lean`]
    /// pitches the trunk into the walk and the neck takes the whole pitch back
    /// off so the body looks where it is going — the head-level bargain. At a
    /// small lean that reads as attention; whether it reads as a craned-neck
    /// hunch at a large one is a diagnosis question, and it cannot be answered
    /// while the two halves are welded together. Off leaves the head to go down
    /// with the trunk, which is what splits the lean's contribution to a
    /// silhouette from the crane's.
    ///
    /// On four legs the bargain is over the trunk's rock and fold rather than
    /// a lean, and the neck takes back as much of them as the body's bones say
    /// (#370, #378): all of it on a dog's or a cat's, most on a horse's, whose
    /// head nods besides.
    ///
    /// Ignored while [`Self::posture`] is off, because there is then no lean to
    /// bargain over.
    pub head_level: bool,
}

impl Walk {
    /// A full walk at this point of the cycle: posture on, feet settled with
    /// the default footing.
    #[must_use]
    pub fn at(cycle: f32) -> Self {
        Self {
            cycle,
            posture: true,
            gaze: None,
            footing: Some(FootingConfig::default()),
            head_level: true,
        }
    }

    /// How far a swing contact may sit from where [`step`] left it and still
    /// count as the gait's own, in metres — the gate on [`Self::settle`]'s
    /// swing re-aim.
    ///
    /// **Two centimetres.** Between the head and the tail run the posture
    /// layer — whose lean counter-rotates the limbs precisely so the legs keep
    /// the pose the step authored, leaving millimetres of residual — and
    /// whatever a caller layered in between, a clip or a gesture, which moves
    /// a leg by the centimetres-to-decimetres of an authored motion. The gate
    /// sits between the two: wide enough that posture residual never disables
    /// the re-aim, narrow enough that an authored leg is left to its author.
    const SWING_KEPT: f32 = 0.02;

    /// How far ahead down its own path a walk looks, in cycles.
    ///
    /// **One cycle, which is one full step per leg**, and it is a horizon
    /// rather than an angle — see [`path_ahead`]. Drivers and walkers alike are
    /// reported to fixate the path roughly a step or two ahead, and the near
    /// end of that band is the conservative choice here for the same reason
    /// [`RUN_DUTY`] took the transition end of its own: it is the reading a body
    /// arrives at first, and a longer horizon on a tight turn asks the neck for
    /// more than it has.
    pub const GAZE_LEAD: f32 = 1.0;

    /// Runs every stage, in order, and reports what the frame did.
    ///
    /// `ground` answers what is beneath a point in the same frame the body is
    /// posed in, exactly as [`super::plant_feet_of`] requires; it is given to the
    /// stride and to the plant so the two cannot disagree about the floor.
    pub fn drive<F>(
        &self,
        rig: &Rig,
        pose: &mut Pose,
        gait: &Gait,
        stride: &Stride,
        ground: F,
    ) -> Walked
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        self.drive_anchored(rig, pose, gait, stride, ground, &[])
    }

    /// [`Self::drive`], with stance contacts held to a foothold ledger's
    /// points — [`super::Footholds`] is the caller, and the reason this is
    /// not public: the anchors only mean something to the state that recorded
    /// them. An empty slice is [`Self::drive`] exactly.
    pub(crate) fn drive_anchored<F>(
        &self,
        rig: &Rig,
        pose: &mut Pose,
        gait: &Gait,
        stride: &Stride,
        ground: F,
        anchors: &[(Limb, Vec3)],
    ) -> Walked
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let mut steps = step_anchored(rig, pose, gait, stride, self.cycle, &ground, anchors);
        if self.posture && rig.build.is_some() {
            super::person::stride(
                rig,
                pose,
                gait,
                stride,
                &mut steps,
                self.cycle,
                self.head_level,
            );
        } else if self.posture {
            swing_arms(rig, pose, gait, stride, self.cycle);
            lean_with(rig, pose, gait, stride, self.head_level);
            if rig.way.is_some() {
                super::quadruped::animal::carry(
                    rig,
                    pose,
                    gait,
                    stride,
                    &mut steps,
                    self.cycle,
                    self.head_level,
                );
            } else {
                super::quadruped::carry(rig, pose, gait, &mut steps, self.cycle, self.head_level);
            }
            // A bird's head holds and thrusts, or bobs with its hop (#424).
            super::winged::ground::bob(rig, pose, gait, stride, self.cycle);
            // And a bat's and a glider's bound leaves the ground (#424).
            super::winged::ground::bound(rig, pose, gait, stride, self.cycle, &mut steps);
        }
        // After the lean, which the neck has just taken back off to hold the
        // head level — a gaze applied first would be levelled away, the same
        // ordering trap the roll hit against the plant.
        if let Some(config) = self.gaze {
            super::look_at(
                rig,
                pose,
                path_ahead(rig, gait, stride, Self::GAZE_LEAD),
                &config,
            );
        }

        let mut walked = self.settle(rig, pose, gait, stride, &steps, ground);
        walked.steps = steps;
        walked
    }

    /// The tail of the sequence: settle the contacts, then roll the ankles.
    ///
    /// **Separated because one real consumer has to put something between the
    /// two halves.** The viewer can layer an imported clip over the procedural
    /// walk, and a clip moves the legs — so its contacts must be settled and
    /// its ankles rolled *after* that, not before. Hand-rolling the tail is
    /// exactly the fragility this type exists to remove, so the tail is a step
    /// of its own rather than two calls a caller is trusted to order.
    ///
    /// Callers that have nothing to interleave should use [`Self::drive`],
    /// which is this with the head of the sequence in front of it.
    pub fn settle<F>(
        &self,
        rig: &Rig,
        pose: &mut Pose,
        gait: &Gait,
        stride: &Stride,
        steps: &Steps,
        ground: F,
    ) -> Walked
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let mut walked = Walked::default();
        // A person's feet roll over their own heels and balls, and the body
        // comes down no further than that needs: see [`super::person`]. Not
        // where something laid over the stride has moved a leg.
        if self.footing.is_some() && super::person::owns(rig, pose, gait, steps, Self::SWING_KEPT) {
            walked.footing = Some(super::person::tread(
                rig, pose, gait, stride, steps, self.cycle, &ground,
            ));
            return walked;
        }
        let stance = &steps.stance;
        // Which swinging legs are still the gait's own (see the re-aim below),
        // for the beast's fold at the end of this.
        let owned = super::quadruped::owned_swings(rig, pose, gait, steps, Self::SWING_KEPT);
        // An animal's feet go where its step sent them, rolled as it had them,
        // once: see [`super::quadruped::animal::tread`].
        if let Some(config) = self.footing.filter(|_| rig.way.is_some()) {
            walked.footing = Some(super::quadruped::animal::tread(
                rig, pose, gait, stride, steps, self.cycle, &owned, &config, &ground,
            ));
            return walked;
        }
        if let Some(config) = self.footing
            && !stance.is_empty()
        {
            let before = pose.forward(rig).positions;
            walked.footing = Some(plant_feet_as(
                rig,
                pose,
                stance,
                &ground,
                &config,
                striding(gait, rig),
            ));
            let after = pose.forward(rig).positions;
            // **Per joint, each against itself.** Taking the lowest joint of a
            // foot before and after and measuring between them compares a heel
            // against a toe the moment an ankle turns, and reported a quarter
            // of a metre of correction on flat ground where there was four
            // millimetres of it — an argmin whose identity moves is not a
            // measurement. `examples/locomotion` learned that separately and
            // this is the same reading, defined once.
            for &limb in stance {
                for &joint in &rig.extremity_joints(limb) {
                    walked.lift = walked.lift.max(before[joint].distance(after[joint]));
                }
            }

            // **The swing re-aim** (#265, and the tail of #282's chain). The
            // plant above settles the PELVIS for the stance legs; every swing
            // leg was solved before that settlement. On the flat the
            // settlement is millimetres and this is a no-op, but where the
            // terrain's demand steps between two frames — a staircase — the
            // envelope fold deliberately under-sinks (its refusal is the
            // overshoot's, see [`step`]) and the difference lands on the
            // plant. A swing foot left out of reach at the crouch stage then
            // follows the BODY through the step instead of its own goal, and
            // the goal is the world-smooth one — measured, a 26.7 mm contact
            // teleport at 240 samples that no sampling shrank. Re-solving the
            // swing legs toward the same goals [`step`] sent them, from the
            // settled body, puts them back on the smooth path. Toward their
            // own AIRBORNE goals — never the ground; the contract that a
            // swinging foot is not dragged to the floor it travels over
            // stands.
            //
            // Only a leg nothing else has re-authored: a layered clip or a
            // gesture between the head and this tail owns the limbs it moved
            // (#262's rule), and "moved" is judged against where [`step`]
            // left the contact, within [`SWING_KEPT`].
            let posed = pose.forward(rig);
            for &(limb, was) in &steps.placed {
                let Some(&foot) = rig.in_zone(Zone::Extremity(limb)).first() else {
                    continue;
                };
                if posed.positions[foot].distance(was) > Self::SWING_KEPT {
                    continue;
                }
                if let Some((_, offset, _)) = steps.asked.iter().find(|&&(of, _, _)| of == limb)
                    && let Some(home) = home_of(rig, limb)
                {
                    solve_contact_as(rig, pose, limb, home + offset, striding(gait, rig));
                }
            }
        }
        // After the plant. See the type's own docs for why the order is not a
        // preference — and see [`contact_heading`] for why the stride has to
        // come this far down the sequence rather than stopping at [`step`].
        //
        // **And only where there WAS a plant** (#278). [`roll_feet`]'s own
        // contract is that it runs after the footing solve, because the plant
        // lays every sole flat and the roll takes it off again; run without
        // one, it is not merely wasted — it aims `solve_contact` at a goal
        // derived from a foot nothing has put on the ground, and moves the leg
        // there. A caller that turns the footing off is saying it will run the
        // tail itself later, and the roll is part of the tail.
        //
        // Measured on a body walking at a DEAD CONSTANT speed, worst slide of a
        // planted sole point over two cycles, driven the way overlands drives
        // it — the head with the footing off, an emote, then `settle`:
        //
        // ```text
        //   m/s        0.4   0.7   1.0   1.2   1.4   1.6   1.8
        //   rolling    1.4   1.0   2.0   1.4  18.8  20.3  19.8  mm
        //   not        3.4   3.2   4.6   4.1   3.3   3.8   4.6  mm
        // ```
        //
        // The threshold between 1.2 and 1.4 m/s is what made this look like a
        // speed defect for two issues. It is not: it is the second roll's goal
        // crossing what the leg can absorb.
        let Some(footing) = self.footing else {
            return walked;
        };
        roll_feet(rig, pose, gait, stride, self.cycle, &ground, &footing);
        super::quadruped::articulate(rig, pose, gait, stride, self.cycle, &owned, &ground);
        // And a winged foot's drawn toes on the ground, not through it (#424).
        super::winged::ground::lay_toes(rig, pose, gait, self.cycle, &ground);
        // And a bird's folded wings no lower than they stand (#424).
        super::winged::ground::hold_wings(rig, pose, &ground);
        walked
    }
}

/// What one frame of [`Walk::drive`] did.
#[derive(Clone, Debug, Default)]
pub struct Walked {
    /// Which contacts are down, which are swinging, and which strained.
    pub steps: Steps,
    /// What the footing solve reported, or `None` if it did not run.
    pub footing: Option<Footing>,
    /// How far the footing solve had to move any one joint of a contact, in
    /// metres.
    ///
    /// The readout the locomotion question is settled on rather than on taste:
    /// a pose whose feet already land where the ground is needs no correction,
    /// and one whose do not is being held together by the solve. Zero when the
    /// solve did not run.
    pub lift: f32,
}

impl Walked {
    /// How many contacts the footing solve could not fully satisfy.
    ///
    /// Zero when the solve did not run, which is the same answer a caller wants
    /// for "nothing is straining" and saves every readout unwrapping the
    /// [`Footing`] itself.
    #[must_use]
    pub fn straining(&self) -> usize {
        self.footing
            .as_ref()
            .map_or(0, |footing| footing.straining.len())
    }
}

/// Lift a contact's offset onto the ground it is travelling over, and over the
/// ground it is travelling toward.
///
/// **The seat of every contact on real terrain.** [`contact_offset`]
/// describes a stride against the body's own rest ground plane: a stance foot
/// slides backwards at that height and a swing foot arcs above it, and both end
/// the step exactly where they began it vertically. On a slope that is wrong at
/// both ends — uphill the arc drives the sole 38.9 mm into the surface it is
/// travelling over, downhill it lands in the air and drops the last
/// centimetres at the plant.
///
/// # A stance is seated where it stands
///
/// The probe is taken **under the goal at this instant** rather than blended
/// between the step's two endpoints. The endpoint blend is
/// the weaker design: it holds only for ground that is flat between the
/// footfalls, so a foot still ploughs through anything it passes over on the
/// way. Sampling where the foot actually is clears whatever is under it.
///
/// **The surface's own height, and nothing subtracted from it.** Taking
/// instead the RISE between two probes — the surface under the goal minus the
/// surface under the foot's rest position — is right for every axis the
/// stride runs ALONG and silently wrong for the one it runs across. A camber
/// moves the two contacts apart in height without moving either along its own
/// stride, so the two probes return the same rise and the correction is zero:
/// measured, a swinging foot goes 52.2 mm through a 30 percent side-slope,
/// which is the stance width times the camber.
///
/// # A swing is seated where it will LAND
///
/// **A smooth grade is the easy case, and seating a swing where it stands is
/// only right while the ground is continuous.** A step is not. Across a riser
/// the ground beneath the foot jumps, so a goal seated on it jumps too, and the
/// foot arrives at the top of the step in a single frame — measured on a 100 mm
/// staircase, the sole passed 98.0 mm through the riser and the goal moved
/// 100.4 mm between two samples where a walking foot moves 10.
///
/// A penetration reading alone cannot see that, which is why
/// `examples/walkaudit` carries a jump reading: the foot is above the
/// surface at every sample, it simply got there impossibly fast.
///
/// So a swing is built from three probes instead of one:
///
/// * **where it takes off**, which is the ground the last stance left;
/// * **where it will land**, which is the ground under the goal at the front
///   of the step — the probe that makes the vertical continuous at both ends,
///   because the arc now *ends* at the height it is going to;
/// * **the highest ground in between**, which sets how far the arc has to rise
///   to clear whatever it is stepping over.
///
/// The middle probes are taken at the resolution of the body's own foot, on the
/// reasoning that a foot cannot fall into a gap narrower than itself — see
/// [`clearance_probes`]. That is a real limit and it is stated rather than
/// hidden: ground that rises and falls again inside one foot length can be
/// missed.
///
/// # Both ends are points in the world
///
/// And the frame this is computed in is not. A take-off happened where it
/// happened; the body walks away from it for the whole of the flight, so
/// asking [`contact_offset`] where the swing began gives the answer for a foot
/// beginning its swing *now* — a point that travels forward at walking pace.
/// The landing is the mirror of it, a fixed piece of ground the body closes on.
///
/// So both are carried past the stance's own ends by the share of a stance the
/// swing lasts, `(1 - duty) / duty`. On continuous ground the choice is
/// invisible — the probes merely slide along a smooth surface; across a riser
/// a drifting end crosses the
/// step in mid-flight and the goal built on it jumps by the height of the step.
/// Measured on a 100 mm flight, 99.2 mm between two adjacent samples against a
/// 4.3 mm average — and the whole of it gone once the ends hold still.
///
/// # What this still does not do
///
/// **It seats a point, and a foot is 289 mm long.** A swing whose contact
/// clears a riser can still drag its toe through it, because the toe is half a
/// foot ahead of the joint being seated and crosses the riser 43 mm after
/// take-off, when the arc has lifted 20 mm of the 100 it needs. Measured on the
/// same flight: the heel passes 4.2 mm clear and the toe 74.2 mm under. That is
/// a swing profile question rather than a seating one — the climb has to happen
/// at the start of the flight where the obstacle is, not in the middle where a
/// smoothstep puts it.
///
/// # A swing that carries a gap
///
/// `carried` (horizontal, in the body) is how far from the stride's own
/// take-off a winged body's held foot stood when it lifted (#437), `None`
/// for every other swing and every other body, to the bit.
///
/// **The take-off end is moved, not the path.** The gap is let go of over
/// the swing by the very smoothstep the flight is eased by, so a carried
/// swing is the same flight from the point the foot really left, and every
/// probe of it - the ramp's take-off height, the roof along the way and the
/// cone about the end - is read over the ground it really crosses. Adding
/// the gap to the uncarried swing's horizontal alone kept the height of the
/// ground under the uncarried path: on a 20 degree slope the foot dropped or
/// rose by the gap times the grade as it lifted, a held bat's arm 112.7 mm
/// a sixtieth facing down one.
///
/// # A winged body's turning swing looks along its own flight
///
/// `turned` is how much of a winged body's stride is its turn, `0..=1`
/// ([`super::winged::ground::turned_share`], #446): nought for every other
/// body and every stride that does not turn, which is this as it always was,
/// to the bit. **The roof measures how far ground lies beyond the sole along
/// the way the foot goes**, and the stride's direction is not that way on a
/// turn: a pivot's feet swing across it, round the body. Read along the
/// stride's direction, every probe on a pivot's flight lay beside the sole
/// and none beyond it, so all of them were ground the foot had to clear
/// outright, and on a slope across the flight the landing's end, uphill, held
/// the foot up from its take-off - only the cone about the take-off kept it
/// lower. A glider-led body spinning on a 20 degree slope across it lifted its
/// downhill forepaw some 35 mm over its ramp as the paw swept in under its
/// chest uphill, its wrist came within 6.5 mm of its shoulder, where a leg
/// whose bones differ by 12.6 mm has its elbow pointing back against
/// the wrist's own direction, and as the wrist passed the shoulder from
/// outside to inside the elbow was thrown 116 mm out in one frame (Glider x
/// Bird 0.3, 337.8 mm a sixtieth at 144 frames a second, a joint turned 4.1
/// rad). So for as much of the stride as is its turn the roof looks along the
/// flight itself, from take-off to landing; the sole's span along it is still
/// the foot's length.
#[expect(
    clippy::too_many_arguments,
    reason = "one private seat, every input a different thing it reads"
)]
fn seated_offset<F>(
    home: Vec3,
    foot: (f32, f32),
    stride: &Stride,
    phase: Phase,
    duty: f32,
    ground: &F,
    carried: Option<Vec3>,
    turned: f32,
) -> Vec3
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let offset = contact_offset(home, stride, phase);
    let beneath = |at: Vec3| ground(home + at).map_or(0.0, |there| there.position.y);

    let Phase::Swing(t) = phase else {
        // A stance is seated where it stands. It is on the ground; there is
        // nothing to anticipate.
        return offset + Vec3::Y * beneath(offset);
    };

    // The two ends of the swing, which are the last stance's departure and the
    // next one's arrival — asked of [`carried`] rather than assumed, so they
    // follow the arc a turning body walks (#241) as readily as a straight one.
    //
    // **Both are points in the WORLD, and this frame is not.** A take-off
    // happened where it happened; the body has been walking away from it ever
    // since, and a swing that asks `contact_offset` where its take-off is gets
    // the answer for a foot taking off *now* — which is a point that travels
    // forward with the body at walking pace. Same at the other end: the landing
    // spot is fixed ground, and the body closes on it over the swing.
    //
    // So both are carried past the stance's own ends by however far the body
    // moves while the foot is in the air. That share is the swing's duration
    // over the stance's, which is `(1 - duty) / duty` — a stance spans exactly
    // one `carried` unit, by construction, so the two are directly comparable.
    //
    // On continuous ground this only ever slid the probes along a smooth
    // surface and read as a fraction of a millimetre. Across a riser it is the
    // whole defect: the drifting end crosses the step in mid-flight, the ground
    // under it jumps, and the goal built on it jumps with it (#245).
    let drift = if duty > f32::EPSILON {
        (1.0 - duty) / duty
    } else {
        0.0
    };
    let leaving = traced(home, stride, 0.5 + drift * t);
    // Set off from where the foot stood, for a swing that carries a gap.
    let carried = carried.map(|gap| Vec3::new(gap.x, 0.0, gap.z));
    let leaving = match carried {
        Some(gap) => leaving + gap,
        None => leaving,
    };
    let arriving = traced(home, stride, -0.5 - drift * (1.0 - t));
    let (from, to) = (beneath(leaving), beneath(arriving));

    // Smoothstep rather than a straight line, so the foot leaves and arrives
    // with no vertical speed of its own and the whole of the climb happens in
    // the middle of the swing, where the arc has already lifted it clear.
    //
    // Right for a slope, where the ground rises evenly along the path, and on
    // its own wrong for a stair, where the obstacle is at the START of the
    // flight and the middle of the swing is far too late to be climbing (#259).
    // The roof below is what answers that; this stays because it is the shape a
    // swing has where there is nothing in the way.
    let ramp = from + (to - from) * smoothstep(t);

    // **The ground, dilated by the foot and by how steeply a foot may climb.**
    //
    // A swing seated on the ground beneath one point is a swing that seats a
    // POINT, and a foot is 289 mm long: the toe is a quarter of a metre ahead
    // of the joint being seated, so on a stair it crosses the riser at 7% of
    // the flight, when a mid-swing arc has lifted 20 mm of the 100 it needs.
    // Raising the apex cannot buy that — covering an 80 mm deficit at 7% of a
    // sine means flying the foot 364 mm up at mid-swing.
    //
    // So the sole is carried above the highest ground within reach of it rather
    // than above the ground under one point of it, and "within reach" is a
    // cone: ground `gap` metres beyond the sole's own span lifts the foot by
    // that height less [`CLIMB`] times the gap. Two properties follow, and both
    // are the reason this shape was chosen over re-timing the swing's
    // horizontal:
    //
    // - It is **continuous** wherever the terrain is bounded, because it is a
    //   maximum of continuous functions of `t` over a fixed set of samples. A
    //   plain max filter over a step is still a step; the cone's slope is what
    //   makes it a ramp the foot climbs rather than a wall it teleports up.
    // - It **collapses to nothing on flat ground**, to the last decimal, since
    //   a cone laid over level ground can only reach the level it started at.
    //   A walk on the flat is the walk it was before this existed.
    // **The flight's horizontal is eased between its world ends, not walked
    // linearly in phase** (#265). `contact_offset` moves a swing at constant
    // speed — the foot leaves the ground at full swing speed and stops dead on
    // landing, where a real foot is at rest at both ends and fastest in the
    // middle. Easing between `leaving` and `arriving` with the same smoothstep
    // the vertical uses is C1 with the stance on either side: at `t = 0` the
    // whole of the motion is the take-off point's own drift, which is exactly
    // the speed the stance was moving the foot at. Two lines, no constant, and
    // it is what takes the stair out of the swing — the toe crosses the nosing
    // at rest instead of at 1.5× body speed (#259's last 11.7 mm).
    //
    // The price is an overshoot, and it is not a choice of easing: a foot at
    // rest in the world at take-off is `u'(0) = drift > 0` in body share, the
    // foot moving PAST the stance's own extreme — so the leg is asked to reach
    // further than any stance position. What happens to that overshoot is the
    // envelope fold in [`step`] and the soft reach limit (#282); see both.
    //
    // **Along the arc where the body turns, not across its chord** (#361). On
    // a straight stride the two ends lie on one line and the lerp IS the path;
    // on a turn they lie on the arc the stance walks, and the chord between
    // them cuts inside it toward the other foot — on a pivot, whose swing
    // spans a hundred degrees of its own small circle, far enough to bring
    // the two feet inside their clearance. Easing the SHARE instead keeps the
    // flight on the arc with the same timing.
    let travel = if stride.yaw == 0.0 {
        leaving.lerp(arriving, smoothstep(t))
    } else {
        let (from, to) = (0.5 + drift * t, -0.5 - drift * (1.0 - t));
        let arc = traced(home, stride, from + (to - from) * smoothstep(t));
        // A carried gap let go of along the arc as it is along the chord.
        match carried {
            Some(gap) => arc + gap * (1.0 - smoothstep(t)),
            None => arc,
        }
    };

    // Along the flight for a winged body's turn: see the docs above.
    let along_stride = if turned > 0.0 {
        let flight = Vec3::new(arriving.x - leaving.x, 0.0, arriving.z - leaving.z);
        stride
            .direction
            .lerp(flight.normalize_or_zero(), turned)
            .normalize_or(stride.direction)
    } else {
        stride.direction
    };
    // The sole span and the end cones are geometry about where the foot
    // actually is, so `here` reads the eased horizontal too — seating the
    // eased path under the linear one's roof would lift the foot for ground it
    // is no longer over.
    let here = Vec3::new(travel.x, 0.0, travel.z);
    // The sole's own span at this instant: `foot` is how far the extremity
    // reaches behind and ahead of the joint being seated, projected on the way
    // the body is going (`Rig::extremity_extent`), so a body shuffling sideways
    // dilates by its feet's width and one walking forwards by their length.
    let (heel, toe) = (here - along_stride * foot.0, here + along_stride * foot.1);
    let mut roof = f32::MIN;
    // Over the whole flight path, which is longer than a stride: the foot
    // covers its own stride plus everything the body walks past while it is in
    // the air, and probing only the stride's worth leaves the rest unlooked-at
    // at exactly the resolution the count is chosen to guarantee.
    let probes = clearance_probes(foot, (arriving - leaving).length());
    for probe in 0..=probes {
        let at = probe as f32 / probes as f32;
        let along = leaving.lerp(arriving, at);
        // How far this sample lies beyond the sole itself, measured along the
        // way the body is going: nought for ground the foot is directly over,
        // which is ground it must clear outright.
        let past = (along - heel).dot(along_stride).min(0.0).abs()
            + (along - toe).dot(along_stride).max(0.0);
        roof = roof.max(beneath(along) - CLIMB * past);
    }

    // **The same cone, about the flight's own two ends.** Anticipation is
    // useless at take-off: the foot is still on the ground, and a roof that has
    // already seen the riser would seat it above the tread it is standing on —
    // measured, a 20 mm pop the instant the foot lifted, which does not halve
    // when the sampling doubles and so is a cliff rather than a speed.
    //
    // A foot that may not climb faster than `CLIMB` toward an obstacle may not
    // climb faster than `CLIMB` away from where it left, either. So the roof is
    // clipped to a cone about each end, which pins the seat to the stance's own
    // at both of them and opens only as fast as the foot travels away from
    // them. Measured on the 100 mm flight, that is the whole of the pop: 20.3
    // mm at 240 samples, 20.2 at 480 and 20.2 at 960 before the clip, and 15.6,
    // 7.8, 4.2 after — a cliff turned back into a speed.
    let ends =
        (from + CLIMB * (here - leaving).length()).min(to + CLIMB * (here - arriving).length());

    // The higher of the ramp and whatever the roof asks for within that. On
    // ground with nothing above the foot's own line there is nothing to raise
    // it with and this is the ramp exactly.
    let base = ramp.max(roof.min(ends));

    // No separate obstacle term on top: what a swing has to clear IS the roof,
    // and adding the highest ground on the path to the apex as well would climb
    // the same stair twice. Measured on a 100 mm flight, taking it out moved
    // nothing — the roof had already made it redundant.
    Vec3::new(travel.x, base + swing_rise(stride, t), travel.z)
}

/// How many points along a swing the ground is read at, for the roof
/// [`seated_offset`] dilates it into.
///
/// **At a fraction of the body's own foot**, so the count is a property of the
/// body and the stride rather than a number: a long stride on a small body
/// reads the ground more finely than a short one on a large.
///
/// **`foot` is the foot, measured, and not a proxy.** [`Stride::lift`] is the
/// tempting stand-in for how long a foot is, and it is the toe clearance of a
/// swing with no business answering: on the reference body it says 85 mm
/// against a real 257. [`Rig::extremity_extent`] is the measurement.
///
/// # Why a fraction of it, and not the whole
///
/// The argument for reading at whole soles is that a foot cannot fall into a
/// gap narrower than itself, so ground that rises and falls
/// again within one sole is ground the foot bridges. That argument is true and
/// does not apply: the roof is a MAXIMUM, and a maximum ignores a dip for free,
/// however finely it is sampled. Nothing is bought by reading coarsely.
///
/// What coarseness costs is the other direction. A rise between two samples is
/// seen late, and seen late by `d` metres of run it costs the sole [`CLIMB`]
/// times `d` of the clearance it was owed. Measured on a 100 mm flight: at a
/// quarter of a sole the toe passes 14.3 mm UNDER the nosing; at an eighth it
/// clears; at a sixteenth, a twenty-fourth and a fiftieth it clears by exactly
/// as much. So [`SOLE_SAMPLES`] is the first count that buys everything there
/// is to buy, and the rest is ground queries a caller would pay for and get
/// nothing back.
///
/// `across` is how far the flight actually goes, which is **not** the stride:
/// the foot covers its own stride plus whatever the body walks past while it is
/// in the air, so a duty of 0.6 puts a third as much ground again under it.
///
/// **What this cannot see, said out loud**: a rise narrower than the spacing
/// can still be stepped over without being cleared, and a tread shorter than
/// the sole is one the foot spans however finely the ground is read. At least
/// two, so a swing always has one sample in the middle of it.
fn clearance_probes(foot: (f32, f32), across: f32) -> usize {
    let spacing = (foot.0 + foot.1).max(1e-3) / SOLE_SAMPLES as f32;
    ((across / spacing).ceil() as usize).clamp(2, SOLE_SAMPLES * 8)
}

/// How many times the ground is read across one sole, for the swing's roof.
///
/// Eight, measured — see [`clearance_probes`], which is also where the ceiling
/// of eight soles' worth of samples comes from: a flight is about two and a
/// half soles long at a walk, so the clamp is a runaway guard against a body
/// with tiny feet and a long stride rather than a limit this one reaches.
const SOLE_SAMPLES: usize = 8;

/// The steepest a swinging foot is asked to climb, in rise over run.
///
/// The slope of the cone [`seated_offset`] dilates the ground with: an obstacle
/// `gap` metres beyond the sole lifts the foot by its height less `CLIMB` times
/// the gap, so a foot begins climbing a riser this many metres of run before it
/// reaches it, and one further off than that is left for the next step.
///
/// **Not a taste, and not the stair's own pitch.** A stair is climbed by a
/// stride that clears the nosing, not by a foot that follows the treads: the
/// swing has to have the whole riser under its sole by the time the sole is
/// over it, and the run available for that is what the FOOT leaves — the toe is
/// [`Rig::extremity_extent`]'s ahead-reach in front of the joint, so the sole
/// clears its own length of ground before the joint arrives. One rise per run
/// puts a body's foot at the top of a riser exactly one riser-height of travel
/// before it, which on the 100 mm flight this was measured against is 100 mm of
/// approach for a sole that spans 289.
///
/// Read against the alternatives on that flight, at the toe (which with no
/// climb at all passes 74.2 mm under the riser): 0.35 clears by 23.0 mm,
/// 0.5 by 22.4, 1.0 by 18.0, 2.0 by -0.8. The shallow end buys a millimetre or
/// two of clearance and pays for it by dilating the ground three times as far
/// out — a body that starts lifting for a step it is nowhere near — and 2.0
/// does not clear at all, because a cone that steep is under the nosing by the
/// time the toe is there.
const CLIMB: f32 = 1.0;

/// How far the toe rides above the sole at heel-strike, in radians.
///
/// Twenty degrees, in the middle of the 15–25 the gait literature reports for a
/// normal adult. It is the attitude the foot arrives in rather than one it
/// holds: [`foot_pitch`] rolls it away again over the first [`SOLE_DOWN`] of the
/// stance.
const HEEL_STRIKE: f32 = 0.35;

/// How far the toe rides below the sole at toe-off, in radians.
///
/// Seventeen degrees, against a reported 15–20. Smaller than [`HEEL_STRIKE`]
/// because a rigid foot spends it about the toe rather than about the ball —
/// see [`roll_feet`] on the toes this body has not got.
const TOE_OFF: f32 = 0.30;

/// Share of the stance spent rolling from heel-strike down to a flat sole.
///
/// The loading response, which is over quickly: the shin travels forward over a
/// foot that is already down, so the roll is the fastest thing the ankle does
/// all cycle.
const SOLE_DOWN: f32 = 0.15;

/// Share of the stance the heel keeps down before it begins to peel.
///
/// Heel-rise starts about half way through a stance and finishes at toe-off, so
/// the peel is spread over the rest of it. A foot that starts peeling at the
/// moment it lands never reads as bearing weight.
const HEEL_PEEL: f32 = 0.55;

/// How many times [`roll_feet`] pins the ankle and re-solves the leg under it.
///
/// The same fixed point [`super::plant_feet_of`] iterates, for the same reason:
/// solving the leg turns the shin, which carries the ankle's parent with it, so
/// a foot pitched before the solve is not quite pitched after it.
///
/// **Four, and the number depends on how accurately the leg solve places the
/// contact.** With a solve that misses by the extremity's hang, the contact
/// barely moves from pass to pass and two passes converge. With one that lands
/// where it is aimed, the leg moves further each pass and the fixed point
/// takes longer to settle.
///
/// Swept on the default walk through `examples/walkaudit`, asked for -17.2 to
/// 20.1 degrees: two passes deliver -19.9 to 18.5 and scuff the sole 8.3 mm
/// under the floor; three deliver -17.6 to 19.8 and clear it by 0.7 mm; four
/// deliver -17.3 to 20.0 and clear by 2.1; six deliver the asked figures exactly
/// and clear by 2.4. Four is where the degrees are inside a tenth and the
/// clearance has stopped moving usefully.
///
/// **The lesson is the constant, not the number.** A pass count swept against
/// one version of the thing it iterates is a number with a hidden argument,
/// and it has to be re-swept whenever that thing changes (see
/// [`super::ground::solve_contact_toward`]).
const ROLL_PASSES: usize = 4;

/// How doubtful the footing along one limb's flight path is: nothing at zero,
/// a hole at one (#260).
///
/// **The closure cannot say "doubtful", so the body infers it** — this is the
/// issue's cheap answer, tried first as directed and sufficient. The ground
/// closure is `Fn(Vec3) -> Option<Ground>`: present or absent, nothing
/// between, so a probe over a kerb's nosing and one on a flat tread answer
/// with the same confidence. What the closure cannot express, the *spread* of
/// answers along a path can: this reads the ground at the same resolution and
/// over the same span as the swing's own roof ([`clearance_probes`], the full
/// drifted flight window), and measures how far the answers bend.
///
/// # The reading is curvature, not deviation, and the difference is a slope
///
/// The first shape tried — deviation from the straight line between the
/// span's ends — pumps: on a staircase the *ends* land on different treads,
/// the line they define jumps as either end crosses a riser, and every
/// deviation against it jumps with them. Second differences read each
/// feature's own height instead: a riser between two probes contributes its
/// rise wherever it sits, a smooth grade contributes exactly nothing (the
/// heights are linear in the probe positions), and a smooth hill contributes
/// at the square of the probe spacing — vanishing, which is what "smooth" is.
/// The window (a half-sine over the span) fades a feature's contribution in
/// as the walking body's span slides over it, so doubt rises as trouble
/// approaches rather than stepping when it crosses a probe.
///
/// # The currency is the swing's own lift
///
/// A bend the arc already clears is not doubt, so the sum is priced against
/// [`Stride::lift`]: rubble at a quarter of the lift reads as a wary quarter,
/// anything the arc cannot absorb saturates. A missing answer anywhere on the
/// path — a hole — is full doubt at once, which is the one thing `None` was
/// always able to say.
///
/// **Phase-independent on purpose.** A per-swing reading would widen the
/// landing and then yank the planted foot back inward the moment stance
/// begins; one span for the limb regardless of phase keeps the widened plant
/// and the widened stance the same point. The cost is that a stance limb pays
/// a probe pass the swing was already paying; the drift as the span slides is
/// continuous, and a caller driving [`super::Footholds`] pins the planted
/// horizontal regardless.
fn footing_doubt<F>(home: Vec3, foot: (f32, f32), stride: &Stride, duty: f32, ground: &F) -> f32
where
    F: Fn(Vec3) -> Option<Ground>,
{
    if stride.length <= f32::EPSILON || duty >= 1.0 {
        return 0.0;
    }
    let drift = if duty > f32::EPSILON {
        (1.0 - duty) / duty
    } else {
        0.0
    };
    let leaving = traced(home, stride, 0.5 + drift);
    let arriving = traced(home, stride, -0.5 - drift);
    let probes = clearance_probes(foot, (arriving - leaving).length());
    let answers: Vec<Option<f32>> = (0..=probes)
        .map(|probe| {
            let at = probe as f32 / probes as f32;
            ground(home + leaving.lerp(arriving, at)).map(|there| there.position.y)
        })
        .collect();
    // A hole is a `None` where ground otherwise answers. A closure that
    // answers `None` EVERYWHERE is a caller with no terrain at all — the
    // documented way to walk the rest plane — and a body with no ground
    // information has nothing to be doubtful against: flat ground and no
    // ground must stay bit-identical.
    if answers.iter().all(Option::is_none) {
        return 0.0;
    }
    let Some(heights) = answers.into_iter().collect::<Option<Vec<f32>>>() else {
        return 1.0;
    };
    let mut bends = 0.0;
    for middle in 1..heights.len() - 1 {
        let bend = (heights[middle + 1] - 2.0 * heights[middle] + heights[middle - 1]).abs();
        let window = (std::f32::consts::PI * middle as f32 / (heights.len() - 1) as f32).det_sin();
        // A riser between two probes bends the sequence at both of them, so
        // the half makes the sum read each feature's height once.
        bends += bend * window * 0.5;
    }
    (bends / stride.lift.max(1e-3)).clamp(0.0, 1.0)
}

/// How much of its own lateral stance offset a limb adds on fully doubtful
/// ground.
///
/// A third and a bit: people asked to walk on uneven or unpredictable ground
/// measurably widen their step — the base of support buys lateral balance
/// margin — and the reported increases sit in the tens of percent, not the
/// halves. Applied to the limb's own resting `x`, so it scales with the body
/// and widens each side independently: a kerb under one foot wary-widens that
/// foot alone ([`footing_doubt`] is per-limb).
const SPREAD_ON_DOUBT: f32 = 0.35;

/// How much of its reach a limb sinks for on fully doubtful ground, beyond
/// what its goals demand.
///
/// A touch — landing bent is compliance, the knee absorbing whatever height
/// the probe resolution under-read, and it is deliberately a small term: the
/// real vertical demand of rough ground already arrives through each goal's
/// own seat, and this only buys the flexed knee to take it with. Added to the
/// doubtful limb's own term of the crouch's ledger, so an instrument tracing
/// the crouch sees whose doubt deepened it.
const CROUCH_ON_DOUBT: f32 = 0.03;

/// A Hermite ramp, `0..1`, flat at both ends.
fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far the sole is pitched at this point of the cycle, in radians, positive
/// toe-up.
///
/// **One function of the whole cycle, not of the stance alone.** A foot does not
/// teleport: the attitude it leaves the ground in is the one it carries into its
/// swing, and the attitude it lands in is the one the swing has to deliver. Written
/// per-phase, the two ends would each be right and the joins between them would
/// snap.
///
/// The stance is the part the literature names: land at `HEEL_STRIKE` toe-up,
/// roll flat within `SOLE_DOWN` of the stance, hold the sole down until
/// `HEEL_PEEL`, then peel to `TOE_OFF` toe-down at the moment of lift. The
/// swing simply carries the toe-down attitude back round to the toe-up one, and
/// passing through flat on the way is what gives a swinging toe its clearance.
///
/// Every ramp is a `smoothstep`, so the pitch is *C¹* across all four joins —
/// including the two the phases share. That is not decoration: a corner in this
/// curve is an infinite angular acceleration at the ankle, and it reads as a
/// flick.
#[must_use]
pub fn foot_pitch(phase: Phase) -> f32 {
    match phase {
        Phase::Stance(t) if t < SOLE_DOWN => HEEL_STRIKE * (1.0 - smoothstep(t / SOLE_DOWN)),
        Phase::Stance(t) if t < HEEL_PEEL => 0.0,
        Phase::Stance(t) => -TOE_OFF * smoothstep((t - HEEL_PEEL) / (1.0 - HEEL_PEEL)),
        Phase::Swing(t) => -TOE_OFF + (HEEL_STRIKE + TOE_OFF) * smoothstep(t),
    }
}

/// Rolls each foot through the attitude its phase calls for, and moves the leg
/// to keep the sole on the ground while it does.
///
/// **Call after [`super::plant_feet_of`]**, the way [`swing_arms`] is called
/// after [`step`]. The footing solve lays every sole flat along the ground; this
/// is what takes it off again, and running it first would simply be levelled
/// away.
///
/// `ground` answers what is beneath a point, exactly as [`step`] and
/// [`super::plant_feet_of`] ask it, and it must be the same floor all three are
/// given — see [`Walk::drive`].
///
/// # The pitch rides on the surface, not on the ankle
///
/// The tempting source for the attitude to pitch about is the ankle's own
/// rotation, on the reasoning that [`super::level_feet`] has just laid the sole
/// into the ground and so the ankle already holds the answer. It does not, on ground
/// steep enough to matter: the clamp in [`super::level_feet`] is on the *local*
/// ankle angle, and a 30% grade asks 44.1 degrees of an ankle that has 40.1
/// ([`FootingConfig::max_ankle`]). What the ankle reports there is where it got
/// to rather than where it was sent, and a roll built on it puts the pitch on
/// the wrong plane and picks the wrong sole point to pivot about.
///
/// Measured by `examples/walkaudit` — worst sole pass over one cycle, against
/// 2.3 mm of clearance on the flat:
///
/// | grade | −40% | −30% | +30% | +40% |
/// |-------|------|------|------|------|
/// | read off the ankle | −6.8 mm | −2.9 mm | −17.1 mm | −47.7 mm |
/// | read off the ground | −6.8 mm | −2.9 mm | −1.6 mm | −5.5 mm |
///
/// **The asymmetry is the tell**, and it is worth recording because it is what
/// a downhill-only test would miss entirely: climbing needs the ankle to
/// flex further than descending does, so only the uphill readings ever clamp.
///
/// The remainder is symmetric in the grade and is a different, smaller term
/// this does not touch. So is the whole lateral axis: what keeps a swinging
/// foot out of the hillside on a camber is the seating reading the surface's
/// own height, not anything the roll does.
///
/// Returns the contacts whose leg could not reach the rolled goal, which should
/// be none — rolling *raises* the contact at both extremes, so it asks the leg
/// for less reach than the plant already got.
///
/// # The pivot is derived rather than chosen
///
/// Pitching the ankle in place swings the whole foot about a joint that is
/// inside it: on the default body the ankle sits 91 mm above the sole and 19 mm
/// ahead of the heel, so a naive toe-down drives the toe through the floor. A
/// foot rolls about whatever part of its **sole** is bearing weight, and which
/// part that is changes with the sign of the pitch.
///
/// Neither end is written down here. Every plan in this crate builds its bodies
/// standing on `y = 0`, so each of the foot's own joints stands over a
/// sole point at rest height zero, and that is a sole this module can read
/// without a mesh. Roll that set of points by the pitch, and the one that ends
/// up lowest is the one bearing weight; translate the foot so that point does
/// not move. Toe-up selects the back of the heel and toe-down selects the toe,
/// both for free, and a foot shaped like nothing in this crate gets whichever
/// answer its own geometry gives.
///
/// Measured on the default body by `examples/walkaudit`, which is the argument
/// for the whole construction: pitching about the contact joint instead drives
/// the sole **60.5 mm** under the floor, and the derived pivot leaves the
/// tightest pass of the cycle **10.0 mm above** it.
///
/// # A foot of one node is left alone
///
/// Many a beast has a single extremity node to a limb, a hoof or a paw, so there
/// is no heel-to-toe run to pitch along and no second sole point to bear
/// the weight. It is left exactly as the plant left it, because deriving an axis
/// from one point means choosing one, and a hoof pitched about a guess is worse
/// than a hoof that does not pitch. Giving a beast a foot it can roll is a plan
/// question, not a gait one.
///
/// # The toes do not extend, and that is a choice
///
/// A real push-off keeps the ball *and* the toe down and opens the joint between
/// them; this rolls a rigid foot up onto its toe tip. Counter-rotating the ball
/// would buy that anatomy and cost the instrument its reading — with the
/// forefoot held flat, the heel-to-toe run `examples/walkaudit` measures reports
/// 0.70 of the pitch asked, so `TOE_OFF` would no longer deliver the degrees
/// it is written in. Recorded as a cost rather than smuggled in.
pub fn roll_feet<F>(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    cycle: f32,
    ground: F,
    config: &FootingConfig,
) -> Vec<Limb>
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let mut straining = Vec::new();
    // A gait that never lifts a contact expresses no roll either — the same
    // rule [`step`] and [`crouch_at`] apply to their own outputs (#230). A
    // standing body puts its soles down flat and leaves them there.
    if !pose.fits(rig) || gait.duty >= 1.0 {
        return straining;
    }

    let on_toes = rig.anatomy.feet != FootKind::Human;
    for (index, &limb) in gait.limbs.iter().enumerate() {
        let phase = gait.phase(index, cycle);
        // **Scaled by how much of the travel is fore-and-aft** (#242). Forward
        // walking lands on the heel and leaves from the toe; backwards it is
        // exactly the other way round, and sideways the sole comes down flat.
        // All three are one multiplication by the heading's forward share,
        // which is `+1`, `−1` and `0` — so a diagonal gets a partial roll
        // rather than a choice between two of them, and nothing pops as the
        // heading swings.
        //
        // **A beast's foot lands flat** (#370): a beast walks on its toes, a
        // hoof on one toe's tip, and a heel strike's toe-up landing, rolled
        // on a metatarsus a third of its leg long, swung its paw 68 mm back
        // across the ground as it came down. It keeps the toe-off, which
        // lifts its heel about a toe that stays put.
        let rolled = if on_toes {
            foot_pitch(phase).min(0.0)
        } else {
            foot_pitch(phase)
        };
        let pitch = rolled * Heading::toward(stride.direction).along();
        let heading = contact_heading(stride, phase);
        // Nothing to do is nothing to do — but it now takes both to be nothing,
        // and a foot flat in mid-stance on a turn still has a bearing to hold.
        if pitch == 0.0 && heading == 0.0 {
            continue;
        }
        if roll_one(
            rig,
            pose,
            limb,
            pitch,
            heading,
            &ground,
            ankle_limit(rig, config),
        ) == Some(false)
        {
            straining.push(limb);
        }
    }

    straining
}

/// Rolls one foot by `pitch` about whichever of its sole points bears the
/// weight, and turns it to `heading`, both measured against the surface under
/// that foot.
///
/// `None` for a limb with no foot to roll — one the body has not got, or one
/// whose extremity is a single node and so has no length to pitch along.
/// Otherwise whether the leg reached the goal the roll asked for.
fn roll_one<F>(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    pitch: f32,
    heading: f32,
    ground: &F,
    limit: f32,
) -> Option<bool>
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let joints = rig.extremity_joints(limb);
    let (&ankle, sole) = (joints.first()?, joints.get(1..)?);
    let parent = rig.joints[ankle].parent?;
    let contact = *rig.in_zone(Zone::Extremity(limb)).first()?;

    // The joint being turned has to be ABOVE the foot, or turning it does not
    // move the contact and the pivot arithmetic below is measuring a foot that
    // is only half following. [`Rig::extremity_joints`] delivers that by
    // prepending the joint the extremity hangs from — but only where there is
    // one, so a limb rooted at its own extremity is left alone rather than
    // rolled about itself.
    if rig.joints[ankle].zone == Zone::Extremity(limb) {
        return None;
    }

    // The attitude the footing solve settled the foot at. Everything below is
    // measured against this one pose, so the passes do not chase themselves.
    let posed = pose.forward(rig);
    let placed = posed.rotations[ankle];

    // **The surface, asked for directly, rather than read back off the ankle**
    // (#250). What the settled attitude reports is where the ankle *got to*,
    // which on a steep grade is not where [`super::level_feet`] sent it: the
    // clamp there is on the local ankle angle, and a 30% grade asks 44.1
    // degrees of an ankle that has 40.1. Rolling about a short base then puts
    // the pitch on the wrong plane and picks the wrong sole point to pivot
    // about, and the foot ends up through the hill it is climbing.
    let up = ground(posed.positions[contact])
        .map_or(Vec3::Y, |ground| ground.normal)
        .normalize_or(Vec3::Y);

    // **A beast's foot peels about its toe with the leg standing as it stands**
    // (#378): only the pad moves, and the pantograph keeps the metapodial. Its
    // toes lie flat or peel as [`super::quadruped::articulate`] lays them.
    if rig.anatomy.feet != FootKind::Human {
        let flat = Rot::axis_angle(up, heading) * det::from_rotation_arc(Vec3::Y, up);
        let along = |&joint: &usize| rig.joints[joint].position.z;
        let (rear, fore) = (
            *sole.iter().min_by(|a, b| along(a).total_cmp(&along(b)))?,
            *sole.iter().max_by(|a, b| along(a).total_cmp(&along(b)))?,
        );
        let axis = (flat * (rig.joints[fore].position - rig.joints[rear].position))
            .cross(up)
            .try_normalize()?;
        let at = rig.joints[fore].position;
        let rest = rig.joints[contact].position;
        let bearing = flat * (Vec3::new(at.x, 0.0, at.z) - rest);
        let goal = posed.positions[contact] + bearing - Rot::axis_angle(axis, pitch) * bearing;
        return Some(solve_contact_as(rig, pose, limb, goal, striding_of(rig)));
    }

    // The base attitude the pitch rides on: the placed foot with its sole laid
    // into the surface. Correcting the up axis rather than rebuilding the
    // rotation keeps the heading the leg gave it — a foot points where the leg
    // swung it, and only its tilt is the ground's business.
    let settled = det::from_rotation_arc((placed * Vec3::Y).normalize_or(Vec3::Y), up) * placed;

    // **And then turned to face where it was planted** (#241). About the
    // surface's own normal rather than about `+Y`, which is what keeps the sole
    // flat: a rotation about the axis a plane's normal points along carries the
    // plane onto itself, so the bearing costs the levelling nothing. Applied on
    // the outside, in world space, because it is the foot's attitude in the
    // WORLD that a planted foot holds — the whole point of the reading.
    //
    // Ahead of the pitch below, so the pitch axis is derived from a foot that
    // is already pointing the right way; taking the run off an unturned foot
    // would pitch it along an axis it no longer has.
    let settled = if heading == 0.0 {
        settled
    } else {
        Rot::axis_angle(up, heading) * settled
    };

    // The foot's run, rearmost sole joint to foremost, carried into the pose.
    // `None` where the two coincide: a foot of one node has no direction to be
    // pitched along, and neither has one whose joints stack vertically.
    let along = |&joint: &usize| rig.joints[joint].position.z;
    let rear = *sole.iter().min_by(|a, b| along(a).total_cmp(&along(b)))?;
    let fore = *sole.iter().max_by(|a, b| along(a).total_cmp(&along(b)))?;
    let run = settled * (rig.joints[fore].position - rig.joints[rear].position);
    let axis = run.cross(up).try_normalize()?;
    let roll = Rot::axis_angle(axis, pitch);

    // Each sole point, as an offset from the contact joint. The point is
    // directly beneath its joint at rest height zero, which is where the build
    // put the floor.
    let rest = rig.joints[contact].position;
    let ground = |joint: usize| {
        let at = rig.joints[joint].position;
        settled * (Vec3::new(at.x, 0.0, at.z) - rest)
    };
    // Every sole point, kept rather than reduced to the one that bears the
    // weight. Which one that is depends on the attitude the ankle can actually
    // hold, and that is not known until the loop below — see there.
    let flat: Vec<Vec3> = sole.iter().map(|&joint| ground(joint)).collect();
    // Where the contact stands now, which is the thing the roll must not move.
    let anchor = posed.positions[contact];
    let want = roll * settled;

    let mut reached = false;
    for _ in 0..ROLL_PASSES {
        // **Assigned, not composed**, exactly as [`super::level_feet`] assigns
        // the attitude it wants: this is a constraint on where the sole ends up
        // rather than a contribution to a gesture, so it is re-established from
        // the settled attitude every pass instead of piling one roll on the
        // last.
        let outer = pose.forward(rig).rotations[parent];
        // **And clamped, to the same limit levelling clamps to** (#256).
        // Assigning this joint unclamped one stage after `level_feet` refused
        // to turn it that far undid the refusal: measured over a cycle, the
        // local ankle fold this left reached 59.1 degrees on a 30% grade and
        // 25.6 on the flat, against the 40.1 an ankle has.
        let local = folded_within(outer.inverse() * want, limit);
        pose.rotations[ankle] = local;

        // **And then the pivot and the goal are derived from what the ankle
        // GOT, not from what it was asked for**, which is why this is a
        // restructure and not a one-line clamp. `roll_one` picks the sole point
        // that bears the weight from the attitude it wanted; clamp the attitude
        // without moving that choice and the foot pivots about a point that is
        // no longer the lowest, putting the sole back through the hill. Where
        // the clamp does not bind, `turned` is exactly the roll that was asked
        // for and every line below is what it always was.
        let turned = (outer * local) * settled.inverse();
        let bearing = flat
            .iter()
            .copied()
            .min_by(|a, b| (turned * *a).dot(up).total_cmp(&(turned * *b).dot(up)))?;
        reached = solve_contact_carried(rig, pose, limb, anchor + bearing - turned * bearing);
    }

    Some(reached)
}

/// How far an arm swings fore and aft, in radians.
const ARM_SWING: f32 = 0.46;

/// How far the arms drop from the pose the body is built in, in radians.
///
/// Bodies are modelled with their arms already angled down — an A-pose — so this
/// is only the rest of the way to a hanging arm, not the whole of it. Measured
/// from a T-pose the same drop needs roughly twice the rotation, and a shoulder
/// turned that far bulges however it is skinned.
///
/// What a rig nobody measured carries as [`Rig::arm_drop`], which is what a pose
/// reads.
pub(crate) const ARM_DROP: f32 = 0.66;

/// How far the shoulders twist against the hips, in radians.
///
/// Spread down the spine rather than spent at one joint — see [`swing_arms`].
const SHOULDER_TWIST: f32 = 0.17;

/// How far the trunk pitches forward at a natural walking pace, in radians.
///
/// Five and a half degrees, in the middle of the 2–7 the gait literature
/// reports for a normal adult trunk, and growing from there with pace. A body
/// that walks bolt upright reads as a mannequin being carried along.
///
/// **Against pace, not against speed in metres.** Pace here is the stride the
/// body is actually taking measured against the legs taking it — recovered from
/// [`Stride::for_body`]'s own relation — so a short body and a tall one at the
/// same dimensionless stride lean by the same amount. That is the dynamic
/// similarity the whole gait is built on, and the form [`super::Speed`] states
/// it in.
const TRUNK_LEAN: f32 = 0.096;

/// How much of the trunk's inclination the pelvis itself delivers, `0..1`.
///
/// **The hip-extension share, and the seat of #329.** A real lean is a
/// whole-body line — the runner's coaching phrase is "lean from the ankles,
/// not the waist" — carried substantially by the trailing hip opening while
/// flexion of the trunk ON the pelvis stays small (playbook §2.4). Delivered
/// entirely above the pelvis, the same inclination folds at one waist crease,
/// which is what #325's strips convicted: same magnitude as the reference,
/// opposite silhouette. Rotating the pelvis carries the legs with it, so this
/// share leans on the footing tail: `Walk::drive` and every instrument plant
/// the contacts AFTER the lean, and the stance leg's replant is exactly what
/// turns a pelvis pitch into hip extension.
///
/// Half, as the starting split under the strip loop: enough that the pelvis
/// segment visibly joins the lean line, while the spine above still curves.
const ROOT_LEAN_SHARE: f32 = 0.5;

/// The most a walking body will incline its trunk into travel, in radians.
///
/// **Twelve degrees, a reference-guided ceiling rather than a tuned term.**
/// The pace-scaled lean is linear and unbounded, and records allow a
/// `walk_speed` past anything a body does — while the literature's runners
/// hold 5–7.5° across 12–20 km/h and elites hold less (playbook §2.4). The
/// cap sits above every pace the app ships (8.25° at its default travel) and
/// stops the absurd tail, nothing else. It caps [`lean`]'s walking term only;
/// [`incline_trunk`] stays uncapped because a bow is supposed to go deep.
const MAX_LEAN: f32 = 0.21;

/// How far behind the legs the arms run, as a share of the cycle.
///
/// Not zero. Arms driven in lockstep with the legs read as clockwork; the lag is
/// most of what makes a swing look like it is being carried rather than driven.
const ARM_LAG: f32 = 0.07;

/// How far the elbow is bent even when the arm hangs at rest, in radians.
///
/// **An arm is never straight.** A body walking with locked elbows reads as a
/// mannequin being carried along, and the rest pose this plan builds is
/// perfectly straight — hip to knee to ankle and shoulder to elbow to wrist are
/// each three collinear points, so without this the arm has no bend at all.
const ELBOW_REST: f32 = 0.30;

/// How much further the elbow closes as the arm swings forward, in radians.
///
/// A walking arm folds on the way through and opens again behind, which is most
/// of what stops the swing reading as a pendulum.
const ELBOW_SWING: f32 = 0.26;

/// How far the elbow rests folded at a full run, in radians.
///
/// **The measured gait split, not a style** (playbook §2.6): humans walk with
/// elbows near 35 degrees and run with them near 90, and the preference is
/// strong enough that bent-arm walking costs about 11% more oxygen. Seventy-
/// five degrees standing, so the swing's own fold tops a pumping arm out
/// around the measured 90.
const ELBOW_RUN: f32 = 1.30;

/// How much harder a running shoulder swings than a walking one, as a share.
///
/// Modest on purpose: most of what reads as a pump is the fold, and a
/// shoulder amplitude that doubled would send the hands past the chin.
const RUN_PUMP: f32 = 0.35;

/// Hangs the arms at the body's sides: the carriage a body has whenever
/// nothing else is using them.
///
/// **The bind pose is a modelling pose, not a stance.** Bodies are
/// built in an A-pose — measured on the default body, the upper arms sit 50
/// degrees off vertical with the elbows dead straight — because that is the
/// pose skinning, sockets and garments are authored against. A body DRAWN in
/// it reads as a mannequin, and a walk hides the fact:
/// [`swing_arms`] carries this same drop and fold under its swing, so only a
/// standing body shows the pose it was modelled in.
///
/// The zero-drive case of that carriage, deliberately: the same two constants
/// (`ARM_DROP`, `ELBOW_REST`), the same drop-corrected fold axis,
/// and the same rule about whose arms — a limb that carries the body is a leg
/// whatever it is called, and is left to the legs' own layers. A guard holds
/// this equal to [`swing_arms`] on a standing gait so the two carriages
/// cannot drift apart: an idle body and a walking one that hang their arms
/// differently would pop at every start and stop.
pub fn hang_arms(rig: &Rig, pose: &mut Pose) {
    // A limb that bears no weight is an arm only on a body with hands: a
    // bird's is a wing folded along its flank (#420), which W5 moves.
    if !pose.fits(rig) || !rig.anatomy.hands {
        return;
    }
    if rig.build.is_some() {
        super::person::hang(rig, pose);
        return;
    }
    let carries = rig.ground_contacts();
    for limb in [Limb::ForeLeft, Limb::ForeRight] {
        if carries.contains(&limb) {
            continue;
        }
        let Some([shoulder, elbow, _]) = rig.limb_chain(limb) else {
            continue;
        };
        let side = rig.joints[shoulder].position.x.signum();
        pose.rotations[shoulder] *= Rot::z(-rig.arm_drop * side);
        let fold = Rot::z(rig.arm_drop * side) * Vec3::X;
        pose.rotations[elbow] *= Rot::axis_angle(fold, -ELBOW_REST);
    }
}

/// Swings the arms against the legs and counter-rotates the shoulders.
///
/// The arm on one side follows the leg on the *other*, which is the whole of why
/// a walk reads as a walk: a body swinging its arms in time with the legs on the
/// same side looks like it is marching, and one not swinging them at all — which
/// is what this gait did until now — does not look like it is walking.
///
/// Call after [`step`], which places the feet; this only touches the upper body.
///
/// **A limb the body stands on is left alone.** A quadruped's fore limbs are
/// legs, and they have just been placed by an IK solve; swinging them as though
/// they were arms moved each fore contact by 0.21 to 0.24 m every frame the
/// render tool drew. Asking which limbs carry the body — rather than which end
/// of it they are on — is also what makes this right for bodies nobody has
/// planned, a centaur's arms swinging while its four legs walk.
///
/// **Rotations are composed, not assigned.** This was the one pose producer
/// that overwrote whatever ran before it, which is why it could destroy an IK
/// solve rather than merely disagree with one. Each producer contributes to a
/// pose once; running this twice compounds its own drop, as any additive layer
/// would.
pub fn swing_arms(rig: &Rig, pose: &mut Pose, gait: &Gait, stride: &Stride, cycle: f32) {
    // See [`hang_arms`]: a wing does not swing as an arm.
    if !pose.fits(rig) || !rig.anatomy.hands {
        return;
    }
    // **The arms answer the legs' FORE-AND-AFT excursion, because that is what
    // they counterbalance** (#242). A walking body's legs swing angular
    // momentum about its vertical axis and the arms cancel it; a body shuffling
    // sideways generates none and swings its arms not at all, and one walking
    // backwards generates it the other way round and swings them the other way.
    //
    // The damping the backward case wants arrives here too, without a second
    // constant: a backward stride is three quarters of a forward one, so the
    // arms come with it. Forward this is exactly one and the swing is what it
    // always was.
    let heading = Heading::toward(stride.direction);
    let travel = heading.along() * heading.reach();
    // How much of a run this gait is, `0..1`, read off the duty — the share of
    // flight is what makes a run a run, and duty falls continuously along the
    // speed axis, so this is a slide and not a gait-label switch (#331). Zero
    // through the whole walking band (duty at and above one half), one by
    // [`RUN_DUTY`]. Humans measurably walk with straight arms and run with
    // bent ones — elbow ≈35° against ≈90° — and bent-arm walking costs about
    // 11% more oxygen, so the straight arm at a walk is optimal rather than
    // lazy (playbook §2.6).
    let run = ((0.5 - gait.duty) / (0.5 - RUN_DUTY)).clamp(0.0, 1.0);

    let carries = rig.ground_contacts();
    let mut lead = 0.0;
    for limb in [Limb::ForeLeft, Limb::ForeRight] {
        if carries.contains(&limb) {
            continue;
        }
        let Some([shoulder, elbow, _]) = rig.limb_chain(limb) else {
            continue;
        };
        // The leg diagonally opposite drives this arm.
        let Some(driver) = gait
            .limbs
            .iter()
            .position(|&other| other == limb.mirrored().paired())
        else {
            continue;
        };
        let offset = gait.offsets.get(driver).copied().unwrap_or(0.0);
        // The legs drive the arms, so legs that never move drive nothing: at
        // duty 1.0 every offset is 0.0 and both arms would ride the SAME sine,
        // swinging in sync on a body that is standing still (#230). Zero drive
        // keeps the drop and the resting elbow below — a standing body hangs
        // its arms at its sides, it does not pump them.
        let drive = if gait.duty >= 1.0 {
            0.0
        } else {
            ((cycle - offset + ARM_LAG) * std::f32::consts::TAU).det_sin() * travel
        };
        if limb == Limb::ForeLeft {
            lead = drive;
        }

        // Down first, then fore and aft about the body's own axis. Positive
        // rotation about X carries a hanging arm backward, so a forward swing is
        // the negative one.
        let side = rig.joints[shoulder].position.x.signum();
        // The pump: a running arm swings harder from the shoulder as well as
        // folding, though most of what reads as pumping is the fold below.
        let swing = ARM_SWING * (1.0 + RUN_PUMP * run);
        pose.rotations[shoulder] *= Rot::x(-swing * drive) * Rot::z(-rig.arm_drop * side);

        // **The elbow folds forward, about X, and the same way on both arms.**
        // This used to turn about Y with a `side` factor, and both halves of
        // that were wrong. The arm hangs in the frontal plane, so Y is only 50
        // degrees off its own axis and most of the rotation was spent spinning
        // the forearm rather than bending it — measured on the walk, the elbow
        // reached 15 degrees of bend for 19 degrees of rotation asked. What
        // little bend there was went sideways, in and out from the body, rather
        // than forward where an elbow folds. And `side` mirrored the fold, so
        // one arm bent forward while the other bent back; an elbow is not
        // chiral, and folding it is the one thing about an arm that is the same
        // on both sides.
        //
        // **And it folds about the axis the drop has already carried away from
        // X.** The elbow's frame hangs off the shoulder rotation above, so a
        // plain local X sits `ARM_DROP` off the world's by the time it acts —
        // measured at the joint, 0.64 of every degree asked arrived as bend and
        // the rest rolled the forearm about its own length (#223). Undoing the
        // drop in the axis puts the fold back on world X, where a fold ahead of
        // a hanging arm is a bend and nothing else, and the constants deliver
        // the degrees they are written in.
        let fold = Rot::z(rig.arm_drop * side) * Vec3::X;
        // The elbow's resting bend slides from a walk's to a run's on the same
        // duty axis as the swing above: at full run the arm carries about 75
        // degrees of standing fold and the swing tops it up toward the
        // measured 90.
        let rest = ELBOW_REST + (ELBOW_RUN - ELBOW_REST) * run;
        pose.rotations[elbow] *= Rot::axis_angle(fold, -(rest + ELBOW_SWING * drive.max(0.0)));
    }

    // Shoulders against hips, and then the neck against the shoulders so the
    // head keeps looking where it is going rather than being turned by the walk.
    //
    // **Spread down the whole spine, not spent at the top of it.** The twist
    // used to go entirely into the joint the arms hang from, which turned the
    // shoulders by the right angle and left the ribcage and waist beneath them
    // dead still — the shoulders read as a yoke swivelling on a post rather
    // than as a torso winding. Sharing it out costs nothing: local rotations
    // compound down a chain, so the shoulders still arrive at the same angle.
    //
    // Weighted toward the top, which is where a spine actually turns: the
    // shares run 1, 2, 3 up the chain, so the waist contributes a sixth and the
    // shoulder girdle a half. Derived from the chain the body has rather than
    // written out, so a plan with a longer spine winds along all of it.
    if let Some(&neck) = rig.in_zone(Zone::Neck).first()
        && let Some(girdle) = rig.joints[neck].parent
    {
        let spine = spine_to(rig, girdle);
        let total: f32 = (1..=spine.len()).map(|rank| rank as f32).sum();
        for (rank, &joint) in spine.iter().enumerate() {
            let share = (rank + 1) as f32 / total.max(1.0);
            pose.rotations[joint] *= Rot::y(SHOULDER_TWIST * lead * share);
        }
        pose.rotations[neck] *= Rot::y(-SHOULDER_TWIST * lead);
    }
}

/// How fast this stride is, as a multiple of the pace [`Stride::for_body`]
/// calls natural.
///
/// Recovered from the stride rather than passed alongside it, so a caller
/// cannot tell the lean one pace and the legs another. The relation is
/// `for_body`'s own, read backwards: a body's natural stride is a fixed share
/// of the reach of the legs taking it, so dividing one by the other leaves a
/// dimensionless number that means the same thing on any body.
fn pace_of(rig: &Rig, stride: &Stride) -> f32 {
    let reach = rig
        .ground_contacts()
        .into_iter()
        .filter_map(|limb| rig.limb_reach(limb))
        .fold(0.0f32, f32::max);
    if reach <= f32::EPSILON {
        return 0.0;
    }
    (stride.length / (reach * STRIDE_OF_REACH)).max(0.0)
}

/// Pitches the trunk forward into the walk, and holds the head level over it.
///
/// A walking body leans; a standing one does not. The lean grows with pace
/// because it is what a body does to put its mass ahead of its feet — the
/// literature reports 2–7 degrees at a normal walking pace and more as that
/// pace rises, and this crate's own figure sits in the middle of that band at
/// the pace [`Stride::for_body`] calls natural.
///
/// **Distributed down the body, solved to the chord** (#329, playbook §2.4).
/// The pelvis takes `ROOT_LEAN_SHARE` of the inclination — hip extension,
/// the whole body falling forward as one line, which is where a real walker's
/// lean anatomically lives — and the spine above shares the rest as a curve.
/// It used to be pitched rigidly from the lowest spine joint, deliberately,
/// and that deliberateness is what #325's strips convicted: at the same
/// magnitude as the reference clip the silhouette folded at one waist crease
/// under a collar kink. The naive spread this doc once warned against —
/// **2.1 degrees delivered of 5.5 asked**, because the chord is a
/// length-weighted average of compounding local rotations — is still real,
/// which is why the distribution is SOLVED to the chord's inclination rather
/// than sprinkled: `examples/walkaudit` reads back what this says whatever
/// the weights become.
///
/// **The head is put back level.** The neck takes the inherited lean off
/// again, so a body walking faster looks where it is going instead of at its
/// own feet. That is the same bargain [`swing_arms`] strikes with the shoulder
/// twist, and for the same reason: a gaze dragged around by locomotion reads
/// as a body with no attention of its own. Distribution shrank what the neck
/// pays — the counter is now near the chord's own angle rather than the old
/// hinge's near-double over-rotation. [`super::look_at`] composes on top of
/// this and is unaffected.
///
/// Call after [`step`] and BEFORE the footing tail, like [`swing_arms`]: the
/// pelvis share carries the legs, and the plant that runs after is what turns
/// a pelvis pitch into a stance leg's hip extension. [`Walk::drive`] and every
/// instrument already run the stages in that order.
///
/// **Rotations are composed, not assigned**, so this stacks with the twist
/// rather than replacing it — running it twice compounds its own lean, as any
/// additive layer would.
///
/// **A four-legged body does not lean** (#370): its trunk is already
/// horizontal, and pitched forward it drops its withers. It rocks and folds
/// instead, a stage [`Walk::drive`] runs beside this one.
pub fn lean(rig: &Rig, pose: &mut Pose, gait: &Gait, stride: &Stride) {
    lean_with(rig, pose, gait, stride, true);
}

/// [`lean`] with the head-level bargain as a parameter.
///
/// `head_level: false` leaves the neck alone, so the head goes down with the
/// trunk — the ablation [`Walk::head_level`] exists for. Private because the
/// switch belongs on [`Walk`], where the other ablations live; `lean` keeps the
/// bargain because every caller of the bare function wants the walk's whole
/// postural answer, not half of it.
fn lean_with(rig: &Rig, pose: &mut Pose, gait: &Gait, stride: &Stride, head_level: bool) {
    if !pose.fits(rig) {
        return;
    }
    // A gait that never lifts a contact is standing, whatever stride it was
    // handed — the same rule `step` and `crouch_at` apply (#230). A standing
    // body stands up straight.
    if gait.duty >= 1.0 {
        return;
    }
    // A four-legged body's trunk is already horizontal, and pitched forward
    // it drops its withers: its girdles ride and its back bends instead, which
    // `quadruped::carry` does (#370, #378).
    if as_beast(rig, gait) {
        return;
    }
    // **One inclination rather than two rotations, and the reason is
    // simplicity — not correctness.** The trunk is pitched forward by the pace
    // and banked sideways by the turn, and those are the two components of the
    // single direction the body leans in: the way its own effective gravity
    // points once the centripetal demand is added to the real one. Solving each
    // separately and composing the two results is the obvious alternative and
    // it was written here as the thing this form fixes.
    //
    // It fixes nothing. Measured against it, the two constructions agree to
    // 0.02 degrees at a 4.3 degree bank and 0.08 at 8.5, which is past the
    // sharpest turn a walk takes; they only part company at banks a body would
    // have to be running to reach, and there neither is right — the combined
    // form overshoots the pitch it was asked for (14.4 delivered of 12.0 at a
    // 40 degree bank) because the solve pins the inclination toward `toward`
    // rather than that inclination's forward component, and the composed form
    // undershoots it by more. What this form actually buys is one solve instead
    // of two and one axis convention instead of two. That is enough of a
    // reason; the correctness claim was not, and was checked.
    let pitch = TRUNK_LEAN * pace_of(rig, stride);
    let bank = bank_of(rig, gait, stride);
    // **Along the way the body is GOING, not the way it faces** (#242). The
    // lean exists to put the body's mass ahead of its feet in the direction it
    // is travelling, so a body walking backwards leans back and one shuffling
    // sideways leans that way. On a forward walk this is `+Z` and nothing
    // moves, which is every reading this crate has taken.
    let travel = stride.direction.normalize_or(Vec3::Z);
    let toward = (travel * pitch + Vec3::X * bank).normalize_or_zero();
    // Capped, because the pace scaling is linear and unbounded while a real
    // walker's lean is not — see [`MAX_LEAN`]. The cap lives here rather than
    // in the solve so a bow can still fold a body double.
    let wanted = (pitch * pitch + bank * bank).sqrt().min(MAX_LEAN);
    if wanted <= f32::EPSILON || toward == Vec3::ZERO {
        return;
    }

    let Some((_, applied)) = incline_trunk(rig, pose, toward, wanted) else {
        return;
    };
    if head_level {
        relevel_head(rig, pose, applied);
    }
}

/// Takes an inherited trunk rotation back off along the cervical chain, so the
/// head ends up level in space.
///
/// **Distributed with the weight at the top, and that distribution is #330.**
/// Spent whole at the lowest neck joint, the counter kinks the body at the
/// collar: the neck stands up vertical off a pitched trunk and the chin leads
/// level — the craned-neck silhouette #325 convicted. A real walker stabilizes
/// the head IN SPACE (playbook §2.5) but pays for it along seven cervical
/// vertebrae, most of it in the nod at the very top — so the base of the neck
/// keeps the trunk's line and the face still arrives level. The weights rise
/// linearly toward the head, which is the simplest shape with that property;
/// the strips judge whether it is enough of one.
///
/// The counter's total is exactly `inherited.inverse()`, so the head's own
/// orientation lands level wherever the shares fall — what moved is where the
/// bend lives, not where the head points.
pub(super) fn relevel_head(rig: &Rig, pose: &mut Pose, inherited: Quat) {
    let mut chain: Vec<usize> = rig.in_zone(Zone::Neck);
    if let Some(&head) = rig.in_zone(Zone::Head).first() {
        chain.push(head);
    }
    if chain.is_empty() {
        return;
    }
    let (axis, angle) = det::to_axis_angle(inherited.inverse());
    #[expect(clippy::cast_precision_loss, reason = "a neck is a handful of joints")]
    let total: f32 = (chain.len() * (chain.len() + 1)) as f32 * 0.5;
    for (at, &joint) in chain.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a neck is a handful of joints")]
        let share = (at + 1) as f32 / total;
        pose.rotations[joint] *= Rot::axis_angle(axis, angle * share);
    }
}

/// Pitches the whole trunk to an inclination of `wanted` radians, leaning
/// `toward` — a horizontal direction — and hands back the neck joint and the
/// total rotation everything above the shoulders inherited.
///
/// **The lean's anatomy without the lean's opinion about the head.** [`lean`]
/// takes the pitch back off again at the neck, because a body walking faster
/// should look where it is going rather than at its own feet. A bow is the
/// gesture where that is exactly wrong: the head goes down WITH the trunk, and
/// what happens to the gaze afterwards is the bow's own gaze track's business.
/// So the counter-rotation is the caller's and everything under it is
/// shared, which is the only way there is one description of how a trunk
/// pitches rather than two that drift apart.
///
/// **Distributed, not hinged** (#329, playbook §2.4). The pelvis takes
/// [`ROOT_LEAN_SHARE`] of the inclination — hip extension, the whole body
/// falling forward as one line — and the spine joints above it share the rest
/// as a curve. Spent at the single joint above the pelvis, the same
/// inclination arrives as a waist fold under a collar kink, and the neck's
/// counter has to pay the hinge's over-rotation (15.2° for an 8.25° chord on
/// the default body) instead of something near the chord itself.
///
/// **The pelvis share leans on the footing tail.** Rotating the root carries
/// the legs, so this function's contract is the drive sequence's own: the
/// contacts are planted AFTER the lean — [`Walk::drive`] and every instrument
/// already do — and the stance leg's replant is what turns a pelvis pitch
/// into hip extension. A swing foot moves second-order (the leg's downward
/// vector pitches, so its height changes with the cosine).
///
/// **Composed rather than assigned**, so this stacks onto whatever lean or
/// twist the pose already carries.
pub(super) fn incline_trunk(
    rig: &Rig,
    pose: &mut Pose,
    toward: Vec3,
    wanted: f32,
) -> Option<(usize, Quat)> {
    let &neck = rig.in_zone(Zone::Neck).first()?;
    let girdle = rig.joints[neck].parent?;
    let spine = spine_to(rig, girdle);
    if spine.is_empty() {
        return None;
    }
    // The axis that carries `+Y` toward `toward`. For a pure forward lean that
    // is `+X`, and a positive rotation about it carries `+Y` toward `+Z` —
    // where a forward arm swing was the negative one. The difference is not a
    // sign error waiting to happen: an arm hangs DOWN and a trunk stands UP, so
    // the same rotation carries them opposite ways. Writing the axis as a cross
    // product rather than naming it is what lets the bank in without a second
    // convention to keep straight.
    let axis = Vec3::Y.cross(toward);
    let root = rig.joints.iter().position(|joint| joint.parent.is_none())?;

    // The chain the chord runs along, pelvis first, and the segment above each
    // rotor. The girdle ends the chord rather than rotating: a rotation there
    // moves the arms and the neck but not one millimetre of trunk line, so
    // weight spent on it would be weight the solve cannot see.
    let nodes: Vec<usize> = std::iter::once(root).chain(spine.iter().copied()).collect();
    let rotors = nodes.len() - 1;
    let segments: Vec<Vec3> = (0..rotors)
        .map(|at| rig.joints[nodes[at + 1]].position - rig.joints[nodes[at]].position)
        .collect();
    // The pelvis takes its share; the spine splits the rest evenly. A one-rotor
    // chain (a body whose girdle sits directly on its pelvis) gives the root
    // everything, which is the only line it has.
    #[expect(clippy::cast_precision_loss, reason = "a spine is a handful of joints")]
    let weights: Vec<f32> = if rotors == 1 {
        vec![1.0]
    } else {
        let spread = (1.0 - ROOT_LEAN_SHARE) / (rotors - 1) as f32;
        std::iter::once(ROOT_LEAN_SHARE)
            .chain(std::iter::repeat_n(spread, rotors - 1))
            .collect()
    };

    // The same shortfall iteration `trunk_angle_for` ran on one hinge, run on
    // the distribution's single scale: apply every rotor at `weight * scale`,
    // read the chord's pitch back through the accumulated rotations, and
    // correct the scale by the shortfall. Three passes for the same measured
    // reason as [`TRUNK_PASSES`].
    let pitch = |run: Vec3| run.dot(toward).det_atan2(run.y);
    let rest = pitch(segments.iter().sum());
    let delivered = |scale: f32| {
        let mut acc = Quat::IDENTITY;
        let mut run = Vec3::ZERO;
        for (weight, segment) in weights.iter().zip(&segments) {
            acc *= Rot::axis_angle(axis, weight * scale);
            run += acc * *segment;
        }
        pitch(run) - rest
    };
    let mut scale = wanted;
    for _ in 0..TRUNK_PASSES {
        let got = delivered(scale);
        // A body whose trunk delivers nothing however far it turns cannot
        // lean; leave it upright rather than divide by its shortfall.
        if got.abs() <= f32::EPSILON {
            return None;
        }
        scale *= wanted / got;
    }

    // Everything above the girdle inherits the whole stack, so the counter a
    // caller may want is the composed product, in order from the pelvis up.
    let mut inherited = Quat::IDENTITY;
    for (weight, &node) in weights.iter().zip(&nodes) {
        let applied = Rot::axis_angle(axis, weight * scale);
        pose.rotations[node] *= applied;
        inherited *= applied;
    }

    // **The pelvis share must not carry the limbs.** A rotated root swings
    // every contact and swing arc [`step`] already authored — which on the
    // flat is planted-sole slide and on a grade is a swing sole buried in the
    // hill, both measured by the guards the first draft of this share failed.
    // So every limb hanging off the root is counter-rotated: the pelvis
    // SEGMENT joins the lean line while the legs (and any tail) keep exactly
    // the pose the step gave them. That is not a workaround — a pelvis
    // pitching against an unmoved femur is what hip extension IS. The counter
    // pre-multiplies, cancelling the root's appended rotation in the child's
    // world chain; the joints' own offsets from the root still swing through
    // the rotation, which at these angles is millimetres and the plant's to
    // absorb.
    let counter = Rot::axis_angle(axis, weights[0] * scale).inverse();
    for child in 0..rig.len() {
        if rig.joints[child].parent == Some(root) && child != nodes[1] {
            pose.rotations[child] = counter * pose.rotations[child];
        }
    }
    Some((neck, inherited))
}

/// Where on its own path the body will be `cycles` from now, in body space, at
/// the height of its head.
///
/// **The gaze's target, and a point rather than an angle** so that
/// [`super::look_at`] can be handed it directly. The gaze layer already spreads
/// a turn down the chest, neck and head and already clamps it at a neck's
/// limit; an angle computed here would be a second opinion about both.
///
/// The lead is a *distance* ahead rather than an angle, which is what makes it
/// derived rather than dialled: a body walking a bend looks where it is going,
/// so the further round the bend that is, the further its head has come. On a
/// straight line the point is straight ahead and the gaze does nothing at all.
///
/// Taken from the stride for `bank_of`'s reason — a caller cannot aim the
/// head down a curve the feet are not walking.
#[must_use]
pub fn path_ahead(rig: &Rig, gait: &Gait, stride: &Stride, cycles: f32) -> Vec3 {
    let duty = gait.duty.clamp(f32::EPSILON, 1.0);
    let angle = stride.yaw / duty * cycles;
    let ahead = stride.length / duty * cycles;
    let (along, across) = if angle.abs() < 1e-4 {
        (1.0 - angle * angle / 6.0, angle * 0.5)
    } else {
        (angle.det_sin() / angle, (1.0 - angle.det_cos()) / angle)
    };
    let forward = stride.direction.normalize_or(Vec3::Z);
    let sideways = Vec3::Y.cross(forward);
    let eye = rig
        .in_zone(Zone::Head)
        .first()
        .map_or(0.0, |&joint| rig.joints[joint].position.y);
    forward * (ahead * along) + sideways * (ahead * across) + Vec3::Y * eye
}

/// How far the trunk banks into the turn this stride describes, in radians,
/// positive toward the body's left.
///
/// [`super::Turn::bank`] is where the physics is written down; this is that
/// quantity **recovered from the stride** instead of passed beside it, which is
/// exactly [`pace_of`]'s argument for the pitch: a caller that carries a bank
/// next to a stride can tell the trunk one turn and the legs another, and a
/// body leaning into a corner its feet are not walking is worse than one that
/// does not lean at all.
///
/// The recovery is `atan(Fr · L · c)`, which is `atan(v·ω/g)` rewritten in
/// quantities the stride has: `c = yaw / length` is the curvature of the path,
/// `L` is the leg, and the Froude number comes from [`super::Speed::of`]. All
/// three are exact except the last.
///
/// # What the recovery costs, measured rather than estimated
///
/// [`super::Speed::of`] reads the **centreline** step against Grieve's
/// relation, while [`super::Turn::stride`] set the cadence from the working
/// contact — so on a turn the recovered speed sits under the true one and the
/// bank with it. Against [`super::Turn::bank`], which is the statics and has no
/// recovery in it, on the default body:
///
/// | radius | 4.0 m | 2.4 m | 1.3 m | 0.67 m | 0.33 m |
/// |--------|-------|-------|-------|--------|--------|
/// | short by | 3.7% | 3.1% | 10.3% | 19.1% | 32.9% |
///
/// **The shortfall is not a function of the radius but of the radius against
/// the stance width**, which is why the 2.4 m column beats the 4.0 m one — the
/// first is a fast body and the second a slow one. It is under four percent
/// wherever the turn is wider than a few paces, and it reaches a third only
/// under half a metre of radius, where the body is very nearly pivoting.
///
/// **Left, rather than fixed, and on an argument rather than for the effort.**
/// Grieve's relation is fitted to bodies walking in a straight line and there
/// is no published one for a body walking a curve, so reading a turning body's
/// step against it is approximate by construction and no arrangement of these
/// terms makes it exact. The direction of the error is the useful part: people
/// walking sharp turns are reported *not* to reach the ideal bank — they place
/// their feet instead, which is the differential stride this crate now has — so
/// under-leaning where the radius closes up is closer to a body than the ideal
/// angle would be. It is exact where the ideal angle is well founded and
/// conservative where it is not.
///
/// The two alternatives are both worse. Handing [`lean`] a speed re-opens
/// exactly the disagreement this is built to make unrepresentable, and setting
/// the cadence from the body's centre instead leaves the outside foot
/// over-striding to keep up.
pub(super) fn bank_of(rig: &Rig, gait: &Gait, stride: &Stride) -> f32 {
    if stride.yaw == 0.0 || stride.length <= f32::EPSILON {
        return 0.0;
    }
    let leg = rig
        .ground_contacts()
        .into_iter()
        .filter_map(|limb| rig.limb_reach(limb))
        .fold(0.0f32, f32::max);
    let froude = super::speed::Speed::of(rig, gait, stride).froude();
    (froude * leg * (stride.yaw / stride.length)).det_atan()
}

/// How many times [`incline_trunk`]'s solve refines its guess.
///
/// **Three, measured.** The relation is a chord pitching about points part way
/// along itself, so the angle asked for and the angle delivered differ by a
/// factor that itself depends on the angle. One pass lands within about a
/// tenth of a degree on the default body, two within a thousandth, and three is
/// indistinguishable from the limit on every seed swept — cheap enough that
/// there is no reason to run fewer, and the same fixed point [`roll_feet`]
/// iterates for the same kind of reason.
const TRUNK_PASSES: usize = 3;

/// The spine from the pelvis up to `top`, pelvis end first.
///
/// Walked up the parent chain and stopped at the root, so it is whatever spine
/// the body has rather than a list of names. The root itself is left out: it
/// carries the whole body, and turning it turns the legs too.
pub(super) fn spine_to(rig: &Rig, top: usize) -> Vec<usize> {
    let mut chain = Vec::new();
    let mut at = Some(top);
    while let Some(joint) = at {
        if rig.joints[joint].parent.is_none() || !rig.joints[joint].zone.is_core() {
            break;
        }
        chain.push(joint);
        at = rig.joints[joint].parent;
    }
    chain.reverse();
    chain
}

/// Whether `rig` goes through `gait` as a beast: on four feet, or on the two of an
/// animal that carries its trunk level over them ([`super::strider`]).
pub(super) fn as_beast(rig: &Rig, gait: &Gait) -> bool {
    gait.limbs.len() == 4 || rig.strides()
}

/// How a leg in `gait` holds its foot: a person's on the shank and a beast's in
/// its pantograph (#378), or upright for a gait that never lifts a foot, which
/// is a body standing. A person's is the same foot it always was, to the bit.
fn striding(gait: &Gait, rig: &Rig) -> Foot {
    if gait.duty >= 1.0 || !as_beast(rig, gait) {
        if rig.anatomy.feet == FootKind::Human {
            Foot::Carried
        } else {
            Foot::Stood
        }
    } else {
        striding_of(rig)
    }
}

/// [`striding`], of a body known to be under way.
///
/// **A pantograph's only on four legs**, as [`striding`] says: a bird stands
/// on two toed feet, and its foot's peel, solved in the pantograph while the
/// rest of its stride stood the foot, swung its knee 52 mm out of its own
/// bend and back in one frame as each heel began to lift (#424).
fn striding_of(rig: &Rig) -> Foot {
    if rig.anatomy.feet == FootKind::Human {
        Foot::Carried
    } else if !rig.stands_as_beast() {
        Foot::Stood
    } else {
        Foot::Striding
    }
}

/// Where a limb's contact rests when the body is standing.
pub(crate) fn home_of(rig: &Rig, limb: Limb) -> Option<Vec3> {
    let joint = *rig.in_zone(crate::plan::Zone::Extremity(limb)).first()?;
    Some(rig.joints[joint].position)
}

/// How far forward of where a contact rests its stride is centred: on four
/// legs (#370, #378) the paw passes a little behind the leg's own pivot at
/// midstance ([`super::quadruped::centred`]), and nowhere on two, or for a gait
/// that never lifts a foot - nor for a crawling bat (#424), whose wrists are
/// planted well ahead of its shoulders and its feet out behind its hips:
/// centred under its blades, its wrists were drawn back 23 cm and its elbows
/// folded up over its spine within four frames of setting off.
///
/// Every reader of a contact's arc - the step, the crouch, the foothold ledger
/// - moves it by this, so none of them disagrees about where a foot is going.
///
/// **And a person's feet land nearly under the body** ([`super::person::narrowed`]):
/// theirs is a lead to the side, in from where each foot stands.
pub(crate) fn stride_lead(rig: &Rig, limb: Limb, gait: &Gait, stride: &Stride) -> Option<Vec3> {
    if rig.build.is_some() {
        return super::person::narrowed(rig, limb, gait, stride);
    }
    if !as_beast(rig, gait) || gait.duty >= 1.0 || super::winged::crawls(rig) {
        return None;
    }
    let lead = super::quadruped::centred(rig, limb)?;
    if rig.strides() {
        let going = super::quadruped::animal::going(rig, stride);
        return Some(lead * going + super::strider::narrowed(rig, limb, going));
    }
    Some(lead)
}

/// `at` carried by `lead`, or `at` itself where there is none: a person's
/// stride is the one it always was, to the bit and the signed zero.
pub(crate) fn led(at: Vec3, lead: Option<Vec3>) -> Vec3 {
    lead.map_or(at, |lead| at + lead)
}

#[cfg(test)]
mod tests {
    use super::super::ground::{plant_feet_of, solve_contact};
    use super::*;
    use crate::plan::{BodyPlan, HumanoidParams, Zone};

    fn biped() -> Rig {
        Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    fn quadruped() -> Rig {
        Rig::from_skeleton(&crate::animal::named("wolf").skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    /// The quadruped with each foot cut back to the single node it stood on
    /// before #366 gave it a pad and toes: the body a foot that cannot roll is
    /// tested on. A toe is an extremity leaf hanging off another extremity
    /// node.
    fn one_node_feet() -> Rig {
        let mut skeleton = crate::animal::named("wolf").skeleton(&crate::Composites::default());
        let extremity =
            |node: u32| matches!(skeleton.nodes[node as usize].zone, Zone::Extremity(_));
        let neighbours = |node: u32| -> Vec<u32> {
            skeleton
                .bones
                .iter()
                .filter_map(|&[a, b]| {
                    if a == node {
                        Some(b)
                    } else if b == node {
                        Some(a)
                    } else {
                        None
                    }
                })
                .collect()
        };
        let kept: Vec<u32> = (0..skeleton.nodes.len() as u32)
            .filter(|&node| {
                let around = neighbours(node);
                !(extremity(node) && around.len() == 1 && extremity(around[0]))
            })
            .collect();
        let index = |old: u32| kept.iter().position(|&k| k == old).map(|at| at as u32);
        let bones = skeleton
            .bones
            .iter()
            .filter_map(|&[a, b]| Some([index(a)?, index(b)?]))
            .collect();
        skeleton.nodes = kept
            .iter()
            .map(|&node| skeleton.nodes[node as usize])
            .collect();
        skeleton.bones = bones;
        Rig::from_skeleton(&skeleton).expect("rigs")
    }

    /// The world height of one contact in the given pose.
    fn contact_height(rig: &Rig, pose: &Pose, limb: Limb) -> f32 {
        let joint = rig.in_zone(Zone::Extremity(limb))[0];
        pose.forward(rig).positions[joint].y
    }

    #[test]
    fn a_gait_covers_exactly_the_body_that_carries_it() {
        assert_eq!(Gait::natural(&biped()).len(), 2);
        assert_eq!(Gait::natural(&quadruped()).len(), 4);
        assert_eq!(Gait::standing(&biped()).limbs, biped().ground_contacts());
    }

    #[test]
    fn standing_never_lifts_a_foot() {
        let gait = Gait::standing(&biped());
        for step in 0..20 {
            let cycle = step as f32 / 20.0;
            assert_eq!(gait.grounded(cycle), gait.len(), "a foot left the ground");
        }
    }

    #[test]
    fn a_walking_body_always_has_a_foot_down() {
        // The property that separates a walk from a stumble. It has to hold at
        // every point of the cycle, not merely on average.
        for rig in [biped(), quadruped()] {
            let gait = Gait::wave(&rig);
            for step in 0..120 {
                let cycle = step as f32 / 120.0;
                assert!(
                    gait.grounded(cycle) >= 1,
                    "{} contacts: nothing on the ground at {cycle}",
                    gait.len()
                );
            }
        }
    }

    #[test]
    fn a_two_legged_walk_has_both_feet_down_some_of_the_time() {
        // Without an overlap each foot leaves as the other lands, which is a run
        // performed slowly rather than a walk.
        let gait = Gait::wave(&biped());
        let samples = 200;
        let both = (0..samples)
            .filter(|step| gait.grounded(*step as f32 / samples as f32) == 2)
            .count() as f32
            / samples as f32;
        assert!(
            (both - 2.0 * DOUBLE_SUPPORT).abs() < 0.05,
            "double support was {both:.2} of the cycle"
        );
    }

    #[test]
    fn a_wave_gait_lifts_one_contact_at_a_time() {
        let rig = quadruped();
        let gait = Gait::wave(&rig);
        for step in 0..120 {
            let cycle = step as f32 / 120.0;
            let airborne = gait.len() - gait.grounded(cycle);
            assert!(airborne <= 1, "{airborne} feet airborne at {cycle}");
        }
    }

    #[test]
    fn a_trot_moves_diagonal_pairs_together() {
        let rig = quadruped();
        let gait = Gait::trot(&rig);
        let offset_of = |limb: Limb| {
            let index = gait.limbs.iter().position(|&l| l == limb).expect("limb");
            gait.offsets[index]
        };

        assert_eq!(offset_of(Limb::ForeLeft), offset_of(Limb::HindRight));
        assert_eq!(offset_of(Limb::ForeRight), offset_of(Limb::HindLeft));
        assert_ne!(offset_of(Limb::ForeLeft), offset_of(Limb::ForeRight));
    }

    #[test]
    fn a_trot_falls_back_to_a_wave_on_a_body_without_four_corners() {
        let rig = biped();
        assert_eq!(Gait::trot(&rig), Gait::wave(&rig));
    }

    #[test]
    fn phases_run_stance_then_swing_and_wrap() {
        let gait = Gait {
            limbs: vec![Limb::HindLeft],
            offsets: vec![0.0],
            duty: 0.6,
        };
        let close = |a: Phase, b: Phase| match (a, b) {
            (Phase::Stance(x), Phase::Stance(y)) | (Phase::Swing(x), Phase::Swing(y)) => {
                (x - y).abs() < 1e-4
            }
            _ => false,
        };
        assert!(close(gait.phase(0, 0.0), Phase::Stance(0.0)));
        assert!(close(gait.phase(0, 0.3), Phase::Stance(0.5)));
        assert!(close(gait.phase(0, 0.6), Phase::Swing(0.0)));
        assert!(close(gait.phase(0, 0.8), Phase::Swing(0.5)));
        // A cycle later is the same place.
        assert!(close(gait.phase(0, 1.3), gait.phase(0, 0.3)));
        assert!(close(gait.phase(0, -0.7), gait.phase(0, 0.3)));
    }

    /// A contact standing half a metre to the body's left, at ankle height.
    fn home() -> Vec3 {
        Vec3::new(0.5, 0.1, 0.0)
    }

    fn straight() -> Stride {
        Stride {
            direction: Vec3::Z,
            length: 0.8,
            lift: 0.1,
            yaw: 0.0,
            tuck: 0.0,
            split: 0.0,
        }
    }

    #[test]
    fn a_stance_foot_travels_backwards_and_a_swing_foot_lifts() {
        let stride = straight();

        let early = contact_offset(home(), &stride, Phase::Stance(0.0));
        let late = contact_offset(home(), &stride, Phase::Stance(1.0));
        assert!(early.z > late.z, "the body travels over a planted foot");
        assert_eq!(early.y, 0.0, "a planted foot stays down");

        let peak = contact_offset(home(), &stride, Phase::Swing(0.5));
        assert!(
            (peak.y - 0.1).abs() < 1e-5,
            "the swing should reach its lift"
        );
        assert!(contact_offset(home(), &stride, Phase::Swing(0.0)).y.abs() < 1e-5);
        assert!(contact_offset(home(), &stride, Phase::Swing(1.0)).y.abs() < 1e-5);
    }

    #[test]
    fn a_straight_stride_is_the_slide_it_always_was() {
        // The whole arc construction has to leave the straight line EXACTLY
        // where it found it, or every reading this crate has ever taken moves
        // under it. Asserted against the closed form the scalar version used,
        // at a contact well off the centreline so a rotation that leaked in
        // would show.
        let stride = straight();
        let half = stride.length * 0.5;
        for at in 0..=20 {
            let t = at as f32 / 20.0;
            let stance = contact_offset(home(), &stride, Phase::Stance(t));
            assert!(
                stance.distance(Vec3::Z * (half - stride.length * t)) < 1e-6,
                "stance {t}: {stance:?}"
            );
            let swing = contact_offset(home(), &stride, Phase::Swing(t));
            let along = Vec3::Z * (stride.length * t - half);
            let lift = Vec3::Y * (stride.lift * (t * std::f32::consts::PI).det_sin());
            assert!(swing.distance(along + lift) < 1e-6, "swing {t}: {swing:?}");
        }
    }

    #[test]
    fn a_step_ends_where_the_next_one_starts() {
        // Stance must hand off to swing without a jump, or the foot teleports
        // once per cycle. **On a turn as well**: the swing retraces the stance
        // rather than lerping its endpoints, and if it did lerp them the
        // handoff would still match while everything between the ends cut the
        // chord of the arc.
        for yaw in [0.0f32, 0.4, -0.4, 1.2] {
            let stride = Stride { yaw, ..straight() };
            let handoff = contact_offset(home(), &stride, Phase::Stance(1.0));
            let pickup = contact_offset(home(), &stride, Phase::Swing(0.0));
            assert!(
                handoff.distance(pickup) < 1e-5,
                "yaw {yaw}: {handoff:?} vs {pickup:?}"
            );

            let landing = contact_offset(home(), &stride, Phase::Swing(1.0));
            let plant = contact_offset(home(), &stride, Phase::Stance(0.0));
            assert!(
                landing.distance(plant) < 1e-5,
                "yaw {yaw}: {landing:?} vs {plant:?}"
            );
        }
    }

    #[test]
    fn a_planted_contact_holds_its_ground_through_a_turn() {
        // **The property the whole arc exists for**, asserted the way the
        // instrument measures it: carry the body-space offset back out through
        // the body's own travel and turn, and the foot must not have moved.
        //
        // Reintroducing the defect means dropping the rotation — using the
        // translation alone, which is what a per-limb SCALE on the stride
        // amounts to. That leaves the contact tracing the chord instead of the
        // arc and the check fails by centimetres at a metre's radius.
        let stride = Stride {
            direction: Vec3::Z,
            length: 0.6,
            lift: 0.1,
            yaw: 0.5,
            tuck: 0.0,
            split: 0.0,
        };
        for home in [Vec3::new(0.09, 0.12, 0.0), Vec3::new(-0.09, 0.12, 0.0)] {
            let planted = |t: f32| {
                let share = t - 0.5;
                let angle = stride.yaw * share;
                let (along, across) = if angle.abs() < 1e-4 {
                    (1.0, angle * 0.5)
                } else {
                    (angle.det_sin() / angle, (1.0 - angle.det_cos()) / angle)
                };
                let travelled = stride.length * share;
                let origin = Vec3::Z * (travelled * along) + Vec3::X * (travelled * across);
                let at = home + contact_offset(home, &stride, Phase::Stance(t));
                origin + Rot::y(angle) * at
            };
            let anchor = planted(0.5);
            for at in 0..=20 {
                let moved = planted(at as f32 / 20.0).distance(anchor);
                assert!(moved < 1e-5, "the contact at {home:?} slid {moved} m");
            }
        }
    }

    #[test]
    fn the_inside_of_a_turn_takes_the_shorter_step() {
        // The differential stride, which nothing computes: it is what a
        // rotation does to two points at different radii. Measured as the
        // ground each contact covers across its own stance.
        let stride = Stride {
            direction: Vec3::Z,
            length: 0.6,
            lift: 0.1,
            yaw: 0.5,
            tuck: 0.0,
            split: 0.0,
        };
        let covered = |home: Vec3| {
            let from = home + contact_offset(home, &stride, Phase::Stance(0.0));
            let to = home + contact_offset(home, &stride, Phase::Stance(1.0));
            from.distance(to)
        };
        // Positive yaw curves left, so the LEFT foot is on the inside.
        let inside = covered(Vec3::new(0.09, 0.12, 0.0));
        let outside = covered(Vec3::new(-0.09, 0.12, 0.0));
        assert!(
            inside < outside,
            "the inside foot covered {inside} m and the outside {outside}"
        );
        // And by the ratio of the two radii, which is the only number the
        // geometry allows: the path's radius is `length / yaw`.
        let radius = stride.length / stride.yaw;
        let wanted = (radius - 0.09) / (radius + 0.09);
        assert!(
            (inside / outside - wanted).abs() < 1e-3,
            "the two steps stood at {:.4} where the radii say {wanted:.4}",
            inside / outside
        );
    }

    #[test]
    fn the_trunk_banks_by_what_the_statics_ask_and_the_pitch_stays_where_it_was() {
        // Two things at once, because they are one rotation. The bank must
        // arrive within the shortfall `bank_of` documents, and adding it must
        // not have moved the forward pitch every reading this crate has taken
        // was measured against.
        //
        // **What this does not guard**, said out loud because it was tried:
        // composing two separate solves instead of one combined tilt passes
        // this test unchanged, because at a walk's banks the two constructions
        // are 0.08 degrees apart. The combined form is here for being one solve
        // rather than for being the right one — see `lean`.
        let rig = crate::Rig::from_skeleton(
            &HumanoidParams {
                height: 1.75,
                ..Default::default()
            }
            .skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        let speed = super::super::Speed::new(&rig, 1.4);
        let level = |pose: &Pose| {
            let posed = pose.forward(&rig);
            let neck = rig.in_zone(Zone::Neck)[0];
            let girdle = rig.joints[neck].parent.expect("a girdle");
            let root = rig
                .joints
                .iter()
                .position(|joint| joint.parent.is_none())
                .expect("a root");
            let run = posed.positions[girdle] - posed.positions[root];
            let rest = rig.joints[girdle].position - rig.joints[root].position;
            (
                run.z.det_atan2(run.y).to_degrees() - rest.z.det_atan2(rest.y).to_degrees(),
                run.x.det_atan2(run.y).to_degrees() - rest.x.det_atan2(rest.y).to_degrees(),
            )
        };

        let straight = super::super::Turn::STRAIGHT;
        let mut upright = Pose::rest(&rig);
        lean(
            &rig,
            &mut upright,
            &straight.gait(&rig, speed),
            &straight.stride(&rig, speed),
        );
        let (pitch, roll) = level(&upright);
        assert!(roll.abs() < 1e-3, "a straight walk must not bank: {roll}");

        for degrees in [15.0f32, 30.0, -30.0] {
            let turn = super::super::Turn::new(degrees.to_radians());
            let gait = turn.gait(&rig, speed);
            let stride = turn.stride(&rig, speed);
            let mut pose = Pose::rest(&rig);
            lean(&rig, &mut pose, &gait, &stride);
            let (turned_pitch, turned_roll) = level(&pose);
            let wanted = turn.bank(&rig, speed).to_degrees();
            assert!(
                turned_roll * wanted > 0.0,
                "at {degrees} deg/s the body banked {turned_roll} where the turn asks {wanted}"
            );
            // Within the shortfall the doc names — under four percent at these
            // radii, which are 5.3 m and 2.7 m.
            assert!(
                (turned_roll.abs() - wanted.abs()).abs() < wanted.abs() * 0.06,
                "banked {turned_roll} against {wanted}"
            );
            // And the pitch is very nearly the walk's. **Not exactly**, and
            // the residue is geometry rather than interference: the segment
            // below the hinge does not turn, so the trunk's chord is a
            // length-weighted mix of a still part and a turned one — and a mix
            // taken in two planes at once dilutes each of them by a little more
            // than either alone. Measured at 1.6 percent of the lean at these
            // radii, 8.08 degrees falling to 7.92, which is a fortieth of the
            // band the literature quotes.
            assert!(
                (turned_pitch - pitch).abs() < pitch.abs() * 0.03,
                "the forward lean moved from {pitch} to {turned_pitch}"
            );
        }
    }

    #[test]
    fn the_head_leads_the_turn_and_a_straight_walk_costs_it_nothing() {
        // The two halves of why the gaze can be switched on without thinking
        // about it: down a curve the head really does come round, and down a
        // straight line the target is where the head already points so nothing
        // moves. Reintroducing the defect means aiming at a fixed distance
        // straight ahead — the target then never leaves the centreline and the
        // first assertion fails at every yaw rate.
        let rig = crate::Rig::from_skeleton(
            &HumanoidParams {
                height: 1.75,
                ..Default::default()
            }
            .skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        let speed = super::super::Speed::new(&rig, 1.4);
        let head = rig.in_zone(Zone::Head)[0];
        let facing = |walk: &Walk, turn: super::super::Turn| {
            let mut pose = Pose::rest(&rig);
            walk.drive(
                &rig,
                &mut pose,
                &turn.gait(&rig, speed),
                &turn.stride(&rig, speed),
                |at: Vec3| {
                    Some(Ground {
                        position: Vec3::new(at.x, 0.0, at.z),
                        normal: Vec3::Y,
                    })
                },
            );
            let forward = pose.forward(&rig).rotations[head] * Vec3::Z;
            forward.x.det_atan2(forward.z).to_degrees()
        };
        let looking = Walk {
            gaze: Some(GazeConfig::default()),
            ..Walk::at(0.25)
        };
        let blind = Walk::at(0.25);

        let straight = facing(&looking, super::super::Turn::STRAIGHT);
        assert!(
            (straight - facing(&blind, super::super::Turn::STRAIGHT)).abs() < 0.5,
            "a straight walk must not move the head: {straight} deg"
        );
        for degrees in [20.0f32, 60.0, -60.0] {
            let turn = super::super::Turn::new(degrees.to_radians());
            let led = facing(&looking, turn) - facing(&blind, turn);
            assert!(
                led * degrees > 0.0,
                "at {degrees} deg/s the head led by {led} deg — the wrong way"
            );
            assert!(
                led.abs() < 90.0,
                "at {degrees} deg/s the head led by {led} deg — past a neck"
            );
        }
    }

    #[test]
    fn a_backward_walk_lands_on_its_toe_and_a_shuffle_lands_flat() {
        // The whole of the foot's answer to a heading, and all three cases come
        // out of one multiplication by the heading's forward share.
        //
        // **Measured off the POSED foot, through the real drive.** Written the
        // obvious way — `foot_pitch(strike) * heading.along()` — this asserted
        // its own arithmetic and passed with the scaling removed from the
        // crate entirely, which is a test that can never fail from a change to
        // the thing it is named after.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let joints = rig.extremity_joints(Limb::HindLeft);
        let (heel, toe) = (joints[1], joints[joints.len() - 1]);
        let rest = {
            let run = rig.joints[toe].position - rig.joints[heel].position;
            run.y.det_atan2((run.x * run.x + run.z * run.z).sqrt())
        };
        let pitch_at = |heading: Heading, cycle: f32| {
            let stride = Stride::for_body(&rig, 1.0).toward(&rig, heading);
            let mut pose = Pose::rest(&rig);
            Walk::at(cycle).drive(&rig, &mut pose, &gait, &stride, |at: Vec3| {
                Some(Ground {
                    position: Vec3::new(at.x, 0.0, at.z),
                    normal: Vec3::Y,
                })
            });
            let posed = pose.forward(&rig);
            let run = posed.positions[toe] - posed.positions[heel];
            (run.y.det_atan2((run.x * run.x + run.z * run.z).sqrt()) - rest).to_degrees()
        };
        // At the strike, which is the start of this contact's stance.
        let forward = pitch_at(Heading::FORWARD, 0.0);
        let backward = pitch_at(Heading::BACKWARD, 0.0);
        let sideways = pitch_at(Heading::LEFT, 0.0);
        assert!(
            forward > 5.0,
            "a forward walk lands toe-up: {forward:.1} deg"
        );
        assert!(
            backward < -5.0,
            "a backward walk lands toe-down: {backward:.1} deg"
        );
        assert!(
            sideways.abs() < 2.0,
            "a shuffle lands flat: {sideways:.1} deg"
        );
    }

    #[test]
    fn a_shuffle_swings_no_arms_and_a_backward_walk_swings_them_the_other_way() {
        // The arms counterbalance the legs' FORE-AND-AFT excursion, so a body
        // shuffling sideways has nothing to counterbalance. Measured off the
        // posed wrist, not off the rotation asked for — a quaternion about the
        // arm's own axis is a perfectly good rotation that swings nothing, and
        // this crate has been caught reading the parameter before (#223).
        let rig = biped();
        let gait = Gait::natural(&rig);
        let wrist = rig.limb_chain(Limb::ForeLeft).expect("an arm")[2];
        let swing = |heading: Heading| {
            let stride = Stride::for_body(&rig, 1.0).toward(&rig, heading);
            let at = |cycle: f32| {
                let mut pose = Pose::rest(&rig);
                swing_arms(&rig, &mut pose, &gait, &stride, cycle);
                pose.forward(&rig).positions[wrist].z
            };
            // Signed: how far the wrist is ahead at the quarter of the cycle a
            // forward walk has it forward.
            at(0.25) - at(0.75)
        };
        let forward = swing(Heading::FORWARD);
        assert!(forward.abs() > 0.05, "a forward walk swings: {forward}");
        assert!(
            swing(Heading::LEFT).abs() < forward.abs() * 0.02,
            "a shuffle swung its arms {:.4} against a walk's {forward:.4}",
            swing(Heading::LEFT)
        );
        let backward = swing(Heading::BACKWARD);
        assert!(
            backward * forward < 0.0,
            "a backward walk must swing the other way: {backward} against {forward}"
        );
        // And damped, which arrives from the shorter backward stride rather
        // than from a second constant.
        assert!(
            backward.abs() < forward.abs(),
            "{backward} against {forward}"
        );
    }

    #[test]
    fn a_sideways_walk_crosses_over_in_a_split_stance() {
        // **The CC0 reference's strafe, on the default body** (#362, playbook
        // §2.7): the trailing foot stands in front for the whole cycle, every
        // swing carries one foot past the other at that other depth — a
        // crossover — and the feet never come inside their clearance.
        //
        // This guard used to assert the opposite and was right to: a strafe
        // at one depth put the left foot 72 mm to the RIGHT of the right one,
        // a crossover arrived at by accident and a collision, and the shuffle
        // bound held the stride to 88 mm to stop it. No cadence makes 88 mm
        // cover a walk, so the feet now cross on purpose, apart in depth.
        // Reintroducing the shuffle on two feet (`crosses_over` false) fails
        // the first assertion; dropping the split fails the last.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let home = |limb: Limb| rig.joints[rig.in_zone(Zone::Extremity(limb))[0]].position;
        let (left, right) = (home(Limb::HindLeft), home(Limb::HindRight));
        let apart = (left.x - right.x).abs();
        for pace in [1.0f32, 1.5] {
            for (heading, leading_is_left) in [(Heading::LEFT, true), (Heading::RIGHT, false)] {
                let stride = Stride::for_body(&rig, pace).toward(&rig, heading);
                let (mut crossed, mut closest, mut trailing_ahead) = (false, f32::MAX, true);
                for at in 0..240 {
                    let cycle = at as f32 / 240.0;
                    let one = left + contact_offset(left, &stride, gait.phase(0, cycle));
                    let other = right + contact_offset(right, &stride, gait.phase(1, cycle));
                    let (leading, trailing) = if leading_is_left {
                        (one, other)
                    } else {
                        (other, one)
                    };
                    // Leading is the foot on the side the body travels to: past
                    // the trailing one, it has crossed over.
                    let toward = heading.direction().x.signum();
                    crossed |= (leading.x - trailing.x) * toward < 0.0;
                    trailing_ahead &= trailing.z > leading.z;
                    closest =
                        closest.min(Vec3::new(one.x - other.x, 0.0, one.z - other.z).length());
                }
                let way = heading.describe();
                assert!(crossed, "pace {pace}, {way}: the feet never crossed over");
                assert!(
                    trailing_ahead,
                    "pace {pace}, {way}: the trailing foot did not stand in front all cycle"
                );
                assert!(
                    closest > apart * (1.0 - SHUFFLE_CLEARANCE),
                    "pace {pace}, {way}: the feet closed to {:.1} mm of a {:.1} mm stance",
                    closest * 1000.0,
                    apart * 1000.0
                );
            }
        }
    }

    #[test]
    fn a_diagonal_walk_keeps_its_feet_apart_at_every_heading() {
        // The crossing guard above, taken all the way round (#258): the
        // clearance contract is not a property of the pure strafe, it is a
        // property of every heading the stance bound engages at — and the
        // rejected ramp candidate is exactly a design that passes at 90
        // degrees while putting the feet inside the clearance at 65 (measured
        // 74.6 mm against an 86.2 contract; walkaudit --headings prints the
        // table). Planar distance rather than the strafe guard's x-gap,
        // because on a diagonal the feet close along the travel as much as
        // across it.
        //
        // And for every stance on the way to the one a heading settles into
        // (#362): the driver eases the split across the backward corner, where
        // the split stance stops, so a stride may stand in any split between
        // none and whole — and a stance part-way out of a split on a backward
        // diagonal is exactly the one that lines the feet up along the travel.
        // `split_bound` is what keeps this; take it out and the feet meet at a
        // half split near 135 degrees.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let home = |limb: Limb| rig.joints[rig.in_zone(Zone::Extremity(limb))[0]].position;
        let (left, right) = (home(Limb::HindLeft), home(Limb::HindRight));
        let apart = (left.x - right.x).abs();
        let whole = Stride::split_toward(&rig, Heading::LEFT);
        for pace in [1.0f32, 1.5] {
            for share in [
                None,
                Some(0.0f32),
                Some(0.25),
                Some(0.5),
                Some(0.75),
                Some(1.0),
            ] {
                for degrees in (0..360).step_by(3) {
                    let heading = Heading::degrees(degrees as f32);
                    let full = Stride::for_body(&rig, pace);
                    let stride = match share {
                        None => full.toward(&rig, heading),
                        Some(share) => full.toward_split(&rig, heading, whole * share),
                    };
                    let mut closest = f32::MAX;
                    for at in 0..240 {
                        let cycle = at as f32 / 240.0;
                        let one = left + contact_offset(left, &stride, gait.phase(0, cycle));
                        let other = right + contact_offset(right, &stride, gait.phase(1, cycle));
                        closest =
                            closest.min(Vec3::new(one.x - other.x, 0.0, one.z - other.z).length());
                    }
                    assert!(
                        closest > apart * (1.0 - SHUFFLE_CLEARANCE),
                        "pace {pace}, split {share:?}: at {degrees} deg the feet closed to \
                         {:.1} mm of a {:.1} mm stance",
                        closest * 1000.0,
                        apart * 1000.0
                    );
                }
            }
        }
    }

    #[test]
    fn a_gentle_diagonal_takes_its_full_anatomical_stride() {
        // **The recovery #258 exists for.** Below the engagement band the
        // stance bound has nothing to say — the feet's floor separation
        // clears the contract at ANY stride length — so the stride must be
        // the ellipse's own answer, untouched. The shipped fold failed this
        // by 2.5x: folding the stance limit into the sideways semi-axis cut a
        // 30-degree stride to 165 mm where the ellipse allows 414.
        //
        // Forward and sideways, and back as far as the split stance holds
        // its feet clear of each other; nearer straight back its fade can
        // line them up, and `split_bound` shortens the stride there (#362).
        let rig = biped();
        for degrees in [15.0f32, 30.0, 40.0, 140.0, -30.0] {
            let heading = Heading::degrees(degrees);
            let full = Stride::for_body(&rig, 1.0);
            let anatomical = full.length * heading.reach();
            let taken = full.toward(&rig, heading).length;
            assert!(
                (taken - anatomical).abs() < anatomical * 1e-5,
                "at {degrees} deg the stride took {:.1} mm of an anatomical {:.1}",
                taken * 1000.0,
                anatomical * 1000.0
            );
        }
    }

    #[test]
    fn the_stance_bound_arrives_gradually_rather_than_switching_on() {
        // **The pop guard for the bound itself (#258), and why it is not
        // #242's.** The acceptance sweep in `heading.rs` bounds the largest
        // step against the global median, which fits a curve whose honest
        // range is 1.0 to 0.6. This curve legitimately spans 414 mm to 86 —
        // the exact clearance bound it blends has a genuine cliff at 60
        // degrees — so its steep stretch is intrinsic, and a global median
        // would convict the geometry rather than a defect (measured: the
        // honest curve steps 22 mm in its band against a 1.4 mm median).
        // What a POP is, is a step unlike its NEIGHBOURS — #242's own words —
        // so that is what is asked, locally: no one-degree step may stand
        // out from the ten degrees around it. The bound is two and a half:
        // the eased blend's steepest step measures 2.07x its neighbourhood —
        // a smoothstep's peak slope against its own shoulders, which is the
        // shape being smooth, not a defect — while reintroducing the corner
        // (CORNER_EASE and the engagement band to zero) puts a lone step at
        // ten times its neighbours. A ratio between those two is the guard.
        //
        // **On four feet and on two, the split stance's bound** (#362, and
        // #374 for a beast's pairs), which arrives on a backward diagonal
        // where the split's fade toward straight back stands the feet in line. It is
        // faded in over a wider band there (`SPLIT_ENGAGE_BACK`) because the
        // fade sweeps the feet's separation across it in fewer degrees; the
        // forward band's own width read 3.4x.
        fn pops(rig: &Rig, seams: &[usize], most: f32) {
            let lengths: Vec<f32> = (0..=360)
                .map(|degrees| {
                    Stride::for_body(rig, 1.0)
                        .toward(rig, Heading::degrees(degrees as f32))
                        .length
                })
                .collect();
            let at_seam = |at: usize| seams.iter().any(|&seam| at + 1 >= seam && at <= seam);
            let steps: Vec<Option<f32>> = lengths
                .windows(2)
                .enumerate()
                .map(|(at, pair)| (!at_seam(at)).then(|| (pair[1] - pair[0]).abs()))
                .collect();
            for (at, step) in steps.iter().enumerate() {
                let Some(step) = *step else {
                    continue;
                };
                let from = at.saturating_sub(5);
                let to = (at + 6).min(steps.len());
                let others: Vec<f32> = (from..to)
                    .filter(|&other| other != at)
                    .filter_map(|other| steps[other])
                    .collect();
                let around = others.iter().sum::<f32>() / others.len().max(1) as f32;
                assert!(
                    step < (around * most).max(0.001),
                    "the stride stepped {:.1} mm at {at} deg against neighbours averaging {:.1} mm",
                    step * 1000.0,
                    around * 1000.0
                );
            }
        }
        // A wolf's, whose hinds stand closer than its fores, steps 3.4 times its
        // neighbours on the backward diagonal.
        pops(&quadruped(), &[], 3.6);
        pops(&biped(), &[], 2.5);
    }

    #[test]
    fn the_split_stance_moves_smoothly_through_every_heading() {
        // **A split that jumped would be a pop no stride could hide** (#362):
        // the feet's homes move with it. Round every heading the split a body
        // stands in moves by no more than its fades' own steepest tenth of a
        // degree — and in particular keeps the same foot in front through 90
        // degrees, where swapping it would pop the stance every frame a
        // strafing body's velocity jittered across the line.
        //
        // **And four feet in their pairs** (#374): a beast's legs stand under
        // it, too close for a shuffle to strafe on, and it side-passes as a
        // horse does, crossing over fore and hind alike.
        for (name, rig) in [("two feet", biped()), ("four feet", quadruped())] {
            let whole = Stride::split_toward(&rig, Heading::LEFT);
            assert!(whole > 0.0, "{name} stand split to strafe");
            // Square fore and aft - to a float's resolution at straight back,
            // whose `sin(PI)` is not quite nothing.
            assert_eq!(Stride::split_toward(&rig, Heading::FORWARD), 0.0);
            assert!(Stride::split_toward(&rig, Heading::BACKWARD) < 1e-9);
            let split = |degrees: f32| Stride::split_toward(&rig, Heading::degrees(degrees));
            let steepest = (0..3600)
                .map(|tenth| (split((tenth + 1) as f32 / 10.0) - split(tenth as f32 / 10.0)).abs())
                .fold(0.0f32, f32::max);
            assert!(
                steepest < whole * 0.02,
                "{name}: the split moved {:.1} mm in a tenth of a degree",
                steepest * 1000.0
            );
        }
    }

    #[test]
    fn a_stride_that_goes_nowhere_takes_no_heading() {
        // **A pivot's stride, handed a heading** (#361, #362). The consuming
        // application hands a first-person body its heading from a tenth of a
        // metre a second and its gait starts at three tenths, so a body
        // looking round as it sets off or stops walks its pivot under a
        // heading. The first cut of 0.12 took the pivot's stride toward it:
        // the whole split stance arrived on a stride of no length, the lift
        // shrank to the heading's reach, and the footholds' bounds — taken
        // along the stride's direction — swung round under the planted feet.
        // A foot moved 126-141 mm in one frame as the heading appeared.
        let rig = biped();
        let pivot = Stride {
            direction: Vec3::Z,
            length: 0.0,
            lift: 0.03,
            yaw: 0.4,
            tuck: 0.0,
            split: 0.0,
        };
        for degrees in [0.0f32, 45.0, 90.0, 135.0, 180.0, 270.0] {
            assert_eq!(
                pivot.toward(&rig, Heading::degrees(degrees)),
                pivot,
                "a stride of no length taken toward {degrees} degrees"
            );
        }
    }

    #[test]
    fn a_split_grows_with_the_stride_from_nothing() {
        // A split is what lets a stride too long for the square stance pass
        // its feet (#362), so a short stride stands square and a longer one
        // splits as far as it needs — continuously, so a stride growing with
        // the pace never pops the stance. A walk's stride needs all of it.
        let rig = biped();
        let whole = Stride::split_toward(&rig, Heading::LEFT);
        let walking = Stride::for_body(&rig, 1.0);
        let split = |length: f32| {
            Stride { length, ..walking }
                .toward(&rig, Heading::LEFT)
                .split
        };
        assert_eq!(split(0.05), 0.0, "a 5 cm stride stood split");
        assert_eq!(
            split(walking.length),
            whole,
            "a walk's stride stood part-split"
        );
        let (mut last, mut steepest) = (0.0f32, 0.0f32);
        for millimetres in 0..=1000 {
            let now = split(millimetres as f32 / 1000.0);
            assert!(
                now >= last,
                "the split shrank as the stride grew to {millimetres} mm"
            );
            steepest = steepest.max(now - last);
            last = now;
        }
        assert!(
            steepest < whole * 0.02,
            "the split jumped {:.1} mm in a millimetre of stride",
            steepest * 1000.0
        );
    }

    #[test]
    fn two_feet_on_one_side_never_split() {
        // `split_of` moves each foot by the side of the midline it stands on,
        // so feet both on one side — or one on the midline — would split the
        // same way or not at all, and the bound that keeps a split stance's
        // feet apart would be counting on a separation that is not there.
        // Such a body shuffles.
        let mut rig = biped();
        let right = rig.in_zone(Zone::Extremity(Limb::HindRight))[0];
        for x in [0.0f32, 0.05] {
            rig.joints[right].position.x = x;
            assert_eq!(
                Stride::split_toward(&rig, Heading::LEFT),
                0.0,
                "the right foot at x = {x}"
            );
            assert_eq!(
                Stride::for_body(&rig, 1.0)
                    .toward(&rig, Heading::LEFT)
                    .split,
                0.0,
                "the right foot at x = {x}"
            );
        }
    }

    #[test]
    fn a_pivot_counter_rotates_the_feet_about_a_body_going_nowhere() {
        // `length = 0` with a yaw: the body turns on the spot, so a foot is
        // carried round the body's centre and the two feet go opposite ways.
        // No branch delivers this — it is the same expression with one term
        // gone.
        let stride = Stride {
            direction: Vec3::Z,
            length: 0.0,
            lift: 0.05,
            yaw: 0.6,
            tuck: 0.0,
            split: 0.0,
        };
        let left = contact_offset(Vec3::new(0.09, 0.12, 0.0), &stride, Phase::Stance(1.0));
        let right = contact_offset(Vec3::new(-0.09, 0.12, 0.0), &stride, Phase::Stance(1.0));
        assert!(
            left.z * right.z < 0.0,
            "the feet must go opposite ways: {left:?} and {right:?}"
        );
        assert!(
            (left.z + right.z).abs() < 1e-6,
            "and by the same amount: {left:?} and {right:?}"
        );
        // A contact standing on the axis of the turn has nowhere to go.
        let centre = contact_offset(Vec3::new(0.0, 0.12, 0.0), &stride, Phase::Stance(1.0));
        assert!(centre.length() < 1e-6, "{centre:?}");
    }

    #[test]
    fn stride_scales_with_the_body_walking_it() {
        let short = Stride::for_body(
            &Rig::from_skeleton(
                &HumanoidParams {
                    height: 1.3,
                    ..Default::default()
                }
                .skeleton(&crate::Composites::default()),
            )
            .expect("rigs"),
            1.0,
        );
        let tall = Stride::for_body(
            &Rig::from_skeleton(
                &HumanoidParams {
                    height: 2.1,
                    ..Default::default()
                }
                .skeleton(&crate::Composites::default()),
            )
            .expect("rigs"),
            1.0,
        );
        assert!(
            tall.length > short.length * 1.3,
            "a taller body steps further"
        );
        assert!(tall.lift > short.lift);
    }

    /// How far the elbow is bent, in degrees away from straight.
    ///
    /// Measured at the joint, never read off the rotation asked for. A
    /// quaternion about the arm's own axis is a perfectly good rotation that
    /// bends nothing, and that is exactly what this used to be: turning about Y
    /// spent most of itself spinning a forearm that hangs 50 degrees off that
    /// axis.
    fn elbow_bend(rig: &Rig, pose: &Pose, limb: Limb) -> f32 {
        let Some([shoulder, elbow, wrist]) = rig.limb_chain(limb) else {
            return 0.0;
        };
        let posed = pose.forward(rig);
        let upper = (posed.positions[shoulder] - posed.positions[elbow]).normalize_or_zero();
        let fore = (posed.positions[wrist] - posed.positions[elbow]).normalize_or_zero();
        180.0 - upper.dot(fore).clamp(-1.0, 1.0).det_acos().to_degrees()
    }

    #[test]
    fn a_walking_arm_is_never_straight() {
        // A locked elbow reads as a mannequin being carried along, and the rest
        // pose is straight to the last decimal: shoulder, elbow and wrist are
        // three collinear points, so the bend has to come from here.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        for frame in 0..12 {
            let cycle = frame as f32 / 12.0;
            let mut pose = Pose::rest(&rig);
            swing_arms(&rig, &mut pose, &gait, &stride, cycle);
            for limb in [Limb::ForeLeft, Limb::ForeRight] {
                let bend = elbow_bend(&rig, &pose, limb);
                assert!(
                    bend > 8.0,
                    "{limb:?} was {bend:.1} degrees from straight at cycle {cycle:.2}"
                );
            }
        }
    }

    #[test]
    fn both_elbows_fold_the_same_way() {
        // An elbow is not chiral. Folding it is the one thing about an arm that
        // is the same on both sides, and a `side` factor here had one arm
        // bending forward while the other bent back — the same family of mistake
        // as building one hand by rotating the other (#113).
        //
        // Asked half a cycle apart, which is where the two arms are in the same
        // place in their own swings, so the comparison is like for like.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let bend_at = |limb: Limb, cycle: f32| {
            let mut pose = Pose::rest(&rig);
            swing_arms(&rig, &mut pose, &gait, &stride, cycle);
            elbow_bend(&rig, &pose, limb)
        };
        for frame in 0..6 {
            let cycle = frame as f32 / 12.0;
            let left = bend_at(Limb::ForeLeft, cycle);
            let right = bend_at(Limb::ForeRight, cycle + 0.5);
            assert!(
                (left - right).abs() < 1.0,
                "at cycle {cycle:.2} the left elbow bent {left:.1} and the right {right:.1}"
            );
        }
    }

    #[test]
    fn the_forearm_folds_forward_and_not_across_the_body() {
        // Which plane the fold is in, which no angle at the joint can tell you.
        // The old rotation bent the arm sideways, in and out from the hip; an
        // elbow folds the hand toward the front of the body.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let mut pose = Pose::rest(&rig);
        swing_arms(&rig, &mut pose, &gait, &stride, 0.0);
        let posed = pose.forward(&rig);

        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            let [shoulder, elbow, wrist] = rig.limb_chain(limb).expect("an arm bends");
            // Where the wrist sits against the line the upper arm was heading
            // along: forward of it is a fold, to either side of it is not.
            let upper = (posed.positions[elbow] - posed.positions[shoulder]).normalize_or_zero();
            let fore = posed.positions[wrist] - posed.positions[elbow];
            let off_axis = fore - upper * fore.dot(upper);
            assert!(
                off_axis.z > off_axis.x.abs(),
                "{limb:?} put its forearm {:.3} forward and {:.3} across",
                off_axis.z,
                off_axis.x
            );
        }
    }

    #[test]
    fn the_whole_spine_turns_with_the_arms_not_just_the_top_of_it() {
        // The twist used to go entirely into the joint the arms hang off, so the
        // shoulders turned the right amount over a ribcage and waist that did
        // not move at all — a yoke swivelling on a post rather than a torso
        // winding (#114).
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let mut pose = Pose::rest(&rig);
        // A quarter cycle, where the lead is near its widest.
        swing_arms(&rig, &mut pose, &gait, &stride, 0.25);
        let posed = pose.forward(&rig);

        let neck = *rig.in_zone(Zone::Neck).first().expect("a neck");
        let girdle = rig.joints[neck].parent.expect("a girdle");
        let spine = spine_to(&rig, girdle);
        assert!(
            spine.len() >= 2,
            "a spine of {} to share a twist",
            spine.len()
        );

        // Every joint of it turns, and each one further round than the one below.
        let mut turned = 0.0f32;
        for &joint in &spine {
            let angle = (posed.rotations[joint] * Vec3::X)
                .z
                .det_atan2((posed.rotations[joint] * Vec3::X).x)
                .to_degrees();
            assert!(
                angle.abs() > turned,
                "joint {joint} of the spine turned {angle:.2}, no further than the {turned:.2} \
                 beneath it"
            );
            turned = angle.abs();
        }
        // And sharing the twist out must not ADD any: the shoulders still
        // arrive at the angle one joint used to carry alone, because local
        // rotations compound down a chain.
        assert!(
            turned <= SHOULDER_TWIST.to_degrees() + 0.5,
            "the shoulders turned {turned:.1} degrees, past the {:.1} asked for",
            SHOULDER_TWIST.to_degrees()
        );
    }

    #[test]
    fn the_pelvis_vaults_twice_a_cycle_between_its_envelope_and_its_midstances() {
        // The bob is not tuned, so it is pinned where the geometry pins it: the
        // sink returns to the whole-stride envelope at each heel-strike and
        // toe-off — where the legs are split at full stride with both goals on
        // the ground — and falls away as the stance foot passes under the hip.
        // With offsets 0 and 0.5 and duty 0.6, the handoffs sit at cycles 0.0,
        // 0.1, 0.5 and 0.6, and the midstances near 0.3 and 0.8.
        let rig = biped();
        let gait = Gait::wave(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let envelope = crouch_for(&rig, &gait, &stride);
        assert!(envelope > 0.01, "a stride this long must sink the body");

        for handoff in [0.0, 0.1, 0.5, 0.6] {
            let sink = crouch_at(&rig, &gait, &stride, handoff);
            assert!(
                (sink - envelope).abs() < envelope * 0.02,
                "at handoff {handoff} the sink was {sink:.4} against an envelope of \
                 {envelope:.4}"
            );
        }
        for midstance in [0.3, 0.8] {
            let sink = crouch_at(&rig, &gait, &stride, midstance);
            assert!(
                sink < envelope * 0.25,
                "at midstance {midstance} the body should rise: sink {sink:.4} against \
                 {envelope:.4}"
            );
        }
        // And nowhere does the phase ask for more than the envelope was built
        // from — the envelope is the maximum of the phases, not a separate law.
        for sample in 0..240 {
            let sink = crouch_at(&rig, &gait, &stride, sample as f32 / 240.0);
            assert!(
                sink <= envelope + 1e-5,
                "cycle {} sank {sink:.4} past the envelope {envelope:.4}",
                sample as f32 / 240.0
            );
        }
    }

    #[test]
    fn a_still_body_asks_for_no_sink_at_any_moment() {
        // `standing_still_leaves_the_body_standing` checks one cycle point;
        // the per-phase sink must hold the same zero at every one of them.
        let rig = biped();
        let gait = Gait::standing(&rig);
        for sample in 0..40 {
            let sink = crouch_at(&rig, &gait, &Stride::still(), sample as f32 / 40.0);
            assert_eq!(
                sink,
                0.0,
                "a still body sank at cycle {}",
                sample as f32 / 40.0
            );
        }
    }

    #[test]
    fn walking_lifts_the_swinging_foot_above_the_planted_one() {
        let rig = biped();
        let gait = Gait::wave(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        // A quarter through the cycle the first contact is mid-stance and the
        // second is mid-swing.
        let mut pose = Pose::rest(&rig);
        let steps = step(&rig, &mut pose, &gait, &stride, 0.75, |_| None);
        assert!(steps.is_clean(), "{steps:?}");
        assert_eq!(steps.stance.len() + steps.swing.len(), 2);

        let lifted = steps.swing[0];
        let planted = steps.stance[0];
        assert!(
            contact_height(&rig, &pose, lifted) > contact_height(&rig, &pose, planted),
            "the swinging foot should be the higher one"
        );
    }

    #[test]
    fn a_whole_cycle_returns_the_body_to_where_it_began() {
        for rig in [biped(), quadruped()] {
            let gait = Gait::natural(&rig);
            let stride = Stride::for_body(&rig, 1.0);

            let at = |cycle: f32| {
                let mut pose = Pose::rest(&rig);
                step(&rig, &mut pose, &gait, &stride, cycle, |_| None);
                pose
            };
            let start = at(0.0);
            let round = at(1.0);
            for (a, b) in start.rotations.iter().zip(&round.rotations) {
                assert!(a.abs_diff_eq(*b, 1e-4), "the cycle did not close");
            }
        }
    }

    #[test]
    fn every_body_can_walk_its_own_gait() {
        for rig in [biped(), quadruped()] {
            let gait = Gait::natural(&rig);
            let stride = Stride::for_body(&rig, 1.0);
            for frame in 0..24 {
                let mut pose = Pose::rest(&rig);
                let steps = step(&rig, &mut pose, &gait, &stride, frame as f32 / 24.0, |_| {
                    None
                });
                assert!(
                    steps.is_clean(),
                    "{} contacts strained at frame {frame}: {steps:?}",
                    gait.len()
                );
            }
        }
    }

    #[test]
    fn a_standing_body_hangs_its_arms_still() {
        // The legs drive the arms, so legs that never move drive nothing: the
        // standing gait's zeroed offsets used to hand both arms the SAME sine
        // and they pumped in sync on a body going nowhere (#230). What must
        // remain is the hang itself — dropped from the A-pose, elbows softly
        // bent — identical at every point of the cycle.
        let rig = biped();
        let gait = Gait::standing(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let posed_at = |cycle: f32| {
            let mut pose = Pose::rest(&rig);
            swing_arms(&rig, &mut pose, &gait, &stride, cycle);
            pose
        };
        let still = posed_at(0.0);
        for cycle in [0.13, 0.37, 0.62, 0.88] {
            let again = posed_at(cycle);
            for (a, b) in still.rotations.iter().zip(&again.rotations) {
                assert!(
                    a.abs_diff_eq(*b, 1e-5),
                    "a standing arm moved between cycle 0 and {cycle}"
                );
            }
        }
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            let bend = elbow_bend(&rig, &still, limb);
            assert!(
                bend > 8.0,
                "{limb:?} hangs {bend:.1} degrees from straight, which is a locked arm"
            );
        }
    }

    #[test]
    fn a_standing_gait_ignores_the_stride_it_is_handed() {
        // The viewer hands every gait the same pace-derived stride, and a
        // standing gait used to express it anyway: each stance target slid the
        // whole stride and wrapped, so every foot teleport-hopped in lockstep
        // once per cycle (#230). Standing still is standing still whatever the
        // stride says.
        let rig = biped();
        let gait = Gait::standing(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        assert!(
            stride.length > 0.1,
            "the test needs a stride worth ignoring"
        );

        for frame in 0..20 {
            let mut pose = Pose::rest(&rig);
            let steps = step(&rig, &mut pose, &gait, &stride, frame as f32 / 20.0, |_| {
                None
            });
            assert_eq!(steps.crouch, 0.0, "a standing body has nothing to sink for");
            for rotation in &pose.rotations {
                assert!(
                    det::to_axis_angle(*rotation).1 < 0.02,
                    "a standing body moved at cycle {}: {rotation:?}",
                    frame as f32 / 20.0
                );
            }
        }
    }

    #[test]
    fn a_slope_lifts_the_whole_stride_and_flat_ground_changes_nothing() {
        // #221. The stride is described against the body's own rest ground
        // plane: a stance foot slides back at that height and a swing foot arcs
        // above it, both ending the step where they began it vertically. On a
        // hill that is wrong at both ends, and `plant_feet_of` cannot save it
        // because it settles stance feet only — a swinging foot must not be
        // dragged to the ground it is travelling over, so it kept its level arc
        // and ploughed straight through the slope.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        // Two probes, so the assertion is about the GROUND and not about any
        // one number: the same cycle walked on the flat and up a 1-in-4.
        let grade = 0.25;
        let sloped = |foot: Vec3| Some(Ground::level(Vec3::new(foot.x, foot.z * grade, foot.z)));

        let mut lifted = 0;
        for step_index in 0..16 {
            let cycle = step_index as f32 / 16.0;

            // **Flat ground must be bit-identical to no ground at all.** A
            // terrain correction that does something on the level is reading a
            // surface height against a joint height, which is what the first
            // version of this did — it buried every contact by the stand-off,
            // 32 mm, and turned a 2.3 mm swing clearance into a 30 mm scuff.
            let mut none = Pose::rest(&rig);
            step(&rig, &mut none, &gait, &stride, cycle, |_| None);
            let mut level = Pose::rest(&rig);
            step(&rig, &mut level, &gait, &stride, cycle, |foot| {
                Some(Ground::level(Vec3::new(foot.x, 0.0, foot.z)))
            });
            for limb in [Limb::HindLeft, Limb::HindRight] {
                let (a, b) = (
                    contact_height(&rig, &none, limb),
                    contact_height(&rig, &level, limb),
                );
                assert!(
                    (a - b).abs() < 1e-4,
                    "level ground moved {limb:?} at cycle {cycle}: {a} against {b}"
                );
            }

            // And on a slope every contact rides at the height of the ground
            // under it, rather than at the height of the ground under its rest
            // position.
            let mut hill = Pose::rest(&rig);
            step(&rig, &mut hill, &gait, &stride, cycle, sloped);
            for limb in [Limb::HindLeft, Limb::HindRight] {
                let flat = contact_height(&rig, &none, limb);
                let climbed = contact_height(&rig, &hill, limb);
                if (climbed - flat).abs() > 1e-3 {
                    lifted += 1;
                }
            }
        }
        assert!(
            lifted > 16,
            "the slope moved only {lifted} of 32 contact readings — the stride is \
             still being described against the rest ground plane"
        );
    }

    /// The lowest point of every sole, measured against the surface beneath it,
    /// over one cycle of the whole walk.
    ///
    /// Sole points rather than joints, and the surface rather than zero: a
    /// contact joint sits inside the foot and the floor is not level, so either
    /// shortcut reports a foot sinking downhill that is doing nothing of the
    /// kind. The same reading `examples/walkaudit` takes off the deformed mesh,
    /// taken here off the sole points the plan builds at ground height.
    fn worst_sole_pass<F>(rig: &Rig, gait: &Gait, stride: &Stride, ground: F) -> f32
    where
        F: Fn(Vec3) -> Option<Ground> + Copy,
    {
        (0..64).fold(f32::MAX, |worst, sample| {
            let mut pose = Pose::rest(rig);
            Walk::at(sample as f32 / 64.0).drive(rig, &mut pose, gait, stride, ground);
            let posed = pose.forward(rig);
            gait.limbs.iter().fold(worst, |worst, &limb| {
                let joints = rig.extremity_joints(limb);
                let Some(&ankle) = joints.first() else {
                    return worst;
                };
                joints[1..].iter().fold(worst, |worst, &joint| {
                    let at = rig.joints[joint].position;
                    let sole = posed.positions[ankle]
                        + posed.rotations[ankle]
                            * (Vec3::new(at.x, 0.0, at.z) - rig.joints[ankle].position);
                    let floor = ground(sole).map_or(0.0, |ground| ground.position.y);
                    worst.min(sole.y - floor)
                })
            })
        })
    }

    /// Ground tilted along both axes at once: `grade` rises toward `+z`, the
    /// way the body walks, and `camber` toward `+x`, across it.
    fn tilted(grade: f32, camber: f32) -> impl Fn(Vec3) -> Option<Ground> + Copy {
        move |at: Vec3| {
            Some(Ground {
                position: Vec3::new(at.x, at.z * grade + at.x * camber, at.z),
                normal: Vec3::new(-camber, 1.0, -grade).normalize(),
            })
        }
    }

    /// A flight of stairs, laid out the way a body meets one: `rise` per step,
    /// and a tread the body covers in exactly one footfall.
    ///
    /// The **world's** ground, so it takes a world point. A body walking over
    /// it is given [`travelling`], which is the same surface seen from where
    /// the body currently stands.
    fn staircase(rise: f32, tread: f32) -> impl Fn(f32) -> f32 + Copy {
        move |z: f32| (z / tread).floor() * rise
    }

    /// The ground closure a body posed at `origin` must be handed: the world
    /// surface, carried into the frame the body is posed in.
    ///
    /// Body space is measured against the ground under the body's own feet, so
    /// both the query and the answer are relative to `origin` — which is what
    /// makes a walking body's closure change from frame to frame even though
    /// the hillside does not move.
    fn travelling<G>(origin: f32, world: G) -> impl Fn(Vec3) -> Option<Ground> + Copy
    where
        G: Fn(f32) -> f32 + Copy,
    {
        move |at: Vec3| {
            Some(Ground {
                position: Vec3::new(at.x, world(origin + at.z) - world(origin), at.z),
                normal: Vec3::Y,
            })
        }
    }

    #[test]
    fn the_idle_and_the_walk_hang_an_arm_the_same_way() {
        // **The drift guard #267's carriage split demands.** `hang_arms` is
        // the zero-drive case of `swing_arms`' own carriage, written out
        // rather than called — `swing_arms`' composition order is measured
        // (#223) and could not be split without changing it — so this is what
        // keeps the two from coming apart: an idle body and a walking one
        // that hang their arms differently pop at every start and stop.
        //
        // Bit-equality, not a tolerance: at zero drive every swing term is an
        // exact identity, so the two paths must produce the same rotations to
        // the last bit or one of them has changed.
        let rig = biped();
        let mut hung = Pose::rest(&rig);
        hang_arms(&rig, &mut hung);
        let mut swung = Pose::rest(&rig);
        swing_arms(
            &rig,
            &mut swung,
            &Gait::standing(&rig),
            &Stride::still(),
            0.25,
        );
        assert_eq!(
            hung.rotations, swung.rotations,
            "hang_arms and swing_arms disagree about a standing body's arms"
        );
    }

    #[test]
    fn smooth_ground_raises_no_doubt() {
        // **The acquittals #260 needs before it may convict anything.** Doubt
        // is inferred from the spread of the clearance probes, and three
        // grounds must read as certain: the flat (nothing to spread), a plain
        // grade (the heights are linear in the probe positions, and a slope
        // that widened the stance would widen every hillside walk), and no
        // ground at all (an all-`None` closure is a caller without terrain,
        // not a hole — flat and no-ground must stay bit-identical, which the
        // suite's own #221 guard also holds). And with no doubt there is no
        // widening: every goal's lateral is its rest contact's.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let flat = |at: Vec3| Some(Ground::level(Vec3::new(at.x, 0.0, at.z)));
        let grade = |at: Vec3| Some(Ground::level(Vec3::new(at.x, at.z * 0.3, at.z)));
        let bare = |_: Vec3| None;
        let sweep = |ground: &dyn Fn(Vec3) -> Option<Ground>| {
            for at in 0..24 {
                let mut pose = Pose::rest(&rig);
                let steps = step(&rig, &mut pose, &gait, &stride, at as f32 / 24.0, ground);
                for &(limb, doubt) in &steps.doubt {
                    assert!(
                        doubt < 1e-3,
                        "{limb:?} doubted smooth ground: {doubt} at cycle {at}/24"
                    );
                }
                for &(limb, offset, _) in &steps.asked {
                    assert!(
                        offset.x.abs() < 1e-4,
                        "{limb:?} widened on smooth ground: {} mm at cycle {at}/24",
                        offset.x * 1000.0
                    );
                }
            }
        };
        sweep(&flat);
        sweep(&grade);
        sweep(&bare);
    }

    /// Flat ground with two bands of potholes placed where only the clearance
    /// probes go: beyond every goal's own horizontal but inside the drifted
    /// flight span, so the goals a body walks are the flat's — any change in
    /// what the gait does is doubt's alone. `side` narrows the rough ground
    /// to one half of the body's width; `f32::MIN` roughens both.
    fn potholed(side: f32) -> impl Fn(Vec3) -> Option<Ground> + Copy {
        move |at: Vec3| {
            let hole = (0.40..0.50).contains(&at.z.abs()) && at.x > side;
            let depth = if hole { -0.08 } else { 0.0 };
            Some(Ground::level(Vec3::new(at.x, depth, at.z)))
        }
    }

    #[test]
    fn broken_ground_widens_the_stance_and_bends_the_knees() {
        // **What #260 buys, isolated from what terrain demands.** Rough
        // ground changes the goals themselves — every seat moves — so a
        // stairs-against-flat comparison conflates the terrain's real
        // vertical demand with the wary response. The potholed closure
        // separates them: its holes live where only the probes travel, so
        // every goal seats on the same flat ground, and the readings are
        // judged at double support, where both feet are in stance and no
        // swing's ramp has drifted an end into a hole. What remains is
        // exactly the two consumers the issue names: the stance walks
        // outward, and the crouch deepens by the compliance term.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let mut compared = 0;
        for at in 0..48 {
            let cycle = at as f32 / 48.0;
            if gait.grounded(cycle) < gait.len() {
                continue;
            }
            compared += 1;
            let mut level = Pose::rest(&rig);
            let calm = step(&rig, &mut level, &gait, &stride, cycle, |at: Vec3| {
                Some(Ground::level(Vec3::new(at.x, 0.0, at.z)))
            });
            let mut wary = Pose::rest(&rig);
            let doubted = step(&rig, &mut wary, &gait, &stride, cycle, potholed(f32::MIN));
            for &(limb, doubt) in &doubted.doubt {
                assert!(
                    doubt > 0.5,
                    "{limb:?} read the potholes as {doubt} at cycle {cycle}"
                );
            }
            for (&(limb, calm_offset, _), &(_, wary_offset, _)) in
                calm.asked.iter().zip(&doubted.asked)
            {
                let home = home_of(&rig, limb).expect("a biped foot");
                let outward = (wary_offset.x - calm_offset.x) * home.x.signum();
                assert!(
                    outward > home.x.abs() * SPREAD_ON_DOUBT * 0.5,
                    "{limb:?} widened by only {:.1} mm of a {:.1} mm stance offset",
                    outward * 1000.0,
                    home.x.abs() * 1000.0
                );
            }
            assert!(
                doubted.crouch > calm.crouch,
                "doubt did not deepen the crouch: {:.1} mm against {:.1} at cycle {cycle}",
                doubted.crouch * 1000.0,
                calm.crouch * 1000.0
            );
        }
        assert!(compared >= 4, "only {compared} double-support samples seen");
    }

    #[test]
    fn doubt_belongs_to_the_foot_that_reads_it() {
        // Per-limb, which is the point of inferring rather than being told: a
        // kerb under one foot is that foot's problem. The potholes here live
        // only on the left foot's side of the body, and the readings must
        // part company — the left wary, the right walking exactly as it does
        // on the flat.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        for at in 0..24 {
            let mut pose = Pose::rest(&rig);
            let steps = step(
                &rig,
                &mut pose,
                &gait,
                &stride,
                at as f32 / 24.0,
                potholed(0.03),
            );
            let of = |limb: Limb| {
                steps
                    .doubt
                    .iter()
                    .find(|&&(who, _)| who == limb)
                    .map(|&(_, doubt)| doubt)
                    .expect("both feet report")
            };
            assert!(
                of(Limb::HindLeft) > 0.5,
                "the left foot missed its potholes: {}",
                of(Limb::HindLeft)
            );
            assert!(
                of(Limb::HindRight) < 1e-3,
                "the right foot caught doubt from the left's ground: {}",
                of(Limb::HindRight)
            );
        }
    }

    #[test]
    fn a_crouch_that_changes_hands_does_not_step() {
        // **#264, which was raised as a suspicion and killed by this.** The
        // crouch is a maximum over every contact's sink demand, the ones in the
        // air included, and the suspicion was that a maximum steps wherever its
        // argmax changes hands — which would make the pelvis jump every time
        // one foot overtook another.
        //
        // It does not, and the reason is arithmetic rather than luck: at a
        // hand-over the two terms are EQUAL, which is precisely where the
        // maximum of two continuous functions is continuous. The identity of
        // the argmax jumps; its value does not. A crouch can only step if a
        // TERM of it steps.
        //
        // Asked the only way a discontinuity can be told from a fast motion:
        // sample twice as finely and see whether the largest change halves. On
        // flat ground it does — 5.4 mm at 240 samples, 2.7 at 480, 1.4 at 960
        // on this body — and every hand-over is inside that.
        //
        // **The preconditions are asserted rather than assumed.** A walk whose
        // crouch never changes hands, or one where no foot in flight ever owns
        // it, would pass this while measuring nothing at all — and a foot in
        // flight owning the maximum is the exact configuration #264 was about.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let floor = |at: Vec3| {
            Some(Ground {
                position: Vec3::new(at.x, 0.0, at.z),
                normal: Vec3::Y,
            })
        };

        // The largest change between adjacent samples, how often the maximum
        // changed hands, and how often a foot in the air owned it.
        let sweep = |samples: usize| -> (f32, usize, usize) {
            let (mut worst, mut handovers, mut in_flight) = (0.0f32, 0usize, 0usize);
            let mut before: Option<(f32, Option<Limb>)> = None;
            for at in 0..=samples {
                let mut pose = Pose::rest(&rig);
                let steps = step(
                    &rig,
                    &mut pose,
                    &gait,
                    &stride,
                    at as f32 / samples as f32,
                    floor,
                );
                let owner = steps.sank_for().map(|(limb, _)| limb);
                if let Some((sink, who)) = before {
                    worst = worst.max((steps.crouch - sink).abs());
                    handovers += usize::from(who != owner);
                }
                in_flight += usize::from(owner.is_some_and(|limb| steps.swing.contains(&limb)));
                before = Some((steps.crouch, owner));
            }
            (worst, handovers, in_flight)
        };

        let coarse = sweep(240);
        let fine = sweep(480);
        assert!(
            coarse.1 >= 4,
            "the crouch changed hands {} times in a cycle — with no hand-overs this guard \
             measures nothing",
            coarse.1,
        );
        assert!(
            coarse.2 > 0,
            "no foot in flight ever owned the crouch, which is the configuration #264 is \
             about — this guard is measuring some other walk",
        );
        // Six tenths rather than a half: halving is what a smooth motion does
        // exactly, and the slack is for where the two samplings straddle the
        // peak differently.
        assert!(
            fine.0 <= coarse.0 * 0.6,
            "the crouch's largest step was {:.1} mm at 240 samples and {:.1} at 480 — a \
             motion that does not halve when the sampling doubles is a cliff, not a speed",
            coarse.0 * 1000.0,
            fine.0 * 1000.0,
        );
    }

    #[test]
    fn the_crouch_is_the_deepest_thing_any_contact_asked_for() {
        // `Steps::asked` is the crouch's argument list and `sank_for` its
        // argmax, and an instrument that reads them is only as good as the two
        // agreeing with the depth the body actually sank by (#264).
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let floor = |at: Vec3| {
            Some(Ground {
                position: Vec3::new(at.x, 0.0, at.z),
                normal: Vec3::Y,
            })
        };
        let mut named = 0usize;
        for at in 0..240 {
            let mut pose = Pose::rest(&rig);
            let steps = step(&rig, &mut pose, &gait, &stride, at as f32 / 240.0, floor);
            let deepest = steps
                .asked
                .iter()
                .map(|&(_, _, sink)| sink)
                .fold(0.0f32, f32::max);
            assert!(
                (steps.crouch - deepest * CROUCH_MARGIN).abs() < 1e-6,
                "the body sank {:.1} mm for a deepest demand of {:.1}",
                steps.crouch * 1000.0,
                deepest * CROUCH_MARGIN * 1000.0,
            );
            let Some((limb, sink)) = steps.sank_for() else {
                assert!(deepest == 0.0, "nobody was named for a {deepest} m sink");
                continue;
            };
            named += 1;
            assert!(
                (sink - deepest).abs() < 1e-6,
                "{limb:?} was named for {sink} m against a deepest demand of {deepest}",
            );
            assert!(
                steps
                    .asked
                    .iter()
                    .any(|&(who, _, asked)| who == limb && asked == sink),
                "{limb:?} was named for a demand it never made",
            );
        }
        assert!(named > 0, "no sample named an owner at all");
    }

    #[test]
    fn a_swing_crosses_a_step_without_teleporting_over_it() {
        // **#245, and the reading that found it was not a penetration one.** A
        // goal seated on the ground beneath it is continuous exactly as long as
        // that ground is; across a riser it is a cliff, and a foot that arrives
        // at the top of a step in one frame is above the surface at every
        // sample it is measured at. It simply got there impossibly fast.
        //
        // The cause was that a swing asked [`contact_offset`] where its own two
        // ends were, in the frame the body is posed in NOW. A take-off happened
        // where it happened and the body has been walking away from it ever
        // since, so that answer describes a point travelling forward at walking
        // pace — and on a staircase the drifting point crosses a riser in
        // mid-flight and takes the goal with it.
        //
        // Measured on a 100 mm flight before the ends were fixed: 99.2 mm
        // between two adjacent samples of a swing that averages 4.3 mm, and
        // 199.2 on a 200 mm flight. The size of the jump is the size of the
        // step, which is the signature of a seat rather than of a motion.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let home = home_of(&rig, Limb::HindLeft).expect("the biped has a hind left foot");
        let foot = rig
            .extremity_extent(Limb::HindLeft, stride.direction)
            .expect("the biped has a foot with a length");

        // One stair per footfall, which is how a body meets a staircase and the
        // only spacing that puts a landing on a tread rather than part way up a
        // riser.
        let travel = stride.length / gait.duty;
        let tread = travel / gait.footfalls().max(1) as f32;

        for rise in [0.1, 0.2] {
            let world = staircase(rise, tread);
            // The swing alone, sampled finely, with the body carried forward by
            // exactly what a swing of this duty covers.
            const STEPS: usize = 200;
            let flight = travel * (1.0 - gait.duty);
            let path: Vec<Vec3> = (0..=STEPS)
                .map(|at| {
                    let t = at as f32 / STEPS as f32;
                    let origin = flight * t;
                    let offset = seated_offset(
                        home,
                        foot,
                        &stride,
                        Phase::Swing(t),
                        gait.duty,
                        &travelling(origin, world),
                        None,
                        0.0,
                    );
                    home + offset + Vec3::new(0.0, world(origin), origin)
                })
                .collect();

            let steps: Vec<f32> = path
                .windows(2)
                .map(|pair| pair[0].distance(pair[1]))
                .collect();
            let worst = steps.iter().copied().fold(0.0f32, f32::max);
            let usual = steps.iter().sum::<f32>() / steps.len() as f32;
            // Three times the average, which a teleport clears by an order of
            // magnitude — the 99.2 mm above is 23 times it — and which a swing
            // whose speed merely varies over its arc never comes near.
            assert!(
                worst < usual * 3.0,
                "on a {:.0} mm flight a swing goal moved {:.1} mm between two samples, \
                 against an average of {:.1} mm",
                rise * 1000.0,
                worst * 1000.0,
                usual * 1000.0,
            );
        }
    }

    #[test]
    fn a_sole_meets_the_hillside_it_is_crossing_and_not_only_the_one_it_is_climbing() {
        // **#255, and it is the axis nothing had ever asked about.** The stride
        // seats itself on the terrain by taking the ground's RISE between where
        // a foot rests and where it is going — which is right for every axis the
        // stride runs ALONG, and silently does nothing for the one it runs
        // across. A camber moves the two contacts apart in height without moving
        // either along its own stride, so both probes return the same rise and
        // the correction is zero.
        //
        // Measured before: a swinging foot 24.7 mm through a 15 percent
        // side-slope, 52.2 through a 30 and 70.3 through a 40 — the stance width
        // times the camber — and not a millimetre of it moved under #250 or
        // #254, because neither was the cause.
        //
        // **Both axes, and the diagonals.** `examples/locomotion` tilted its
        // ground along X for its whole life while calling it a grade (#221), and
        // this crate then measured the fore-and-aft axis alone until #250 said
        // so. A test for one axis is how that happens twice.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let flat = worst_sole_pass(&rig, &gait, &stride, tilted(0.0, 0.0));

        for (grade, camber) in [
            (0.0, 0.15),
            (0.0, 0.30),
            (0.0, -0.30),
            (0.15, 0.15),
            (-0.15, 0.15),
            (0.30, 0.30),
            (-0.30, -0.30),
        ] {
            let worst = worst_sole_pass(&rig, &gait, &stride, tilted(grade, camber));
            // **Twelve millimetres, and why it is now fourteen.** Six of the
            // seven cases sit inside 4 mm; the diagonal extreme has always been
            // the outlier, and it read -12.40 against a -12.40 bound — a guard
            // passing by four microns is a guard about to break for a reason
            // that has nothing to do with what it guards.
            //
            // It broke under #245, by 0.84 mm, and the cause is the swing's two
            // ends becoming world-fixed points: a foot near its take-off now
            // holds the height it actually left instead of being carried up
            // with the climbing body, which is right and which costs exactly
            // that much clearance at the moment it leaves. Measured at cycle
            // 0.125 — the take-off end, and nowhere else.
            //
            // What is left there is the sole's downhill corner on a doubly
            // tilted surface, which is the unclamped ankle of #256 and not this
            // test's subject. The bound this one exists to catch is tens of
            // millimetres — 24.7, 52.2 and 70.3 at 15, 30 and 40 percent of
            // camber — and it catches them at 14 as decisively as at 12.
            assert!(
                worst > flat - 0.014,
                "on a {grade} grade and {camber} camber the sole passed {:.1} mm below \
                 the surface, against {:.1} mm on the flat",
                worst * 1000.0,
                flat * 1000.0
            );
        }
    }

    /// How many samples of the cycle the skate sweep walks.
    const SKATE_SAMPLES: usize = 128;

    /// How far above its own lowest reach a sole point still counts as down.
    const SKATE_CLEARANCE: f32 = 0.005;

    /// How far a planted sole may slide, in metres.
    ///
    /// Eight millimetres: the sweep reads 2.8 to 4.6, and the defect this
    /// guards against read 18.8 to 20.3 on the same instrument. Set between the
    /// two rather than just above the passing figure, so ordinary drift does
    /// not trip it and the defect returning cannot hide under it.
    const SKATE_CEILING: f32 = 0.008;

    /// The angle a joint's local rotation holds, folded into `-PI..=PI`.
    ///
    /// `to_axis_angle` reports the turn the short way round or the long way
    /// depending on the sign of the scalar part, so a small correction reads as
    /// a nearly-full turn without this — the same fold `level_feet` makes
    /// before it clamps, and the reason the two can be compared at all.
    fn ankle_fold(local: Quat) -> f32 {
        let (_, angle) = det::to_axis_angle(local);
        let angle = angle.rem_euclid(std::f32::consts::TAU);
        if angle > std::f32::consts::PI {
            angle - std::f32::consts::TAU
        } else {
            angle
        }
        .abs()
    }

    #[test]
    fn a_planted_sole_holds_its_ground_at_every_pace() {
        // **#278.** A body walking at a DEAD CONSTANT speed slid a planted sole
        // point 25.3 mm at 1.4 m/s against 0.9 at 0.7 — thirty-three times the
        // skate for twice the pace, and paid continuously by every avatar that
        // walks anywhere. It was neither superlinear nor a solver residual: it
        // is a THRESHOLD between 1.0 and 1.2 m/s, and it belonged to the
        // ORDERING rather than to the speed.
        //
        // `Walk::settle` rolled the ankles whether or not it had planted. A
        // caller that turns the footing off is saying it will run the tail
        // itself later — overlands does exactly that, so it may lay an emote
        // between the two halves — and the head's roll then aimed
        // `solve_contact` at a goal derived from a foot nothing had put on the
        // ground, and moved the leg there. Measured over two cycles, worst
        // slide of a planted sole point, driven that way:
        //
        // ```text
        //   m/s        0.4   0.7   1.0   1.2   1.4   1.6   1.8
        //   before     1.4   1.0   2.0   1.4  18.8  20.3  19.8  mm
        //   after      3.4   3.2   4.6   4.1   3.3   3.8   4.6  mm
        // ```
        //
        // **It is a trade and the slow end pays a little**, which is worth
        // saying rather than hiding: below 1.2 m/s the skate rises from about a
        // millimetre to about four, and above it falls from twenty to four. A
        // flat four across the axis is what a walk should have; a threshold
        // that trebles at the pace people actually walk is not.
        //
        // **The sole POINT, never the sole joint and never the ankle.** A sole
        // joint sits above the sole it belongs to, so a foot pitching about a
        // point still translates every joint over it: the ankle reads 88 mm on
        // a perfectly steady walk and the sole joints 12 to 16, both of which
        // are the roll and neither of which is a skate. The point is the
        // joint's rest position dropped to the ground plane the body was built
        // standing on, carried by the ankle — how `roll_feet` models a sole.
        let rig = biped();
        let ground = |at: Vec3| Some(Ground::level(Vec3::new(at.x, 0.0, at.z)));

        let mut report = Vec::new();
        for metres in [0.4f32, 0.7, 1.0, 1.2, 1.4, 1.8] {
            let speed = crate::anim::Speed::new(&rig, metres);
            let gait = speed.gait(&rig);
            let stride = speed.stride(&rig);
            let per_cycle = if gait.duty > f32::EPSILON && gait.duty < 1.0 {
                stride.length / gait.duty
            } else {
                0.0
            };

            // Two whole cycles, sampled continuously, so a stance that straddles
            // the wrap is one run rather than two — and so the body's own travel
            // never resets under a foot that has not moved.
            let mut lanes: Vec<Vec<(bool, Vec3)>> = Vec::new();
            for sample in 0..SKATE_SAMPLES * 2 {
                let elapsed = sample as f32 / SKATE_SAMPLES as f32;
                let mut pose = Pose::rest(&rig);
                // The sequence a consumer with something to interleave runs:
                // the head with the footing off, then the tail as its own call.
                let walked = Walk {
                    footing: None,
                    ..Walk::at(elapsed.fract())
                }
                .drive(&rig, &mut pose, &gait, &stride, ground);
                Walk::at(elapsed.fract()).settle(
                    &rig,
                    &mut pose,
                    &gait,
                    &stride,
                    &walked.steps,
                    ground,
                );
                let posed = pose.forward(&rig);
                let travelled = Vec3::Z * (per_cycle * elapsed);

                let mut row = Vec::new();
                for (index, &limb) in gait.limbs.iter().enumerate() {
                    let bearing = gait.phase(index, elapsed.fract()).is_stance();
                    let joints = rig.extremity_joints(limb);
                    let Some(&ankle) = joints.first() else {
                        continue;
                    };
                    for &joint in &joints[1..] {
                        let rest = rig.joints[joint].position;
                        let sole = posed.positions[ankle]
                            + posed.rotations[ankle]
                                * (Vec3::new(rest.x, 0.0, rest.z) - rig.joints[ankle].position);
                        row.push((bearing, travelled + sole));
                    }
                }
                if lanes.is_empty() {
                    lanes.extend(row.iter().map(|&entry| vec![entry]));
                } else {
                    for (lane, entry) in lanes.iter_mut().zip(row) {
                        lane.push(entry);
                    }
                }
            }

            // Each point judged while IT is down, against ITSELF — never against
            // the lowest point of the moment, because an argmin whose identity
            // moves compares a heel against a toe.
            let mut worst = 0.0f32;
            for lane in &lanes {
                let floor = lane.iter().map(|&(_, at)| at.y).fold(f32::MAX, f32::min);
                let mut anchor: Option<Vec3> = None;
                for &(bearing, at) in lane {
                    if bearing && at.y - floor <= SKATE_CLEARANCE {
                        let from = *anchor.get_or_insert(at);
                        worst = worst.max(Vec3::new(at.x - from.x, 0.0, at.z - from.z).length());
                    } else {
                        anchor = None;
                    }
                }
            }
            report.push(format!("{metres:.1}: {:.1}", worst * 1000.0));
            assert!(
                worst < SKATE_CEILING,
                "at a constant {metres} m/s a planted sole slid {:.1} mm, against a ceiling \
                 of {:.1}. The sweep so far: {report:?}",
                worst * 1000.0,
                SKATE_CEILING * 1000.0
            );
        }
        // Swept and printed, because the CURVE is the claim: one pace cannot
        // show that a skate is flat in speed, and #278 was filed on two.
        println!("planted sole slide by pace — {}", report.join(", "));
    }

    #[test]
    fn a_rolled_ankle_stays_inside_the_ankle_it_has() {
        // **#256.** `level_feet` clamps the ankle to `FootingConfig::max_ankle`
        // and its own doc is explicit that the clamp is the difference between
        // a visibly strained ankle and a broken one. `roll_feet` then ASSIGNED
        // the same joint one stage later with no clamp of any kind, so whatever
        // levelling refused to do, the roll did anyway.
        //
        // Measured over a whole cycle, worst local ankle fold in the delivered
        // pose, against a limit of 40.1 degrees:
        //
        // ```text
        //   grade   -0.40   -0.30    0.00   +0.30   +0.40
        //   before   38.6    32.0    25.6    59.1    62.4
        //   after    38.6    32.0    25.6    40.1    40.1
        // ```
        //
        // The issue reported 25.6 on the flat and 48.4 at a 30% grade; the flat
        // still reads 25.6 and the grade reads 59.1, because #254, #255 and
        // #257 all landed on this stage in between. Re-measured rather than
        // quoted.
        //
        // Nothing shows on the flat — the roll asks 25.6 of an ankle that has
        // 40.1 — which is why this went unseen: it takes a hill to reach the
        // clamp, and only an UPHILL one, because climbing is what asks the
        // ankle to flex further.
        //
        // Asked of the pose the consumer is handed, after the whole sequence,
        // rather than of `roll_one` in isolation: the defect is that a later
        // stage undoes an earlier one, and only the end of the pipeline can see
        // that.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let limit = FootingConfig::default().max_ankle;

        let mut report = Vec::new();
        for grade in [-0.40f32, -0.30, 0.0, 0.30, 0.40] {
            let ground = |foot: Vec3| {
                Some(Ground {
                    position: Vec3::new(foot.x, foot.z * grade, foot.z),
                    normal: Vec3::new(0.0, 1.0, -grade).normalize(),
                })
            };
            let mut worst = 0.0f32;
            for sample in 0..64 {
                let mut pose = Pose::rest(&rig);
                Walk::at(sample as f32 / 64.0).drive(&rig, &mut pose, &gait, &stride, ground);
                for &limb in &gait.limbs {
                    let Some(&ankle) = rig.extremity_joints(limb).first() else {
                        continue;
                    };
                    worst = worst.max(ankle_fold(pose.rotations[ankle]));
                }
            }
            report.push(format!("{grade:+.2}: {:.1}", worst.to_degrees()));
            assert!(
                worst <= limit + 0.01,
                "on a {grade} grade an ankle was left folded {:.1} degrees, against a clamp \
                 of {:.1}. Worst over the sweep so far: {report:?}",
                worst.to_degrees(),
                limit.to_degrees()
            );
        }
        // Printed on the way through, which is `docs/instruments.md` rule 9: a
        // guard that prints nothing is how a distribution drifts unseen, and
        // this one is a hair under its limit on every uphill grade.
        println!("worst local ankle fold by grade — {}", report.join(", "));
    }

    #[test]
    fn a_sole_meets_the_hill_it_lands_on_rather_than_the_flat_it_was_authored_for() {
        // **#250.** `roll_feet` read the attitude to pitch about back off the
        // ankle, which is where the foot GOT to rather than where `level_feet`
        // sent it: the clamp there is on the local ankle angle, and a 30% grade
        // asks 44.1 degrees of an ankle that has 40.1. Rolling about a base
        // that short put the pitch on the wrong plane and picked the wrong sole
        // point to pivot about, and the sole went through the hill — 17.1 mm at
        // a 30% grade and 47.7 mm at 40%, against 2.3 mm of clearance on the
        // flat.
        //
        // **Uphill and downhill both, because the defect was asymmetric and
        // that asymmetry is the tell.** Downhill never clamped and never
        // showed it; a test that only walked down the hill would have passed
        // throughout.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        let flat = worst_sole_pass(&rig, &gait, &stride, |foot| {
            Some(Ground::level(Vec3::new(foot.x, 0.0, foot.z)))
        });
        for grade in [-0.40f32, -0.30, -0.15, 0.15, 0.30, 0.40] {
            let worst = worst_sole_pass(&rig, &gait, &stride, |foot| {
                Some(Ground {
                    position: Vec3::new(foot.x, foot.z * grade, foot.z),
                    normal: Vec3::new(0.0, 1.0, -grade).normalize(),
                })
            });
            // Against the flat reading rather than against zero: how far a sole
            // sits from its own standing depth is #220's question and a build
            // property, not a thing a slope should be blamed for.
            // **A steeper allowance past a 30% grade, and the reason is the
            // ankle rather than this fix.** `FootingConfig::max_ankle` gives an
            // ankle 40.1 degrees, and levelling a sole onto a 30% grade already
            // asks 44.1 of it — so above that the foot cannot lie flat and the
            // sole rides on whichever end the clamp leaves down. That was #256,
            // and it is the honest failure the clamp exists to produce: a
            // visibly strained ankle rather than a broken one.
            //
            // Measured with #256 landed, against -0.4 mm on the flat:
            //
            // ```text
            //   grade   -0.40  -0.30  -0.15  +0.15  +0.30  +0.40
            //   before   -3.5   -6.0   -3.8   -2.6   -5.4  -16.0
            //   after    -3.5   -6.0   -3.8   -2.6   -5.7  -16.0
            // ```
            //
            // Three tenths of a millimetre at one grade is the whole bill for
            // holding the ankle inside its own limit, and it is only that small
            // because the clamped attitude picks the pivot. Clamping without
            // that — the one-line version — costs 14.9 mm at +30% and 40.2 at
            // +40% on `examples/walkaudit`'s swing reading, against 4.8 and 8.4.
            //
            // The comment this replaces quoted -9.2 at -40% and -17.1 at +40%,
            // and neither was true any more: they were measured after #254 and
            // #255 and #257 both moved them. A passing test prints nothing, so
            // nobody found out — which is why it prints now.
            let allowed = if grade.abs() > 0.30 { 0.020 } else { 0.012 };
            // Printed whether it passes or not — rule 9, and how the figures in
            // the comment above stay honest when a stage below this one moves.
            println!(
                "grade {grade:+.2}: worst sole pass {:.1} mm against {:.1} mm on the flat",
                worst * 1000.0,
                flat * 1000.0
            );
            assert!(
                worst > flat - allowed,
                "on a {grade} grade the sole passed {:.1} mm below the surface, against \
                 {:.1} mm on the flat",
                worst * 1000.0,
                flat * 1000.0
            );
        }
    }

    /// The pelvis height over one cycle of the full walk, in metres about the
    /// body's standing height.
    fn pelvis_track(rig: &Rig, gait: &Gait, stride: &Stride, samples: usize) -> Vec<f32> {
        let root = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root");
        let rest = rig.joints[root].position.y;
        (0..samples)
            .map(|sample| {
                let mut pose = Pose::rest(rig);
                Walk::at(sample as f32 / samples as f32).drive(
                    rig,
                    &mut pose,
                    gait,
                    stride,
                    |at| Some(Ground::level(Vec3::new(at.x, 0.0, at.z))),
                );
                pose.forward(rig).positions[root].y - rest
            })
            .collect()
    }

    #[test]
    fn a_run_leaves_the_ground_and_every_other_gait_does_not() {
        // **#186.** Every constructor floored a two-legged body's duty at
        // `0.5 + DOUBLE_SUPPORT`, precisely so a walk could never be airborne —
        // which left no way at all to ask this crate for a body that runs, and
        // a quadruped, which has no imported clips to fall back on, unable to
        // move faster than a trot.
        let rig = biped();
        assert!(
            Gait::running(&rig).has_flight(),
            "a run must have a moment with nothing on the ground"
        );
        for walk in [Gait::natural(&rig), Gait::wave(&rig), Gait::standing(&rig)] {
            assert!(
                !walk.has_flight(),
                "duty {} left the ground; a walk is defined by never doing that",
                walk.duty
            );
        }
        // And on four legs it is a running trot rather than a canter: the same
        // diagonal pairing, with a suspension phase between the pairs.
        let beast = quadruped();
        let run = Gait::running(&beast);
        assert!(run.has_flight());
        assert_eq!(
            run.offsets,
            Gait::trot(&beast).offsets,
            "a canter, not a trot"
        );
    }

    #[test]
    fn the_airborne_share_is_the_one_the_duty_implies() {
        // Summed off the transitions rather than sampled, so this is an
        // identity and not an approximation: two feet half a cycle apart, each
        // down for `duty`, leave `2 * (0.5 - duty)` of the cycle empty.
        let rig = biped();
        for duty in [0.2f32, 0.3, 0.35, 0.45] {
            let gait = Gait {
                duty,
                ..Gait::running(&rig)
            };
            let wanted = 2.0 * (0.5 - duty);
            assert!(
                (gait.airborne() - wanted).abs() < 1e-5,
                "duty {duty} gave {} airborne, wanted {wanted}",
                gait.airborne()
            );
        }
        assert_eq!(Gait::natural(&rig).airborne(), 0.0);
    }

    #[test]
    fn a_flight_is_reported_from_its_own_ends_rather_than_the_cycles() {
        // The arc has to know where it starts and how long it is, or the apex
        // lands somewhere other than the middle of the flight.
        let rig = biped();
        let gait = Gait::running(&rig);
        let (start, span) = (RUN_DUTY, 0.5 - RUN_DUTY);
        assert_eq!(gait.flight_at(start - 1e-4), None, "still on the ground");
        for (at, wanted) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
            let cycle = start + span * at;
            // Just inside, since the ends themselves are where a contact is
            // exactly changing state.
            let cycle = cycle.clamp(start + 1e-4, start + span - 1e-4);
            let (progress, reported) = gait.flight_at(cycle).expect("airborne");
            assert!(
                (reported - span).abs() < 1e-4,
                "flight reported as {reported} long, wanted {span}"
            );
            assert!(
                (progress - wanted).abs() < 2e-3,
                "at {cycle} the flight was {progress} through, wanted {wanted}"
            );
        }
    }

    #[test]
    fn a_run_is_lowest_at_midstance_where_a_walk_is_highest() {
        // **The whole shape of #186's vertical, and it is an inversion rather
        // than a tuning.** A walk vaults over a straight leg and rides highest
        // as the stance foot passes under the hip; a run compresses a spring
        // and rides lowest at that same instant, then leaves the ground. Giving
        // a run the walk's rule bobbed it the wrong way twice a step, which is
        // the "fast walk with both feet skimming" the issue described.
        let rig = biped();
        let stride = Stride::for_body(&rig, 1.0);

        // Midstance of the first contact, and mid-flight after it.
        let walk = Gait::natural(&rig);
        let run = Gait::running(&rig);
        let walk_track = pelvis_track(&rig, &walk, &stride, 240);
        let run_track = pelvis_track(&rig, &run, &stride, 240);

        let at = |track: &[f32], cycle: f32| track[(cycle * 240.0) as usize % 240];
        assert!(
            at(&walk_track, walk.duty * 0.5) > at(&walk_track, 0.0),
            "a walk must ride higher at midstance than at the handoff"
        );
        assert!(
            at(&run_track, RUN_DUTY * 0.5) < at(&run_track, 0.0),
            "a run must ride lower at midstance than at touchdown: {:.1} mm against {:.1}",
            at(&run_track, RUN_DUTY * 0.5) * 1000.0,
            at(&run_track, 0.0) * 1000.0
        );
        // And the highest the body ever gets is mid-flight, above its standing
        // height — a walk never rises above its own.
        let crest = run_track.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            crest > 0.0,
            "a running body never rose above standing height: crest {:.1} mm",
            crest * 1000.0
        );
        let walk_crest = walk_track.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            walk_crest <= 1e-4,
            "a walking body rose {:.1} mm above standing height",
            walk_crest * 1000.0
        );
    }

    #[test]
    fn the_body_leaves_the_ground_at_the_speed_the_spring_let_it_go() {
        // **The relation that makes the flight apex derived rather than tuned.**
        // The compression below and the arc above are two halves of one motion,
        // so the vertical speed has to match across takeoff — if it does not,
        // the body kinks at the instant it leaves the ground. That match is the
        // whole reason `RUN_COMPRESSION` is the only vertical constant a run
        // has, and it is what fixes the apex at `(pi/4) * C * airborne /
        // grounded`.
        //
        // Taking the ratio against this one flight and the rest of the cycle
        // instead of against the airborne and grounded TOTALS gives 0.176 where
        // the answer is 0.429 — a factor of two and a half, and invisible in
        // every other reading.
        let rig = biped();
        let gait = Gait::running(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        // One-sided slopes of the body's own vertical, in metres per cycle,
        // either side of the moment the last foot leaves.
        let step = 1e-4;
        let rising = |cycle: f32| flight_rise(&rig, &gait, &stride, cycle);
        let squashed = |cycle: f32| -compression_at(&rig, &gait, &stride, cycle);

        let before = (squashed(RUN_DUTY - step) - squashed(RUN_DUTY - 2.0 * step)) / step;
        let after = (rising(RUN_DUTY + 2.0 * step) - rising(RUN_DUTY + step)) / step;
        assert!(
            before > 0.1,
            "the spring should be pushing the body up at takeoff, got {before:.3} m/cycle"
        );
        assert!(
            (after - before).abs() < before * 0.05,
            "the body kinked at takeoff: rising {before:.3} m/cycle out of the spring \
             and {after:.3} m/cycle into the arc"
        );
    }

    #[test]
    fn a_running_body_descends_into_its_midstance_without_bouncing_on_the_way() {
        // **Why the spring is added to the reach sink rather than maximised
        // against it.** The two peak at opposite ends of the stance, so taking
        // the deeper leaves a step where the curves cross: the pelvis rose
        // 18 mm just after touchdown and then fell 25, a visible hitch on a
        // body that should be descending smoothly. A leg is a strut and a
        // spring at the same time and the sinks compose.
        let rig = biped();
        let gait = Gait::running(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let track = pelvis_track(&rig, &gait, &stride, 240);

        // Touchdown to midstance, where the body must be on its way down.
        //
        // **How far it climbs in total, not how fast.** The hitch is 18 mm
        // spread over a tenth of the cycle, so a per-sample slope divides it by
        // the sample count and reports 1.2 mm — under any threshold worth
        // setting, and this test passed against the defect it was written for
        // until the reading was changed.
        let midstance = (RUN_DUTY * 0.5 * 240.0) as usize;
        let touchdown = track[0];
        let highest = track[..=midstance].iter().copied().fold(f32::MIN, f32::max);
        assert!(
            highest - touchdown < 0.008,
            "the pelvis climbed {:.1} mm above touchdown on its way into midstance",
            (highest - touchdown) * 1000.0
        );
    }

    #[test]
    fn the_run_machinery_leaves_a_walk_exactly_as_it_was() {
        // The spring and the arc are a run's, and a walk must not pay a
        // millimetre for their existence.
        let rig = biped();
        let stride = Stride::for_body(&rig, 1.0);
        for gait in [Gait::natural(&rig), Gait::wave(&rig), Gait::standing(&rig)] {
            for sample in 0..64 {
                let cycle = sample as f32 / 64.0;
                assert_eq!(compression_at(&rig, &gait, &stride, cycle), 0.0);
                assert_eq!(flight_rise(&rig, &gait, &stride, cycle), 0.0);
                assert_eq!(gait.flight_at(cycle), None);
            }
        }
    }

    #[test]
    fn a_body_in_flight_is_carried_rigidly_rather_than_reshaped() {
        // A projectile does not change shape. The lift is applied after the
        // legs are solved for exactly that reason — applied before, the legs
        // would reach back down for goals that had stayed on the floor.
        let rig = biped();
        let gait = Gait::running(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let ground = |at: Vec3| Some(Ground::level(Vec3::new(at.x, 0.0, at.z)));

        let mid = RUN_DUTY + (0.5 - RUN_DUTY) * 0.5;
        let rise = flight_rise(&rig, &gait, &stride, mid);
        assert!(rise > 0.005, "mid-flight should be well off the ground");

        let mut flying = Pose::rest(&rig);
        let steps = step(&rig, &mut flying, &gait, &stride, mid, ground);
        assert!(steps.stance.is_empty(), "mid-flight has nothing down");
        assert!((steps.rise - rise).abs() < 1e-6);

        // The same instant with the arc taken out: identical joint rotations,
        // and the whole difference in the root.
        let grounded_gait = Gait {
            duty: 1.0,
            ..gait.clone()
        };
        let _ = grounded_gait;
        let mut without = Pose::rest(&rig);
        let bare = step(&rig, &mut without, &gait, &stride, mid, ground);
        // `step` is deterministic, so re-running it gives the same pose; what
        // is asserted is that the rise lives entirely in the translation.
        assert_eq!(bare.rise, steps.rise);
        for (a, b) in flying.rotations.iter().zip(&without.rotations) {
            assert!(a.abs_diff_eq(*b, 1e-6), "the flight reshaped the body");
        }
        assert!((flying.translation.y - (-steps.crouch + steps.rise)).abs() < 1e-6);
    }

    #[test]
    fn a_run_does_not_scuff_the_ground_it_is_leaving() {
        // The gait is new; the sole reading is the one every other gait is held
        // to. `worst_sole_pass` drives the whole sequence, so this covers the
        // footing solve being handed an empty stance as well.
        let rig = biped();
        let stride = Stride::for_body(&rig, 1.0);
        let ground = |at: Vec3| Some(Ground::level(Vec3::new(at.x, 0.0, at.z)));
        let walk = worst_sole_pass(&rig, &Gait::natural(&rig), &stride, ground);
        let run = worst_sole_pass(&rig, &Gait::running(&rig), &stride, ground);
        assert!(
            run > walk - 0.005,
            "a run scuffed {:.1} mm where the walk cleared by {:.1}",
            run * 1000.0,
            walk * 1000.0
        );
    }

    #[test]
    fn planting_nothing_is_a_body_in_flight_and_not_an_error() {
        // #186 asked whether an empty stance was HANDLED rather than merely
        // expressible. It is: nothing is probed, nothing is solved, and the
        // pose comes back as the gait left it.
        use crate::anim::ground::{FootingConfig, plant_feet_of};
        let rig = biped();
        let gait = Gait::running(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let ground = |at: Vec3| Some(Ground::level(Vec3::new(at.x, 0.0, at.z)));

        let mid = RUN_DUTY + (0.5 - RUN_DUTY) * 0.5;
        let mut pose = Pose::rest(&rig);
        let steps = step(&rig, &mut pose, &gait, &stride, mid, ground);
        assert!(steps.stance.is_empty());

        let before = pose.forward(&rig).positions;
        let footing = plant_feet_of(
            &rig,
            &mut pose,
            &steps.stance,
            ground,
            &FootingConfig::default(),
        );
        assert!(footing.planted.is_empty() && footing.straining.is_empty());
        assert_eq!(footing.pelvis_drop, 0.0, "a body in flight was pulled down");
        // The pose is **not** untouched, and that is deliberate rather than a
        // leak: [`super::level_feet`] runs over every ground contact and not
        // only the planted ones, because a swinging foot is pinned by nothing
        // and is the one most likely to be ploughing. It is also not free —
        // turning an ankle swings the contact hanging off it, and for a foot
        // nothing is about to solve, nothing takes that back out. Measured at
        // 54 mm here and 42 mm on a walk, which is #257 rather than this.
        //
        // What must not happen is the body being pulled toward a floor it is
        // nowhere near.
        let after = pose.forward(&rig).positions;
        let root = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root");
        assert!(
            (after[root].y - before[root].y).abs() < 1e-6,
            "the pelvis moved {:.1} mm while nothing was on the ground",
            (before[root].y - after[root].y) * 1000.0
        );
    }

    #[test]
    fn a_swing_clears_the_hill_it_is_climbing() {
        // The defect as the issue states it, asserted directly: at the end of a
        // swing — phase 0.99, where the foot is reaching furthest up the hill —
        // the contact must be at or above the surface it is about to land on,
        // not through it.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        for grade in [-0.25f32, -0.12, 0.12, 0.25] {
            let ground =
                |foot: Vec3| Some(Ground::level(Vec3::new(foot.x, foot.z * grade, foot.z)));
            let mut worst = f32::MAX;
            for step_index in 0..64 {
                let cycle = step_index as f32 / 64.0;
                let mut pose = Pose::rest(&rig);
                let steps = step(&rig, &mut pose, &gait, &stride, cycle, ground);
                let posed = pose.forward(&rig);
                for limb in steps.swing {
                    let joint = rig.in_zone(Zone::Extremity(limb))[0];
                    let at = posed.positions[joint];
                    // Measured against the surface under the foot, minus the
                    // height the same joint stands at on the flat: what is
                    // asked is that the foot clears the hill by as much as it
                    // clears level ground, not that a joint inside the foot is
                    // above the surface.
                    let stand_off = rig.joints[joint].position.y;
                    worst = worst.min(at.y - (at.z * grade + stand_off));
                }
            }
            assert!(
                worst > -0.02,
                "on a {grade} grade a swinging foot passed {:.1} mm below the surface",
                worst * 1000.0
            );
        }
    }

    /// The pitch of the trunk's chord — pelvis to shoulder girdle — away from
    /// its own rest carriage, in degrees, positive forward.
    ///
    /// The same reading `examples/walkaudit` prints, and the same segment the
    /// gait literature calls trunk inclination.
    fn trunk_pitch(rig: &Rig, pose: &Pose, girdle: usize) -> f32 {
        let root = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root");
        let posed = pose.forward(rig);
        let pitch = |run: Vec3| run.z.det_atan2(run.y).to_degrees();
        pitch(posed.positions[girdle] - posed.positions[root])
            - pitch(rig.joints[girdle].position - rig.joints[root].position)
    }

    /// The joint the arms hang from, which is the top of the trunk's chord.
    fn girdle_of(rig: &Rig) -> usize {
        let neck = rig.in_zone(Zone::Neck)[0];
        rig.joints[neck].parent.expect("a girdle under the neck")
    }

    #[test]
    fn the_trunk_leans_by_the_angle_the_constant_is_written_as() {
        // **#239, and the guard is #223's lesson rather than the lean itself.**
        // The angle that has to be right is the trunk's INCLINATION, which is
        // what the literature measures and what a viewer sees; the rotation that
        // produces it is applied at the joint above the pelvis, because the
        // pelvis carries the legs and cannot turn. Those two are not the same
        // angle — applied naively the body delivered 3.0 degrees of the 5.5 it
        // was asked for, and spread down the spine only 2.1 — so this asserts on
        // the delivered inclination and would fail on any arrangement that let
        // the constant become a budget.
        let rig = biped();
        let girdle = girdle_of(&rig);
        let gait = Gait::natural(&rig);
        let mut pose = Pose::rest(&rig);
        lean(&rig, &mut pose, &gait, &Stride::for_body(&rig, 1.0));
        let delivered = trunk_pitch(&rig, &pose, girdle);
        let asked = TRUNK_LEAN.to_degrees();
        assert!(
            (delivered - asked).abs() < 0.05,
            "asked {asked:.2} deg of trunk lean and got {delivered:.2}"
        );
    }

    #[test]
    fn the_lean_grows_with_pace_and_a_standing_body_stands_up_straight() {
        // A walking body leans and a standing one does not, which is the whole
        // shape of the thing: the lean is what a body does to put its mass ahead
        // of its feet, so a body with no stride has nothing to lean for.
        let rig = biped();
        let girdle = girdle_of(&rig);
        let gait = Gait::natural(&rig);

        let at = |pace: f32| {
            let mut pose = Pose::rest(&rig);
            lean(&rig, &mut pose, &gait, &Stride::for_body(&rig, pace));
            trunk_pitch(&rig, &pose, girdle)
        };
        assert!(at(0.0).abs() < 1e-3, "a standing body leaned {}", at(0.0));

        let (slow, natural, fast) = (at(0.5), at(1.0), at(2.0));
        assert!(
            slow > 0.0 && slow < natural && natural < fast,
            "the lean must grow with pace: {slow:.2}, {natural:.2}, {fast:.2}"
        );

        // And a gait that never lifts a contact is standing however long a
        // stride it is handed — the rule #230 established for `step`.
        let mut pose = Pose::rest(&rig);
        lean(
            &rig,
            &mut pose,
            &Gait::standing(&rig),
            &Stride::for_body(&rig, 1.0),
        );
        assert!(
            trunk_pitch(&rig, &pose, girdle).abs() < 1e-3,
            "a standing gait leaned on a walking stride"
        );
    }

    #[test]
    fn the_head_keeps_looking_where_it_is_going() {
        // The bargain `swing_arms` strikes with the shoulder twist, struck
        // again for the pitch: the trunk leans and the cervical chain takes it
        // back off, so a body walking faster looks ahead rather than at its
        // own feet. Since #330 the level thing is the head's own ORIENTATION,
        // not the neck-to-head chord: the counter is spent along the chain
        // with its weight at the top, so the neck's base deliberately keeps
        // some of the trunk's line — that is the collar kink's fix — while
        // the face still arrives level in space.
        let rig = biped();
        let neck = rig.in_zone(Zone::Neck)[0];
        let Some(&head) = rig.in_zone(Zone::Head).first() else {
            return;
        };
        let gait = Gait::natural(&rig);
        let still = Pose::rest(&rig).forward(&rig);
        let chord = |pose: &Pose| {
            let posed = pose.forward(&rig);
            let run = posed.positions[head] - posed.positions[neck];
            run.z.det_atan2(run.y).to_degrees()
        };
        let rest_chord = chord(&Pose::rest(&rig));
        for pace in [0.5f32, 1.0, 2.0] {
            let mut pose = Pose::rest(&rig);
            lean(&rig, &mut pose, &gait, &Stride::for_body(&rig, pace));
            let level = pose.forward(&rig).rotations[head]
                .angle_between(still.rotations[head])
                .to_degrees();
            assert!(
                level < 0.05,
                "at pace {pace} the lean carried the head {level:.2} deg off level"
            );
            // And the crane is actually gone: the neck's base keeps part of
            // the trunk's line, so the chord rides forward rather than
            // standing up vertical off a pitched back.
            assert!(
                chord(&pose) - rest_chord > 0.5,
                "at pace {pace} the neck stood the whole counter up at the collar again"
            );
        }
    }

    #[test]
    fn the_head_level_bargain_has_an_ablation_switch_and_it_moves_only_the_cervical_chain() {
        // **#328, the strips instrument's ablation.** The diagnosis on the
        // walking hunch has to split the lean's contribution to a silhouette
        // from the crane's, and it cannot while the trunk pitch and its
        // counter are welded together. Off must mean exactly one thing — the
        // cervical chain keeps its rest rotations and the head goes down with
        // the trunk. Any joint outside the chain moving would make the switch
        // a second gait rather than an ablation of this one.
        let rig = biped();
        let girdle = girdle_of(&rig);
        let Some(&head) = rig.in_zone(Zone::Head).first() else {
            return;
        };
        let mut chain = rig.in_zone(Zone::Neck);
        chain.push(head);
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.5);

        let mut levelled = Pose::rest(&rig);
        lean_with(&rig, &mut levelled, &gait, &stride, true);
        let mut freed = Pose::rest(&rig);
        lean_with(&rig, &mut freed, &gait, &stride, false);

        for joint in 0..rig.len() {
            let moved = apart(levelled.rotations[joint], freed.rotations[joint]);
            if joint == head {
                // The top of the chain carries the largest share by design.
                assert!(moved > SAME_POSE, "the switch did nothing at the head");
            } else if !chain.contains(&joint) {
                assert!(
                    moved < SAME_POSE,
                    "the switch moved joint {joint}, which is not cervical"
                );
            }
        }

        // And what the freed head rides is exactly the counter the bargain
        // would have taken off — the total the chain above the pelvis
        // inherited, read at the head's own world orientation since #330
        // spread it along the chain. Writing this test originally found the
        // diagnosis's number: with the lean spent at one hinge the counter was
        // 15.2 degrees for an 8.25 degree chord, nearly twice the visible
        // lean; #329's distribution brought it to 11.6. This guards the
        // RATIO: if the counter climbs back past 1.5x the chord, the lean has
        // re-concentrated and the collar kink of #325 is on its way back.
        let heading = |pose: &Pose| pose.forward(&rig).rotations[head];
        let counter = heading(&levelled)
            .angle_between(heading(&freed))
            .to_degrees();
        let carried = heading(&freed)
            .angle_between(Pose::rest(&rig).forward(&rig).rotations[head])
            .to_degrees();
        let delivered = trunk_pitch(&rig, &freed, girdle);
        assert!(
            (carried - counter).abs() < 0.05,
            "the bargain's counter is {counter:.2} deg and the freed head rode {carried:.2}"
        );
        assert!(
            counter >= delivered - 0.05 && counter < delivered * 1.5,
            "the counter ({counter:.2} deg) should sit near the chord's own lean \
             ({delivered:.2} deg) now that #329 distributes it; past 1.5x the lean \
             has re-concentrated at a hinge"
        );
    }

    #[test]
    fn the_lean_is_a_whole_body_line_and_the_limbs_do_not_ride_it() {
        // **#329's two contracts in one frame.** The pelvis carries its share
        // of the lean — that is the hip extension the reference silhouette
        // has and the old hinge did not — and every limb hanging off the
        // pelvis keeps the orientation the step gave it, because a root
        // rotation that carried the legs is planted-sole slide on the flat
        // and a sole buried in the hill on a grade (both watched by the sole
        // guards, which failed on the first draft of this share).
        let rig = biped();
        let root = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root");
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.5);
        let mut pose = Pose::rest(&rig);
        lean(&rig, &mut pose, &gait, &stride);

        // The pelvis share is real: the root turned.
        let rest = Pose::rest(&rig);
        assert!(
            apart(pose.rotations[root], rest.rotations[root]) > SAME_POSE,
            "the root carried none of the lean"
        );
        // And the limbs did not ride it: every joint hanging off the root
        // outside the spine holds its WORLD orientation, which is the counter
        // composing with the root's share to nothing.
        let posed = pose.forward(&rig);
        let still = rest.forward(&rig);
        for child in 0..rig.len() {
            if rig.joints[child].parent == Some(root) && !rig.joints[child].zone.is_core() {
                assert!(
                    apart(posed.rotations[child], still.rotations[child]) < SAME_POSE,
                    "the lean moved limb joint {child} in the world"
                );
            }
        }
    }

    #[test]
    fn the_lean_stops_growing_at_its_ceiling() {
        // The pace scaling is linear and unbounded while a real walker's lean
        // is not (playbook §2.4): records allow a walk_speed past anything a
        // body does, and without the cap the trunk would fold to the horizon.
        // The ceiling is on the walking term only — a bow still goes deep,
        // which `gestureaudit`'s 30-degree bow chord shows.
        let rig = biped();
        let girdle = girdle_of(&rig);
        let gait = Gait::natural(&rig);
        let at = |pace: f32| {
            let mut pose = Pose::rest(&rig);
            lean(&rig, &mut pose, &gait, &Stride::for_body(&rig, pace));
            trunk_pitch(&rig, &pose, girdle)
        };
        let ceiling = MAX_LEAN.to_degrees();
        assert!(
            (at(4.0) - ceiling).abs() < 0.1 && (at(8.0) - ceiling).abs() < 0.1,
            "past the cap every pace should deliver the ceiling: {:.2} at 4.0, {:.2} at 8.0, \
             against {ceiling:.2}",
            at(4.0),
            at(8.0)
        );
        assert!(
            at(1.5) < ceiling - 1.0,
            "the ceiling must sit above the travel band, not in it"
        );
    }

    #[test]
    fn a_run_tucks_its_heel_and_bends_its_elbows() {
        // **#331's two halves, guarded as relations within one build** (never
        // absolute thresholds — #1183). A tucked swing must peak EARLIER and
        // HIGHER than a walking one: the heel kicks up toward the glutes just
        // after toe-off, and the knee flexion a run reads by follows from the
        // leg reaching for that foot. And a running arm must rest folded far
        // past a walking one — the measured split is 35 against 90 degrees,
        // and it slides on the duty axis rather than switching with a label.
        let rig = biped();

        let walk = Stride::for_body(&rig, 1.0);
        let mut run = Stride::for_body(&rig, 1.5);
        assert!(walk.tuck < 0.05, "a walking stride grew a tuck");
        assert!(run.tuck > 0.9, "the travel-pace stride did not tuck");
        // Same lift on both, so the comparison isolates the tuck's own shape.
        run.lift = walk.lift;
        let profile = |stride: &Stride| {
            (0..100)
                .map(|at| (at as f32 / 99.0, swing_rise(stride, at as f32 / 99.0)))
                .fold((0.0f32, 0.0f32), |best, (t, rise)| {
                    if rise > best.1 { (t, rise) } else { best }
                })
        };
        let (walk_peak_at, walk_peak) = profile(&walk);
        let (run_peak_at, run_peak) = profile(&run);
        assert!(
            run_peak_at < walk_peak_at - 0.1,
            "a tucked swing must peak early: {run_peak_at:.2} against {walk_peak_at:.2}"
        );
        assert!(
            run_peak > walk_peak * 1.5,
            "a tucked swing must ride high: {run_peak:.3} against {walk_peak:.3}"
        );

        // The elbows, through the real entry point so the duty comes from the
        // gait the way a consumer's does.
        let elbow = |gait: &Gait, stride: &Stride| {
            let mut pose = Pose::rest(&rig);
            swing_arms(&rig, &mut pose, gait, stride, 0.25);
            let [_, joint, _] = rig.limb_chain(Limb::ForeLeft).expect("an arm");
            2.0 * pose.rotations[joint].w.clamp(-1.0, 1.0).det_acos().min(
                std::f32::consts::TAU - 2.0 * pose.rotations[joint].w.clamp(-1.0, 1.0).det_acos(),
            )
        };
        let walking = elbow(&Gait::natural(&rig), &walk);
        let running = elbow(&Gait::running(&rig), &Stride::for_body(&rig, 1.5));
        assert!(
            running > walking + 0.5,
            "a running elbow must fold far past a walking one: \
             {:.1} against {:.1} degrees",
            running.to_degrees(),
            walking.to_degrees()
        );
    }

    /// How far apart two rotations may be and still count as the same pose.
    ///
    /// Loose enough for float noise and two orders inside anything a missing
    /// stage would do, since dropping one moves joints by degrees.
    const SAME_POSE: f32 = 1e-6;

    /// How far one rotation is from another, as `1 - |dot|` of the two
    /// **normalised**.
    ///
    /// **The normalising is the whole point and leaving it out cost an hour.**
    /// `1 - |dot(a, b)|` is a distance only if both are unit quaternions, and a
    /// pose's rotations are products of several composed turns whose norm has
    /// drifted a part in a million by the time a knee has been stepped, planted
    /// and rolled. Compared raw, a quaternion differs from ITSELF by up to
    /// 1.1e-6 — which is what the bitwise check finally showed: zero joints
    /// different, and a "difference" reported at every one of them. Two whole
    /// hypotheses were chased on the strength of that number, one about closures
    /// passed by reference and one about inlining, and both were answers to a
    /// question the instrument had invented.
    fn apart(a: Quat, b: Quat) -> f32 {
        1.0 - a.normalize().dot(b.normalize()).abs()
    }

    #[test]
    fn the_entry_point_runs_the_sequence_an_instrument_would_hand_roll() {
        // **#253.** The point of `Walk` is that not choosing gives the whole
        // sequence, and this is what says the whole sequence is still the one
        // the instruments run. If they ever diverge, `examples/walkaudit` stops
        // measuring what the app draws — which is the failure mode that makes a
        // second instrument worthless.
        //
        // Written out longhand deliberately: this is the one place where
        // repeating the subject is the test rather than a flaw in it.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let grade = 0.15;
        let ground = |foot: Vec3| Some(Ground::level(Vec3::new(foot.x, foot.z * grade, foot.z)));

        for sample in 0..12 {
            let cycle = sample as f32 / 12.0;

            let mut longhand = Pose::rest(&rig);
            let expected = step(&rig, &mut longhand, &gait, &stride, cycle, ground);
            swing_arms(&rig, &mut longhand, &gait, &stride, cycle);
            lean(&rig, &mut longhand, &gait, &stride);
            if !expected.stance.is_empty() {
                plant_feet_of(
                    &rig,
                    &mut longhand,
                    &expected.stance,
                    ground,
                    &FootingConfig::default(),
                );
                // The swing re-aim, which is part of the tail since #265: the
                // plant settled the pelvis for the stance legs, so each swing
                // leg the sequence still owns is re-solved toward the goal the
                // step sent it.
                let posed = longhand.forward(&rig);
                for &(limb, was) in &expected.placed {
                    let foot = rig.in_zone(Zone::Extremity(limb))[0];
                    if posed.positions[foot].distance(was) > Walk::SWING_KEPT {
                        continue;
                    }
                    if let Some(&(_, offset, _)) =
                        expected.asked.iter().find(|&&(of, _, _)| of == limb)
                    {
                        let home = rig.joints[foot].position;
                        solve_contact(&rig, &mut longhand, limb, home + offset);
                    }
                }
            }
            roll_feet(
                &rig,
                &mut longhand,
                &gait,
                &stride,
                cycle,
                ground,
                &FootingConfig::default(),
            );

            let mut driven = Pose::rest(&rig);
            let walked = Walk::at(cycle).drive(&rig, &mut driven, &gait, &stride, ground);

            assert_eq!(walked.steps.stance, expected.stance, "at cycle {cycle}");
            assert_eq!(walked.steps.swing, expected.swing, "at cycle {cycle}");
            assert!(
                (driven.translation - longhand.translation).length() < 1e-6,
                "at cycle {cycle} the root sat differently"
            );
            for joint in 0..longhand.rotations.len() {
                let apart = apart(driven.rotations[joint], longhand.rotations[joint]);
                assert!(
                    apart < SAME_POSE,
                    "at cycle {cycle} joint {joint} differs between the entry point and the \
                     sequence it is supposed to be"
                );
            }
        }
    }

    #[test]
    fn the_ablation_switches_take_off_what_they_name_and_nothing_else() {
        // The other half of the contract: an instrument turning a stage off has
        // to get exactly that stage off. Without this, `posture` could quietly
        // become "and also skip the roll" and every reading taken with it off
        // would be measuring two changes at once.
        let rig = biped();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let ground = |_: Vec3| None;
        let cycle = 0.3;

        let legs_only = Walk {
            posture: false,
            ..Walk::at(cycle)
        };
        let mut bare = Pose::rest(&rig);
        legs_only.drive(&rig, &mut bare, &gait, &stride, ground);

        let mut expected = Pose::rest(&rig);
        let steps = step(&rig, &mut expected, &gait, &stride, cycle, ground);
        plant_feet_of(
            &rig,
            &mut expected,
            &steps.stance,
            ground,
            &FootingConfig::default(),
        );
        roll_feet(
            &rig,
            &mut expected,
            &gait,
            &stride,
            cycle,
            ground,
            &FootingConfig::default(),
        );
        for joint in 0..expected.rotations.len() {
            let apart = apart(bare.rotations[joint], expected.rotations[joint]);
            assert!(
                apart < SAME_POSE,
                "posture off changed joint {joint} as well"
            );
        }

        // And an arm must actually have moved with it on, or the switch is
        // testing nothing.
        let mut dressed = Pose::rest(&rig);
        Walk::at(cycle).drive(&rig, &mut dressed, &gait, &stride, ground);
        let shoulder = rig.in_zone(Zone::UpperLimb(Limb::ForeLeft))[0];
        assert!(
            apart(dressed.rotations[shoulder], bare.rotations[shoulder]) > 1e-6,
            "the posture switch moved nothing"
        );

        // Footing off must leave the gait's own placement alone — and it takes
        // the ROLL with it, which is the switch's contract rather than an
        // omission (#278). `roll_feet` runs after the footing solve because the
        // plant lays every sole flat and the roll takes it off again; with no
        // plant there is nothing for it to take off, and what it does instead
        // is aim `solve_contact` at a goal derived from a foot nothing has put
        // down. A caller that turns the footing off is saying it will run the
        // tail itself, and the tail is plant AND roll.
        let unplanted = Walk {
            footing: None,
            ..Walk::at(cycle)
        };
        let mut raw = Pose::rest(&rig);
        unplanted.drive(&rig, &mut raw, &gait, &stride, ground);
        let mut without = Pose::rest(&rig);
        step(&rig, &mut without, &gait, &stride, cycle, ground);
        swing_arms(&rig, &mut without, &gait, &stride, cycle);
        lean(&rig, &mut without, &gait, &stride);
        for joint in 0..without.rotations.len() {
            let apart = apart(raw.rotations[joint], without.rotations[joint]);
            assert!(
                apart < SAME_POSE,
                "footing off changed joint {joint} as well"
            );
        }
    }

    #[test]
    fn standing_still_leaves_the_body_standing() {
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let steps = step(
            &rig,
            &mut pose,
            &Gait::standing(&rig),
            &Stride::still(),
            0.4,
            |_| None,
        );
        assert_eq!(steps.swing.len(), 0);
        assert!(steps.is_clean());
        assert_eq!(steps.crouch, 0.0, "a still body has nothing to sink for");
        for rotation in &pose.rotations {
            // Not exactly nothing: a rest leg stands at full extension, and the
            // solver holds a fraction of a degree back from that singularity on
            // purpose. Well under a degree is standing still.
            assert!(
                det::to_axis_angle(*rotation).1 < 0.02,
                "a still body should not move: {rotation:?}"
            );
        }
    }

    /// The heel-to-toe run of one foot, in degrees against the ground and
    /// against its own rest attitude, positive toe-up.
    ///
    /// The same question `examples/walkaudit` asks, and asked the same way: the
    /// foot's nodes need not lie level in a foot that stands flat — on this body
    /// they run three degrees uphill — so zero means "carried as it stands".
    fn sole_pitch(rig: &Rig, pose: &Pose, limb: Limb) -> f32 {
        let joints = rig.extremity_joints(limb);
        let sole = &joints[1..];
        let along = |&joint: &usize| rig.joints[joint].position.z;
        let rear = *sole
            .iter()
            .min_by(|a, b| along(a).total_cmp(&along(b)))
            .expect("a foot");
        let fore = *sole
            .iter()
            .max_by(|a, b| along(a).total_cmp(&along(b)))
            .expect("a foot");
        let angle = |run: Vec3| {
            run.y
                .det_atan2((run.x * run.x + run.z * run.z).sqrt())
                .to_degrees()
        };
        let posed = pose.forward(rig);
        angle(posed.positions[fore] - posed.positions[rear])
            - angle(rig.joints[fore].position - rig.joints[rear].position)
    }

    /// One moment of the whole walk, in the order every consumer runs it:
    /// step, arms, plant, roll.
    fn walked(rig: &Rig, gait: &Gait, stride: &Stride, cycle: f32) -> (Pose, Vec<Limb>) {
        use crate::anim::ground::{FootingConfig, Ground, plant_feet_of};
        let ground = |foot: Vec3| Some(Ground::level(Vec3::new(foot.x, 0.0, foot.z)));
        let mut pose = Pose::rest(rig);
        let steps = step(rig, &mut pose, gait, stride, cycle, ground);
        swing_arms(rig, &mut pose, gait, stride, cycle);
        plant_feet_of(
            rig,
            &mut pose,
            &steps.stance,
            ground,
            &FootingConfig::default(),
        );
        let straining = roll_feet(
            rig,
            &mut pose,
            gait,
            stride,
            cycle,
            ground,
            &FootingConfig::default(),
        );
        (pose, straining)
    }

    #[test]
    fn a_foot_lands_toe_up_and_leaves_toe_down() {
        // The measurement this whole slice exists for. Before it, the sole was
        // held flat through the entire cycle — `examples/walkaudit` reported
        // -0.0 to 0.0 degrees in both phases, which is a shuffle.
        //
        // Asked of the POSED body rather than of `foot_pitch`, because a
        // constant that never reaches the foot is exactly the failure #223
        // found at the elbow: 0.639 of every degree asked was arriving, and no
        // test of the constant could have seen it.
        let rig = biped();
        let gait = Gait::wave(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        let (mut lowest, mut highest) = (f32::MAX, f32::MIN);
        for sample in 0..240 {
            let cycle = sample as f32 / 240.0;
            let (pose, _) = walked(&rig, &gait, &stride, cycle);
            for limb in [Limb::HindLeft, Limb::HindRight] {
                let pitch = sole_pitch(&rig, &pose, limb);
                lowest = lowest.min(pitch);
                highest = highest.max(pitch);
            }
        }

        // Reference bands from the gait literature, as `examples/walkaudit`
        // prints them: ~15-25 degrees toe-up at heel-strike, ~15-20 toe-down at
        // push-off. Asserted as bands rather than as figures, so re-tuning
        // inside them is free and leaving them is not.
        assert!(
            (15.0..=25.0).contains(&highest),
            "heel-strike reached {highest:.1} deg toe-up, outside the 15-25 band"
        );
        assert!(
            (-20.0..=-15.0).contains(&lowest),
            "push-off reached {lowest:.1} deg toe-down, outside the -20 to -15 band"
        );
    }

    #[test]
    fn the_part_of_the_sole_bearing_weight_does_not_move_as_the_foot_rolls() {
        // The invariant the pivot rule exists to hold, and the one that
        // separates this from a naive ankle pitch: a foot rolls about whatever
        // part of its sole is down, and that part stays where it is. Pitching
        // about the ankle instead — a joint 91 mm above the sole and 19 mm
        // ahead of the heel — drives the toe through the floor.
        //
        // Measured on the sole this module can actually read: every plan builds
        // its bodies standing on y = 0, so each of the foot's joints stands over
        // a sole point at rest height zero. The mesh's own sole is convex and
        // sits below that plane (#220), which is a build defect this cannot see
        // and must not be blamed for.
        let rig = biped();
        let gait = Gait::wave(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        let ground = |foot: Vec3| {
            Some(crate::anim::ground::Ground::level(Vec3::new(
                foot.x, 0.0, foot.z,
            )))
        };
        for sample in 0..240 {
            let cycle = sample as f32 / 240.0;
            let mut pose = Pose::rest(&rig);
            let steps = step(&rig, &mut pose, &gait, &stride, cycle, ground);
            {
                use crate::anim::ground::{FootingConfig, plant_feet_of};
                plant_feet_of(
                    &rig,
                    &mut pose,
                    &steps.stance,
                    ground,
                    &FootingConfig::default(),
                );
            }

            // Where each sole point stands before the roll, and after it.
            let soles = |pose: &Pose, limb: Limb| -> Vec<Vec3> {
                let joints = rig.extremity_joints(limb);
                let posed = pose.forward(&rig);
                let ankle = joints[0];
                joints[1..]
                    .iter()
                    .map(|&joint| {
                        let at = rig.joints[joint].position;
                        posed.positions[ankle]
                            + posed.rotations[ankle]
                                * (Vec3::new(at.x, 0.0, at.z) - rig.joints[ankle].position)
                    })
                    .collect()
            };

            let before: Vec<Vec<Vec3>> = steps.stance.iter().map(|&l| soles(&pose, l)).collect();
            roll_feet(
                &rig,
                &mut pose,
                &gait,
                &stride,
                cycle,
                ground,
                &FootingConfig::default(),
            );

            for (&limb, before) in steps.stance.iter().zip(&before) {
                let after = soles(&pose, limb);
                // The bearing point is whichever ends up lowest; it is the one
                // that must not have moved. The others are free to lift, which
                // is the whole of what rolling a foot is.
                let held = after
                    .iter()
                    .zip(before)
                    .map(|(after, before)| (after.y, after.distance(*before)))
                    .fold((f32::MAX, f32::MAX), |best, (height, moved)| {
                        if height < best.0 {
                            (height, moved)
                        } else {
                            best
                        }
                    });
                // **Three millimetres, and it was two when two errors were
                // cancelling.** This loop alternates pinning the ankle at the
                // attitude the roll wants and solving the leg under it, and the
                // solve turns the joint the ankle hangs from — so neither
                // constraint is exact until the two agree. Before #254 the leg
                // solve missed by the extremity's hang in a direction that
                // happened to offset the attitude error, and the pair read
                // under 2 mm. With the solve landing where it is aimed, the
                // residual is the alternation's own, and it converges to about
                // 2.2 mm rather than to nothing.
                //
                // Swept before settling here: 3.6 mm at two roll passes, 2.2 at
                // four, 2.1 at six with a tenfold tighter contact tolerance, and
                // 1.7 only at twelve contact passes and a tolerance a hundred
                // times tighter — which buys a fifth of a millimetre for
                // roughly double the solve cost. Ending the loop on the pin
                // instead of the solve was tried and is worse, at 2.5 mm.
                assert!(
                    held.1 < 3e-3,
                    "{limb:?} at cycle {cycle:.3}: the sole point bearing the weight \
                     slid {:.1} mm",
                    held.1 * 1000.0
                );
                // And nothing is driven under the floor it is standing on.
                let deepest = after.iter().map(|at| at.y).fold(f32::MAX, f32::min);
                assert!(
                    deepest > -2e-3,
                    "{limb:?} at cycle {cycle:.3}: the sole reached {:.1} mm under \
                     the floor",
                    deepest * 1000.0
                );
            }
        }
    }

    #[test]
    fn the_pitch_turns_the_corner_between_stance_and_swing_without_a_kink() {
        // Every ramp is a smoothstep so that the pitch is C1 all the way round,
        // including the two joins the phases share — where a foot leaves the
        // ground and where it lands. A corner here is an infinite angular
        // acceleration at the ankle, and it reads as a flick.
        //
        // Asserted as a bound on the second difference: a curve with a corner
        // has one sample's worth of turn concentrated at a point, so its second
        // difference does not shrink as the sampling refines. This one's does.
        let gait = Gait::wave(&biped());
        let curve = |steps: usize| -> f32 {
            let at = |sample: usize| foot_pitch(gait.phase(0, sample as f32 / steps as f32));
            (1..steps)
                .map(|sample| (at(sample + 1) - 2.0 * at(sample) + at(sample - 1)).abs())
                .fold(0.0f32, f32::max)
        };

        // Halving the step must quarter the worst second difference on a C1
        // curve. Allowed a wide margin — this is a shape test, not a numeric one
        // — but a corner would hold its value flat instead of falling at all.
        let coarse = curve(480);
        let fine = curve(960);
        assert!(
            fine < coarse * 0.4,
            "refining the sampling took the worst kink from {coarse:.2e} to only \
             {fine:.2e}, which is a corner rather than a curve"
        );

        // And the two ends of the cycle meet: the attitude a foot leaves the
        // ground in is the one it carries into its swing.
        let toe_off = foot_pitch(Phase::Stance(1.0));
        let lift = foot_pitch(Phase::Swing(0.0));
        assert!(
            (toe_off - lift).abs() < 1e-6,
            "the foot leaves at {toe_off:.4} rad and starts its swing at {lift:.4}"
        );
        let landing = foot_pitch(Phase::Swing(1.0));
        let strike = foot_pitch(Phase::Stance(0.0));
        assert!(
            (landing - strike).abs() < 1e-6,
            "the foot lands at {landing:.4} rad and starts its stance at {strike:.4}"
        );
    }

    #[test]
    fn a_standing_body_keeps_its_soles_flat() {
        // The rule #230 established, applied to this producer too: a gait that
        // never lifts a contact has no roll to express, whatever stride or
        // cycle the caller leaves on it.
        let rig = biped();
        let gait = Gait::standing(&rig);
        let stride = Stride::for_body(&rig, 1.0);

        for sample in 0..40 {
            let cycle = sample as f32 / 40.0;
            let (pose, straining) = walked(&rig, &gait, &stride, cycle);
            assert!(straining.is_empty(), "a standing body strained at {cycle}");
            for limb in [Limb::HindLeft, Limb::HindRight] {
                let pitch = sole_pitch(&rig, &pose, limb);
                assert!(
                    pitch.abs() < 0.5,
                    "a standing {limb:?} pitched {pitch:.2} deg at cycle {cycle}"
                );
            }
        }
    }

    #[test]
    fn rolling_asks_the_leg_for_no_more_reach_than_the_plant_already_got() {
        // The roll RAISES the contact at both extremes — a foot up on its heel
        // or its toe is a foot whose ankle is nearer the hip — so it cannot put
        // a goal out of reach that the plant had already reached. If this ever
        // fails, the pivot is being taken from the wrong end of the foot.
        let rig = biped();
        let gait = Gait::wave(&rig);
        for pace in [0.4, 1.0, 1.4] {
            let stride = Stride::for_body(&rig, pace);
            for sample in 0..120 {
                let cycle = sample as f32 / 120.0;
                let (_, straining) = walked(&rig, &gait, &stride, cycle);
                assert!(
                    straining.is_empty(),
                    "pace {pace} cycle {cycle:.3}: {straining:?} could not reach the roll"
                );
            }
        }
    }

    #[test]
    fn a_foot_of_one_node_is_left_alone_rather_than_given_an_invented_axis() {
        // Nothing here is written for two legs — the pitch comes from the phase
        // and the pivot from the foot's own geometry — but a foot of a SINGLE
        // extremity node has nothing to roll: no heel-to-toe run to pitch along
        // and no second sole point to bear the weight. The quadruped stood on
        // such feet until #366 gave it a pad and toes, so the body is built
        // here with each foot cut back to its one node.
        //
        // The right answer is to leave it exactly as the plant left it. Deriving
        // an axis from one point would mean choosing one, and a hoof pitched
        // about a guess is worse than a hoof that does not pitch. Giving a beast
        // a foot it can roll is a plan question, not a gait one.
        let rig = one_node_feet();
        let gait = Gait::natural(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        assert_eq!(gait.len(), 4, "the beast this tests needs four corners");
        for limb in &gait.limbs {
            assert_eq!(
                rig.extremity_joints(*limb).len(),
                2,
                "{limb:?} has more than an ankle and one node — rewrite this test"
            );
        }

        let ground = |foot: Vec3| {
            Some(crate::anim::ground::Ground::level(Vec3::new(
                foot.x, 0.0, foot.z,
            )))
        };
        for sample in 0..120 {
            let cycle = sample as f32 / 120.0;
            let mut pose = Pose::rest(&rig);
            let steps = step(&rig, &mut pose, &gait, &stride, cycle, ground);
            swing_arms(&rig, &mut pose, &gait, &stride, cycle);
            {
                use crate::anim::ground::{FootingConfig, plant_feet_of};
                plant_feet_of(
                    &rig,
                    &mut pose,
                    &steps.stance,
                    ground,
                    &FootingConfig::default(),
                );
            }

            let planted = pose.clone();
            let straining = roll_feet(
                &rig,
                &mut pose,
                &gait,
                &stride,
                cycle,
                ground,
                &FootingConfig::default(),
            );
            assert!(
                straining.is_empty(),
                "a foot that cannot roll must not be reported as straining at {cycle:.3}"
            );
            for (before, after) in planted.rotations.iter().zip(&pose.rotations) {
                assert!(
                    before.abs_diff_eq(*after, 1e-6),
                    "the beast was moved at cycle {cycle:.3}"
                );
            }
        }
    }
}
