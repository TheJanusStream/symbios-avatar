//! The bones under the skin, read off a page: the same graph of joints today's
//! four-legged plan stands on, so every gait, rest and gesture drives them.

use glam::{Vec2, Vec3};

use super::page::{Page, SKULL, TAIL};
use super::sculpt::{HeadFrame, place};
use crate::plan::{Anatomy, FootKind, Limb, Zone};
use crate::skeleton::{Node, Skeleton};

/// How many joints the body itself has: what the hide is held by, before the
/// lids, the jaw and the ears.
pub const BODY: usize = 6 + 2 + 4 + 5 + 2 * (5 + 6);

/// The joint a head nods about, which holds its skin.
pub const HEAD: usize = 27;
/// The joint of the cranium: what hangs on a head hangs on it.
pub const CRANIUM: usize = 30;
/// The tail's joints, from the root.
pub const TAILS: [usize; 5] = [2, 6, 10, 14, 18];
/// The joints the feet turn about: right hind, right fore, left hind, left
/// fore.
pub const KNUCKLES: [usize; 4] = [15, 34, 16, 35];
/// The joints over them, which hold the shanks: the hocks and the wrists.
pub const SHANKS: [usize; 4] = [11, 31, 12, 32];

/// The trunk's joints, from over the hips to between the blades.
pub const SPINE: [usize; 6] = [0, 1, 5, 9, 13, 17];
/// What holds a foreleg's skin down to its elbow: right and left in turn, from
/// the blade.
pub const ARMS: [usize; 6] = [22, 23, 25, 26, 28, 29];

/// Where the trunk's six joints stand between the hips and the withers.
const RINGS: [f32; 6] = [0.0, 0.26, 0.44, 0.62, 0.80, 1.0];

/// A foot past its knuckle: where the toes end.
pub(super) fn toes([y, z, x]: [f32; 3], foot: f32) -> Vec3 {
    Vec3::new(x, (y * 0.30).max(foot * 0.35), z + foot * 1.15)
}

/// How high the knuckle of a foreleg has to be that never comes to the ground.
const CARRIED: f32 = 0.30;

/// Where a foreleg ends: in toes on the ground, or, for an arm that is carried
/// under the chest, on along the hand.
fn fingers(fore: &[[f32; 3]; 5], foot: f32) -> Vec3 {
    let [wrist, knuckle] = [fore[3], fore[4]];
    if knuckle[0] < CARRIED {
        return toes(knuckle, foot);
    }
    let (from, to) = (place(wrist), place(knuckle));
    to + (to - from).normalize_or(Vec3::Z) * foot
}

/// A joint of a leg: where, its flesh's radius, its zone, and whether it lies
/// inside the trunk.
type Bone = (Vec3, f32, Zone, bool);

/// What the parts of an animal are.
#[must_use]
pub fn anatomy(hoofed: bool) -> Anatomy {
    Anatomy {
        feet: if hoofed {
            FootKind::Hooves
        } else {
            FootKind::Beast
        },
        ..Anatomy::BEAST
    }
}

/// The skeleton of a page, `tall` metres at the withers.
#[must_use]
pub fn skeleton(page: &Page, tall: f32, hoofed: bool) -> Skeleton {
    let mut out = Skeleton::new();
    out.anatomy = anatomy(hoofed);
    let node =
        |at: Vec3, radius: f32, zone: Zone| Node::new(at * tall, radius * tall).in_zone(zone);

    // The trunk, from over the hips to between the blades.
    let from = page.hind[0][1] + 0.03;
    let to = page.fore[0][1] + (page.fore[1][1] - page.fore[0][1]) * 0.40;
    let zones = [
        Zone::Pelvis,
        Zone::Abdomen,
        Zone::Abdomen,
        Zone::Chest,
        Zone::Chest,
        Zone::Chest,
    ];
    let mut spine = [0u32; 6];
    for (i, (share, zone)) in RINGS.into_iter().zip(zones).enumerate() {
        let z = from + (to - from) * share;
        let [_, top, bottom, wide, _] = page.trunk_at(z);
        let deep = (top - bottom) * 0.5;
        let radius = deep.max(wide);
        let ring = node(Vec3::new(0.0, bottom + deep, z), radius, zone)
            .with_scale(Vec2::new(wide, deep) / radius);
        spine[i] = if i == 0 {
            out.add_node(ring)
        } else {
            out.extend_from(spine[i - 1], ring)
        };
    }

    // The neck: from its root between the shoulders, and once more half way.
    let mut neck = spine[5];
    for section in [1, 3] {
        let [y, z, nape, throat, wide] = page.neck[section];
        let deep = (nape + throat) * 0.5;
        let radius = deep.max(wide);
        let ring = node(Vec3::new(0.0, y, z), radius, Zone::Neck)
            .with_scale(Vec2::new(wide, deep) / radius);
        neck = out.extend_from(neck, ring);
    }
    let head = HeadFrame::of(page);
    let mut skull = neck;
    for along in [0.04, 0.34, 0.74, page.skull[SKULL - 1][0]] {
        let [_, middle, up, down, wide, _] = page.skull_at(along);
        let radius = ((up + down) * 0.5).min(wide * 1.2) * page.head[3];
        let ring = node(head.at(0.0, middle, along), radius, Zone::Head);
        skull = out.extend_from(skull, ring);
    }

    let mut tail = spine[0];
    for i in 0..5 {
        let at = i as f32 * (TAIL - 1) as f32 / 4.0;
        let [y, z, radius] = page.tail_at(at);
        tail = out.extend_from(tail, node(Vec3::new(0.0, y, z), radius, Zone::Tail));
    }

    let [arm, wrist, cannon, blade, upper] = page.arm;
    let [gaskin, hock, shank, thigh, _] = page.leg;
    let foot = page.foot * 0.6;
    for (side, fore, hind) in [
        (-1.0f32, Limb::ForeRight, Limb::HindRight),
        (1.0, Limb::ForeLeft, Limb::HindLeft),
    ] {
        let mirrored = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);
        let fores = page.fore.map(place);
        let hinds = page.hind.map(place);
        let legs: [(u32, &[Bone]); 2] = [
            (
                spine[0],
                &[
                    (hinds[0], thigh * 0.8, Zone::UpperLimb(hind), true),
                    (hinds[1], gaskin, Zone::UpperLimb(hind), false),
                    (hinds[2], hock, Zone::LowerLimb(hind), false),
                    (hinds[3], shank, Zone::Extremity(hind), false),
                    (
                        toes(page.hind[3], page.foot),
                        foot,
                        Zone::Extremity(hind),
                        false,
                    ),
                ],
            ),
            (
                spine[5],
                &[
                    (fores[0], blade, Zone::UpperLimb(fore), true),
                    (fores[1], upper, Zone::UpperLimb(fore), true),
                    (fores[2], arm, Zone::UpperLimb(fore), false),
                    (fores[3], wrist, Zone::LowerLimb(fore), false),
                    (fores[4], cannon, Zone::Extremity(fore), false),
                    (
                        fingers(&page.fore, page.foot),
                        foot,
                        Zone::Extremity(fore),
                        false,
                    ),
                ],
            ),
        ];
        for (girdle, joints) in legs {
            let mut parent = girdle;
            for &(at, radius, zone, inside) in joints {
                let joint = node(mirrored(at), radius, zone);
                parent = out.extend_from(parent, if inside { joint.as_marker() } else { joint });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal::kinds;
    use crate::rig::Rig;

    #[test]
    fn every_page_stands_on_the_same_joints() {
        let shape = |rig: &Rig| -> Vec<(Option<usize>, Zone)> {
            rig.joints
                .iter()
                .map(|joint| (joint.parent, joint.zone))
                .collect()
        };
        let wolf = Rig::from_skeleton(&skeleton(&kinds::WOLF, 1.0, false)).expect("rigs");
        assert_eq!(wolf.len(), BODY);
        assert!(wolf.four_legged());
        let zone = |joint: usize| wolf.joints[joint].zone;
        let feet = [
            Limb::HindRight,
            Limb::ForeRight,
            Limb::HindLeft,
            Limb::ForeLeft,
        ];
        for (joint, limb) in KNUCKLES.into_iter().zip(feet) {
            assert_eq!(zone(joint), Zone::Extremity(limb));
            let above = wolf.joints[joint].parent.expect("a leg");
            assert_eq!(zone(above), Zone::LowerLimb(limb));
        }
        assert_eq!(
            KNUCKLES.map(|joint| wolf.joints[joint].parent.expect("a leg")),
            SHANKS
        );
        assert_eq!(SPINE[0], 0);
        for pair in SPINE.windows(2) {
            assert_eq!(wolf.joints[pair[1]].parent, Some(pair[0]));
        }
        for (k, joint) in ARMS.into_iter().enumerate() {
            let limb = feet[1 + 2 * (k % 2)];
            assert_eq!(zone(joint), Zone::UpperLimb(limb));
        }
        assert_eq!(zone(CRANIUM), Zone::Head);
        assert_eq!(zone(HEAD), Zone::Head);
        assert_eq!(wolf.joints[CRANIUM].parent, Some(HEAD));
        for (k, joint) in TAILS.into_iter().enumerate() {
            assert_eq!(zone(joint), Zone::Tail);
            let above = wolf.joints[joint].parent;
            assert_eq!(above, k.checked_sub(1).map_or(Some(0), |k| Some(TAILS[k])));
        }
        for (name, page) in kinds::PAGES {
            let rig = Rig::from_skeleton(&skeleton(page, 1.0, false)).expect("rigs");
            assert_eq!(shape(&wolf), shape(&rig), "{name}");
        }
    }
}
