//! What a cut knows of the head it grows on.
//!
//! A cut is drawn once, on the resting figure: so many degrees round, so many
//! up, so far off the skin. Every direction there meets the skin in one triangle
//! of the template, and that same triangle, moved, is where the direction meets
//! this person's own skin. So a hairline stays on the hairline and a temple on
//! the temple however wild the head, and nothing is searched per build.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use super::super::shape::Shaped;
use super::super::template::{FIRST_LID, MIRROR, Place, Template};
use crate::det::DetMath;
use crate::hair::follicle::scalp::Params as Hairline;
use crate::mesh::VertexSkin;

/// Degrees between two directions of the tables.
const STEP: f32 = 5.0;
/// Directions round one side, from the face to the back.
const ROUND: usize = 37;
/// Directions up, from straight down's neighbour to straight up.
const UP: usize = 35;
/// The lowest of them.
const LOWEST: f32 = -80.0;

/// The middle of the skull on the resting figure, and the point the lower face
/// is seen from.
const MIDDLE: Vec3 = Vec3::new(0.0, 0.3195, 0.0170);
const JAW: Vec3 = Vec3::new(0.0, 0.2430, 0.0560);
/// The eyes' height there, which the painted hairline is measured from.
const EYES: f32 = 0.3031;
/// The resting head's own unit: chin to crown.
const TALL: f32 = 0.2181;

/// How far the nape's slider moves the hairline there per step, in metres on the
/// resting head.
const NAPE: f32 = 0.016;

/// The hairline's height over the eyes by the angle round the head, in degrees
/// from the front, on the resting figure: across the forehead, down the temple,
/// round the ear and across the nape.
const HAIRLINE: [(f32, f32); 13] = [
    (0.0, 0.0690),
    (18.0, 0.0685),
    (34.0, 0.0630),
    (48.0, 0.0520),
    (58.0, 0.0400),
    (66.0, 0.0270),
    (74.0, 0.0120),
    (82.0, -0.0040),
    (90.0, -0.0080),
    (96.0, 0.0030),
    (120.0, -0.0460),
    (150.0, -0.0700),
    (180.0, -0.0760),
];

/// The middle the hairline's angle is measured round, along z.
const HAIRLINE_ROUND: f32 = 0.022;

pub(crate) fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn along(table: &[(f32, f32)], at: f32) -> f32 {
    let next = table.partition_point(|&(key, _)| key < at);
    match (next.checked_sub(1).map(|i| table[i]), table.get(next)) {
        (Some((a, va)), Some(&(b, vb))) => va + (vb - va) * smooth(a, b, at),
        (Some((_, value)), None) | (None, Some(&(_, value))) => value,
        (None, None) => 0.0,
    }
}

/// How far a place on the resting head lies above the hairline this record asks
/// for, in metres there; below nothing it is bare. The painted scalp and the
/// locks both ask this, so they end on one line.
#[must_use]
pub(crate) fn above_hairline(at: Vec3, asked: &Hairline) -> f32 {
    let round = at.x.abs().det_atan2(at.z - HAIRLINE_ROUND).to_degrees();
    let front = 1.0 - smooth(46.0, 72.0, round);
    let bays = smooth(12.0, 30.0, round) * (1.0 - smooth(46.0, 66.0, round));
    let back = smooth(108.0, 140.0, round);
    let line = along(&HAIRLINE, round) - 0.012 * asked.line * front
        + 0.030 * (asked.temples - 0.25).max(-0.1) * bays
        - NAPE * asked.nape * back;
    at.y - EYES - line
}

/// One direction's place on the skin: a triangle of the template and the shares
/// of its corners.
#[derive(Clone, Copy)]
struct Seat {
    points: [u16; 3],
    shares: [f32; 3],
}

/// The seats of every direction from the skull's middle and from the jaw's, on
/// the resting figure. The skull's leave the ear out.
struct Cast {
    crown: Vec<Option<Seat>>,
    jaw: Vec<Option<Seat>>,
    /// The seats' own places, holes filled: where each direction meets the
    /// resting skin.
    rest: Vec<Vec3>,
}

pub(crate) fn dir(round: f32, up: f32) -> Vec3 {
    let (round, up) = (round.to_radians(), up.to_radians());
    Vec3::new(
        round.det_sin() * up.det_cos(),
        up.det_sin(),
        round.det_cos() * up.det_cos(),
    )
}

/// Degrees round and up of a direction, the inverse of [`dir`].
pub(crate) fn angles(d: Vec3) -> Vec2 {
    let d = d.normalize_or(Vec3::Y);
    Vec2::new(
        d.x.det_atan2(d.z).to_degrees(),
        d.y.clamp(-1.0, 1.0).det_asin().to_degrees(),
    )
}

impl Cast {
    fn get() -> &'static Self {
        static CAST: OnceLock<Cast> = OnceLock::new();
        CAST.get_or_init(|| {
            let template = Template::get();
            let crown = Self::seats(template, MIDDLE, true);
            let rest = filled(&crown, |point| template.places[point].at);
            Self {
                jaw: Self::seats(template, JAW, false),
                crown,
                rest,
            }
        })
    }

    /// How many degrees up a hairline lies, by the direction round.
    fn hairline(&self, asked: &Hairline) -> [f32; ROUND] {
        std::array::from_fn(|round| {
            // The highest crossing seen from above: from there up it is hair.
            let height = |up: usize| above_hairline(self.rest[round * UP + up], asked);
            (0..UP - 1)
                .rev()
                .find(|&up| height(up) < 0.0)
                .map_or(LOWEST, |up| {
                    let (a, b) = (height(up), height(up + 1));
                    LOWEST + (up as f32 + (-a / (b - a)).clamp(0.0, 1.0)) * STEP
                })
        })
    }

    fn seats(template: &Template, from: Vec3, bare: bool) -> Vec<Option<Seat>> {
        let mut seats = vec![None; ROUND * UP];
        let mut far = vec![0.0f32; ROUND * UP];
        let skin = |place: &Place| place.head && !place.inside && !(bare && place.ear > 0.30);
        // The left half's triangles alone: the tables hold one side.
        for triangle in &template.triangles[..template.triangles.len() / 2] {
            let points = triangle.map(|corner| template.corners[corner as usize].point);
            let places = points.map(|point| template.places[point as usize]);
            if !places.iter().all(skin) {
                continue;
            }
            let [a, b, c] = places.map(|place| place.at - from);
            let (ab, ac) = (b - a, c - a);
            for round in 0..ROUND {
                // Just off the midline, where a ray would run along an edge.
                let turn = (round as f32 * STEP).clamp(1.0, 179.0);
                for up in 0..UP {
                    let d = dir(turn, LOWEST + up as f32 * STEP);
                    let p = d.cross(ac);
                    let area = ab.dot(p);
                    if area.abs() < 1.0e-12 {
                        continue;
                    }
                    let u = -a.dot(p) / area;
                    let q = -a.cross(ab);
                    let v = d.dot(q) / area;
                    let t = ac.dot(q) / area;
                    let at = round * UP + up;
                    if u >= -1.0e-3 && v >= -1.0e-3 && u + v <= 1.001 && t > far[at] {
                        far[at] = t;
                        seats[at] = Some(Seat {
                            points,
                            shares: [1.0 - u - v, u, v],
                        });
                    }
                }
            }
        }
        seats
    }
}

/// A point per direction, the ones that met no skin drawn evenly between those
/// that did.
fn filled(seats: &[Option<Seat>], point: impl Fn(usize) -> Vec3) -> Vec<Vec3> {
    let mut all: Vec<Vec3> = seats
        .iter()
        .map(|seat| {
            seat.map_or(Vec3::ZERO, |seat| {
                let at = |i: usize| point(seat.points[i] as usize) * seat.shares[i];
                at(0) + at(1) + at(2)
            })
        })
        .collect();
    let mut known: Vec<bool> = seats.iter().map(Option::is_some).collect();
    // First from any neighbour that has one, then a few rounds of evening out.
    let near = |at: usize| {
        let (round, up) = (at / UP, at % UP);
        [
            (round > 0).then(|| at - UP),
            (round + 1 < ROUND).then(|| at + UP),
            (up > 0).then(|| at - 1),
            (up + 1 < UP).then(|| at + 1),
        ]
    };
    for _ in 0..ROUND {
        if known.iter().all(|&one| one) {
            break;
        }
        let had = known.clone();
        for at in 0..all.len() {
            if had[at] {
                continue;
            }
            let (mut sum, mut count) = (Vec3::ZERO, 0.0);
            for other in near(at).into_iter().flatten().filter(|&other| had[other]) {
                sum += all[other];
                count += 1.0;
            }
            if count > 0.0 {
                all[at] = sum / count;
                known[at] = true;
            }
        }
    }
    for _ in 0..12 {
        for at in 0..all.len() {
            if seats[at].is_none() {
                let (sum, count) = near(at)
                    .into_iter()
                    .flatten()
                    .fold((Vec3::ZERO, 0.0), |(sum, n), other| {
                        (sum + all[other], n + 1.0)
                    });
                all[at] = sum / count;
            }
        }
    }
    all
}

/// The skin round a head, for keeping hair out of it: points with their
/// normals, found by the cell they lie in.
struct Field {
    cell: f32,
    /// The points sorted by cell, and each cell's first in them.
    points: Vec<u32>,
    starts: Vec<u32>,
    low: Vec3,
    size: [usize; 3],
}

impl Field {
    fn new(points: &[Vec3], cell: f32, low: Vec3, high: Vec3) -> Self {
        let size = ((high - low) / cell).to_array().map(|n| n as usize + 1);
        let index = |at: Vec3| -> Option<usize> {
            let at = (at - low) / cell;
            (at.min_element() >= 0.0).then_some(())?;
            let [x, y, z] = at.to_array().map(|n| n as usize);
            (x < size[0] && y < size[1] && z < size[2]).then(|| (z * size[1] + y) * size[0] + x)
        };
        let count = size[0] * size[1] * size[2];
        let mut starts = vec![0u32; count + 1];
        let cells: Vec<Option<usize>> = points.iter().map(|&at| index(at)).collect();
        for &cell in cells.iter().flatten() {
            starts[cell + 1] += 1;
        }
        for at in 0..count {
            starts[at + 1] += starts[at];
        }
        let mut next = starts.clone();
        let mut sorted = vec![0u32; starts[count] as usize];
        for (point, cell) in cells.iter().enumerate() {
            if let &Some(cell) = cell {
                sorted[next[cell] as usize] = point as u32;
                next[cell] += 1;
            }
        }
        Self {
            cell,
            points: sorted,
            starts,
            low,
            size,
        }
    }

    /// Every point in the cells within `reach` cells of a place.
    fn near(&self, at: Vec3, reach: i32, mut each: impl FnMut(usize)) {
        let at = ((at - self.low) / self.cell).floor().as_ivec3();
        let span = |at: i32, size: usize| (at - reach).max(0)..(at + reach + 1).min(size as i32);
        for z in span(at.z, self.size[2]) {
            for y in span(at.y, self.size[1]) {
                for x in span(at.x, self.size[0]) {
                    let cell = (z as usize * self.size[1] + y as usize) * self.size[0] + x as usize;
                    let (from, to) = (self.starts[cell], self.starts[cell + 1]);
                    for &point in &self.points[from as usize..to as usize] {
                        each(point as usize);
                    }
                }
            }
        }
    }
}

/// One person's head, measured.
pub(crate) struct Skull<'a> {
    /// The body hair lies on: the skin, or the outermost cloth over it.
    body: Vec<Vec3>,
    shaped: &'a Shaped,
    /// The skull's middle.
    pub middle: Vec3,
    /// This head's own unit, in metres: what a resting head's height is there.
    pub unit: f32,
    /// Half the skull's breadth and depth.
    pub breadth: f32,
    pub depth: f32,
    /// The heights of the chin's underside and of the crown.
    pub chin: f32,
    /// The middles of the two eyes, and the radius of one.
    pub eyes: [Vec3; 2],
    pub globe: f32,
    crown: Vec<Vec3>,
    jaw_middle: Vec3,
    jaw: Vec<Vec3>,
    /// How many degrees up the hairline lies, by the direction round.
    hairline: [f32; ROUND],
    /// And how many of them this record moved it.
    moved: [f32; ROUND],
    field: Field,
}

impl<'a> Skull<'a> {
    /// `over` is how far off each point of the skin the outermost cloth lies.
    pub fn measure(shaped: &'a Shaped, asked: &Hairline, over: Option<&[f32]>) -> Self {
        let cast = Cast::get();
        let mut body = shaped.points.clone();
        if let Some(over) = over {
            for ((at, normal), off) in body.iter_mut().zip(&shaped.normals).zip(over) {
                *at += *normal * *off;
            }
        }
        let at = |point: usize| shaped.points[point];
        let mut crown = filled(&cast.crown, at);
        // The scan's own small bumps are not a head of hair's.
        for _ in 0..2 {
            let old = crown.clone();
            for round in 1..ROUND - 1 {
                for up in 1..UP - 1 {
                    let here = round * UP + up;
                    crown[here] = old[here] * 0.5
                        + (old[here - 1] + old[here + 1] + old[here - UP] + old[here + UP]) * 0.125;
                }
            }
        }
        let jaw = filled(&cast.jaw, at);
        let level = ((0.0 - LOWEST) / STEP) as usize;
        let (front, back) = (crown[level + 4], crown[(ROUND - 1) * UP + level + 1]);
        let top = crown[UP - 1].y;
        let side = |table: &[Vec3]| {
            (0..ROUND)
                .flat_map(|round| (level..level + 6).map(move |up| round * UP + up))
                .fold(0.0f32, |most, at| most.max(table[at].x))
        };
        let breadth = side(&crown);
        let depth = (front.z - back.z) * 0.5;
        let rest = |round: usize, up: usize| cast.rest[round * UP + up];
        let (rest_front, rest_back) = (rest(0, level + 4), rest(ROUND - 1, level + 1));
        let rest_depth = (rest_front.z - rest_back.z) * 0.5;
        let rest_top = rest(0, UP - 1).y;
        // The middle keeps its share of the way from the hairline to the crown,
        // and from front to back.
        let share = (MIDDLE.y - rest_front.y) / (rest_top - rest_front.y);
        let deep = (MIDDLE.z - rest_back.z) / (rest_front.z - rest_back.z);
        let middle = Vec3::new(
            0.0,
            front.y + (top - front.y) * share,
            back.z + (front.z - back.z) * deep,
        );
        let grown = (breadth / side(&cast.rest))
            * (depth / rest_depth)
            * ((top - middle.y) / (rest_top - MIDDLE.y));
        let unit = TALL * grown.max(1.0e-3).det_powf(1.0 / 3.0);
        let chin = jaw[0].y.min(jaw[1].y);
        let jaw_middle = {
            let lip = jaw[level];
            Vec3::new(0.0, lip.y, middle.z + (lip.z - middle.z) * 0.43)
        };
        let usual = cast.hairline(&Hairline::default());
        // A nape asked for lower than drawn is on the neck, where no lock has
        // skin of the head to stand on: there the paint alone runs on down.
        let mut hairline = cast.hairline(asked);
        let behind = (100.0 / STEP) as usize;
        for (line, usual) in hairline.iter_mut().zip(usual).skip(behind) {
            *line = line.max(usual);
        }
        for at in &mut crown {
            *at -= middle;
        }
        let low = Vec3::new(-2.6 * unit, middle.y - 6.0 * unit, middle.z - 2.4 * unit);
        let high = Vec3::new(2.6 * unit, middle.y + 1.2 * unit, middle.z + 2.6 * unit);
        Self {
            shaped,
            middle,
            unit,
            breadth,
            depth,
            chin,
            eyes: [shaped.joints[FIRST_LID], shaped.joints[FIRST_LID + 2]],
            globe: shaped.globe,
            crown,
            jaw: jaw.iter().map(|&at| at - jaw_middle).collect(),
            jaw_middle,
            moved: std::array::from_fn(|round| hairline[round] - usual[round]),
            hairline,
            field: Field::new(&body, 0.11 * unit, low, high),
            body,
        }
    }

    fn look(table: &[Vec3], round: f32, up: f32) -> Vec3 {
        let turned = round.rem_euclid(360.0);
        let left = if turned > 180.0 { -1.0 } else { 1.0 };
        let u = (if turned > 180.0 {
            360.0 - turned
        } else {
            turned
        } / STEP)
            .clamp(0.0, 36.0);
        let v = ((up - LOWEST) / STEP).clamp(0.0, UP as f32 - 1.0);
        let (i, j) = ((u as usize).min(ROUND - 2), (v as usize).min(UP - 2));
        let (u, v) = (u - i as f32, v - j as f32);
        let at = |i: usize, j: usize| table[i * UP + j];
        let point = at(i, j)
            .lerp(at(i + 1, j), u)
            .lerp(at(i, j + 1).lerp(at(i + 1, j + 1), u), v);
        if left < 0.0 { point * MIRROR } else { point }
    }

    /// How far down the neck a record asks for the nape's hairline, in metres;
    /// nothing for one drawn up.
    pub fn lowered(&self, asked: &Hairline) -> f32 {
        NAPE * asked.nape.max(0.0) * self.unit / TALL
    }

    /// How many degrees up the hairline lies in a direction round.
    pub fn hairline(&self, round: f32) -> f32 {
        Self::round(&self.hairline, round)
    }

    /// How many degrees this record moved it there.
    pub fn moved(&self, round: f32) -> f32 {
        Self::round(&self.moved, round)
    }

    fn round(table: &[f32; ROUND], round: f32) -> f32 {
        let turned = round.rem_euclid(360.0);
        let u = if turned > 180.0 {
            360.0 - turned
        } else {
            turned
        } / STEP;
        let i = (u as usize).min(ROUND - 2);
        table[i] + (table[i + 1] - table[i]) * (u - i as f32)
    }

    /// The skin in a direction from the skull's middle, `off` units out.
    pub fn scalp(&self, d: Vec3, off: f32) -> Vec3 {
        let at = angles(d);
        let skin = Self::look(&self.crown, at.x, at.y);
        self.middle + skin + skin.normalize_or(Vec3::Y) * off * self.unit
    }

    /// The skin of the lower face in a direction from the jaw's middle.
    pub fn face(&self, d: Vec3, off: f32) -> Vec3 {
        let at = angles(d);
        let skin = Self::look(&self.jaw, at.x, at.y);
        self.jaw_middle + skin + skin.normalize_or(Vec3::Z) * off * self.unit
    }

    /// The height a share of the head stands at: nothing at the chin's
    /// underside, one at the crown.
    pub fn level(&self, share: f32) -> f32 {
        const MID: f32 = 0.60;
        if share >= MID {
            self.middle.y + (share - MID) * self.unit
        } else if share >= 0.0 {
            self.chin + (self.middle.y - self.chin) * share / MID
        } else {
            self.chin + share * self.unit
        }
    }

    /// How far a place stands off the nearest skin, or the cloth over it, and
    /// along which way; nothing where neither is near.
    pub fn off_skin(&self, at: Vec3) -> Option<(f32, Vec3)> {
        let (mut sum, mut off, mut way) = (0.0f32, 0.0f32, Vec3::ZERO);
        let soft = (0.045 * self.unit).powi(2);
        for reach in 1..=3 {
            self.field.near(at, reach, |point| {
                let away = at - self.body[point];
                let normal = self.shaped.normals[point];
                let near = away.length_squared() + soft;
                let weight = 1.0 / (near * near * near);
                sum += weight;
                off += weight * away.dot(normal);
                way += normal * weight;
            });
            if sum > 0.0 {
                return Some((off / sum, way.normalize_or(Vec3::Y)));
            }
        }
        None
    }

    /// What holds the skin nearest to a place.
    pub fn held(&self, at: Vec3, skin: &[VertexSkin]) -> Option<VertexSkin> {
        let mut best = (f32::MAX, 0);
        for reach in 1..=4 {
            self.field.near(at, reach, |point| {
                let away = (at - self.body[point]).length_squared();
                if away < best.0 {
                    best = (away, point);
                }
            });
            if best.0 < f32::MAX {
                return Some(skin[best.1]);
            }
        }
        None
    }
}
