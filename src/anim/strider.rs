//! How an animal goes that stands on its hind legs with its trunk level: a
//! tyrannosaurus, a raptor, a duckbill.
//!
//! **Neither a person's way nor a bird's.** A person carries an upright trunk
//! over the feet, leans it into the walk and swings the arms against the legs. A
//! bird holds its head still and thrusts it, and is driven by its wings. This one
//! is a beam laid across a pair of hips: head, neck and chest before them, a heavy
//! tail behind them, and what moves is how the two ends answer each other.
//!
//! **The legs are any beast's hind legs**, thigh and long foot turning together
//! ([`super::quadruped::animal`]), and so are the ride, the roll of a foot over its
//! toes and the fold of a leg in the air. This module has what is left:
//!
//! - the feet land nearly in one line ([`narrowed`]), as the trackways have them;
//! - the hips go over the foot that bears, the tail swings against them and the
//!   chest is kept straight ([`balance`]);
//! - the arms are carried, and give a little with each step;
//! - at rest it squats on its long feet, and lies down on its belly ([`rest`]).
//!
//! Which bodies those are is asked in one place, [`crate::Rig::strides`]: one with
//! a way of going, which only the animals have, that stands on two legs.

use glam::{Quat, Vec3};
use std::f32::consts::TAU;

use super::gait::home_of;
use super::ground::Ground;
use super::manner::Beat;
use super::pose::Pose;
use super::{Gait, two_bone};
use crate::det::{self, DetMath, Rot};
use crate::plan::{Limb, Zone};
use crate::rig::Rig;

/// How much of the way to the middle line its feet land at a full walk.
///
/// Provenance: **the trackways**: a theropod's prints lie nearly one behind the
/// other, its pace angulation 160 to 175 degrees. Not all of that, or the legs of a
/// stout one would go through each other.
const NARROW: f32 = 0.55;

/// How far the feet of `limb` land in from where it stands, `going` of the way
/// under way.
pub(super) fn narrowed(rig: &Rig, limb: Limb, going: f32) -> Vec3 {
    let inward = home_of(rig, limb).map_or(0.0, |home| -home.x * NARROW);
    Vec3::X * (inward * going)
}

/// What of a stride the trunk of a strider answers, read where [`balance`] is
/// called.
pub(super) struct Step {
    pub beat: Beat,
    /// How far it is under way, `0..=1`.
    pub going: f32,
    pub cycle: f32,
    /// When the left foot lands.
    pub left: f32,
}

/// How far the hips go over the foot that bears, as a share of how far out the feet
/// land.
const OVER: f32 = 0.45;

/// How far the hips turn with the leg that reaches ahead, in radians, at a walk and
/// at a run.
const YAW: [f32; 2] = [0.075, 0.055];

/// How much of the hips' turn the back takes off again before the chest.
const STRAIGHT: f32 = 1.0;

/// How far each joint of the tail swings, against the hips, and how much later than
/// the one before it, in strides.
const SWINGS: f32 = 0.060;
const LATER: f32 = 0.055;

/// How far each joint of the tail gives as the hips fall and rise.
const NODS: f32 = 0.014;

/// How far the arms give with each step, and how far they are drawn up at a run.
const GIVES: f32 = 0.07;
const DRAWN: f32 = 0.30;

/// Carries the beam over the step: hips over the bearing foot, chest straight, tail
/// against them, arms along. Before the legs are put back where the step sent them.
pub(super) fn balance(rig: &Rig, pose: &mut Pose, gait: &Gait, step: &Step) {
    let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
        return;
    };
    let Some(home) = home_of(rig, Limb::HindLeft) else {
        return;
    };
    let turn = |moment: f32| (TAU * moment).det_cos();
    let run = 1.0 - step.beat.walk;
    // One when the left foot bears in the middle of its stance, and less one when
    // the right does.
    let bears = turn(step.cycle - step.left - gait.duty * 0.5);
    let out = home.x * (1.0 - NARROW * step.going);
    pose.translation.x += out * OVER * bears * step.going * (1.0 - 0.5 * run);

    // The left hip goes ahead with the left foot: as it lands it is furthest.
    let yaw = (YAW[0] + (YAW[1] - YAW[0]) * run) * step.going;
    let yaw = -yaw * turn(step.cycle - step.left);
    let lever = hips(rig) - rig.joints[root].position;
    let before = pose.rotations[root] * lever;
    pose.rotations[root] *= Rot::y(yaw);
    pose.translation += before - pose.rotations[root] * lever;
    let spine = super::gait::spine_to(rig, girdle(rig).unwrap_or(root));
    #[expect(clippy::cast_precision_loss, reason = "a spine is a handful of joints")]
    for &joint in &spine {
        pose.rotations[joint] *= Rot::y(-yaw * STRAIGHT / spine.len() as f32);
    }

    // The tail goes to the side of the leg that pushes back, later and later toward
    // its tip.
    #[expect(clippy::cast_precision_loss, reason = "a tail is a handful of joints")]
    for (rank, &joint) in rig.tail().iter().enumerate() {
        let late = step.cycle - step.left - 0.25 - rank as f32 * LATER;
        let swing = SWINGS * (1.0 - 0.45 * run) * step.going * turn(late);
        let nod = NODS * step.going * turn(2.0 * late);
        pose.rotations[joint] *= Rot::y(swing) * Rot::x(nod);
    }

    // The arms are carried: a little down as the chest comes down, and up against it
    // the faster it goes.
    for limb in [Limb::ForeLeft, Limb::ForeRight] {
        let Some([shoulder, elbow, wrist]) = rig.limb_chain(limb) else {
            continue;
        };
        let side = if limb.is_left() { 1.0 } else { -1.0 };
        let give =
            GIVES * step.going * (turn(2.0 * (step.cycle - step.left) - 0.2) + 0.35 * side * bears);
        let up = DRAWN * run * step.going;
        pose.rotations[shoulder] *= Rot::x(give + 0.5 * up);
        pose.rotations[elbow] *= Rot::x(-0.8 * give - up);
        pose.rotations[wrist] *= Rot::x(0.5 * give + 0.4 * up);
    }
}

/// The middle between its hips at rest.
fn hips(rig: &Rig) -> Vec3 {
    let tops = [Limb::HindLeft, Limb::HindRight].map(|limb| {
        rig.limb_chain(limb)
            .map_or(Vec3::ZERO, |[top, _, _]| rig.joints[top].position)
    });
    (tops[0] + tops[1]) * 0.5
}

/// The joint its neck and its arms leave from.
fn girdle(rig: &Rig) -> Option<usize> {
    rig.joints[*rig.in_zone(Zone::Neck).first()?].parent
}

/// Turns the beam `pitch` radians nose up about its hips, the feet staying where
/// they are.
pub(super) fn pitch(rig: &Rig, pose: &mut Pose, pitch: f32) {
    if pitch == 0.0 {
        return;
    }
    let feet = feet(rig, pose);
    turned(rig, pose, Rot::x(-pitch));
    for (limb, at) in feet {
        put(rig, pose, limb, at, 0.0, Vec3::Y);
    }
}

/// Turns the whole body about the middle of its hips.
fn turned(rig: &Rig, pose: &mut Pose, by: Quat) {
    let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
        return;
    };
    let lever = hips(rig) - rig.joints[root].position;
    let before = pose.rotations[root] * lever;
    pose.rotations[root] = by * pose.rotations[root];
    pose.translation += before - pose.rotations[root] * lever;
}

/// Where each of its feet is in `pose`.
fn feet(rig: &Rig, pose: &Pose) -> Vec<(Limb, Vec3)> {
    let posed = pose.forward(rig);
    [Limb::HindLeft, Limb::HindRight]
        .into_iter()
        .filter_map(|limb| {
            let pad = *rig.in_zone(Zone::Extremity(limb)).first()?;
            Some((limb, posed.positions[pad]))
        })
        .collect()
}

/// Stands the leg `limb` with its knuckle at `at` on ground that faces `up`, its
/// long foot laid back by `lean` radians from how it stands.
fn put(rig: &Rig, pose: &mut Pose, limb: Limb, at: Vec3, lean: f32, up: Vec3) {
    let (Some(chain), Some(&pad)) = (
        rig.limb_chain(limb),
        rig.in_zone(Zone::Extremity(limb)).first(),
    ) else {
        return;
    };
    let rest = |joint: usize| rig.joints[joint].position;
    let sole = det::from_rotation_arc(Vec3::Y, up);
    let foot = sole * Rot::x(-lean);
    let hock = at + foot * (rest(chain[2]) - rest(pad));
    let top = pose.forward_to(rig, &[chain[0]]).positions[chain[0]];
    let hock = super::quadruped::short_of_fold(rig, chain, top, hock);
    let pole = super::quadruped::side_pole(rig, chain, top, hock);
    // A leg folded under a heavy body has its knee out beside the belly.
    let side = if limb.is_left() { 1.0 } else { -1.0 };
    let pole = pole + Vec3::X * (side * KNEES_OUT * lean * top.distance(pole));
    two_bone(rig, pose, chain, hock, pole);
    let shank = pose.forward_to(rig, &[chain[1]]).rotations[chain[1]];
    pose.rotations[chain[2]] = shank.inverse() * foot;
    pose.rotations[pad] = foot.inverse() * sole;
}

/// How far out its knees go for each radian its long feet are laid back.
const KNEES_OUT: f32 = 0.35;

/// How high its long feet slope up behind its toes as it squats and as it lies, in
/// radians.
const LAID: [f32; 2] = [0.42, 0.16];

/// How high its belly stays over the ground as it squats, as a share of how high it
/// is when it stands.
const SQUATS: f32 = 0.20;

/// How far nose up it squats, in radians.
const SITS_UP: f32 = 0.14;

/// How far behind the middle of its feet its hips come down, as a share of their
/// height.
const BEHIND: f32 = 0.10;

/// Poses it `down` of the way into a squat, or, where `lies`, onto its belly.
///
/// A theropod at rest is known from its prints: both long feet flat, the seat bone
/// between the heels, the belly on the ground before them. So the feet stay where
/// they stood, the hocks come down behind them, and the beam sinks level between the
/// knees; the tail lies down along the ground behind and the neck is drawn back.
pub(super) fn rest(
    rig: &Rig,
    pose: &mut Pose,
    lies: bool,
    down: f32,
    ground: &dyn Fn(Vec3) -> Option<Ground>,
) {
    let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
        return;
    };
    if !pose.fits(rig) || down <= 0.0 {
        return;
    }
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let share = ease(down);
    let feet = feet(rig, pose);
    let stands = Pose::rest(rig).forward(rig);
    let low = |zones: &dyn Fn(Zone) -> bool| super::rest::lowest_in(rig, &stands, zones);
    let belly = low(&|zone| matches!(zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest));
    let [seat, chest] = [
        low(&|zone| zone == Zone::Pelvis),
        low(&|zone| zone == Zone::Chest),
    ];
    // The ground it settles onto: under its feet, facing as it does there.
    let mut up = Vec3::ZERO;
    let mut under = Vec3::ZERO;
    #[expect(clippy::cast_precision_loss, reason = "it has two feet")]
    let count = feet.len().max(1) as f32;
    for &(limb, at) in &feet {
        let there = ground(at);
        up += there.map_or(Vec3::Y, |there| there.normal);
        let stood = home_of(rig, limb).map_or(0.0, |home| home.y);
        let floor = there.map_or(at.y - stood, |there| there.position.y);
        under += Vec3::new(at.x, floor, at.z) / count;
    }
    let up = up.normalize_or(Vec3::Y);
    let onto = det::from_rotation_arc(Vec3::Y, up);

    // How its trunk is turned: along the ground, and level on it from seat to
    // breast where it lies.
    let nose = if lies {
        let hip = hips(rig);
        let breast = girdle(rig).map_or(hip, |joint| rig.joints[joint].position);
        -(chest - seat).det_atan2((breast.z - hip.z).max(f32::EPSILON))
    } else {
        SITS_UP
    };
    let before = pose.forward(rig);
    let lever = hips(rig) - rig.joints[root].position;
    let hip_now = before.positions[root] + before.rotations[root] * lever;
    let turn = det::slerp(Quat::IDENTITY, onto, share) * Rot::x(-nose * share);
    pose.rotations[root] = turn * pose.rotations[root];
    let clear = if lies { 0.0 } else { belly * SQUATS };
    let hip_height = hips(rig).y;
    let to = under + onto * Vec3::new(0.0, hip_height - belly + clear, -BEHIND * hip_height);
    let hip = hip_now.lerp(to, share);
    pose.translation +=
        hip - hip_now + before.rotations[root] * lever - pose.rotations[root] * lever;

    // The feet stay, their hocks coming down behind them ahead of the body.
    let heel = ease(down * 1.25);
    let folded = |pose: &mut Pose| {
        for &(limb, at) in &feet {
            let Some(chain) = rig.limb_chain(limb) else {
                continue;
            };
            let Some(home) = home_of(rig, limb) else {
                continue;
            };
            let foot = rig.joints[chain[2]].position - home;
            let slopes = foot.y.det_atan2(-foot.z);
            let lean = (slopes - LAID[usize::from(lies)]).max(0.0) * heel;
            let up = ground(at).map_or(Vec3::Y, |there| there.normal);
            put(rig, pose, limb, at, lean, up.normalize_or(Vec3::Y));
        }
    };
    folded(pose);
    // A thigh as heavy as a tyrannosaurus's is lower than its belly once it is folded,
    // and then the thighs are what it lies on.
    for _ in 0..3 {
        let low = super::rest::lowest_in(
            rig,
            &pose.forward(rig),
            |zone| matches!(zone, Zone::UpperLimb(limb) | Zone::LowerLimb(limb) if !limb.is_fore()),
        );
        let short = under.y - low.min(knuckles(rig, pose));
        if short <= 0.0 {
            break;
        }
        pose.translation.y += short;
        folded(pose);
    }

    // The tail goes down until each piece of it lies on the ground.
    let tail = rig.tail();
    let lays = if lies { share } else { 0.75 * share };
    for pair in tail.windows(2) {
        let posed = pose.forward_to(rig, &[pair[0], pair[1]]);
        let run = posed.positions[pair[1]] - posed.positions[pair[0]];
        let long = run.length().max(f32::EPSILON);
        let over = (posed.positions[pair[1]] - under).dot(up) - rig.joints[pair[1]].radius;
        let now = (run.dot(up) / long).clamp(-1.0, 1.0).det_asin();
        let want = ((run.dot(up) - over) / long).clamp(-0.7, 0.7).det_asin();
        let by = (want - now).clamp(-TAIL_BENDS, TAIL_BENDS) * lays;
        // A turn about the left carries what points back up.
        let side = posed.rotations[pair[0]];
        let axis = side.inverse() * onto * Vec3::X;
        pose.rotations[pair[0]] *= Rot::axis_angle(axis, by);
    }

    // The neck gives a little, and the arms are drawn up off the ground.
    let drawn = if lies { RESTS_NECK } else { -0.4 * RESTS_NECK };
    let necks = rig.in_zone(Zone::Neck);
    #[expect(clippy::cast_precision_loss, reason = "a neck is a handful of joints")]
    for &joint in &necks {
        pose.rotations[joint] *= Rot::x(drawn * share / necks.len() as f32);
    }
    if let Some(&head) = rig.in_zone(Zone::Head).first() {
        pose.rotations[head] *= Rot::x((nose - drawn) * share);
    }
    arms_up(rig, pose, under.y);
}

/// How low the bones of folded wings reach: a flying reptile rests on its knuckles as
/// much as on its belly. Nothing on one without wings.
fn knuckles(rig: &Rig, pose: &Pose) -> f32 {
    if rig.folds.is_empty() {
        return f32::MAX;
    }
    let posed = pose.forward(rig);
    let folds = rig.folds.iter().map(|own| posed.positions[own.joint].y);
    folds.fold(f32::MAX, f32::min) - KNUCKLE * rig.joints[0].position.y
}

/// How thick a knuckle is, in heights of the hips.
const KNUCKLE: f32 = 0.05;

/// Draws the arms up by the least that takes hands and feathers off a floor at this
/// height, as far as they go: a grazer that lowers its beak to the grass has arms
/// long enough to put them into it.
pub(super) fn arms_up(rig: &Rig, pose: &mut Pose, floor: f32) {
    let was = pose.clone();
    let drawn_up = |by: f32| {
        let mut pose = was.clone();
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            let Some([shoulder, elbow, wrist]) = rig.limb_chain(limb) else {
                continue;
            };
            pose.rotations[shoulder] *= Rot::x(ARMS_UP[0] * by);
            pose.rotations[elbow] *= Rot::x(-ARMS_UP[1] * by);
            pose.rotations[wrist] *= Rot::x(ARMS_UP[2] * by);
        }
        pose
    };
    let clear = |pose: &Pose| {
        let low = super::rest::lowest_in(rig, &pose.forward(rig), |zone| {
            matches!(zone, Zone::UpperLimb(limb) | Zone::LowerLimb(limb) | Zone::Extremity(limb)
                if limb.is_fore())
        });
        low >= floor
    };
    if !clear(pose) {
        let (mut least, mut most) = (0.0f32, 1.0f32);
        for _ in 0..8 {
            let middle = 0.5 * (least + most);
            if clear(&drawn_up(middle)) {
                most = middle;
            } else {
                least = middle;
            }
        }
        *pose = drawn_up(most);
    }
}

/// How far shoulder, elbow and wrist turn to draw an arm all the way up beside the
/// chest, in radians.
const ARMS_UP: [f32; 3] = [1.25, 1.9, 0.5];

/// How far each joint of a lying tail bends at most, in radians.
const TAIL_BENDS: f32 = 0.42;

/// How far down the neck goes as it lies, in radians.
const RESTS_NECK: f32 = 0.30;

/// How far under its height a strider that stops still stands at most, in heights of its
/// hips: what a run bends its knees by. What a hill lets it down by comes on top of
/// that and is not to be risen out of, or each stop on the way up would let it down by
/// the hill once more.
pub(super) const SETTLES: f32 = 0.07;

/// How far a leaping strider's beam dips as it gathers and rises as it lands, in
/// radians.
pub(super) const LEAPS: f32 = 0.16;
