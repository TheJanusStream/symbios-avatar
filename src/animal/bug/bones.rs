//! The joints of a body with its bones outside, and what each is.

use glam::Vec3;

use super::page::{Hand, Leg, PAIRS, Page};
use crate::plan::{Anatomy, FootKind, HeadKind, Legs, Limb, TrunkKind, Zone};
use crate::rig::{Rig, Role};
use crate::skeleton::{Node, Skeleton};

/// What its parts are. None of its legs is one of a beast's four, which every
/// gait and every rest for those asks after: [`crate::anim::crawl`] moves them.
pub const ANATOMY: Anatomy = Anatomy {
    head: HeadKind::Beast,
    trunk: TrunkKind::Beast,
    hands: false,
    feet: FootKind::Beast,
    legs: Some(Legs::NONE),
    couches: false,
};

/// The joints of one side come in pairs: the left one's, then the right one's.
pub(super) type Both<const N: usize> = [[usize; N]; 2];

/// The joints, by what they carry.
#[derive(Clone, Debug, Default)]
pub(super) struct Joints {
    /// The middle, which all the others hang on.
    pub trunk: usize,
    /// The hind part's, from the waist on.
    pub hind: Vec<usize>,
    pub head: usize,
    /// At the body, at the hip, at the knee and at the ankle of each leg.
    pub legs: [Both<4>; PAIRS],
    pub arm: Both<4>,
    /// The finger that moves.
    pub finger: [usize; 2],
    /// The tail's five and its sting's.
    pub tail: Vec<usize>,
    pub feeler: Both<3>,
    pub jaw: [usize; 2],
    pub cases: [usize; 2],
    /// Each wing's root and the middle of it.
    pub wings: Vec<Both<2>>,
    /// The joint across from each.
    pub across: Vec<u16>,
}

/// Which side a left one's place is on.
fn sided(at: [f32; 3], side: usize) -> Vec3 {
    let [x, y, z] = at;
    Vec3::new(if side == 0 { x } else { -x }, y, z)
}

/// A node of the skeleton with what it is.
struct Laid {
    nodes: Skeleton,
    long: f32,
}

impl Laid {
    fn put(&mut self, parent: Option<u32>, at: Vec3, radius: f32, zone: Zone, inside: bool) -> u32 {
        let node = Node::new(at * self.long, (radius * self.long).max(1e-3)).in_zone(zone);
        let node = if inside { node.as_marker() } else { node };
        match parent {
            Some(parent) => self.nodes.extend_from(parent, node),
            None => self.nodes.add_node(node),
        }
    }
}

/// The nodes of a skeleton by what they are, in the order [`Joints`] has them.
#[derive(Default)]
struct Nodes {
    trunk: u32,
    hind: Vec<u32>,
    head: u32,
    legs: [[[u32; 4]; 2]; PAIRS],
    arm: [[u32; 4]; 2],
    tail: Vec<u32>,
}

/// Which of a beast's limbs a pair of legs stands for: the first the fore ones,
/// the others the hind ones.
fn limb(pair: usize, side: usize) -> Limb {
    match (pair, side) {
        (0, 0) => Limb::ForeLeft,
        (0, _) => Limb::ForeRight,
        (_, 0) => Limb::HindLeft,
        _ => Limb::HindRight,
    }
}

/// Where along the hind part its joints stand, from the waist on.
fn waist(page: &Page, k: usize) -> f32 {
    1.0 - 0.02 - 0.72 * k as f32 / f32::from(page.bends.max(1))
}

fn lay(page: &Page, long: f32) -> (Skeleton, Nodes) {
    let mut out = Laid {
        nodes: Skeleton::new(),
        long,
    };
    out.nodes.anatomy = ANATOMY;
    let mut own = Nodes::default();
    let girth = |[up, down, wide]: [f32; 3]| (0.5 * (up + down)).max(wide);
    let chest = &page.chest;
    let middle = chest.middle(0.5);
    own.trunk = out.put(None, middle, girth(chest.reach(0.5)), Zone::Pelvis, false);
    let fore = out.put(
        Some(own.trunk),
        chest.middle(0.86),
        girth(chest.reach(0.8)),
        Zone::Chest,
        false,
    );
    let mut last = own.trunk;
    for k in 0..usize::from(page.bends.max(1)) {
        let t = waist(page, k);
        let thick = girth(page.hind.reach((t - 0.2).max(0.1)));
        last = out.put(Some(last), page.hind.middle(t), thick, Zone::Abdomen, false);
        own.hind.push(last);
    }
    if let Some(tail) = &page.tail {
        for (k, &[y, z]) in tail.at.iter().enumerate() {
            let thick = tail.thick[0] + (tail.thick[1] - tail.thick[0]) * k as f32 / 5.0;
            last = out.put(Some(last), Vec3::new(0.0, y, z), thick, Zone::Tail, false);
            own.tail.push(last);
        }
    }
    // A head that is one with the middle has its joints there too.
    let (neck, crown, thick) = match &page.head {
        Some(head) => (head.middle(0.06), head.middle(0.7), girth(head.reach(0.5))),
        None => (
            chest.middle(0.92),
            chest.middle(1.0),
            girth(chest.reach(0.9)) * 0.6,
        ),
    };
    own.head = out.put(Some(fore), neck, thick, Zone::Head, false);
    out.put(Some(own.head), crown, thick, Zone::Head, false);
    let mut leg = |leg: &Leg, pair: usize, side: usize, fore: bool| {
        let which = limb(
            if fore {
                0
            } else {
                pair + usize::from(page.arm.is_some())
            },
            side,
        );
        let mut parent = own.trunk;
        std::array::from_fn(|k| {
            let zone = match k {
                0 | 1 => Zone::UpperLimb(which),
                2 => Zone::LowerLimb(which),
                _ => Zone::Extremity(which),
            };
            parent = out.put(
                Some(parent),
                sided(leg.at[k], side),
                leg.thick[k],
                zone,
                k < 2,
            );
            parent
        })
    };
    for (pair, own_leg) in page.legs[..usize::from(page.pairs)].iter().enumerate() {
        own.legs[pair] = [0, 1].map(|side| leg(own_leg, pair, side, false));
    }
    if let Some(arm) = &page.arm {
        own.arm = [0, 1].map(|side| leg(&arm.leg, 0, side, true));
    }
    (out.nodes, own)
}

/// The bones a page stands on, `long` metres to one.
pub(super) fn skeleton(page: &Page, long: f32) -> Skeleton {
    lay(page, long).0
}

/// The rig of a page with everything hung on it, and which joint is which.
pub(super) fn rig(page: &Page, long: f32) -> Option<(Rig, Joints)> {
    let (skeleton, nodes) = lay(page, long);
    let mut rig = Rig::from_skeleton(&skeleton).ok()?;
    let mut of = vec![0usize; skeleton.nodes.len()];
    for (joint, own) in rig.joints.iter().enumerate() {
        of[own.node? as usize] = joint;
    }
    let of = |node: u32| of[node as usize];
    let mut own = Joints {
        trunk: of(nodes.trunk),
        hind: nodes.hind.iter().map(|&node| of(node)).collect(),
        head: of(nodes.head),
        legs: nodes.legs.map(|pair| pair.map(|leg| leg.map(of))),
        arm: nodes.arm.map(|leg| leg.map(of)),
        tail: nodes.tail.iter().map(|&node| of(node)).collect(),
        ..Joints::default()
    };
    let mut hang = |parent: usize, at: Vec3| {
        let joint = rig.attach(parent, at * long, Role::Helper)?;
        rig.joints[joint].marker = true;
        Some(joint)
    };
    if let Some(arm) = &page.arm
        && let Hand::Pincer([size, wide]) = arm.hand
    {
        for side in 0..2 {
            let [_, _, _, wrist, tip] = arm.leg.at.map(|at| sided(at, side));
            let way = (tip - wrist).normalize_or(Vec3::Z);
            let out = Vec3::X * if side == 0 { 1.0 } else { -1.0 };
            let at = wrist + way * size * PALM + out * wide * 0.45;
            own.finger[side] = hang(own.arm[side][3], at)?;
        }
    }
    for side in 0..2 {
        if let Some(feeler) = &page.feeler {
            let mut parent = own.head;
            for k in 0..3 {
                parent = hang(parent, sided(feeler.at[k], side))?;
                own.feeler[side][k] = parent;
            }
        }
        if let Some(jaw) = &page.jaw {
            own.jaw[side] = hang(own.head, sided(jaw.at[0], side))?;
        }
        if let Some(cases) = &page.cases {
            let front = cases.lobe.at(0.93, 0.22, 0.0);
            own.cases[side] = hang(own.trunk, sided(front.to_array(), side))?;
        }
    }
    for wing in page.wings.iter() {
        let mut both = [[0; 2]; 2];
        for (side, joints) in both.iter_mut().enumerate() {
            let mid = super::wing::Sail::of(wing).middle();
            joints[0] = hang(own.trunk, sided(wing.hinge, side))?;
            joints[1] = hang(joints[0], sided(mid.to_array(), side))?;
        }
        own.wings.push(both);
    }
    if let Some(arm) = &page.arm
        && let Hand::Pincer([_, wide]) = arm.hand
    {
        // It is the last of the arm, and so the hand something is held by.
        for finger in own.finger {
            rig.joints[finger].radius = wide * 0.5 * long;
        }
    }
    let mut across: Vec<u16> = (0..rig.len() as u16).collect();
    let mut pair = |[a, b]: [usize; 2]| {
        across[a] = b as u16;
        across[b] = a as u16;
    };
    for [left, right] in own.legs[..usize::from(page.pairs)].iter().chain([&own.arm]) {
        for (&a, &b) in left.iter().zip(right) {
            pair([a, b]);
        }
    }
    for (&a, &b) in own.feeler[0].iter().zip(&own.feeler[1]) {
        pair([a, b]);
    }
    for both in &own.wings {
        pair([both[0][0], both[1][0]]);
        pair([both[0][1], both[1][1]]);
    }
    for both in [own.finger, own.jaw, own.cases] {
        pair(both);
    }
    own.across = across;
    Some((rig, own))
}

/// How much of a pincer is its palm.
pub(super) const PALM: f32 = 0.46;
