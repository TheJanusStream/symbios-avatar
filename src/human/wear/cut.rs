//! A garment's left half on one person: hung, cut to length, and mirrored.

use std::collections::BTreeMap;

use glam::{Vec2, Vec3};

use super::{Garment, HELD, Place, Shaped, Template, free, image, mirrored, mixed, strongest};
use crate::human::HEAD;
use crate::human::hat::Block;
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// How thick a hem is that a cut makes, in metres.
const THICK: f32 = 0.0045;

/// How far apart two layers stay that fold together as the legs stride.
const FOLDS: f32 = 0.013;

/// How far a cut hem is turned up inside, in metres.
const TURNED: f32 = 0.018;

/// How far off the cloth it leans up there, which may curve toward it.
const LEANS: f32 = 0.004;

/// A point of the cloth on this person.
#[derive(Clone, Debug)]
pub(super) struct Point {
    pub at: Vec3,
    pub normal: Vec3,
    /// What of the skin holds it.
    pub hold: Vec<(u16, f32)>,
    pub skin: VertexSkin,
    /// How far down the limb its hem moves along; none elsewhere.
    pub along: Option<f32>,
    /// How far off the skin it hangs, in metres, and which way that is.
    gap: f32,
    out: Vec3,
    /// Whether it is to be left out wherever something is worn over it.
    pub lost: bool,
}

/// A drawn corner: which point, and where on the sheet for either side.
#[derive(Clone, Copy, Debug)]
struct Corner {
    point: u32,
    on: [Vec2; 2],
    normal: Vec3,
}

/// The left half, ready to be drawn twice.
#[derive(Default)]
pub(super) struct Half {
    pub points: Vec<Point>,
    corners: Vec<Corner>,
    triangles: Vec<[u32; 3]>,
    /// The first so many triangles are drawn on the right as well.
    paired: usize,
    /// The hems a cut made: outer edge pairs of points and their sheet places.
    hems: Vec<[(u32, [Vec2; 2]); 2]>,
    /// The first so many points lie on the midline.
    middle: usize,
    /// Whether it hangs free of the legs, and so folds as they stride.
    free: bool,
    /// How large this person is against the body the garment was made on.
    scale: f32,
}

/// Cloth that other cloth must stay behind.
struct Wall {
    /// Its triangles as a corner, two sides and the ball round them.
    faces: Vec<([Vec3; 3], Vec3, f32)>,
    /// The points of each.
    points: Vec<[usize; 3]>,
    /// How thick it is, met from outside.
    thick: f32,
    /// How far behind it the other stays.
    apart: f32,
}

impl Wall {
    /// The triangles of a garment whose points are asked for.
    fn of(half: &Half, thick: f32, apart: f32, with: &dyn Fn([usize; 3]) -> bool) -> Self {
        let points: Vec<[usize; 3]> = half
            .triangles
            .iter()
            .map(|t| t.map(|k| half.corners[k as usize].point as usize))
            .filter(|&own| with(own))
            .collect();
        let faces = points
            .iter()
            .map(|own| {
                let [a, b, c] = own.map(|k| half.points[k].at);
                let middle = (a + b + c) / 3.0;
                let reach = [a, b, c]
                    .iter()
                    .fold(0.0f32, |far, p| far.max(p.distance_squared(middle)));
                ([a, b - a, c - a], middle, reach)
            })
            .collect();
        Self {
            faces,
            points,
            thick,
            apart,
        }
    }

    /// How far off the skin a place may hang that lies `own` off it now, on
    /// a line `out` of the body, and where on the wall that line ends. `None`
    /// where nothing is met.
    fn gap(&self, at: Vec3, own: f32, out: Vec3) -> Option<(f32, [usize; 3], [f32; 3])> {
        self.gap_to(at, own, out, 0.03)
    }

    /// The same, looking so far outside the place for the wall.
    fn gap_to(
        &self,
        at: Vec3,
        own: f32,
        out: Vec3,
        beyond: f32,
    ) -> Option<(f32, [usize; 3], [f32; 3])> {
        // From just inside the skin, through the cloth and a little on.
        let mut from = at - out * (own + 0.01);
        // A ray along the midline would slip between the two halves.
        from.x = from.x.max(0.0004);
        let run = own + 0.01 + self.thick + self.apart + beyond;
        let mut met: Option<(f32, [usize; 3], [f32; 3])> = None;
        for (([a, ab, ac], middle, reach), points) in self.faces.iter().zip(&self.points) {
            let along = (*middle - from).dot(out);
            if (*middle - from).length_squared() - along * along > *reach {
                continue;
            }
            let p = out.cross(*ac);
            let det = ab.dot(p);
            if det.abs() < 1e-12 {
                continue;
            }
            let s = from - *a;
            let u = s.dot(p) / det;
            let q = s.cross(*ab);
            let v = out.dot(q) / det;
            let far = ac.dot(q) / det;
            if u < -0.02 || v < -0.02 || u + v > 1.02 || !(0.0..run).contains(&far) {
                continue;
            }
            let gap = far - if det < 0.0 { self.thick } else { 0.0 } - 0.01 - self.apart;
            if met.as_ref().is_none_or(|(least, ..)| gap < *least) {
                met = Some((gap, *points, [1.0 - u - v, u, v]));
            }
        }
        met
    }
}

/// How large a person is against the body a garment was sculpted on: their
/// feet for shoes, else their height.
fn scale(garment: &Garment, shaped: &Shaped) -> f32 {
    let measure = if garment.foot {
        shaped.joints[31].distance(shaped.joints[20])
    } else {
        let (low, high) = shaped
            .points
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), p| {
                (low.min(p.y), high.max(p.y))
            });
        high - low
    };
    measure / garment.measure
}

/// Where the points of a garment hang on a person. A hat is as large as its
/// `fit` says; everything else is fitted later.
pub(super) fn hang(garment: &Garment, shaped: &Shaped, fit: f32) -> Vec<Vec3> {
    if garment.hat {
        let block = Block::of(shaped).expect("a person has a head");
        let own = garment.points.iter().enumerate();
        return own
            .map(|(at, point)| {
                let p = block.place(point.offset, fit);
                if at < garment.middle {
                    p.with_x(0.0)
                } else {
                    p
                }
            })
            .collect();
    }
    let scale = scale(garment, shaped);
    garment
        .points
        .iter()
        .enumerate()
        .map(|(at, point)| {
            let mut p = point.offset * scale;
            for k in 0..HELD {
                p += shaped.points[usize::from(point.to[k])] * point.share[k];
            }
            if at < garment.middle {
                p.x = 0.0;
            }
            p
        })
        .collect()
}

impl Half {
    pub fn of(
        garment: &Garment,
        shaped: &Shaped,
        template: &Template,
        end: Option<f32>,
        fit: f32,
    ) -> Self {
        let size = scale(garment, shaped);
        let cloak = garment.name == "cloak";
        let lies = matches!(garment.name, "waistcoat" | "breastplate" | "plate");
        let block = garment.hat.then(|| Block::of(shaped)).flatten();
        let points: Vec<Point> = hang(garment, shaped, fit)
            .into_iter()
            .zip(&garment.points)
            .map(|(at, point)| {
                let hold: Vec<(u16, f32)> = point.to.into_iter().zip(point.share).collect();
                let mut skin = mixed(&hold, &template.skin);
                if garment.free && (cloak || point.along.is_some() || free::is_low(&skin)) {
                    skin = free::held(skin, at, cloak, free::FOLD, shaped);
                }
                if garment.name == "tutu" {
                    skin = free::firm(skin);
                }
                if at.x == 0.0 {
                    skin = even(skin);
                }
                if garment.hat {
                    // No part of it goes anywhere but where the head goes.
                    skin = [Influence::default(); MAX_INFLUENCES];
                    skin[0] = Influence {
                        joint: HEAD as u16,
                        weight: 1.0,
                    };
                }
                let mut out: Vec3 = hold
                    .iter()
                    .map(|&(to, share)| shaped.normals[usize::from(to)] * share)
                    .sum();
                if at.x == 0.0 {
                    out.x = 0.0;
                }
                if garment.free {
                    // A skirt stands off the leg to the side, whatever way
                    // the skin that holds it looks.
                    out.y *= 1.0 - (point.along.unwrap_or(0.0) / 0.15).clamp(0.0, 1.0);
                }
                if let Some(block) = &block {
                    out = at - block.middle;
                }
                let out = out.normalize_or_zero();
                let mut gap = point.gap * size;
                let mut at = at;
                if lies {
                    // Their narrow straps were sculpted standing off the
                    // shoulder; they lie on the shirt there.
                    let up = ((out.y - 0.30) / 0.35).clamp(0.0, 1.0);
                    let down = gap * 0.38 * up;
                    at -= out * down;
                    gap -= down;
                }
                Point {
                    at,
                    out,
                    normal: Vec3::ZERO,
                    skin,
                    hold,
                    along: point.along,
                    gap,
                    lost: false,
                }
            })
            .collect();
        let mut half = Self {
            points,
            corners: garment
                .corners
                .iter()
                .map(|&(point, on)| Corner {
                    point: u32::from(point),
                    on,
                    normal: Vec3::Y,
                })
                .collect(),
            triangles: garment.triangles.iter().map(|t| t.map(u32::from)).collect(),
            paired: garment.paired,
            hems: Vec::new(),
            middle: garment.middle,
            scale: size,
            free: garment.free,
        };
        if fit != 0.0 && !garment.foot && !garment.hat {
            half.fitted(fit, shaped);
        }
        half.shade();
        half.tuck();
        if matches!(
            super::kind::of(garment.name).goes,
            super::Goes::Skirt | super::Goes::Alone
        ) || matches!(
            garment.name,
            "robe" | "coat" | "overcoat" | "trench" | "cardigan" | "labcoat"
        ) {
            half.unline(None);
            // The net of a tutu stands by itself and needs no bends to swing on.
            if garment.name != "tutu" {
                half.supple(shaped);
            }
        } else if cloak {
            // Its lining is seen, but for the part that lies on the back.
            half.unline(Some(shaped.joints[free::LEGS[0][0]].y));
        }
        if let Some(end) = end {
            half.shorten(end);
        }
        half
    }

    /// Cuts away what runs past `end`, and remembers the edge for its hem.
    fn shorten(&mut self, end: f32) {
        let past = |half: &Self, corner: u32| -> f32 {
            half.points[half.corners[corner as usize].point as usize]
                .along
                .map_or(-1.0, |along| along - end)
        };
        let mut new_points: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let mut new_corners: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let mut kept = Vec::with_capacity(self.triangles.len());
        let mut paired = 0;
        for (at, triangle) in std::mem::take(&mut self.triangles).into_iter().enumerate() {
            let far = triangle.map(|k| past(self, k));
            let before = kept.len();
            if far.iter().all(|&f| f <= 0.0) {
                kept.push(triangle);
            } else if far.iter().any(|&f| f < 0.0) {
                let mut ring: Vec<u32> = Vec::with_capacity(4);
                let mut edge: Vec<u32> = Vec::with_capacity(2);
                for i in 0..3 {
                    let (a, b) = (triangle[i], triangle[(i + 1) % 3]);
                    let (fa, fb) = (far[i], far[(i + 1) % 3]);
                    if fa <= 0.0 {
                        ring.push(a);
                    }
                    if (fa <= 0.0) != (fb <= 0.0) {
                        let key = (a.min(b), a.max(b));
                        let new = *new_corners.entry(key).or_insert_with(|| {
                            let (fa, fb) = (past(self, key.0), past(self, key.1));
                            let t = (fa / (fa - fb)).clamp(0.0, 1.0);
                            let (ca, cb) =
                                (self.corners[key.0 as usize], self.corners[key.1 as usize]);
                            let (pa, pb) = (ca.point, cb.point);
                            let point =
                                *new_points
                                    .entry((pa.min(pb), pa.max(pb)))
                                    .or_insert_with(|| {
                                        self.points.push(between(
                                            &self.points[pa as usize],
                                            &self.points[pb as usize],
                                            t,
                                        ));
                                        self.points.len() as u32 - 1
                                    });
                            self.corners.push(Corner {
                                point,
                                on: [ca.on[0].lerp(cb.on[0], t), ca.on[1].lerp(cb.on[1], t)],
                                normal: ca.normal.lerp(cb.normal, t).normalize_or(Vec3::Y),
                            });
                            self.corners.len() as u32 - 1
                        });
                        ring.push(new);
                        edge.push(new);
                    }
                }
                for i in 1..ring.len().saturating_sub(1) {
                    kept.push([ring[0], ring[i], ring[i + 1]]);
                }
                if let [from, to] = edge[..] {
                    // As the triangle runs: out of the cloth at the first
                    // new corner, back into it at the second.
                    let out =
                        ring.iter().position(|&k| k == from) < ring.iter().position(|&k| k == to);
                    let pair = if out
                        && ring.iter().position(|&k| k == to)
                            == ring.iter().position(|&k| k == from).map(|p| p + 1)
                    {
                        [from, to]
                    } else {
                        [to, from]
                    };
                    self.hems.push(pair.map(|k| {
                        let corner = self.corners[k as usize];
                        (corner.point, corner.on)
                    }));
                }
            }
            if at < self.paired {
                paired += kept.len() - before;
            }
        }
        self.triangles = kept;
        self.paired = paired;
    }

    /// Presses the cloth to the skin where `over`, worn over it, leaves less
    /// room than it takes, and lets it go `along` with that if asked. It stays
    /// at least `least` metres off the skin.
    pub fn press(&mut self, over: &Half, gone: &[bool], along: bool, least: f32) {
        /// How far one cloth stays inside another: the light mesh of either
        /// strays from its sculpt by about as much.
        const APART: f32 = 0.005;
        /// How thick the outer cloth is, met from outside.
        const THICK: f32 = 0.007;
        /// The least of a point whose triangle would come through, under an
        /// outer layer that hides the skin there.
        const SUNK: f32 = -0.006;
        /// How far below the outer layer cloth still moves with it.
        const NEAR: f32 = 0.03;
        /// How fast cloth comes out again past the outer hem, by its length.
        const EASE: f32 = 0.35;
        let apart = if over.free { FOLDS } else { APART };
        let wall = Wall::of(over, THICK, apart, &|_| true);
        let sides = self.sides(&|own| !own.iter().all(|&k| gone[k]));
        let mut drawn = vec![false; self.points.len()];
        sides.iter().flatten().for_each(|&k| drawn[k] = true);
        // Where the outer layer ends, the cloth comes out from under it bit
        // by bit.
        let long: Vec<f32> = sides
            .iter()
            .map(|&[a, b]| self.points[a].at.distance(self.points[b].at) * EASE)
            .collect();
        let press = |points: &mut [Point], mut deep: Vec<f32>, least: &dyn Fn(usize) -> f32| {
            for _ in 0..5 {
                for (&[a, b], long) in sides.iter().zip(&long) {
                    let (one, two) = (deep[a], deep[b]);
                    deep[a] = one.max(two - long);
                    deep[b] = two.max(one - long);
                }
            }
            for (k, (point, deep)) in points.iter_mut().zip(deep).enumerate() {
                let deep = deep.min(point.gap - least(k));
                if deep > 0.0 {
                    point.at -= point.out * deep;
                    point.gap -= deep;
                }
            }
        };
        let mut deep = vec![0.0f32; self.points.len()];
        for k in (0..self.points.len()).filter(|&k| drawn[k]) {
            let point = &self.points[k];
            let Some((gap, own, shares)) = wall.gap(point.at, point.gap, point.out) else {
                continue;
            };
            deep[k] = (point.gap - gap).max(0.0);
            if !along {
                continue;
            }
            // Close under it, the cloth goes where the outer layer goes.
            let skin = own.map(|k| over.points[k].skin);
            let close = 1.0 - ((gap - point.gap) / NEAR).clamp(0.0, 1.0);
            let mixed = blended(&[
                (point.skin, 1.0 - close),
                (skin[0], close * shares[0]),
                (skin[1], close * shares[1]),
                (skin[2], close * shares[2]),
            ]);
            self.points[k].skin = if point.at.x == 0.0 {
                even(mixed)
            } else {
                mixed
            };
        }
        press(&mut self.points, deep, &|_| least);
        // Points that lie inside can still span a hollow: so do the middles
        // of their sides.
        let mut deep = vec![0.0f32; self.points.len()];
        for &[a, b] in &sides {
            let (one, two) = (&self.points[a], &self.points[b]);
            let out = (one.out + two.out).normalize_or_zero();
            let own = (one.gap + two.gap) * 0.5;
            let Some((gap, ..)) = wall.gap((one.at + two.at) * 0.5, own, out) else {
                continue;
            };
            let more = own - gap;
            deep[a] = deep[a].max(more);
            deep[b] = deep[b].max(more);
        }
        // Beside an opening the skin is seen, so nothing sinks into it there.
        let mut buried = gone.to_vec();
        for &[a, b] in &sides {
            buried[a] &= gone[b];
            buried[b] &= gone[a];
        }
        press(&mut self.points, deep, &|k| {
            if buried[k] { SUNK } else { least }
        });
        self.tuck();
    }

    /// Lifts the cloth off what would show through it: places on the skin
    /// that is drawn or on a skirt below, and which way is out there. Between
    /// the points that hold the cloth a heavy body swells more than the cloth
    /// knows. It lies `off` them then; cloth further than `deep` under them is
    /// not meant to lie there.
    pub fn clear(&mut self, under: &[(Vec3, Vec3)], deep: f32, off: f32) {
        /// How high the rows are that the cloth is sorted into.
        const ROW: f32 = 0.03;
        let row = |y: f32| ((y / ROW).floor() as i32 + 8).clamp(0, 255) as usize;
        /// How fast the cloth comes down again beside it, by its length.
        const EASE: f32 = 0.25;
        let sides = self.sides(&|_| true);
        for _ in 0..2 {
            let wall = Wall::of(self, 0.0, 0.0, &|_| true);
            let mut rows: Vec<Vec<usize>> = vec![Vec::new(); 256];
            for (at, (_, middle, reach)) in wall.faces.iter().enumerate() {
                let reach = reach.sqrt() + deep;
                (row(middle.y - reach)..=row(middle.y + reach)).for_each(|r| rows[r].push(at));
            }
            let mut lift = vec![0.0f32; self.points.len()];
            for &(at, out) in under {
                let from = at - out * deep;
                for &k in &rows[row(at.y)] {
                    let ([a, ab, ac], middle, reach) = &wall.faces[k];
                    let along = (*middle - from).dot(out);
                    if (*middle - from).length_squared() - along * along > *reach {
                        continue;
                    }
                    let p = out.cross(*ac);
                    let det = ab.dot(p);
                    // The inside of the cloth may sink: the outside is over it.
                    if det > -1e-12 {
                        continue;
                    }
                    let s = from - *a;
                    let u = s.dot(p) / det;
                    let q = s.cross(*ab);
                    let v = out.dot(q) / det;
                    let far = ac.dot(q) / det;
                    if u < 0.0 || v < 0.0 || u + v > 1.0 || !(0.0..deep + off).contains(&far) {
                        continue;
                    }
                    let more = deep + off - far;
                    for (point, share) in wall.points[k].into_iter().zip([1.0 - u - v, u, v]) {
                        // Whoever is near takes it, or a far corner would fly.
                        lift[point] = lift[point].max(more * (share * 3.0).min(1.0));
                    }
                }
            }
            // The cloth beside goes with it, bit by bit.
            for _ in 0..3 {
                for &[a, b] in &sides {
                    let less = self.points[a].at.distance(self.points[b].at) * EASE;
                    let (one, two) = (lift[a], lift[b]);
                    lift[a] = one.max(two - less);
                    lift[b] = two.max(one - less);
                }
            }
            for (at, (point, lift)) in self.points.iter_mut().zip(lift).enumerate() {
                point.at += point.out * lift;
                point.gap += lift;
                if at < self.middle {
                    point.at.x = 0.0;
                }
            }
        }
        self.shade();
    }

    /// Hangs on the panels of a skirt whatever here is held by the hips or the
    /// legs.
    pub fn hang_free(&mut self, shaped: &Shaped) {
        for point in &mut self.points {
            if free::is_low(&point.skin) {
                point.skin = free::held(point.skin, point.at, false, 0.0, shaped);
            }
        }
    }

    /// Splits the long sides of a skirt that run down over the hips, where it
    /// starts to swing: a straight line there comes through a shirt over it.
    fn supple(&mut self, shaped: &Shaped) {
        /// How far down one side may run there, in metres.
        const LONG: f32 = 0.07;
        /// How far that reaches, from the hips.
        const BENDS: [f32; 2] = [-0.16, 0.10];
        let hip = shaped.joints[free::LEGS[0][0]].y;
        let point = |half: &Self, corner: u32| half.corners[corner as usize].point;
        let mut new_points: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let mut new_corners: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let mut kept = Vec::with_capacity(self.triangles.len());
        let mut paired = 0;
        for (at, own) in std::mem::take(&mut self.triangles).into_iter().enumerate() {
            let before = kept.len();
            let halves: [Option<u32>; 3] = std::array::from_fn(|i| {
                let (a, b) = (own[i], own[(i + 1) % 3]);
                let (a, b) = (a.min(b), a.max(b));
                let (pa, pb) = (point(self, a), point(self, b));
                let [ya, yb] = [pa, pb].map(|k| self.points[k as usize].at.y - hip);
                if (ya - yb).abs() < LONG || ya.max(yb) < BENDS[0] || ya.min(yb) > BENDS[1] {
                    return None;
                }
                Some(*new_corners.entry((a, b)).or_insert_with(|| {
                    let point = *new_points
                        .entry((pa.min(pb), pa.max(pb)))
                        .or_insert_with(|| {
                            let ends = [pa, pb].map(|k| &self.points[k as usize]);
                            let mut new = between(ends[0], ends[1], 0.5);
                            // As far down as it is: a shorter cut would leave
                            // its triangles hanging below the hem as shards.
                            let along = ends[0].along.zip(ends[1].along);
                            new.along = along.map(|(a, b)| (a + b) * 0.5);
                            new.skin = free::held(new.skin, new.at, false, free::FOLD, shaped);
                            self.points.push(new);
                            self.points.len() as u32 - 1
                        });
                    let [ca, cb] = [a, b].map(|k| self.corners[k as usize]);
                    self.corners.push(Corner {
                        point,
                        on: [ca.on[0].lerp(cb.on[0], 0.5), ca.on[1].lerp(cb.on[1], 0.5)],
                        normal: ca.normal.lerp(cb.normal, 0.5).normalize_or(Vec3::Y),
                    });
                    self.corners.len() as u32 - 1
                }))
            });
            // Round the triangle, starting where a side was split.
            let start = (0..3)
                .find(|&i| halves[i].is_some() && halves[(i + 2) % 3].is_none())
                .unwrap_or(0);
            let [a, b, c] = std::array::from_fn(|i| own[(start + i) % 3]);
            match std::array::from_fn(|i| halves[(start + i) % 3]) {
                [Some(x), Some(y), Some(z)] => {
                    kept.extend([[a, x, z], [x, b, y], [z, y, c], [x, y, z]]);
                }
                [Some(x), Some(y), None] => kept.extend([[a, x, c], [x, y, c], [x, b, y]]),
                [Some(x), ..] => kept.extend([[a, x, c], [x, b, c]]),
                _ => kept.push(own),
            }
            if at < self.paired {
                paired += kept.len() - before;
            }
        }
        self.triangles = kept;
        self.paired = paired;
    }

    /// Leaves out the inside of a skirt above its hem. The cloth is drawn from
    /// both sides anyway, and in a stride the inside would come through it. Of
    /// a cloak only what lies on the back `above` that height.
    fn unline(&mut self, above: Option<f32>) {
        /// How far up the inside of the hem stays, as shares of the leg.
        const HEM: f32 = 0.035;
        /// How far outside it the outside of the cloth lies at most.
        const NEAR: f32 = 0.050;
        let faces = |half: &Self, own: [usize; 3]| -> f32 {
            let [a, b, c] = own.map(|k| &half.points[k]);
            let normal = (b.at - a.at).cross(c.at - a.at).normalize_or_zero();
            normal.dot((a.out + b.out + c.out).normalize_or_zero())
        };
        let wall = Wall::of(self, 0.0, 0.0, &|own| faces(self, own) > 0.2);
        let end = self
            .points
            .iter()
            .filter_map(|point| point.along)
            .fold(0.0f32, f32::max);
        // Where the outside turns into the inside: `1` a point of the one, `2`
        // of the other.
        let mut turns = vec![0u8; self.points.len()];
        for own in &self.triangles {
            let own = own.map(|k| self.corners[k as usize].point as usize);
            let side = 1 + u8::from(faces(self, own) < 0.0);
            own.iter().for_each(|&k| turns[k] |= side);
        }
        let inside = |triangle: &[u32; 3]| {
            let own = triangle.map(|k| self.corners[k as usize].point as usize);
            let [a, b, c] = own.map(|k| &self.points[k]);
            let out = (a.out + b.out + c.out).normalize_or_zero();
            faces(self, own) < -0.2
                && match above {
                    Some(high) => own
                        .iter()
                        .all(|&k| self.points[k].at.y > high && turns[k] != 3 && out.z < 0.0),
                    // Nor the edge of an opening down the front.
                    None => {
                        own.iter()
                            .any(|&k| self.points[k].along.is_some_and(|along| along < end - HEM))
                            && !own
                                .iter()
                                .any(|&k| turns[k] == 3 && self.points[k].out.z > 0.3)
                    }
                }
                && wall
                    .gap_to((a.at + b.at + c.at) / 3.0, 0.0, out, NEAR)
                    .is_some_and(|(gap, ..)| gap > -0.002)
        };
        let keep: Vec<bool> = self.triangles.iter().map(|t| !inside(t)).collect();
        self.paired = keep[..self.paired].iter().filter(|&&keep| keep).count();
        let mut keep = keep.into_iter();
        self.triangles.retain(|_| keep.next().unwrap_or(true));
    }

    /// The sides of the triangles asked for, each once.
    fn sides(&self, with: &dyn Fn([usize; 3]) -> bool) -> Vec<[usize; 2]> {
        let mut sides: Vec<[usize; 2]> = self
            .triangles
            .iter()
            .map(|t| t.map(|k| self.corners[k as usize].point as usize))
            .filter(|&own| with(own))
            .flat_map(|[a, b, c]| [[a, b], [b, c], [c, a]].map(|[a, b]| [a.min(b), a.max(b)]))
            .collect();
        sides.sort_unstable();
        sides.dedup();
        sides
    }

    /// Takes the cloth in toward the skin (`fit` below 0) or lets it out.
    ///
    /// It goes the way it already hangs off the skin, so that what was sewn
    /// close - a collar, a waistband - stays close, and what is loose gets
    /// looser, folds and all.
    fn fitted(&mut self, fit: f32, shaped: &Shaped) {
        /// How far off the skin the tightest cloth still lies, in metres.
        const LEAST: f32 = 0.0045;
        /// How much of the rest is taken in at the tight end.
        const IN: f32 = 0.88;
        /// How far the cloth is let out at the wide end, in metres, and by
        /// how much of what it hung off the skin.
        const OUT: f32 = 0.034;
        const MORE: f32 = 1.1;
        /// From where to where below the neck it is let out, and below the
        /// upper edge of what begins at the waist.
        const NECK: [f32; 2] = [0.06, 0.24];
        const BAND: [f32; 2] = [0.035, 0.16];
        /// How often the ways of neighbours are evened out.
        const EVEN: usize = 6;
        let ease = |[from, to]: [f32; 2], at: f32| {
            let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let size = self.scale;
        let shoulder = shaped.joints[free::SHOULDER];
        let neck = Vec3::new(0.0, shoulder.y + 0.05 * size, shoulder.z);
        let high = self
            .points
            .iter()
            .fold(f32::MIN, |high, p| high.max(p.at.y));
        let below_waist = high < neck.y - 0.20 * size;
        let mut moves: Vec<Vec3> = self
            .points
            .iter()
            .map(|point| {
                let more = if fit < 0.0 {
                    // A skirt still has to let the legs stride, and a trouser
                    // leg to go over the shoe.
                    let kept = point.along.map_or(0.0, |along| {
                        if self.free {
                            0.75 * ease([-0.15, 0.10], along)
                        } else if below_waist {
                            0.60 * ease([0.76, 0.96], along)
                        } else {
                            0.0
                        }
                    });
                    fit * IN * (1.0 - kept) * (point.gap - LEAST * size).max(0.0)
                } else {
                    let off = if below_waist {
                        ease(BAND, (high - point.at.y) / size)
                    } else {
                        ease(NECK, point.at.distance(neck) / size)
                    };
                    // Cloth lies on what is under it and hangs from there.
                    let hangs = 1.0 - 0.8 * ease([0.15, 0.85], point.out.y);
                    fit * off * hangs * (OUT * size + MORE * point.gap.clamp(0.0, 0.026 * size))
                };
                point.out * more
            })
            .collect();
        let sides = self.sides(&|_| true);
        // What is let out hangs in one: each point goes as those round it do.
        if fit > 0.0 {
            for _ in 0..EVEN {
                let mut sums = vec![(Vec3::ZERO, 0.0f32); moves.len()];
                for &[a, b] in &sides {
                    for (one, two) in [(a, b), (b, a)] {
                        sums[one].0 += moves[two];
                        sums[one].1 += 1.0;
                    }
                }
                for (own, (sum, count)) in moves.iter_mut().zip(sums) {
                    if count > 0.0 {
                        *own = own.lerp(sum / count, 0.5);
                    }
                }
            }
        }
        // What is sewn on - a button, a buckle - goes with the cloth it is on.
        let cloth = self.largest(&sides);
        for at in (0..moves.len()).filter(|&at| !cloth[at]) {
            let own = &self.points[at];
            let near = (0..moves.len())
                .filter(|&k| cloth[k] && self.points[k].out.dot(own.out) > 0.5)
                .map(|k| (self.points[k].at.distance_squared(own.at), k))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, near)) = near {
                moves[at] = moves[near];
            }
        }
        for (at, (point, way)) in self.points.iter_mut().zip(moves).enumerate() {
            point.at += way;
            point.gap += way.dot(point.out);
            // The two halves meet in the middle.
            point.at.x = if at < self.middle {
                0.0
            } else {
                point.at.x.max(0.0005)
            };
        }
    }

    /// Which points belong to the largest piece that hangs together.
    fn largest(&self, sides: &[[usize; 2]]) -> Vec<bool> {
        let mut piece: Vec<usize> = (0..self.points.len()).collect();
        fn head(piece: &mut [usize], mut at: usize) -> usize {
            while piece[at] != at {
                piece[at] = piece[piece[at]];
                at = piece[at];
            }
            at
        }
        for &[a, b] in sides {
            let (a, b) = (head(&mut piece, a), head(&mut piece, b));
            piece[a.max(b)] = a.min(b);
        }
        let heads: Vec<usize> = (0..piece.len()).map(|at| head(&mut piece, at)).collect();
        let mut count = vec![0usize; heads.len()];
        heads.iter().for_each(|&at| count[at] += 1);
        let most = (0..count.len()).max_by_key(|&at| (count[at], count.len() - at));
        heads.iter().map(|&at| Some(at) == most).collect()
    }

    /// Keeps the inside of the cloth, seen at hems and openings, behind its
    /// outside, and lets it move as that does.
    fn tuck(&mut self) {
        /// How far behind it stays.
        const BEHIND: f32 = 0.004;
        /// The inside of cloth lies this far behind its outside at most:
        /// what is further off is another part of the garment.
        const THICKEST: f32 = 0.02;
        let inside: Vec<bool> = self
            .points
            .iter()
            .map(|point| point.normal.dot(point.out) < -0.2)
            .collect();
        let front = Wall::of(self, 0.0, BEHIND, &|own| !own.iter().any(|&k| inside[k]));
        let sides = self.sides(&|own| own.iter().any(|&k| inside[k]));
        // More where it folds, but for the points along the edge itself.
        let mut more = vec![if self.free { FOLDS - BEHIND } else { 0.0 }; self.points.len()];
        for &[a, b] in &sides {
            if !(inside[a] && inside[b]) {
                (more[a], more[b]) = (0.0, 0.0);
            }
        }
        let mut deep = vec![0.0f32; self.points.len()];
        let mut skins = Vec::new();
        for k in (0..self.points.len()).filter(|&k| inside[k]) {
            let point = &self.points[k];
            let Some((gap, own, shares)) = front.gap(point.at, point.gap, point.out) else {
                continue;
            };
            if (gap - point.gap).abs() < THICKEST {
                deep[k] = deep[k].max(point.gap - gap + more[k]);
                let skin = own.map(|k| self.points[k].skin);
                let mixed = blended(&[
                    (skin[0], shares[0]),
                    (skin[1], shares[1]),
                    (skin[2], shares[2]),
                ]);
                skins.push((
                    k,
                    if point.at.x == 0.0 {
                        even(mixed)
                    } else {
                        mixed
                    },
                ));
            }
        }
        skins
            .into_iter()
            .for_each(|(k, skin)| self.points[k].skin = skin);
        for [a, b] in sides {
            let (p, q) = (&self.points[a], &self.points[b]);
            let own = (p.gap + q.gap) * 0.5;
            let out = (p.out + q.out).normalize_or_zero();
            let Some((gap, ..)) = front.gap((p.at + q.at) * 0.5, own, out) else {
                continue;
            };
            for k in [a, b]
                .into_iter()
                .filter(|&k| inside[k] && own - gap < THICKEST)
            {
                deep[k] = deep[k].max(own - gap + more[a].min(more[b]));
            }
        }
        for (point, deep) in self
            .points
            .iter_mut()
            .zip(deep)
            .filter(|(_, deep)| *deep > 0.0)
        {
            point.at -= point.out * deep;
            point.gap -= deep;
        }
    }

    /// Shades the cloth as it hangs now: as one surface but for its edges,
    /// where the sheet's pieces meet.
    pub fn shade(&mut self) {
        /// As the tool that baked the sheets has it, in `charts.rs`.
        const EDGE: f32 = 0.17;
        self.points
            .iter_mut()
            .for_each(|point| point.normal = Vec3::ZERO);
        let mut sums = vec![Vec3::ZERO; self.corners.len()];
        for triangle in &self.triangles {
            let own = triangle.map(|k| self.corners[k as usize].point as usize);
            let [a, b, c] = own.map(|k| self.points[k].at);
            let facing = (b - a).cross(c - a);
            for (k, corner) in own.into_iter().zip(triangle) {
                self.points[k].normal += facing;
                sums[*corner as usize] += facing;
            }
        }
        let mut at: Vec<[u32; 2]> = self
            .corners
            .iter()
            .zip(0..)
            .map(|(own, k)| [own.point, k])
            .collect();
        at.sort_unstable();
        for same in at.chunk_by(|a, b| a[0] == b[0]) {
            for &[point, k] in same {
                let way = sums[k as usize].normalize_or_zero();
                let mut all: Vec3 = same
                    .iter()
                    .map(|&[_, other]| sums[other as usize])
                    .filter(|sum| sum.normalize_or_zero().dot(way) > EDGE)
                    .sum();
                if (point as usize) < self.middle {
                    all.x = 0.0;
                }
                self.corners[k as usize].normal = all.normalize_or(Vec3::Y);
            }
        }
        for (at, point) in self.points.iter_mut().enumerate() {
            if at < self.middle {
                point.normal.x = 0.0;
            }
            point.normal = point.normal.normalize_or(Vec3::Y);
        }
    }

    /// Places all over the outside of the cloth, and which way is out there.
    pub fn outside(&self) -> Vec<(Vec3, Vec3)> {
        /// Into how many steps the sides of a triangle are cut.
        const STEPS: usize = 4;
        let mut out = Vec::new();
        for t in &self.triangles {
            let [a, b, c] = t.map(|k| {
                let point = &self.points[self.corners[k as usize].point as usize];
                (point.at, point.normal, point.out)
            });
            if [a, b, c]
                .iter()
                .any(|(_, normal, out)| normal.dot(*out) < 0.2)
            {
                continue;
            }
            for x in 0..=STEPS {
                for y in 0..=STEPS - x {
                    let [x, y] = [x, y].map(|k| k as f32 / STEPS as f32);
                    let mix = |p: Vec3, q: Vec3, r: Vec3| p * x + q * y + r * (1.0 - x - y);
                    out.push((mix(a.0, b.0, c.0), mix(a.2, b.2, c.2).normalize_or_zero()));
                }
            }
        }
        out
    }

    /// The points something is drawn at.
    pub fn drawn(&self) -> impl Iterator<Item = &Point> {
        self.triangles
            .iter()
            .flatten()
            .map(|&k| &self.points[self.corners[k as usize].point as usize])
    }

    /// Keeps everything this far above the floor, which is at nought, in metres
    /// of the wearer's own size.
    pub fn stay_above(&mut self, floor: f32) {
        let least = floor * self.scale;
        for point in &mut self.points {
            point.at.y = point.at.y.max(least);
        }
    }

    /// Drops the triangles whose every point is hidden under one of `over`.
    pub fn drop_hidden(&mut self, gone: &[bool], over: &[&Half]) {
        /// A longer triangle may reach across an opening of what hides its
        /// points, or out past its hem, so it is looked at all over; a skirt's
        /// points hang so far from the skin that all of its are.
        const LONG: f32 = 0.035;
        /// How far off the outer layer may hang there.
        const LOOSE: f32 = 0.12;
        let walls: Vec<Wall> = over
            .iter()
            .map(|over| Wall::of(over, 0.0, 0.0, &|_| true))
            .collect();
        let hidden = |triangle: &[u32; 3]| {
            let own = triangle.map(|k| &self.points[self.corners[k as usize].point as usize]);
            if own.iter().all(|point| point.lost) {
                return true;
            }
            let covered = |parts: [f32; 3]| {
                let mix = |of: &dyn Fn(&Point) -> Vec3| -> Vec3 {
                    own.iter().zip(parts).map(|(p, part)| of(p) * part).sum()
                };
                // From the skin on: where the outer layer lies further in than
                // this cloth, this is what gives way.
                let own = own.iter().zip(parts).map(|(p, part)| p.gap * part).sum();
                let (at, out) = (mix(&|p| p.at), mix(&|p| p.out).normalize_or_zero());
                walls
                    .iter()
                    .any(|wall| wall.gap_to(at, own, out, LOOSE).is_some())
            };
            let sides = [[0, 1], [1, 2], [2, 0]];
            covered([1.0 / 3.0; 3])
                && [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
                    .into_iter()
                    .all(covered)
                && sides.into_iter().all(|[a, b]| {
                    let mut parts = [0.0; 3];
                    (parts[a], parts[b]) = (0.5, 0.5);
                    own[a].at.distance(own[b].at) < LONG || covered(parts)
                })
        };
        let long = |triangle: &[u32; 3]| {
            let own = triangle.map(|k| self.points[self.corners[k as usize].point as usize].at);
            own[0]
                .distance(own[1])
                .max(own[1].distance(own[2]))
                .max(own[2].distance(own[0]))
                > LONG
        };
        let mut paired = 0;
        let mut kept = Vec::with_capacity(self.triangles.len());
        for (at, triangle) in self.triangles.iter().enumerate() {
            if triangle
                .iter()
                .all(|&k| gone[self.corners[k as usize].point as usize])
                && (!(self.free || long(triangle)) || hidden(triangle))
            {
                continue;
            }
            paired += usize::from(at < self.paired);
            kept.push(*triangle);
        }
        self.triangles = kept;
        self.paired = paired;
        self.hems
            .retain(|pair| !pair.iter().all(|(point, _)| gone[*point as usize]));
    }

    /// Both sides as a mesh, its sheet moved to its place in the atlas.
    pub fn whole(&self, place: Place) -> PolyMesh {
        let mut out = PolyMesh::default();
        let (mut uvs, mut normals, mut skin) = (Vec::new(), Vec::new(), Vec::new());
        for side in 0..2 {
            let triangles = if side == 0 {
                &self.triangles[..]
            } else {
                &self.triangles[..self.paired]
            };
            let mut to = vec![u32::MAX; self.corners.len()];
            for triangle in triangles {
                let mut face = triangle.map(|k| {
                    let slot = &mut to[k as usize];
                    if *slot == u32::MAX {
                        let corner = self.corners[k as usize];
                        let point = &self.points[corner.point as usize];
                        let turn = |v: Vec3| if side == 0 { v } else { image(v) };
                        *slot = out.push_vertex(turn(point.at));
                        uvs.push(place(corner.on[side]));
                        normals.push(turn(corner.normal));
                        skin.push(if side == 0 {
                            point.skin
                        } else {
                            mirrored(point.skin)
                        });
                    }
                    *slot
                });
                if side == 1 {
                    face.swap(1, 2);
                }
                out.push_face(face.to_vec());
            }
            self.turn_hems(side, place, &mut out, &mut uvs, &mut normals, &mut skin);
        }
        out.set_uvs(uvs);
        out.set_normals(normals);
        out.set_skin(skin);
        out
    }

    /// The hems a cut made: round the edge, and a little way up inside.
    fn turn_hems(
        &self,
        side: usize,
        place: Place,
        out: &mut PolyMesh,
        uvs: &mut Vec<Vec2>,
        normals: &mut Vec<Vec3>,
        skin: &mut Vec<VertexSkin>,
    ) {
        let way = |a: &Point, b: &Point| {
            (b.at - a.at)
                .cross((a.normal + b.normal).normalize_or(Vec3::Y))
                .normalize_or_zero()
        };
        // Which way is down at each point: the pieces of a hem that meet
        // there must agree, or their corners stand out.
        let mut downs: BTreeMap<u32, Vec3> = BTreeMap::new();
        for pair in &self.hems {
            let [a, b] = pair.map(|(point, _)| &self.points[point as usize]);
            for (point, _) in pair {
                *downs.entry(*point).or_default() += way(a, b);
            }
        }
        for pair in &self.hems {
            let [a, b] = pair.map(|(point, _)| &self.points[point as usize]);
            // The inside of the cloth ends behind the hem of its outside.
            if (a.normal + b.normal).dot(a.out + b.out) < 0.0 {
                continue;
            }
            let along = b.at - a.at;
            if along.length_squared() < 1e-10 {
                continue;
            }
            // Away from the cloth, in its own surface.
            let outward = (a.normal + b.normal).normalize_or(Vec3::Y);
            // The narrow edge of an open front has no hem of its own: turned
            // up from there, one would stick out past the corner.
            if outward.dot((a.out + b.out).normalize_or(outward)) < 0.55 {
                continue;
            }
            let own = way(a, b);
            let ring = |at: u32, point: &Point| {
                let mut down = downs[&at].normalize_or(own);
                // The midline's other half is not here to be asked.
                if point.at.x == 0.0 {
                    down.x = 0.0;
                    down = down.normalize_or(Vec3::NEG_Y);
                }
                let thick = THICK * self.scale;
                let inner = point.at - point.normal * thick;
                [
                    (point.at, down),
                    (inner, down),
                    (inner, -point.normal),
                    (
                        inner - (down * TURNED + point.normal * LEANS) * self.scale,
                        -point.normal,
                    ),
                ]
            };
            let first = out.positions.len() as u32;
            for (point, (at, on)) in [a, b].into_iter().zip(pair) {
                for (at, normal) in ring(*at, point) {
                    let turn = |v: Vec3| if side == 0 { v } else { image(v) };
                    out.push_vertex(turn(at));
                    uvs.push(place(on[side]));
                    normals.push(turn(normal));
                    skin.push(if side == 0 {
                        point.skin
                    } else {
                        mirrored(point.skin)
                    });
                }
            }
            for step in [0, 2] {
                let (p, q, r, s) = (
                    first + step,
                    first + step + 1,
                    first + 4 + step,
                    first + 5 + step,
                );
                let mut two = [[p, q, s], [p, s, r]];
                if side == 1 {
                    two.iter_mut().for_each(|t| t.swap(1, 2));
                }
                for t in two {
                    out.push_face(t.to_vec());
                }
            }
        }
    }
}

/// What a point on the midline hangs on: both sides alike, or the two halves
/// would part there as soon as the body turns.
fn even(skin: VertexSkin) -> VertexSkin {
    let mut all: Vec<Influence> = Vec::with_capacity(8);
    for own in skin.into_iter().chain(mirrored(skin)) {
        match all.iter_mut().find(|known| known.joint == own.joint) {
            Some(known) => known.weight += own.weight * 0.5,
            None => all.push(Influence {
                joint: own.joint,
                weight: own.weight * 0.5,
            }),
        }
    }
    // A joint and its twin stay or go together: with one of the two alone
    // the halves would part.
    let twin = |joint: u16| free::twin(usize::from(joint)) as u16;
    let mut pairs: Vec<(f32, u16)> = all
        .iter()
        .filter(|own| own.joint <= twin(own.joint))
        .map(|own| (own.weight, own.joint))
        .collect();
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut room = MAX_INFLUENCES;
    let mut kept = Vec::with_capacity(MAX_INFLUENCES);
    for (weight, joint) in pairs {
        let both = twin(joint);
        let takes = if both == joint { 1 } else { 2 };
        if takes > room {
            continue;
        }
        room -= takes;
        kept.push(Influence { joint, weight });
        if both != joint {
            kept.push(Influence {
                joint: both,
                weight,
            });
        }
    }
    strongest(kept)
}

/// Several points' joints, each by its share.
fn blended(all: &[(VertexSkin, f32)]) -> VertexSkin {
    let mut sum: Vec<Influence> = Vec::with_capacity(8);
    for &(skin, share) in all {
        for own in skin {
            match sum.iter_mut().find(|known| known.joint == own.joint) {
                Some(known) => known.weight += own.weight * share,
                None => sum.push(Influence {
                    joint: own.joint,
                    weight: own.weight * share,
                }),
            }
        }
    }
    strongest(sum)
}

/// A point part of the way from one to another.
fn between(a: &Point, b: &Point, t: f32) -> Point {
    let mut hold: Vec<(u16, f32)> = a
        .hold
        .iter()
        .map(|&(to, share)| (to, share * (1.0 - t)))
        .collect();
    hold.extend(b.hold.iter().map(|&(to, share)| (to, share * t)));
    let skin = blended(&[(a.skin, 1.0 - t), (b.skin, t)]);
    let at = a.at.lerp(b.at, t);
    Point {
        at,
        normal: a.normal.lerp(b.normal, t).normalize_or(Vec3::Y),
        hold,
        skin: if at.x == 0.0 { even(skin) } else { skin },
        along: None,
        gap: a.gap + (b.gap - a.gap) * t,
        out: a.out.lerp(b.out, t).normalize_or_zero(),
        lost: a.lost && b.lost,
    }
}
