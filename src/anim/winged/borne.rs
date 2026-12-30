//! Flight on four legs: a griffin, a pegasus, a dragon, a fox that wears wings,
//! and the dragon that has none and swims through the air.
//!
//! **The same words as a bird's.** A host hands a [`Flight`](super::flight::Flight)
//! and reads a [`Flown`](super::flight::Flown), and the clocks, the easing, the
//! handing on and the following of a host's beat are the ones in
//! [`super::flight`]: what is here is a build for such a body and the pose it
//! makes of the same numbers.
//!
//! **It stays a beast.** [`Rig::wings`] is a body's whose fore limbs *are* its
//! wings, and says how it stands, perches and gestures. A four-legged one has
//! wings on its back as well as its legs, so it has none there, and
//! [`Rig::flies`] says that it flies.
//!
//! **What moves.** It crouches, rears and leaps off its hind legs while the wings
//! open out of the fold; the trunk heaves against the beat; paws are drawn up
//! under the breast and the hind legs trail, where hooves gallop on, slowly; a
//! dive holds the wings half folded; a flare tips the body up, turns the wings
//! against the air and reaches down with the hind legs, which land first. One
//! without wings winds in a wave from its head to its tail's tip.

use glam::{Quat, Vec3};

use super::flight::{Aloft, Build, CLEAR_REACH, HOVER, LEG_SHARE, RELEASE, smooth};
use crate::anim::driver::Carriage;
use crate::anim::ground::{FootingConfig, Ground, plant_feet_of, solve_contact};
use crate::anim::leap::LEG_STIFFNESS;
use crate::anim::pose::Pose;
use crate::anim::speed::GRAVITY;
use crate::det::{self, DetMath, Rot};
use crate::plan::{FootKind, Limb, WingedFamily, Zone};
use crate::rig::Rig;
use crate::wing::Kinship;

/// How a body flies ([`Rig::flier`], [`crate::AvatarRecord::flier`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Flier {
    /// On its fore limbs, as a bird: a body with [`Rig::wings`].
    Bird,
    /// On its fore limbs, as a bat.
    Bat,
    /// On the skin between its limbs, and without beating.
    Glider,
    /// On four legs, with wings on its back.
    Beast,
    /// On four legs and without wings: it winds through the air.
    Winding,
    /// A person, with wings on their back.
    Person,
    /// An insect: it stands in the air as easily as it goes through it.
    Insect,
}

impl Flier {
    /// One of the three whose limbs are its wings.
    #[must_use]
    pub fn of(family: WingedFamily) -> Self {
        match family {
            WingedFamily::Bird => Self::Bird,
            WingedFamily::Bat => Self::Bat,
            WingedFamily::Glider => Self::Glider,
        }
    }

    /// Whether it beats its way up: all but a glider do, and one that winds beats
    /// with its whole body.
    #[must_use]
    pub fn flaps(self) -> bool {
        self != Self::Glider
    }

    /// Whether it stands, walks and gestures as a beast when it is not in the air.
    #[must_use]
    pub fn is_beast(self) -> bool {
        matches!(self, Self::Beast | Self::Winding)
    }

    /// Whether it stands itself up against the air in a flare: whatever carries it
    /// stays level then, where it noses a bird up.
    #[must_use]
    pub fn rears(self) -> bool {
        matches!(
            self,
            Self::Beast | Self::Winding | Self::Person | Self::Insect
        )
    }
}

/// That a body with legs for its legs and arms or legs before them flies, and what
/// of the wings on its back the pose has to know: [`Rig::flies`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Flies {
    /// How.
    pub by: Flier,
    /// The points its wings reach furthest with, each with the joint that holds
    /// it, as the body rests: what a stroke is kept off the ground by.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub tips: Vec<(usize, Vec3)>,
    /// The points of its feet, claws and all, and of its tail that would go into
    /// the ground first: what it is kept on top of it by.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub low: Vec<(usize, Vec3)>,
    /// How many beats a second a person flies at, who has no bones to tell it by.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub rate: Option<f32>,
    /// How far a person's wings stay up over straight out, for the back that stands
    /// out behind their roots, in radians.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub back: Option<f32>,
}

/// How large a flier is, for whoever carries it through the air: metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightSize {
    /// From its hips to its shoulders.
    pub trunk: f32,
    /// How high it stands: a bird to the top of its head, a beast to the top of
    /// its back.
    pub stand: f32,
    /// From tip to tip with its wings open. `None` on a rig whose wings are not
    /// grown yet, which come with the mesh, and on one that has none.
    pub span: Option<f32>,
}

/// Where the wings on a back are in their stroke, and how far a winding body
/// winds: what [`Rig::stir`] poses them by in a flight a host flies, in place of
/// the strokes a leap has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strokes {
    /// How far the wings are open, `0` folded to `1`.
    pub extension: f32,
    /// How wide they beat, against their own full stroke.
    pub width: f32,
    /// Where in the beat they are, in beats: `0` the top of the downstroke.
    pub phase: f32,
    /// The share of a beat the downstroke takes.
    pub downstroke: f32,
    /// Whether this is the first beat of a takeoff, which rises out of the fold.
    pub first: bool,
    /// How far each wing is raised over where it beats about, left and right, in
    /// radians.
    pub raise: [f32; 2],
    /// How far they are swept forward, in radians.
    pub sweep: f32,
    /// How far their front edge is turned up against the air, in radians.
    pub reach: f32,
    /// The width and the place of a stroke that was let go of, and how much of it
    /// is left.
    pub let_go: [f32; 3],
    /// How far one that winds does, against its own full wave.
    pub wave: f32,
    /// How far a person leans forward, in radians: which way their wings beat.
    pub lean: f32,
    /// How far the wind of the flight has their loose cloth, `0` hanging down to
    /// `1` streaming out behind.
    pub streams: f32,
}

/// How fast it beats, a second, standing [`STAND`] at the withers, winged and
/// winding. By the mass of the body as a bird's does. Provenance: **chosen by
/// render**: a horse-sized dragon a little under one and a half, a cat-sized one
/// between four and five.
const RATE: [f32; 2] = [1.38, 0.60];
const STAND: f32 = 1.45;

/// Everything a bird does by its size and one on four legs does a little slower:
/// the time its limbs, its trunk and its wings take, against a bird's.
const SLOWER: f32 = 1.7;

/// How far an upstroke folds the wing, the downstroke's share of the beat, and how
/// far it sweeps, in radians. Provenance: **chosen by render**.
const FOLD: f32 = 0.30;
const DOWNSTROKE: f32 = 0.54;
const SWEEP: f32 = 0.16;
/// How far a glide holds the wings over the stroke's middle, in radians, and how
/// far a dive leaves them open.
const DIHEDRAL: f32 = 0.06;
const DIVE: f32 = 0.52;
/// How far the trunk goes up and down with a beat, in withers' heights, and how far
/// it nods, in radians; and how much of both is left at a cruise. Provenance:
/// **chosen by render**: less, and the wings beat beside a body that hangs.
const HEAVE: f32 = 0.085;
const NOD: f32 = 0.045;
const LEAST_BOB: f32 = 0.55;
/// How fast it goes when its beat bobs it least, in metres a second at [`STAND`].
const CRUISE: f32 = 11.0;
/// How fast it leaves the ground at [`STAND`], in metres a second.
const LIFT_OFF: f32 = 3.4;
/// How far its hind legs fold as it crouches, in legs' lengths, at the least and
/// at the most.
const CROUCH: [f32; 2] = [0.18, 0.30];

/// How far its nose is up, in radians: as its hind legs push, as it climbs away,
/// in a flare, and as it comes down onto its feet. Provenance: **chosen by
/// render**.
///
/// **The whole of a flare's**, where a bird's host pitches it up by most of a
/// right angle itself: a trunk this long goes up about its hips when they are on
/// the ground, which a host that turns it about its middle cannot do.
const REARS: f32 = 0.42;
/// As much of that as one with a snake's length does.
const REARS_LONG: f32 = 0.45;
const CLIMBS: f32 = 0.20;
const FLARES: f32 = 0.48;
const COMES_DOWN: f32 = 0.20;
/// How long its fore feet take to come down at the least, in seconds.
const FORE_DOWN: f32 = 0.18;
/// How long it takes to tip it, and to reach out in a flare, in seconds.
const TIPS: f32 = 0.20;
const REACHES: f32 = 0.12;

/// How far the wings' front edge turns up in a flare, and down and up with the
/// downstroke and the upstroke, in radians.
const AGAINST: f32 = 0.62;
const TWISTS: f32 = 0.16;

/// How far a wing is lifted half way into its fold, in radians.
const OVER: f32 = 0.26;

/// How far neck and tail turn into a curve, against the turn a rudder makes.
const INTO: [f32; 2] = [1.3, 1.7];

/// Where the bones of a leg point, from straight down toward ahead, in degrees:
/// upper arm, forearm, cannon and foot, or thigh, shank, cannon and foot. In the
/// air, by the body, and reaching for the ground in a flare, by the ground.
/// Provenance: **chosen by render**.
const PAWS: [[[f32; 4]; 2]; 2] = [
    [[-53.0, 93.0, 20.0, -22.0], [-29.0, -78.0, -81.0, -58.0]],
    [[12.0, 74.0, 34.0, 50.0], [52.0, -4.0, 26.0, 72.0]],
];
/// A hoofed one's gallop in the air: reaching out and gathered, fore and hind.
const HOOVES: [[[f32; 4]; 2]; 2] = [
    [[2.0, 58.0, 34.0, 50.0], [-14.0, -62.0, -44.0, -58.0]],
    [[-34.0, 44.0, -62.0, -88.0], [46.0, -34.0, 8.0, -20.0]],
];
/// And as it reaches for the ground.
const HOOVES_DOWN: [[f32; 4]; 2] = [[8.0, 62.0, 20.0, 34.0], [54.0, -10.0, 16.0, 34.0]];
/// How many of its strides go to a beat of the wings, and how much later the
/// second leg of a pair comes. Provenance: **chosen by render**: one to a beat and
/// it runs, none and it hangs.
const STRIDES: f32 = 0.5;
const APART: f32 = 0.16;

/// How far off the ground a wing's tip is kept, in withers' heights, and how often
/// it is asked again after it was raised.
const TIP_CLEAR: f32 = 0.05;
const RAISES: usize = 5;
/// The most a wing is raised for that, in radians.
const RAISED_MOST: f32 = 1.1;
/// How far a tail and a chin are kept off the ground, in withers' heights.
const ENDS_CLEAR: f32 = 0.03;

/// How much slower one that winds does so while it only glides.
const GLIDES_ON: f32 = 0.6;

/// The joints the body itself has, and not what was hung on it: a wing's have the
/// zone of the breast they hang from.
fn own(rig: &Rig, zone: Zone) -> impl Iterator<Item = usize> + '_ {
    rig.joints
        .iter()
        .enumerate()
        .filter(move |(_, joint)| joint.zone == zone && joint.node.is_some())
        .map(|(at, _)| at)
}

/// The two ends of the trunk: over the hips, and between the shoulders.
fn girdles(rig: &Rig) -> Option<[Vec3; 2]> {
    let hips = own(rig, Zone::Pelvis).next()?;
    let withers = own(rig, Zone::Chest).last()?;
    Some([hips, withers].map(|joint| rig.joints[joint].position))
}

/// How often a body on four legs beats its wings or winds, a second.
fn beats(rig: &Rig, by: Flier) -> Option<f32> {
    if by == Flier::Person {
        return rig.flies.as_ref()?.rate;
    }
    let [_, withers] = girdles(rig)?;
    let often = RATE[usize::from(by == Flier::Winding)];
    let size = (withers.y / WITHERS_AT / STAND).max(1e-3);
    Some(often * size.det_powf(super::flight::RATE_EXPONENT))
}

/// How high the joint between the shoulders lies, in withers' heights.
const WITHERS_AT: f32 = 0.78;

/// How often one whose limbs are its wings beats them, a second, at its cruise.
fn winged_beats(rig: &Rig, kinship: &Kinship) -> Option<f32> {
    let [hips, withers] = girdles(rig)?;
    kinship
        .flaps()
        .then(|| super::flight::rate_of(kinship, hips.distance(withers).max(1e-3)))
}

impl Rig {
    /// How this body flies, or `None` for one that does not: what a host asks
    /// before it hands it a [`Flight`](super::flight::Flight). The same as
    /// [`crate::AvatarRecord::flier`] says of its record.
    #[must_use]
    pub fn flier(&self) -> Option<Flier> {
        if let Some(crawl) = &self.crawl {
            return crawl.beats().map(|_| Flier::Insect);
        }
        match (&self.wings, &self.flies) {
            (Some(wings), _) => match Flier::of(wings.kinship(self).leading) {
                // One that was given wings besides beats those.
                Flier::Glider if swing(self).is_some() => Some(Flier::Beast),
                by => Some(by),
            },
            (None, Some(flies)) => Some(flies.by),
            (None, None) => None,
        }
    }

    /// Whether it flies as a person does.
    pub(super) fn is_person(&self) -> bool {
        self.flies
            .as_ref()
            .is_some_and(|flies| flies.by == Flier::Person)
    }

    /// How many beats a second it flies at ([`super::flight::Flown::rate`] of a
    /// body told to flap): `None` for one that does not fly or does not beat.
    #[must_use]
    pub fn wingbeat(&self) -> Option<f32> {
        if let Some(crawl) = &self.crawl {
            return crawl.beats();
        }
        match (&self.wings, self.flier()?) {
            (_, by @ Flier::Beast) | (None, by) => beats(self, by),
            (Some(wings), _) => winged_beats(self, &wings.kinship(self)),
        }
    }

    /// How large it is as a flier. `None` for a body without a trunk.
    #[must_use]
    pub fn flight_size(&self) -> Option<FlightSize> {
        if let Some(crawl) = &self.crawl {
            return Some(crawl.flight_size(self));
        }
        let [hips, withers] = girdles(self)?;
        let trunk = |zone: Zone| matches!(zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest);
        let lying = self.stands_as_beast();
        let stand = self
            .joints
            .iter()
            .filter(|joint| joint.node.is_some() && !joint.marker)
            .filter(|joint| !lying || trunk(joint.zone))
            .map(|joint| joint.position.y + joint.radius * joint.scale.y)
            .fold(0.0, f32::max);
        Some(FlightSize {
            trunk: hips.distance(withers),
            stand,
            span: self.span(),
        })
    }

    /// From tip to tip with its wings open, if it has any.
    fn span(&self) -> Option<f32> {
        let mut pose = Pose::rest(self);
        let points: Vec<f32> = if let Some(wings) = &self.wings {
            self.spread_wings(&mut pose, 1.0, 1.0);
            let posed = pose.forward(self);
            let vanes = crate::wing::vanes(self);
            let feathers = vanes
                .iter()
                .flat_map(|vane| vane.posed(&posed.positions, &posed.rotations))
                .map(|at| at.x);
            let joints = (0..self.len()).filter(|&joint| wings.owns(joint));
            feathers
                .chain(joints.map(|joint| posed.positions[joint].x))
                .collect()
        } else {
            write(self, &mut pose, &Strokes::open(1.0));
            let posed = pose.forward(self);
            let tips = &self.flies.as_ref()?.tips;
            tips.iter()
                .map(|&(joint, at)| self.carried(&posed, joint, at).x)
                .collect()
        };
        let far = |least: fn(f32, f32) -> f32| points.iter().copied().reduce(least);
        Some(far(f32::max)? - far(f32::min)?).filter(|span| *span > 0.0)
    }

    /// Where a point that `joint` holds at rest lies in a pose.
    pub(super) fn carried(&self, posed: &crate::anim::Posed, joint: usize, at: Vec3) -> Vec3 {
        posed.positions[joint] + posed.rotations[joint] * (at - self.joints[joint].position)
    }
}

/// How a record's body flies, and how often it beats: see
/// [`crate::AvatarRecord::flier`] and [`crate::AvatarRecord::wingbeat`].
pub(crate) fn wingbeat_of(rig: &Rig, by: Flier, kinship: Option<Kinship>) -> Option<f32> {
    match kinship {
        Some(kinship) => winged_beats(rig, &kinship),
        None => beats(rig, by),
    }
}

impl Strokes {
    /// Wings held `extension` open and still.
    #[must_use]
    pub fn open(extension: f32) -> Self {
        Self {
            extension,
            width: 0.0,
            phase: 0.0,
            downstroke: DOWNSTROKE,
            first: false,
            raise: [0.0; 2],
            sweep: 0.0,
            reach: 0.0,
            let_go: [0.0; 3],
            wave: 0.0,
            lean: std::f32::consts::FRAC_PI_2,
            streams: 0.0,
        }
    }

    /// Where a joint that comes `late` by so much of a beat stands in its stroke,
    /// `1` at the top to `-1`, against its own full swing.
    pub(super) fn beat(&self, late: f32) -> f32 {
        let [width, phase, left] = self.let_go;
        let held = if left > 0.0 {
            width * left * self.at(phase - late, false)
        } else {
            0.0
        };
        self.width * self.at(self.phase - late, self.first) + held
    }

    /// [`Self::beat`] of a wing that beats `times` to one of the body's beats.
    pub(super) fn quick(&self, times: f32, late: f32) -> f32 {
        let [width, phase, left] = self.let_go;
        let at = |phase: f32| {
            let round = (times * phase - late).rem_euclid(1.0);
            (round * std::f32::consts::TAU).det_cos()
        };
        self.width * at(self.phase) + width * left * at(phase)
    }

    /// How wide it beats, what was let go of included.
    pub(super) fn wide(&self) -> f32 {
        let [was, _, left] = self.let_go;
        self.width + was * left
    }

    /// How fast the stroke goes down, `1` in the middle of its way down to `-1` in
    /// the middle of its way up.
    pub(super) fn turning(&self) -> f32 {
        let round = |phase: f32| (std::f32::consts::PI * self.along(phase)).det_sin();
        let [was, at, left] = self.let_go;
        self.width * round(self.phase) + was * left * round(at)
    }

    fn at(&self, phase: f32, first: bool) -> f32 {
        let pi = std::f32::consts::PI;
        if first && phase < 0.0 {
            // Out of the fold up to the top, and still on either end.
            let up = 1.0 - self.downstroke;
            let risen = (1.0 + phase / up).clamp(0.0, 1.0);
            return 0.5 * (1.0 - (pi * risen).det_cos());
        }
        (pi * self.along(phase)).det_cos()
    }

    /// `0` at the top of the downstroke, `1` at its end and `2` at the top again.
    fn along(&self, phase: f32) -> f32 {
        let at = phase.rem_euclid(1.0);
        if at < self.downstroke {
            at / self.downstroke
        } else {
            1.0 + (at - self.downstroke) / (1.0 - self.downstroke)
        }
    }
}

/// Poses the wings on a four-legged body's back at `strokes`: opened out of the
/// fold where they fold, and every joint at its own share of the stroke, later the
/// further out it is. What stood on those joints is replaced.
pub(crate) fn write(rig: &Rig, pose: &mut Pose, strokes: &Strokes) {
    if rig.is_person() {
        super::person::write(rig, pose, strokes);
        return;
    }
    let mut first = None;
    let beating = || rig.moving.iter().filter(|moving| moving.beat.is_some());
    for moving in beating() {
        if let Some(rotation) = pose.rotations.get_mut(moving.joint) {
            *rotation = Quat::IDENTITY;
        }
    }
    if !rig.folds.is_empty() {
        crate::wing::write(&rig.folds, pose, strokes.extension);
    }
    // The joints the whole wing turns about: the ones no other beating joint is
    // above of.
    let above = |joint: usize| {
        std::iter::successors(rig.joints[joint].parent, |&up| rig.joints[up].parent)
            .any(|up| beating().any(|own| own.joint == up))
    };
    // A folding wing goes over the thigh and not across it: the beat dies with it,
    // and it is lifted on its way.
    let ext = strokes.extension;
    let beats = smooth(2.0 * ext);
    let over = OVER * smooth(ext / 0.35) * (1.0 - smooth((ext - 0.35) / 0.4));
    // An insect's beat several times to one stroke of the body, and do not twist.
    let quick = super::person::quick(rig);
    let twist = if quick > 1.0 {
        0.0
    } else {
        beats * strokes.turning()
    };
    for moving in beating() {
        let Some(beat) = moving.beat else {
            continue;
        };
        let root = *first.get_or_insert(moving.phase);
        let late = (root - moving.phase).rem_euclid(1.0);
        let at = if quick > 1.0 {
            strokes.quick(quick, late)
        } else {
            strokes.beat(late)
        };
        let angle = beats * beat.swing * at;
        let mut turn = Quat::IDENTITY;
        if rig.joints[moving.joint].zone == Zone::Chest && !above(moving.joint) {
            let left = rig.joints[moving.joint].position.x >= 0.0;
            let side = if left { 1.0 } else { -1.0 };
            let raise = over + strokes.raise[usize::from(!left)];
            turn = Rot::axis_angle(Vec3::Z * side, raise)
                * Rot::y(-side * strokes.sweep)
                * Rot::x(TWISTS * twist - strokes.reach);
        }
        if let Some(rotation) = pose.rotations.get_mut(moving.joint) {
            *rotation *= turn * Rot::axis_angle(moving.axis, angle);
        }
    }
}

/// Winds a body through the air at `strokes`: over what its joints do anyway.
/// From side to side, and a quarter of a wave later a little up and down, so that
/// it bores through the air and does not lie on it.
pub(crate) fn wind(rig: &Rig, pose: &mut Pose, strokes: &Strokes) {
    const ROLLS: f32 = 0.38;
    if strokes.wave <= 0.0 {
        return;
    }
    for wave in &rig.waves {
        let Some(beat) = wave.beat else {
            continue;
        };
        let round = (strokes.phase + wave.phase).rem_euclid(1.0) * std::f32::consts::TAU;
        let far = beat.swing * strokes.wave;
        let turn = Rot::axis_angle(wave.axis, far * round.det_sin())
            * Rot::x(ROLLS * far * round.det_cos());
        if let Some(rotation) = pose.rotations.get_mut(wave.joint) {
            *rotation *= turn;
        }
    }
}

/// The joints that [`Rig::stir`] poses anew over a body in the air.
pub(crate) fn stirred(rig: &Rig) -> impl Iterator<Item = usize> + '_ {
    let beating = rig.moving.iter().filter(|own| own.beat.is_some());
    let mut all: Vec<usize> = rig
        .folds
        .iter()
        .chain(&rig.tucks)
        .map(|own| own.joint)
        .chain(rig.waves.iter().chain(beating).map(|own| own.joint))
        .collect();
    all.sort_unstable();
    all.dedup();
    all.into_iter()
}

/// How far the wings of a body beat to either side of their middle, in radians.
fn swing(rig: &Rig) -> Option<f32> {
    rig.moving
        .iter()
        .filter(|moving| rig.joints[moving.joint].zone == Zone::Chest)
        .find_map(|moving| moving.beat.map(|beat| beat.swing))
}

impl Build {
    /// What a flight reads of a body on four legs.
    pub(super) fn borne(rig: &Rig) -> Option<Self> {
        let flies = rig.flies.as_ref()?;
        let [hips, withers] = girdles(rig)?;
        let rate = beats(rig, flies.by)?;
        let winding = flies.by == Flier::Winding;
        let tall = withers.y / WITHERS_AT;
        let size = (tall / STAND).max(1e-3);
        let hind = |limb: Limb| {
            let [top, _, _] = rig.limb_chain(limb)?;
            let foot = own(rig, Zone::Extremity(limb)).next()?;
            Some(rig.joints[top].position.y - rig.joints[foot].position.y)
        };
        let leg = hind(Limb::HindLeft)
            .unwrap_or_else(|| crate::anim::speed::leg_of(rig))
            .max(1e-3);
        let belly = [Zone::Pelvis, Zone::Abdomen, Zone::Chest]
            .into_iter()
            .flat_map(|zone| own(rig, zone))
            .map(|joint| {
                let joint = &rig.joints[joint];
                joint.position.y - joint.radius * joint.scale.y
            })
            .fold(f32::MAX, f32::min)
            .max(0.0);
        let legs = LEG_SHARE * LIFT_OFF * size.sqrt();
        let half_period = std::f32::consts::PI * (leg / (LEG_STIFFNESS * GRAVITY)).sqrt();
        // No deeper than the belly allows: a long one's is near the ground.
        let folds = (CROUCH[1] * leg).min(0.5 * belly).max(1e-3);
        let crouch = (2.0 * legs * half_period / std::f32::consts::PI)
            .max(CROUCH[0] * leg)
            .min(folds);
        let push = (std::f32::consts::FRAC_PI_2 * crouch / legs.max(1e-3)).max(0.12);
        let width = swing(rig).unwrap_or(1.0);
        let height = rig.extent();
        let span = rig.span().unwrap_or(0.0);
        let hover = (HOVER * height).max(0.5 * span * width.det_sin() * (1.0 + CLEAR_REACH));
        Some(Self {
            flaps: true,
            given: false,
            feathered: false,
            early: true,
            rate,
            width,
            fold: if winding { 0.0 } else { FOLD },
            downstroke: DOWNSTROKE,
            sweep: SWEEP,
            dihedral: DIHEDRAL,
            dive: if winding { 1.0 } else { DIVE },
            heave: if winding { 0.0 } else { HEAVE * tall },
            pitch: if winding { 0.0 } else { NOD },
            cruise: CRUISE * size.sqrt(),
            raised: 0.0,
            pivot: (hips + withers) * 0.5,
            leg,
            push,
            crouch,
            folds,
            height,
            belly,
            hover,
            legs: std::f32::consts::FRAC_PI_2 * crouch / push,
            slower: SLOWER,
            least: LEAST_BOB,
            rears: if winding { REARS_LONG } else { 1.0 },
            glides_on: if winding { GLIDES_ON } else { 1.0 },
            settles: 0.0,
        })
    }
}

/// Where the bones of one leg point at rest, and the joints they hang from.
struct Leg {
    limb: Limb,
    joints: [usize; 5],
    /// From straight down toward ahead, in radians.
    lies: [f32; 4],
}

impl Leg {
    /// The four bones under the shoulder or the hip.
    fn of(rig: &Rig, limb: Limb) -> Option<Self> {
        let mut all: Vec<usize> = [
            Zone::UpperLimb(limb),
            Zone::LowerLimb(limb),
            Zone::Extremity(limb),
        ]
        .into_iter()
        .flat_map(|zone| own(rig, zone))
        .collect();
        let joints: [usize; 5] = all.split_off(all.len().checked_sub(5)?).try_into().ok()?;
        let lies = std::array::from_fn(|k| {
            let bone = rig.joints[joints[k + 1]].position - rig.joints[joints[k]].position;
            bone.z.det_atan2(-bone.y)
        });
        Some(Self { limb, joints, lies })
    }

    /// Points its bones `share` of the way to where `to` has them. Every bone turns
    /// in the plane it swings in and stays as far aside.
    fn point(&self, pose: &mut Pose, to: [f32; 4], share: f32) {
        let mut above = 0.0;
        for ((&joint, lies), to) in self.joints.iter().zip(self.lies).zip(to) {
            let pi = std::f32::consts::PI;
            let whole = (to.to_radians() - lies + pi).rem_euclid(2.0 * pi) - pi;
            let turn = share * whole;
            pose.rotations[joint] = Rot::x(above - turn);
            above = turn;
        }
    }
}

/// Moves a value to where it is wanted as a critically damped spring does, from
/// rest and to rest, at any length of a frame.
pub(super) fn damped(value: &mut f32, speed: &mut f32, wanted: f32, omega: f32, delta: f32) {
    let off = *value - wanted;
    let carry = *speed + omega * off;
    let decay = (-omega * delta).det_exp();
    *value = wanted + (off + carry * delta) * decay;
    *speed = (*speed - omega * carry * delta) * decay;
}

fn between(a: [f32; 4], b: [f32; 4], share: f32) -> [f32; 4] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * share)
}

impl Aloft {
    /// How far the body flies, `0` on its feet to `1`: how far it winds, and how far
    /// neck and tail are stretched.
    fn flying(&self) -> f32 {
        self.level.clamp(0.0, 1.0)
    }

    /// What its wings are posed by, each raised by `lift` more.
    pub(super) fn strokes(&self, build: &Build, lift: [f32; 2]) -> Strokes {
        let [_, sweep, ..] = self.stroke(build);
        // A folded wing lies where it lies: a sweep would turn its tip into the
        // rump.
        let extension = (self.extension - self.folded(build)).clamp(0.0, 1.0);
        let open = smooth(2.0 * extension);
        let raise = |banked: f32, lift: f32| {
            open * (self.raise + self.low * self.heave_left + 1.6 * banked) + lift
        };
        let share = self.width / build.width.max(f32::EPSILON);
        Strokes {
            extension,
            width: share,
            phase: self.phase,
            downstroke: build.downstroke,
            first: self.first,
            raise: [raise(-self.banked, lift[0]), raise(self.banked, lift[1])],
            sweep: open * (self.sweep + sweep + self.residue[1] * self.left),
            reach: open * AGAINST * self.reaches,
            let_go: [self.was[0], self.was[1], self.left],
            // Not while its feet are held to the ground, which would go with it.
            wave: smooth(self.extension) * (1.0 - smooth(self.planted)),
            lean: 0.0,
            streams: 0.0,
        }
    }

    /// What of a step only a body on four legs takes: how far its nose is up, and
    /// how far its fore feet bear it.
    pub(super) fn step_borne(&mut self, build: &Build, pushed: Option<f32>, delta: f32) {
        use super::flight::FlightMode;
        let nose = match self.mode {
            FlightMode::Takeoff if pushed.is_some() => REARS,
            FlightMode::Takeoff => CLIMBS,
            FlightMode::Flare => FLARES * self.flare,
            FlightMode::Land if self.landing.is_none() => COMES_DOWN,
            _ => 0.0,
        };
        // A crouch goes down on all four before it rears.
        let nose = match pushed {
            Some(through) if through <= 0.0 => 0.0,
            _ => nose * build.rears,
        };
        damped(&mut self.nose, &mut self.nosing, nose, 2.0 / TIPS, delta);
        // The flare as wings and legs follow it, which are heavier than a bird's.
        let omega = 2.0 / REACHES;
        damped(
            &mut self.reaches,
            &mut self.reaching,
            self.flare,
            omega,
            delta,
        );
        // A beat that was let go of goes on as it dies away.
        self.was[1] += delta * self.rate * self.pace;
        // The fore feet leave first and come down last.
        let down = if self.landing.is_some() {
            smooth((self.planted - 0.35) / 0.65)
        } else {
            0.0
        };
        self.fore = match pushed {
            Some(through) => self.fore.min(1.0 - smooth(through / 0.45)),
            None if down > self.fore => (self.fore + delta / FORE_DOWN).min(down),
            None => self.fore.min(self.planted),
        };
        if pushed.is_some_and(|through| through <= 0.0) {
            self.fore = 1.0;
        }
        if self.first && self.phase >= 0.5 {
            self.first = false;
        }
    }

    /// Poses this frame onto `pose`, which starts at rest: [`Aloft::pose`] of a
    /// body on four legs. Its wings are in it, for whoever looks at the pose, and
    /// [`Rig::stir`] writes them again from [`Aloft::shown`].
    pub(super) fn pose_borne<F>(
        &mut self,
        rig: &Rig,
        pose: &mut Pose,
        ground: &F,
        carriage: Carriage,
    ) where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let Some(build) = Build::borne(rig) else {
            return;
        };
        self.carry_legs(rig, pose);
        self.stretch(rig, pose);
        self.tip(rig, pose, &build);
        // The beat's heave, a slow beat's most, and what carries the root.
        let [.., heave] = self.stroke(&build);
        let carried = match carriage {
            Carriage::Own => self.height,
            Carriage::Chassis => 0.0,
        };
        pose.translation.y += heave + self.residue[3] * self.heave_left + self.offset + carried;
        self.stand_borne(rig, pose, ground);
        self.keep_ends_up(rig, pose, ground);
        let lift = self.clear_wings(rig, pose, ground, &build);
        self.shown = Some(self.strokes(&build, lift));
    }

    /// The legs as the air has them: paws drawn up and trailing, hooves at a slow
    /// gallop, and both reaching down in a flare.
    fn carry_legs(&self, rig: &Rig, pose: &mut Pose) {
        let hoofed = rig.anatomy.feet == FootKind::Hooves;
        let reaching = (self.reaches * (1.0 - self.tuck)).clamp(0.0, 1.0);
        let tuck = self.tuck.clamp(0.0, 1.0);
        let whole = tuck + reaching;
        if whole <= 1e-5 {
            return;
        }
        for limb in rig.ground_contacts() {
            let Some(leg) = Leg::of(rig, limb) else {
                continue;
            };
            let hind = usize::from(!limb.is_fore());
            let [air, down] = if hoofed {
                // The clock wraps at 64 beats, which is a whole number of strides.
                let round = (STRIDES * self.phase
                    + if limb.is_left() { 0.0 } else { APART }
                    + if hind == 1 { 0.08 } else { 0.0 })
                .rem_euclid(1.0);
                let gathered = 0.5 - 0.5 * (round * std::f32::consts::TAU).det_cos();
                [
                    between(HOOVES[0][hind], HOOVES[1][hind], gathered),
                    HOOVES_DOWN[hind],
                ]
            } else {
                [PAWS[0][hind], PAWS[1][hind]]
            };
            let up = FLARES.to_degrees();
            let to = between(down.map(|to| to - up), air, tuck / whole);
            leg.point(pose, to, whole.min(1.0));
        }
    }

    /// Neck and tail stretched along the way it goes, and turned into a curve.
    fn stretch(&self, rig: &Rig, pose: &mut Pose) {
        let share = self.flying() * (1.0 - 0.5 * self.flare);
        let limb = |joint: usize| {
            matches!(
                rig.joints[joint].zone,
                Zone::UpperLimb(_) | Zone::LowerLimb(_) | Zone::Extremity(_)
            )
        };
        let tail: Vec<usize> = own(rig, Zone::Tail).collect();
        let neck: Vec<usize> = own(rig, Zone::Neck).collect();
        if rig.tucks.is_empty() {
            // A neck of hair or feathers goes down and ahead a little, and the head
            // stays level on it.
            const LOWERS: f32 = 0.34;
            let each = LOWERS * share / neck.len().max(1) as f32;
            for &joint in &neck {
                pose.rotations[joint] = Rot::x(each);
            }
            if let Some(nape) = own(rig, Zone::Head).next() {
                pose.rotations[nape] = Rot::x(-0.85 * LOWERS * share);
            }
            // The tail streams.
            let mut above = 0.0;
            for pair in tail.windows(2) {
                let bone = rig.joints[pair[1]].position - rig.joints[pair[0]].position;
                let hangs = (-bone.y).det_atan2(-bone.z);
                let turn = share * (hangs - 0.10);
                pose.rotations[pair[0]] = Rot::x(turn - above);
                above = turn;
            }
        } else {
            rig.tuck_those(pose, share, 1.0, |joint| !limb(joint));
        }
        let [into, after] = INTO;
        for (joints, whole) in [(&neck, into * self.rudder), (&tail, -after * self.rudder)] {
            let each = Rot::y(whole * share / joints.len().max(1) as f32);
            for &joint in joints {
                pose.rotations[joint] = each * pose.rotations[joint];
            }
        }
    }

    /// Tips the body up: about its hips while they push or bear it, about its middle
    /// in the air. Neck and tail give back most of it.
    fn tip(&self, rig: &Rig, pose: &mut Pose, build: &Build) {
        let [_, _, nod, _] = self.stroke(build);
        let up = self.nose + nod + self.residue[2] * self.left;
        let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
            return;
        };
        if up == 0.0 {
            return;
        }
        let turn = Rot::x(-up);
        let hips = rig.joints[root].position;
        let pivot = build.pivot.lerp(hips, self.planted);
        pose.rotations[root] = (turn * pose.rotations[root]).normalize();
        pose.translation += (pivot - hips) - turn * (pivot - hips);
        for (zone, back) in [(Zone::Neck, 0.8), (Zone::Tail, 1.0)] {
            let joints: Vec<usize> = own(rig, zone).collect();
            let each = Rot::x(back * up / joints.len().max(1) as f32);
            for joint in joints {
                pose.rotations[joint] = (each * pose.rotations[joint]).normalize();
            }
        }
    }

    /// Its feet on the ground, as far as they are held to it, the trunk riding a
    /// slope as every source on the ground has it, and none of them under it.
    fn stand_borne<F>(&self, rig: &Rig, pose: &mut Pose, ground: &F)
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let contacts = rig.ground_contacts();
        let girdles = crate::anim::quadruped::girdle_ground(rig, ground);
        let riding = smooth(self.riding);
        if riding > 0.0
            && let Some(girdles) = girdles
        {
            crate::anim::quadruped::ride_ground(rig, pose, girdles.scaled(riding));
        }
        if self.planted > 0.0 {
            let mut stood = pose.clone();
            for &limb in &contacts {
                let Some(leg) = Leg::of(rig, limb) else {
                    continue;
                };
                for joint in leg.joints {
                    stood.rotations[joint] = Quat::IDENTITY;
                }
                let mut goal = rig.joints[leg.joints[3]].position;
                if let Some(under) = ground(goal) {
                    goal.y += under.position.y;
                }
                solve_contact(rig, &mut stood, leg.limb, goal);
            }
            let config = FootingConfig {
                max_pelvis_drop: FootingConfig::default().max_pelvis_drop
                    * girdles.map_or(0.0, crate::anim::quadruped::Girdles::steep),
                ..FootingConfig::default()
            };
            plant_feet_of(rig, &mut stood, &contacts, ground, &config);
            let dropped = pose.translation.y - stood.translation.y;
            for (joint, (rotation, held)) in
                pose.rotations.iter_mut().zip(&stood.rotations).enumerate()
            {
                let weight = match rig.joints[joint].zone {
                    Zone::UpperLimb(limb) | Zone::LowerLimb(limb) | Zone::Extremity(limb) => {
                        if limb.is_fore() {
                            self.fore
                        } else {
                            self.planted
                        }
                    }
                    _ => 0.0,
                };
                if weight > 0.0 {
                    *rotation = det::slerp(*rotation, *held, smooth(weight));
                }
            }
            pose.translation.y -= dropped * self.planted;
        }
        pose.translation.y += self.sunk(rig, pose, ground) * self.grounding;
    }

    /// Keeps its feet on top of the ground in what a change of source blends of its
    /// pose, whose legs come into a crouch by another way than its root. As far as a
    /// step it was in the middle of had them under it, it lets go of slowly.
    pub(crate) fn keep_up<F>(&mut self, rig: &Rig, pose: &mut Pose, ground: &F)
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        const OVER: f32 = 0.15;
        let sunk = self.sunk(rig, pose, ground);
        let began = *self.sank.get_or_insert(sunk);
        let left = 1.0 - smooth((self.in_mode - self.stepped) / OVER);
        pose.translation.y += (sunk - began * left).max(0.0) * self.grounding;
    }

    /// How far the lowest point of its feet is under the ground.
    pub(super) fn sunk<F>(&self, rig: &Rig, pose: &Pose, ground: &F) -> f32
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let posed = pose.forward(rig);
        let low = rig.flies.as_ref().map_or(&[][..], |flies| &flies.low);
        low.iter()
            .filter(|(joint, _)| rig.joints[*joint].zone != Zone::Tail)
            .filter_map(|&(joint, rests)| {
                let at = rig.carried(&posed, joint, rests);
                ground(at).map(|below| below.position.y + rests.y.min(0.0) - at.y)
            })
            .fold(0.0f32, f32::max)
    }

    /// Bends the tail and the neck up as far as their ends would go into the ground.
    fn keep_ends_up<F>(&self, rig: &Rig, pose: &mut Pose, ground: &F)
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let clear = ENDS_CLEAR * rig.extent();
        let low = rig.flies.as_ref().map_or(&[][..], |flies| &flies.low);
        for (zone, up) in [(Zone::Tail, 1.0), (Zone::Neck, -1.0)] {
            let mut chain: Vec<usize> = own(rig, zone).collect();
            let bends = chain.len().min(3);
            if zone == Zone::Neck {
                chain.extend(own(rig, Zone::Head));
            }
            let Some(&first) = chain.first() else {
                continue;
            };
            for _ in 0..3 {
                let posed = pose.forward(rig);
                let from = posed.positions[first];
                let joints = chain.iter().skip(1).map(|&joint| {
                    let own = &rig.joints[joint];
                    let least = (clear + own.radius).min(own.position.y);
                    (posed.positions[joint], least)
                });
                let points = low
                    .iter()
                    .filter(|(joint, _)| rig.joints[*joint].zone == zone && *joint != first)
                    .map(|&(joint, at)| (rig.carried(&posed, joint, at), clear.min(at.y)));
                let short = joints
                    .chain(points)
                    .filter_map(|(at, least)| {
                        let short = ground(at)?.position.y + least - at.y;
                        (short > 0.0)
                            .then(|| (short / at.distance(from).max(1e-3)).min(1.0).det_asin())
                    })
                    .fold(0.0f32, f32::max);
                if short <= 1e-4 {
                    break;
                }
                let each = Rot::x(up * short / bends as f32);
                for &joint in &chain[..bends] {
                    pose.rotations[joint] = (each * pose.rotations[joint]).normalize();
                }
            }
        }
    }

    /// Raises each wing's stroke by as much as keeps its tips off the ground, and
    /// lets go of it no faster than a bird's.
    pub(super) fn clear_wings<F>(
        &mut self,
        rig: &Rig,
        pose: &mut Pose,
        ground: &F,
        build: &Build,
    ) -> [f32; 2]
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let tips = rig.flies.as_ref().map_or(&[][..], |flies| &flies.tips);
        let open = self.strokes(build, [0.0; 2]).extension;
        // Not a folded wing's, which lies where it lies.
        let scale = smooth(open / 0.4);
        let clear = TIP_CLEAR * build.height * scale;
        let mut lift = [0.0f32; 2];
        let strokes = |own: &Self, lift: [f32; 2]| {
            if rig.is_person() {
                own.person_strokes(build, lift)
            } else {
                own.strokes(build, lift)
            }
        };
        write(rig, pose, &strokes(self, lift));
        if scale > 0.0 {
            for _ in 0..RAISES {
                let posed = pose.forward(rig);
                let mut short = [0.0f32; 2];
                for &(joint, at) in tips {
                    let side = usize::from(rig.joints[joint].position.x < 0.0);
                    let at = rig.carried(&posed, joint, at);
                    let Some(below) = ground(at) else {
                        continue;
                    };
                    let deficit = below.position.y + clear - at.y;
                    if deficit > 0.0 {
                        // About the shoulder, which lies near the middle.
                        let arm = (at.x - pose.translation.x).abs().max(0.2 * build.height);
                        short[side] = short[side].max((deficit / arm).min(1.0).det_asin());
                    }
                }
                if short[0].max(short[1]) <= 1e-4 {
                    break;
                }
                lift = [0, 1].map(|side| (lift[side] + short[side]).min(RAISED_MOST));
                write(rig, pose, &strokes(self, lift));
            }
        }
        let eased = [0, 1].map(|side| lift[side].max(self.raised[side] - RELEASE * self.stepped));
        let eased = eased.map(|lift| lift.max(0.0));
        if eased != lift {
            write(rig, pose, &strokes(self, eased));
        }
        self.raised = eased;
        eased
    }
}

/// Says of a body that is built how it flies ([`Rig::flies`]), if it does: by the
/// strokes of the wings on its back, or by winding.
pub(crate) fn fledge(avatar: &mut crate::Avatar) {
    /// How many points of each wing are kept, out at its tip and back along its
    /// edge, which hangs lowest while it is half open.
    const TIPS: usize = 8;
    let rig = &avatar.rig;
    if rig.wings.is_some() {
        return;
    }
    if swing(rig).is_none() {
        if !rig.waves.is_empty() {
            let low = lowest(avatar);
            avatar.rig.flies = Some(Flies {
                by: Flier::Winding,
                tips: Vec::new(),
                low,
                rate: None,
                back: None,
            });
        }
        return;
    }
    let roots: Vec<usize> = rig
        .moving
        .iter()
        .filter(|own| own.beat.is_some() && rig.joints[own.joint].zone == Zone::Chest)
        .map(|own| own.joint)
        .collect();
    let of_wing = |joint: usize| {
        std::iter::successors(Some(joint), |&up| rig.joints[up].parent)
            .any(|up| roots.contains(&up))
    };
    let mut open = Pose::rest(rig);
    write(rig, &mut open, &Strokes::open(1.0));
    let posed = open.forward(rig);
    // The furthest point out and the furthest back that each joint of a wing holds.
    let mut far = [(); 2].map(|()| vec![None::<(f32, Vec3)>; rig.len()]);
    for drawn in &avatar.meshes {
        for (at, holds) in drawn.mesh.positions.iter().zip(&drawn.mesh.skin) {
            let Some(joint) = held_by(holds) else {
                continue;
            };
            if !of_wing(joint) {
                continue;
            }
            let open = rig.carried(&posed, joint, *at);
            for (far, own) in far.iter_mut().zip([open.x.abs(), -open.z]) {
                if far[joint].is_none_or(|(was, _)| own > was) {
                    far[joint] = Some((own, *at));
                }
            }
        }
    }
    let mut tips = Vec::with_capacity(4 * TIPS);
    for (left, far) in [true, false]
        .into_iter()
        .flat_map(|left| far.iter().map(move |far| (left, far)))
    {
        let mut own: Vec<(f32, usize, Vec3)> = far
            .iter()
            .enumerate()
            .filter(|&(joint, _)| (rig.joints[joint].position.x >= 0.0) == left)
            .filter_map(|(joint, far)| far.map(|(out, at)| (out, joint, at)))
            .collect();
        own.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, joint, at) in own.into_iter().take(TIPS) {
            if !tips.contains(&(joint, at)) {
                tips.push((joint, at));
            }
        }
    }
    let low = lowest(avatar);
    avatar.rig.flies = Some(Flies {
        by: Flier::Beast,
        tips,
        low,
        rate: None,
        back: None,
    });
}

/// The points of feet and tail that go into the ground first, however they are
/// turned about the line across the body: of every joint the furthest one down,
/// and the furthest down and ahead or behind.
pub(super) fn lowest(avatar: &crate::Avatar) -> Vec<(usize, Vec3)> {
    let ways = [
        Vec3::NEG_Y,
        Vec3::new(0.0, -0.7, 0.7),
        Vec3::new(0.0, -0.7, -0.7),
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    let rig = &avatar.rig;
    let mut far = vec![[None::<(f32, Vec3)>; 5]; rig.len()];
    for drawn in &avatar.meshes {
        for (at, holds) in drawn.mesh.positions.iter().zip(&drawn.mesh.skin) {
            let Some(joint) = held_by(holds) else {
                continue;
            };
            if !matches!(rig.joints[joint].zone, Zone::Extremity(_) | Zone::Tail) {
                continue;
            }
            for (most, way) in far[joint].iter_mut().zip(ways) {
                let far = way.dot(*at);
                if most.is_none_or(|(was, _)| far > was) {
                    *most = Some((far, *at));
                }
            }
        }
    }
    let mut all = Vec::new();
    for (joint, points) in far.into_iter().enumerate() {
        let from = all.len();
        for (_, at) in points.into_iter().flatten() {
            if !all[from..].contains(&(joint, at)) {
                all.push((joint, at));
            }
        }
    }
    all
}

/// The joint a drawn point goes with most.
pub(super) fn held_by(holds: &crate::mesh::VertexSkin) -> Option<usize> {
    holds
        .iter()
        .copied()
        .reduce(|a, b| if b.weight > a.weight { b } else { a })
        .map(|own| own.joint as usize)
}
