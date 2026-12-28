//! The openings of a face: the slit between the lids and the one between the
//! lips, as places on an animal's skin.
//!
//! The sculpt is closed. What is said here is where its skin is cut open, on
//! any page: the furrier lays the net's own lines along these curves, and the
//! hide is fitted by them again on every animal.

use glam::{Quat, Vec2, Vec3};

use super::page::Page;
use super::sculpt::{HeadFrame, lips_at, mouth_corner};
use crate::det::{DetMath, Rot};

/// How far from the middle of the eye the outer side of a lid lies, in radii
/// of the globe. A lid is measured from its globe and not from the closed skin
/// before it: how thick that is depends on the brow, and no two species have
/// the same.
pub const LID: f32 = 1.10;

/// How far the slit between the lids is turned up at its outer end on a page
/// that says nothing of it: its sine and cosine, ten degrees.
const TILT: [f32; 2] = [0.173_648_18, 0.984_807_7];
/// How far the slit runs toward the nose and away from it, and how far the upper
/// and the lower lid stand from it, as tangents of half the angle from the gaze.
/// Toward the nose it ends before the bridge, which is the next thing there.
const SLIT: [[f32; 2]; 2] = [[0.47, 0.62], [0.285, 0.235]];
/// How far beyond a lid's edge its skin still lies on the globe before the brow
/// and the cheek take over, by the same measure.
const RUNS_OUT: f32 = 0.22;
/// Where so much flesh lies over the globe, in its radii, no lid does: from the
/// first on it lifts off, at the second there is none. Before the nose's bridge
/// that is soon, on the temple late.
const THICK: [[f32; 2]; 2] = [[0.30, 0.85], [0.90, 1.80]];

/// How deep the lips draw in to the line where they meet, and from how far, in
/// shares of the head.
const GROOVE: [f32; 2] = [0.0065, 0.024];

/// How many points a row of a lip's inside has, from the lips' line to the
/// middle of the mouth, without the one on the line.
pub const DEEP: usize = 4;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where a page's face is open.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    page: Page,
    /// The head's own frame.
    pub head: HeadFrame,
    eye: Vec3,
    gaze: Quat,
    globe: f32,
    corner: f32,
}

impl Face {
    /// The face of a page.
    #[must_use]
    pub fn of(page: &Page) -> Self {
        let head = HeadFrame::of(page);
        let [along, _, up, radius, _] = page.eye;
        Self {
            page: *page,
            head,
            eye: head.at(page.eye_out(), up, along),
            gaze: gaze(page, &head, 1.0),
            globe: radius * page.head[3],
            corner: mouth_corner(page),
        }
    }

    /// The globe's radius, in shares of the withers' height.
    #[must_use]
    pub fn globe(&self) -> f32 {
        self.globe
    }

    /// A place seen from the eye on its side, in radii of its globe: out along
    /// the lids, up, and toward what it looks at.
    #[must_use]
    pub fn from_eye(&self, at: Vec3) -> Vec3 {
        self.gaze.inverse() * (Vec3::new(at.x.abs(), at.y, at.z) - self.eye) / self.globe
    }

    /// The place on the side x is above nought on that is seen so.
    #[must_use]
    pub fn to_eye(&self, own: Vec3) -> Vec3 {
        self.eye + self.gaze * own * self.globe
    }

    /// Where a way from the eye's middle passes the slit: along it, across it,
    /// and how far the lid on that side stands open there.
    #[must_use]
    pub fn slit(own: Vec3) -> [f32; 3] {
        let way = own.normalize_or(Vec3::Z);
        let flat = Vec2::new(way.x, way.y) / (1.0 + way.z).max(0.05);
        let [sin, cos] = TILT;
        let (x, y) = (flat.x * cos + flat.y * sin, flat.y * cos - flat.x * sin);
        [x, y, Self::high(x, y > 0.0)]
    }

    fn high(x: f32, upper: bool) -> f32 {
        // Rounder behind, and drawn out to a point before the tear's corner.
        let round = if x < 0.0 { 1.7 } else { 2.0 };
        SLIT[1][usize::from(!upper)] * (1.0 - (x / Self::half(x)).abs().det_powf(round))
    }

    fn half(x: f32) -> f32 {
        SLIT[0][usize::from(x > 0.0)]
    }

    /// The way from the eye's middle to a place on the edge of a lid, `x` along
    /// the slit from -1 at the tear's corner to 1.
    #[must_use]
    pub fn lid(x: f32, upper: bool) -> Vec3 {
        let x = x.clamp(-1.0, 1.0) * Self::half(x);
        let y = Self::high(x, upper) * if upper { 1.0 } else { -1.0 };
        let [sin, cos] = TILT;
        let flat = Vec2::new(x * cos - y * sin, y * cos + x * sin);
        let whole = 1.0 + flat.length_squared();
        Vec3::new(2.0 * flat.x, 2.0 * flat.y, 2.0 - whole) / whole
    }

    /// How far along the slit a place lies, by [`Self::lid`]'s measure.
    #[must_use]
    pub fn along(own: Vec3) -> f32 {
        let x = Self::slit(own)[0];
        x / Self::half(x)
    }

    /// The skin as an animal wears it: how far outside it `at` lies, given how
    /// far that is from the closed one. Round their slit the lids lie on the
    /// globe, whatever brow is over them; along the mouth the lips draw in.
    #[must_use]
    pub fn worn(&self, at: Vec3, closed: f32) -> f32 {
        let own = self.head.local(at);
        if own.z < -0.05 || closed.abs() > 0.08 * self.page.head[3] {
            return closed;
        }
        let mut off = closed;
        let seen = self.from_eye(at);
        let far = seen.length();
        if far < 3.0 && seen.z > -0.7 * far {
            let [x, y, high] = Self::slit(seen);
            // Before the tear's corner there is little room for it.
            let runs = RUNS_OUT * (1.0 - 0.45 * ease((-0.15 - x) / 0.30));
            let lies = 1.0 - ease((y.abs() - high) / runs);
            let temple = ease(0.5 + x / 0.5);
            let [some, much] = [0, 1].map(|i| THICK[0][i] + (THICK[1][i] - THICK[0][i]) * temple);
            let lies = lies * (1.0 - ease((-closed / self.globe - some) / (much - some)));
            off += ((far - LID) * self.globe - off) * lies;
        }
        let [deep, wide] = GROOVE;
        let line = self.from_line(own) / wide;
        if line < 1.0 {
            let in_it = 1.0 - line * line;
            off += deep * self.page.head[3] * in_it * in_it;
        }
        off
    }

    /// How far a place of the head lies from the line between the lips, both in
    /// shares of the head.
    #[must_use]
    pub fn from_line(&self, own: Vec3) -> f32 {
        let off = own.y - lips_at(&self.page, own.x, own.z.max(self.corner));
        let back = (self.corner - own.z).max(0.0);
        (off * off + back * back).sqrt()
    }

    /// How high the line between the lips lies at `along`, both in shares of the
    /// head.
    #[must_use]
    pub fn line(&self, along: f32) -> f32 {
        lips_at(&self.page, 0.0, along.max(self.corner))
    }

    /// How far along the head the lips' corner lies.
    #[must_use]
    pub fn corner(&self) -> f32 {
        self.corner
    }

    /// The nearest place on the line between the lips, given the skin as it is
    /// worn. `end` is the lips' corner.
    pub fn onto_lips(&self, at: Vec3, end: bool, skin: &dyn Fn(Vec3) -> f32) -> Vec3 {
        const STEP: f32 = 0.0012;
        let middle = at.x == 0.0;
        let mut own = self.head.local(at);
        for _ in 0..8 {
            own.z = if end {
                self.corner
            } else {
                own.z.max(self.corner)
            };
            own.y = lips_at(&self.page, own.x, own.z);
            let off = |own: Vec3| skin(self.head.at(own.x, own.y, own.z));
            let here = off(own);
            // Along the head and across it, never off the line.
            let slope = |way: Vec3| (off(own + way * STEP) - off(own - way * STEP)) / (2.0 * STEP);
            let across = if middle { 0.0 } else { slope(Vec3::X) };
            let along = if end { 0.0 } else { slope(Vec3::Z) };
            let steep = across * across + along * along;
            if steep < 1e-6 {
                break;
            }
            let step = (here / steep).clamp(-0.05, 0.05);
            own.x -= across * step;
            own.z -= along * step;
        }
        own.z = own.z.max(self.corner);
        own.y = lips_at(&self.page, own.x, own.z);
        let mut to = self.head.at(own.x, own.y, own.z);
        if middle {
            to.x = 0.0;
        }
        to
    }

    /// The inside of the lips and the mouth behind them, from the places of the
    /// line between the lips, its corner first and the midline last: for the
    /// upper lip a row of [`DEEP`] for each place, then for the lower, then one
    /// row they share at the back.
    #[must_use]
    pub fn mouth(&self, line: &[Vec3]) -> Vec<Vec3> {
        let page = &self.page;
        let line: Vec<Vec3> = line.iter().map(|&at| self.head.local(at)).collect();
        let last = line.len() - 1;
        let (from, to) = (line[0].z - 0.02, line[last].z);
        let mut all = Vec::with_capacity((2 * line.len() + 1) * DEEP);
        for way in [1.0f32, -1.0] {
            for (i, &on) in line.iter().enumerate() {
                // Inward across the head, square to the line.
                let run = line[(i + 1).min(last)] - line[i.saturating_sub(1)];
                let inward = if i == last {
                    Vec3::NEG_Z
                } else {
                    Vec3::new(-run.z, 0.0, run.x).normalize_or(Vec3::NEG_X)
                };
                let [_, _, _, down, wide, _] = page.skull_at(on.z);
                let (thick, high) = ((wide / 0.11).clamp(0.5, 1.5), (down / 0.13).clamp(0.4, 1.6));
                let roof = if way > 0.0 { 0.034 } else { 0.042 } * high;
                let share = i as f32 / last as f32;
                let front = to - 0.045 * thick;
                let middle = Vec3::new(0.0, on.y + way * roof, from + (front - from) * share);
                let within = |deep: f32, up: f32| {
                    let mut at = on + inward * (deep * thick) + Vec3::Y * (way * up * high);
                    at.x = at.x.max(0.0);
                    at
                };
                let gum = within(0.024, 0.022);
                all.extend([within(0.014, 0.002), gum, gum.lerp(middle, 0.5), middle]);
            }
        }
        let on = line[0];
        for wide in [0.86, 0.70, 0.40, 0.0] {
            all.push(Vec3::new(on.x * wide, on.y - 0.004, on.z - 0.10));
        }
        all.into_iter()
            .map(|own| {
                let mut at = self.head.at(own.x, own.y, own.z);
                if own.x == 0.0 {
                    at.x = 0.0;
                }
                at
            })
            .collect()
    }
}

/// How the eye on a side (1 for the one x is above nought on) rests: z the way
/// it looks, y up, and x along its lids, which a page may turn.
#[must_use]
pub fn gaze(page: &Page, head: &HeadFrame, side: f32) -> Quat {
    head.gaze(page.eye[4] * side) * Rot::z((page.lids[0] * side).to_radians())
}
