//! Trousers and what is worn instead of them.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, Wrap, bell, ss};
use super::cloth::{MAIN, belt, cord, round, shell, skirt};
use super::form::{Field, Form, edge, field, meet};
use super::overs::METAL;

const BELT: usize = 2;

/// A soft fold on a leg, from a turn and a height to another: turns in
/// degrees (0 outside, 90 in front, 180 inside), heights as shares of the
/// inside leg, then how high it stands and how wide it is, and on which leg
/// (1 the left, -1 the right, 0 both).
type Fold = [f32; 7];

/// A pair of trousers as cloth: over both hips above the crotch, round each
/// leg below it.
struct Pants {
    hips: Wrap,
    leg: Wrap,
    /// How far forward the crotch lies, and how high.
    crotch: Vec2,
    middle: Vec2,
    folds: Vec<Fold>,
}

impl Pants {
    fn turn(&self, p: Vec3) -> f32 {
        (p.z - self.middle.y).atan2(p.x.abs() - self.middle.x)
    }
    fn lift(&self, p: Vec3) -> f32 {
        const R: f32 = 0.080;
        let a = self.turn(p);
        let mut sum = 0.0;
        for f in &self.folds {
            let (y0, y1) = (f[1] * self.crotch.y, f[3] * self.crotch.y);
            if f[6] * p.x < 0.0 || p.y > y0.max(y1) + 0.09 || p.y < y0.min(y1) - 0.09 {
                continue;
            }
            let (a0, a1) = (f[0].to_radians(), f[2].to_radians());
            let m = (a0 + a1) * 0.5;
            let a = m + (a - m + PI).rem_euclid(TAU) - PI;
            let (o, e) = (Vec2::new(a0 * R, y0), Vec2::new((a1 - a0) * R, y1 - y0));
            let v = Vec2::new(a * R, p.y) - o;
            let t = (v.dot(e) / e.length_squared()).clamp(0.0, 1.0);
            let q = (v - e * t).length() / f[5];
            let run = 4.0 * t * (1.0 - t);
            sum += f[4]
                * (bell(q) - 0.45 * bell((q - 1.7) / 0.9))
                * (0.12 + 0.88 * run * run * (3.0 - 2.0 * run));
        }
        sum
    }
    fn at(&self, p: Vec3) -> f32 {
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        let arch = self.crotch.y + 3.0 * (p.z - self.crotch.x).powi(2);
        let over = ss(-0.022, 0.026, p.y - arch);
        let mut d = 0.0;
        if over > 0.0 {
            d += self.hips.at(p) * over;
        }
        if over < 1.0 {
            // A slit is kept between the legs.
            let slit = 0.0035 - q.x - 0.05 * ss(self.crotch.y - 0.012, self.crotch.y + 0.030, p.y);
            d += meet(self.leg.at(q), slit, 0.004) * (1.0 - over);
        }
        if d.abs() > 0.035 { d } else { d - self.lift(p) }
    }
}

/// Wide work trousers: a webbing belt, flap pockets on the thighs, darts at
/// the knee, and folds above narrow cuffs.
pub fn cargo(b: &Body) -> Vec<Form> {
    let hip = b.hip();
    let top = hip + 0.072;
    let crotch = Vec2::new(0.010, b.crotch() - 0.022);
    let (knee, ankle) = (b.knee(), b.ankle());
    let bare = Wrap::of(&b.skin, 0.02, crotch.y + 0.16, true).drop(0.14);
    let (x, z) = (ankle.x, ankle.z);
    let eased = bare
        .clone()
        .ease(|_, w| 0.014 - 0.006 * (-w.x).max(0.0))
        .tube(&[
            [0.04, x + 0.002, z - 0.010, 0.056, 0.064],
            [0.075, x + 0.004, z - 0.010, 0.076, 0.086],
            [0.17, x + 0.006, z - 0.006, 0.084, 0.094],
            [knee.y * 0.62, knee.x + 0.008, knee.z - 0.026, 0.087, 0.098],
            [knee.y + 0.02, knee.x + 0.010, knee.z - 0.014, 0.089, 0.100],
            [crotch.y - 0.10, knee.x + 0.014, 0.010, 0.094, 0.114],
        ]);
    let leg = eased
        .clone()
        .span(0.20)
        .inside(&eased)
        .smooth(8)
        .over(&bare, 0.008)
        .smooth(2);
    let hips = Wrap::of(&b.soft, crotch.y - 0.04, top + 0.05, false)
        .ease(move |y, _| 0.0065 + 0.0125 * ss(hip + 0.02, crotch.y + 0.02, y))
        .span(0.08)
        .smooth(4);
    let pants = Arc::new(Pants {
        hips,
        leg,
        crotch,
        middle: Vec2::new(knee.x + 0.004, 0.0),
        folds: vec![
            // Cloth gathers above the cuff.
            [10.0, 0.225, 150.0, 0.180, 0.0100, 0.015, 1.0],
            [30.0, 0.190, 172.0, 0.235, 0.0095, 0.015, -1.0],
            [40.0, 0.290, 170.0, 0.265, 0.0075, 0.016, 1.0],
            [5.0, 0.255, 128.0, 0.300, 0.0075, 0.016, -1.0],
            [-150.0, 0.200, -30.0, 0.170, 0.0080, 0.017, 1.0],
            [-140.0, 0.165, -30.0, 0.205, 0.0080, 0.017, -1.0],
            [-150.0, 0.275, -20.0, 0.250, 0.0060, 0.017, 0.0],
            [20.0, 0.370, 110.0, 0.335, 0.0050, 0.018, 0.0],
            // The hollow of the knee.
            [-165.0, 0.665, -60.0, 0.620, 0.0070, 0.017, 1.0],
            [-130.0, 0.610, -20.0, 0.655, 0.0070, 0.017, -1.0],
            [-140.0, 0.570, -30.0, 0.595, 0.0050, 0.017, 0.0],
            [100.0, 0.575, 165.0, 0.610, 0.0040, 0.018, 0.0],
            // What the crotch and the seat pull along.
            [138.0, 1.030, 62.0, 1.110, 0.0024, 0.013, 0.0],
            [148.0, 0.965, 60.0, 1.030, 0.0034, 0.014, 1.0],
            [148.0, 0.955, 72.0, 1.005, 0.0034, 0.014, -1.0],
            [-150.0, 0.960, -70.0, 1.010, 0.0044, 0.016, 0.0],
            [-160.0, 0.915, -90.0, 0.900, 0.0032, 0.016, 0.0],
        ],
    });
    let low = 0.050;
    let cloth: Field = {
        let pants = pants.clone();
        let near = b.skin.clone();
        field(move |p| {
            let d = pants.at(p);
            // The waistband lies on the hips.
            if p.y > top - 0.12 {
                meet(
                    d,
                    near.at(p) - 0.0090 - 0.05 * ss(top - 0.030, top - 0.12, p.y),
                    0.006,
                )
            } else {
                d
            }
        })
    };
    let w: Field = {
        let (cloth, pants) = (cloth.clone(), pants.clone());
        field(move |p| {
            let mut d = cloth(p);
            if d.abs() > 0.02 {
                return d;
            }
            let turn = pants.turn(p) * 0.085;
            // Seams down the sides, across the knee, and the fly; the hem.
            let side = turn.abs().max(p.y - top + 0.05).max(0.03 - p.x.abs());
            d += 0.0018 * bell(side.max(0.0) / 0.0026);
            let slant = 0.10 * (p.x.abs() - knee.x).abs();
            let dart = if p.z > 0.0 {
                (p.y - knee.y - 0.075 - slant)
                    .abs()
                    .min((p.y - knee.y + 0.070 + slant).abs())
            } else {
                1.0
            };
            d += 0.0018 * bell(dart / 0.0026);
            let fly = (p.x - 0.030 * (1.0 - ss(top - 0.13, top - 0.17, p.y)))
                .abs()
                .max(top - 0.17 - p.y)
                .max(-p.z);
            d += 0.0014 * bell(fly.max(0.0) / 0.0026);
            d - 0.0016 * ss(low + 0.026, low + 0.022, p.y)
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.25, low - 0.02, -0.19),
        Vec3::new(0.25, top + 0.02, 0.23),
        0.0024,
    );
    shell(&mut f, &w, 0.0070, move |p| (p.y - top).max(low - p.y));
    // The pockets: a bellows box and a flap over it.
    let place = move |p: Vec3| Vec2::new(pants.turn(p) * 0.110 + 0.004, p.y - (crotch.y - 0.105));
    let (on, own) = (place.clone(), w.clone());
    f.add(MAIN, 0.0015, move |p| {
        let q = on(p);
        let box_ = (q.x.abs() - 0.066 + 0.006 * bell(q.y / 0.03))
            .max(q.y.abs() - 0.074)
            .max(0.04 - p.x.abs());
        edge((own(p) - 0.0105).max(-0.003 - own(p)), box_, 0.0045)
    });
    let (on, own) = (place.clone(), w.clone());
    f.groove(0.0040, 0.0050, move |p| {
        let q = on(p);
        q.x.abs()
            .max(q.y.abs() - 0.066)
            .max(0.04 - p.x.abs())
            .max(0.004 - own(p))
    });
    let own = w.clone();
    f.add(MAIN, 0.0008, move |p| {
        let q = place(p);
        let flap = (q.x.abs() - 0.070)
            .max((q.y - 0.062 - 0.05 * q.x.abs()).abs() - 0.020)
            .max(0.04 - p.x.abs());
        edge((own(p) - 0.0150).max(-0.003 - own(p)), flap, 0.0028)
    });
    // The waistband, the belt through its loops, and a flat buckle.
    let own = w.clone();
    f.add(MAIN, 0.0015, move |p| {
        edge(
            (own(p) - 0.0022).max(-0.006 - own(p)),
            (p.y - top).max(top - 0.043 - p.y),
            0.0020,
        )
    });
    let own = w.clone();
    f.add(BELT, 0.0, move |p| {
        belt(own(p), p, p.y, [top - 0.037, top - 0.006], 0.0052)
    });
    let own = w.clone();
    f.add(MAIN, 0.0, move |p| {
        let a = p.z.atan2(p.x.abs()).to_degrees();
        let loops = [56.0f32, -8.0, -60.0]
            .iter()
            .map(|k| ((a - k).to_radians() * 0.15).abs())
            .fold(f32::MAX, f32::min);
        edge(
            (own(p) - 0.0076).max(-own(p)),
            (loops - 0.0065).max((p.y - top + 0.021).abs() - 0.0225),
            0.0018,
        )
    });
    let own = w.clone();
    f.add(METAL, 0.0, move |p| {
        let (x, y) = (p.x.abs(), (p.y - top + 0.0215).abs());
        let groove = 0.0016 * bell(x / 0.0022);
        edge(
            (own(p) - 0.0090 + groove).max(-own(p)),
            (x - 0.0250).max(y - 0.0175).max(-p.z),
            0.0040,
        )
    });
    vec![f]
}

/// A long skirt to the ankle, with a broad waistband and a border at its hem.
pub fn long_skirt(b: &Body) -> Vec<Form> {
    let (hip, low) = (b.hip(), 0.075);
    let top = hip + 0.140;
    let falls = skirt(
        b,
        &[
            (low, 0.290, 0.250),
            (0.45, 0.232, 0.190),
            (0.72, 0.196, 0.146),
            (hip, 0.176, 0.118),
        ],
        0.0060,
        10.0,
        0.0210,
    );
    let near = b.skin.clone();
    let w: Field = field(move |p| {
        let d = falls(p);
        let d = if p.y > top - 0.20 {
            meet(
                d,
                near.at(p) - 0.0095 - 0.05 * ss(top - 0.030, top - 0.20, p.y),
                0.006,
            )
        } else {
            d
        };
        // Three tucks sewn round above the border.
        let tuck = [0.074f32, 0.092, 0.110]
            .iter()
            .map(|h| bell((p.y - low - h) / 0.0050))
            .sum::<f32>();
        d - 0.0016 * tuck - 0.0010 * ss(low + 0.052, low + 0.048, p.y)
    });
    let mut f = Form::new(
        Vec3::new(-0.35, low - 0.02, -0.31),
        Vec3::new(0.35, top + 0.02, 0.32),
        0.0027,
    );
    shell(&mut f, &w, 0.0072, move |p| (p.y - top).max(low - p.y));
    f.paint(BELT, move |p| p.y - low - 0.050);
    let own = w.clone();
    f.add(BELT, 0.0015, move |p| {
        belt(own(p), p, p.y, [top - 0.052, top], 0.0034)
    });
    // Laced in front.
    for k in 0..3 {
        let y = top - 0.010 - 0.016 * k as f32;
        for turn in [-1.0f32, 1.0] {
            let line: Vec<Vec3> = (0..=6)
                .map(|i| {
                    let u = i as f32 / 6.0;
                    round(&w, turn * (u - 0.5) * 13.0, y - 0.016 * (u - 0.5), 0.0050)
                })
                .collect();
            f.add(METAL, 0.0, move |p| cord(&line, p) - 0.0022);
        }
    }
    vec![f]
}
