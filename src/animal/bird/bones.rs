//! A bird's bones: the graph of joints the winged body of [`crate::plan`]
//! stands on, so every flight, perch, walk and gesture made for it drives this
//! one too. Only its neck has more joints: a swan's bends in more than two
//! places.

use glam::{Vec2, Vec3};

use super::page::Page;
use super::shape::Shape;
use crate::plan::{Anatomy, Legs, Limb, Zone};
use crate::rig::Rig;
use crate::skeleton::{Node, Skeleton};

/// How many joints a neck has.
pub(super) const NECKS: usize = 6;

/// The lids and the globes are hung on the rig right after the skeleton's joints:
/// the left eye's upper and lower lid, the right one's, the globes.
pub(super) const LIDS: usize = 6 + NECKS + 4 + 5 + 2 * (5 + 6);
/// And after them the lower half of the beak.
pub const JAW: usize = LIDS + 6;

/// What the parts of a bird are: a beast's that stands on two legs.
pub const ANATOMY: Anatomy = Anatomy {
    legs: Some(Legs::HIND),
    ..Anatomy::BEAST
};

/// The arm of the left side as the wing lies closed: the top of the blade, the
/// shoulder, the elbow, the wrist, and the hand's two.
pub(super) type Arm = [Vec3; 6];

/// The joints of a rigged bird, by what they are.
#[derive(Clone, Debug)]
pub(super) struct Joints {
    pub trunk: Vec<usize>,
    pub neck: Vec<usize>,
    pub head: usize,
    pub tail: Vec<usize>,
    /// Hip, knee, ankle, the ball of the foot and the toes' end of the left leg.
    pub leg: [usize; 5],
}

/// Where along the line the trunk's joints stand, as places of the trunk lying
/// level, and the neck's.
pub(super) fn stations(page: &Page, shape: &Shape) -> ([f32; 6], [f32; NECKS], f32) {
    let from = page.seat[0];
    let trunk = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]
        .map(|share| shape.along_trunk(page, from + (0.88 - from) * share));
    let [end, skull, _] = shape.marks();
    let neck = std::array::from_fn(|i| end + (skull - end) * (i as f32 + 0.35) / NECKS as f32);
    (trunk, neck, skull + (shape.marks()[2] - skull) * 0.06)
}

/// The skeleton of a page, `long` metres from the root of the tail to the breast.
#[must_use]
pub(super) fn skeleton(page: &Page, shape: &Shape, arm: &Arm, long: f32) -> Skeleton {
    let mut out = Skeleton::new();
    out.anatomy = ANATOMY;
    let node =
        |at: Vec3, radius: f32, zone: Zone| Node::new(at * long, radius * long).in_zone(zone);
    let ring = |s: f32, zone: Zone| {
        let own = shape.section(s);
        let deep = (own.reach[0] + own.reach[1]) * 0.5;
        let radius = deep.max(own.wide);
        let at = own.middle + own.up * (own.reach[0] - own.reach[1]) * 0.5;
        node(at, radius, zone).with_scale(Vec2::new(own.wide, deep) / radius)
    };
    let (trunk, neck, skull) = stations(page, shape);
    let zones = [
        Zone::Pelvis,
        Zone::Abdomen,
        Zone::Abdomen,
        Zone::Chest,
        Zone::Chest,
        Zone::Chest,
    ];
    let mut spine = [0u32; 6];
    for (i, (&s, zone)) in trunk.iter().zip(zones).enumerate() {
        spine[i] = if i == 0 {
            out.add_node(ring(s, zone))
        } else {
            out.extend_from(spine[i - 1], ring(s, zone))
        };
    }
    let mut last = spine[5];
    for s in neck {
        last = out.extend_from(last, ring(s, Zone::Neck));
    }
    let end = shape.marks()[2];
    for share in [0.0, 0.35, 0.7, 1.0] {
        last = out.extend_from(last, ring(skull + (end - skull) * share, Zone::Head));
    }
    let mut last = spine[0];
    let root = shape.section(shape.along_trunk(page, 0.10)).middle;
    let tip = shape.section(0.0).middle - shape.trunk[0] * 0.10;
    for i in 0..5 {
        let at = root.lerp(tip, i as f32 / 4.0);
        last = out.extend_from(
            last,
            node(at, 0.05 - 0.008 * i as f32, Zone::Tail).as_marker(),
        );
    }
    let [thigh, shin, ankle, shank, pad] = page.girth;
    for (side, fore, hind) in [
        (-1.0f32, Limb::ForeRight, Limb::HindRight),
        (1.0, Limb::ForeLeft, Limb::HindLeft),
    ] {
        let mirrored = |at: Vec3| Vec3::new(at.x * side, at.y, at.z);
        let [hip, knee, heel, ball] = page.leg.map(|[y, z, x]| Vec3::new(x, y, z));
        let toes = Vec3::new(ball.x, pad * 0.6, ball.z + page.toes[0] * 0.45);
        let legs = [
            (hip, thigh, Zone::UpperLimb(hind), true),
            (knee, shin, Zone::UpperLimb(hind), true),
            (heel, ankle, Zone::LowerLimb(hind), false),
            (ball, shank.max(pad), Zone::Extremity(hind), false),
            (toes, pad * 0.7, Zone::Extremity(hind), false),
        ];
        let zones = [
            Zone::UpperLimb(fore),
            Zone::UpperLimb(fore),
            Zone::UpperLimb(fore),
            Zone::LowerLimb(fore),
            Zone::Extremity(fore),
            Zone::Extremity(fore),
        ];
        let mut parent = spine[0];
        for (at, radius, zone, inside) in legs {
            let own = node(mirrored(at), radius, zone);
            parent = out.extend_from(parent, if inside { own.as_marker() } else { own });
        }
        let mut parent = spine[5];
        for (k, (&at, zone)) in arm.iter().zip(zones).enumerate() {
            let own = node(mirrored(at), 0.045 - 0.005 * k as f32, zone);
            parent = out.extend_from(parent, own.as_marker());
        }
    }
    out
}

impl Joints {
    pub fn of(rig: &Rig) -> Option<Self> {
        let limb = |limb: Limb| {
            [
                Zone::UpperLimb(limb),
                Zone::LowerLimb(limb),
                Zone::Extremity(limb),
            ]
            .into_iter()
            .flat_map(|zone| rig.in_zone(zone))
            .collect::<Vec<usize>>()
        };
        let trunk = [Zone::Pelvis, Zone::Abdomen, Zone::Chest]
            .into_iter()
            .flat_map(|zone| rig.in_zone(zone))
            .collect();
        Some(Self {
            trunk,
            neck: rig.in_zone(Zone::Neck),
            head: *rig.in_zone(Zone::Head).first()?,
            tail: rig.in_zone(Zone::Tail),
            leg: limb(Limb::HindLeft).try_into().ok()?,
        })
    }
}
