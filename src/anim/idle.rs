//! Standing still, which is not the same as not moving.
//!
//! An avatar is idle for most of the time it exists, so this is the state a
//! viewer sees longest — and it is the one place a procedural layer beats an
//! imported clip outright rather than merely matching it. **A clip is a loop,
//! and a loop repeats.** However good the performance, an eight-second idle
//! comes round every eight seconds, and once a viewer has noticed that they
//! cannot stop noticing it. Nothing here loops: the sway is noise over time and
//! the shifts and fidgets are drawn from a schedule, so the body never comes
//! back to a pose it held. `examples/idleaudit` measures exactly that, against
//! the shipped `Idle_A` as the thing to beat.
//!
//! # The layers, and what each of them is derived from
//!
//! * **Breath**, at a rate that is the body's own. A breath is a mechanical
//!   oscillation and this crate times mechanical oscillations the way it times
//!   everything else — against `sqrt(L/g)`, the pendulum scaling the Froude
//!   number encodes — so one dimensionless number sets the rate for a child and
//!   an adult alike. See [`BREATH_PERIODS`], which is checked against a
//!   toddler's resting rate as well as an adult's.
//! * **Sway**, as the inverted pendulum quiet standing actually is. The body
//!   tips about its feet at the frequency that pendulum has, `sqrt(g/h)` on its
//!   own centre of mass, so the sub-1 Hz band the posturography literature
//!   reports is a consequence rather than a filter setting. See [`Idle::sway_rate`].
//! * **Weight shift**, sized by the stance. A body settling onto one leg puts
//!   its mass over that foot, so how far the pelvis travels is half the stance
//!   width and not a number — and the sink that goes with it is whatever keeps
//!   the far leg in reach, which is the straight-leg slack the gait already
//!   knows about.
//! * **Fidgets**, as sparse scheduled events. A shoulder roll, and a glance —
//!   the glance through [`super::look_at`], which already spreads a turn down
//!   the chest, neck and head and already clamps it at a neck's limit.
//!
//! # Rotations, and one translation
//!
//! A [`Pose`] is a rotation per joint and a single root offset. There is no
//! per-joint translation and no scale, which rules out the obvious model of a
//! breath — **a body on this rig cannot lift its chest straight up.** What it
//! can do is extend the spine and raise the shoulders, which is most of what
//! the eye reads as breathing anyway, and that is what is here. It is worth
//! saying out loud because the first instrument written for this asked how far
//! the chest ROSE, and a rotation about a pivot below a joint can only lower
//! it: the reading came out negative and the breath looked inverted when it was
//! the ruler that was wrong.
//!
//! The sway is the one place the root offset earns its keep, and it is two
//! mechanisms rather than one. **Fore-and-aft** the body tips about the line
//! through its feet — a root rotation plus the translation that keeps that line
//! still — and the feet cannot move under it because they lie on the axis being
//! turned about. **Sideways** it does not tip at all: the feet are offset
//! ACROSS that axis, so a roll about it drives one sole into the floor and
//! lifts the other, which is exactly what the first version of this did and
//! exactly what `examples/idleaudit` caught, at 89 mm on a body that was
//! supposed to be standing still. Lateral sway in a standing body is a loading
//! strategy at the hips, so it is a translation and it shares the weight
//! shift's path and its footing solve.

use crate::det::{DetMath, Rot};
use glam::Vec3;
use noise::{NoiseFn, Simplex};
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;

use super::gaze::GazeConfig;
use super::ground::{FootingConfig, Ground, plant_feet_of, solve_contact};
use super::pose::Pose;
use super::speed::GRAVITY;
use super::stand::Stand;
use crate::plan::{Limb, Zone};
use crate::rig::{Build, Rig};

/// How many `sqrt(height/g)` a breath lasts.
///
/// **Dimensionless, so it is the same number for a child and an adult**, which
/// is the whole reason to express a rate this way rather than in breaths per
/// minute. A breath is a mechanical oscillation of the chest wall and every
/// other timing in this crate — the gait's cadence, the leap's spring, the
/// walk–run transition — is set against the same pendulum scaling.
///
/// **8.9, and it is anchored at both ends of the range rather than fitted at
/// one.** On a 1.75 m adult, `sqrt(1.75/9.81)` is 0.422 s, so this gives a
/// 3.75 s breath — 16 a minute, the middle of the 12–20 the literature reports
/// at rest. The check that matters is the other end: on a 1.0 m toddler the
/// same number gives 2.83 s, which is 21 a minute, and a small child at rest
/// really does breathe half again as fast as an adult. A rate in breaths per
/// minute would have had to be re-picked for every body; this one predicts
/// them.
pub const BREATH_PERIODS: f32 = 8.9;

/// How far the shoulders travel over a breath, against how far the chest does.
///
/// **Half, and it is the ARM that moves, not the shoulder.** This rig has no
/// clavicle: a limb's first joint hangs off the chest, so rotating it swings
/// the arm and leaves the shoulder itself exactly where it was. There is
/// therefore no shoulder rise available here at all — the cue a real breath
/// carries most of its visibility in cannot be expressed — and what is left is
/// a slight opening of the arms against the ribcage as it fills.
///
/// Half of the chest's excursion, so an adult's elbows drift under three
/// millimetres over a breath. Larger reads as the body sighing, and the honest
/// note is that on a rig with a clavicle this constant would be replaced rather
/// than retuned.
const BREATH_SHOULDER: f32 = 0.5;

/// What share of the breath the abdomen carries, against the chest.
///
/// **Slightly more than half.** Quiet breathing at rest is predominantly
/// diaphragmatic: the abdomen moves at least as much as the ribcage, and a
/// chest that heaves while the belly stays still is what a body does when it is
/// out of breath. Standing shifts the balance toward the ribcage from the
/// supine two-thirds, so a little over half is the standing figure.
const BREATH_ABDOMEN: f32 = 0.55;

/// How far the abdomen leads the chest, as a share of the breath.
///
/// The diaphragm moves first and the ribcage follows. A twentieth of a cycle
/// is under two tenths of a second on an adult, which is not something anyone
/// sees directly — what it removes is the single-piece look of a trunk whose
/// every joint turns on the same beat, the same thing [`super::gait`]'s arm lag
/// removes from a swing.
const BREATH_LEAD: f32 = 0.05;

/// What share of the body's weight the bearing leg takes in a relaxed stand.
///
/// **Two thirds, and the reason it is a share rather than a distance is that a
/// distance would be a different number on every body.** A person standing at
/// ease does not put all of their weight on one leg — that is a pose you hold
/// for a photograph, not one you stand in — they load one to roughly two thirds
/// and leave the other resting.
///
/// # The beam, and what it approximates away
///
/// How far the pelvis has to travel for that follows from where the weight line
/// falls between the two feet: treat the body as a beam on two supports and the
/// load share is linear in that position, so a share `s` puts the line at
/// `(2s − 1)` of the way from the middle to the bearing foot. On the default
/// body that is 29 mm, and the counter-lean that holds the shoulders over the
/// middle is then four degrees — a hip-shot stand rather than a lunge.
///
/// **The approximation is that the pelvis and the weight line are taken to move
/// together**, and they do not quite: the upper body stays behind, so the line
/// moves less than the pelvis does. Doing better needs a mass per joint and
/// this crate has none — `Zone` names body regions, not weights. What it would
/// change is the size of this one number, not the shape of anything, and the
/// error is in the conservative direction: the real load share at this pelvis
/// offset is a little under two thirds, which is a body standing a little more
/// evenly than it says. Recorded rather than smuggled.
const BEARING_SHARE: f32 = 2.0 / 3.0;

/// How far the body's centre of mass sits up its own height.
///
/// **Rounded from the anthropometric figure**, which puts a standing adult's
/// centre of mass at about 55% of stature, a little above the navel. Used for
/// the sway's pendulum length rather than for any mass calculation, so the
/// precision that matters is in the square root: a 10% error here is 5% in the
/// frequency.
const CENTRE_OF_MASS: f32 = 0.55;

/// Tuning for [`Idle`].
///
/// The defaults are a body standing and doing nothing. [`Self::talking`] and
/// [`Self::listening`] are the same layers at different settings rather than
/// different behaviours — which is the point of them being parameters: a
/// talking idle and a listening one used to be two more clips to author, keep
/// in step and blend between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdleConfig {
    /// How far the chest travels over a breath, as a share of body height.
    ///
    /// A body-size fraction rather than a constant, so a child breathes at its
    /// own scale. The default puts an adult's chest excursion at a few
    /// millimetres, which is quiet breathing.
    pub breath: f32,
    /// Multiplier on the rate [`BREATH_PERIODS`] gives.
    ///
    /// One is at rest. Talking raises it, because speech is breathing.
    pub breath_rate: f32,
    /// How far the body sways, as a share of body height.
    ///
    /// The default puts an adult's head near a centimetre of drift, which is
    /// the top of the quiet-standing band — the head is the far end of the
    /// pendulum and moves furthest.
    pub sway: f32,
    /// Shortest wait between weight shifts, in seconds.
    pub min_shift: f32,
    /// Longest wait between weight shifts, in seconds.
    pub max_shift: f32,
    /// How long the body takes to settle onto the other leg, in seconds.
    pub shift_time: f32,
    /// Shortest wait between fidgets, in seconds.
    pub min_fidget: f32,
    /// Longest wait between fidgets, in seconds.
    pub max_fidget: f32,
    /// How long a fidget lasts, in seconds.
    pub fidget_time: f32,
}

impl Default for IdleConfig {
    fn default() -> Self {
        Self {
            // Three thousandths of stature: about 5 mm on an adult.
            breath: 0.003,
            breath_rate: 1.0,
            // Six thousandths: about 10 mm at the head.
            sway: 0.006,
            min_shift: 10.0,
            max_shift: 40.0,
            shift_time: 1.2,
            min_fidget: 8.0,
            max_fidget: 30.0,
            fidget_time: 1.6,
        }
    }
}

impl IdleConfig {
    /// A body that is speaking.
    ///
    /// **Speech is breathing**, so the rate goes up and the depth with it — a
    /// talker takes quicker, shallower breaths between phrases. The gestures
    /// come with it: people move much more while they are talking, so the
    /// fidget schedule tightens by roughly a factor of three. The sway and the
    /// weight shifts are left alone; standing is standing.
    #[must_use]
    pub fn talking() -> Self {
        Self {
            breath_rate: 1.6,
            breath: 0.004,
            min_fidget: 2.5,
            max_fidget: 9.0,
            ..Self::default()
        }
    }

    /// A body that is listening to someone.
    ///
    /// **The opposite, and more so than it looks.** A listener goes still —
    /// stiller than a body alone in a room, because attention costs movement.
    /// The breath drops toward the bottom of the resting band, the fidgets
    /// become rare, and the weight shifts stretch out. What is deliberately
    /// *not* reduced is the sway: a body cannot stop swaying, and one that does
    /// reads as a photograph.
    #[must_use]
    pub fn listening() -> Self {
        Self {
            breath_rate: 0.85,
            breath: 0.0025,
            min_shift: 25.0,
            max_shift: 70.0,
            min_fidget: 25.0,
            max_fidget: 90.0,
            ..Self::default()
        }
    }
}

/// What the idle is doing at this moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Idled {
    /// Which leg is carrying the body's weight, or `None` while it stands
    /// evenly on both.
    pub bearing: Option<Limb>,
    /// Whether a fidget is running.
    pub fidgeting: bool,
    /// How far through the breath the body is, `0..1`, inhaling from zero.
    pub breath: f32,
    /// Where the body is looking, in body space, or `None` if the idle is not
    /// aiming the gaze this moment.
    ///
    /// **A point rather than a rotation**, so a caller hands it to
    /// [`super::look_at`] and the gaze layer spreads and clamps it as it does
    /// for every other target. Duplicating any of that here would give the body
    /// two opinions about where it is looking.
    pub glance: Option<Vec3>,
    /// How much of the way to [`Self::glance`] the body turns this moment, `0..=1`.
    ///
    /// **So a head turns rather than snaps** (#382, #398). Taken whole the moment a
    /// fidget starts and dropped the moment it ends, a horse's nose moved 390 mm in
    /// one frame, twice a fidget, and a person's head 20 to 25 mm.
    pub glance_share: f32,
}

/// Where one contact stands, when that is not where it rests.
///
/// **Only displaced contacts are recorded**, so a limb absent from the list is
/// one standing where it belongs — which is what lets the shift pick a leg to
/// settle ONTO by asking which one is already home.
#[derive(Clone, Copy, Debug)]
struct Footing {
    /// The contact this describes.
    limb: Limb,
    /// How far it stands from its rest position, horizontally, in body space.
    ///
    /// Horizontal only: the height is [`plant_feet_of`]'s business and an
    /// offset carrying one would be two stages arguing about the same
    /// millimetres.
    offset: Vec3,
    /// What [`Self::offset`] was when the running shift began.
    ///
    /// Recovery eases from here to zero across the shift rather than
    /// decrementing the live value, so the curve is the shift's own smoothstep
    /// and not whatever a per-frame decay integrates to.
    from: Vec3,
    /// How far an animal's foot had left the ground when the body stopped, from
    /// nought to one: up on its toes at the end of its stance it is as good as
    /// gone. It asks no more of the trunk than it bears, and is the first to
    /// step home. Nought on every other body.
    light: f32,
}

/// Below this a contact counts as home, in metres.
///
/// A tenth of a millimetre: under what any renderer resolves and over what a
/// solve's own residual leaves behind, so a foot that has arrived is not kept
/// awake by its last float.
const SETTLED: f32 = 1e-4;

/// What a scheduled event is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    /// Nothing happening, counting down.
    Waiting(f32),
    /// Running, counting down.
    Running(f32),
}

/// Drives a body standing still.
///
/// Seeded rather than drawing from the thread's generator, so a recording of a
/// body is reproducible and a test can assert on it — the same bargain
/// [`crate::Blink`] strikes, and for the same reason.
#[derive(Clone, Debug)]
pub struct Idle {
    config: IdleConfig,
    elapsed: f32,
    /// The noise field the sway is drawn from. Two axes rather than one so the
    /// two horizontal directions can be sampled from separate lanes of the same
    /// field, which is cheaper than two fields and keeps them uncorrelated.
    field: Simplex,
    shift: Stage,
    /// Which leg the body is settling onto, and which it was on before.
    bearing: Option<Limb>,
    was: Option<Limb>,
    fidget: Stage,
    /// Contacts standing somewhere other than where they rest, and empty for a
    /// body nobody walked into. See [`Self::arrive`].
    stance: Vec<Footing>,
    /// On four legs, the one foot the running shift is stepping home (#370).
    stepping: Option<Limb>,
    /// On four legs, how far under its height the body still rides out of the
    /// stride it stopped from, in metres. See [`Self::arrive`].
    settling: f32,
    /// How a person stands, once this has stood one: which leg bears, where the
    /// feet are, and when the weight goes over. The fields above are every
    /// other body's.
    standing: Option<Stand>,
    /// Which way this fidget glances, and how far it rolls the shoulders.
    glance: Vec3,
    roll: f32,
    rng: Pcg64Mcg,
}

impl Idle {
    /// An idle with the given configuration and seed.
    #[must_use]
    pub fn new(config: IdleConfig, seed: u64) -> Self {
        let mut rng = Pcg64Mcg::seed_from_u64(seed);
        let shift = Stage::Waiting(draw(&mut rng, config.min_shift, config.max_shift));
        let fidget = Stage::Waiting(draw(&mut rng, config.min_fidget, config.max_fidget));
        Self {
            config,
            elapsed: 0.0,
            // Cast rather than hashed: the seed is already well mixed by the
            // generator above, and a second mixing here would only make the
            // relationship between the two harder to reason about.
            field: Simplex::new(seed as u32),
            shift,
            bearing: None,
            was: None,
            fidget,
            stance: Vec::new(),
            stepping: None,
            settling: 0.0,
            standing: None,
            glance: Vec3::ZERO,
            roll: 0.0,
            rng,
        }
    }

    /// An idle with the default configuration.
    #[must_use]
    pub fn seeded(seed: u64) -> Self {
        Self::new(IdleConfig::default(), seed)
    }

    /// Takes the stance the body arrived in, rather than the one it rests in.
    ///
    /// **The fix for a stopping body sliding its feet together** (#276). Left
    /// to itself an idle solves every contact back to its REST position each
    /// frame, whatever the body was doing a frame earlier — so a body that
    /// stops mid-stride drags the foot that was bearing its weight up to a
    /// third of a metre across the ground to close the stance. That is a skate,
    /// and it is the largest one this crate measures.
    ///
    /// A person stopping mid-stride does not do that. They stop with the feet
    /// they arrived on and settle afterwards, moving each foot only while it is
    /// unweighted. This takes the first half of that: `bearing` names the
    /// contacts that were carrying the body, and those are pinned where they
    /// stand. Everything else goes home for nothing, because a contact that is
    /// not bearing weight is pinned by nothing — a foot in mid-swing simply
    /// finishes its swing.
    ///
    /// The second half is automatic: a settling shift is scheduled
    /// immediately rather than waiting out [`IdleConfig::min_shift`], and each
    /// shift recovers the legs it is not settling onto.
    ///
    /// **Waiting for a good moment to stop is not an alternative to this and
    /// was measured twice.** Holding a transition until a handoff, and until a
    /// midstance, both made the skid WORSE than stopping immediately, because a
    /// body that holds keeps striding while whatever stopped it has stopped —
    /// the wait is itself a skate. See #266.
    ///
    /// Calling it with an empty `bearing` clears the stance, which is the state
    /// a body that has always been standing is in: an idle nobody walked into
    /// is untouched by any of this.
    pub fn arrive(&mut self, rig: &Rig, pose: &Pose, bearing: &[Limb]) {
        self.arrive_riding(rig, pose, bearing, None);
    }

    /// [`Self::arrive`] of a body on four legs whose trunk rides `girdles`, the
    /// ground under them: what they let it down is the ground's, which the idle
    /// rides as well, and no part of the crouch it rises out of.
    ///
    /// Counted in, a stop on a hill let the trunk down by the hill a second time,
    /// a horse's by a third of a metre on 25 degrees, and it was as slow to rise
    /// out of that as out of a canter; a body pressed against a wall, walking and
    /// stopping several times a second, went down by it at each stop.
    pub(crate) fn arrive_riding(
        &mut self,
        rig: &Rig,
        pose: &Pose,
        bearing: &[Limb],
        girdles: Option<super::quadruped::Girdles>,
    ) {
        self.stance.clear();
        self.settling = 0.0;
        self.standing = None;
        if !pose.fits(rig) {
            return;
        }
        // A person's feet are kept by the way a person stands (`super::stand`).
        if let Some(build) = rig.build {
            if !bearing.is_empty() {
                let mut stand = Stand::new(&build, &self.config, rig, &mut self.rng);
                stand.arrive(rig, &build, pose, bearing);
                self.standing = Some(stand);
            }
            return;
        }
        // **A beast rises out of its stride over a beat** (#378). A canter rides a
        // horse 22 cm under its height, and left to the blend out of the gait it
        // stood up out of that in five frames, a hop on stopping.
        if rig.stands_as_beast() {
            let ridden = girdles.map_or(0.0, |girdles| {
                let mut stood = Pose::rest(rig);
                super::quadruped::ride_ground(rig, &mut stood, girdles);
                stood.translation.y
            });
            self.settling = (ridden - pose.translation.y).max(0.0);
            if rig.strides() {
                // On two legs no girdles tell the hill apart from the stride.
                let most = super::strider::SETTLES * rig.joints[0].position.y;
                self.settling = self.settling.min(most);
            }
        }
        let posed = pose.forward(rig);
        for limb in rig.ground_contacts() {
            if !bearing.contains(&limb) {
                continue;
            }
            let Some(&joint) = rig.in_zone(Zone::Extremity(limb)).first() else {
                continue;
            };
            let home = rig.joints[joint].position;
            let at = posed.positions[joint];
            let offset = Vec3::new(at.x - home.x, 0.0, at.z - home.z);
            if offset.length() > SETTLED {
                self.stance.push(Footing {
                    limb,
                    offset,
                    from: offset,
                    light: rig.way.map_or(0.0, |_| {
                        let hip = super::quadruped::hip_height(rig).unwrap_or(1.0);
                        super::person::ease((at.y - home.y) / (LIGHT * hip))
                    }),
                });
            }
        }
        if !self.stance.is_empty() {
            // Now, not in ten to forty seconds. The leisure schedule is what a
            // body standing about uses; a body that has just stopped walking is
            // settling, and leaving it splay-legged for up to `max_shift`
            // seconds would be a longer-lived defect than the one this fixes.
            self.shift = Stage::Waiting(0.0);
        }
    }

    /// Where a contact should stand, as an offset from where it rests.
    fn offset_of(&self, limb: Limb) -> Vec3 {
        self.stance
            .iter()
            .find(|footing| footing.limb == limb)
            .map_or(Vec3::ZERO, |footing| footing.offset)
    }

    /// How far through the running weight shift the body is, eased, or `None`
    /// when no shift has ever run.
    ///
    /// Shared by the sway and by the stance recovery so the two cannot disagree
    /// about how unloaded a leg is — which is the whole safety argument for
    /// moving a foot at all.
    fn shift_share(&self) -> Option<f32> {
        self.bearing?;
        Some(match self.shift {
            Stage::Running(left) => {
                let done = 1.0 - (left / self.shift_length()).clamp(0.0, 1.0);
                done * done * (3.0 - 2.0 * done)
            }
            Stage::Waiting(_) => 1.0,
        })
    }

    /// How long the running shift lasts, in seconds: a quick step on four
    /// legs bringing one foot home (#370), the configured shift otherwise.
    fn shift_length(&self) -> f32 {
        if self.stepping.is_some() {
            QUADRUPED_STEP
        } else {
            self.config.shift_time.max(f32::EPSILON)
        }
    }

    /// The configuration in force.
    #[must_use]
    pub fn config(&self) -> IdleConfig {
        self.config
    }

    /// Changes the configuration without disturbing what is already running.
    ///
    /// **The schedule in flight is left alone**, so a body that starts talking
    /// does not snap out of the weight shift it is halfway through — the next
    /// wait is drawn from the new settings and everything already begun
    /// finishes under the old ones. That is the same courtesy
    /// [`super::Gait::until_handoff`] extends to a gait changing speed, and for
    /// the same reason: a change made where the body is committed reads as a
    /// glitch rather than as a change of mind.
    pub fn set_config(&mut self, config: IdleConfig) {
        self.config = config;
    }

    /// How far through a breath the body is, `0..1`, inhaling from zero.
    #[must_use]
    pub fn breath(&self, rig: &Rig) -> f32 {
        let period = self.breath_period(rig);
        if period <= f32::EPSILON {
            return 0.0;
        }
        (self.elapsed / period).rem_euclid(1.0)
    }

    /// How long one breath lasts on this body, in seconds.
    ///
    /// [`BREATH_PERIODS`] against the body's own `sqrt(height/g)`. A body with
    /// no height — which is not a body — breathes not at all rather than
    /// infinitely fast.
    #[must_use]
    pub fn breath_period(&self, rig: &Rig) -> f32 {
        let height = stature(rig);
        if height <= f32::EPSILON || self.config.breath_rate <= f32::EPSILON {
            return 0.0;
        }
        BREATH_PERIODS * (height / GRAVITY).sqrt() / self.config.breath_rate
    }

    /// How fast this body sways, in cycles per second.
    ///
    /// **The inverted pendulum's own frequency, and so not a choice.** Quiet
    /// standing is a body balancing over its ankles, which is a pendulum upside
    /// down with its mass at `CENTRE_OF_MASS` of stature; its frequency is
    /// `sqrt(g/h)/2π`, which on an adult comes to about half a hertz. That the
    /// posturography literature reports quiet-standing sway as almost entirely
    /// sub-1 Hz is then a consequence of the body's proportions rather than a
    /// band anything here was filtered to.
    #[must_use]
    pub fn sway_rate(&self, rig: &Rig) -> f32 {
        let height = stature(rig) * CENTRE_OF_MASS;
        if height <= f32::EPSILON {
            return 0.0;
        }
        (GRAVITY / height).sqrt() / std::f32::consts::TAU
    }

    /// Advances the schedule and poses the body, and reports what it did.
    ///
    /// **One entry point, and every layer inside it.** The gait learned this
    /// the expensive way — [`super::Walk::drive`] exists because four of five
    /// consumers had forgotten a stage — and an idle has the same shape and the
    /// same trap: four layers, an order between two of them that matters, and a
    /// footing solve in the middle.
    ///
    /// The order is breath, sway, shift, fidget. The shift comes after the sway
    /// because the sway is a rotation about the feet and the shift is a
    /// translation across them, and settling the feet after both is what keeps
    /// the soles where the ground is. The fidget is last because it touches only
    /// the shoulders and cannot disturb a footing solve, exactly as the walk's
    /// arm swing cannot.
    ///
    /// `ground` answers what is beneath a point in the frame the body is posed
    /// in, as [`plant_feet_of`] requires. A body standing on the flat can hand
    /// back a level plane and never think about it again.
    pub fn drive(&mut self, rig: &Rig, pose: &mut Pose, dt: f32) -> Idled {
        self.drive_on(rig, pose, dt, |at| {
            Some(Ground {
                position: Vec3::new(at.x, 0.0, at.z),
                normal: Vec3::Y,
            })
        })
    }

    /// As [`Self::drive`], on ground that is not level.
    pub fn drive_on<F>(&mut self, rig: &Rig, pose: &mut Pose, dt: f32, ground: F) -> Idled
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        if !pose.fits(rig) {
            return Idled::default();
        }
        self.elapsed += dt.max(0.0);
        if let Some(build) = rig.build {
            return self.drive_person(rig, &build, pose, dt.max(0.0), &ground);
        }
        // A beast stands on its fores as well as its hinds (#370), and its
        // trunk is not upright: see [`Self::settle`] and [`Self::advance`].
        let four = rig.stands_as_beast();
        self.advance(dt.max(0.0), four);

        // The arms first, hung at the sides (#267): a standing body was
        // drawing the bind pose's 50-degree splay, because nothing standing
        // ever called the carriage the walk keeps under its swing. First, so
        // the breath's slight opening and a fidget's shoulder roll compose on
        // a hung arm rather than on a mannequin's.
        super::gait::hang_arms(rig, pose);

        let breath = self.breath(rig);
        self.breathe(rig, pose, breath);
        // The two horizontal axes are gathered before either is applied,
        // because they end in the same place — one root offset and one plant —
        // and settling the feet twice would be a solve chasing itself.
        let (fore, side) = self.drift(rig);
        let bearing = self.settle(rig, pose, side, four);
        self.tip(rig, pose, fore);
        // **The feet are put back by a SOLVE, not by the plant.**
        // `plant_feet_of` settles a sole onto the ground it is over — it is a
        // vertical correction and a levelling, which is all the gait ever needs
        // because `step` has already placed each contact horizontally. Nothing
        // has placed these. Measured, a body whose pelvis had moved 88 mm
        // sideways came out of the plant with its feet 98 mm from where they
        // started, because the plant was never asked to hold them there.
        //
        // So each contact is solved back to where it rests, and only then
        // levelled. That is also what softens the free knee: the leg is now
        // nearer its own foot than a straight leg would be, and a solve that
        // reaches a closer goal bends.
        //
        // **And each goal is where the body ARRIVED, not where it rests**
        // (#276), for contacts that were carrying it when it stopped. The
        // recovery below is what brings them home.
        //
        // A foot bearing weight never moves; a foot unloading may be placed.
        // The shift's own eased share says how unloaded a leg is, so a
        // recovering contact moves exactly as much as it is free to and the
        // skate is zero by construction rather than by a tuned rate. The leg
        // the shift is settling ONTO is taking load and is left alone; it
        // recovers on the next shift, which `advance` schedules for as long as
        // anything is still out of place.
        // On four legs only the foot stepping home moves, and between two
        // steps none does (#370).
        let onto = self.bearing;
        let stepping = self.stepping;
        let recovering = |limb: Limb| {
            if four {
                stepping == Some(limb)
            } else {
                Some(limb) != onto
            }
        };
        if let Some(share) = self.shift_share() {
            for footing in &mut self.stance {
                if recovering(footing.limb) {
                    footing.offset = footing.from * (1.0 - share);
                }
            }
        }
        // **And a body cannot stand tall over a stance it arrived with.** At a
        // handoff the feet are two thirds of a metre apart and a straight leg
        // does not span that: without this the solve simply falls short, the
        // foot is dragged in as far as the leg is long, and the stance the
        // seeding just went to the trouble of keeping is thrown away at exactly
        // the phases it matters most.
        //
        // So sink far enough that every seeded contact is within its leg's
        // reach — [`super::gait::sink_needed`], the same relation a stride uses
        // and for the same reason, rather than a second opinion about how long
        // a leg is; on four legs the four-legged stride's own. It needs no decay
        // of its own: the offsets decay as the stance closes and the sink follows
        // them to nothing, so a body rises as it brings its feet together. Which
        // is what a person does.
        //
        // **A foot on its way home asks less the further it has left the
        // ground**, on an animal, which stands as high as it walks. Asked for
        // in full to the end of its step, a horse that stopped with a fore in
        // the air went down 68 mm for that foot and came up in six frames.
        let lifting = rig.way.and(self.shift_share()).unwrap_or(0.0);
        let bears = |footing: &Footing| {
            let lifted = if stepping == Some(footing.limb) {
                super::person::ease(lifting / LIFTED)
            } else {
                0.0
            };
            1.0 - lifted.max(footing.light)
        };
        let sink = self
            .stance
            .iter()
            .filter_map(|footing| {
                if four {
                    let asked = super::quadruped::sink_toward(rig, footing.limb, footing.offset);
                    asked.map(|asked| asked * bears(footing))
                } else {
                    super::gait::sink_needed(rig, footing.limb, footing.offset)
                }
            })
            .fold(0.0f32, f32::max);
        let sink = if four {
            let rate = rig.way.map_or(SETTLE_RATE, |_| RISE_RATE);
            let rate = rate * super::quadruped::hip_height(rig).unwrap_or(1.0);
            self.settling = (self.settling - rate * dt.max(0.0)).max(0.0);
            sink.max(self.settling)
        } else {
            sink
        };
        // With [`super::gait::CROUCH_MARGIN`], for the reason that constant
        // exists: a solve sunk to EXACTLY full reach has no slack, so the
        // bearing foot drifts with the root as the sway moves it. Measured at
        // 2.12 mm in a single frame without this, against a guard that allows
        // 2 — and the margin is scaled rather than added precisely so a body
        // with nothing to reach for does not crouch at all.
        pose.translation.y -= sink * super::gait::CROUCH_MARGIN;
        // **And on four legs each girdle stands over its own ground** (#399), as
        // a walking one rides it: on a slope the trunk pitches, its hips over
        // the ground under them and its shoulders over theirs, and every foot is
        // stood on the ground under it before the plant settles it. Stood level
        // instead, the plant sank the whole body for the foot furthest down, a
        // dog stopping with its hinds below a step dropped its trunk 200 mm in
        // six frames, and its foreleg, crushed under it, flipped its elbow.
        let girdles = if four {
            super::quadruped::girdle_ground(rig, &ground)
        } else {
            None
        };
        if let Some(girdles) = girdles {
            super::quadruped::ride_ground(rig, pose, girdles);
        }
        // **And what a foot left behind on a slope is short of its ground by, the
        // trunk sinks for here**, and lets go of as that foot is unloaded. Up a slope
        // it stands lower than one at home, and [`super::quadruped::sink_toward`]
        // measures over the level. Left to the plant below, which leaves a stepping
        // foot out from the frame it lifts, the trunk was held down for it and let
        // go at once: a sugar glider that stopped up 20 degrees came up 20 mm in a
        // 144th of a second. Measured as the plant measures it, on the leg solved.
        // Coming in with the slope, so that nearly level ground is stood on as level.
        let mut sloped = 0.0;
        if let Some(girdles) = girdles {
            sloped = girdles.steep();
            let most = STOOP * super::quadruped::hip_height(rig).unwrap_or(1.0);
            let short = self.stance.iter().filter_map(|footing| {
                let foot = *rig.in_zone(Zone::Extremity(footing.limb)).first()?;
                let mut goal = rig.joints[foot].position + footing.offset;
                goal.y += ground(goal)?.position.y;
                let mut drop = 0.0f32;
                for _ in 0..FootingConfig::default().passes {
                    let mut tried = pose.clone();
                    tried.translation.y -= drop;
                    solve_contact(rig, &mut tried, footing.limb, goal);
                    let at = tried.forward_to(rig, &[foot]).positions[foot];
                    drop += (at.y - goal.y).max(0.0);
                }
                let unloaded = if stepping == Some(footing.limb) {
                    super::person::ease(self.shift_share().unwrap_or(0.0) / LET_GO)
                } else {
                    0.0
                };
                // All of it to half the most, and past that ever less.
                let past = (drop - 0.5 * most).max(0.0);
                let drop = drop.min(0.5 * most) + past / (1.0 + past / (0.5 * most));
                Some(drop * sloped * (1.0 - unloaded))
            });
            pose.translation.y -= short.fold(0.0f32, f32::max);
        }
        // **A recovering foot STEPS, it does not skim.** Sliding an unweighted
        // foot along the floor is better than dragging a weighted one, and it
        // is still a foot sliding on the floor — measured at 127 mm and rising
        // across one recovery, which is the look this whole issue exists to
        // remove. So it arcs: lifted by the share of its own travel that
        // [`super::speed::LIFT_OF_STRIDE`] gives a stride, on a sine that is
        // zero at both ends, so the foot leaves the ground, travels, and lands.
        // Reusing the walk's own ratio rather than inventing a clearance means
        // a recovering step lifts exactly as far as a walking one would for the
        // same distance.
        let share = self.shift_share().unwrap_or(0.0);
        let arc = (share * std::f32::consts::PI).det_sin();
        let lift_of = |limb: Limb| {
            if !recovering(limb) {
                return 0.0;
            }
            self.stance
                .iter()
                .find(|footing| footing.limb == limb)
                .map_or(0.0, |footing| {
                    footing.from.length() * super::speed::LIFT_OF_STRIDE * arc
                })
        };
        let contacts = rig.ground_contacts();
        let mut grounded = Vec::with_capacity(contacts.len());
        let mut down = Vec::with_capacity(contacts.len());
        // **A foot of it on the ground under it, and a stepping one stepping
        // over it**, found beside #400: its arc is laid on what the ground
        // answers beneath where it has got to, as a walk's contact is. Over the
        // level floor alone it rose from the rest's own height and went down
        // with the body: a fore stepping home up a .2 grade went about 11 cm
        // through the slope for a third of a second. It is not solved again
        // after the plant, which moves it with the body as it always has: on
        // the ridden girdles the plant hardly sinks it, and solved again, near
        // level ground moved a dog's stepping forepaw 44 mm off where the level
        // holds it. Level ground reads as no girdles, and is left as it was to
        // the bit; a person's recovery is left as it was everywhere.
        for &limb in &contacts {
            let Some(&joint) = rig.in_zone(Zone::Extremity(limb)).first() else {
                continue;
            };
            let lift = lift_of(limb);
            let mut goal = rig.joints[joint].position + self.offset_of(limb) + Vec3::Y * lift;
            if girdles.is_some()
                && let Some(beneath) =
                    ground(Vec3::new(goal.x, rig.joints[joint].position.y, goal.z))
            {
                goal.y += beneath.position.y;
            }
            solve_contact(rig, pose, limb, goal);
            if lift <= SETTLED {
                grounded.push(limb);
            }
            let reach = lift / super::winged::ground::STAND_REACH;
            down.push((limb, 1.0 - reach.clamp(0.0, 1.0)));
        }
        // **Plant what is down, not what is stepping** — the same distinction
        // `gait::Walk::settle` makes when it hands the plant its stance list
        // alone. Planting a foot in mid-step would seat the sole it has just
        // lifted straight back onto the floor and undo the arc.
        if !grounded.is_empty() {
            let mut config = FootingConfig::default();
            if rig.strides() && !self.stance.is_empty() {
                // A foot left behind down a hill is stepped home and not stooped for.
                config.max_pelvis_drop = super::strider::SETTLES * rig.joints[0].position.y;
            }
            // On a slope the trunk has sunk for the feet left behind as far as it
            // will, above, and the plant sinks it for those at home alone.
            if sloped > 0.0 && !self.stance.is_empty() {
                let out = |limb: &Limb| self.stance.iter().any(|footing| footing.limb == *limb);
                let home: Vec<Limb> = grounded.iter().copied().filter(|limb| !out(limb)).collect();
                plant_feet_of(rig, pose, &home, &ground, &config);
                let rest = FootingConfig {
                    max_pelvis_drop: config.max_pelvis_drop * (1.0 - sloped),
                    ..config
                };
                plant_feet_of(rig, pose, &grounded, &ground, &rest);
            } else {
                plant_feet_of(rig, pose, &grounded, &ground, &config);
            }
        }
        let fidgeting = self.twitch(rig, pose);
        if four {
            self.enliven(rig, pose);
        }
        // And a winged body's toes laid on the ground it stands on (#436).
        super::winged::ground::stand_toes(rig, pose, &down, &ground);

        Idled {
            bearing,
            fidgeting,
            breath,
            glance: fidgeting.then(|| self.glance_at(rig)),
            glance_share: self.turned_to_glance(rig),
        }
    }

    /// How far the body has turned to the running fidget's glance: up over its
    /// start, held, and back down over its end. Nothing outside a fidget.
    fn turned_to_glance(&self, rig: &Rig) -> f32 {
        let Stage::Running(left) = self.fidget else {
            return 0.0;
        };
        let time = self.config.fidget_time.max(f32::EPSILON);
        let done = (1.0 - left / time).clamp(0.0, 1.0);
        let turn = (GLANCE_TURN * long_headed(rig) / time).min(0.5);
        let share = (done / turn).min((1.0 - done) / turn).min(1.0);
        share * share * (3.0 - 2.0 * share)
    }

    /// Counts the schedules down and draws the next wait when one expires.
    fn advance(&mut self, dt: f32, four: bool) {
        let config = self.config;
        let mut rng = std::mem::replace(&mut self.rng, Pcg64Mcg::seed_from_u64(0));

        self.shift = match self.shift {
            // **On four legs a stopped body steps its feet home one at a
            // time** (#370), the furthest first, its weight on the other side
            // of the same pair: unloading every foot but the one it settles
            // onto, as a person's shift does, left a beast standing on one.
            Stage::Waiting(left) if left <= dt && four && !self.stance.is_empty() => {
                self.was = self.bearing;
                let furthest =
                    self.stance
                        .iter()
                        .fold(None::<&Footing>, |best, footing| match best {
                            Some(best)
                                if (best.light, best.offset.length())
                                    >= (footing.light, footing.offset.length()) =>
                            {
                                Some(best)
                            }
                            _ => Some(footing),
                        });
                self.stepping = furthest.map(|footing| footing.limb);
                self.bearing = self.stepping.map(Limb::mirrored);
                Stage::Running(QUADRUPED_STEP - (dt - left))
            }
            Stage::Waiting(left) if left <= dt => {
                // Onto whichever leg is not already carrying. A body that
                // shifted onto the leg it was already standing on would have
                // nothing to do, and one that chose at random would sometimes
                // do it twice in a row.
                //
                // **Unless a foot is out of place, in which case onto one that
                // is not** (#276). Settling onto a leg that is already home is
                // what unloads the displaced one and lets it recover; settling
                // onto the displaced one would pin it there for another whole
                // shift. A limb absent from `stance` is standing where it
                // belongs, which is what makes this a lookup rather than a
                // measurement.
                self.was = self.bearing;
                let settled = [Limb::HindLeft, Limb::HindRight]
                    .into_iter()
                    .find(|limb| self.stance.iter().all(|footing| footing.limb != *limb));
                self.bearing = Some(match (self.stance.is_empty(), settled) {
                    (false, Some(limb)) => limb,
                    _ => match self.bearing {
                        Some(Limb::HindLeft) => Limb::HindRight,
                        Some(_) => Limb::HindLeft,
                        None if rng.random::<bool>() => Limb::HindLeft,
                        None => Limb::HindRight,
                    },
                });
                Stage::Running(config.shift_time - (dt - left))
            }
            Stage::Waiting(left) => Stage::Waiting(left - dt),
            Stage::Running(left) if left <= dt => {
                self.was = self.bearing;
                // **A beast's step ends with its foot home** (#370). The drive
                // that would write the last of it moves only the foot still
                // stepping, which after this is none; left a two-hundredth of
                // the way out, the foot was stepped home a second time, a full
                // sway of the hips for a fraction of a millimetre.
                if let Some(stepped) = self.stepping.take() {
                    for footing in &mut self.stance {
                        if footing.limb == stepped {
                            footing.offset = Vec3::ZERO;
                        }
                    }
                }
                // What the shift just recovered is home for good; what is left
                // needs another leg unloaded (#276). Self-terminating: each
                // shift zeroes every displaced leg it is not settling onto, so
                // a biped closes in one shift from a single-support stop and
                // two from a double-support one, and only then does the body go
                // back to standing about.
                for footing in &mut self.stance {
                    footing.from = footing.offset;
                }
                self.stance
                    .retain(|footing| footing.offset.length() > SETTLED);
                if self.stance.is_empty() {
                    Stage::Waiting(draw(&mut rng, config.min_shift, config.max_shift) - (dt - left))
                } else {
                    Stage::Waiting(0.0)
                }
            }
            Stage::Running(left) => Stage::Running(left - dt),
        };

        self.advance_fidget(dt, &mut rng);

        self.rng = rng;
    }

    /// The fidgets' own half of the clock: begins one, ends it, draws the next.
    fn advance_fidget(&mut self, dt: f32, rng: &mut Pcg64Mcg) {
        let config = self.config;
        self.fidget = match self.fidget {
            Stage::Waiting(left) if left <= dt => {
                // Where this one glances and how far it rolls, drawn once at
                // the start so the fidget holds one intention rather than
                // wandering while it runs.
                // A direction, normalised; `drive_on` puts it at a distance
                // and a height the body has, so what a caller receives is a
                // point it can hand straight to `look_at`.
                self.glance = Vec3::new(
                    rng.random_range(-0.6f32..0.6),
                    rng.random_range(-0.15f32..0.15),
                    1.0,
                )
                .normalize();
                self.roll = rng.random_range(-1.0f32..1.0);
                Stage::Running(config.fidget_time - (dt - left))
            }
            Stage::Waiting(left) => Stage::Waiting(left - dt),
            Stage::Running(left) if left <= dt => {
                Stage::Waiting(draw(rng, config.min_fidget, config.max_fidget) - (dt - left))
            }
            Stage::Running(left) => Stage::Running(left - dt),
        };
    }

    /// [`Self::drive_on`] for a person: the clock, the breath, the sway and the
    /// fidgets are this type's, the way they stand is [`super::stand`]'s.
    fn drive_person<F>(
        &mut self,
        rig: &Rig,
        build: &Build,
        pose: &mut Pose,
        dt: f32,
        ground: &F,
    ) -> Idled
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let config = self.config;
        let mut rng = std::mem::replace(&mut self.rng, Pcg64Mcg::seed_from_u64(0));
        let mut stand = self
            .standing
            .take()
            .unwrap_or_else(|| Stand::new(build, &config, rig, &mut rng));
        stand.advance(rig, build, &config, dt, &mut rng);
        self.advance_fidget(dt, &mut rng);
        self.rng = rng;

        let breath = self.breath(rig);
        let (fidgeting, roll) = match self.fidget {
            Stage::Running(left) => {
                let done = (1.0 - left / config.fidget_time.max(f32::EPSILON)).clamp(0.0, 1.0);
                (
                    true,
                    (done * std::f32::consts::PI).det_sin() * self.roll * SHOULDER_ROLL,
                )
            }
            Stage::Waiting(_) => (false, 0.0),
        };
        // How full the chest is against the figure's own breath, so a talker's
        // deeper breath moves it further.
        let full = (breath * std::f32::consts::TAU).det_sin() * config.breath / 0.003;
        stand.pose(rig, build, pose, self.drift(rig), full, roll, ground);
        let bearing = stand.bearing();
        self.standing = Some(stand);
        Idled {
            bearing,
            fidgeting,
            breath,
            glance: fidgeting.then(|| self.glance_at(rig)),
            glance_share: self.turned_to_glance(rig),
        }
    }

    /// Where a fidget's glance goes, in body space.
    ///
    /// **A point in body space, not a direction**, so a caller hands it to
    /// [`super::look_at`] without having to know how far away a glance looks or
    /// how tall this body is. Thrown two statures out, which is far enough that
    /// the gaze reads as a look across a room rather than at something held in
    /// front of the face.
    fn glance_at(&self, rig: &Rig) -> Vec3 {
        let height = stature(rig);
        let eye = rig
            .in_zone(Zone::Head)
            .first()
            .map_or(height, |&joint| rig.joints[joint].position.y);
        self.glance * height * 2.0 + Vec3::Y * eye
    }

    /// Extends the spine and lifts the shoulders over the breath.
    ///
    /// Composed rather than assigned, like every other additive layer in this
    /// crate — running it twice compounds its own breath.
    fn breathe(&self, rig: &Rig, pose: &mut Pose, breath: f32) {
        let wanted = stature(rig) * self.config.breath;
        if wanted <= 0.0 {
            return;
        }
        let wave = |phase: f32| (phase * std::f32::consts::TAU).det_sin();
        let chest_wave = wave(breath);
        // The diaphragm moves first and the ribcage follows.
        let belly_wave = wave(breath + BREATH_LEAD);

        let at = |zone: Zone| {
            rig.in_zone(zone)
                .first()
                .map(|&joint| (joint, rig.joints[joint].position))
        };
        let (Some((hinge, hinge_at)), Some((chest, chest_at))) =
            (at(Zone::Abdomen), at(Zone::Chest))
        else {
            return;
        };
        // **The angle is solved, not written down.** `config.breath` says how
        // far the chest travels as a share of stature, and an angle at the
        // abdomen delivers that only through the lever between the two joints —
        // so on a body with a short trunk the same angle would deliver less and
        // the field would be describing something other than what happened.
        // The crate has been here before: a constant nothing checks against the
        // body it moves is `super::gait::TRUNK_LEAN` spread down the spine,
        // delivering 2.1 degrees of the 5.5 it asked for.
        let lever = hinge_at.distance(chest_at);
        if lever <= f32::EPSILON {
            return;
        }
        let extension = wanted / lever;
        // Extension at the abdomen and a counter-flexion at the chest, so the
        // trunk lengthens through its middle without the head nodding — the
        // same bargain `super::gait::lean` strikes with the neck.
        pose.rotations[hinge] *= Rot::x(-extension * belly_wave * BREATH_ABDOMEN);
        pose.rotations[chest] *= Rot::x(extension * chest_wave * (1.0 - BREATH_ABDOMEN));

        // The shoulders, which is the cue that actually carries a breath on a
        // rig with no per-joint translation. Mirrored, so the two rise together
        // rather than the body shrugging one-sided, and solved against their own
        // lever for the same reason the spine is.
        // A limb the body stands on is a leg, and a breath does not lift it
        // (#370); and one that bears no weight is an arm only on a body with
        // hands - a bird's is a wing folded along its flank, whose marker
        // shoulders a breath turned (#424): the rules
        // `super::gait::hang_arms` keeps.
        if !rig.anatomy.hands {
            return;
        }
        let carries = rig.ground_contacts();
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            if carries.contains(&limb) {
                continue;
            }
            let Some(chain) = rig.limb_chain(limb) else {
                continue;
            };
            let arm = rig.joints[chain[0]]
                .position
                .distance(rig.joints[chain[1]].position);
            if arm <= f32::EPSILON {
                continue;
            }
            let side = if limb == Limb::ForeLeft { 1.0 } else { -1.0 };
            let lift = wanted * BREATH_SHOULDER / arm;
            pose.rotations[chain[0]] *= Rot::z(-lift * chest_wave * side);
        }
    }

    /// How far the body has drifted from centre this moment: fore-and-aft, and
    /// side to side, both in metres.
    ///
    /// Drawn from a noise field rather than a sine, because two sines at the
    /// body's own frequency trace a Lissajous figure and a body drawing one
    /// reads as a machine. Sampled against elapsed TIME rather than per frame,
    /// so the motion is smooth at any frame rate and identical at every one.
    fn drift(&self, rig: &Rig) -> (f32, f32) {
        if self.config.sway <= 0.0 {
            return (0.0, 0.0);
        }
        let rate = self.sway_rate(rig);
        if rate <= f32::EPSILON {
            return (0.0, 0.0);
        }
        let at = (self.elapsed * rate) as f64;
        // Two lanes of one field, far enough apart that neither sees the other.
        let wanted = stature(rig) * self.config.sway;
        (
            self.field.get([at, 0.0]) as f32 * wanted,
            self.field.get([at, 37.0]) as f32 * wanted,
        )
    }

    /// Tips the whole body fore-and-aft about the line through its feet.
    ///
    /// **The ankle strategy, and it is only the sagittal half of a sway.** A
    /// body standing quietly balances fore-and-aft by turning about its ankles
    /// — an inverted pendulum, which is where [`Self::sway_rate`] comes from —
    /// and the feet stay exactly put under it because they lie ON the axis
    /// being turned about. Nothing is solved and nothing can drift.
    ///
    /// **Sideways is a different mechanism and gets different treatment.** Tip
    /// a standing body about the same point laterally and one foot goes into
    /// the floor while the other leaves it, because the feet are offset ACROSS
    /// that axis. Real lateral sway is a loading strategy at the hips rather
    /// than a tilt at the ankles, so it is a translation, and it goes through
    /// [`Self::settle`] with the weight shift because the two are the same
    /// motion at two scales.
    ///
    /// **What that argument is no longer worth**, said plainly because the
    /// comment here used to claim more. A lateral roll was measured moving the
    /// feet 89 mm — but that was before [`Self::drive_on`] solved each contact
    /// back to where it rests, and with the solve in place a roll added here
    /// moves the feet by nothing at all: reintroduced as an experiment, the
    /// feet guard passed. So the split is not what keeps the soles down; the
    /// solve is. What the split still buys is a lateral sway the legs are not
    /// fighting — a roll about the ankles asks one leg to lengthen and the
    /// other to shorten, and the solve would spend every frame undoing it — and
    /// the mechanism the posturography literature actually describes.
    fn tip(&self, rig: &Rig, pose: &mut Pose, fore: f32) {
        if fore == 0.0 {
            return;
        }
        let height = stature(rig);
        if height <= f32::EPSILON {
            return;
        }
        let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
            return;
        };
        // The head is at the top of the pendulum, so the angle that moves it by
        // `fore` is `fore/height` — not `fore` over the centre of mass, which
        // is where the pendulum's PERIOD comes from but not its geometry.
        let angle = (fore / height).clamp(-0.2, 0.2);
        let tip = Rot::x(angle);
        // Rotating about the root and then moving the root by the amount the
        // pivot would otherwise have travelled is a rotation about the pivot,
        // exactly.
        let pivot = ground_centre(rig);
        let offset = rig.joints[root].position - pivot;
        pose.rotations[root] *= tip;
        pose.translation += tip * offset - offset;
    }

    /// Settles the body over one leg, and puts the feet back where they were.
    ///
    /// The pelvis travels **half the stance width**, which is the distance that
    /// puts its mass over the bearing foot rather than a number — a wide stance
    /// shifts further because it has further to go. The body sinks as it goes,
    /// and the sink is not chosen either: a resting leg stands at very nearly
    /// full extension (which is the straight-leg slack the gait had to learn
    /// about), so a pelvis that moved sideways without dropping would ask the
    /// far leg for reach it has not got. Dropping by the sagitta of that
    /// sideways move keeps the far hip exactly as far from its foot as it was.
    ///
    /// Then [`plant_feet_of`] puts the soles back. The free knee softens
    /// without being told to: it is now nearer its own foot than a straight leg
    /// would be, and a solve that reaches a closer goal bends.
    fn settle(&self, rig: &Rig, pose: &mut Pose, side: f32, four: bool) -> Option<Limb> {
        let Some(bearing) = self.bearing else {
            // No shift running, but the lateral sway still has to land — it is
            // the same motion at a smaller scale, and dropping it here is what
            // would leave a body swaying in one axis only.
            pose.translation.x += side;
            return None;
        };
        let share = match self.shift {
            // Eased, because a body settling onto a hip does not arrive at
            // constant speed. A smoothstep on the fraction remaining.
            Stage::Running(left) => {
                let done = 1.0 - (left / self.shift_length()).clamp(0.0, 1.0);
                done * done * (3.0 - 2.0 * done)
            }
            Stage::Waiting(_) => 1.0,
        };
        // Coming FROM the other leg rather than from centre, when there was
        // one: a body that returned to the middle between every shift would
        // bob through neutral each time, which is not what settling looks like.
        let from = self.was.map_or(0.0, |limb| side_of(rig, limb));
        let toward = side_of(rig, bearing);
        let over = from + (toward - from) * share;

        let width = stance_width(rig);
        if width <= f32::EPSILON {
            return Some(bearing);
        }
        // See `BEARING_SHARE`: the beam's weight line, not the foot. Moving the
        // pelvis right over the bearing foot is a full transfer — measured, it
        // walked the head 10 mm outside the support polygon and moved some
        // joints at 471 mm/s, which is a body lunging rather than one settling.
        let across = over * width * 0.5 * (2.0 * BEARING_SHARE - 1.0);
        // A beast spreads its weight over four feet, and shifts it by a
        // fraction of what a person moves over one (#370).
        let across = if four {
            across * QUADRUPED_SWAY
        } else {
            across
        };
        // The sagitta: how far a hip must drop for its distance to its own foot
        // to be unchanged after moving `across` sideways. Exact for a leg of
        // length `reach`, and it degenerates safely on a body with none.
        let reach = rig
            .ground_contacts()
            .into_iter()
            .filter_map(|limb| rig.limb_reach(limb))
            .fold(0.0f32, f32::max);
        let sink = if reach > across.abs() {
            reach - (reach * reach - across * across).sqrt()
        } else {
            0.0
        };
        pose.translation += Vec3::new(across + side, -sink, 0.0);
        // **Its trunk is not upright, so it does not bend back over the
        // middle** (#370). The bend is sized by the trunk's height, which on
        // four legs is the withers' few centimetres above the hips: asked for
        // a shoulder's way back over a centimetre's lever it hit its clamp and
        // rolled a standing dog's loin through thirty degrees.
        if four {
            return Some(bearing);
        }

        // **And the trunk comes back the other way**, which is the whole shape
        // of the pose: a hip pushed out to one side and the shoulders held over
        // the middle. Measured over ninety seconds, the pelvis reaches 39 mm
        // across and this brings the shoulders back to 23 and the head to 16 —
        // without it all three sit at 39 and the body slides sideways in one
        // piece, which is a body stepping rather than one standing at ease.
        //
        // It is NOT what keeps the head inside the support polygon; at this
        // shift's size the head stays inside either way, and the claim that it
        // rescued containment was left over from a shift three times larger.
        // It is the same bargain `super::gait::lean` strikes with the neck, and
        // the angle is not a choice: it is whatever puts the shoulders back
        // over the point the pelvis left.
        let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
            return Some(bearing);
        };
        let Some(girdle) = rig.joints[neck].parent else {
            return Some(bearing);
        };
        let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
            return Some(bearing);
        };
        let trunk = rig.joints[girdle].position.y - rig.joints[root].position.y;
        if trunk <= f32::EPSILON {
            return Some(bearing);
        }
        let back = (across / trunk).clamp(-0.5, 0.5).det_asin();
        // At the joint above the pelvis, for the reason `lean` gives: the
        // pelvis carries the legs, and turning it turns them out from under the
        // solve that is about to hold the feet.
        if let Some(&hinge) = rig.in_zone(Zone::Abdomen).first() {
            pose.rotations[hinge] *= Rot::z(back);
            pose.rotations[neck] *= Rot::z(-back);
        }
        Some(bearing)
    }

    /// Rolls the shoulders, if a fidget is running.
    ///
    /// The glance is **not** applied here: it is reported on [`Idled::glance`]
    /// for a caller to hand to [`super::look_at`], because the gaze layer
    /// already spreads a turn down the chest, neck and head and already stops
    /// where a neck stops. A head turn written here would be a second answer to
    /// a question that has one.
    fn twitch(&self, rig: &Rig, pose: &mut Pose) -> bool {
        let Stage::Running(left) = self.fidget else {
            return false;
        };
        let time = self.config.fidget_time.max(f32::EPSILON);
        let done = (1.0 - left / time).clamp(0.0, 1.0);
        // One rise and fall over the fidget, so it begins and ends at nothing
        // and cannot step when it starts or stops.
        let amount = (done * std::f32::consts::PI).det_sin() * self.roll * SHOULDER_ROLL;
        // Only an arm's shoulder rolls, as only an arm's breathes (#424).
        if !rig.anatomy.hands {
            return true;
        }
        let carries = rig.ground_contacts();
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            if carries.contains(&limb) {
                continue;
            }
            let Some(chain) = rig.limb_chain(limb) else {
                continue;
            };
            let side = if limb == Limb::ForeLeft { 1.0 } else { -1.0 };
            pose.rotations[chain[0]] *= Rot::z(-amount * side);
        }
        true
    }

    /// What a standing beast's tail and ears add to its idle (#370): the tail
    /// drifting slowly from side to side, and on each fidget one ear flicking
    /// back and the tail giving a short wag, while the head glances.
    fn enliven(&self, rig: &Rig, pose: &mut Pose) {
        let tail = rig.tail();
        // The drift: the same noise the sway reads, much slower.
        let drift = self
            .field
            .get([f64::from(self.elapsed * TAIL_DRIFT_RATE), 71.0]) as f32;
        let fidget = match self.fidget {
            Stage::Running(left) => {
                Some((1.0 - left / self.config.fidget_time.max(f32::EPSILON)).clamp(0.0, 1.0))
            }
            Stage::Waiting(_) => None,
        };
        #[expect(clippy::cast_precision_loss, reason = "a tail is a handful of joints")]
        for (rank, &joint) in tail.iter().enumerate() {
            let wag = fidget.map_or(0.0, |done| {
                let late = done - rank as f32 * WAG_LAG;
                (done * std::f32::consts::PI).det_sin()
                    * (late * WAGS * std::f32::consts::TAU).det_sin()
                    * TAIL_WAG
            });
            pose.rotations[joint] *= Rot::y(drift * TAIL_DRIFT + wag);
        }
        // One ear, the side the fidget's roll says, flicked back over the
        // first part of it; its spring carries the rest.
        let Some(done) = fidget.filter(|&done| done < EAR_FLICK_SHARE) else {
            return;
        };
        let pulse = (done / EAR_FLICK_SHARE * std::f32::consts::PI).det_sin();
        let side = self.roll.signum();
        for base in super::quadruped::ear_roots(rig) {
            if rig.joints[base].position.x.signum() == side {
                pose.rotations[base] *= Rot::x(-EAR_FLICK * pulse * self.roll.abs());
            }
        }
    }
}

/// How far the shoulders roll in a fidget, in radians.
///
/// Two degrees at full amplitude, and the draw that scales it runs to either
/// side of zero — so most fidgets are smaller than this and some are the other
/// way. A shoulder roll that always went the same way and always went the whole
/// distance would be the clip this replaces.
const SHOULDER_ROLL: f32 = 0.035;

/// How long a beast takes to step one foot home after it stops, in seconds
/// (#370): a quick step, one foot after another, rather than a person's
/// settling shift.
/// Provenance: **chosen** (#370), so four feet are home in under two seconds.
const QUADRUPED_STEP: f32 = 0.4;

/// How far through its step home an animal's foot has left the ground for good,
/// and asks nothing of its trunk any more. Provenance: **chosen** with the jolt
/// of a stopping horse, whose trunk went down 68 mm for a foot in the air.
const LIFTED: f32 = 0.5;

/// How far through its step home a foot on a slope is when the trunk no longer sinks
/// for what it is short of its ground by. Provenance: **chosen** with the hop of a
/// stop on 25 degrees at 144 frames a second.
const LET_GO: f32 = 0.3;

/// The most a trunk sinks for that, as a share of the hip's height. A stride lets a
/// foot at its end trail; reached for in full as the body stops, a dragon went down
/// 140 mm in a tenth of a second for a foot about to leave the ground. Provenance:
/// **chosen** with the same hop and with how deep a body pressed against a wall goes.
const STOOP: f32 = 0.08;

/// How high the pad of an animal's foot has come, in hip heights, when it bears
/// nothing any more: a foot rolls up over its toes before it leaves.
const LIGHT: f32 = 0.04;

/// What share of a person's weight shift a beast's sways by (#370): four feet
/// carry it, and its hips move over one of them by a little.
/// Provenance: **chosen** (#370), a centimetre and a half on the default dog.
const QUADRUPED_SWAY: f32 = 0.25;

/// How far a standing beast's tail drifts, in radians per joint at the
/// noise's extreme, and how fast, in noise units a second.
/// Provenance: **tuned by test** (#370).
const TAIL_DRIFT: f32 = 0.05;
const TAIL_DRIFT_RATE: f32 = 0.15;

/// A fidget's wag: how far each tail joint swings, how many wags the fidget
/// holds, and how far behind the one before each joint swings, in fidgets.
/// Provenance: **tuned by test** (#370).
const TAIL_WAG: f32 = 0.12;
const WAGS: f32 = 4.0;
const WAG_LAG: f32 = 0.03;

/// How far an ear flicks back, in radians, and over what share of a fidget.
/// Provenance: **tuned by test** (#370).
const EAR_FLICK: f32 = 0.5;
const EAR_FLICK_SHARE: f32 = 0.3;

/// A wait drawn between two bounds, in seconds.
fn draw(rng: &mut Pcg64Mcg, min: f32, max: f32) -> f32 {
    let (low, high) = (min.min(max).max(0.0), max.max(min).max(0.0));
    if high <= low {
        return low;
    }
    rng.random_range(low..high)
}

/// How tall the body is, in metres.
///
/// The highest joint above the ground the body was built standing on.
fn stature(rig: &Rig) -> f32 {
    rig.joints
        .iter()
        .map(|joint| joint.position.y)
        .fold(0.0f32, f32::max)
}

/// How far apart the body stands, in metres.
fn stance_width(rig: &Rig) -> f32 {
    let sides: Vec<f32> = rig
        .ground_contacts()
        .into_iter()
        .filter_map(|limb| rig.in_zone(Zone::Extremity(limb)).first().copied())
        .map(|joint| rig.joints[joint].position.x)
        .collect();
    let low = sides.iter().copied().fold(f32::MAX, f32::min);
    let high = sides.iter().copied().fold(f32::MIN, f32::max);
    if sides.is_empty() { 0.0 } else { high - low }
}

/// Which side of the body a limb stands on: `+1` for the left, `-1` for the
/// right, and zero for one on the centreline.
fn side_of(rig: &Rig, limb: Limb) -> f32 {
    rig.in_zone(Zone::Extremity(limb))
        .first()
        .map_or(0.0, |&joint| rig.joints[joint].position.x.signum())
}

/// The point on the ground between the body's contacts, in the rest frame.
fn ground_centre(rig: &Rig) -> Vec3 {
    let feet: Vec<Vec3> = rig
        .ground_contacts()
        .into_iter()
        .filter_map(|limb| rig.in_zone(Zone::Extremity(limb)).first().copied())
        .map(|joint| rig.joints[joint].position)
        .collect();
    if feet.is_empty() {
        return Vec3::ZERO;
    }
    let middle = feet.iter().copied().sum::<Vec3>() / feet.len() as f32;
    Vec3::new(middle.x, 0.0, middle.z)
}

/// How fast a beast rises out of the stride it stopped from, in its hip heights a
/// second. Provenance: **chosen** (#378): a horse's canter crouch in a quarter of a
/// second, and a dog's hips under the 2.1% of a leg a frame that
/// `a_stopped_beast_steps_its_feet_home_one_at_a_time_and_stands_level` allows.
const SETTLE_RATE: f32 = 0.7;

/// The same of an animal, which has a few hundredths to come up and not a fifth:
/// at the other rate a lion was up in two frames, 13 mm in one of them.
/// Provenance: **chosen** with the jolts of a stop and of a turn's end.
const RISE_RATE: f32 = 0.15;

/// How long a head takes to turn to a glance and to turn back, in seconds.
/// Provenance: **chosen** (#382): a look round, not a start.
const GLANCE_TURN: f32 = 0.45;

/// How much longer than [`GLANCE_TURN`] a four-legged body takes to turn its head:
/// one where that is short beside the height it stands at, more where it is long.
///
/// **A long head on short legs sweeps far with every degree** (#584): in the time a
/// horse has, a hippopotamus's nose, over a metre from where its neck begins, swept
/// round at two and a half metres a second, three hundredths of its height in a
/// frame.
fn long_headed(rig: &Rig) -> f32 {
    if rig.way.is_none() {
        return 1.0;
    }
    let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
        return 1.0;
    };
    let from = rig.joints[neck].position;
    let reach = rig
        .in_zone(Zone::Head)
        .into_iter()
        .filter(|&joint| !rig.joints[joint].marker)
        .map(|joint| rig.joints[joint].position.distance(from))
        .fold(0.0f32, f32::max);
    (reach / (LONG_HEAD * stature(rig)).max(f32::EPSILON)).max(1.0)
}

/// How far a head reaches from the root of its neck, as a share of the body's height,
/// before it turns more slowly for it.
/// Provenance: **measured** (#584): the dogs, the cats, the horses, the deer and the
/// cows reach 0.36 to 0.56 and the bears up to 0.58, a bison 0.61, a hippopotamus and
/// a badger 1.03.
const LONG_HEAD: f32 = 0.58;

/// The gaze settings an idle's glance is meant to be spread with.
///
/// A glance is not a stare: it is narrower and softer than the default a caller
/// would use to look at something on purpose, so the chest barely joins in.
#[must_use]
pub fn glance_config() -> GazeConfig {
    GazeConfig {
        limit: 0.9,
        shares: [0.05, 0.35, 1.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{BodyPlan, HumanoidParams};
    use crate::rig::Role;

    /// A body mid-stride at `cycle`, with the contacts that were bearing it.
    fn walking(rig: &Rig, cycle: f32) -> (Pose, Vec<Limb>) {
        let speed = crate::anim::Speed::new(rig, 1.4);
        let gait = speed.gait(rig);
        let stride = speed.stride(rig);
        let mut pose = Pose::rest(rig);
        // The patch BENEATH the query point. A constant `Ground::level` at the
        // origin is a patch AT the origin, and the plant seats a foot on
        // `position` — see `transition`'s own note, which cost a session.
        let walked = crate::anim::Walk::at(cycle).drive(rig, &mut pose, &gait, &stride, |at| {
            Some(Ground::level(Vec3::new(at.x, 0.0, at.z)))
        });
        (pose, walked.steps.stance.clone())
    }

    /// Where each hind foot stands in a posed body.
    fn feet(rig: &Rig, pose: &Pose) -> [Vec3; 2] {
        let posed = pose.forward(rig);
        [Limb::HindLeft, Limb::HindRight]
            .map(|limb| posed.positions[rig.in_zone(Zone::Extremity(limb))[0]])
    }

    /// One idle frame, driven the way a caller drives it.
    ///
    /// **On a FRESH rest pose every frame**, which is what `drive_on` is built
    /// for: it adds the sway to `pose.translation` rather than assigning it, so
    /// a caller that hands back last frame's pose accumulates the drift. Doing
    /// that here walked a body twelve metres sideways in seven seconds and had
    /// nothing to do with the stance.
    fn tick(rig: &Rig, idle: &mut Idle) -> (Pose, Idled) {
        let mut pose = Pose::rest(rig);
        let idled = idle.drive(rig, &mut pose, 1.0 / 60.0);
        (pose, idled)
    }

    /// How far each foot stands from where it rests, horizontally.
    ///
    /// Horizontal, because that is what a skate IS. A foot settling downward
    /// out of a walk's crouch has moved without sliding, and counting that
    /// would fail a body doing exactly the right thing.
    fn from_home(rig: &Rig, pose: &Pose) -> [f32; 2] {
        let posed = pose.forward(rig);
        let rest = Pose::rest(rig).forward(rig).positions;
        [Limb::HindLeft, Limb::HindRight].map(|limb| {
            let joint = rig.in_zone(Zone::Extremity(limb))[0];
            let (at, home) = (posed.positions[joint], rest[joint]);
            Vec3::new(at.x - home.x, 0.0, at.z - home.z).length()
        })
    }

    #[test]
    fn an_idle_nobody_walked_into_stands_exactly_where_it_used_to() {
        // **The identity anchor** (#276). The stance is an input a caller
        // seeds, not a state the idle invents, so a body that has always been
        // standing must be untouched by the whole mechanism — to the bit, not
        // to a tolerance, because there is no arithmetic in the path for a
        // tolerance to absorb.
        let rig = body(1.75);
        let mut untouched = Idle::seeded(11);
        let mut cleared = Idle::seeded(11);
        cleared.arrive(&rig, &Pose::rest(&rig), &[]);
        for frame in 0..600 {
            let mut one = Pose::rest(&rig);
            let mut two = Pose::rest(&rig);
            untouched.drive(&rig, &mut one, 1.0 / 60.0);
            cleared.drive(&rig, &mut two, 1.0 / 60.0);
            assert_eq!(
                one.rotations, two.rotations,
                "frame {frame}: seeding an empty stance moved a body that was standing"
            );
            assert_eq!(one.translation, two.translation, "frame {frame}");
        }
    }

    #[test]
    fn a_body_that_stops_mid_stride_keeps_the_foot_it_was_standing_on() {
        // The defect itself, at the phase it is worst: at a handoff the legs
        // are at full split and the idle used to drag BOTH feet home on its
        // very first frame. Measured against the ARRIVAL pose, because what
        // must not move is where the foot actually was.
        let rig = body(1.75);
        let (walked, bearing) = walking(&rig, 0.0);
        let arrived = feet(&rig, &walked);

        let mut naive = Idle::seeded(5);
        let mut seeded = Idle::seeded(5);
        seeded.arrive(&rig, &walked, &bearing);

        let (one, _) = tick(&rig, &mut naive);
        let (two, _) = tick(&rig, &mut seeded);

        let dragged = feet(&rig, &one);
        let held = feet(&rig, &two);
        let horizontal = |a: Vec3, b: Vec3| Vec3::new(a.x - b.x, 0.0, a.z - b.z).length();
        let worst_dragged = (0..2)
            .map(|which| horizontal(dragged[which], arrived[which]))
            .fold(0.0f32, f32::max);
        let worst_held = (0..2)
            .map(|which| horizontal(held[which], arrived[which]))
            .fold(0.0f32, f32::max);
        println!(
            "first idle frame: unseeded slid {:.1} mm, seeded slid {:.1} mm",
            worst_dragged * 1000.0,
            worst_held * 1000.0
        );
        assert!(
            worst_held * 10.0 < worst_dragged,
            "a seeded idle slid a planted foot {:.1} mm on its first frame against {:.1} \
             unseeded — the stance is not being kept",
            worst_held * 1000.0,
            worst_dragged * 1000.0
        );
    }

    #[test]
    fn a_foot_only_ever_moves_while_it_is_unloaded() {
        // **The guard that makes the others mean something.** Recovering the
        // stance is only legitimate because a recovering foot is one the body
        // has taken its weight off; a foot that moved while bearing would be
        // the same skate in slower motion. Swept over every stopping phase,
        // because this quantity varied twenty to one when the question was
        // WHEN to stop and there is no reason to trust one phase now.
        let rig = body(1.75);
        for sample in 0..20 {
            let cycle = sample as f32 / 20.0;
            let (walked, bearing) = walking(&rig, cycle);
            let mut idle = Idle::seeded(3);
            idle.arrive(&rig, &walked, &bearing);
            let mut before: Option<[Vec3; 2]> = None;
            for frame in 0..600 {
                let (pose, idled) = tick(&rig, &mut idle);
                let after = feet(&rig, &pose);
                if let (Some(previous), Some(carrying)) = (before, idled.bearing) {
                    let which = usize::from(carrying == Limb::HindRight);
                    // Horizontal only, and against the previous frame: the sway
                    // moves the root under a bearing foot every frame, and
                    // holding it still against that is exactly what
                    // `solve_contact` is there for.
                    let (a, b) = (after[which], previous[which]);
                    let slid = Vec3::new(a.x - b.x, 0.0, a.z - b.z).length();
                    assert!(
                        slid < 0.002,
                        "cycle {cycle:.2} frame {frame}: the foot bearing the body slid \
                         {:.2} mm in one frame",
                        slid * 1000.0
                    );
                }
                before = Some(after);
            }
        }
    }

    #[test]
    fn a_recovering_foot_leaves_the_ground_instead_of_skimming_it() {
        // **Unweighted is not the same as invisible.** Sliding an unweighted
        // foot along the floor is far better than dragging a weighted one and
        // it is still a foot sliding on the floor: the overlands harness caught
        // one travelling 127 mm and rising across a single recovery. A person
        // lifts and places. So a foot on its way home must actually be off the
        // ground while it travels, and this asserts the two together —
        // clearance in the air, and no horizontal travel while it is down.
        let rig = body(1.75);
        let (walked, bearing) = walking(&rig, 0.0);
        let mut idle = Idle::seeded(4);
        idle.arrive(&rig, &walked, &bearing);
        let floor = feet(&rig, &Pose::rest(&rig)).map(|foot| foot.y);

        let mut clearance = 0.0f32;
        let mut skimmed = 0.0f32;
        let mut before: Option<[Vec3; 2]> = None;
        for _ in 0..300 {
            let (pose, _) = tick(&rig, &mut idle);
            let at = feet(&rig, &pose);
            for which in 0..2 {
                let up = at[which].y - floor[which];
                clearance = clearance.max(up);
                if up <= 0.001
                    && let Some(previous) = before
                {
                    let (a, b) = (at[which], previous[which]);
                    skimmed = skimmed.max(Vec3::new(a.x - b.x, 0.0, a.z - b.z).length());
                }
            }
            before = Some(at);
        }
        println!(
            "recovery: {:.1} mm of clearance, worst slide while down {:.2} mm/frame",
            clearance * 1000.0,
            skimmed * 1000.0
        );
        assert!(
            clearance > 0.01,
            "a foot recovering a third of a metre of stance rose only {:.1} mm — it is \
             skimming the floor rather than stepping",
            clearance * 1000.0
        );
        assert!(
            skimmed < 0.002,
            "a foot slid {:.2} mm in one frame while it was on the ground",
            skimmed * 1000.0
        );
    }

    #[test]
    fn a_stance_closes_itself_within_a_few_seconds() {
        // A body that kept its arrival stance for ever would be a worse and
        // longer-lived defect than the one this fixes — in a social space
        // avatars stand about for minutes at a time. It closes through the
        // weight shifts, and deliberately NOT on the leisure schedule, whose
        // `min_shift` is ten seconds and `max_shift` forty.
        let rig = body(1.75);
        for sample in 0..20 {
            let cycle = sample as f32 / 20.0;
            let (walked, bearing) = walking(&rig, cycle);
            let mut idle = Idle::seeded(9);
            idle.arrive(&rig, &walked, &bearing);
            let mut closed = None;
            for frame in 0..600 {
                let (pose, _) = tick(&rig, &mut idle);
                if from_home(&rig, &pose).iter().all(|&out| out < 0.02) {
                    closed = Some(frame);
                    break;
                }
            }
            let frames = closed.unwrap_or_else(|| {
                panic!("cycle {cycle:.2}: the stance had not closed after ten seconds")
            });
            assert!(
                frames < 300,
                "cycle {cycle:.2}: the stance took {:.1} s to close",
                frames as f32 / 60.0
            );
        }
    }

    /// The default beast as built, ears and all: the ears' joints arrive
    /// with the face, not with the skeleton.
    fn beast() -> Rig {
        let record = crate::AvatarRecord::new(
            "Runner",
            crate::Archetype::Animal(crate::animal::named("wolf")),
        );
        crate::Avatar::build_with(
            &record,
            &crate::AvatarConfig {
                atlas: 64,
                ..Default::default()
            },
        )
        .expect("the default quadruped builds")
        .rig
    }

    #[test]
    fn a_standing_beast_flicks_an_ear_and_wags_when_it_fidgets() {
        // #370. A person fidgets by rolling a shoulder, which on four legs
        // twists a planted leg; a beast flicks one ear back and gives a short
        // wag, and between fidgets its ears are still and its tail drifts.
        let rig = beast();
        let ears: Vec<usize> = (0..rig.len())
            .filter(|&joint| rig.joints[joint].role == Role::Spring)
            .filter_map(|tip| rig.joints[tip].parent)
            .collect();
        assert_eq!(ears.len(), 2, "two ears");
        let tail = rig.tail();
        let mut idle = Idle::seeded(7);
        let (mut fidgets, mut flicked, mut still) = (0usize, [0.0f32; 2], 0.0f32);
        let (mut wag, mut drift) = (0.0f32, 0.0f32);
        for _ in 0..40 * 60 {
            let mut pose = Pose::rest(&rig);
            let idled = idle.drive(&rig, &mut pose, 1.0 / 60.0);
            let turned = |joint: usize| pose.rotations[joint].to_axis_angle().1;
            let swung = tail
                .iter()
                .map(|&joint| turned(joint))
                .fold(0.0f32, f32::max);
            if idled.fidgeting {
                fidgets += 1;
                for (flick, &ear) in flicked.iter_mut().zip(&ears) {
                    *flick = flick.max(turned(ear));
                }
                wag = wag.max(swung);
            } else {
                still = still.max(turned(ears[0]).max(turned(ears[1])));
                drift = drift.max(swung);
            }
        }
        assert!(fidgets > 0, "forty seconds standing and no fidget");
        // One ear or the other, by the fidget's own draw.
        assert!(
            flicked[0].max(flicked[1]) > 0.1,
            "the ears turned {flicked:.2?} rad at most fidgeting"
        );
        assert!(still < 1.0e-6, "an ear turned {still} rad between fidgets");
        assert!(
            wag > drift * 2.0,
            "a tail joint turned {wag:.3} rad fidgeting and {drift:.3} drifting"
        );
    }

    #[test]
    fn a_stopped_beast_steps_each_foot_home_once() {
        // #370. A beast that stops with its feet out of place steps each home
        // in turn, and once: a step that left its foot a fraction of a
        // millimetre out stepped it again, eight steps and a sway of the hips
        // each for four feet, and the last foot home after three seconds.
        let rig = beast();
        let mut idle = Idle::seeded(7);
        let mut arrived = Pose::rest(&rig);
        arrived.translation += Vec3::new(0.0, 0.0, 0.05);
        idle.arrive(&rig, &arrived, &rig.ground_contacts());
        assert_eq!(idle.stance.len(), 4, "every foot arrived out of place");
        let (mut stepped, mut was, mut home) = (Vec::new(), None, None);
        for frame in 0..180 {
            let mut pose = Pose::rest(&rig);
            idle.drive(&rig, &mut pose, 1.0 / 60.0);
            if let Some(limb) = idle.stepping
                && was != idle.stepping
            {
                stepped.push((frame, limb));
            }
            was = idle.stepping;
            if home.is_none() && idle.stance.is_empty() {
                home = Some(frame);
            }
        }
        assert_eq!(stepped.len(), 4, "four feet took these steps: {stepped:?}");
        for limb in rig.ground_contacts() {
            assert_eq!(
                stepped.iter().filter(|(_, of)| *of == limb).count(),
                1,
                "{limb:?} in {stepped:?}"
            );
        }
        assert!(
            home.is_some_and(|frame| frame < 120),
            "the feet were home at frame {home:?}, not within two seconds"
        );
    }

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

    /// Poses a body for `seconds` and hands back every frame's joint positions.
    fn run(rig: &Rig, config: IdleConfig, seconds: f32) -> Vec<Vec<Vec3>> {
        let step = 1.0 / 60.0;
        let mut idle = Idle::new(config, 0x1de);
        (0..(seconds / step) as usize)
            .map(|_| {
                let mut pose = Pose::rest(rig);
                idle.drive(rig, &mut pose, step);
                pose.forward(rig).positions
            })
            .collect()
    }

    /// The upper arm's angle off the world's vertical, in radians, worst of
    /// both arms, read off posed joint positions.
    fn arm_splay(rig: &Rig, posed: &[Vec3]) -> f32 {
        [crate::plan::Limb::ForeLeft, crate::plan::Limb::ForeRight]
            .into_iter()
            .filter_map(|limb| rig.limb_chain(limb))
            .map(|[shoulder, elbow, _]| {
                (posed[elbow] - posed[shoulder])
                    .normalize_or(Vec3::NEG_Y)
                    .dot(Vec3::NEG_Y)
                    .clamp(-1.0, 1.0)
                    .det_acos()
            })
            .fold(0.0f32, f32::max)
    }

    #[test]
    fn a_standing_body_hangs_its_arms_instead_of_showing_the_bind_pose() {
        // **#267, the owner's own words: "the arms are in a pose that does
        // not seem relaxed .. that pose seems to be the default and it is a
        // bit awkward."** It was the default — the A-pose the body is
        // modelled in, 50 degrees of splay with a dead-straight elbow — and
        // the idle drew it verbatim, because the carriage the walk keeps
        // under its arm swing was never called by anything standing.
        //
        // The precondition is asserted rather than assumed: on a body whose
        // BIND pose already hangs its arms this test measures nothing, so the
        // rest pose must read splayed for the idle's reading to mean anything.
        let rig = body(1.8);
        let rest = Pose::rest(&rig).forward(&rig).positions;
        let bind = arm_splay(&rig, &rest);
        assert!(
            bind.to_degrees() > 35.0,
            "the bind pose hangs its arms at {:.0} deg — this guard is measuring a body \
             it was not written for",
            bind.to_degrees(),
        );

        // Through the whole schedule — breath, sway, shifts, fidgets — so a
        // fidget's shoulder roll cannot carry the arm back out of its hang
        // unnoticed.
        let frames = run(&rig, IdleConfig::default(), 60.0);
        let worst = frames
            .iter()
            .map(|posed| arm_splay(&rig, posed))
            .fold(0.0f32, f32::max);
        assert!(
            worst.to_degrees() < 25.0,
            "an idle body's arm reached {:.0} deg off vertical against a relaxed hang's \
             ~5-15 — the body is showing its modelling pose (measured 46-55 before #267)",
            worst.to_degrees(),
        );
    }

    #[test]
    fn a_standing_body_does_not_move_its_feet() {
        // **The invariant the whole layer is built around.** What it guards is
        // the contact solve in `drive_on`: without that, a body whose pelvis
        // has moved 39 mm sideways drags its feet 39.5 mm with it, because
        // `plant_feet_of` is a vertical correction and a levelling and was
        // never asked to hold a foot in place.
        //
        // **It does not guard the sway's fore-aft/lateral split**, which is
        // what the comment here used to say. Reintroducing a lateral roll
        // passes this test unchanged, because the solve takes the feet back
        // whatever the roll did. Checked, rather than assumed from the 89 mm
        // the roll cost before the solve existed.
        let rig = body(1.75);
        let rest = Pose::rest(&rig).forward(&rig).positions;
        let contacts: Vec<usize> = rig
            .ground_contacts()
            .into_iter()
            .flat_map(|limb| rig.extremity_joints(limb))
            .collect();
        let mut worst = 0.0f32;
        for frame in run(&rig, IdleConfig::default(), 90.0) {
            for &joint in &contacts {
                worst = worst.max(frame[joint].distance(rest[joint]));
            }
        }
        assert!(
            worst < 0.003,
            "a standing body's feet moved {:.1} mm",
            worst * 1000.0
        );
    }

    #[test]
    fn a_still_body_is_never_still() {
        // The other half of the same idea: feet that do not move on a body that
        // does. A pose held for even a quarter of a second reads as the
        // animation having stopped, which is the single worst thing an idle can
        // do.
        let rig = body(1.75);
        let frames = run(&rig, IdleConfig::default(), 60.0);
        let mut stalled = 0;
        let mut worst_stall = 0;
        for pair in frames.windows(2) {
            let moved = pair[0]
                .iter()
                .zip(&pair[1])
                .map(|(a, b)| a.distance(*b))
                .fold(0.0f32, f32::max);
            // A micrometre a frame is a body that is doing something.
            if moved < 1e-6 {
                stalled += 1;
                worst_stall = worst_stall.max(stalled);
            } else {
                stalled = 0;
            }
        }
        assert!(
            worst_stall < 6,
            "the body held one pose for {worst_stall} frames"
        );
    }

    #[test]
    fn a_smaller_body_breathes_faster_and_both_are_people() {
        // The check `BREATH_PERIODS` is anchored on. A rate in breaths per
        // minute would satisfy the adult and fail the child; a dimensionless
        // period predicts both. Reintroducing the defect means writing a
        // constant period here, which puts the toddler at the adult's 16.
        let idle = Idle::seeded(1);
        let adult = 60.0 / idle.breath_period(&body(1.75));
        let child = 60.0 / idle.breath_period(&body(1.0));
        assert!(
            (12.0..=20.0).contains(&adult),
            "an adult breathed {adult:.1} times a minute"
        );
        assert!(
            (18.0..=30.0).contains(&child),
            "a small child breathed {child:.1} times a minute"
        );
        assert!(child > adult * 1.2, "{child:.1} against {adult:.1}");
    }

    #[test]
    fn the_sway_is_the_pendulum_the_body_actually_is() {
        // Quiet standing is an inverted pendulum about the ankles, so its rate
        // is `sqrt(g/h)/2pi` on the body's own centre of mass — which is why
        // the sub-1 Hz band the literature reports is a consequence here rather
        // than a filter setting. A taller body sways more slowly, exactly as a
        // longer pendulum swings more slowly.
        let idle = Idle::seeded(1);
        let tall = idle.sway_rate(&body(2.1));
        let small = idle.sway_rate(&body(1.0));
        assert!(tall < small, "{tall} against {small}");
        for rate in [tall, idle.sway_rate(&body(1.75)), small] {
            assert!((0.2..1.0).contains(&rate), "swayed at {rate} Hz");
        }
    }

    #[test]
    fn the_body_stays_over_its_own_feet() {
        // A sway that leaves the support polygon is a body falling over, and a
        // weight shift that puts the head outside the outer foot is a lunge.
        //
        // **What holds this is `BEARING_SHARE`, not the counter-lean.** The
        // counter-lean was reintroduced as an experiment and this passed
        // unchanged: at a 39 mm shift the head stays inside either way, and it
        // was a shift three times that size which needed rescuing. The
        // counter-lean earns its place on the shape it makes — shoulders 23 mm
        // where the pelvis is 39 — and that is asserted below rather than here.
        let rig = body(1.75);
        let sole: Vec<f32> = rig
            .ground_contacts()
            .into_iter()
            .flat_map(|limb| rig.extremity_joints(limb))
            .map(|joint| rig.joints[joint].position.x)
            .collect();
        let edge = sole.iter().copied().fold(0.0f32, |a, b| a.max(b.abs()));
        let head = rig.in_zone(Zone::Head)[0];
        let mut furthest = 0.0f32;
        for frame in run(&rig, IdleConfig::default(), 90.0) {
            furthest = furthest.max(frame[head].x.abs());
        }
        assert!(
            furthest < edge,
            "the head reached {:.0} mm across where the feet end at {:.0}",
            furthest * 1000.0,
            edge * 1000.0
        );
    }

    #[test]
    fn the_hip_goes_out_and_the_shoulders_stay_over_the_middle() {
        // The counter-lean's own guard, written after the containment test
        // turned out not to be one: settling onto a leg is a hip pushed out
        // with the trunk brought back over it, not a body sliding sideways in
        // one piece. Reintroducing the defect — dropping the counter-lean —
        // puts the shoulders exactly where the pelvis is and fails here.
        let rig = body(1.75);
        let neck = rig.in_zone(Zone::Neck)[0];
        let girdle = rig.joints[neck].parent.expect("a girdle");
        let root = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .expect("a root");
        let rest = Pose::rest(&rig).forward(&rig).positions;
        let (mut hip, mut shoulders) = (0.0f32, 0.0f32);
        for frame in run(&rig, IdleConfig::default(), 90.0) {
            hip = hip.max((frame[root].x - rest[root].x).abs());
            shoulders = shoulders.max((frame[girdle].x - rest[girdle].x).abs());
        }
        assert!(
            hip > 0.02,
            "the pelvis barely moved: {:.1} mm",
            hip * 1000.0
        );
        assert!(
            shoulders < hip * 0.8,
            "the pelvis reached {:.1} mm across and the shoulders {:.1} — the body slid \
             sideways in one piece",
            hip * 1000.0,
            shoulders * 1000.0
        );
    }

    #[test]
    fn talking_moves_more_than_listening_and_both_still_breathe() {
        // The two variants are the same layers at different settings, which is
        // the whole reason they are parameters: they used to be two more clips
        // to author and blend between. Asserted as an ordering rather than on
        // the numbers, because the numbers are the thing that may be tuned.
        let (talk, listen) = (IdleConfig::talking(), IdleConfig::listening());
        assert!(talk.breath_rate > listen.breath_rate);
        assert!(talk.max_fidget < listen.max_fidget);
        assert!(talk.min_fidget < listen.min_fidget);
        assert!(talk.max_shift <= listen.max_shift);
        // **And neither stops swaying.** A listener goes still, but a body that
        // stops swaying entirely reads as a photograph.
        assert_eq!(talk.sway, listen.sway);
        assert!(listen.sway > 0.0);
    }

    #[test]
    fn the_same_seed_is_the_same_idle_and_a_different_one_is_not() {
        let rig = body(1.75);
        let step = 1.0 / 60.0;
        let sample = |seed: u64| {
            let mut idle = Idle::seeded(seed);
            let mut last = Pose::rest(&rig);
            for _ in 0..3000 {
                last = Pose::rest(&rig);
                idle.drive(&rig, &mut last, step);
            }
            last.forward(&rig).positions
        };
        let once = sample(7);
        assert_eq!(once, sample(7), "a seeded idle must reproduce");
        let apart = once
            .iter()
            .zip(&sample(8))
            .map(|(a, b)| a.distance(*b))
            .fold(0.0f32, f32::max);
        assert!(apart > 1e-4, "two seeds gave the same body: {apart}");
    }
}
