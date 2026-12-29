//! What a bird of [`crate::animal`] does otherwise than one of the winged plan:
//! its legs lie back under its tail in the air, and its neck has more joints than
//! two, so it is stretched, drawn in and carried by all of them.
//!
//! Nothing here touches a body whose [`Wings::aloft`](crate::Wings::aloft) says
//! nothing and whose neck is short, which is every body the winged plan builds.

use glam::{Quat, Vec3};

use super::rests::{self, held, planted, settled, smooth, sway};
use crate::anim::clip::{Clip, Key, Target, Track};
use crate::anim::emote::GET_UP;
use crate::anim::pose::Pose;
use crate::det::{self, DetMath, Rot};
use crate::plan::{Limb, Zone};
use crate::rig::Rig;
use crate::wing::Aloft;

/// How the shin and the shank of a bird in the air lie, as rises over level toward
/// the tail: the shin back along the belly and the shank under the tail's feathers.
/// Provenance: **chosen by render**.
const LAID_BACK: [f32; 2] = [-0.10, 0.06];

/// How far a stretched neck runs up from level, in radians: enough that the head
/// is not under the back. Provenance: **chosen by render**.
const NECK_RISES: f32 = 0.16;

/// How far its toes turn back with them. Provenance: **chosen by render**: in line
/// with the shank.
const TOES_BACK: f32 = 1.15;

/// Lays the legs back under the tail, `tuck` of the way.
///
/// **The thigh stays where it is**, as a bird's does, buried in the flank: the shin
/// lies back from the knee and the shank goes on from the ankle, each turned to where
/// it belongs once the trunk is level. Turned about the hip as one, a leg threw its
/// feet over the tail of a bird that stands low and let them hang under one that
/// stands upright.
pub(super) fn lay_back(rig: &Rig, pose: &mut Pose, tuck: f32) {
    if tuck <= 0.0 {
        return;
    }
    for limb in rig.ground_contacts() {
        let ways = LAID_BACK.map(|rises| Vec3::new(0.5, rises, -1.0));
        lay_leg(rig, pose, limb, ways, TOES_BACK, tuck);
    }
}

/// Turns the shin and the shank of one leg to the `ways` they are to run, of which
/// `x` is how much stays of the way aside they had, and its toes by `toes` round.
pub(super) fn lay_leg(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    ways: [Vec3; 2],
    toes: f32,
    share: f32,
) {
    let (Some(chain), Some(&foot)) = (
        rig.limb_chain(limb),
        rig.in_zone(Zone::Extremity(limb)).first(),
    ) else {
        return;
    };
    let line: Vec<usize> = chain
        .iter()
        .copied()
        .filter(|&joint| joint != foot)
        .collect();
    let shanks = line.len().saturating_sub(1);
    for (k, to) in (1..=shanks).zip(ways) {
        let joint = line[k];
        let next = line.get(k + 1).copied().unwrap_or(foot);
        let posed = pose.forward(rig);
        let way = posed.positions[next] - posed.positions[joint];
        let Some(way) = way.try_normalize() else {
            continue;
        };
        let to = Vec3::new(way.x * to.x, to.y, to.z).normalize();
        let turn = det::from_rotation_arc(way, to);
        let turn = det::slerp(Quat::IDENTITY, turn, share.min(1.0));
        let above = rig.joints[joint]
            .parent
            .map_or(Quat::IDENTITY, |parent| posed.rotations[parent]);
        pose.rotations[joint] = (above.inverse() * turn * posed.rotations[joint]).normalize();
    }
    pose.rotations[foot] = (pose.rotations[foot] * Rot::x(toes * share)).normalize();
}

/// Draws the right leg up under the belly, `share` of the way: the ankle bends as a
/// bird's does, its point to the rear, so the shank comes up ahead of it. A foot
/// that is only sent up there takes the whole leg back from the hip with it.
pub(crate) fn draw_up(rig: &Rig, pose: &mut Pose, share: f32) {
    if share > 0.0 {
        lay_leg(rig, pose, Limb::HindRight, DRAWN_UP, TOES_HANG, share);
    }
}

/// Lays the tail into the line of the back, `share` of the way.
pub(super) fn lay_tail(rig: &Rig, pose: &mut Pose, aloft: &Aloft, share: f32) {
    if let Some(&stub) = rig.in_zone(Zone::Tail).first() {
        let own = &mut pose.rotations[stub];
        *own = (*own * Rot::x(-aloft.tail * share)).normalize();
    }
}

/// Holds a neck in the air: above nought it is stretched ahead by so much, below
/// it is drawn in to the shoulders as a heron's is.
pub(super) fn hold_neck(rig: &Rig, pose: &mut Pose, share: f32) {
    if share > 0.0 {
        stretch(rig, pose, share);
        return;
    }
    let neck = rig.in_zone(Zone::Neck);
    let (Some(&base), Some(&head)) = (neck.first(), rig.in_zone(Zone::Head).first()) else {
        return;
    };
    if share == 0.0 || neck.len() < 3 {
        return;
    }
    let posed = pose.forward(rig);
    let (from, at) = (posed.positions[base], posed.positions[head]);
    let long = at.distance(from);
    let to = from + Vec3::new(0.0, 0.42, 0.34) * long;
    carry_head(rig, pose, &neck, head, (to - at) * -share);
}

/// Lays a long neck out ahead, `share` of the way from how it stands to a
/// straight line, and holds the head as it was.
fn stretch(rig: &Rig, pose: &mut Pose, share: f32) {
    let neck = rig.in_zone(Zone::Neck);
    let Some(&head) = rig.in_zone(Zone::Head).first() else {
        return;
    };
    if share <= 0.0 || neck.len() < 2 {
        return;
    }
    let held = pose.forward(rig).rotations[head];
    let ahead = Rot::x(-NECK_RISES) * Vec3::Z;
    for (k, &joint) in neck.iter().enumerate() {
        let posed = pose.forward(rig);
        let next = neck.get(k + 1).copied().unwrap_or(head);
        let way = (posed.positions[next] - posed.positions[joint]).normalize_or(Vec3::Z);
        // The lower ones first and the upper ones whole, or it would leave the
        // breast at an angle.
        let part = share * ((k + 1) as f32 / (neck.len() - 1) as f32).min(1.0);
        let to = way.lerp(ahead, part).normalize_or(way);
        let turn = det::from_rotation_arc(way, to);
        let above = rig.joints[joint]
            .parent
            .map_or(Quat::IDENTITY, |parent| posed.rotations[parent]);
        pose.rotations[joint] = (above.inverse() * turn * posed.rotations[joint]).normalize();
    }
    let posed = pose.forward(rig);
    let above = rig.joints[head]
        .parent
        .map_or(Quat::IDENTITY, |parent| posed.rotations[parent]);
    pose.rotations[head] = (above.inverse() * held).normalize();
}

/// Moves the head by `off` with every joint of a long neck, each from its base up
/// taking its share, the head's bearing and its height kept.
pub(super) fn carry_head(rig: &Rig, pose: &mut Pose, chain: &[usize], head: usize, off: Vec3) {
    let start = pose.forward(rig);
    let goal = start.positions[head] + off;
    let held = start.rotations[head];
    // Two rounds from the base bring it there to within a hair.
    for _ in 0..2 {
        for (k, &joint) in chain.iter().enumerate() {
            let posed = pose.forward(rig);
            let from = posed.positions[head] - posed.positions[joint];
            let to = goal - posed.positions[joint];
            let (Some(was), Some(now)) = (from.try_normalize(), to.try_normalize()) else {
                continue;
            };
            let turn = det::from_rotation_arc(was, now);
            let share = 1.0 / (chain.len() - k) as f32;
            let turn = det::slerp(Quat::IDENTITY, turn, share);
            let above = rig.joints[joint]
                .parent
                .map_or(Quat::IDENTITY, |parent| posed.rotations[parent]);
            pose.rotations[joint] = (above.inverse() * turn * posed.rotations[joint]).normalize();
        }
    }
    let posed = pose.forward(rig);
    let above = rig.joints[head]
        .parent
        .map_or(Quat::IDENTITY, |parent| posed.rotations[parent]);
    pose.rotations[head] = (above.inverse() * held).normalize();
}

/// Lays a head that is turned back down on the shoulders, `share` of the way: a neck
/// as long as a swan's comes back over its own root, where a short one has only to
/// turn.
pub(super) fn nestle(rig: &Rig, pose: &mut Pose, share: f32, side: f32) {
    let neck = rig.in_zone(Zone::Neck);
    let (Some(&base), Some(&head), Some(&stub), true) = (
        neck.first(),
        rig.in_zone(Zone::Head).first(),
        rig.in_zone(Zone::Tail).first(),
        is_one(rig) && share > 0.0,
    ) else {
        return;
    };
    let rest = |joint: usize| rig.joints[joint].position;
    let trunk = rest(base).distance(rest(stub)).max(1e-4);
    let long: f32 = neck
        .windows(2)
        .map(|pair| rest(pair[0]).distance(rest(pair[1])))
        .sum::<f32>()
        + rest(*neck.last().unwrap_or(&base)).distance(rest(head));
    let much = share * smooth(((long / trunk - LONG_NECKED[0]) / LONG_NECKED[1]).clamp(0.0, 1.0));
    if much <= 0.0 {
        return;
    }
    let posed = pose.forward(rig);
    let back = posed.positions[stub] - posed.positions[base];
    let level = Vec3::new(back.x, 0.0, back.z).normalize_or(-Vec3::Z);
    let left = level.cross(Vec3::Y);
    let [behind, over, aside] = NESTLED.map(|part| part * trunk);
    let line = back.normalize_or(-Vec3::Z);
    let goal = posed.positions[base] + line * behind + Vec3::Y * over + left * (aside * side);
    let from = posed.positions[head];
    for _ in 0..NESTLES {
        let at = pose.forward(rig).positions[head];
        carry_head(rig, pose, &neck, head, from.lerp(goal, much) - at);
    }
}

/// From which length of neck on, in trunks, a head comes to lie on the back, and over
/// how much more it does so all the way; how far behind the neck's root, over it and
/// aside it lies there; and how many rounds take it there.
/// Provenance: **chosen by render**.
const LONG_NECKED: [f32; 2] = [0.5, 0.35];
const NESTLED: [f32; 3] = [0.42, 0.26, 0.10];
const NESTLES: usize = 6;

/// How much of a leg's swing about its foot the shank takes, and how far it leans at
/// the most, in radians. A bird strides with its whole leg, the shank swinging over
/// the toes as far as the shin does; held upright, as it was, all of a
/// step had to come out of the shin, and a heron at a run sank to its belly at every
/// footfall. Provenance: **chosen by render**.
const SHANK_SWINGS: f32 = 0.8;
const SHANK_LEANS: f32 = 0.75;

/// How near its hip a bird's ankle comes, as a share of the way from where its leg
/// would be folded shut to where it stands, and over that at the most as a share of
/// the folded leg; and how far back the shank lies down to keep it there. **A bird
/// stands with its knee all but folded**, an owl within a centimetre of shut, so it
/// lifts a foot and lowers itself by laying its shank back, its ankle going out
/// behind it. Asked of the knee alone, a barn owl's thigh turned over two radians
/// in a frame at every step of a run. Provenance: **chosen by render**.
const ANKLE_KEEPS: f32 = 0.97;
const ANKLE_CLEARS: f32 = 0.4;
const SHANK_LIES: f32 = 1.25;

/// How far the shank under `chain` leans toward the way the bird faces, in radians,
/// its hip at `from` and its foot's pad, `contact`, at `to`: nought as it stands, and
/// on any other body.
pub(crate) fn shank_leans(
    rig: &Rig,
    chain: [usize; 3],
    contact: usize,
    from: Vec3,
    to: Vec3,
) -> f32 {
    if !is_one(rig) {
        return 0.0;
    }
    let rest = |joint: usize| rig.joints[joint].position;
    let swung = |leg: Vec3| leg.z.det_atan2(-leg.y);
    let off = swung(to - from) - swung(rest(contact) - rest(chain[0]));
    let leans = (-SHANK_SWINGS * off).clamp(-SHANK_LEANS, SHANK_LEANS);
    // How near the ankle may come, seen from the side.
    let [hip, knee, ankle] = chain.map(rest);
    let shut = (hip.distance(knee) - knee.distance(ankle)).abs();
    let slack = (hip.distance(ankle) - shut).max(0.0);
    let near = shut + (ANKLE_KEEPS * slack).min(ANKLE_CLEARS * shut);
    let shank = ankle - rest(contact);
    let aside = to.x + shank.x - from.x;
    let near = (near * near - aside * aside).max(0.0);
    // The shank against the line from the pad up to the hip: the further off it, the
    // further the ankle is from the hip.
    let line = from - to;
    let (high, long) = (
        (line.y * line.y + line.z * line.z).sqrt(),
        (shank.y * shank.y + shank.z * shank.z).sqrt(),
    );
    if high <= 1e-5 || long <= 1e-5 {
        return leans;
    }
    let least = ((high * high + long * long - near) / (2.0 * high * long))
        .clamp(-1.0, 1.0)
        .det_acos();
    let stands = shank.z.det_atan2(shank.y) - line.z.det_atan2(line.y);
    leans.min(-least - stands).max(-SHANK_LIES)
}

/// How far a bird's hips come down by its shank alone, laid back [`SHANK_CROUCHES`]
/// further than it stands: what a crouch has beside the fold of its knee.
pub(super) fn crouches(rig: &Rig, limb: Limb) -> f32 {
    let (true, Some(chain), Some(&contact)) = (
        is_one(rig),
        rig.limb_chain(limb),
        rig.in_zone(Zone::Extremity(limb)).first(),
    ) else {
        return 0.0;
    };
    let shank = rig.joints[chain[2]].position - rig.joints[contact].position;
    (shank.y - (Rot::x(-SHANK_CROUCHES) * shank).y).max(0.0)
}

/// See [`crouches`]. Provenance: **chosen by render**.
const SHANK_CROUCHES: f32 = 0.5;

/// Whether `rig` is a bird of [`crate::animal`].
#[must_use]
pub fn is_one(rig: &Rig) -> bool {
    rig.wings
        .as_ref()
        .is_some_and(|wings| wings.aloft.is_some())
}

/// Picking something off the ground.
pub const PECK: &str = "Peck";
/// Calling: the head up, the beak open, the crest raised.
pub const CALL: &str = "Call";
/// Showing off: a peacock's wheel, a cockatoo's crest, any other's fan.
pub const DISPLAY: &str = "Display";
/// Resting on one leg, the other drawn up into the belly. A state, held until
/// [`GET_UP`].
pub const ONE_LEG: &str = "One Leg";

/// The roster of these birds: the winged plan's bird's, and what is their own.
pub const ROSTER: &[&str] = &[
    "Perch",
    "Roost",
    ONE_LEG,
    GET_UP,
    "Preen",
    "Wing Stretch",
    "Shake",
    "Head Tilt",
    PECK,
    CALL,
    DISPLAY,
];

/// How long drawing a leg up and putting it down takes, in seconds: see
/// [`super::rests`]. Provenance: **chosen**.
pub(super) const ONE_LEG_TIME: [f32; 2] = [1.0, 0.7];

/// The clip of one of this module's own gestures on `rig`, or none.
pub(super) fn clip(rig: &Rig, name: &str) -> Option<Clip> {
    if !is_one(rig) {
        return None;
    }
    Some(match name {
        PECK => pecks(),
        CALL => calls(),
        DISPLAY => displays(rig),
        ONE_LEG => one_leg(rig),
        _ => return None,
    })
}

/// Down, three picks, and up again to swallow.
fn pecks() -> Clip {
    let down = [
        (0.0, 0.0),
        (0.18, 0.90),
        (0.23, 1.0),
        (0.32, 0.88),
        (0.37, 1.0),
        (0.46, 0.86),
        (0.51, 1.0),
        (0.60, 0.92),
        (0.80, 0.0),
        (1.0, 0.0),
    ];
    let open = [
        (0.0, 0.0),
        (0.16, 0.0),
        (0.20, 0.35),
        (0.24, 0.0),
        (0.34, 0.35),
        (0.38, 0.0),
        (0.48, 0.35),
        (0.52, 0.0),
        (0.80, 0.0),
        (0.86, 0.25),
        (0.92, 0.0),
        (1.0, 0.0),
    ];
    let mut tracks = vec![
        Track::new(Target::Peck, down.map(|(at, z)| Key::new(at, Vec3::Z * z))),
        Track::new(Target::Jaw, open.map(|(at, y)| Key::new(at, Vec3::Y * y))),
    ];
    tracks.extend(planted(&[Limb::HindLeft, Limb::HindRight]));
    Clip::new(tracks)
}

/// Three calls, the last one longest.
fn calls() -> Clip {
    let open = [
        (0.0, 0.0),
        (0.14, 0.0),
        (0.20, 0.8),
        (0.28, 0.1),
        (0.34, 0.8),
        (0.42, 0.1),
        (0.50, 1.0),
        (0.74, 0.8),
        (0.82, 0.0),
        (1.0, 0.0),
    ];
    let up = Vec3::new(0.0, 0.42, 0.0);
    let mut tracks = vec![
        held(Target::Gaze, up, [0.0, 0.18, 0.76, 1.0]),
        held(Target::Show, Vec3::Z * 0.7, [0.02, 0.2, 0.76, 0.98]),
        Track::new(Target::Jaw, open.map(|(at, y)| Key::new(at, Vec3::Y * y))),
    ];
    tracks.extend(planted(&[Limb::HindLeft, Limb::HindRight]));
    Clip::new(tracks)
}

/// The crest up or the train open, the tail fanned, the wings a little off the
/// flanks, the head turned slowly from side to side to be seen.
fn displays(rig: &Rig) -> Clip {
    // A bird with no crest and no train has its wings to show.
    let bare = rig.wings.as_ref().is_none_or(|own| own.shown.is_empty());
    let wings = if bare { LIFTED } else { DROOPED };
    let span = [0.0, 0.22, 0.78, 1.0];
    let mut tracks = vec![
        held(Target::Show, Vec3::Z, span),
        held(Target::Fan, Vec3::Z, span),
        Track::new(Target::Gaze, sway(0.2, 0.8, 2, 0.4, Vec3::X)),
    ];
    for limb in [Limb::ForeLeft, Limb::ForeRight] {
        tracks.push(held(Target::Wing(limb), wings, span));
    }
    tracks.extend(planted(&[Limb::HindLeft, Limb::HindRight]));
    Clip::new(tracks)
}

/// How a displaying bird carries its wings: see [`Target::Wing`].
/// Provenance: **chosen by render**.
const DROOPED: Vec3 = Vec3::new(0.12, 0.05, 0.0);
const LIFTED: Vec3 = Vec3::new(0.42, 0.34, -0.06);

/// How wide a beak opens at most, in radians: its hinge lies under the cheek, and
/// further open its lower half would come out of the head.
pub(crate) const GAPES: f32 = 0.34;

/// The right leg drawn up and the body over the left. **A state.**
fn one_leg(rig: &Rig) -> Clip {
    let leg = crate::anim::speed::leg_of(rig);
    let aside = rig
        .in_zone(Zone::Extremity(Limb::HindLeft))
        .first()
        .map_or(0.0, |&foot| {
            rig.joints[foot].position.x / leg.max(f32::EPSILON)
        });
    let mut tracks = vec![
        settled(Target::Root, Vec3::X * aside * 0.8, 0.45),
        settled(Target::Stork, Vec3::Z, 1.0),
    ];
    tracks.extend(planted(&[Limb::HindLeft]));
    Clip::new(tracks)
}

/// How the shin and the shank of a leg drawn up run, and how far its toes hang.
/// Provenance: **chosen by render**.
const DRAWN_UP: [Vec3; 2] = [Vec3::new(1.0, -1.0, -0.42), Vec3::new(1.0, 0.75, 1.0)];
const TOES_HANG: f32 = 2.2;

/// How steeply a pecking beak points down, in radians, and how far ahead of the
/// feet it meets the ground against the way from the hips to the neck.
/// Provenance: **chosen by render**.
const PECKS_DOWN: f32 = 1.05;
const PECKS_AHEAD: f32 = 0.85;

/// How far down a pecking bird crouches at most, in shares of its hips' height.
const CROUCHES: f32 = 0.45;

/// How near a head comes to the root of its neck in pecking, in shares of the
/// neck's length.
const FOLDS: f32 = 0.62;

/// The most a pecking bird tips its trunk, in radians.
const TIPS: f32 = 1.25;

/// How a bird's head is turned as it pecks with a beak whose `tip` is there from
/// its joint: down by so much from how the beak points at rest.
pub(crate) fn pecks_at(tip: Vec3) -> Quat {
    let dips = (-tip.y).det_atan2(tip.z.max(f32::EPSILON));
    Rot::x(PECKS_DOWN - dips)
}

/// Bends a bird down until its beak's tip is on the ground before its feet,
/// `share` of the way. See [`Target::Peck`].
///
/// **The body tips no further than the neck needs**: a flamingo picks at its toes
/// with its back level, and an owl, which has no neck, bows from the hips.
pub(crate) fn peck(rig: &Rig, pose: &mut Pose, share: f32) {
    let (Some(beak), Some(&head)) = (
        rig.wings.as_ref().and_then(|wings| wings.beak),
        rig.in_zone(Zone::Head).first(),
    ) else {
        return;
    };
    let neck = rig.in_zone(Zone::Neck);
    let Some(root) = (0..rig.len()).find(|&joint| rig.joints[joint].parent.is_none()) else {
        return;
    };
    let (Some(&base), true) = (neck.first(), share > 0.0) else {
        return;
    };
    let share = share.min(1.0);
    let start = pose.forward(rig);
    let mut hips = Vec3::ZERO;
    let mut feet = Vec3::ZERO;
    let mut floor = 0.0;
    for limb in [Limb::HindLeft, Limb::HindRight] {
        let (Some(&hip), Some(&foot)) = (
            rig.in_zone(Zone::UpperLimb(limb)).first(),
            rig.in_zone(Zone::Extremity(limb)).first(),
        ) else {
            return;
        };
        hips += start.positions[hip] * 0.5;
        feet += start.positions[foot] * 0.5;
        floor += (start.positions[foot].y - rig.joints[foot].position.y) * 0.5;
    }
    let long: f32 = neck
        .windows(2)
        .map(|two| {
            rig.joints[two[1]]
                .position
                .distance(rig.joints[two[0]].position)
        })
        .sum::<f32>()
        + neck.last().map_or(0.0, |&last| {
            rig.joints[head]
                .position
                .distance(rig.joints[last].position)
        });
    let from = start.positions[base];
    let trunk = from.distance(hips);
    let bearing = pecks_at(beak.tip);
    let tip = Vec3::new(from.x, floor, feet.z + trunk * PECKS_AHEAD);
    let mut goal = tip - bearing * beak.tip;
    // A hooked one meets the ground with its bend.
    goal.y = floor - (bearing * beak.bend).y;
    // A long neck picks further out: it does not fold up on itself.
    let (falls, least) = (from.y - goal.y, FOLDS * long);
    let out = (least * least - falls * falls).max(0.0).sqrt();
    goal.z = goal.z.max(from.z + out);
    let short = |pitch: f32| {
        let to = hips + Rot::x(pitch) * (from - hips);
        to.distance(goal) - long * 0.85
    };
    // What a tipped trunk and the neck leave over is for the legs to bend.
    let mut drop = 0.0;
    // The first pitch from which the neck reaches, found by halves.
    const STEPS: usize = 24;
    let mut pitch = TIPS;
    for k in 0..=STEPS {
        let at = TIPS * k as f32 / STEPS as f32;
        if short(at) <= 0.0 {
            let (mut low, mut high) = ((at - TIPS / STEPS as f32).max(0.0), at);
            for _ in 0..10 {
                let half = (low + high) * 0.5;
                if short(half) <= 0.0 {
                    high = half;
                } else {
                    low = half;
                }
            }
            pitch = high;
            break;
        }
    }
    let base_at = hips + Rot::x(pitch) * (from - hips);
    let gap = base_at - goal;
    let aside = Vec3::new(gap.x, 0.0, gap.z).length();
    let reach = long * 0.97;
    if gap.length() > reach {
        let up = (reach * reach - aside * aside).max(0.0).sqrt();
        drop = (gap.y - up).clamp(0.0, (hips.y - floor) * CROUCHES);
    }
    // Each joint of the neck goes its own way from where it is to where it is when
    // the beak is down: the neck unrolls ahead. With the head taken there in a
    // straight line it had to tie itself in a knot on the way, and a heron's threw
    // a joint over by 33 cm in a frame.
    let was: Vec<Quat> = neck.iter().map(|&joint| pose.rotations[joint]).collect();
    let at = start.positions[root];
    let (upright, stood) = (pose.rotations[root], pose.translation);
    let tip_by = |pose: &mut Pose, share: f32| {
        let turn = Rot::x(pitch * share);
        pose.rotations[root] = (turn * upright).normalize();
        pose.translation = stood + (hips - at) - turn * (hips - at) - Vec3::Y * drop * share;
    };
    tip_by(pose, 1.0);
    // A long neck has a long way to go: until it is there, or as near as it comes.
    for _ in 0..16 {
        let off = goal - pose.forward(rig).positions[head];
        if off.length() < 0.004 * trunk {
            break;
        }
        carry_head(rig, pose, &neck, head, off);
    }
    tip_by(pose, share);
    for (&joint, was) in neck.iter().zip(was) {
        pose.rotations[joint] = det::slerp(was, pose.rotations[joint], share);
    }
    let posed = pose.forward(rig);
    let above = rig.joints[head]
        .parent
        .map_or(Quat::IDENTITY, |parent| posed.rotations[parent]);
    let bearing = det::slerp(start.rotations[head], bearing, share);
    pose.rotations[head] = (above.inverse() * bearing).normalize();
}

/// How a standing bird looks about.
///
/// **A bird cannot turn its eyes, so its head does all the looking**: it holds
/// still in one bearing for a second or so, and is in the next within a tenth of
/// one. What an idle beast's fidget does every so often is a bird's whole way of
/// standing, so it has a clock of its own beside the idle's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct About {
    /// The seed of its looks, and how many there have been.
    seed: u32,
    looks: u32,
    /// How long this one has lasted, and how long it will, in seconds.
    since: f32,
    lasts: f32,
    /// The last bearing and this one: turned aside, up, and canted, in radians.
    was: Vec3,
    now: Vec3,
}

/// How long a turn of the head takes, in seconds.
/// Provenance: **chosen**: a head saccade of a hen or a pigeon is over within a
/// tenth of a second, and slower the heavier the bird.
const SNAPS: f32 = 0.11;
/// The shortest and the longest look, in seconds. Provenance: **chosen by render**.
const LOOKS: [f32; 2] = [0.5, 2.6];
/// The widest a look goes aside, up or down, and in its cant, in radians.
/// Provenance: **chosen by render**.
const WIDE: Vec3 = Vec3::new(1.05, 0.20, 0.20);

impl About {
    /// One that starts out looking ahead.
    #[must_use]
    pub fn seeded(seed: u64) -> Self {
        Self {
            seed: (seed ^ (seed >> 32)) as u32,
            ..Self::default()
        }
    }

    /// The `of`th chance of this look, from nought to one.
    fn chance(&self, of: u32) -> f32 {
        let mut x = self
            .seed
            .wrapping_mul(0x9e37_79b9)
            .wrapping_add(self.looks.wrapping_mul(0x85eb_ca6b))
            .wrapping_add(of.wrapping_mul(0xc2b2_ae35));
        x ^= x >> 16;
        x = x.wrapping_mul(0x7feb_352d);
        x ^= x >> 15;
        x = x.wrapping_mul(0x846c_a68b);
        x ^= x >> 16;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Goes on by `delta` seconds and turns the head to where it looks. Gives
    /// whether `rig` is a bird that looks so.
    pub fn look(&mut self, rig: &Rig, pose: &mut Pose, delta: f32) -> bool {
        self.look_by(rig, pose, delta, 1.0)
    }

    /// [`Self::look`], each look only `share` as wide.
    pub(crate) fn look_by(&mut self, rig: &Rig, pose: &mut Pose, delta: f32, share: f32) -> bool {
        if !is_one(rig) {
            return false;
        }
        self.since += delta.max(0.0);
        if self.since >= self.lasts {
            self.was = self.now;
            self.since = 0.0;
            self.looks = self.looks.wrapping_add(1);
            // Many short looks and a long one now and then.
            let long = self.chance(0);
            self.lasts = LOOKS[0] + (LOOKS[1] - LOOKS[0]) * long * long;
            // Every third look is ahead again, about.
            let wide = if self.chance(1) < 0.34 { 0.2 } else { 1.0 };
            let each = |of: u32| self.chance(of) * 2.0 - 1.0;
            self.now = Vec3::new(each(2) * wide, each(3), each(4) * wide) * WIDE;
        }
        let at = self.was.lerp(self.now, smooth(self.since / SNAPS)) * share;
        let Some(&head) = rig.in_zone(Zone::Head).first() else {
            return true;
        };
        // The upper neck gives a third of it and the head the rest, so a long
        // neck keeps its bow.
        let neck = rig.in_zone(Zone::Neck);
        let upper = &neck[neck.len() / 2..];
        let part = 0.34 / upper.len().max(1) as f32;
        for &joint in upper {
            rests::turn_in_body(rig, pose, joint, Rot::y(at.x * part));
        }
        let turn = Rot::y(at.x * 0.66) * Rot::x(-at.y) * Rot::z(at.z);
        rests::turn_in_body(rig, pose, head, turn);
        true
    }
}
