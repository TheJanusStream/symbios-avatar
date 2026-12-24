//! What every garment is made with: cloth hung on the body as one field (0 is
//! its outer face), folds, necks, sheets laid on it, seams and buttons.

use glam::{Vec2, Vec3};

use super::body::{Body, Wrap, from, keyed, ss};
use super::form::{Field, Form, field, join, meet};

/// The regions most garments have, in the order of the engine's parts.
pub const MAIN: usize = 0;
pub const LINING: usize = 1;

fn way(w: &Field, p: Vec3) -> Vec3 {
    const E: f32 = 0.002;
    Vec3::new(
        w(p + Vec3::X * E) - w(p - Vec3::X * E),
        w(p + Vec3::Y * E) - w(p - Vec3::Y * E),
        w(p + Vec3::Z * E) - w(p - Vec3::Z * E),
    )
    .normalize_or_zero()
}

/// The first place along a ray where the cloth lies `lift` metres under it.
pub fn fall(w: &Field, from: Vec3, way: Vec3, lift: f32) -> Vec3 {
    let mut t = 0.0;
    for _ in 0..500 {
        let off = w(from + way * t) - lift;
        if off < 0.0002 || t > 0.8 {
            break;
        }
        t += (off * 0.6).max(0.0002);
    }
    from + way * t
}

/// A place moved to `lift` metres above the cloth.
pub fn laid(w: &Field, mut p: Vec3, lift: f32) -> Vec3 {
    for _ in 0..8 {
        p += way(w, p) * (lift - w(p));
    }
    p
}

/// A place pushed to at least `lift` metres above the cloth.
pub fn clear(w: &Field, mut p: Vec3, lift: f32) -> Vec3 {
    for _ in 0..6 {
        let off = lift - w(p);
        if off <= 0.0 {
            break;
        }
        p += way(w, p) * off;
    }
    p
}

/// A smooth curve through points, `t` from 0 to 1.
pub fn curve(p: &[Vec3], t: f32) -> Vec3 {
    let n = p.len() - 1;
    let x = (t * n as f32).clamp(0.0, n as f32 - 1e-4);
    let (i, f) = (x as isize, x.fract());
    let at = |k: isize| p[k.clamp(0, n as isize) as usize];
    let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
    0.5 * (2.0 * b
        + (c - a) * f
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
        + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}

/// The cloth from the front, the back, or any way round the trunk.
pub fn front(w: &Field, x: f32, y: f32, lift: f32) -> Vec3 {
    fall(w, Vec3::new(x, y, 0.38), Vec3::NEG_Z, lift)
}
pub fn back(w: &Field, x: f32, y: f32, lift: f32) -> Vec3 {
    fall(w, Vec3::new(x, y, -0.38), Vec3::Z, lift)
}
pub fn round(w: &Field, angle: f32, y: f32, lift: f32) -> Vec3 {
    let (s, c) = angle.to_radians().sin_cos();
    let out = Vec3::new(s, 0.0, c);
    fall(w, Vec3::new(0.0, y, 0.02) + out * 0.42, -out, lift)
}
pub fn on_arm(b: &Body, w: &Field, down: f32, angle: f32, lift: f32) -> Vec3 {
    let (at, out) = b.arm.spot(down, angle);
    fall(w, at + out * 0.15, -out, lift)
}

/// How a garment hangs from the shoulders. Heights are counted from the hip,
/// eases are metres off the skin.
pub struct Hang {
    /// How far the cloth may draw in on its way down: front, sides, back.
    pub lean: [f32; 3],
    /// How much of the body's hollows it bridges.
    pub hull: f32,
    /// How far down it goes.
    pub low: f32,
    /// Off the trunk, by height; it is less over the shoulders by itself.
    pub ease: Vec<(f32, f32)>,
    /// Off the top of the shoulders, on which the whole garment lies.
    pub top: f32,
    /// Off the arm, by the share of the way to the wrist: on the outside,
    /// where the sleeve rests, and below, where it hangs.
    pub sleeve: Vec<(f32, f32, f32)>,
    /// The least off the skin, by height: over a waistband.
    pub least: Vec<(f32, f32)>,
}

pub fn hang(b: &Body, h: &Hang) -> Field {
    let (arm, hip) = (b.shoulder(), b.hip());
    let trunk = b.drape(arm.x + 0.012, h.lean, h.hull, hip + h.low - 0.08);
    let (ease, least) = (from(&h.ease, hip), from(&h.least, hip));
    let (skin, soft) = (b.flesh(false), b.flesh(true));
    let line = b.arm.clone();
    let outside: Vec<_> = h.sleeve.iter().map(|s| (s.0 * line.wrist, s.1)).collect();
    let below: Vec<_> = h.sleeve.iter().map(|s| (s.0 * line.wrist, s.2)).collect();
    let top = h.top;
    field(move |p| {
        // Cloth that long falls past the feet, not round them.
        let mut d = trunk.at(p.with_y(p.y.max(0.17))) - keyed(&ease, p.y);
        let lower = ss(hip + 0.24, hip + 0.10, p.y);
        let mut up = ss(arm.y - 0.075, arm.y + 0.006, p.y);
        if p.x.abs() > 0.07 {
            let at = line.find(p);
            let under = 0.5 - 0.5 * at.angle.cos();
            let own = keyed(&outside, at.down);
            let own = own + (keyed(&below, at.down) - own) * under;
            let sleeve = (at.off - at.reach - own) * 0.95;
            // The armhole is a wide curve underneath, a seam on top.
            d = join(
                d,
                sleeve,
                0.012 + 0.026 * ss(arm.y - 0.01, arm.y - 0.09, p.y),
            );
            up *= 1.0 - ss(0.015, 0.110, at.down);
        }
        // Cloth has no room over the shoulders: it lies on them.
        if up > 0.0 {
            d += (soft(p) - top - d) * up;
        }
        // The hands hang beside the waistband, but it is not round them.
        let room = keyed(&least, p.y);
        let room = room + (room.min(0.008) - room) * ss(0.25, 0.34, p.x.abs());
        join(d, skin(p) - room, 0.004 + 0.018 * lower)
    })
}

/// One fold: its curve, how high it stands (a hollow is below nought), how
/// wide it is, and on which side: 0 both, 1 the left, -1 the right, 2 where
/// it is drawn, across the middle.
struct Fold {
    line: Vec<Vec3>,
    high: f32,
    wide: f32,
    side: i8,
    ball: (Vec3, f32),
}

/// Soft folds along curves on the cloth, running out at both ends.
#[derive(Default)]
pub struct Folds(Vec<Fold>);

impl Folds {
    pub fn add(&mut self, along: &[Vec3], high: f32, wide: f32, side: i8) {
        let line: Vec<Vec3> = (0..=10).map(|i| curve(along, i as f32 / 10.0)).collect();
        let middle = line.iter().sum::<Vec3>() / 11.0;
        let reach = line.iter().map(|p| p.distance(middle)).fold(0.0, f32::max) + wide * 2.4;
        self.0.push(Fold {
            line,
            high,
            wide,
            side,
            ball: (middle, reach),
        });
    }
    pub fn at(&self, p: Vec3) -> f32 {
        let image = Vec3::new(p.x.abs(), p.y, p.z);
        let mut sum = 0.0;
        for fold in &self.0 {
            if f32::from(fold.side) * p.x < 0.0 && fold.side.abs() == 1 {
                continue;
            }
            let p = if fold.side == 2 { p } else { image };
            if p.distance_squared(fold.ball.0) > fold.ball.1 * fold.ball.1 {
                continue;
            }
            let (mut best, mut along) = (f32::MAX, 0.0);
            for (i, w) in fold.line.windows(2).enumerate() {
                let d = w[1] - w[0];
                let t = ((p - w[0]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let far = (p - w[0] - d * t).length_squared();
                if far < best {
                    (best, along) = (far, (i as f32 + t) / 10.0);
                }
            }
            let run = (along * (1.0 - along) * 4.0).max(0.0).powf(1.1);
            sum += fold.high * run * (-best / (fold.wide * fold.wide)).exp();
        }
        sum
    }

    /// The big folds of a sleeve: inside the elbow, behind the upper arm, and
    /// where the cloth rests above the cuff.
    pub fn sleeve(&mut self, b: &Body, w: &Field, high: f32) {
        let (e, l) = (b.arm.elbow, b.arm.wrist);
        for (t0, a0, t1, a1, bow, h, wide) in [
            (e - 0.045, 35.0, e - 0.020, 170.0, 0.012, 1.0, 0.013),
            (e - 0.012, 45.0, e - 0.002, 190.0, 0.006, -0.9, 0.010),
            (e + 0.018, 40.0, e + 0.014, 175.0, -0.008, 1.1, 0.013),
            (e + 0.050, 40.0, e + 0.034, 170.0, -0.012, 0.6, 0.012),
            (e - 0.055, -150.0, e - 0.12, -40.0, 0.01, 0.7, 0.016),
            (l - 0.062, -40.0, l - 0.070, 110.0, 0.008, 0.75, 0.011),
            (l - 0.090, 60.0, l - 0.082, 210.0, -0.008, 0.65, 0.012),
            (0.070, 80.0, 0.14, 130.0, 0.0, 0.6, 0.014),
            (0.075, -70.0, 0.16, -140.0, 0.0, 0.6, 0.015),
        ] {
            let line: Vec<Vec3> = (0..5)
                .map(|i| {
                    let u = i as f32 / 4.0;
                    on_arm(
                        b,
                        w,
                        t0 + (t1 - t0) * u + bow * u * (1.0 - u) * 4.0,
                        a0 + (a1 - a0) * u,
                        0.0,
                    )
                })
                .collect();
            self.add(&line, high * h, wide, 0);
        }
    }

    /// Long soft pulls from the armpits over the chest and the back.
    pub fn pulls(&mut self, b: &Body, w: &Field, high: f32) {
        let a = b.shoulder();
        for (front_side, h, wide, line) in [
            (
                true,
                1.0,
                0.013,
                &[
                    (0.004, 0.075),
                    (-0.020, 0.108),
                    (-0.040, 0.150),
                    (-0.046, 0.200),
                ][..],
            ),
            (
                true,
                0.5,
                0.014,
                &[(0.0, 0.060), (-0.035, 0.074), (-0.080, 0.078)],
            ),
            (
                false,
                1.0,
                0.015,
                &[
                    (0.004, 0.065),
                    (-0.030, 0.105),
                    (-0.058, 0.160),
                    (-0.070, 0.220),
                ],
            ),
            (
                false,
                0.6,
                0.016,
                &[(0.002, 0.050), (-0.050, 0.072), (-0.105, 0.084)],
            ),
        ] {
            let on = if front_side { front } else { back };
            self.add(
                &line
                    .iter()
                    .map(|(x, y)| on(w, a.x + x, a.y - y, 0.0))
                    .collect::<Vec<_>>(),
                high * h,
                wide,
                0,
            );
        }
    }

    /// Creases round a fitted waist.
    pub fn waist(&mut self, b: &Body, w: &Field, high: f32) {
        for (a, c, y, bend, h) in [
            (48.0, 128.0, 0.186, 0.012, 1.0),
            (80.0, 168.0, 0.214, -0.012, 0.8),
            (92.0, 172.0, 0.158, 0.010, 0.8),
        ] {
            let line: Vec<Vec3> = (0..5)
                .map(|i| {
                    let u = i as f32 / 4.0;
                    round(
                        w,
                        a + (c - a) * u,
                        b.hip() + y + bend * u * (1.0 - u) * 4.0 + 0.012 * u,
                        0.0,
                    )
                })
                .collect();
            self.add(&line, high * h, 0.013, 0);
        }
    }

    /// Folds of cloth that falls free from the chest, `low` its hem.
    pub fn falling(&mut self, b: &Body, w: &Field, high: f32) {
        for (a, c, top, low, h, wide, side) in [
            (34.0, 40.0, 0.24, -0.09, 0.9, 0.016, 1i8),
            (62.0, 66.0, 0.30, -0.08, 1.1, 0.020, 0),
            (92.0, 96.0, 0.22, -0.06, 1.0, 0.020, 0),
            (122.0, 118.0, 0.34, -0.09, 1.1, 0.021, 0),
            (150.0, 146.0, 0.28, -0.10, 1.0, 0.020, 1),
            (156.0, 158.0, 0.22, -0.10, 1.0, 0.022, -1),
            (40.0, 47.0, 0.18, -0.09, 1.0, 0.018, -1),
        ] {
            let line: Vec<Vec3> = (0..6)
                .map(|i| {
                    let u = i as f32 / 5.0;
                    round(
                        w,
                        a + (c - a) * u + 3.0 * (u * 5.0).sin(),
                        b.hip() + top + (low - top) * u * 1.25,
                        0.0,
                    )
                })
                .collect();
            self.add(&line, high * h, wide, side);
        }
    }

    /// The folds of a long skirt, opening from `top` to its hem at `low`.
    pub fn skirt(&mut self, w: &Field, top: f32, low: f32, high: f32) {
        for (a, c, down, h, wide, side) in [
            (50.0, 46.0, 0.05, 0.9, 0.022, 0i8),
            (76.0, 80.0, 0.01, 1.0, 0.026, 0),
            (104.0, 102.0, 0.07, 1.0, 0.026, 1),
            (110.0, 114.0, 0.03, 1.0, 0.026, -1),
            (134.0, 131.0, 0.00, 1.1, 0.028, 0),
            (160.0, 157.0, 0.04, 1.0, 0.026, 0),
        ] {
            let first = top - down;
            let last = low - (first - low) * 0.8;
            let line: Vec<Vec3> = (0..7)
                .map(|i| {
                    let u = i as f32 / 6.0;
                    let y = first + (last - first) * u;
                    let floor = low - 0.05;
                    round(w, a + (c - a) * u, y.max(floor), 0.0) - Vec3::Y * (floor - y).max(0.0)
                })
                .collect();
            self.add(&line, high * h, wide, side);
        }
    }
}

/// An opening for the neck: a tilted tube, and behind the neck, where cloth
/// and tube run side by side, a level it does not rise above. An angle is 0 in
/// front, 90 at the left, 180 behind.
#[derive(Clone, Copy)]
pub struct Neck {
    at: Vec3,
    pub up: Vec3,
    fore: Vec3,
    /// How wide it is to the side, in front and behind.
    side: f32,
    front: f32,
    /// How far below the joint it reaches in front and behind.
    deep: [f32; 2],
}

impl Neck {
    /// `nape` is how far above the neck's joint the cloth ends behind.
    pub fn new(b: &Body, z: f32, [side, front]: [f32; 2], nape: f32) -> Self {
        let (s, c) = 24f32.to_radians().sin_cos();
        let (at, up) = (Vec3::new(0.0, b.neck().y, z), Vec3::new(0.0, c, s));
        let y = b.neck().y + nape;
        let skin = (0..300)
            .map(|i| Vec3::new(0.0, y, -0.15 + i as f32 * 0.0005))
            .find(|p| b.skin.at(*p) < 0.004);
        let behind = (skin.unwrap_or(Vec3::new(0.0, y, -0.06)) - at).dot(up);
        Self {
            at,
            up,
            fore: Vec3::new(0.0, -s, c),
            side,
            front,
            deep: [0.110, -behind],
        }
    }
    fn d(&self, p: Vec3) -> f32 {
        let q = p - self.at;
        let (x, z) = (q.x, q.dot(self.fore));
        let deep = if z > 0.0 { self.front } else { 0.120 };
        let (a, b) = (x / self.side, z / deep);
        let g = a.hypot(b).max(1e-4);
        (g - 1.0) * g / (a / self.side).hypot(b / deep).max(1e-4)
    }
    /// What a neckline cuts away: above nought in the opening, and so far
    /// below it elsewhere.
    pub fn hole(&self, p: Vec3) -> f32 {
        let q = p - self.at;
        let [front, back] = self.deep;
        let high = q.dot(self.up) + back + (front - back) * ss(-0.045, 0.045, q.dot(self.fore));
        join(-self.d(p), high, 0.030)
    }
    /// Where the opening's edge runs on the cloth, at an angle.
    pub fn on(&self, w: &Field, angle: f32, lift: f32) -> Vec3 {
        let (s, c) = angle.to_radians().sin_cos();
        let out = Vec3::X * s + self.fore * c;
        let at = |high: f32| fall(w, self.at + self.up * high + out * 0.17, -out, lift);
        let step = 0.0015;
        (0..160)
            .map(|i| 0.13 - i as f32 * step)
            .map(at)
            .find(|p| w(*p) < lift + 0.002 && self.hole(*p) < 0.0)
            .unwrap_or_else(|| at(0.0))
    }
    /// Out of the opening, level with it.
    pub fn out(&self, p: Vec3) -> Vec3 {
        let q = p - self.at;
        (q - self.up * q.dot(self.up)).normalize_or(Vec3::Z)
    }
}

/// Cloth out of its field: a shell `thick` inside it, kept where `keep` is
/// below nought, its inside the region of the lining.
pub fn shell(
    f: &mut Form,
    w: &Field,
    thick: f32,
    keep: impl Fn(Vec3) -> f32 + Send + Sync + 'static,
) {
    let own = w.clone();
    f.add(MAIN, 0.0, move |p| {
        let d = own(p);
        let shell = meet(d, -(d + thick), 0.0035);
        if shell > 0.05 {
            shell
        } else {
            meet(shell, keep(p), 0.0035)
        }
    });
    let own = w.clone();
    f.paint(LINING, move |p| own(p) + thick * 0.62);
}

/// A furrow along a curve laid on the cloth.
pub fn seam(f: &mut Form, w: &Field, along: &[Vec3], deep: f32) {
    let line: Vec<Vec3> = (0..=24)
        .map(|i| laid(w, curve(along, i as f32 / 24.0), 0.0))
        .collect();
    let middle = line.iter().sum::<Vec3>() / 25.0;
    let reach = line.iter().map(|p| p.distance(middle)).fold(0.0, f32::max);
    f.groove(deep, 0.0036, move |p| cord(&line, p))
        .both()
        .near(middle, reach);
}

/// Buttons: discs with a rim facing out of the cloth, each at a place on it,
/// as a sculpt of their own on finer cells.
pub fn buttons(w: &Field, at: &[Vec3], r: f32, region: usize, both: bool) -> Form {
    let (low, high) = at
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(l, h), &p| (l.min(p), h.max(p)));
    let low = if both {
        Vec3::new(-high.x, low.y, low.z)
    } else {
        low
    };
    let mut f = Form::new(low - r - 0.008, high + r + 0.008, 0.0018);
    for &p in at {
        let out = way(w, p);
        let c = p + out * 0.0018;
        f.add(region, 0.0, move |q| {
            let q = q - c;
            let h = q.dot(out);
            let l = (q - out * h).length();
            let e = Vec2::new(l - r + 0.0015, h.abs() - 0.0010);
            let d = e.max(Vec2::ZERO).length() + e.max_element().min(0.0) - 0.0015;
            d + if h > 0.0 {
                0.0012 * (1.0 - ss(r * 0.45, r * 0.75, l))
            } else {
                0.0
            }
        })
        .near(c, r + 0.004);
        if both {
            f.both();
        }
    }
    f
}

/// What a turned-down collar is made of. The curve runs from the middle of
/// the back to its front end, `from` degrees round.
pub struct Collar<'a> {
    pub from: f32,
    /// How high it stands behind and in front.
    pub stand: [f32; 2],
    pub fall: &'a [Vec3],
    pub thick: f32,
    pub region: usize,
}

pub fn collar(f: &mut Form, b: &Body, w: &Field, n: &Neck, c: &Collar) {
    let skin: Field = {
        let grid = b.skin.clone();
        field(move |p| grid.at(p))
    };
    let mut line = c.fall.to_vec();
    line.insert(0, line[1] * Vec3::new(-1.0, 1.0, 1.0));
    let k = line.len() as f32;
    f.sheet(c.region, 0.0045, c.thick, [40, 16], |u, v| {
        let base = n.on(w, 180.0 + (c.from - 180.0) * u, 0.001);
        let out = n.out(base);
        let stand = c.stand[0] + (c.stand[1] - c.stand[0]) * u * u;
        let lie = 0.0030 + 0.0035 * ss(0.72, 0.95, u);
        let hem = laid(w, curve(&line, (1.0 + u * (k - 2.0)) / (k - 1.0)), lie);
        let roll = base + n.up * stand + out * 0.002;
        let over = hem.lerp(roll, 0.62) + (n.up * 0.6 + out * 0.4) * (0.003 + stand * 0.25);
        let low = hem.lerp(base, 0.30) + n.up * (0.002 + stand * 0.10);
        let p = curve(
            &[
                base,
                base.lerp(roll, 0.55) - out * 0.002,
                roll,
                over,
                low,
                hem,
            ],
            v,
        );
        let p = clear(&skin, p, 0.006);
        if v > 0.4 { clear(w, p, lie) } else { p }
    })
    .both();
}

/// A wave round a hem: `count` folds, no two alike, the same on both sides
/// and level across the middle, so that the two halves meet without a crease.
pub fn flutes(angle: f32, count: f32) -> f32 {
    let a = angle;
    let wave = (a * count + 0.9 * (a * 2.0).sin()).cos();
    (0.75 + 0.25 * (a * 3.0).cos()) * (wave - 0.25 * wave * wave)
}

/// The hole of a sleeveless garment: above nought in it, and so far below it
/// elsewhere. `inner` is how far from the middle its inner edge runs at the
/// shoulder, `deep` how far below the shoulder's joint it ends.
#[derive(Clone)]
pub struct Armhole {
    line: std::sync::Arc<super::body::Arm>,
    middle: Vec2,
    size: Vec2,
}

impl Armhole {
    pub fn new(b: &Body, inner: f32, deep: f32) -> Self {
        let a = b.shoulder();
        let middle = Vec2::new(a.x + 0.030, a.y - 0.020);
        Self {
            line: b.arm.clone(),
            middle,
            size: Vec2::new(middle.x - inner, deep - 0.020),
        }
    }
    pub fn hole(&self, p: Vec3) -> f32 {
        let q = Vec2::new(p.x.abs(), p.y) - self.middle;
        // Open toward the arm and upward.
        let q = Vec2::new(q.x.min(0.0), q.y.min(0.0)) / self.size;
        let g = q.length().max(1e-4);
        let near = (1.0 - g) * g / (q / self.size).length().max(1e-3);
        let at = self.line.find(p);
        if p.x.abs() > self.middle.x && at.down > 0.03 && at.off - at.reach < 0.12 {
            near.max(at.down - 0.04)
        } else {
            near
        }
    }
}

/// A skirt from the waist down, closed all round: cloth over the hips, wider
/// and wider below by the keys (height, half width, half depth), in folds that
/// deepen to `deep` at the hem.
pub fn skirt(b: &Body, keys: &[(f32, f32, f32)], ease: f32, count: f32, deep: f32) -> Field {
    let (low, top) = (keys[0].0, b.hip() + 0.22);
    let bare = Wrap::of(&b.skin, low - 0.02, top, false);
    let tube: Vec<[f32; 5]> = keys
        .iter()
        .map(|&(y, x, z)| [y, 0.0, 0.004, x, z])
        .collect();
    let wrap = bare
        .clone()
        .ease(|_, _| ease)
        .tube(&tube)
        .span(0.45)
        .smooth(10)
        .over(&bare, ease * 0.8)
        .smooth(2);
    let (hip, hem) = (b.hip(), low);
    field(move |p| {
        let open = ss(hip + 0.03, hem, p.y);
        wrap.at(p) - deep * open * flutes(p.x.atan2(p.z), count)
    })
}

/// A belt or a sash on the cloth `w`: how far a place is from it, `proud` off
/// the cloth, between two heights.
pub fn belt(off: f32, p: Vec3, y: f32, [low, high]: [f32; 2], proud: f32) -> f32 {
    // The hands of the resting figure are as low as its waist.
    let trunk = p.x.abs() - 0.25;
    super::form::edge(
        (off - proud).max(-0.004 - off).max(trunk),
        (y - high).max(low - y),
        0.0022,
    )
}

/// Cords, tubes and piping: how far a place is from a line of points.
pub fn cord(line: &[Vec3], p: Vec3) -> f32 {
    line.windows(2)
        .map(|w| {
            let d = w[1] - w[0];
            let t = ((p - w[0]).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
            p.distance(w[0] + d * t)
        })
        .fold(f32::MAX, f32::min)
}
