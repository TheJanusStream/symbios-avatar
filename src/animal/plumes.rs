//! Feathers: what a griffin has before its last ribs, and hair behind them.
//!
//! They are painted one by one. Each has a seat on the neutral animal, close by
//! its neighbours, and lies along the skin the way hair does there; what is
//! nearer the beak lies over what is further back. A feather is of one colour,
//! the one the coat has at its seat, so where two colours meet they do so
//! feather by feather, and where the feathers end their tips lie over the fur.

use glam::Vec3;

use super::coat::{Chart, Seen, Spot};
use super::parts::Part;
use super::skin::Skin;
use crate::det::DetMath;

/// How far apart the seats are, in shares of a feather's length.
const APART: f32 = 0.40;
/// How wide a feather is to either side, in shares of its length.
const WIDE: f32 = 0.34;
/// The longest feather, in shares of the withers' height.
const LONGEST: f32 = 0.085;

/// One feather.
struct Quill {
    at: Vec3,
    out: Vec3,
    /// The way it lies, and across it.
    down: Vec3,
    across: Vec3,
    long: f32,
    /// What the coat is asked for: the place of its seat.
    seen: Seen,
    /// A number between nought and one of its own.
    own: f32,
}

/// The feather that lies uppermost at a spot.
pub(super) struct Feather<'a> {
    /// How far from its root to its tip the spot is.
    pub along: f32,
    /// How far from its shaft to its edge, on either side.
    pub aside: f32,
    /// Its seat.
    pub seen: &'a Seen,
    /// A number between nought and one of its own.
    pub own: f32,
}

/// All feathers of an animal.
pub(super) struct Plumage {
    quills: Vec<Quill>,
    /// Those that may lie over what is by each point of the neutral animal.
    near: Vec<Vec<u16>>,
}

/// How long a feather is at a spot: small on the face, longest on the breast
/// and the shoulders.
fn length(seen: &Seen) -> f32 {
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let step = super::coat::step;
    let at = seen.spot.at;
    let body = mix(0.060, LONGEST, step(0.34, 0.05, at.z));
    let body = mix(body, 0.050, step(0.62, 0.40, at.y));
    let face = mix(0.036, 0.018, step(0.10, 0.62, seen.face.z));
    mix(body, face, step(-0.30, 0.16, seen.face.z) * seen.head)
}

impl Plumage {
    /// Lays the feathers of an animal with such a `chart`, or none.
    pub(super) fn of(chart: &Chart, neutral: &Skin, lies: &[Vec3]) -> Option<Self> {
        if !chart.feathered() {
            return None;
        }
        let mut quills: Vec<Quill> = Vec::new();
        // The seats in cubes as wide as the longest feather, to find neighbours.
        let cube = |at: Vec3| (at / LONGEST).floor().as_ivec3();
        let mut seated: std::collections::BTreeMap<[i32; 3], Vec<u16>> =
            std::collections::BTreeMap::new();
        let round = |at: Vec3| {
            let middle = cube(at);
            (0..27).map(move |k| {
                [
                    middle.x + k % 3 - 1,
                    middle.y + k / 3 % 3 - 1,
                    middle.z + k / 9 - 1,
                ]
            })
        };
        for (point, &(part, on)) in neutral.at.iter().enumerate() {
            let at = neutral.points[point];
            let out = neutral.normals[point];
            if part != Part::Hide {
                continue;
            }
            let seen = chart.see(Spot { part, on, at, out });
            let down = lies[point];
            if chart.plumed(&seen) < 0.5 || down == Vec3::ZERO {
                continue;
            }
            let long = length(&seen);
            let taken = round(at)
                .filter_map(|own| seated.get(&own))
                .flatten()
                .any(|&own| {
                    let other = &quills[usize::from(own)];
                    other.at.distance(at) < APART * long && other.out.dot(out) > 0.0
                });
            if taken {
                continue;
            }
            let own = chance(quills.len() as u32);
            // No two lie quite alike.
            let across = out.cross(down).normalize_or_zero();
            let turned = (down + across * (0.22 * (own - 0.5))).normalize_or(down);
            seated
                .entry(cube(at).to_array())
                .or_default()
                .push(quills.len() as u16);
            quills.push(Quill {
                at,
                out,
                down: turned,
                across: out.cross(turned).normalize_or_zero(),
                long: long * (0.92 + 0.16 * own),
                seen,
                own: chance(quills.len() as u32 + 7919),
            });
        }
        let near = neutral
            .points
            .iter()
            .map(|&at| {
                round(at)
                    .filter_map(|own| seated.get(&own))
                    .flatten()
                    .copied()
                    .filter(|&own| {
                        let quill = &quills[usize::from(own)];
                        // A facet reaches a little past its corner.
                        quill.at.distance(at) < quill.long + 0.02
                    })
                    .collect()
            })
            .collect();
        Some(Self { quills, near })
    }

    /// The feather one sees at a spot by a point of the neutral animal.
    pub(super) fn at(&self, point: usize, spot: &Spot) -> Option<Feather<'_>> {
        let mut top: Option<Feather> = None;
        for &own in &self.near[point] {
            let quill = &self.quills[usize::from(own)];
            let off = spot.at - quill.at;
            let along = off.dot(quill.down) / quill.long + 0.10;
            if !(0.0..1.0).contains(&along)
                || top.as_ref().is_some_and(|top| top.along > along)
                || quill.out.dot(spot.out) < 0.2
            {
                continue;
            }
            // Its sides run out to a round tip.
            let round = ((along - 0.45) / 0.55).max(0.0);
            let half =
                WIDE * (0.75 + 0.25 * (along / 0.45).min(1.0)) * (1.0 - round * round).sqrt();
            let aside = off.dot(quill.across) / (quill.long * half.max(1e-3));
            if aside.abs() < 1.0 {
                top = Some(Feather {
                    along,
                    aside,
                    seen: &quill.seen,
                    own: quill.own,
                });
            }
        }
        top
    }
}

/// A number between nought and one for a feather.
fn chance(of: u32) -> f32 {
    let mut h = of.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// How light a bird's scaled skin is at a spot, and how high it stands: plates
/// across the front of the shank and over the toes, small scales elsewhere.
pub(super) fn scales(spot: &Spot) -> [f32; 2] {
    let Spot { part, at, out, .. } = *spot;
    let edge = |share: f32| {
        let off = (share - share.floor() - 0.5).abs() * 2.0;
        super::coat::step(1.0, 0.72, off)
    };
    let plate = if part == Part::Foot {
        // Round the toes, a plate behind the other from the knuckle out.
        let knuckle = super::hide::NEUTRAL.fore[4];
        let from = Vec3::new(at.x.abs() - knuckle[2], 0.0, at.z - knuckle[1]);
        edge(from.length() / 0.0125)
    } else if out.z > 0.1 {
        edge((at.y + 0.10 * (1.0 - out.z)) / 0.0165)
    } else {
        let turn = out.x.det_atan2(-out.z) / std::f32::consts::TAU;
        let row = (at.y / 0.010).floor();
        edge(at.y / 0.010).min(edge(turn * 16.0 + 0.5 * row.rem_euclid(2.0)))
    };
    [0.62 + 0.38 * plate, plate]
}
