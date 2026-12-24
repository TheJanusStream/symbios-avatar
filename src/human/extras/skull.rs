//! The head as something to wear things on: where a ray out of its middle
//! leaves it, and the smooth band a crown or a strap runs round it on.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use glam::{Quat, Vec3};

use super::Grown;
use super::seat::{Body, Seat};
use crate::det::{Rot, sin_cos};
use crate::human::template::Template;

/// The height of the eyes on the reference head.
pub(crate) const EYES: f32 = 0.3031;

/// The reference head's middle, seen from above.
pub(crate) const MIDDLE: f32 = 0.022;

/// The skin of the reference head without its ears, for rays.
struct Shell {
    /// The points of each triangle, and its corners in the reference frame.
    triangles: Vec<([usize; 3], [Vec3; 3])>,
    /// A ball round each of them, its middle and the square of its reach: most
    /// rays miss most of these, and that is quickly seen.
    balls: Vec<(Vec3, f32)>,
}

fn shell() -> &'static Shell {
    static SHELL: OnceLock<Shell> = OnceLock::new();
    SHELL.get_or_init(|| {
        let template = Template::get();
        let places = &template.places;
        let triangles = template
            .triangles
            .iter()
            .map(|triangle| triangle.map(|corner| template.corners[corner as usize].point as usize))
            .filter(|points| {
                points
                    .iter()
                    .all(|&at| places[at].head && !places[at].inside && places[at].ear < 0.5)
            })
            .map(|points| (points, points.map(|at| places[at].at)))
            .collect::<Vec<([usize; 3], [Vec3; 3])>>();
        let balls = triangles
            .iter()
            .map(|(_, corners)| {
                let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
                let far = corners
                    .iter()
                    .fold(0.0f32, |far, at| far.max(at.distance_squared(middle)));
                (middle, far * 1.05 + 1.0e-9)
            })
            .collect();
        Shell { triangles, balls }
    })
}

impl Body<'_> {
    /// Raises the skin round a spot toward `out` where a piece grows from it:
    /// by `high` beside it, dying away `wide` metres from it.
    pub fn swell(&self, grown: &mut Grown, at: Vec3, out: Vec3, wide: f32, high: f32) {
        for (point, place) in Template::get().places.iter().enumerate() {
            let near = self.shaped.points[point].distance(at) / wide;
            if near < 1.0 && place.head && !place.inside && place.ear < 0.5 {
                let share = 1.0 - near * near;
                grown.moved.push((point, out * high * share * share));
            }
        }
    }

    /// Where a ray from inside the reference head leaves it for good, on this
    /// person: ears are looked through, and a ray that finds no skin at all
    /// (out of an ear's own place) takes the nearest spot to where it leaves
    /// an ordinary head.
    #[must_use]
    pub fn on_ray(&self, from: Vec3, way: Vec3) -> Seat {
        let mut best: Option<(f32, [usize; 3], [f32; 3])> = None;
        let shell = shell();
        let long = way.length_squared().max(1.0e-12);
        for ((points, [a, b, c]), &(middle, reach)) in shell.triangles.iter().zip(&shell.balls) {
            let to = middle - from;
            let ahead = to.dot(way);
            if to.length_squared() - ahead * ahead / long > reach {
                continue;
            }
            let (ab, ac) = (*b - *a, *c - *a);
            let across = way.cross(ac);
            let det = ab.dot(across);
            // A skin facing the middle is a fold, not the outside.
            if det >= -1.0e-12 {
                continue;
            }
            let inverse = 1.0 / det;
            let off = from - *a;
            let u = off.dot(across) * inverse;
            if !(-1.0e-4..=1.0001).contains(&u) {
                continue;
            }
            let turned = off.cross(ab);
            let v = way.dot(turned) * inverse;
            if v < -1.0e-4 || u + v > 1.0001 {
                continue;
            }
            let far = ac.dot(turned) * inverse;
            if far > 0.0 && best.is_none_or(|(known, ..)| far > known) {
                best = Some((far, *points, [1.0 - u - v, u, v]));
            }
        }
        match best {
            Some((_, points, shares)) => self.blended(points, shares),
            None => self.on_head(from + way * 0.074),
        }
    }

    /// The smooth band round the head at the reference height `front` over the
    /// brow and `back` behind, `clear` metres off the skin all round.
    #[must_use]
    pub fn band(&self, front: f32, back: f32, clear: f32) -> Band {
        const AROUND: usize = 28;
        let low = Vec3::new(0.0, back, -0.065);
        let high = Vec3::new(0.0, front, 0.115);
        let ahead = (high - low).normalize_or(Vec3::Z);
        let from = low + ahead * ((MIDDLE - low.z) / ahead.z);
        let spots: Vec<Vec3> = (0..AROUND)
            .map(|step| {
                let (sin, cos) = sin_cos(TAU * step as f32 / AROUND as f32);
                self.on_ray(from, Vec3::X * sin + ahead * cos).at
            })
            .collect();
        let middle = spots.iter().sum::<Vec3>() / AROUND as f32;
        let middle = Vec3::new(0.0, middle.y, middle.z);
        let ahead = (spots[0] - spots[AROUND / 2]).normalize_or(Vec3::Z);
        let up = ahead.cross(Vec3::X).normalize_or(Vec3::Y);
        // A few waves round the head are its shape; the rest is the mesh's.
        const WAVES: usize = 4;
        let mut waves = [0.0; WAVES];
        let mut reach = [0.0; AROUND];
        for (step, spot) in spots.iter().enumerate() {
            let off = *spot - middle;
            let flat = off - up * off.dot(up);
            reach[step] = flat.length();
        }
        for (wave, amount) in waves.iter_mut().enumerate() {
            let sum: f32 = (0..AROUND)
                .map(|step| reach[step] * sin_cos(TAU * (step * wave) as f32 / AROUND as f32).1)
                .sum();
            *amount = sum * if wave == 0 { 1.0 } else { 2.0 } / AROUND as f32;
        }
        let mut band = Band {
            middle,
            up,
            ahead,
            waves,
        };
        // Outside of every spot it was measured on.
        let short = (0..AROUND)
            .map(|step| reach[step] - band.reach(TAU * step as f32 / AROUND as f32))
            .fold(0.0f32, f32::max);
        band.waves[0] += short + clear;
        band
    }
}

/// A smooth closed line round a head, by the angle from its front toward the
/// left (`+X`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Band {
    pub middle: Vec3,
    pub up: Vec3,
    pub ahead: Vec3,
    waves: [f32; 4],
}

impl Band {
    /// How far the line lies from the middle.
    #[must_use]
    pub fn reach(&self, turn: f32) -> f32 {
        self.waves
            .iter()
            .enumerate()
            .map(|(wave, amount)| amount * sin_cos(turn * wave as f32).1)
            .sum()
    }

    /// Away from the head there.
    #[must_use]
    pub fn out(&self, turn: f32) -> Vec3 {
        let (sin, cos) = sin_cos(turn);
        Vec3::X * sin + self.ahead * cos
    }

    /// The place there, `off` metres further out and `over` higher.
    #[must_use]
    pub fn at(&self, turn: f32, off: f32, over: f32) -> Vec3 {
        self.middle + self.out(turn) * (self.reach(turn) + off) + self.up * over
    }

    /// The turn that lays `hoop`'s own frame on this band.
    #[must_use]
    pub fn turn(&self) -> Quat {
        super::craft::facing(self.up, self.ahead)
    }

    /// The same band, leaning by `by` radians, the front down above zero.
    #[must_use]
    pub fn tipped(mut self, by: f32) -> Self {
        let turn = Rot::x(by);
        self.up = turn * self.up;
        self.ahead = turn * self.ahead;
        self
    }

    /// The same band `over` metres higher and every way `wider` times as wide.
    #[must_use]
    pub fn raised(mut self, over: f32, wider: f32) -> Self {
        self.middle += self.up * over;
        for wave in &mut self.waves {
            *wave *= wider;
        }
        self
    }
}
