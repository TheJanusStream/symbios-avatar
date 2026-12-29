//! Beaks: two horny halves along one bent line, the line between them. How it
//! bends, how high each half is over and under it and how it ends make a hook, a
//! parrot's nut cracker, a crow's, a duck's or a flamingo's of the same net.

use glam::{Vec2, Vec3};

use super::bones::JAW;
use super::net::{self, Net, Part, Point, by_one};
use super::page::Page;
use super::shape::{Shape, tilted};
use crate::det::{self, DetMath};

/// How many rows a half has, the first of them within the head.
const ROWS: usize = 15;
/// How many columns go from the ridge to the edge, and then in to the middle.
const COLUMNS: usize = 6;
const WITHIN: usize = 2;

/// The line between the halves.
pub(super) struct Gape<'a> {
    page: &'a Page,
    /// Its places and the ways out of the ridge at even steps.
    line: Vec<(Vec3, Vec3)>,
    pub long: f32,
    head: f32,
}

const FINE: usize = 48;

/// Up to here a beak ends round; from here on it ends in a point, which the
/// upper half alone has.
const BLUNT: f32 = 0.70;

impl<'a> Gape<'a> {
    pub fn of(page: &'a Page, shape: &Shape) -> Self {
        let [long, upper, lower, _, _, down, even, hook, from, ..] = page.beak;
        let head = shape.head.long;
        let long = long * head;
        let end = shape.section(shape.marks()[2]);
        let off = ((end.reach[0] - upper * head) + (lower * head - end.reach[1])) * 0.5;
        let mut at = end.middle + shape.head.up * off;
        let level = -page.head[2] - down;
        let mut line = Vec::with_capacity(FINE + 1);
        for k in 0..=FINE {
            let t = k as f32 / FINE as f32;
            let bent = ((t - from) / (1.0 - from)).max(0.0);
            let [along, up] = tilted(level - even * t - hook * bent.det_powf(1.35));
            line.push((at, up));
            at += along * long / FINE as f32;
        }
        Self {
            page,
            line,
            long,
            head,
        }
    }

    /// The place and the way out of the ridge there.
    pub fn at(&self, t: f32) -> (Vec3, Vec3) {
        let on = t.clamp(0.0, 1.0) * FINE as f32;
        let k = (on as usize).min(FINE - 1);
        let ((a, up), (b, next)) = (self.line[k], self.line[k + 1]);
        let share = on - k as f32;
        let up = up.lerp(next, share).normalize_or(Vec3::Y);
        let along = Vec3::new(0.0, -up.z, up.y);
        (a.lerp(b, share) + along * (t.min(0.0) * self.long), up)
    }

    /// Half its width, and its height over the line and under it.
    pub fn sizes(&self, t: f32) -> [f32; 3] {
        let [
            _,
            upper,
            lower,
            wide,
            broad,
            _,
            _,
            _,
            _,
            keeps,
            blunt,
            _,
            knob,
        ] = self.page.beak;
        let t = t.max(0.0);
        let left = |blunt: f32| (1.0 - t.det_powf(keeps)).max(0.0).det_powf(blunt);
        // A broad beak ends round, seen from above.
        let round = (1.0 - t.det_powf(7.0)).max(0.0).sqrt();
        let across = if broad >= 1.0 {
            let waist = 1.0 - 0.10 * (std::f32::consts::PI * (t * 1.6).min(1.0)).det_sin();
            (1.0 + (broad - 1.0) * t) * waist * round
        } else {
            // One that ends in a point does so from above as from the side.
            let narrows = 0.5 + (blunt - BLUNT).max(0.0);
            (1.0 - (1.0 - broad) * t) * left(blunt).det_powf(narrows) * round
        };
        let bump = (1.0 - ((t - 0.10) / 0.16).powi(2)).max(0.0);
        [
            wide * across,
            upper * left(blunt) + knob * bump * bump,
            // The lower half is a scoop, whatever hangs over it.
            lower * left(blunt.min(BLUNT)),
        ]
        .map(|size| size * self.head)
    }
}

/// Weaves the left half of both.
/// What of the beak stands lowest with the bird's head turned by `pecks`, for a
/// `tip` turned with it.
pub(super) fn bend(gape: &Gape, pecks: impl Fn(Vec3) -> Vec3) -> Vec3 {
    const ALONG: usize = 24;
    (ALONG / 4..=ALONG)
        .map(|k| {
            let t = k as f32 / ALONG as f32;
            let (at, up) = gape.at(t);
            at + up * gape.sizes(t)[1]
        })
        .fold(gape.at(1.0).0, |low, at| {
            if pecks(at).y < pecks(low).y { at } else { low }
        })
}

pub(super) fn weave(net: &mut Net, page: &Page, shape: &Shape, head: usize) {
    let gape = Gape::of(page, shape);
    for lower in [false, true] {
        half(net, &gape, page, head, lower);
    }
}

fn half(net: &mut Net, gape: &Gape, page: &Page, head: usize, lower: bool) {
    let reach = if lower { page.beak[11] } else { 1.0 };
    let (part, joint) = if lower {
        (Part::Chin, JAW)
    } else {
        (Part::Beak, head)
    };
    let way = if lower { -1.0f32 } else { 1.0 };
    let mut before: Vec<u32> = Vec::new();
    let columns = COLUMNS + WITHIN;
    for row in 0..ROWS {
        // Closer toward the end, where it hooks.
        let even = (row as f32 - 1.0) / (ROWS - 2) as f32;
        let t = if row == 0 {
            -0.16
        } else {
            1.0 - (1.0 - even) * (1.0 - 0.35 * even) / 1.0
        };
        let t = if row == 0 { t } else { t.clamp(0.0, 0.995) };
        // The lower half ends sooner, so its own share of the line is told apart
        // from where on the line it is.
        let (at, up) = gape.at(t * reach);
        let [wide, high, deep] = gape.sizes(t);
        let (wide, high) = if lower {
            (wide * 0.93, deep)
        } else {
            (wide, high)
        };
        let mut next = Vec::with_capacity(columns + 1);
        for k in 0..=columns {
            let on = if k <= COLUMNS {
                let round = std::f32::consts::FRAC_PI_2 * k as f32 / COLUMNS as f32;
                let (sin, cos) = det::sin_cos(round);
                // The ridge is a little sharp, the sides fall steeply.
                at + Vec3::X * wide * sin.det_powf(0.86)
                    + up * way * high * cos.max(0.0).det_powf(0.92)
            } else {
                let share = 1.0 - (k - COLUMNS) as f32 / WITHIN as f32;
                at + Vec3::X * wide * 0.92 * share + up * way * high * 0.12 * (1.0 - share)
            };
            let mut on = on;
            if k == 0 || k == columns {
                on.x = 0.0;
            }
            let inside = k > COLUMNS;
            let point = net.point(Point {
                at: on,
                hold: by_one(joint),
                part,
                on: Vec3::new(
                    t.max(0.0),
                    k as f32 / COLUMNS as f32,
                    f32::from(u8::from(inside)),
                ),
                lie: Vec3::new(0.0, -up.z, up.y),
            });
            let (a, b) = if lower { (0.5, 0.5) } else { (0.0, 0.5) };
            let uv = net::BEAK.at(a + b * k as f32 / columns as f32, t.max(0.0));
            next.push(net.corner(point, uv));
        }
        if row == 0 {
            // Closed behind, within the head.
            for k in 2..next.len() {
                let (a, b) = (next[k - 1], next[k]);
                net.triangle(if lower {
                    [next[0], b, a]
                } else {
                    [next[0], a, b]
                });
            }
        } else {
            if lower {
                net.strip(&before, &next);
            } else {
                net.strip(&next, &before);
            }
        }
        before = next;
    }
    let (at, _) = gape.at(reach);
    let point = net.point(Point {
        at,
        hold: by_one(joint),
        part,
        on: Vec3::X,
        lie: Vec3::Z,
    });
    let uv: Vec2 = net::BEAK.at(if lower { 0.75 } else { 0.25 }, 1.0);
    let hub = net.corner(point, uv);
    for k in 1..before.len() {
        let (a, b) = (before[k - 1], before[k]);
        net.triangle(if lower { [a, b, hub] } else { [b, a, hub] });
    }
}
