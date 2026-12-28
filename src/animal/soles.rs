//! Feet that are made and not cut: an elephant's round one with its nails, and
//! a camel's broad pad with two toes.
//!
//! They stand beside the casts of the asset ([`super::hide::Hide::feet`]) and
//! say the same things in the same units, so that everything that wears a foot
//! wears one of these as well.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use super::coat::step;
use super::hide::Corner;
use super::parts::Cast;
use crate::det::DetMath;

/// How many places round a foot has, and how many of them its coarse net.
const ROUND: usize = 20;
/// How many places a nail has across and up.
const NAIL: [usize; 2] = [4, 3];

/// What makes one kind of foot.
struct Last {
    /// Its rings from the floor up: height, half how wide it is and how far it
    /// reaches forward and back, in half widths of itself.
    rings: &'static [[f32; 4]],
    /// How deep it is parted before between two toes.
    parted: f32,
    /// The nails: how many degrees from straight ahead each stands on the
    /// right side and on the left, half how wide it is, and how high it reaches
    /// from where.
    nails: &'static [[f32; 4]],
}

const ELEPHANT: Last = Last {
    rings: &[
        [0.0, 0.88, 0.92, 0.86],
        [0.06, 0.99, 1.04, 0.97],
        [0.24, 1.02, 1.07, 1.00],
        [0.50, 0.97, 1.01, 0.96],
        [0.95, 0.94, 0.95, 0.94],
        // It goes into the leg all at once: two skins that run side by side
        // cross in a ragged line.
        [1.27, 0.92, 0.92, 0.92],
        [1.38, 0.78, 0.78, 0.78],
        [1.85, 0.64, 0.64, 0.64],
    ],
    parted: 0.0,
    nails: &[
        [14.0, 0.165, 0.09, 0.66],
        [-14.0, 0.165, 0.09, 0.66],
        [43.0, 0.155, 0.09, 0.60],
        [-43.0, 0.155, 0.09, 0.60],
        [73.0, 0.130, 0.09, 0.50],
        [-73.0, 0.130, 0.09, 0.50],
    ],
};

const CAMEL: Last = Last {
    rings: &[
        [0.0, 0.96, 1.26, 0.88],
        [0.07, 1.10, 1.42, 0.98],
        [0.22, 1.11, 1.42, 0.98],
        [0.42, 0.98, 1.20, 0.90],
        [0.66, 0.80, 0.92, 0.82],
        [1.00, 0.79, 0.83, 0.81],
        [1.40, 0.87, 0.87, 0.87],
        [1.90, 0.72, 0.72, 0.72],
    ],
    parted: 0.30,
    nails: &[[17.0, 0.165, 0.10, 0.46], [-17.0, 0.165, 0.10, 0.46]],
};

/// The elephant's foot.
pub(super) fn round() -> &'static Cast {
    static CAST: OnceLock<Cast> = OnceLock::new();
    CAST.get_or_init(|| cast(&ELEPHANT))
}

/// The camel's.
pub(super) fn pad() -> &'static Cast {
    static CAST: OnceLock<Cast> = OnceLock::new();
    CAST.get_or_init(|| cast(&CAMEL))
}

impl Last {
    /// The place `turn` radians from straight ahead at a height.
    fn at(&self, high: f32, turn: f32) -> Vec3 {
        let after = self
            .rings
            .iter()
            .position(|ring| ring[0] >= high)
            .unwrap_or(self.rings.len() - 1)
            .max(1);
        let (a, b) = (self.rings[after - 1], self.rings[after]);
        let share = ((high - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
        let [_, wide, fore, back]: [f32; 4] = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * share);
        let (sin, cos) = (turn.det_sin(), turn.det_cos());
        // Between two toes it is drawn in, most at the floor and before.
        let slit =
            self.parted * step(0.34, 0.0, sin.abs()) * step(0.0, 0.6, cos) * step(0.62, 0.20, high);
        let long = if cos > 0.0 { fore } else { back } * (1.0 - slit);
        Vec3::new(sin * wide, high, cos * long)
    }
}

fn cast(last: &Last) -> Cast {
    let mut cast = Cast {
        points: Vec::new(),
        horn: Vec::new(),
        corners: Vec::new(),
        triangles: Vec::new(),
        coarse: Vec::new(),
    };
    let put = |cast: &mut Cast, at: Vec3, horn: bool, uv: Vec2| {
        cast.points.push(at);
        cast.horn.push(horn);
        cast.corners.push(Corner {
            point: cast.points.len() as u16 - 1,
            uv,
        });
    };
    let around = |side: usize| side as f32 / ROUND as f32 * std::f32::consts::TAU;
    // The wall: the seam lies behind, where a ring's last place is its first.
    let rings = last.rings.len();
    for (row, ring) in last.rings.iter().enumerate() {
        for side in 0..ROUND {
            let turn = around(side) + std::f32::consts::PI;
            let v = 0.03 + 0.62 * row as f32 / (rings - 1) as f32;
            let uv = Vec2::new(0.02 + 0.96 * side as f32 / ROUND as f32, v);
            put(&mut cast, last.at(ring[0], turn), false, uv);
        }
        // The seam's other corner.
        cast.corners.push(Corner {
            point: (row * ROUND) as u16,
            uv: Vec2::new(0.98, 0.03 + 0.62 * row as f32 / (rings - 1) as f32),
        });
    }
    let row = ROUND + 1;
    let wall = |every: usize, rows: &[usize]| {
        let mut out = Vec::new();
        for pair in rows.windows(2) {
            for side in (0..ROUND).step_by(every) {
                let [a, b] = [pair[0] * row + side, pair[0] * row + side + every];
                let [c, d] = [pair[1] * row + side + every, pair[1] * row + side];
                let [a, b, c, d] = [a, b, c, d].map(|k| k as u32);
                out.extend([[a, b, c], [a, c, d]]);
            }
        }
        out
    };
    cast.triangles = wall(1, &(0..rings).collect::<Vec<_>>());
    cast.coarse = wall(2, &[0, 2, 4, rings - 1]);
    // The sole, whose rim shares the wall's points and has its own corners.
    let first = cast.corners.len() as u32;
    for side in 0..ROUND {
        let turn = around(side);
        cast.corners.push(Corner {
            point: side as u16,
            uv: Vec2::new(0.26 + 0.22 * turn.det_sin(), 0.84 + 0.14 * turn.det_cos()),
        });
    }
    put(&mut cast, Vec3::ZERO, false, Vec2::new(0.26, 0.84));
    let middle = first + ROUND as u32;
    let sole = |every: usize| {
        (0..ROUND)
            .step_by(every)
            .map(|side| {
                [
                    first + side as u32,
                    middle,
                    first + ((side + every) % ROUND) as u32,
                ]
            })
            .collect::<Vec<_>>()
    };
    cast.triangles.extend(sole(1));
    cast.coarse.extend(sole(2));
    // The nails, each a shield that stands a little off the wall.
    let [across, up] = NAIL;
    for (nail, &[turn, half, low, high]) in last.nails.iter().enumerate() {
        let first = cast.corners.len() as u32;
        let turn = turn.to_radians();
        for j in 0..up {
            for i in 0..across {
                let (s, t) = (
                    i as f32 / (across - 1) as f32 * 2.0 - 1.0,
                    j as f32 / (up - 1) as f32,
                );
                // Narrower and rounded off above.
                let own = half * (1.0 - 0.28 * t * t);
                let y = low + (high - low) * (t - 0.18 * s * s * t);
                let at = last.at(y, turn + s * own);
                let out = Vec3::new(at.x, 0.0, at.z).normalize_or(Vec3::Z);
                let edge = (1.0 - s * s) * (1.0 - 0.75 * t * t);
                let at = at + out * (0.070 * edge - 0.008);
                let uv = Vec2::new(
                    0.54 + 0.15 * (nail % 3) as f32 + 0.12 * (s * 0.5 + 0.5),
                    0.72 + 0.13 * (nail / 3) as f32 + 0.10 * t,
                );
                put(&mut cast, at, true, uv);
            }
        }
        for j in 0..up - 1 {
            for i in 0..across - 1 {
                let a = first + (j * across + i) as u32;
                let [b, c, d] = [a + 1, a + 1 + across as u32, a + across as u32];
                for net in [&mut cast.triangles, &mut cast.coarse] {
                    net.extend([[a, b, c], [a, c, d]]);
                }
            }
        }
    }
    cast
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_made_foot_stands_on_the_floor_and_faces_outward() {
        for (name, cast) in [("round", round()), ("pad", pad())] {
            assert!(cast.points.iter().all(|at| at.y >= 0.0), "{name}");
            assert!(
                cast.triangles.len() < 420,
                "{name}: {}",
                cast.triangles.len()
            );
            for corners in &cast.triangles {
                let [a, b, c] = corners
                    .map(|corner| cast.points[usize::from(cast.corners[corner as usize].point)]);
                let facing = (b - a).cross(c - a);
                let middle = (a + b + c) / 3.0;
                assert!(
                    facing.dot(middle - Vec3::new(0.0, 0.6, 0.0)) > -1e-4,
                    "{name}: turned in at {middle}"
                );
            }
            for corner in &cast.corners {
                assert!(
                    corner.uv.cmpge(Vec2::ZERO).all() && corner.uv.cmple(Vec2::ONE).all(),
                    "{name}: {:?}",
                    corner.uv
                );
            }
        }
    }
}
