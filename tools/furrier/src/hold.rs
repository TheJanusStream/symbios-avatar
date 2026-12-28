//! Which bones hold each point of the hide, and how strongly: heat runs from
//! every bone into the skin nearest it and along the skin from there (Baran
//! and Popovic), so a joint's hold fades over as much skin as there is flesh
//! round it.

use std::collections::HashMap;

use glam::Vec3;
use rayon::prelude::*;
use symbios_avatar::Rig;
use symbios_avatar::plan::{Limb, Zone};

/// A symmetric matrix: a diagonal, and what each row has besides.
struct Matrix {
    own: Vec<f32>,
    rows: Vec<Vec<(u32, f32)>>,
}

impl Matrix {
    /// How a value spreads over a net: cotangents, held above nought.
    fn spreading(points: &[Vec3], triangles: &[[u32; 3]]) -> (Self, Vec<f32>) {
        let mut pairs: HashMap<(u32, u32), f32> = HashMap::new();
        let mut area = vec![0.0; points.len()];
        for t in triangles {
            let p = t.map(|k| points[k as usize]);
            let size = (p[1] - p[0]).cross(p[2] - p[0]).length();
            for i in 0..3 {
                let (a, b) = (t[(i + 1) % 3], t[(i + 2) % 3]);
                let cot = (p[(i + 1) % 3] - p[i]).dot(p[(i + 2) % 3] - p[i]) / size.max(1e-12);
                *pairs.entry((a.min(b), a.max(b))).or_default() += cot * 0.5;
                area[t[i] as usize] += size / 6.0;
            }
        }
        let mut out = Self {
            own: vec![0.0; points.len()],
            rows: vec![Vec::new(); points.len()],
        };
        let mut pairs: Vec<_> = pairs.into_iter().collect();
        pairs.sort_by_key(|&(key, _)| key);
        for ((a, b), w) in pairs {
            let w = w.max(0.02);
            for (i, j) in [(a, b), (b, a)] {
                out.own[i as usize] += w;
                out.rows[i as usize].push((j, -w));
            }
        }
        (out, area)
    }

    /// Solves `(self + diag(held)) x = held * to`.
    fn settle(&self, held: &[f32], to: &[f32]) -> Vec<f32> {
        let n = held.len();
        let times = |x: &[f32]| -> Vec<f32> {
            (0..n)
                .map(|i| {
                    (self.own[i] + held[i]) * x[i]
                        + self.rows[i]
                            .iter()
                            .map(|&(j, w)| w * x[j as usize])
                            .sum::<f32>()
                })
                .collect()
        };
        let dot = |a: &[f32], b: &[f32]| -> f64 {
            a.iter()
                .zip(b)
                .map(|(a, b)| f64::from(*a) * f64::from(*b))
                .sum()
        };
        let mut x = to.to_vec();
        let start = times(&x);
        let mut r: Vec<f32> = (0..n).map(|i| held[i] * to[i] - start[i]).collect();
        let ease =
            |r: &[f32]| -> Vec<f32> { (0..n).map(|i| r[i] / (self.own[i] + held[i])).collect() };
        let mut z = ease(&r);
        let mut p = z.clone();
        let mut rz = dot(&r, &z);
        for _ in 0..2000 {
            if rz < 1e-14 {
                break;
            }
            let ap = times(&p);
            let step = (rz / dot(&p, &ap)) as f32;
            for i in 0..n {
                x[i] += step * p[i];
                r[i] -= step * ap[i];
            }
            z = ease(&r);
            let next = dot(&r, &z);
            let on = (next / rz) as f32;
            for i in 0..n {
                p[i] = z[i] + on * p[i];
            }
            rz = next;
        }
        x
    }
}

/// The nearest place on a bone and how far off it is.
fn off(p: Vec3, (a, b): (Vec3, Vec3)) -> (Vec3, f32) {
    let run = b - a;
    let t = ((p - a).dot(run) / run.length_squared().max(1e-9)).clamp(0.0, 1.0);
    let at = a + run * t;
    (at, at.distance(p))
}

/// The shares of the joints in every point's skin, a row a point.
pub fn hold(
    points: &[Vec3],
    triangles: &[[u32; 3]],
    rig: &Rig,
    inside: &(dyn Fn(Vec3) -> f32 + Sync),
) -> Vec<Vec<f32>> {
    let count = rig.len();
    let limb = |joint: usize| -> Option<Limb> { rig.joints[joint].zone.limb() };
    let head = |joint: usize| rig.joints[joint].zone == Zone::Head;
    // The skull is one bone, and turns on its first joint.
    let first_head = (0..count).find(|&joint| head(joint)).unwrap();
    // The bones that hold skin, each with the joint that turns it, how thick the
    // flesh is over it and how far off its skin can be.
    let bones: Vec<(usize, (Vec3, Vec3), f32, f32)> = (0..count)
        .filter_map(|joint| {
            let parent = rig.joints[joint].parent?;
            // From a girdle to its limb there is no bone, and none to a tail.
            let crosses = limb(joint) != limb(parent)
                || rig.joints[joint].zone == Zone::Tail && rig.joints[parent].zone != Zone::Tail;
            if crosses {
                return None;
            }
            let zone = rig.joints[parent].zone;
            // Flesh is thick over the spine, and a rib's skin is the trunk's.
            let thick = match zone {
                Zone::Pelvis | Zone::Abdomen | Zone::Chest => 0.055,
                Zone::Neck => 0.03,
                _ => 0.0,
            };
            // The skin between a shin and the belly beside it is the belly's.
            let shin = limb(parent).is_some_and(|limb| {
                zone != Zone::UpperLimb(limb)
                    || rig.limb_chain(limb).is_some_and(|chain| chain[1] == parent)
            });
            let within = if shin {
                1.6 * rig.joints[parent].radius
            } else {
                f32::MAX
            };
            let owner = if head(parent) { first_head } else { parent };
            Some((owner, rig.bone(joint), thick, within))
        })
        .collect();
    let (spreading, area) = Matrix::spreading(points, triangles);
    let nearest: Vec<(usize, f32)> = points
        .par_iter()
        .map(|&p| {
            let mut order: Vec<(f32, usize, Vec3)> = bones
                .iter()
                .filter_map(|&(owner, bone, thick, within)| {
                    let (at, far) = off(p, bone);
                    (far < within).then_some(((far - thick).max(0.02), owner, at))
                })
                .collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            // The nearest that is reached without leaving the body.
            let seen = order
                .iter()
                .find(|&&(_, _, at)| (1..8).all(|i| inside(p.lerp(at, i as f32 / 8.0)) < 0.012));
            let &(far, owner, _) = seen.unwrap_or(&order[0]);
            (owner, far)
        })
        .collect();
    let held: Vec<f32> = nearest
        .iter()
        .zip(&area)
        .map(|(&(_, far), area)| area / (far * far) * 1.0)
        .collect();
    let shares: Vec<Vec<f32>> = (0..count)
        .into_par_iter()
        .map(|joint| {
            let to: Vec<f32> = nearest
                .iter()
                .map(|&(owner, _)| f32::from(u8::from(owner == joint)))
                .collect();
            if to.iter().all(|&to| to == 0.0) {
                to
            } else {
                spreading.settle(&held, &to)
            }
        })
        .collect();
    (0..points.len())
        .map(|p| {
            let mut row: Vec<f32> = shares.iter().map(|joint| joint[p].max(0.0)).collect();
            // Between two legs the skin is the trunk's, and neither pulls it over.
            for (joint, share) in row.iter_mut().enumerate() {
                if limb(joint).is_some() {
                    let beside = points[p].x / rig.joints[joint].position.x;
                    let t = ((beside - 0.05) / 0.45).clamp(0.0, 1.0);
                    *share *= t * t * (3.0 - 2.0 * t);
                }
            }
            let sum: f32 = row.iter().sum();
            row.iter_mut().for_each(|share| *share /= sum.max(1e-6));
            row
        })
        .collect()
}

/// A share between points that have none of it and points that have all of it,
/// running evenly from the ones to the others. `fixed` says which are which.
pub fn between(points: &[Vec3], triangles: &[[u32; 3]], fixed: &[Option<f32>]) -> Vec<f32> {
    let (spreading, _) = Matrix::spreading(points, triangles);
    let held: Vec<f32> = fixed
        .iter()
        .map(|fixed| if fixed.is_some() { 1e5 } else { 1e-6 })
        .collect();
    let to: Vec<f32> = fixed.iter().map(|fixed| fixed.unwrap_or(0.0)).collect();
    spreading
        .settle(&held, &to)
        .into_iter()
        .map(|share| share.clamp(0.0, 1.0))
        .collect()
}
