//! How an animal of [`crate::animal`] carries itself through a gait: on the
//! footfalls, the pantograph and the girdles' ride of every beast, and as its
//! own kind does ([`Manner`]).
//!
//! **The trunk stays where it stands.** Two things keep a real one there, and
//! each is worked out here rather than allowed for:
//!
//! - **What a leg really reaches** ([`sink`]). A swinging blade carries the
//!   shoulder along, and a foreleg that stands with its elbow bent opens it at
//!   both ends of a step. Reckoned as a stick from the point of the shoulder a
//!   wolf was let down a seventh of its height for legs that never came near
//!   straight.
//! - **A foot rolls over its toes** ([`rolled`]). The knuckle rises and goes
//!   forward over toes that stay where they are, by about the length of the
//!   toes, which is that much less for the leg to reach back. The step, the
//!   body's height and the foot on the ground all read the same roll.

use super::*;
use crate::anim::ground::{Footing, FootingConfig};
use crate::anim::manner::{Beat, Manner, Terms, Way, peeled};
use crate::anim::{Pattern, Speed};
use crate::mesh::PolyMesh;
use crate::rig::skin::SkinWeights;

/// How much of its thigh's and shank's length a leg that bears is stretched to
/// at most. Seen from the side that is a knee about 25 degrees from straight:
/// a leg nearer straight than that is all but one line, and unbends in a jerk.
const STRETCH: f32 = 0.965;

/// The most a leg is stretched to where the ground takes more than the step was
/// planned for.
const STRETCH_MOST: f32 = 0.99;

/// And a leg that only stands on a foot it was left on.
const STOOD: f32 = 0.985;

/// How much shorter than straight a leg has to be with its foot folded, as a
/// share of its length a radian of the fold.
const FOLD_BENDS: f32 = 0.12;

/// How far claws and the pads of the toes reach under a paw's bones as it swings
/// through, in withers' heights: they are carried that much clear.
const CLAWS: f32 = 0.018;

/// How far a leg can be asked to swing from where it stands, in radians.
const SWING_MOST: f32 = 1.2;

/// A stride, in hip heights, over which all of an animal's going shows: less,
/// and it is setting off, stopping or stepping round where it stands.
const GOING: f32 = 0.4;

/// How far a body is under way, `0..=1`, off the ground its feet cover.
pub(in crate::anim) fn going(rig: &Rig, stride: &Stride) -> f32 {
    let hip = hip_height(rig).unwrap_or(1.0).max(f32::EPSILON);
    let t = (stride.length / (hip * GOING)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How long a foot may be from its knuckle to the tips of its toes, as a share of
/// the leg over it, and still roll and fold as far as its kind's does. The
/// longest-footed of the dogs, the cats and the hoofed ones is a corgi's cub, at
/// 0.417.
const LONG_FOOT: f32 = 0.42;

/// How much of its kind's roll and fold the foot of `limb` has a leg for,
/// `0..=1`.
///
/// Toes that hang from a knuckle need it as high over the ground as they are
/// long. A badger's cub's are eight tenths of the leg that has to lift them:
/// folded as far as a wolf's, they drove its wrist up to its shoulder, and the
/// elbow went from one side of the leg to the other and back.
fn limber(rig: &Rig, limb: Limb) -> f32 {
    let joints = rig.in_zone(Zone::Extremity(limb));
    let (Some([root, mid, ankle]), [pad, .., toe]) = (rig.limb_chain(limb), &joints[..]) else {
        return 1.0;
    };
    let at = |joint: usize| rig.joints[joint].position;
    let leg = at(root).distance(at(mid)) + at(mid).distance(at(ankle));
    let foot = (at(*toe) + Vec3::Z * rig.joints[*toe].radius).distance(at(*pad));
    (LONG_FOOT * leg / foot.max(f32::EPSILON)).min(1.0)
}

/// How far the foot of `limb` is rolled over its toes at `phase`, in radians.
fn roll(rig: &Rig, limb: Limb, terms: &Terms, gait: &Gait, stride: &Stride, phase: Phase) -> f32 {
    // Only what goes ahead rolls: a step to the side leaves flat, and one
    // backward is not peeled off the toes it lands on.
    let along = Heading::toward(stride.direction).along().max(0.0);
    let most = Beat::of(gait).read(terms.peel) * limber(rig, limb);
    most * peeled(phase) * along * going(rig, stride)
}

/// Where the roll has taken the knuckle of `limb` from where a flat foot would
/// have it, the toes staying where they are, on ground that faces `up`.
pub(in crate::anim) fn rolled(
    rig: &Rig,
    limb: Limb,
    gait: &Gait,
    stride: &Stride,
    phase: Phase,
    up: Vec3,
) -> Vec3 {
    let Some(way) = rig.way.filter(|_| gait.duty < 1.0) else {
        return Vec3::ZERO;
    };
    let turn = roll(rig, limb, way.terms(), gait, stride, phase);
    let joints = rig.in_zone(Zone::Extremity(limb));
    let ([pad, .., toe], true) = (&joints[..], turn > 0.0) else {
        return Vec3::ZERO;
    };
    let flat =
        Rot::axis_angle(up, contact_heading(stride, phase)) * det::from_rotation_arc(Vec3::Y, up);
    // Over the tips of its toes: rolled about their last joint, a wolf's went
    // 25 mm into the ground.
    let toe = &rig.joints[*toe];
    let tip = toe.position + Vec3::Z * way.toes[usize::from(limb.is_fore())];
    let bearing = flat * (Vec3::new(tip.x, 0.0, tip.z) - rig.joints[*pad].position);
    let side = (flat * Vec3::Z).cross(up).normalize_or(-Vec3::X);
    bearing - Rot::axis_angle(side, -turn) * bearing
}

/// How far the top of `limb` - the head of its blade, or its hip - has to come
/// down from `top` for its knuckle to reach `paw`, the leg stretched to `most`
/// of its length: less than nought where it has room to spare.
///
/// **In its pantograph, as [`stand`] will stand it.** With the leg as long as
/// it may be, the angle between its two bones is known, and every bone but the
/// one that bends turns by the same swing or by a share of it. So where the
/// knuckle is ahead of the top is one sum of two sines of the swing, solved for
/// it in a few steps, and how far below it follows.
fn needs(rig: &Rig, limb: Limb, top: Vec3, paw: Vec3, most: f32) -> Option<f32> {
    let [root, mid, ankle] = rig.limb_chain(limb)?;
    let pad = *rig.in_zone(Zone::Extremity(limb)).first()?;
    let rest = |joint: usize| rig.joints[joint].position;
    let angle = |v: Vec3| v.z.det_atan2(v.y);
    let flat = |v: Vec3| Vec2::new(v.y, v.z).length();
    let (upper, lower) = (rest(mid) - rest(root), rest(ankle) - rest(mid));
    let (above, below) = (upper.length(), lower.length());
    let hang = rest(pad) - rest(ankle);
    let bend = wrapped(angle(upper) - angle(rest(ankle) - rest(root))).signum();
    // The blade, on a foreleg.
    let blade = match rig.joints[root].parent {
        Some(blade) if limb.is_fore() => rest(root) - rest(blade),
        _ => Vec3::ZERO,
    };
    let share = blade_share(rig);
    let aside = paw.x - hang.x - (top.x + blade.x);
    let long = (above + below) * most;
    let long = (long * long - aside * aside).max(f32::EPSILON).sqrt();
    // Where the straight line from root to ankle points, by the bone the foot
    // is coupled to: the forearm, or the thigh.
    let line = if limb.is_fore() {
        let at = (below * below + long * long - above * above) / (2.0 * below * long);
        angle(lower) + bend * at.clamp(-1.0, 1.0).det_acos()
    } else {
        let at = (above * above + long * long - below * below) / (2.0 * above * long);
        angle(upper) - bend * at.clamp(-1.0, 1.0).det_acos()
    };
    // `(length, angle, share of the swing)` of each piece from top to knuckle.
    let pieces = [
        (long, line, 1.0),
        (flat(hang), angle(hang), 1.0),
        (flat(blade), angle(blade), share),
    ];
    let ahead = paw.z - top.z;
    let mut swing = 0.0f32;
    for _ in 0..4 {
        let (mut off, mut rate) = (-ahead, 0.0);
        for (long, at, share) in pieces {
            let (sin, cos) = det::sin_cos(at + share * swing);
            off += long * sin;
            rate += long * share * cos;
        }
        // Every piece hangs down, so the rate is under nought as far as a leg
        // swings; near the end of it the step is held.
        swing = (swing - off / rate.min(-0.1 * long)).clamp(-SWING_MOST, SWING_MOST);
    }
    let deep: f32 = pieces
        .iter()
        .map(|&(long, at, share)| long * (at + share * swing).det_cos())
        .sum();
    Some(top.y - (paw.y - deep))
}

/// The top of a leg at rest: what [`needs`] is asked from.
fn top_of(rig: &Rig, limb: Limb) -> Option<usize> {
    let [root, _, _] = rig.limb_chain(limb)?;
    match rig.joints[root].parent {
        Some(blade) if limb.is_fore() => Some(blade),
        _ => Some(root),
    }
}

/// How far the trunk has to come down from where it stands for the knuckle of
/// `limb` to reach `paw`: [`super::sink_for`], of an animal.
pub(super) fn sink(rig: &Rig, limb: Limb, paw: Vec3) -> Option<f32> {
    let top = rig.joints[top_of(rig, limb)?].position;
    needs(rig, limb, top, paw, STRETCH)
}

/// How much of what it asks a leg is given, `through` its stance: all of it from
/// when it has taken the weight until it begins to give it up. Asked whole to
/// the last, a foot held where it stood while the body gained speed let a
/// horse's trunk down 21 mm in the frame before it left the ground.
pub(super) fn bears(through: f32) -> f32 {
    bears_over(through, LEAVING)
}

/// [`bears`], the weight taken and given up over `over` of the stance.
fn bears_over(through: f32, over: f32) -> f32 {
    let end = (through.min(1.0 - through) / over).clamp(0.0, 1.0);
    end * end * (3.0 - 2.0 * end)
}

/// [`bears`] for a paw that asks `past` more than its stride planned for, a leg
/// `long`, in a stride that turns or goes nowhere, as much as `settling` says.
///
/// **The further a body has to come down, the longer it takes** (#584): turning
/// where it stands on a 25 degree slope, a rhinoceros steps down onto the low side
/// 20 cm under where it stood, on legs of 75, and with all of it taken in a quarter
/// of a stance its trunk dropped and pitched 4.3 degrees in a frame.
pub(super) fn bears_far(through: f32, past: f32, long: f32, settling: f32) -> f32 {
    let far = ((past / long.max(f32::EPSILON) - NEAR) / (FAR - NEAR)).clamp(0.0, 1.0);
    bears_over(through, LEAVING + (0.5 - LEAVING) * far * settling)
}

/// From how much of its leg's length a paw's ask is taken over longer than
/// [`LEAVING`], and from where over the whole of its half of the stance.
/// Provenance: **measured** (#584): turning on that slope a rhinoceros's paws ask for
/// up to 0.47 and four in ten for over 0.05, a horse's for up to 0.20 and one in
/// thirty.
const NEAR: f32 = 0.05;
const FAR: f32 = 0.12;

/// [`depth`], and what the feet that stand at `cycle` ask past it: `standing` is
/// each with where it is and how far through its stance.
pub(in crate::anim) fn depth_held(
    rig: &Rig,
    gait: &Gait,
    stride: &Stride,
    cycle: f32,
    standing: impl Iterator<Item = (Limb, Vec3, f32)>,
) -> f32 {
    let planned = depth(rig, gait, stride);
    let (pelvis, withers) = Ride::of(gait, Kin::of(rig)).at(cycle);
    standing
        .filter_map(|(limb, paw, through)| {
            let rides = if limb.is_fore() { withers } else { pelvis };
            let past = sink(rig, limb, paw)? + rides - planned;
            Some(planned + past.max(0.0) * bears(through))
        })
        .fold(planned, f32::max)
}

/// [`sink`] of a leg that stands and does not stride: its foot upright under it
/// and its blade where it rests, as [`crate::anim::ground::solve_contact`] stands it. A leg in its
/// pantograph reaches further than that, and an animal let down for the one and
/// stood in the other was planted 26 mm deeper, and came up again in the frame
/// the foot left the ground.
pub(super) fn stoop(rig: &Rig, limb: Limb, paw: Vec3) -> Option<f32> {
    let [top, mid, ankle] = rig.limb_chain(limb)?;
    let pad = *rig.in_zone(Zone::Extremity(limb)).first()?;
    let rest = |joint: usize| rig.joints[joint].position;
    let long = rest(top).distance(rest(mid)) + rest(mid).distance(rest(ankle));
    let along = paw + rest(ankle) - rest(pad) - rest(top);
    let flat = Vec2::new(along.x, along.z).length_squared();
    let long = long * STOOD;
    Some(-along.y - (long * long - flat).max(0.0).sqrt())
}

/// How far the blade turns with the forearm.
pub(super) fn blade_share(rig: &Rig) -> f32 {
    rig.way.map_or(BLADE_WITH_FOREARM, |way| way.terms().blade)
}

/// How much lower than it stands an animal carries itself through `gait`, in
/// metres, whatever its legs reach.
pub(super) fn low(manner: Manner, gait: &Gait, kin: Kin) -> f32 {
    Beat::of(gait).read(manner.terms().low) * kin.withers
}

/// How far the hips and the withers rise and fall in `gait`, in withers'
/// heights.
pub(super) fn rides(manner: Manner, gait: &Gait) -> (f32, f32) {
    let (beat, terms) = (Beat::of(gait), manner.terms());
    (beat.read(terms.hips), beat.read(terms.withers))
}

/// How high `limb` is lifted, against any beast's.
pub(super) fn lift(manner: Manner, gait: &Gait) -> f32 {
    Beat::of(gait).read(manner.terms().lift)
}

/// How far a gait may let an animal's trunk down for the reach of its legs, in
/// withers' heights: at a walk, at a trot and at a canter or faster.
const DEEP: [f32; 3] = [0.026, 0.032, 0.044];

/// The tangent of the most a foot rolls, about a radian.
const ROLLED_MOST: f32 = 1.5;

/// The least of its kind's step an animal takes.
const ROOM_LEAST: f32 = 0.5;

/// How far ahead of the last joint of `limb`'s toes the foot rolls over: where
/// none of its skin goes under the ground it stands on for as far as it rolls.
/// A griffin's talons reach further than its toes' joints by half their length,
/// and rolled over the joints they went 25 mm into the ground.
fn rolls_over(rig: &Rig, limb: Limb, body: &PolyMesh, weights: &SkinWeights) -> Option<f32> {
    let joints = rig.in_zone(Zone::Extremity(limb));
    let toe = rig.joints[*joints.last()?].position;
    body.positions
        .iter()
        .zip(&weights.vertices)
        .filter(|(_, held)| joints.contains(&usize::from(held[0].joint)))
        .map(|(at, _)| at.z - toe.z - at.y.max(0.0) / ROLLED_MOST)
        .reduce(f32::max)
}

/// The way `rig` goes, that stands on its own legs and goes as `manner` does:
/// its steps as long as they can be without letting the trunk down more than
/// [`DEEP`]. A question for the build and not for a frame, so it is asked of the
/// very sinking a frame will read.
pub(crate) fn way(rig: &mut Rig, manner: Manner, body: &PolyMesh, weights: &SkinWeights) -> Way {
    let withers = Kin::of(rig).withers;
    let mut way = Way::new(manner);
    for limb in [Limb::HindLeft, Limb::ForeLeft] {
        way.toes[usize::from(limb.is_fore())] = rolls_over(rig, limb, body, weights).unwrap_or(0.0);
    }
    let mut deep = |way: Way, (froude, pattern): (f32, Pattern)| {
        rig.way = Some(way);
        let speed = Speed::from_froude(froude).on(rig, pattern);
        depth(rig, &speed.gait(rig), &speed.stride(rig)) / withers.max(f32::EPSILON)
    };
    for (rank, pace) in way.longest().into_iter().enumerate() {
        let most = DEEP[rank.min(2)];
        let (which, whole) = (rank.min(1), way);
        if deep(way, pace) <= most {
            continue;
        }
        let (mut least, mut room) = (ROOM_LEAST, whole.room[which]);
        for _ in 0..7 {
            let half = 0.5 * (least + room);
            way.room[which] = half;
            if deep(way, pace) <= most {
                least = half;
            } else {
                room = half;
            }
        }
        way.room[which] = least;
    }
    way
}

/// Carries an animal's trunk, head and tail through `gait` at `cycle`, as
/// [`super::carry`] does another beast's, and puts its legs back.
pub(in crate::anim) fn carry(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    steps: &mut Steps,
    cycle: f32,
    head_level: bool,
) {
    let Some(way) = rig.way else {
        return;
    };
    let two = rig.strides();
    if !pose.fits(rig) || gait.duty >= 1.0 || !(gait.limbs.len() == 4 || two) {
        return;
    }
    let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
        return;
    };
    let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
        return;
    };
    let Some(girdle) = rig.joints[neck].parent else {
        return;
    };
    let (terms, kin, beat) = (way.terms(), Kin::of(rig), Beat::of(gait));
    let going = going(rig, stride);
    let ride = Ride::of(gait, kin);
    let (pelvis, withers) = ride.at(cycle);
    // A beam over one pair of legs rises and falls with them from end to end.
    let withers = if two { pelvis } else { withers };
    let trunk = rig.joints[girdle].position - rig.joints[root].position;
    let pitch = (withers - pelvis).det_atan2(trunk.length().max(f32::EPSILON));
    let twice = ride.twice(cycle);
    // When the left leg of a pair bears against the right: one at the middle of
    // its stance.
    let sided = |fore: bool| {
        let left = gait
            .limbs
            .iter()
            .position(|limb| limb.is_fore() == (fore && !two) && limb.is_left())
            .map_or(0.0, |index| gait.offsets[index]);
        (TAU * (cycle - left - gait.duty * 0.5)).det_cos() * (1.0 - beat.gallop)
    };
    let posed = pose.forward(rig);
    let shoulder = posed.positions[girdle].y + withers;
    let throat = posed.positions[neck].y;
    let held = posed.rotations;
    let stepped = pose.rotations.clone();

    // The hips' height, and the trunk's pitch about them.
    let hips = rig
        .ground_contacts()
        .into_iter()
        .filter(|limb| !limb.is_fore())
        .filter_map(|limb| rig.limb_chain(limb))
        .map(|[top, _, _]| rig.joints[top].position * 0.5)
        .sum::<Vec3>();
    let lever = hips - rig.joints[root].position;
    let before = pose.rotations[root] * lever;
    let seat = rig.joints[root].position;
    let hip = (seat + pose.translation + before).y + pelvis;
    pose.rotations[root] *= Rot::x(-pitch);
    pose.translation += before - pose.rotations[root] * lever;
    pose.translation.y += pelvis;

    // The back: sideways with the step, a wave from the withers to the hips at
    // a walk and one bend at a trot; folded and stretched at a gallop.
    let spine = spine_to(rig, girdle);
    let hind = gait
        .limbs
        .iter()
        .position(|limb| !limb.is_fore() && limb.is_left())
        .map_or(0.0, |index| gait.offsets[index]);
    let side = terms.sway * (1.0 - beat.gallop) * going;
    let flexed = harmonics(gait, cycle) * beat.gallop * terms.flex
        - HOLLOW * 0.5 * twice * (1.0 - beat.gallop) * going;
    // The shoulders and the hips tip toward the foot in the air, each on its
    // own legs, and the back between them takes the one out of the other.
    let step = (0.35 + 0.65 * beat.walk) * going;
    let shoulders = terms.shoulders * step * sided(true);
    let tipped = terms.pelvis * step * sided(false);
    pose.rotations[root] *= Rot::z(tipped);
    let (mut across, mut along) = (0.0f32, 0.0f32);
    #[expect(clippy::cast_precision_loss, reason = "a spine is a handful of joints")]
    {
        let count = spine.len().max(1) as f32;
        let total: f32 = (0..spine.len())
            .map(|rank| ((rank as f32 + 0.5) / count * PI).det_sin())
            .sum();
        for (rank, &joint) in spine.iter().enumerate() {
            let at = (rank as f32 + 0.5) / count;
            let share = (at * PI).det_sin() / total.max(f32::EPSILON);
            let late = (1.0 - at) * BEND_TRAVEL * beat.walk;
            let yaw = side * share * (TAU * (cycle - hind - late)).det_cos();
            let bow = flexed * share;
            let twist = (shoulders - tipped) / count;
            pose.rotations[joint] *= Rot::y(yaw) * Rot::x(bow) * Rot::z(twist);
            across += yaw;
            along += bow;
        }
    }
    pose.rotations[root] *= Rot::y(-0.5 * across) * Rot::x(-0.5 * along);
    // Bent, a back does not carry its two ends where a straight one did. They are
    // put where the ride has them, which is what the body was let down for: a
    // wolf's withers stood 16 mm above that at a gallop, and the leg about to
    // leave the ground pulled the whole trunk down for the frame.
    let bent = pose.forward_to(rig, &[girdle]).positions[girdle];
    let hips = seat + pose.translation + pose.rotations[root] * lever;
    let off = (shoulder - hip) - (bent.y - hips.y);
    let level = off.det_atan2((bent.z - hips.z).max(f32::EPSILON));
    pose.rotations[root] *= Rot::x(-level);
    pose.translation.y = hip - (seat + pose.rotations[root] * lever).y;

    if head_level {
        let inherited =
            Rot::x(-pitch - level) * Rot::y(0.5 * across) * Rot::x(0.5 * along) * Rot::z(shoulders);
        relevel_head(rig, pose, inherited);
    }
    // The neck: as low as this kind carries it, a nod as each fore comes to
    // bear, and the trunk's own pitch taken back off its long lever.
    let nodding = beat.read(terms.nod) * twice * (1.0 - beat.gallop) * going;
    let swing = pitch * NECK_TAKES_PITCH;
    let reach = beat.read(terms.neck) * going;
    pose.rotations[girdle] *= Rot::x(nodding);
    pose.rotations[neck] *= Rot::x(reach + swing);
    if let Some(&head) = rig.in_zone(Zone::Head).first() {
        pose.rotations[head] *= Rot::x(-reach * terms.level - (swing + nodding) * NOD_HELD);
        // And what is left of the trunk's rise and fall, as much of it as this
        // kind's head stays still in: a horse nods in its walk and holds its
        // head at one height in its trot, over a back that rises and falls.
        let run = rig.joints[head].position - rig.joints[neck].position;
        let want = throat + (held[girdle] * (Rot::x(reach + nodding) * run)).y;
        let at = pose.forward_to(rig, &[head]).positions[head].y;
        let steadied =
            beat.read(terms.steady) * going * (at - want) / run.length().max(f32::EPSILON);
        pose.rotations[neck] *= Rot::x(steadied);
        pose.rotations[head] *= Rot::x(-steadied * NOD_HELD);
    }

    if two {
        let step = crate::anim::strider::Step {
            beat,
            going,
            cycle,
            left: hind,
        };
        crate::anim::strider::balance(rig, pose, gait, &step);
    }

    // The legs go back to where the step sent them.
    let turned_now = pose.forward(rig).rotations;
    for (index, &limb) in gait.limbs.iter().enumerate() {
        let (Some(chain), Some(home)) = (rig.limb_chain(limb), home_of(rig, limb)) else {
            continue;
        };
        let Some(&(_, offset, _)) = steps.asked.iter().find(|&&(of, _, _)| of == limb) else {
            continue;
        };
        if gait.phase(index, cycle).is_stance()
            && let Some(parent) = rig.joints[chain[0]].parent
        {
            pose.rotations[chain[0]] =
                turned_now[parent].inverse() * held[parent] * stepped[chain[0]];
        }
        solve_contact_as(rig, pose, limb, home + offset, Foot::Striding);
    }
    let placed = pose.forward(rig);
    for (limb, at) in &mut steps.placed {
        if let Some(&paw) = rig.in_zone(Zone::Extremity(*limb)).first() {
            *at = placed.positions[paw];
        }
    }

    // The tail sways with the hips, each joint behind the one before it, and
    // streams out as the animal goes faster.
    let tail = rig.tail();
    let (Some(&dock), Some(&tip)) = (tail.first(), tail.last()) else {
        return;
    };
    #[expect(clippy::cast_precision_loss, reason = "a tail is a handful of joints")]
    for (rank, &joint) in tail.iter().enumerate() {
        let late = cycle - rank as f32 * TAIL_LAG;
        let sway = beat.read(terms.tail) * going * (TAU * (late - hind)).det_sin();
        let wave = TAIL_WAVE * beat.gallop * harmonics(gait, late);
        pose.rotations[joint] *= Rot::y(sway) * Rot::x(wave);
    }
    let run = rig.joints[tip].position - rig.joints[dock].position;
    let hangs = (-run.y).det_atan2(-run.z);
    if hangs > 0.0 {
        let lifted = beat.read(terms.stream) * going;
        pose.rotations[dock] *= Rot::x(hangs.min(lifted));
    }
}

/// Puts a striding animal on its feet, in place of the flat plant, the roll
/// after it and [`super::articulate`]: every foot goes where the step sent it,
/// rolled as the step had it, once.
#[expect(
    clippy::too_many_arguments,
    reason = "one caller, every input a different thing it reads"
)]
pub(in crate::anim) fn tread<F>(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    steps: &Steps,
    cycle: f32,
    owned: &[Limb],
    config: &FootingConfig,
    ground: &F,
) -> Footing
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let mut footing = Footing::default();
    let Some(way) = rig.way.filter(|_| pose.fits(rig)) else {
        return footing;
    };
    let (terms, kin, beat) = (way.terms(), Kin::of(rig), Beat::of(gait));
    let goal = |limb: Limb| {
        let &(_, offset, _) = steps.asked.iter().find(|&&(of, _, _)| of == limb)?;
        Some(home_of(rig, limb)? + offset)
    };
    // The step has let the body down for its legs. What is laid over the walk,
    // or a trunk turned over uneven ground, may have taken one out of reach.
    let posed = pose.forward(rig);
    let mut short = 0.0f32;
    for (index, &limb) in gait.limbs.iter().enumerate() {
        let Phase::Stance(through) = gait.phase(index, cycle) else {
            continue;
        };
        if let (true, Some(goal), Some(top)) =
            (steps.stance.contains(&limb), goal(limb), top_of(rig, limb))
        {
            let need = needs(rig, limb, posed.positions[top], goal, STRETCH_MOST);
            short = short.max(need.unwrap_or(0.0) * bears(through));
        }
    }
    let drop = short.min(config.max_pelvis_drop);
    pose.translation.y -= drop;
    footing.pelvis_drop = drop;

    for (index, &limb) in gait.limbs.iter().enumerate() {
        let (Some(chain), Some(goal)) = (rig.limb_chain(limb), goal(limb)) else {
            continue;
        };
        let extremity = rig.in_zone(Zone::Extremity(limb));
        let [pad, ..] = extremity[..] else {
            continue;
        };
        let phase = gait.phase(index, cycle);
        let mut folded = 0.0;
        match phase {
            Phase::Stance(_) if steps.stance.contains(&limb) => {
                if solve_contact_as(rig, pose, limb, goal, Foot::Striding) {
                    footing.planted.push(limb);
                } else {
                    footing.straining.push(limb);
                }
            }
            Phase::Swing(t) if owned.contains(&limb) => {
                folded = fold_along(t) * beat.read(terms.fold);
                fold(rig, pose, limb, chain, pad, goal, folded, (kin, beat));
            }
            _ => {}
        }
        lay_toes(rig, pose, chain, pad, folded, (kin, beat), ground, |up| {
            let rolls = roll(rig, limb, terms, gait, stride, phase);
            (contact_heading(stride, phase), rolls, up)
        });
        if let Phase::Swing(t) = phase {
            let at = pose.forward_to(rig, &[pad]).positions[pad];
            let up = ground(at).map_or(Vec3::Y, |ground| ground.normal);
            let up = up.normalize_or(Vec3::Y);
            let off = (8.0 * t * (1.0 - t)).clamp(0.0, 1.0);
            let clear = kin.of_feet(CLAWS, 0.0) * kin.withers * off * off * (3.0 - 2.0 * off);
            lift_toes(rig, pose, chain, &extremity, up, clear, ground);
        }
    }
    footing
}

/// How far a foot folds at its deepest at this gait, in radians: `(wrist or
/// hock, toes)`.
fn folds(limb: Limb, (kin, beat): (Kin, Beat)) -> (f32, f32) {
    if !limb.is_fore() {
        return (-HOCK_FOLD, HIND_TOES_FOLD);
    }
    let of = |paws: (f32, f32), hooves: (f32, f32)| {
        let (walk, fast) = (kin.of_feet(paws.0, hooves.0), kin.of_feet(paws.1, hooves.1));
        fast + (walk - fast) * beat.walk
    };
    (
        of(CARPUS_FOLD_PAWS, CARPUS_FOLD_HOOVES),
        of(TOES_FOLD_PAWS, TOES_FOLD_HOOVES),
    )
}

/// Swings a leg to `goal`, folded `much` of the way.
#[expect(clippy::too_many_arguments, reason = "one caller")]
fn fold(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    chain: [usize; 3],
    pad: usize,
    goal: Vec3,
    much: f32,
    of: (Kin, Beat),
) {
    let rest = |joint: usize| rig.joints[joint].position;
    let fold = folds(limb, of).0 * limber(rig, limb) * much;
    let hang = rest(pad).distance(rest(chain[2]));
    let raised = Vec3::new(0.0, hang * (1.0 - fold.det_cos()), -hang * fold.det_sin())
        * of.0.of_feet(FOLD_RAISES_PAWS, FOLD_RAISES_HOOVES);
    let goal = goal + raised;
    stand(rig, pose, chain, goal, fold);
    let posed = pose.forward_to(rig, &[chain[0], chain[2], pad]);
    let root = posed.positions[chain[0]];
    let span = goal + (posed.positions[chain[2]] - posed.positions[pad]) - root;
    let long = rest(chain[0]).distance(rest(chain[1])) + rest(chain[1]).distance(rest(chain[2]));
    let long = long * folded_short(fold);
    let wrist = root + span.normalize_or_zero() * eased(span.length(), long);
    let wrist = short_of_fold(rig, chain, root, wrist);
    two_bone(rig, pose, chain, wrist, side_pole(rig, chain, root, wrist));
}

/// How much of its length a leg has whose foot is folded by `fold`.
///
/// A leg that folds bends at its elbow or its stifle with it. Left to its goal
/// alone it trails all but straight a third of the way and breaks in a jerk.
pub(super) fn folded_short(fold: f32) -> f32 {
    1.0 - FOLD_BENDS * fold.abs()
}

/// How far a leg of `long` reaches that is asked to reach `asked`: as far, until
/// it is as straight as a leg that bears ever is, and from there on ever less.
/// The same for a leg in the air and one on the ground, so nothing changes as
/// it lands.
pub(super) fn eased(asked: f32, long: f32) -> f32 {
    let knee = STRETCH * long;
    if asked <= knee {
        return asked;
    }
    let room = (0.998 - STRETCH) * long;
    let over = (asked - knee) / room;
    knee + room * over / (1.0 + over)
}

/// Lays the toes flat or along the roll of the step, or folds them in the air.
#[expect(clippy::too_many_arguments, reason = "one caller")]
fn lay_toes<F>(
    rig: &Rig,
    pose: &mut Pose,
    chain: [usize; 3],
    pad: usize,
    folded: f32,
    of: (Kin, Beat),
    ground: &F,
    step: impl Fn(Vec3) -> (f32, f32, Vec3),
) where
    F: Fn(Vec3) -> Option<Ground>,
{
    let Zone::Extremity(limb) = rig.joints[pad].zone else {
        return;
    };
    let at = pose.forward_to(rig, &[pad]).positions[pad];
    let up = ground(at)
        .map_or(Vec3::Y, |ground| ground.normal)
        .normalize_or(Vec3::Y);
    let (heading, rolls, up) = step(up);
    let flat = Rot::axis_angle(up, heading) * det::from_rotation_arc(Vec3::Y, up);
    let side = (flat * Vec3::Z).cross(up).normalize_or(-Vec3::X);
    let laid = turned_at(rig, pose, chain[2]).inverse() * Rot::axis_angle(side, -rolls) * flat;
    let flexed = 2.0 * laid.x.det_atan2(laid.w);
    let fold = folds(limb, of).1 * limber(rig, limb);
    pose.rotations[pad] = laid * Rot::x(folded * (fold - wrapped(flexed)));
}
