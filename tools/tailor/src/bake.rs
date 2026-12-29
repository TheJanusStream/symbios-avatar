//! What the light mesh lost, read back from the sculpt into a sheet: which way
//! the surface faces, how shut in it is, and which colour it has.

use glam::{Vec2, Vec3};
use rayon::prelude::*;

use crate::mesh::{Mesh, Tree, dome};

/// One texel of a garment's sheet.
#[derive(Clone, Copy, Debug)]
pub struct Texel {
    /// The sculpt's normal in the light mesh's own frame there.
    pub lean: [f32; 2],
    /// Light left in the crease times the sculptor's own darkening.
    pub shade: f32,
    pub region: u8,
}

/// How far from the light mesh the sculpt is looked for, in metres.
const REACH: f32 = 0.022;

/// How far a crease is felt.
const CREASE: f32 = 0.11;

pub struct Job<'a> {
    pub light: &'a Mesh,
    /// The triangles to paint, where their corners lie on the sheet and how
    /// they face.
    pub places: Vec<(usize, [Vec2; 3], [Vec3; 3])>,
    pub sculpt: &'a Tree<'a>,
    /// The sculpt's colours, by region: colour and gloss.
    pub palette: &'a [[f32; 4]],
}

/// Paints every texel the triangles cover, a margin around them included.
pub fn paint(jobs: &[Job], size: [usize; 2], margin: f32) -> Vec<Option<Texel>> {
    let [w, h] = size;
    // Which triangle each texel belongs to: the one it lies in, else the nearest within the margin.
    let mut owner: Vec<(f32, u32, u32)> = vec![(margin, u32::MAX, 0); w * h];
    for (j, job) in jobs.iter().enumerate() {
        for (i, (_, q, _)) in job.places.iter().enumerate() {
            let low = q[0].min(q[1]).min(q[2]) - margin - 0.3;
            let high = q[0].max(q[1]).max(q[2]) + margin + 0.3;
            for y in low.y.max(0.0) as usize..=(high.y.max(0.0) as usize).min(h - 1) {
                for x in low.x.max(0.0) as usize..=(high.x.max(0.0) as usize).min(w - 1) {
                    let far = crate::charts::apart(Vec2::new(x as f32 + 0.5, y as f32 + 0.5), *q);
                    let slot = &mut owner[y * w + x];
                    if far < slot.0 {
                        *slot = (far, j as u32, i as u32);
                    }
                }
            }
        }
    }
    owner
        .par_iter()
        .enumerate()
        .map(|(at, &(_, j, i))| {
            let job = jobs.get(j as usize)?;
            let (t, q, n) = job.places[i as usize];
            let (mut lean, mut shade, mut took) = (Vec2::ZERO, 0.0, 0.0);
            let mut votes = [0u8; 8];
            for (k, (dx, dy)) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                .into_iter()
                .enumerate()
            {
                let p = Vec2::new((at % w) as f32 + dx, (at / w) as f32 + dy);
                if let Some((l, s, r)) = look(job, t, q, n, p, at * 4 + k) {
                    lean += l;
                    shade += s;
                    took += 1.0;
                    votes[usize::from(r)] += 1;
                }
            }
            if took == 0.0 {
                return Some(Texel {
                    lean: [0.0; 2],
                    shade: 0.7,
                    region: 0,
                });
            }
            let region = (0..8).max_by_key(|&r| (votes[r], 8 - r)).unwrap() as u8;
            Some(Texel {
                lean: (lean / took).to_array(),
                shade: shade / took,
                region,
            })
        })
        .collect()
}

fn look(
    job: &Job,
    t: usize,
    q: [Vec2; 3],
    n: [Vec3; 3],
    p: Vec2,
    spin: usize,
) -> Option<(Vec2, f32, u8)> {
    let light = job.light;
    let area = (q[1] - q[0]).perp_dot(q[2] - q[0]);
    if area.abs() < 1e-9 {
        return None;
    }
    let v = (p - q[0]).perp_dot(q[2] - q[0]) / area;
    let w = (q[1] - q[0]).perp_dot(p - q[0]) / area;
    let mut weights = [1.0 - v - w, v, w].map(|x: f32| x.max(0.0));
    let sum: f32 = weights.iter().sum();
    weights.iter_mut().for_each(|x| *x /= sum);
    let own = light.triangles[t].map(|k| k as usize);
    let mix = |of: [Vec3; 3]| of[0] * weights[0] + of[1] * weights[1] + of[2] * weights[2];
    let (point, normal) = (
        mix(own.map(|k| light.points[k])),
        mix(n).normalize_or(Vec3::Y),
    );
    let sculpt = job.sculpt.mesh;
    // The sculpt is looked for along the smooth normal, but within a cone
    // about the triangle's own: at the corner of a hem the smooth one can lie
    // so flat that it finds the inside of the cloth.
    let aim = {
        let [a, b, c] = light.corners(t);
        let face = (b - a).cross(c - a).normalize_or(normal);
        let along = normal.dot(face);
        if along < 0.8 {
            face * 0.8 + (normal - face * along).normalize_or_zero() * 0.6
        } else {
            normal
        }
    };

    // The nearest sheet of the sculpt that faces the same way.
    // One that lies buried under another is not what is seen there.
    let mut best: Option<(f32, crate::mesh::Hit)> = None;
    for hit in job.sculpt.all(point + aim * REACH, -aim, 2.0 * REACH) {
        let out = hit.mix(sculpt, |k| sculpt.normals[k]).normalize_or_zero();
        let from = hit.mix(sculpt, |k| sculpt.points[k]) + out * 0.0008;
        let buried = [out, aim, (out + aim).normalize_or(out)]
            .into_iter()
            .all(|way| job.sculpt.blocked(from, way, 0.012));
        let cost = (hit.far - REACH).abs()
            + if out.dot(aim) < 0.1 { 0.02 } else { 0.0 }
            + if buried { 0.012 } else { 0.0 };
        if best.as_ref().is_none_or(|(least, _)| cost < *least) {
            best = Some((cost, hit));
        }
    }
    let hit = match best {
        Some((cost, hit)) if cost < 0.018 => hit,
        _ => job.sculpt.nearest(point, 0.05, |f| {
            let [a, b, c] = sculpt.corners(f);
            (b - a).cross(c - a).dot(aim) > 0.0
        })?,
    };
    let there = hit.mix(sculpt, |k| sculpt.normals[k]).normalize_or(normal);
    let place = hit.mix(sculpt, |k| sculpt.points[k]);

    // The frame a renderer rebuilds from the sheet's own axes.
    let [a, b, c] = light.corners(t);
    let (ab, ac) = (b - a, c - a);
    let (d1, d2) = (q[1] - q[0], q[2] - q[0]);
    let across = (ab * d2.y - ac * d1.y) / area;
    let down = (ac * d1.x - ab * d2.x) / area;
    let x = (across - normal * normal.dot(across)).normalize_or_zero();
    let mut y = normal.cross(x);
    if y.dot(down) < 0.0 {
        y = -y;
    }
    let mut lean = Vec2::new(there.dot(x), there.dot(y));
    if there.dot(normal) < 0.12 {
        lean = lean.normalize_or_zero() * 0.99;
    }

    // How much of the sky the place sees within a crease's reach.
    const RAYS: usize = 24;
    let from = place + there * 0.0012;
    let mut open = 0.0;
    for way in dome(there, RAYS, spin as f32 * 1.7) {
        open += if job.sculpt.blocked(from, way, CREASE * 0.3) {
            0.0
        } else if job.sculpt.blocked(from, way, CREASE) {
            0.55
        } else {
            1.0
        };
    }
    let colour: [f32; 4] = std::array::from_fn(|k| {
        let [a, b, c] = sculpt.triangles[hit.triangle].map(|i| sculpt.colours[i as usize][k]);
        a * hit.weights[0] + b * hit.weights[1] + c * hit.weights[2]
    });
    let (region, dark) = region(colour, job.palette);
    Some((lean, (open / RAYS as f32) * dark, region))
}

/// Which of the sculptor's colours a colour is, and how much darker.
pub fn region(colour: [f32; 4], palette: &[[f32; 4]]) -> (u8, f32) {
    palette
        .iter()
        .enumerate()
        .map(|(r, own)| {
            let (mut top, mut low) = (0.0, 1e-9);
            for k in 0..3 {
                top += colour[k] * own[k];
                low += own[k] * own[k];
            }
            let dark = (top / low).clamp(0.55, 1.1);
            let off: f32 = (0..3)
                .map(|k| (colour[k] - own[k] * dark).powi(2))
                .sum::<f32>()
                .sqrt()
                / low.sqrt()
                + (colour[3] - own[3]).abs() * 2.0
                + (dark - 1.0).abs() * 0.1;
            (off, r as u8, dark.min(1.0))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or((0, 1.0), |(_, r, dark)| (r, dark))
}
