//! The joints long hair hangs on, and which of them hold each of its points.
//!
//! What turns them is [`crate::rig::tress`]; here they are placed round a
//! person's neck, where the hair of this cut runs, and told what of the body it
//! lies on.

use glam::Vec3;

use super::HEAD;
use crate::det::DetMath;
use crate::human::shape::Shaped;
use crate::human::template::Template;
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::skin::Influence;
use crate::rig::tress::ALONG;
use crate::rig::{Lies, Rig, Role, Strand, Tress};

/// The joint a neck stands on, the hair hangs round.
const NECK: usize = 10;

/// Where the strands of one side hang, in degrees round from the front; the
/// last is down the middle of the back.
const ROUND: [f32; 4] = [35.0, 80.0, 125.0, 180.0];

/// How many strands there are: three on the left, three on the right, and that.
const STRANDS: usize = 7;

/// How high on the head hair begins to hang free, as a share of the head.
pub(crate) const LEAVES: f32 = 0.40;

/// Hair that ends above this, as a share of the head, goes with it as it is.
pub(crate) const SHORT: f32 = 0.05;

/// How far down the first strands the hair still goes with the head, and how far
/// round the shoulders it bends, as shares of the way between the two.
const GOES: f32 = 0.40;
const BENDS: f32 = 0.30;

/// How far down a strand is followed, in heads: longer hair hangs on from there.
const FAR: f32 = 3.2;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The two strands beside a place, and how much each holds it.
fn beside(at: Vec3, neck: Vec3) -> [(usize, f32); 2] {
    let round = at.x.abs().det_atan2(at.z - neck.z).to_degrees();
    let next = ROUND
        .iter()
        .position(|&own| own >= round)
        .unwrap_or(ROUND.len() - 1)
        .max(1);
    let share = ease((round - ROUND[next - 1]) / (ROUND[next] - ROUND[next - 1]));
    let side = |own: usize| {
        if own == ROUND.len() - 1 {
            STRANDS - 1
        } else {
            own * 2 + usize::from(at.x < 0.0)
        }
    };
    [(side(next - 1), 1.0 - share), (side(next), share)]
}

/// Hangs the hair of the scalp, the first so many points of each mesh, on
/// strands of its own, from where it leaves the head down to the shoulders and
/// on: `heights` are those two, and between them where short hair ends. `unit` is the height of the head.
pub(crate) fn hang(
    rig: &mut Rig,
    shaped: &Shaped,
    over: Option<&[f32]>,
    heights: [f32; 3],
    unit: f32,
    hair: &mut [(&mut PolyMesh, usize)],
) {
    let [high, short, low] = heights;
    let tall = (high - low).max(0.2 * unit);
    let neck = shaped.joints[NECK];
    let Some((near, count)) = hair.first() else {
        return;
    };
    let points: Vec<(Vec3, [(usize, f32); 2])> = near.positions[..*count]
        .iter()
        .filter(|at| at.y < high)
        .map(|&at| (at, beside(at, neck)))
        .collect();
    // Where a strand runs at a height: the hair near there.
    let runs = |strand: usize, level: f32| -> Vec3 {
        let (mut sum, mut all) = (Vec3::ZERO, 0.0f32);
        for (at, held) in &points {
            let share: f32 = held
                .iter()
                .filter(|(own, _)| *own == strand)
                .map(|(_, share)| share)
                .sum();
            let off = (at.y - level) / (0.10 * unit);
            let weight = share * share / (1.0 + off * off * off * off);
            sum += *at * weight;
            all += weight;
        }
        (sum / all.max(1.0e-9)).with_y(level)
    };
    let mut strands = Vec::with_capacity(STRANDS);
    let mut joints = [None; STRANDS];
    for (strand, joints) in joints.iter_mut().enumerate() {
        let lowest = points
            .iter()
            .filter(|(_, held)| {
                held.iter()
                    .any(|(own, share)| *own == strand && *share > 0.5)
            })
            .fold(high, |low, (at, _)| low.min(at.y));
        // Hair that ends at the nape goes with the head.
        if lowest > short {
            continue;
        }
        let bend = low.max(lowest + 0.10 * unit).min(high - 0.10 * unit);
        let end = lowest.max(high - FAR * unit).min(bend - 0.08 * unit);
        let [from, middle, end] = [high, bend, end].map(|level| runs(strand, level));
        let one = rig.attach(HEAD, from, Role::Helper);
        let two = one.and_then(|one| rig.attach(one, middle, Role::Helper));
        let (Some(one), Some(two)) = (one, two) else {
            return;
        };
        *joints = Some(([one, two], bend));
        strands.push(Strand {
            joints: [one, two],
            end,
            lies: [[from, middle], [middle, end]]
                .map(|[from, to]| ALONG.map(|along| lies(from.lerp(to, along), shaped, over))),
        });
    }
    if strands.is_empty() {
        return;
    }
    rig.tresses.push(Tress {
        from: HEAD,
        strands,
    });
    for (mesh, count) in hair {
        for (at, skin) in mesh.positions[..*count].iter().zip(&mut mesh.skin) {
            if at.y >= high {
                *skin = held(&[(HEAD, 1.0)]);
                continue;
            }
            let leaves = ease((high - at.y) / (GOES * tall));
            let mut all = vec![(HEAD, 1.0 - leaves)];
            for (strand, share) in beside(*at, neck) {
                if let Some(([one, two], bend)) = joints[strand] {
                    let lower = ease((bend - at.y) / (2.0 * BENDS * tall) + 0.5);
                    all.push((one, leaves * share * (1.0 - lower)));
                    all.push((two, leaves * share * lower));
                } else {
                    all[0].1 += leaves * share;
                }
            }
            *skin = held(&all);
        }
    }
}

/// What of the body lies under a place in the hair.
fn lies(at: Vec3, shaped: &Shaped, over: Option<&[f32]>) -> Lies {
    let skin = &Template::get().skin;
    let mut best = (f32::MAX, 0);
    for (point, (&on, &normal)) in shaped.points.iter().zip(&shaped.normals).enumerate() {
        let off = over
            .and_then(|over| over.get(point))
            .copied()
            .unwrap_or(0.0);
        let far = (at - on - normal * off).length_squared();
        // What lies on the shoulders lies on them, not on the neck beside.
        let headed: f32 = skin[point]
            .iter()
            .filter(|own| usize::from(own.joint) >= NECK && !of_a_shoulder(own.joint))
            .map(|own| own.weight)
            .sum();
        let far = far * (1.0 + 3.0 * headed);
        if far < best.0 {
            best = (far, point);
        }
    }
    Lies {
        skin: skin[best.1],
        out: shaped.normals[best.1],
    }
}

/// Whether a joint carries the shoulders, or the arms that hang from them.
fn of_a_shoulder(joint: u16) -> bool {
    matches!(joint, 11 | 12 | 16 | 17)
}

/// The four strongest of a list of holds, summing to one.
fn held(all: &[(usize, f32)]) -> VertexSkin {
    let mut own: Vec<(usize, f32)> = all.iter().copied().filter(|own| own.1 > 0.0).collect();
    own.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    own.truncate(crate::rig::skin::MAX_INFLUENCES);
    let sum: f32 = own.iter().map(|own| own.1).sum();
    let mut skin = VertexSkin::default();
    for (slot, (joint, weight)) in skin.iter_mut().zip(own) {
        *slot = Influence {
            joint: joint as u16,
            weight: weight / sum.max(f32::EPSILON),
        };
    }
    skin
}

#[cfg(test)]
#[path = "tress_tests.rs"]
mod tests;
