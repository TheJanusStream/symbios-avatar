//! A bird's outer form without its feathers' ends: one line from the rump
//! through breast and neck into the head, and a section round it at every place.
//!
//! The line may turn back on itself as a swan's neck does, because a place on
//! the skin is said by how far along the line it lies and how far round, and
//! never looked for from outside.

use glam::Vec3;

use super::page::{NECK, Page, SKULL, TRUNK};
use crate::det::{self, DetMath};

/// How many sections the whole line has.
const ROWS: usize = TRUNK + NECK + SKULL;

/// One section in the middle plane: where its middle stands (y, z), its reach
/// up and down, its half width and its squareness.
type Row = [f32; 6];

/// A place on the line: the section there and how it stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct Section {
    pub middle: Vec3,
    /// The way the line runs, toward the beak.
    pub along: Vec3,
    /// The way to the back, the nape and the crown.
    pub up: Vec3,
    pub reach: [f32; 2],
    pub wide: f32,
    pub square: f32,
}

/// The head's own frame.
#[derive(Clone, Copy, Debug)]
pub struct Head {
    /// The back of the skull.
    pub at: Vec3,
    /// The way to the beak.
    pub along: Vec3,
    /// The way out of the crown.
    pub up: Vec3,
    /// Its length without the beak.
    pub long: f32,
}

impl Head {
    /// A place in shares of the head: across, up, along.
    #[must_use]
    pub fn at(&self, across: f32, up: f32, along: f32) -> Vec3 {
        self.at + (Vec3::X * across + self.up * up + self.along * along) * self.long
    }
}

/// A swelling of the skin, or a hollow.
#[derive(Clone, Copy, Debug)]
struct Swell {
    at: Vec3,
    /// How wide it is along the head, up it and across.
    radii: Vec3,
    /// How far it stands out.
    by: f32,
}

/// The whole form.
#[derive(Clone, Debug)]
pub(super) struct Shape {
    rows: [Row; ROWS],
    slopes: [Row; ROWS],
    /// How far along the line each section stands.
    pub knots: [f32; ROWS],
    pub head: Head,
    swells: Vec<Swell>,
    /// The way the trunk runs and the way out of its back.
    pub trunk: [Vec3; 2],
    /// The trunk's place lying level that stands at the hip, and the hip.
    seat: ([f32; 2], Vec3),
}

/// The way `degrees` up from level ahead, and the way out of its back.
pub(super) fn tilted(degrees: f32) -> [Vec3; 2] {
    let (sin, cos) = det::sin_cos(degrees.to_radians());
    [Vec3::new(0.0, sin, cos), Vec3::new(0.0, cos, -sin)]
}

fn power(of: f32, to: f32) -> f32 {
    of.signum() * of.abs().det_powf(to)
}

impl Shape {
    pub fn of(page: &Page) -> Self {
        let trunk = tilted(page.pitch);
        let hip = Vec3::new(0.0, page.leg[0][0], page.leg[0][1]);
        let seat = (page.seat, hip);
        let stands =
            |z: f32, y: f32| hip + trunk[0] * (z - page.seat[0]) + trunk[1] * (y - page.seat[1]);
        let mut rows = [[0.0; 6]; ROWS];
        for (row, &[z, top, bottom, wide, widest]) in rows.iter_mut().zip(&page.trunk) {
            let middle = bottom + (top - bottom) * widest;
            let at = stands(z, middle);
            *row = [at.y, at.z, top - middle, middle - bottom, wide, 2.0];
        }
        let [y, z, ..] = rows[TRUNK - 1];
        for (row, own) in rows[TRUNK..].iter_mut().zip(&page.neck) {
            *row = [y + own[0], z + own[1], own[2], own[3], own[4], 2.0];
        }
        let [along, up] = tilted(-page.head[2]);
        let head = Head {
            at: Vec3::new(0.0, y + page.head[0], z + page.head[1]),
            along,
            up,
            long: page.head[3],
        };
        for (row, own) in rows[TRUNK + NECK..].iter_mut().zip(&page.skull) {
            let at = head.at(0.0, own[1], own[0]);
            let sizes = [own[2], own[3], own[4]].map(|size| size * head.long);
            *row = [at.y, at.z, sizes[0], sizes[1], sizes[2], own[5]];
        }
        // A flat face is far along the skin and nowhere along the line, so how
        // far two sections lie apart counts what they differ in size as well.
        let mut knots = [0.0; ROWS];
        for i in 1..ROWS {
            let (a, b) = (rows[i - 1], rows[i]);
            let sizes = (b[2] + b[3] + b[4] - a[2] - a[3] - a[4]) / 3.0;
            let far = [b[0] - a[0], b[1] - a[1], sizes];
            knots[i] = knots[i - 1] + far.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-4);
        }
        let slopes = std::array::from_fn(|i| {
            let (before, after) = (i.max(1) - 1, (i + 1).min(ROWS - 1));
            std::array::from_fn(|c| {
                if i == 0 || i == ROWS - 1 {
                    return (rows[after][c] - rows[before][c]) / (knots[after] - knots[before]);
                }
                let (a, b) = (knots[i] - knots[before], knots[after] - knots[i]);
                let rising = (rows[i][c] - rows[before][c]) / a;
                let on = (rows[after][c] - rows[i][c]) / b;
                (rising * b + on * a) / (a + b)
            })
        });
        let mut shape = Self {
            rows,
            slopes,
            knots,
            head,
            swells: Vec::new(),
            trunk,
            seat,
        };
        shape.swell(page);
        shape
    }

    /// A place of the trunk lying level, as it stands.
    pub fn stands(&self, z: f32, y: f32) -> Vec3 {
        let ([seat_z, seat_y], hip) = self.seat;
        hip + self.trunk[0] * (z - seat_z) + self.trunk[1] * (y - seat_y)
    }

    /// Where the line leaves the trunk, where it reaches the skull, and its end.
    pub fn marks(&self) -> [f32; 3] {
        [
            self.knots[TRUNK - 1],
            self.knots[TRUNK + NECK],
            self.knots[ROWS - 1],
        ]
    }

    /// How far along the line the trunk's place `z` lies.
    pub fn along_trunk(&self, page: &Page, z: f32) -> f32 {
        let after = page
            .trunk
            .iter()
            .position(|row| row[0] >= z)
            .unwrap_or(TRUNK - 1)
            .max(1);
        let (a, b) = (page.trunk[after - 1][0], page.trunk[after][0]);
        let share = ((z - a) / (b - a)).clamp(0.0, 1.0);
        self.knots[after - 1] + (self.knots[after] - self.knots[after - 1]) * share
    }

    fn swell(&mut self, page: &Page) {
        let [brow, cheek, disc] = page.face;
        let long = self.head.long;
        let (eye, _) = self.eye(page);
        let r = page.eye[3] * long;
        if brow > 0.0 {
            self.swells.push(Swell {
                at: eye + self.head.up * r * 1.15 + self.head.along * r * 0.35,
                radii: Vec3::new(2.3, 0.95, 2.0) * r,
                by: 0.55 * r * brow,
            });
        }
        if cheek > 0.0 {
            self.swells.push(Swell {
                at: eye - self.head.up * r * 2.3 - self.head.along * r * 0.8,
                radii: Vec3::new(2.4, 2.0, 2.4) * r,
                by: 0.6 * r * cheek,
            });
        }
        if disc > 0.0 {
            // Each half of the disc is a dish round its eye.
            self.swells.push(Swell {
                at: eye - self.head.up * r * 0.25,
                radii: Vec3::splat(2.6) * r,
                by: -0.75 * r * disc,
            });
        }
    }

    /// The numbers of the section at `s`.
    fn row(&self, s: f32) -> Row {
        let i = (1..ROWS - 1).take_while(|&i| self.knots[i] <= s).count();
        let step = self.knots[i + 1] - self.knots[i];
        let t = ((s - self.knots[i]) / step).clamp(0.0, 1.0);
        let (t2, t3) = (t * t, t * t * t);
        let stand = [
            2.0 * t3 - 3.0 * t2 + 1.0,
            (t3 - 2.0 * t2 + t) * step,
            3.0 * t2 - 2.0 * t3,
            (t3 - t2) * step,
        ];
        let (a, b, da, db) = (
            &self.rows[i],
            &self.rows[i + 1],
            &self.slopes[i],
            &self.slopes[i + 1],
        );
        std::array::from_fn(|c| {
            a[c] * stand[0] + da[c] * stand[1] + b[c] * stand[2] + db[c] * stand[3]
        })
    }

    pub fn section(&self, s: f32) -> Section {
        let own = self.row(s);
        // Which way the line runs is asked over as long a piece of it as the body
        // is thick there: a thick neck that turns into the head at once would
        // else have its sections cross each other.
        let window = (own[2] + own[3]) * 0.45;
        let end = self.knots[ROWS - 1];
        let mut along = Vec3::ZERO;
        for share in [0.5, 1.0, 1.5] {
            let (a, b) = (
                self.row((s - window * share).max(0.0)),
                self.row((s + window * share).min(end)),
            );
            along += Vec3::new(0.0, b[0] - a[0], b[1] - a[1]).normalize_or_zero();
        }
        let along = along.normalize_or(Vec3::Z);
        Section {
            middle: Vec3::new(0.0, own[0], own[1]),
            along,
            up: Vec3::new(0.0, along.z, -along.y),
            reach: [own[2].max(1e-3), own[3].max(1e-3)],
            wide: own[4].max(1e-3),
            square: own[5].max(1.4),
        }
    }

    /// The place `s` along the line and `round` from the back, in radians: nought
    /// the back, a half turn the belly, the left flank between them.
    pub fn at(&self, s: f32, round: f32) -> Vec3 {
        let at = self.plain(s, round);
        if self.swells.is_empty() || (at - self.head.at).length() > self.head.long * 2.5 {
            return at;
        }
        let by: f32 = self
            .swells
            .iter()
            .map(|own| {
                let own_at = Vec3::new(
                    own.at.x * if at.x < 0.0 { -1.0 } else { 1.0 },
                    own.at.y,
                    own.at.z,
                );
                let off = at - own_at;
                let local =
                    Vec3::new(off.dot(self.head.along), off.dot(self.head.up), off.x) / own.radii;
                let near = (1.0 - local.length_squared()).max(0.0);
                own.by * near * near
            })
            .sum();
        at + self.facing(s, round, Self::plain) * by
    }

    fn plain(&self, s: f32, round: f32) -> Vec3 {
        let own = self.section(s);
        let (sin, cos) = det::sin_cos(round);
        let reach = if cos > 0.0 {
            own.reach[0]
        } else {
            own.reach[1]
        };
        let to = 2.0 / own.square;
        own.middle + Vec3::X * (own.wide * power(sin, to)) + own.up * (reach * power(cos, to))
    }

    fn facing(&self, s: f32, round: f32, at: impl Fn(&Self, f32, f32) -> Vec3) -> Vec3 {
        let end = self.knots[ROWS - 1];
        let (ds, dr) = (end * 0.0015, 0.01);
        let along = at(self, (s + ds).min(end), round) - at(self, (s - ds).max(0.0), round);
        let across = at(self, s, round + dr) - at(self, s, round - dr);
        along.cross(across).normalize_or(self.section(s).up)
    }

    /// Which way the skin faces there.
    pub fn normal(&self, s: f32, round: f32) -> Vec3 {
        self.facing(s, round, Self::at)
    }

    /// Where the left eye lies on the skin: the place, and how far along the line
    /// and round it.
    pub fn eye(&self, page: &Page) -> (Vec3, [f32; 2]) {
        let [_, back, end] = self.marks();
        let s = back + (end - back) * page.eye[0];
        let round = page.eye[1].to_radians();
        (self.plain(s, round), [s, round])
    }
}
