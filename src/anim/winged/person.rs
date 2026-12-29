//! Flight of a person who wears wings: an angel's, a bat's, a fairy's, a
//! machine's.
//!
//! **The same words as everybody's.** A host hands a
//! [`Flight`](super::flight::Flight) and reads a [`Flown`](super::flight::Flown);
//! the clocks and the easing are the ones in [`super::flight`], and what is kept
//! off the ground is kept as in [`super::borne`]. What is here is a build for a
//! body on two legs, the pose it makes, and the way wings behind a back open.
//!
//! **What moves.** It crouches and leaps with the arms thrown up. Beating, it
//! leans well forward, the legs trail bent and sway after the beat, the arms are a
//! little out. A glide lies stretched out on the air with the head up; a dive goes
//! head first, arms along the sides. A flare stands the body up against the air,
//! legs and arms forward, and it lands on both feet and stands.
//!
//! **Standing up, wings open behind the back; lying, over it.** So a stroke turns
//! about the way it flies as the body sees it: the line down the back of one that
//! lies, and more and more the line from back to breast as it stands up. It goes
//! further back than forward, where the arms and the trunk are.

use glam::{Quat, Vec3};

use super::borne::{Flier, Flies, Strokes, damped, held_by, lowest};
use super::flight::{Aloft, Build, CLEAR_REACH, FlightMode, HOVER, LEG_SHARE, smooth};
use crate::anim::driver::Carriage;
use crate::anim::ground::Ground;
use crate::anim::leap::LEG_STIFFNESS;
use crate::anim::person::{
    Arm, ELBOW, LEGS, MOVING, SIDES, Tread, Trunk, arms, bend_leg, either, stand_on,
};
use crate::anim::pose::Pose;
use crate::anim::speed::GRAVITY;
use crate::det::{DetMath, Rot};
use crate::plan::{Limb, Zone};
use crate::rig::{Beat, Rig};

/// How fast the body beats, a second, on somebody this tall, in metres. Provenance: **chosen by render**. Whatever the wings, so that all of
/// them carry alike: quick ones beat several times to one of these ([`quick`]).
const RATE: f32 = 1.5;
const STATURE: f32 = 1.75;
/// Everything eased takes this much longer than on a bird.
const SLOWER: f32 = 1.35;
/// How fast its legs throw it off the ground, in metres a second.
const LIFT_OFF: f32 = 2.6;
/// How far they fold for it, in legs' lengths, at the least and at the most.
const CROUCH: [f32; 2] = [0.14, 0.26];
/// How fast it goes when its beat bobs it least, in metres a second.
const CRUISE: f32 = 9.0;

/// How far a wing beats to either side, in radians, whose own stroke in a leap is
/// as wide as [`SWUNG`]; how far back of straight out it beats about; and how much
/// of the stroke forearm and hand add, later and later in the beat.
const STROKE: f32 = 0.54;
const SWUNG: f32 = 0.42;
const ABOUT: f32 = 0.27;
const FLEX: [[f32; 2]; 2] = [[0.26, 0.11], [0.50, 0.21]];
/// How much of that is a droop: a tip bends down further than it bends up.
const DROOPS: f32 = 0.60;
/// The share of a beat the downstroke takes, and how far the upstroke folds.
const DOWNSTROKE: f32 = 0.52;
const FOLD: f32 = 0.34;
/// How far back a wing goes at the most, where it would meet the other one: on
/// somebody upright, whose wings come round behind the back, and lying.
const MEETS: [f32; 2] = [0.66, 0.84];
/// Between which leans the way of a stroke turns with the body, in radians.
const LIES: [f32; 2] = [0.78, 1.45];
/// How far forward one goes at the most, where the trunk and the arms are: an arm's
/// and an insect's.
const LOWEST: [f32; 2] = [0.08, 0.02];
/// How far less that is at the most, for a broad back behind the wings' roots.
const BACK: f32 = 0.24;
/// How far a glide holds them over straight out, in radians, and how far a dive
/// leaves them open.
const DIHEDRAL: f32 = 0.10;
const DIVE: f32 = 0.36;
/// How far a dive sweeps them back toward the feet and holds them up, and how far
/// forward a flare brings them, in radians.
const STOOPS: [f32; 2] = [0.42, 0.16];
const BRAKES: f32 = 0.30;
/// How far a wing turns its front edge down on its way down, in radians.
const TWISTS: f32 = 0.20;
/// How far the tip of an open wing points up from straight out, in the wing's own
/// plane: an arm's hand, an insect's fore wing and its hind one, in radians.
const POINTS: f32 = 0.02;
const FORE: f32 = 0.52;
const HIND: f32 = -0.30;

/// How far the body leans forward against whatever carries it, in radians: as the
/// legs push, climbing away, beating, gliding, soaring, diving, and stood up
/// against the air. Provenance: **chosen by render**, on a host that noses a climb
/// up by 0.15 to 0.35, a glide down by 0.2 and a dive by 1.05.
const LEANS: [f32; 7] = [0.62, 0.80, 0.98, 1.30, 1.22, 1.48, -0.22];
/// How much more upright one with quick wings hangs under them, and how much more
/// one that hardly moves.
const HANGS: f32 = 0.26;
const HOVERS: f32 = 0.30;
/// How long it takes to lean, to throw itself forward off the ground, and to stand
/// up in a flare, in seconds.
const TIPS: f32 = 0.24;
const THROWS: f32 = 0.15;
const STANDS_UP: f32 = 0.17;

/// How far a beat heaves the body, as a share of its height, and nods it.
const HEAVE: f32 = 0.030;
const NOD: f32 = 0.05;

/// How fast cloth streams out behind rather than hangs down, in metres a second.
const STREAMS: f32 = 3.2;

/// How long after a takeoff began the arms are up, and how long they take to come
/// down, in seconds.
const THROWN: [f32; 2] = [0.30, 0.45];

/// What only a person in the air has.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Held {
    /// How far it lies stretched out as in a glide, `0..1`, and how fast that goes.
    stretched: [f32; 2],
    /// How far it dives.
    dives: [f32; 2],
    /// How far its loose cloth streams.
    streams: f32,
    /// How much longer the arms stay thrown up from the push, in seconds, whatever
    /// it goes over to meanwhile.
    thrown: f32,
}

/// One wing on a person's back, and what opens it.
#[derive(Clone, Copy, Debug)]
struct Wing {
    root: usize,
    elbow: usize,
    wrist: usize,
    side: f32,
    /// Whether the last joint is an insect's hind wing, on the back like the fore
    /// one, and not the hand at the end of an arm.
    paired: bool,
    beat: Beat,
    /// How far it is swept back from straight out, and how much of that its outer
    /// half gives up again, in radians.
    back: f32,
    gives: f32,
    /// How far in its own plane root, elbow and wrist turn up until it is open.
    opens: [f32; 3],
    /// How far in that plane it can be turned up before it is over the back.
    room: f32,
}

impl Wing {
    fn all(rig: &Rig) -> Vec<Self> {
        let beating = |joint: usize| {
            rig.moving
                .iter()
                .filter(move |own| own.joint == joint)
                .find_map(|own| own.beat)
        };
        let mut all: Vec<Self> = Vec::with_capacity(2);
        for own in &rig.moving {
            let root = own.joint;
            let Some(beat) = own.beat.filter(|_| rig.joints[root].zone == Zone::Chest) else {
                continue;
            };
            if rig.joints[root]
                .parent
                .is_some_and(|up| beating(up).is_some())
                || all.iter().any(|wing| wing.root == root)
            {
                continue;
            }
            let child = |of: usize, nth: usize| {
                (of + 1..rig.len())
                    .filter(|&joint| rig.joints[joint].parent == Some(of))
                    .nth(nth)
            };
            let Some(elbow) = child(root, 0) else {
                continue;
            };
            let (wrist, paired) = match (child(root, 1), child(elbow, 0)) {
                (Some(hind), _) => (hind, true),
                (None, Some(hand)) => (hand, false),
                (None, None) => continue,
            };
            let mut wing = Self {
                root,
                elbow,
                wrist,
                side: if rig.joints[root].position.x >= 0.0 {
                    1.0
                } else {
                    -1.0
                },
                paired,
                beat,
                back: 0.0,
                gives: 0.0,
                opens: [0.0; 3],
                room: f32::MAX,
            };
            wing.measure(rig);
            all.push(wing);
        }
        all
    }

    /// Reads off how it was built what it takes to open it.
    fn measure(&mut self, rig: &Rig) {
        let at = |joint: usize| rig.joints[joint].position;
        let tips = rig.flies.as_ref().map_or(&[][..], |flies| &flies.tips);
        // The point furthest out that one of these joints holds.
        let far = |of: &[usize], or: usize| {
            tips.iter()
                .filter(|(joint, _)| of.contains(joint))
                .map(|&(_, at)| at)
                .max_by(|a, b| (a.x * self.side).total_cmp(&(b.x * self.side)))
                .unwrap_or_else(|| at(or))
        };
        let back = |run: Vec3| (-run.z).det_atan2((run.x * self.side).max(1e-3));
        let heads = |run: Vec3| run.y.det_atan2((run.x * self.side).max(1e-3));
        if self.paired {
            let fore = far(&[self.root, self.elbow], self.elbow) - at(self.root);
            let hind = far(&[self.wrist], self.wrist) - at(self.wrist);
            self.back = back(fore);
            // Down from upright and up from hanging, and never further shut.
            let down = (FORE - heads(fore)).clamp(-1.2, 0.0);
            let up = (HIND - heads(hind)).clamp(0.0, 1.0);
            self.opens = [down, 0.0, up - down];
        } else {
            let arm = at(self.wrist) - at(self.root);
            let hand = far(&[self.wrist], self.wrist) - at(self.wrist);
            self.back = back(arm);
            self.gives = self.back - back(hand);
            let up = (POINTS - heads(hand)).clamp(-0.3, 1.3);
            self.opens = [0.0, 0.14 * up, 0.86 * up];
            // The top of its arch, turned up, comes over the back first.
            let top = tips
                .iter()
                .filter(|(joint, _)| [self.root, self.elbow].contains(joint))
                .map(|&(_, to)| heads(to - at(self.root)))
                .fold(0.0, f32::max);
            self.room = (std::f32::consts::FRAC_PI_2 - top - self.opens[1]).max(0.1);
        }
    }

    /// How many of its own strokes go to one of the body's: more than one on wings
    /// that are quicker than an arm.
    fn quick(&self, rate: f32) -> f32 {
        if self.paired {
            (self.beat.rate / rate.max(1e-3)).round().max(1.0)
        } else {
            1.0
        }
    }
}

/// [`Wing::quick`] of the wings on any back, `1` where there are none.
pub(super) fn quick(rig: &Rig) -> f32 {
    let rate = rig.wingbeat().unwrap_or(RATE);
    Wing::all(rig).first().map_or(1.0, |wing| wing.quick(rate))
}

/// `angle` as it is, and from `soft` before `most` on ever nearer that.
fn short_of(angle: f32, most: f32, soft: f32) -> f32 {
    let past = angle - (most - soft);
    if past <= 0.0 {
        angle
    } else {
        most - soft * (-past / soft).det_exp()
    }
}

/// How often somebody `tall` metres high beats their wings, a second.
pub(crate) fn beats(tall: f32) -> f32 {
    RATE * (tall / STATURE)
        .max(1e-3)
        .det_powf(super::flight::RATE_EXPONENT)
}

/// Poses the wings on a person's back at `strokes`. What stood on their joints is
/// replaced.
pub(super) fn write(rig: &Rig, pose: &mut Pose, strokes: &Strokes) {
    let rate = rig.wingbeat().unwrap_or(RATE);
    // Off the back first, and then wide.
    let off = smooth(strokes.extension / 0.4);
    let wide = smooth(strokes.extension);
    let lean = strokes.lean.clamp(LIES[0], LIES[1]);
    let meets = MEETS[0] + (MEETS[1] - MEETS[0]) * (lean - LIES[0]) / (LIES[1] - LIES[0]);
    let about = Vec3::new(0.0, lean.det_sin(), lean.det_cos());
    let back = rig.flies.as_ref().and_then(|flies| flies.back);
    let back = back.unwrap_or(0.0);
    for wing in Wing::all(rig) {
        let side = wing.side;
        let quick = wing.quick(rate);
        let beat = |late: f32| {
            if quick > 1.0 {
                strokes.quick(quick, late)
            } else {
                strokes.beat(late)
            }
        };
        let far = STROKE * wing.beat.swing / SWUNG;
        let middle = far * (ABOUT / STROKE) * strokes.wide().min(1.0);
        let up = strokes.raise[usize::from(side < 0.0)] + middle + far * beat(0.0);
        let lowest = LOWEST[usize::from(wing.paired)] - back;
        let most = meets.min(wing.room / about.z);
        let up = -off * short_of(-short_of(up, most, 0.35), lowest, 0.2);
        let far = off * far;
        let twist = if quick > 1.0 {
            0.0
        } else {
            TWISTS * off * strokes.turning()
        };
        let opened = Rot::y(-side * wing.back * off);
        let shut = opened.conjugate();
        let over = |angle: f32| Rot::axis_angle(about * side, angle);
        let plane = |angle: f32| Rot::z(side * angle);
        let flat = |share: f32| Rot::y(side * wing.gives * share * off);
        let [root, elbow, wrist] = wing.opens.map(|angle| angle * wide);
        let turns = if wing.paired {
            [
                over(up) * plane(root + strokes.sweep) * opened,
                Quat::IDENTITY,
                shut * over(0.35 * far * beat(0.14)) * plane(wrist) * opened,
            ]
        } else {
            let droops = DROOPS * strokes.wide().min(1.0);
            let [fore, hand] = FLEX.map(|[share, late]| share * far * (beat(late) - droops));
            [
                over(up) * Rot::x(twist) * plane(root + strokes.sweep) * opened,
                shut * over(fore) * plane(elbow) * flat(0.4) * opened,
                shut * over(hand) * plane(wrist) * flat(0.4) * opened,
            ]
        };
        for (joint, turn) in [wing.root, wing.elbow, wing.wrist].into_iter().zip(turns) {
            if let Some(rotation) = pose.rotations.get_mut(joint) {
                *rotation = turn.normalize();
            }
        }
    }
}

impl Build {
    /// What a flight reads of a person.
    pub(super) fn person(rig: &Rig) -> Option<Self> {
        let rate = rig.flies.as_ref()?.rate?;
        let hips = rig.joints.iter().find(|joint| joint.parent.is_none())?;
        let size = (rig.extent() / STATURE).max(1e-3);
        let leg = crate::anim::speed::leg_of(rig).max(1e-3);
        let legs = LEG_SHARE * LIFT_OFF * size.sqrt();
        let half_period = std::f32::consts::PI * (leg / (LEG_STIFFNESS * GRAVITY)).sqrt();
        let folds = CROUCH[1] * leg;
        let crouch = (2.0 * legs * half_period / std::f32::consts::PI)
            .max(CROUCH[0] * leg)
            .min(folds);
        let push = (std::f32::consts::FRAC_PI_2 * crouch / legs.max(1e-3)).max(0.14);
        let height = rig.extent();
        let hover = HOVER * height * (1.0 + CLEAR_REACH);
        Some(Self {
            flaps: true,
            given: false,
            feathered: false,
            early: true,
            rate,
            width: STROKE,
            fold: FOLD,
            downstroke: DOWNSTROKE,
            sweep: 0.10,
            dihedral: DIHEDRAL,
            dive: DIVE,
            heave: HEAVE * height,
            pitch: NOD,
            cruise: CRUISE * size.sqrt(),
            raised: 0.0,
            pivot: Vec3::new(0.0, 0.5 * height, hips.position.z),
            leg,
            push,
            crouch,
            folds,
            height,
            belly: hips.position.y,
            hover,
            legs: std::f32::consts::FRAC_PI_2 * crouch / push,
            slower: SLOWER,
            least: 0.5,
            rears: 1.0,
            glides_on: 1.0,
            settles: 0.8,
        })
    }
}

impl Aloft {
    /// What of a step only a person takes: how far it leans, how far it is stretched
    /// out, and how its cloth streams.
    pub(super) fn step_person(
        &mut self,
        rig: &Rig,
        build: &Build,
        pushed: Option<f32>,
        speed: f32,
        delta: f32,
    ) {
        let [push, climb, flap, glide, soar, dive, flare] = LEANS;
        let quick = Wing::all(rig)
            .iter()
            .any(|wing| wing.quick(build.rate) > 1.0);
        let hangs = if quick { HANGS } else { 0.0 } + HOVERS * smooth(1.6 * self.slow - 0.8);
        let (lean, stretched, dives) = match self.mode {
            FlightMode::Takeoff if pushed.is_some() => (push, 0.0, 0.0),
            FlightMode::Takeoff => (climb - 0.5 * hangs, 0.15, 0.0),
            FlightMode::Flap => (flap - hangs, 0.2, 0.0),
            FlightMode::Glide => (glide, 1.0, 0.0),
            FlightMode::Soar => (soar, 1.0, 0.0),
            FlightMode::Dive => (dive, 1.0, 1.0),
            FlightMode::Flare => (glide + (flare - glide) * smooth(3.0 * self.flare), 0.0, 0.0),
            FlightMode::Land if self.landing.is_none() => (0.5 * flare, 0.0, 0.0),
            FlightMode::Land => (0.0, 0.0, 0.0),
        };
        let lean = match pushed {
            Some(through) if through <= 0.0 => 0.0,
            _ => lean,
        };
        let stands = matches!(self.mode, FlightMode::Flare | FlightMode::Land);
        let omega = 2.0
            / if stands {
                STANDS_UP
            } else if pushed.is_some() {
                THROWS
            } else {
                TIPS
            };
        damped(&mut self.nose, &mut self.nosing, lean, omega, delta);
        for (own, to) in [
            (&mut self.held.stretched, stretched),
            (&mut self.held.dives, dives),
        ] {
            let [value, speed] = own;
            damped(value, speed, to, 2.0 / TIPS, delta);
        }
        damped(
            &mut self.reaches,
            &mut self.reaching,
            self.flare,
            2.0 / 0.14,
            delta,
        );
        let streams = if self.landing.is_some() || pushed.is_some() {
            0.0
        } else {
            let fast = speed / (STREAMS * (build.height / 1.75).sqrt());
            fast * fast / (1.0 + fast * fast)
        };
        self.held.thrown = if pushed.is_some() {
            THROWN[0] + THROWN[1] - self.in_mode
        } else {
            (self.held.thrown - delta).max(0.0)
        };
        let left = (-delta / 0.18).det_exp();
        self.held.streams = streams + (self.held.streams - streams) * left;
        self.was[1] += delta * self.rate * self.pace;
        if self.first && self.phase >= 0.5 {
            self.first = false;
        }
    }

    /// How far cloth streams, and which way the body lies: what its wings and its
    /// clothes are posed by besides the stroke.
    pub(super) fn person_strokes(&self, build: &Build, lift: [f32; 2]) -> Strokes {
        let own = self.strokes(build, lift);
        let dives = self.held.dives[0];
        let brakes = self.reaches.clamp(0.0, 1.0);
        Strokes {
            lean: self.nose,
            streams: self.held.streams,
            wave: 0.0,
            reach: 0.0,
            // Swept back and up in a stoop, and brought round before the body
            // against the air.
            sweep: own.sweep - STOOPS[0] * dives,
            raise: own
                .raise
                .map(|raise| raise + STOOPS[1] * dives - BRAKES * brakes),
            ..own
        }
    }

    /// Poses this frame onto `pose`, which starts at rest: [`Aloft::pose`] of a
    /// person.
    pub(super) fn pose_person<F>(
        &mut self,
        rig: &Rig,
        pose: &mut Pose,
        ground: &F,
        carriage: Carriage,
    ) where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let Some(build) = Build::person(rig) else {
            return;
        };
        let [stretched, dives] = [self.held.stretched[0], self.held.dives[0]];
        let [_, _, nod, heave] = self.stroke(&build);
        let flare = self.reaches.clamp(0.0, 1.0);
        let borne = smooth(self.planted);
        let free = 1.0 - borne;
        // Crouched for the push, or taking up a landing.
        let bent = ((-self.offset).max(0.0) / build.leg).min(0.5);
        // The beat as limbs follow it, one let go of included.
        let [was, held] = [self.was[0] * self.left, self.was[1]];
        let width = self.width / build.width;
        let beating = (width + was).clamp(0.0, 1.3) * free;
        let sways = |late: f32| {
            let round =
                |phase: f32| ((phase - late).rem_euclid(1.0) * std::f32::consts::TAU).det_sin();
            (width * round(self.phase) + was * round(held)).clamp(-1.3, 1.3) * free
        };

        // The trunk, and the head that looks where it goes.
        let lean = self.nose - nod - self.residue[2] * self.left;
        let prone = smooth(self.nose / 1.3);
        let arch = prone * (0.16 - 0.08 * dives);
        let looks = (self.nose * 0.62).clamp(-0.2, 0.86) * (1.0 - 0.62 * dives);
        let into = self.rudder * free;
        let hips = lean + bent * 1.15;
        let chest = lean - arch + bent * 2.1;
        Trunk {
            hips: Rot::x(hips) * Rot::y(0.25 * into),
            chest: Rot::x(chest) * Rot::y(0.8 * into),
            head: Rot::x(chest - looks - bent * 1.5) * Rot::y(2.0 * into),
            bent: [0.30, 0.68],
        }
        .apply(rig, pose);
        let root = rig
            .joints
            .iter()
            .position(|joint| joint.parent.is_none())
            .unwrap_or(0);
        let from = rig.joints[root].position;
        let arm = build.pivot - from;
        pose.translation += (arm - Rot::x(self.nose) * arm) * free;
        pose.translation.z -= (-self.offset).max(0.0) * 0.42 * borne;

        // The arms.
        let crouched = (bent / 0.20).min(1.0) * borne;
        let thrown = free * smooth(self.held.thrown / THROWN[1]);
        let lies = Rot::x(chest);
        let each = [0, 1].map(|at| {
            let small = 1.0 + 0.08 * SIDES[at];
            // Beating; gliding; diving; flaring.
            let flap = [0.10 + 0.10 * sways(0.30), 0.36, 0.62];
            let glide = [0.05, 0.52, 0.20];
            let dive = [-0.02, 0.10, 0.12];
            let brake = [0.62, 0.62, 0.55];
            let to: [f32; 3] = std::array::from_fn(|k| {
                let along = flap[k] + (glide[k] - flap[k]) * stretched;
                let along = along + (dive[k] - along) * dives;
                let along = along + (brake[k] - along) * flare;
                along * free
            });
            Arm {
                swing: to[0] * small + 1.35 * thrown - 0.75 * crouched,
                out: to[1] * small + 0.30 * thrown + 0.12 * crouched,
                elbow: ELBOW * borne + to[2] + 0.25 * thrown + 0.30 * crouched,
                shrug: 0.05 * free * (1.0 - dives),
                reach: 0.0,
                wrist: 0.06 * free,
            }
        });
        arms(rig, pose, lies, each);
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            crate::anim::hands::open(rig, pose, limb, 0.45 * free);
        }

        // The legs: thigh forward, knee, toes pointed.
        for (at, limb) in LEGS.into_iter().enumerate() {
            let Some([hip, knee, ankle]) = rig.limb_chain(limb) else {
                continue;
            };
            let first = at == 0;
            let sway = sways(0.42 + if first { 0.0 } else { 0.07 });
            let flap = if first {
                [0.26, 0.40, 0.62]
            } else {
                [0.40, 0.78, 0.70]
            };
            let glide = if first {
                [0.00, 0.14, 0.80]
            } else {
                [0.05, 0.30, 0.80]
            };
            let brake = if first {
                [0.92, 0.62, 0.10]
            } else {
                [0.66, 0.70, 0.25]
            };
            let to: [f32; 3] = std::array::from_fn(|k| {
                let along = flap[k] + (glide[k] - flap[k]) * stretched;
                let along = along * (1.0 - 0.5 * dives * f32::from(u8::from(k < 2)));
                along + (brake[k] - along) * flare
            });
            let thigh = to[0] + 0.09 * sway;
            let shin = to[1] + 0.10 * (beating + sway);
            pose.rotations[hip] = Rot::x(-thigh) * Rot::z(-0.035 * SIDES[at] * (1.0 - flare));
            pose.rotations[knee] = Rot::x(shin);
            pose.rotations[ankle] = Rot::x(to[2]);
        }

        let carried = match carriage {
            Carriage::Own => self.height,
            Carriage::Chassis => 0.0,
        };
        pose.translation.y += heave + self.residue[3] * self.heave_left + self.offset + carried;
        self.stand_person(rig, pose, ground);
        let lift = self.clear_wings(rig, pose, ground, &build);
        self.shown = Some(self.person_strokes(&build, lift));
    }

    /// Its feet on the ground, as far as they are held to it, and none of them under
    /// it.
    fn stand_person<F>(&self, rig: &Rig, pose: &mut Pose, ground: &F)
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        if self.planted > 0.0 {
            let pushing = self.mode == FlightMode::Takeoff;
            let long = crate::anim::speed::leg_of(rig).max(1e-3);
            let treads = [0, 1].map(|leg| {
                let home = crate::anim::gait::home_of(rig, LEGS[leg]).unwrap_or(Vec3::ZERO);
                let ahead = if leg == 0 { 1.0 } else { -1.0 };
                let apart = if pushing {
                    1.0
                } else {
                    1.0 - smooth(self.in_mode / 0.5)
                };
                let mut at = home
                    + Vec3::new(SIDES[leg] * 0.022, 0.0, ahead * 0.030) * (long / 0.85) * apart;
                let mut up = Vec3::Y;
                if let Some(beneath) = ground(at) {
                    up = beneath.normal.normalize_or(Vec3::Y);
                    at.y += beneath.position.y;
                }
                // The heels leave the ground last of all.
                let pitch = if pushing {
                    let through = 1.0 + (self.offset / (CROUCH[1] * long)).clamp(-1.0, 0.0);
                    -0.75 * smooth((through - 0.6) / 0.4)
                } else {
                    0.0
                };
                Tread {
                    leg,
                    at,
                    up,
                    yaw: SIDES[leg] * 0.05,
                    pitch,
                    toes: -pitch,
                    down: true,
                    soft: 0.0,
                    plan: at,
                }
            });
            let mut stood = pose.clone();
            stand_on(rig, &mut stood, &treads, MOVING, |need, _| {
                need.map_or(0.0, |need| either(need, 0.0, MOVING.soft))
            });
            let weight = smooth(self.planted);
            let dropped = stood.translation - pose.translation;
            pose.translation += dropped * weight;
            for (joint, (rotation, held)) in
                pose.rotations.iter_mut().zip(&stood.rotations).enumerate()
            {
                if matches!(
                    rig.joints[joint].zone,
                    Zone::UpperLimb(limb) | Zone::LowerLimb(limb) | Zone::Extremity(limb)
                        if !limb.is_fore()
                ) {
                    *rotation = crate::det::slerp(*rotation, *held, weight);
                }
            }
        }
        if matches!(self.mode, FlightMode::Flare | FlightMode::Land) {
            self.give(rig, pose, ground);
        }
        pose.translation.y += self.sunk(rig, pose, ground) * self.grounding;
    }

    /// Bends each leg as far as its foot would go into the ground, so that a body
    /// that comes down goes on down over its feet, and does not stop at them.
    fn give<F>(&self, rig: &Rig, pose: &mut Pose, ground: &F)
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let low = rig.flies.as_ref().map_or(&[][..], |flies| &flies.low);
        let posed = pose.forward(rig);
        for limb in LEGS {
            let Some(chain) = rig.limb_chain(limb) else {
                continue;
            };
            let short = low
                .iter()
                .filter(|(joint, _)| rig.joints[*joint].zone == Zone::Extremity(limb))
                .filter_map(|&(joint, rests)| {
                    let at = rig.carried(&posed, joint, rests);
                    ground(at).map(|below| below.position.y + rests.y.min(0.0) - at.y)
                })
                .fold(0.0f32, f32::max);
            if short <= 0.0 {
                continue;
            }
            let [hip, knee, ankle] = chain.map(|joint| posed.positions[joint]);
            let to = ankle + Vec3::Y * short * self.grounding;
            // The knee goes on pointing the way it does, and of a straight leg ahead.
            let way = (ankle - hip).normalize_or(Vec3::NEG_Y);
            let out = (knee - hip) - way * (knee - hip).dot(way);
            let front = out + posed.rotations[chain[0]] * Vec3::Z * 1e-3;
            let reach = rig.limb_reach(limb).unwrap_or(0.0);
            bend_leg(rig, pose, chain, to, front, reach, 0.0);
            let [_, knee, ankle] = chain;
            let shank = pose.forward_to(rig, &[knee]).rotations[knee];
            pose.rotations[ankle] = (shank.inverse() * posed.rotations[ankle]).normalize();
        }
    }
}

/// Says of a person who is built, `tall` metres high, how they fly
/// ([`Rig::flies`]), if they wear wings.
pub(crate) fn fledge(avatar: &mut crate::Avatar, tall: f32) {
    let wings = Wing::all(&avatar.rig);
    if wings.is_empty() {
        return;
    }
    let back = Some(stands_out(avatar, &wings[0])).filter(|&back| back > 0.0);
    let ways = [Vec3::X, Vec3::Y, Vec3::NEG_Y, Vec3::NEG_Z];
    let mut tips = Vec::with_capacity(24);
    for wing in wings {
        let mut far = [[None::<(f32, Vec3)>; 4]; 3];
        let own = [wing.root, wing.elbow, wing.wrist];
        for drawn in &avatar.meshes {
            for (at, holds) in drawn.mesh.positions.iter().zip(&drawn.mesh.skin) {
                let Some(joint) = held_by(holds) else {
                    continue;
                };
                let Some(link) = own.iter().position(|&own| own == joint) else {
                    continue;
                };
                for (most, way) in far[link].iter_mut().zip(ways) {
                    let way = Vec3::new(way.x * wing.side, way.y, way.z);
                    let out = way.dot(*at);
                    if most.is_none_or(|(was, _)| out > was) {
                        *most = Some((out, *at));
                    }
                }
            }
        }
        for (joint, far) in own.into_iter().zip(far) {
            for (_, at) in far.into_iter().flatten() {
                if !tips.contains(&(joint, at)) {
                    tips.push((joint, at));
                }
            }
        }
    }
    let low = lowest(avatar);
    avatar.rig.flies = Some(Flies {
        by: Flier::Person,
        tips,
        low,
        rate: Some(beats(tall)),
        back,
    });
}

/// How far up over straight out a wing has to stay to lie on the back and not in it,
/// in radians.
fn stands_out(avatar: &crate::Avatar, wing: &Wing) -> f32 {
    let rig = &avatar.rig;
    let size = rig.extent() / STATURE;
    let root = rig.joints[wing.root].position;
    let trunk = |joint: usize| {
        let own = &rig.joints[joint];
        own.node.is_some() && matches!(own.zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest)
    };
    let drawn = avatar.meshes.iter();
    drawn
        .flat_map(|drawn| drawn.mesh.positions.iter().zip(&drawn.mesh.skin))
        .filter(|(at, _)| {
            let below = (root.y - at.y) / size;
            (-0.05..0.30).contains(&below) && (0.09..0.18).contains(&(at.x.abs() / size))
        })
        .filter(|(_, holds)| held_by(holds).is_some_and(trunk))
        .map(|(at, _)| (root.z - at.z).det_atan2(at.x.abs()))
        .fold(0.0, f32::max)
        .min(BACK)
}
