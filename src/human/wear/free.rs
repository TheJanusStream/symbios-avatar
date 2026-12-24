//! Cloth that hangs free of the legs, and the joints it hangs on.
//!
//! A skirt, a robe and the tails of a coat share one ring of eight panels hung
//! from the pelvis, a cloak has five of its own behind the shoulders. What
//! turns them is [`crate::rig::drape`]; here they are placed on a person, and
//! every point of the cloth is told which of them hold it.

use glam::Vec3;

use super::{Layer, strongest};
use crate::human::shape::Shaped;
use crate::human::template::{JOINTS, mirrored_joint};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::skin::Influence;
use crate::rig::{Drape, Panel, Rig, Role};

/// The left and the right leg: hip, knee, ankle and heel.
pub(super) const LEGS: [[usize; 4]; 2] = [[3, 6, 9, 14], [2, 5, 8, 13]];

/// The left and the right arm: elbow, wrist and hand.
const ARMS: [[usize; 3]; 2] = [[29, 34, 36], [28, 33, 35]];

/// The left shoulder.
const SHOULDER: usize = 17;

/// The joints a skirt and a cloak hang from: the pelvis and the upper chest.
const PELVIS: usize = 0;
const CHEST: usize = 7;

/// The ring of a skirt: which leg each panel stands in line with, and where it
/// looks. A panel and its image across the midline stand side by side.
const RING: [[f32; 2]; 8] = [
    [0.0, 1.0],
    [1.0, 1.0],
    [-1.0, 1.0],
    [1.0, 0.0],
    [-1.0, 0.0],
    [1.0, -1.0],
    [-1.0, -1.0],
    [0.0, -1.0],
];

/// How far out each panel of a cloak hangs, in metres: down the middle, behind
/// either shoulder, and at the edges beside the arms.
const CLOAK: [f32; 5] = [0.0, 0.14, -0.14, 0.28, -0.28];

/// The first joints of the two while the cloth is cut: behind those everybody
/// has. Where they really are is only known once it is hung.
const FIRST: [usize; 2] = [JOINTS, JOINTS + RING.len() * 2];

/// How far below the shoulders a cloak begins to swing, and how long its upper
/// panels are, as shares of the way from there to the hips: an elbow that goes
/// back pushes those, and the rest hangs down from them.
const COLLAR: f32 = 0.14;
const YOKE: f32 = 0.50;

/// The joint on the other side of the body.
pub(super) fn twin(joint: usize) -> usize {
    let other = |first: usize, middles: &[usize]| {
        let (panel, link) = ((joint - first) / 2, (joint - first) % 2);
        let panel = if middles.contains(&panel) {
            panel
        } else {
            ((panel - 1) ^ 1) + 1
        };
        first + panel * 2 + link
    };
    if joint >= FIRST[1] {
        other(FIRST[1], &[0])
    } else if joint >= FIRST[0] {
        other(FIRST[0], &[0, 7])
    } else {
        mirrored_joint(joint)
    }
}

/// How high the upper and the lower joints of a cloak stand.
fn yoke(shaped: &Shaped) -> [f32; 2] {
    let (hip, shoulder) = (shaped.joints[LEGS[0][0]].y, shaped.joints[SHOULDER].y);
    let top = shoulder + (hip - shoulder) * COLLAR;
    [top, top + (hip - shoulder) * YOKE]
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much higher up a skirt or a coat folds at the front.
pub(super) const FOLD: f32 = 0.06;

/// Whether a joint is one of a leg, or of the skirt that hangs over it.
fn of_a_leg(joint: u16) -> bool {
    // The last are the rest of the feet, which hold only the lowest hems.
    LEGS.iter().flatten().any(|&own| own == usize::from(joint))
        || matches!(joint, 18..=21 | 30 | 31)
        || (FIRST[0]..FIRST[1]).contains(&usize::from(joint))
}

/// Whether the hips or the legs hold a point.
pub(super) fn is_low(skin: &VertexSkin) -> bool {
    skin.iter()
        .any(|own| own.weight > 0.0 && (own.joint == PELVIS as u16 || of_a_leg(own.joint)))
}

/// What holds a point of free cloth on the left: what held it already above
/// the hips, and below them the panels beside it: from `fold` higher up at the
/// front, in metres.
pub(super) fn held(
    skin: VertexSkin,
    at: Vec3,
    cloak: bool,
    fold: f32,
    shaped: &Shaped,
) -> VertexSkin {
    use crate::det::DetMath;
    let [hip, knee, ..] = LEGS[0].map(|joint| shaped.joints[joint]);
    let (upper, beside): (f32, [(usize, f32); 2]) = if cloak {
        let out = at.x.abs() / CLOAK[1];
        let beside = if out < 1.0 {
            [(0, 1.0 - out), (1, out)]
        } else {
            let out = (out - 1.0).min(1.0);
            [(1, 1.0 - out), (3, out)]
        };
        (ease((yoke(shaped)[0] - at.y) / 0.14), beside)
    } else {
        /// How far round from the front the panels of the left half stand, in
        /// quarters.
        const ROUND: [(usize, f32); 5] = [(0, 0.0), (1, 0.45), (3, 1.0), (5, 1.55), (7, 2.0)];
        let round = at.x.abs().det_atan2(at.z - hip.z) / std::f32::consts::FRAC_PI_2;
        let next = ROUND
            .iter()
            .position(|own| own.1 >= round)
            .unwrap_or(ROUND.len() - 1)
            .max(1);
        let ((one, from), (two, to)) = (ROUND[next - 1], ROUND[next]);
        let share = ((round - from) / (to - from)).clamp(0.0, 1.0);
        let share = (share + ease(share)) * 0.5;
        (
            // A thigh that lifts folds the cloth on it high up at the front.
            ease((hip.y + 0.05 + fold * ease(1.5 - round) - at.y) / 0.24),
            [(one, 1.0 - share), (two, share)],
        )
    };
    // A knee that comes forward has its cap under the cloth of the thigh.
    let bend = if cloak {
        yoke(shaped)[1] + 0.08
    } else {
        knee.y + 0.03
    };
    let lower = ease((bend - at.y) / 0.18);
    // Below the shoulders a cloak goes with no arm.
    let armless = cloak && at.y < yoke(shaped)[0] + 0.06;
    let mut all: Vec<Influence> = skin
        .into_iter()
        .map(|own| Influence {
            joint: match own.joint {
                joint if of_a_leg(joint) => PELVIS as u16,
                16 | 17 | 28 | 29 if armless => CHEST as u16,
                joint => joint,
            },
            weight: own.weight * (1.0 - upper),
        })
        .collect();
    let first = FIRST[usize::from(cloak)];
    for (panel, share) in beside {
        for (link, part) in [(0, 1.0 - lower), (1, lower)] {
            all.push(Influence {
                joint: (first + panel * 2 + link) as u16,
                weight: upper * share * part,
            });
        }
    }
    let mut own: Vec<Influence> = Vec::with_capacity(all.len());
    for one in all.into_iter().filter(|one| one.weight > 0.0) {
        match own.iter_mut().find(|known| known.joint == one.joint) {
            Some(known) => known.weight += one.weight,
            None => own.push(one),
        }
    }
    strongest(own)
}

/// The free cloth of an outfit, before it has joints.
pub(super) struct Free {
    /// How large its person is against the size the cloth was cut at.
    size: f32,
    /// How low a skirt or a coat reaches, if one is worn.
    skirt: Option<f32>,
    /// How low a cloak does, and how far behind the shoulders each of its
    /// panels hangs: at them, at the hips and at the hem.
    cloak: Option<(f32, [[f32; 3]; CLOAK.len()])>,
}

impl Free {
    pub fn of(layers: &[Layer], shaped: &Shaped) -> Self {
        let mut free = Self {
            size: 1.0,
            skirt: None,
            cloak: None,
        };
        let shoulder = shaped.joints[SHOULDER];
        let [top, bend] = yoke(shaped);
        for layer in layers.iter().filter(|layer| layer.garment.free) {
            let points = layer.half.points.iter();
            let low = points
                .clone()
                .filter(|p| p.along.is_some())
                .fold(f32::MAX, |low, p| low.min(p.at.y));
            if layer.garment.name != "cloak" {
                free.skirt = Some(free.skirt.map_or(low, |own| own.min(low)));
                continue;
            }
            let levels = [top, bend, low];
            let behind = CLOAK.map(|side| {
                levels.map(|level| {
                    let front = points
                        .clone()
                        .filter(|p| (p.at.y - level).abs() < 0.10)
                        .filter(|p| (p.at.x - side.abs()).abs() < 0.07)
                        .fold(f32::MIN, |front, p| front.max(p.at.z));
                    if front > f32::MIN {
                        front - shoulder.z
                    } else {
                        0.0
                    }
                })
            });
            free.cloak = Some((low, behind));
        }
        free
    }

    /// Makes it as much smaller as its person is than the one it was cut on.
    pub fn shrink(&mut self, by: f32) {
        self.size *= by;
        if let Some(low) = &mut self.skirt {
            *low *= by;
        }
        if let Some((low, behind)) = &mut self.cloak {
            *low *= by;
            behind.iter_mut().flatten().for_each(|at| *at *= by);
        }
    }

    /// Hangs the panels on the rig and the cloth on the panels.
    pub fn hang(&self, rig: &mut Rig, mesh: &mut PolyMesh, shaped: &Shaped) -> Option<()> {
        let [hip, knee, ..] = LEGS[0].map(|joint| shaped.joints[joint]);
        let mut first = [usize::MAX; 2];
        if let Some(low) = self.skirt {
            first[0] = rig.len();
            let mut panels = Vec::with_capacity(RING.len());
            for [side, face] in RING {
                let one =
                    rig.attach(PELVIS, Vec3::new(hip.x * side, hip.y, hip.z), Role::Helper)?;
                let at = Vec3::new(knee.x * side, knee.y, knee.z);
                let two = rig.attach(one, at, Role::Helper)?;
                panels.push(Panel {
                    joints: [one, two],
                    side,
                    face,
                    behind: [0.0; 3],
                });
            }
            rig.drapes.push(Drape {
                from: PELVIS,
                panels,
                legs: LEGS,
                arms: None,
                below: (knee.y - low).max(0.0),
            });
        }
        if let Some((low, behind)) = self.cloak {
            first[1] = rig.len();
            let shoulder = shaped.joints[SHOULDER];
            let [high, bend] = yoke(shaped);
            let mut panels = Vec::with_capacity(CLOAK.len());
            for (side, behind) in CLOAK.into_iter().zip(behind) {
                let top = Vec3::new(side * self.size, high, shoulder.z);
                let one = rig.attach(CHEST, top, Role::Helper)?;
                let two = rig.attach(one, top.with_y(bend), Role::Helper)?;
                panels.push(Panel {
                    joints: [one, two],
                    side: if side == 0.0 { 0.0 } else { side.signum() },
                    face: -1.0,
                    behind,
                });
            }
            rig.drapes.push(Drape {
                from: CHEST,
                panels,
                legs: LEGS,
                arms: Some(ARMS),
                below: (bend - low).max(0.0),
            });
        }
        for own in mesh.skin.iter_mut().flatten() {
            let joint = usize::from(own.joint);
            let kind = match joint {
                _ if joint >= FIRST[1] => 1,
                _ if joint >= FIRST[0] => 0,
                _ => continue,
            };
            own.joint = (joint - FIRST[kind] + first[kind]) as u16;
        }
        Some(())
    }
}
