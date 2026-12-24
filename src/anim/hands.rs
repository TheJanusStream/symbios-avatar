//! What a person's arms and hands do beyond reaching: which way a palm faces,
//! how a turn of the hand is shared down the arm, and how the fingers open.
//!
//! The clips this crate carries were written for a hand held palm down at the
//! end of a straight arm, its fingers nearly flat. A person built from a
//! measured figure rests otherwise: the forearm is rolled so that the thumb
//! leads, and the fingers are softly closed. And their skin asks for more: the
//! hand hangs from the wrist, not from the contact beyond it, and a turn made
//! all at one joint wrings the skin round it. So all three are put right here,
//! once, and every clip goes through it: [`settle`] after anything that poses
//! an arm, [`Rebase`] on reading a baked clip.
//!
//! Nothing here touches a rig without a [`Build`](crate::rig::Build).

use glam::{Mat3, Quat, Vec3};

use super::person::{SIDES, ease};
use super::pose::Pose;
use crate::det::{self, DetMath, Rot};
use crate::plan::{Limb, Zone};
use crate::rig::Rig;

/// How far the hand may bend against the forearm, in radians.
const WRIST: f32 = 1.05;

/// How much of a turn of the upper arm the shoulder takes, at most, in
/// radians; the elbow takes the rest.
const SHOULDER: f32 = 0.8;

/// How much of a turn of the hand the forearm takes.
const FOREARM: f32 = 0.55;

/// The fingers of one hand, each from its knuckle out, the index first and the
/// thumb last.
type Digits = [[usize; 4]; 5];

/// The joints of one arm and the way its hand is built.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hand {
    /// Shoulder, elbow, wrist.
    pub chain: [usize; 3],
    /// Which side of the body it is on, `1` the left.
    pub side: f32,
    /// From the wrist to the middle knuckle.
    pub along: Vec3,
    /// Out of the palm.
    pub palm: Vec3,
    digits: Digits,
}

/// The hand of a person's arm, or `None` for any other limb or body.
pub(crate) fn of(rig: &Rig, limb: Limb) -> Option<Hand> {
    rig.build?;
    let side = match limb {
        Limb::ForeLeft => SIDES[0],
        Limb::ForeRight => SIDES[1],
        _ => return None,
    };
    let chain = rig.limb_chain(limb)?;
    let joints = rig.in_zone(Zone::Extremity(limb));
    let mut digits = Digits::default();
    for (digit, joints) in digits.iter_mut().zip(joints.get(1..21)?.chunks(4)) {
        digit.copy_from_slice(joints);
    }
    let at = |joint: usize| rig.joints[joint].position;
    let along = (at(digits[1][0]) - at(chain[2])).normalize_or_zero();
    let across = at(digits[0][0]) - at(digits[3][0]);
    let palm = along.cross(across).normalize_or_zero() * side;
    (along != Vec3::ZERO && palm != Vec3::ZERO).then_some(Hand {
        chain,
        side,
        along,
        palm,
        digits,
    })
}

/// The part of `turn` that is about `axis`, as an angle within half a turn.
fn about(turn: Quat, axis: Vec3) -> f32 {
    let half = Vec3::new(turn.x, turn.y, turn.z)
        .dot(axis)
        .det_atan2(turn.w);
    let whole = half * 2.0;
    if whole > std::f32::consts::PI {
        whole - std::f32::consts::TAU
    } else if whole < -std::f32::consts::PI {
        whole + std::f32::consts::TAU
    } else {
        whole
    }
}

/// Shares the turns of one arm among its joints, leaving the shoulder, the
/// elbow and the wrist where the pose has them.
///
/// A real upper arm and forearm turn along their whole length; a skin bound to
/// three joints takes a turn at each of them, and tears where one takes it all.
/// `keeps` holds the hand facing the way it does, bent back no further than a
/// wrist goes; without it the hand lies in line with the forearm.
pub(crate) fn settle(rig: &Rig, pose: &mut Pose, limb: Limb, keeps: bool) {
    let Some(hand) = of(rig, limb) else {
        return;
    };
    let [shoulder, elbow, wrist] = hand.chain;
    let Some(collar) = rig.joints[shoulder].parent else {
        return;
    };
    let rest = |from: usize, to: usize| {
        (rig.joints[to].position - rig.joints[from].position).normalize_or(Vec3::NEG_Y)
    };
    let (upper, fore) = (rest(shoulder, elbow), rest(elbow, wrist));
    let posed = pose.forward(rig);
    let at = |joint: usize| posed.positions[joint];
    let above = posed.rotations[collar];
    let to_elbow = (at(elbow) - at(shoulder)).normalize_or(Vec3::NEG_Y);
    let to_wrist = (at(wrist) - at(elbow)).normalize_or(to_elbow);

    // The upper arm swung to where it points with no turn about itself, and
    // then how far it has to turn for the elbow to fold the way it does. Next
    // to straight, an elbow says nothing about that and no turn is made.
    let swung = det::from_rotation_arc(above * upper, to_elbow) * above;
    let folded = to_wrist - to_elbow * to_wrist.dot(to_elbow);
    let toward = swung.inverse() * folded;
    let front = (Vec3::Z - upper * upper.z).normalize_or(Vec3::Z);
    let turn = toward.dot(upper.cross(front)).det_atan2(toward.dot(front));
    let share = SHOULDER * turn.det_sin() * ease((folded.length() - 0.10) / 0.40);
    let upper_arm = swung * Rot::axis_angle(upper, share);

    let straight = det::from_rotation_arc(upper_arm * fore, to_wrist) * upper_arm;
    let (forearm, held) = if keeps {
        let local = straight.inverse() * posed.rotations[wrist];
        let rolled = about(local, fore);
        // Nothing of a turn that could as well be the other way round.
        let sure = 1.0 - ease((rolled.abs() - 2.2) / 0.9);
        let forearm = straight * Rot::axis_angle(fore, rolled * FOREARM * sure);
        // What is left is the hand's own: its roll, and a bend held to what a
        // wrist can do.
        let twist = Rot::axis_angle(fore, rolled);
        let bend = local * twist.inverse();
        let angle = 2.0 * bend.w.abs().min(1.0).det_acos();
        let bend = if angle > WRIST {
            det::slerp(Quat::IDENTITY, bend, WRIST / angle)
        } else {
            bend
        };
        (forearm, straight * bend * twist)
    } else {
        (straight, straight)
    };
    pose.rotations[shoulder] = above.inverse() * upper_arm;
    pose.rotations[elbow] = upper_arm.inverse() * forearm;
    pose.rotations[wrist] = forearm.inverse() * held;
}

/// Lifts the collar bone under a raised arm, as a shoulder blade turns with the
/// arm from about level up, and leaves the arm pointing where it does.
pub(crate) fn lift(rig: &Rig, pose: &mut Pose, limb: Limb) {
    let Some(hand) = of(rig, limb) else {
        return;
    };
    let [shoulder, elbow, _] = hand.chain;
    let Some(collar) = rig.joints[shoulder].parent else {
        return;
    };
    let posed = pose.forward(rig);
    let toward = posed.rotations[collar].inverse()
        * (posed.positions[elbow] - posed.positions[shoulder]).normalize_or_zero();
    let raised = 0.42 * ease((toward.y + 0.35) / 1.25);
    let turn = Rot::z(raised * hand.side);
    pose.rotations[collar] *= turn;
    pose.rotations[shoulder] = turn.inverse() * pose.rotations[shoulder];
}

/// Straightens the fingers of one hand, by `open` of the way to flat.
pub(crate) fn open(rig: &Rig, pose: &mut Pose, limb: Limb, open: f32) {
    let Some(hand) = of(rig, limb) else {
        return;
    };
    let at = |joint: usize| rig.joints[joint].position;
    let wrist = at(hand.chain[2]);
    for (digit, joints) in hand.digits.iter().enumerate() {
        let thumb = digit == 4;
        // A finger lies straight along the hand and a little apart from its
        // neighbour; a thumb only straightens along its own first bone.
        let flat = if thumb {
            (at(joints[1]) - at(joints[0])).normalize_or(hand.along)
        } else {
            let out = (at(joints[0]) - wrist).normalize_or(hand.along);
            let out = (hand.along * 0.62 + out * 0.38).normalize_or(hand.along);
            (out - hand.palm * out.dot(hand.palm)).normalize_or(hand.along)
        };
        let share = open.clamp(0.0, 1.0) * if thumb { 0.6 } else { 0.86 };
        let mut above = Quat::IDENTITY;
        for bone in joints.windows(2) {
            let run = (at(bone[1]) - at(bone[0])).normalize_or(flat);
            let turned = det::slerp(Quat::IDENTITY, det::from_rotation_arc(run, flat), share);
            pose.rotations[bone[0]] = above.inverse() * turned;
            above = turned;
        }
    }
}

/// How far a seated person's hands are on their thighs, by `much` of the way
/// from wherever they are.
pub(crate) fn on_thighs(rig: &Rig, pose: &mut Pose, much: f32) {
    let Some(build) = rig.build else {
        return;
    };
    if much <= 0.0 {
        return;
    }
    let tall = rig.extent() / 1.74;
    let posed = pose.forward(rig);
    for (arm, leg) in [
        (Limb::ForeLeft, Limb::HindLeft),
        (Limb::ForeRight, Limb::HindRight),
    ] {
        let (Some(hand), Some([hip, knee, _])) = (of(rig, arm), rig.limb_chain(leg)) else {
            continue;
        };
        let (hip, knee) = (posed.positions[hip], posed.positions[knee]);
        // On top of the thigh, a little past its middle, the fingers toward the
        // knee and a little in.
        let thick = (0.082 + 0.035 * build.heft) * tall;
        let goal = hip.lerp(knee, 0.62) + Vec3::Y * thick + Vec3::X * (hand.side * 0.012 * tall);
        let pole = posed.positions[hand.chain[0]]
            + Vec3::new(hand.side * 0.55, -0.6, -0.55) * rig.extent();
        let before = hand.chain.map(|joint| pose.rotations[joint]);
        super::ground::solve_contact_with(rig, pose, arm, goal, pole, super::ground::Foot::Stood);
        let along = Vec3::new(-hand.side * 0.22, -0.12, 1.0).normalize_or(Vec3::Z);
        point(rig, pose, &hand, Vec3::NEG_Y, along, 1.0);
        settle(rig, pose, arm, true);
        for (joint, before) in hand.chain.into_iter().zip(before) {
            pose.rotations[joint] = det::slerp(before, pose.rotations[joint], much.min(1.0));
        }
    }
}

/// Turns a hand to show its palm toward `palm` with its fingers along `fingers`,
/// by `much` of the way.
pub(crate) fn point(rig: &Rig, pose: &mut Pose, hand: &Hand, palm: Vec3, fingers: Vec3, much: f32) {
    let [_, elbow, wrist] = hand.chain;
    let posed = pose.forward(rig);
    let wanted = frame(palm, fingers) * frame(hand.palm, hand.along).inverse();
    let turned = det::slerp(posed.rotations[wrist], wanted, much.clamp(0.0, 1.0));
    pose.rotations[wrist] = posed.rotations[elbow].inverse() * turned;
}

/// The turn that carries `Y` to `up` and `Z` as near `ahead` as that leaves.
fn frame(up: Vec3, ahead: Vec3) -> Quat {
    let up = up.normalize_or(Vec3::Y);
    let ahead = (ahead - up * ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(up.cross(ahead), up, ahead))
}

/// Carries the arms of a clip baked on the planned body over to a person.
///
/// A baked turn says how far a bone has gone from the way that body rested, so
/// on a body that rests otherwise the same turn leaves it elsewhere: a person's
/// palms came out half a right angle round, and fingers already half closed
/// closed that much again, into a fist and past it. For each joint this holds
/// the turn from the person's rest to the planned one's, and a baked turn is
/// read between the two.
pub(crate) struct Rebase(Vec<(usize, Quat)>);

impl Rebase {
    /// How the planned hand's fingers are bent at rest, bone by bone, in
    /// radians from straight.
    const CURLED: [f32; 3] = [0.070, 0.209, 0.418];
    /// The same for its thumb, whose first bone also stands off the hand.
    const THUMB: [f32; 3] = [0.038, 0.115, 0.230];

    /// The two arms' of `rig`; empty on a body the clips were baked for.
    pub fn of(rig: &Rig) -> Self {
        let mut turns = Vec::new();
        for limb in [Limb::ForeLeft, Limb::ForeRight] {
            let Some(hand) = of(rig, limb) else {
                continue;
            };
            let at = |joint: usize| rig.joints[joint].position;
            let [_, elbow, wrist] = hand.chain;
            let out = (at(wrist) - at(elbow)).normalize_or(hand.along);
            let level = -(Vec3::Y - out * out.y).normalize_or(Vec3::NEG_Y);
            let palm = frame(level, out) * frame(hand.palm, hand.along).inverse();
            // The forearm carries its share of the roll between the two.
            let roll = Rot::axis_angle(out, about(palm, out) * FOREARM);
            turns.push((elbow, roll));
            turns.push((wrist, palm));
            for (digit, joints) in hand.digits.iter().enumerate() {
                let (first, bends) = if digit == 4 {
                    (
                        (out * 0.76 + Vec3::Z * 0.62 + level * 0.18).normalize_or(out),
                        Self::THUMB,
                    )
                } else {
                    (out, Self::CURLED)
                };
                for (bone, bend) in joints.windows(2).zip(bends) {
                    let (sine, cosine) = det::sin_cos(bend);
                    let was = (first * cosine + level * sine).normalize_or(first);
                    let is = palm * (at(bone[1]) - at(bone[0])).normalize_or(was);
                    turns.push((bone[0], det::from_rotation_arc(is, was) * palm));
                }
            }
        }
        Self(turns)
    }

    /// Reads the baked turns `pose` holds at the joints `moved` names, in
    /// place. Joints a clip leaves alone go with the one above them.
    pub fn read(&self, rig: &Rig, pose: &mut Pose, moved: impl Fn(usize) -> bool) {
        if self.0.is_empty() {
            return;
        }
        let mut turns = vec![Quat::IDENTITY; rig.len()];
        for joint in 0..rig.len() {
            let above = rig.joints[joint]
                .parent
                .map_or(Quat::IDENTITY, |parent| turns[parent]);
            let own = self.0.iter().find(|(of, _)| *of == joint);
            turns[joint] = match own {
                Some(&(_, turn)) if moved(joint) => {
                    pose.rotations[joint] = above.inverse() * pose.rotations[joint] * turn;
                    turn
                }
                _ if moved(joint) => {
                    pose.rotations[joint] = above.inverse() * pose.rotations[joint];
                    Quat::IDENTITY
                }
                _ => above,
            };
        }
    }
}
