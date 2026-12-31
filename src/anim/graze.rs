//! A four-legged body with its muzzle in the grass (#370's beasts, at their
//! commonest occupation).
//!
//! **A gaze does not get there.** [`super::gaze::look_at`] turns the last three
//! joints before the face and leaves the girdle alone, because a glance is over
//! a standing body; a sheep that looks straight down at its own feet still has
//! its muzzle a hand's breadth off the ground. A grazing animal puts its whole
//! forehand to it: the fores give a little, the neck goes down from between the
//! shoulder blades, and the face hangs all but upright off the end of it.
//!
//! How much of each is worked out once per body, from its own bones: a horse
//! needs most of what a neck has, a rabbit next to nothing, and a giraffe does
//! not arrive at all and is left as low as it goes.

use glam::{Quat, Vec3};

use super::ik::two_bone;
use super::pose::Pose;
use super::quadruped::sink_end;
use crate::det::{self, DetMath, Rot};
use crate::plan::Zone;
use crate::rig::{Rig, landmark};

/// The furthest the trunk sinks at the front (rad): the fores bend for it.
const SINKS: f32 = 0.2;
/// The furthest the girdle the neck hangs from turns (rad).
const GIRDLE: f32 = 0.55;
/// The furthest the first joint of the neck turns (rad), and all the others
/// between it and the head together. **Most of it at the root**: a neck bent
/// evenly along its length is past the upright where the head begins, and the
/// face then looks back at the feet.
const NECK: [f32; 2] = [0.95, 0.3];
/// The furthest the head turns on the neck, up and down (rad).
const HEAD: [f32; 2] = [-1.25, 0.9];
/// How steeply the face hangs at the end of it (rad below level).
const FACE: f32 = 1.2;
/// How far off the ground the muzzle's own joint stays, in its distance from
/// the back of the head: the lips are below it.
const LIPS: f32 = 0.17;
/// How finely the sums are done.
const HALVINGS: usize = 24;

/// How one body gets its muzzle to the ground, ready to be laid over a pose.
#[derive(Clone, Debug, PartialEq)]
pub struct Graze {
    /// How far the trunk sinks at the front (rad).
    sinks: f32,
    /// The joints that turn, the girdle first and the head last, and how far
    /// each does (rad), nose down.
    turns: Vec<(usize, f32)>,
    /// The muzzle's joint.
    muzzle: usize,
    /// How high the muzzle's joint stands over the ground at the end of it.
    clear: f32,
    /// Whether it gets there.
    reaches: bool,
}

impl Graze {
    /// How `rig` grazes, or `None` for a body that does not go on four legs or
    /// has no neck to put down.
    #[must_use]
    pub fn of(rig: &Rig) -> Option<Self> {
        if !rig.four_legged() {
            return None;
        }
        let head = *rig.in_zone(Zone::Head).first()?;
        let mut chain = vec![head];
        let mut at = head;
        while let Some(parent) = rig.joints[at].parent {
            match rig.joints[parent].zone {
                Zone::Neck => chain.push(parent),
                // The girdle, and no further: below it is the trunk.
                Zone::Chest if chain.len() > 1 => {
                    chain.push(parent);
                    break;
                }
                _ => break,
            }
            at = parent;
        }
        if chain.len() < 2 {
            return None;
        }
        chain.reverse();
        let muzzle = muzzle_of(rig, head)?;
        let face = rig.joints[muzzle].position - rig.joints[head].position;
        // A body's own ground is at nought.
        let aims = LIPS * face.length();
        let hangs = FACE - (-face.y).det_atan2(face.z);
        let girdled = rig.joints[chain[0]].zone == Zone::Chest;
        let at = |much: f32| {
            let last = chain.len() - 1;
            #[expect(clippy::cast_precision_loss, reason = "a handful of joints")]
            let others = last.saturating_sub(1 + usize::from(girdled)).max(1) as f32;
            let mut turns = Vec::with_capacity(chain.len());
            let mut so_far = SINKS * much;
            for (index, &joint) in chain.iter().enumerate() {
                let turn = if index == last {
                    (hangs - so_far).clamp(HEAD[0], HEAD[1])
                } else if index == 0 && girdled {
                    GIRDLE * much
                } else if index == usize::from(girdled) {
                    NECK[0] * much
                } else {
                    NECK[1] * much / others
                };
                so_far += turn;
                turns.push((joint, turn));
            }
            let mut graze = Self {
                sinks: SINKS * much,
                turns,
                muzzle,
                clear: 0.0,
                reaches: false,
            };
            let mut pose = Pose::rest(rig);
            graze.lay(rig, &mut pose, 1.0, 0.0);
            graze.clear = pose.forward(rig).positions[muzzle].y;
            graze.reaches = graze.clear <= aims + 1.0e-3;
            graze
        };
        // The muzzle goes down all the way, so halving finds where it arrives.
        let whole = at(1.0);
        if !whole.reaches {
            return Some(whole);
        }
        let (mut short, mut there) = (0.0, whole);
        let mut long = 1.0;
        for _ in 0..HALVINGS {
            let middle = 0.5 * (short + long);
            let tried = at(middle);
            if tried.reaches {
                (long, there) = (middle, tried);
            } else {
                short = middle;
            }
        }
        Some(there)
    }

    /// Whether the muzzle gets to the ground.
    #[must_use]
    pub fn reaches(&self) -> bool {
        self.reaches
    }

    /// The joint at the tip of the muzzle, and how high it stands over level
    /// ground once the head is all the way down, in the body's own metres.
    #[must_use]
    pub fn muzzle(&self) -> (usize, f32) {
        (self.muzzle, self.clear)
    }

    /// Lays the head down over `pose`, `share` of the way (`0` not at all, `1`
    /// into the grass) and swung `side` radians to the body's left.
    ///
    /// What the neck and the head were doing gives way to it by the same share.
    /// The feet stay where `pose` has them, whether they stand or step.
    pub fn lay(&self, rig: &Rig, pose: &mut Pose, share: f32, side: f32) {
        let share = share.clamp(0.0, 1.0);
        if share <= 0.0 || !pose.fits(rig) {
            return;
        }
        // The legs hang from what turns here, and stay where they stand.
        let stood = pose.forward(rig);
        let legs: Vec<[usize; 3]> = rig
            .ground_contacts()
            .into_iter()
            .filter_map(|limb| rig.limb_chain(limb))
            .collect();
        sink_end(rig, pose, -self.sinks * share);
        let last = self.turns.len() - 1;
        for (index, &(joint, turn)) in self.turns.iter().enumerate() {
            let mut own = Rot::x(turn * share);
            // The swing is the neck's, from its root on.
            if index == 1.min(last) {
                own = Rot::y(side * share) * own;
            }
            let was = pose.rotations[joint];
            pose.rotations[joint] = if index == 0 && last > 0 {
                own * was
            } else {
                own * det::slerp(was, Quat::IDENTITY, share)
            };
        }
        for chain in legs {
            let [_, knee, foot] = chain;
            two_bone(
                rig,
                pose,
                chain,
                stood.positions[foot],
                stood.positions[knee],
            );
            if let Some(parent) = rig.joints[foot].parent {
                let holds = pose.forward_to(rig, &[parent]).rotations[parent];
                pose.rotations[foot] = holds.inverse() * stood.rotations[foot];
            }
        }
    }
}

/// The tip of the muzzle: whatever stands furthest ahead on the middle line of
/// the head's own joints.
fn muzzle_of(rig: &Rig, head: usize) -> Option<usize> {
    let mut on_head = vec![false; rig.len()];
    on_head[head] = true;
    let mut tip: Option<(usize, f32)> = None;
    for joint in 0..rig.len() {
        let Some(parent) = rig.joints[joint].parent else {
            continue;
        };
        if !on_head[parent] || rig.joints[joint].zone != Zone::Head {
            continue;
        }
        on_head[joint] = true;
        let from: Vec3 = rig.joints[joint].position - rig.joints[head].position;
        let ahead = from.dot(landmark::FORWARD);
        if from.x.abs() < 0.2 * ahead && tip.is_none_or(|(_, best)| ahead > best) {
            tip = Some((joint, ahead));
        }
    }
    tip.map(|(joint, _)| joint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal::species;
    use crate::plan::BodyPlan;

    fn rig_of(kind: &str) -> Rig {
        let params = crate::animal::named(kind);
        Rig::from_skeleton(&params.skeleton(&crate::Composites::default())).expect("rigs")
    }

    /// What eats grass gets to it.
    #[test]
    fn those_who_graze_reach_the_grass() {
        for kind in [
            "horse",
            "pony",
            "donkey",
            "zebra",
            "red deer",
            "fallow deer",
            "reindeer",
            "cow",
            "highland cow",
            "goat",
            "sheep",
            "rabbit",
            "wild boar",
            "pig",
        ] {
            let rig = rig_of(kind);
            let graze = Graze::of(&rig).expect("grazes");
            let (muzzle, clear) = graze.muzzle();
            let stands = rig.joints[muzzle].position.y;
            println!("{kind:14} {:.3} -> {clear:.3} {}", stands, graze.reaches());
            assert!(clear < 0.1 || clear < 0.2 * stands, "{kind}: {clear}");
        }
    }

    /// Whatever goes on four legs keeps its feet where they stand, halfway down
    /// and all the way, and the head comes down as it is laid down.
    #[test]
    fn the_feet_stay_and_the_head_goes_down() {
        let mut graze_at_all = 0;
        for name in species::ALL.iter().map(|one| one.name) {
            let rig = rig_of(name);
            let Some(graze) = Graze::of(&rig) else {
                continue;
            };
            graze_at_all += 1;
            let rest = Pose::rest(&rig).forward(&rig);
            let mut last = f32::MAX;
            for share in [0.0, 0.5, 1.0] {
                let mut pose = Pose::rest(&rig);
                graze.lay(&rig, &mut pose, share, 0.2);
                let posed = pose.forward(&rig);
                assert!(posed.positions.iter().all(|at| at.is_finite()), "{name}");
                for limb in rig.ground_contacts() {
                    let [_, _, foot] = rig.limb_chain(limb).expect("a leg");
                    let off = posed.positions[foot].distance(rest.positions[foot]);
                    assert!(off < 0.02, "{name}: {limb:?} {off} at {share}");
                }
                let muzzle = posed.positions[graze.muzzle().0].y;
                assert!(muzzle <= last + 1.0e-3, "{name}: up at {share}");
                last = muzzle;
            }
        }
        assert!(graze_at_all > 50, "{graze_at_all}");
    }

    /// Nobody on two legs is put to grass.
    #[test]
    fn a_bird_does_not_graze() {
        assert_eq!(Graze::of(&rig_of("songbird")), None);
    }
}
