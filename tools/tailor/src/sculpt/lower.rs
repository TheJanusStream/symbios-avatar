//! More for the legs: wide trousers, dungarees, a pleated skirt and a kilt.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, Wrap, bell, keyed, ss};
use super::cloth::{
    Folds, Hang, LINING, MAIN, back, belt, buttons, cord, front, hang, round, shell, skirt,
};
use super::form::{Field, Form, edge, field, join, meet};
use super::overs::METAL;

/// The third part: a band, a belt, or what the buttons are of.
const TRIM: usize = 2;

/// Trousers as cloth: over both hips above the crotch, round each leg below
/// it, with folds that stand so high at a turn round the leg and a height.
pub struct Legs {
    pub hips: Wrap,
    pub leg: Wrap,
    /// How far forward the crotch lies, and how high.
    pub crotch: Vec2,
    /// The middle of a leg, across and along.
    pub middle: Vec2,
}

impl Legs {
    /// Which way out of the leg a place lies: nought outside, a quarter in front.
    pub fn turn(&self, p: Vec3) -> f32 {
        (p.z - self.middle.y).atan2(p.x.abs() - self.middle.x)
    }
    pub fn at(&self, p: Vec3) -> f32 {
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
        d
    }
}

/// Cloth drawn in to a waistband that ends at `top` and lies `off` the skin,
/// over so much height below it.
pub fn banded(b: &Body, w: Field, top: f32, off: f32, over: f32) -> Field {
    let near = b.skin.clone();
    field(move |p| {
        let d = w(p);
        if p.y > top - over {
            let band = near.at(p) - off - 0.09 * ss(top - 0.045, top - over, p.y);
            meet(d, band, 0.006)
        } else {
            d
        }
    })
}

/// Wide trousers from a high waist: a broad band with two rows of buttons, a
/// pleat over each hip, and legs that fall straight and swing.
pub fn wide(b: &Body) -> Vec<Form> {
    let hip = b.hip();
    let (top, low) = (hip + 0.150, 0.012);
    let crotch = Vec2::new(0.010, b.crotch() - 0.030);
    let knee = b.knee();
    let bare = Wrap::of(&b.skin, 0.0, crotch.y + 0.16, true).drop(0.14);
    let hips = Wrap::of(&b.soft, crotch.y - 0.04, top + 0.05, false)
        .ease(move |y, _| 0.0065 + 0.0125 * ss(hip + 0.06, crotch.y + 0.02, y))
        // Over the seat it is as wide as both legs below it.
        .tube(&[
            [crotch.y - 0.04, 0.0, -0.004, 0.192, 0.128],
            [crotch.y + 0.06, 0.0, -0.004, 0.186, 0.124],
            [hip, 0.0, -0.004, 0.172, 0.112],
        ])
        .span(0.20)
        .smooth(5);
    let leg = bare
        .clone()
        .ease(|_, w| 0.012 - 0.005 * (-w.x).max(0.0))
        .tube(&[
            [0.0, 0.134, 0.006, 0.130, 0.156],
            [0.20, 0.118, 0.004, 0.114, 0.142],
            [knee.y, 0.103, 0.000, 0.099, 0.131],
            [crotch.y - 0.02, 0.097, -0.004, 0.094, 0.127],
        ])
        .smooth(8)
        .meets(&hips, crotch.y - 0.24, crotch.y - 0.025)
        .over(&bare, 0.008)
        .smooth(2);
    let legs = Arc::new(Legs {
        hips,
        leg,
        crotch,
        middle: Vec2::new(0.108, 0.010),
    });
    let falls: Field = {
        let legs = legs.clone();
        field(move |p| {
            let d = legs.at(p);
            if d.abs() > 0.04 {
                return d;
            }
            // The legs open in a few deep folds, one of them the crease that is
            // pressed down the front.
            let open = ss(crotch.y + 0.02, 0.10, p.y);
            let a = legs.turn(p);
            let inner = ss(-0.95, -0.55, a.cos());
            let wave = |at: f32, wide: f32| {
                let off = (a - at.to_radians() + PI).rem_euclid(TAU) - PI;
                bell(off / wide)
            };
            let folds = wave(88.0, 0.26)
                + 0.9 * wave(24.0, 0.24)
                + 0.8 * wave(-30.0, 0.24)
                + 0.9 * wave(-88.0, 0.27)
                - 0.8 * wave(56.0, 0.22)
                - 0.8 * wave(-4.0, 0.22)
                - 0.8 * wave(-59.0, 0.22);
            d - 0.0130 * folds * open * inner
        })
    };
    let falls = banded(b, falls, top, 0.0095, 0.20);
    let mut folds = Folds::default();
    for (x0, x1, high) in [(0.050, 0.080, 0.0070), (0.086, 0.104, 0.0055)] {
        let line: Vec<Vec3> = (0..6)
            .map(|i| {
                let u = i as f32 / 5.0;
                front(&falls, x0 + (x1 - x0) * u, top - 0.052 - 0.34 * u, 0.0)
            })
            .collect();
        folds.add(&line, high, 0.012, 0);
    }
    let line: Vec<Vec3> = (0..6)
        .map(|i| {
            let u = i as f32 / 5.0;
            back(&falls, 0.055 + 0.020 * u, top - 0.052 - 0.34 * u, 0.0)
        })
        .collect();
    folds.add(&line, 0.0055, 0.013, 0);
    let w: Field = field(move |p| {
        let mut d = falls(p) - folds.at(p);
        if d.abs() > 0.02 {
            return d;
        }
        let turn = legs.turn(p) * 0.11;
        let side = turn.abs().max(p.y - top + 0.06).max(0.03 - p.x.abs());
        d += 0.0018 * bell(side.max(0.0) / 0.0028);
        d - 0.0016 * ss(low + 0.038, low + 0.034, p.y)
    });
    let mut f = Form::new(
        Vec3::new(-0.31, low - 0.02, -0.21),
        Vec3::new(0.31, top + 0.02, 0.24),
        0.0026,
    );
    shell(&mut f, &w, 0.0070, move |p| (p.y - top).max(low - p.y));
    let own = w.clone();
    f.add(MAIN, 0.0015, move |p| {
        belt(own(p), p, p.y, [top - 0.058, top], 0.0032)
    });
    let at: Vec<Vec3> = [0.014, 0.044, 0.092]
        .iter()
        .map(|down| {
            let y = top - down;
            front(&w, 0.036, y, if *down < 0.05 { 0.0032 } else { 0.0 })
        })
        .collect();
    vec![f, buttons(&w, &at, 0.0085, TRIM, true)]
}

/// Dungarees: straight legs with a turn-up, a bib with its pocket, and straps
/// that meet between the shoulder blades.
pub fn dungarees(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let waist = hip + 0.105;
    let low = 0.062;
    let crotch = Vec2::new(0.010, b.crotch() - 0.026);
    let (knee, ankle) = (b.knee(), b.ankle());
    let bare = Wrap::of(&b.skin, 0.02, crotch.y + 0.16, true).drop(0.14);
    let hips = Wrap::of(&b.soft, crotch.y - 0.04, waist + 0.12, false)
        .ease(move |y, _| 0.018 + 0.004 * ss(hip + 0.02, crotch.y + 0.02, y))
        .tube(&[
            [crotch.y - 0.04, 0.0, 0.002, 0.190, 0.120],
            [crotch.y + 0.08, 0.0, 0.000, 0.186, 0.116],
        ])
        .span(0.10)
        .smooth(5);
    let eased = bare
        .clone()
        .ease(|_, w| 0.015 - 0.007 * (-w.x).max(0.0))
        .tube(&[
            [0.04, ankle.x + 0.004, ankle.z - 0.006, 0.074, 0.084],
            [0.20, ankle.x + 0.005, ankle.z - 0.004, 0.077, 0.088],
            [knee.y, knee.x + 0.007, knee.z - 0.016, 0.084, 0.096],
            [crotch.y - 0.04, knee.x + 0.002, 0.002, 0.093, 0.118],
            [crotch.y + 0.15, knee.x - 0.002, 0.000, 0.091, 0.116],
        ]);
    let leg = eased
        .clone()
        .span(0.20)
        .inside(&eased)
        .smooth(8)
        .meets(&hips, crotch.y - 0.15, crotch.y - 0.025)
        .over(&bare, 0.008)
        .smooth(2);
    let legs = Arc::new(Legs {
        hips,
        leg,
        crotch,
        middle: Vec2::new(knee.x + 0.004, 0.0),
    });
    let trunk = hang(
        b,
        &Hang {
            lean: [0.10, 0.20, 0.12],
            hull: 0.97,
            low: -0.05,
            ease: vec![(0.0, 0.022), (0.12, 0.021), (0.30, 0.022), (0.45, 0.018)],
            top: 0.0165,
            sleeve: vec![(0.0, 0.0170, 0.017)],
            least: vec![(0.0, 0.020), (0.30, 0.0180)],
        },
    );
    let base: Field = {
        let legs = legs.clone();
        field(move |p| {
            let up = ss(waist - 0.055, waist + 0.045, p.y);
            let mut d = 0.0;
            if up < 1.0 {
                d += legs.at(p) * (1.0 - up);
            }
            if up > 0.0 {
                d += trunk(p) * up;
            }
            d
        })
    };
    // The folds of heavy cloth: above the turn-up, behind the knee, under the
    // seat and across the lap.
    let mut folds = Folds::default();
    let mid = legs.middle;
    let on = {
        let base = base.clone();
        move |turn: f32, y: f32| {
            let (s, c) = turn.to_radians().sin_cos();
            let out = Vec3::new(c, 0.0, s);
            super::cloth::fall(&base, Vec3::new(mid.x, y, mid.y) + out * 0.17, -out, 0.0)
        }
    };
    let h = crotch.y;
    for (a0, y0, a1, y1, high, wide, side) in [
        (
            10.0f32, 0.260f32, 150.0f32, 0.215f32, 0.0080f32, 0.019f32, 1i8,
        ),
        (20.0, 0.225, 165.0, 0.270, 0.0075, 0.019, -1),
        (5.0, 0.330, 130.0, 0.300, 0.0060, 0.016, 0),
        (-150.0, 0.235, -25.0, 0.205, 0.0080, 0.017, 0),
        (-165.0, 0.665, -55.0, 0.620, 0.0075, 0.017, 1),
        (-130.0, 0.610, -20.0, 0.655, 0.0075, 0.017, -1),
        (-150.0, 0.960, -65.0, 1.015, 0.0050, 0.016, 0),
        (150.0, 0.970, 60.0, 1.040, 0.0042, 0.014, 0),
    ] {
        let line: Vec<Vec3> = (0..6)
            .map(|i| {
                let u = i as f32 / 5.0;
                let turn = a0 + (a1 - a0) * u;
                let mut p = on(turn, h * (y0 + (y1 - y0) * u));
                p.x = p.x.max(0.006);
                p
            })
            .collect();
        folds.add(&line, high, wide, side);
    }
    // The bib's half width, by height, and where a strap runs on from it.
    let (bib, blade) = (arm.y - 0.135, arm.y - 0.165);
    let breast = [(waist, 0.150), (waist + 0.055, 0.118), (bib, 0.088)];
    let strap = move |p: Vec3| {
        let x = p.x.abs();
        if p.z > 0.0 {
            (x - 0.074).abs() - 0.0165
        } else {
            let run = keyed(
                &[(waist + 0.10, 0.0), (blade, 0.012), (arm.y + 0.01, 0.080)],
                p.y,
            );
            // Aslant across the back a strap is as wide as it is over the shoulder.
            (x - run).abs() - 0.0195
        }
    };
    // Below nought where there is cloth above the waist.
    let keep = move |p: Vec3| -> f32 {
        let x = p.x.abs();
        if p.y < waist - 0.01 {
            return -0.05;
        }
        let panel = if p.z > 0.0 {
            (x - keyed(&breast, p.y)).max(p.y - bib)
        } else {
            let high = waist + 0.105 - 0.62 * x;
            p.y - high.max(waist)
        };
        // At the sides it ends in a curve below the arm.
        let side = p.y - waist - 0.004;
        join(panel.min(side), strap(p).max(waist - p.y), 0.004).max(p.x.abs() - 0.21)
    };
    let w: Field = {
        let legs = legs.clone();
        field(move |p| {
            let mut d = base(p) - folds.at(p);
            if d.abs() > 0.02 {
                return d;
            }
            let turn = legs.turn(p) * 0.085;
            let side = turn.abs().max(p.y - waist + 0.05).max(0.03 - p.x.abs());
            d += 0.0018 * bell(side.max(0.0) / 0.0026);
            // The line round the waist, and one along the edge of the bib.
            d += 0.0016 * bell((p.y - waist + 0.034) / 0.0026);
            if p.y > waist + 0.01 {
                d += 0.0012 * bell((keep(p) + 0.0070) / 0.0022);
            }
            d
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.26, low - 0.03, -0.22),
        Vec3::new(0.26, arm.y + 0.10, 0.25),
        0.0025,
    );
    shell(&mut f, &w, 0.0068, move |p| {
        keep(p).max(low - p.y).max(p.x.abs() - 0.26)
    });
    // The turn-up shows the wrong side of the cloth.
    let own = w.clone();
    f.add(LINING, 0.0008, move |p| {
        edge(
            (own(p) - 0.0062).max(-0.005 - own(p)),
            (p.y - low - 0.052).max(low - 0.004 - p.y),
            0.0030,
        )
    });
    // The waistband, the pocket on the bib, and two behind.
    let own = w.clone();
    f.add(MAIN, 0.0015, move |p| {
        belt(own(p), p, p.y, [waist - 0.032, waist + 0.006], 0.0024)
    });
    let own = w.clone();
    let mid_bib = (waist + 0.030 + bib) * 0.5;
    f.add(MAIN, 0.0010, move |p| {
        let (x, y) = (p.x.abs(), p.y - mid_bib);
        let foot = (-0.052 + 0.22 * (x - 0.02).max(0.0) - y).max(y - 0.046);
        edge(
            (own(p) - 0.0042).max(-0.004 - own(p)),
            (x - 0.058).max(foot).max(-p.z),
            0.0022,
        )
    });
    let own = w.clone();
    f.groove(0.0016, 0.0020, move |p| {
        let y = p.y - mid_bib - 0.032;
        y.abs()
            .max(p.x.abs() - 0.058)
            .max(-p.z)
            .max(own(p) - 0.010)
            .max(-0.002 - own(p))
    });
    let own = w.clone();
    let seat = hip - 0.035;
    f.add(MAIN, 0.0010, move |p| {
        let (x, y) = (p.x.abs() - 0.074, p.y - seat);
        let foot = (-0.062 + 0.30 * x.abs() - y).max(y - 0.056);
        edge(
            (own(p) - 0.0036).max(-0.004 - own(p)),
            (x.abs() - 0.050).max(foot).max(p.z),
            0.0022,
        )
    });
    // Where the straps are hooked to the bib: a slide and a button of brass.
    let hook = front(&w, 0.074, bib - 0.016, 0.0);
    let own = w.clone();
    f.add(METAL, 0.0, move |p| {
        let (x, y) = (p.x.abs() - 0.074, p.y - hook.y - 0.020);
        let hole = (x.abs() - 0.0135).max((y.abs() - 0.0075).abs() - 0.0035);
        edge(
            (own(p) - 0.0060).max(0.0005 - own(p)),
            (x.abs() - 0.0215)
                .max(y.abs() - 0.0150)
                .max(-hole)
                .max(-p.z),
            0.0018,
        )
    });
    let side: Vec<Vec3> = [0.012, 0.040]
        .iter()
        .map(|down| round(&w, 84.0, waist - down, 0.0010))
        .collect();
    vec![
        f,
        buttons(&w, &[hook], 0.0105, METAL, true),
        buttons(&w, &side, 0.0085, METAL, true),
    ]
}

/// Where round an oval skirt a place lies: 0 in front, 1 behind.
pub fn turned(p: Vec3, x: f32, z: f32) -> f32 {
    (p.x.abs() / x).atan2((p.z - 0.004) / z) / PI
}

/// How high the cloth stands across a pleat that is pressed to one side, from
/// its hidden fold at 0 to its edge.
pub fn knife(t: f32) -> f32 {
    if t < 0.74 {
        ss(-0.10, 0.80, t)
    } else {
        ss(-0.10, 0.80, 0.74) * (1.0 - ss(0.74, 1.0, t))
    }
}

/// Cloth `d` metres off that stands as high as `high` says at `s` round it:
/// the distance to it, however steep a pleat's side is. A turn of one in `s`
/// is so many metres `long`.
pub fn raised(d: f32, s: f32, long: f32, high: impl Fn(f32) -> f32) -> f32 {
    const E: f32 = 0.01;
    let steep = (high(s + E) - high(s - E)) / (2.0 * E * long);
    (d - high(s)) / 1.0f32.hypot(steep)
}

/// A pleated skirt to the knee: a yoke over the hips, and below it pressed
/// pleats that open to the hem.
pub fn pleated(b: &Body) -> Vec<Form> {
    const PLEATS: f32 = 7.5;
    let hip = b.hip();
    let (top, low) = (hip + 0.135, b.knee().y + 0.020);
    let yoke = hip - 0.010;
    let falls = skirt(
        b,
        &[
            (low, 0.262, 0.220),
            (0.62, 0.226, 0.182),
            (0.75, 0.196, 0.148),
            (hip, 0.176, 0.120),
        ],
        0.0065,
        1.0,
        0.0,
    );
    let falls = banded(b, falls, top, 0.0095, 0.20);
    let w: Field = field(move |p| {
        let d = falls(p);
        if d.abs() > 0.05 {
            return d;
        }
        let open = ss(yoke + 0.012, yoke - 0.05, p.y) * 0.35 + 0.65 * ss(yoke, low, p.y);
        let s = turned(p, 0.225, 0.180) * PLEATS;
        // In the middle of the front lies the back of a pleat.
        let fold = |s: f32| {
            let s = s.abs();
            if s < 0.24 {
                1.0
            } else {
                knife((s + 0.5).rem_euclid(1.0))
            }
        };
        let stitched = 0.0016 * bell((p.y - yoke) / 0.0030);
        raised(d, s, 0.66 / PLEATS, |s| 0.0230 * open * (fold(s) - 0.55)) + stitched
    });
    let mut f = Form::new(
        Vec3::new(-0.32, low - 0.03, -0.28),
        Vec3::new(0.32, top + 0.02, 0.29),
        0.0026,
    );
    shell(&mut f, &w, 0.0068, move |p| (p.y - top).max(low - p.y));
    // A line of the second colour above the hem, as on a school's skirt.
    f.paint(TRIM, move |p| (p.y - low - 0.038).abs() - 0.0075);
    let own = w.clone();
    f.add(MAIN, 0.0015, move |p| {
        belt(own(p), p, p.y, [top - 0.040, top], 0.0032)
    });
    let at: Vec<Vec3> = [0.020]
        .iter()
        .map(|down| round(&w, 76.0, top - down, 0.0032))
        .collect();
    vec![f, buttons(&w, &at, 0.0090, METAL, true)]
}

/// A kilt: a flat apron in front, deep pleats behind, a check woven through
/// it, a broad belt and a pouch on a chain.
pub fn kilt(b: &Body) -> Vec<Form> {
    /// The parts of its check: the band, and where two bands cross; then the
    /// thin line, and the leather.
    const DARK: usize = 1;
    const CROSS: usize = 2;
    const LINE: usize = 3;
    const HIDE: usize = METAL;
    const PIN: usize = 5;
    const PLEATS: f32 = 6.0;
    /// How far round the apron reaches, as [`turned`] counts.
    const APRON: f32 = 0.33;
    let hip = b.hip();
    let (top, low) = (hip + 0.095, b.knee().y + 0.012);
    let falls = skirt(
        b,
        &[
            (low, 0.236, 0.204),
            (0.66, 0.212, 0.172),
            (0.80, 0.196, 0.150),
            (hip, 0.186, 0.132),
        ],
        0.0080,
        1.0,
        0.0,
    );
    let falls = banded(b, falls, top, 0.0100, 0.18);
    let way = move |p: Vec3| turned(p, 0.215, 0.175);
    let w: Field = field(move |p| {
        let d = falls(p);
        if d.abs() > 0.05 {
            return d;
        }
        let s = way(p);
        let open = 0.30 * ss(hip + 0.02, hip - 0.05, p.y) + 0.70 * ss(hip - 0.02, low, p.y);
        let fold = |run: f32| {
            if run < 0.0 {
                1.0
            } else {
                knife((run + 0.74).rem_euclid(1.0))
            }
        };
        let run = (s - APRON) / (1.0 - APRON) * PLEATS;
        // The edge of the apron stands proud of the pleats beside it.
        let long = 0.62 * (1.0 - APRON) / PLEATS;
        raised(d, run, long, |run| {
            0.0210 * open * (fold(run) - 0.55) + 0.0035 * ss(0.10, -0.10, run)
        })
    });
    let mut f = Form::new(
        Vec3::new(-0.30, low - 0.03, -0.27),
        Vec3::new(0.30, top + 0.02, 0.29),
        0.0026,
    );
    shell(&mut f, &w, 0.0072, move |p| (p.y - top).max(low - p.y));
    // The check, along the cloth: bands and lines both ways.
    let across = move |p: Vec3| way(p) * 0.62;
    let band = |x: f32| ((x / 0.104).rem_euclid(1.0) - 0.5).abs() * 0.104 - 0.0245;
    let thin = |x: f32| ((x / 0.104 + 0.5).rem_euclid(1.0) - 0.5).abs() * 0.104 - 0.0032;
    let up = move |p: Vec3| p.y - low;
    f.paint(DARK, move |p| band(across(p)).min(band(up(p))));
    f.paint(CROSS, move |p| band(across(p)).max(band(up(p))));
    f.paint(LINE, move |p| thin(across(p)).min(thin(up(p))));
    let own = w.clone();
    f.paint(DARK, move |p| own(p) + 0.0045);
    // The belt and its buckle.
    let own = w.clone();
    f.add(HIDE, 0.0, move |p| {
        belt(own(p), p, p.y, [top - 0.046, top + 0.001], 0.0050)
    });
    let own = w.clone();
    f.add(PIN, 0.0, move |p| {
        let (x, y) = (p.x.abs(), (p.y - top + 0.0225).abs());
        let hole = (x - 0.0200).max(y - 0.0125);
        edge(
            (own(p) - 0.0088).max(-own(p)),
            (x - 0.0290).max(y - 0.0215).max(-hole).max(-p.z),
            0.0030,
        )
    });
    // The pouch: a flap over a purse, three tassels, and its chain.
    let c = front(&w, 0.0, hip - 0.085, 0.019);
    let purse = move |p: Vec3| {
        let q = p - c;
        let (x, y) = (q.x.abs(), q.y);
        let round = Vec2::new(
            x / 0.078,
            (y + 0.004) / if y > -0.004 { 0.064 } else { 0.098 },
        );
        ((round.length() - 1.0) * 0.070, q.z)
    };
    f.add(HIDE, 0.0, move |p| {
        let (rim, z) = purse(p);
        let full = 0.021 * (1.0 - ss(-0.050, 0.0, rim) * 0.75);
        edge(z.abs() - full, rim, 0.0060)
    })
    .near(c, 0.13);
    f.add(PIN, 0.0, move |p| {
        // The rim of the flap, which is metal.
        let (rim, z) = purse(p);
        let y = p.y - c.y;
        let arc = (y + 0.004 + 9.0 * p.x * p.x).abs() - 0.0035;
        let lip = (rim + 0.004).abs() - 0.0040;
        let shape = arc.max(rim).min(lip.max(-0.004 - y));
        edge((z - 0.0235).max(-0.004 - z), shape, 0.0018)
    })
    .near(c, 0.13);
    for x in [-0.030f32, 0.0, 0.030] {
        let hang = c + Vec3::new(x, -0.040, 0.0215);
        f.add(HIDE, 0.0, move |p| {
            let q = p - hang;
            let r = 0.0048 + 0.0040 * ss(0.0, -0.046, q.y);
            edge((q.x.hypot(q.z) - r) * 0.9, (q.y).max(-0.046 - q.y), 0.0020)
        })
        .near(hang, 0.07);
        f.add(PIN, 0.0, move |p| {
            let q = p - hang;
            edge(q.x.hypot(q.z) - 0.0070, q.y.abs() - 0.0055, 0.0020)
        })
        .near(hang, 0.03);
    }
    let chain: Vec<Vec3> = (0..=14)
        .map(|i| {
            let u = i as f32 / 14.0;
            let a = 0.058 + 0.105 * u;
            let y = c.y + 0.030 + (top - 0.046 - c.y - 0.030) * u.powf(1.3);
            let turn = (a / 0.19 * FRAC_PI_2).to_degrees();
            round(&w, turn * 0.92, y, 0.0035)
        })
        .collect();
    f.add(PIN, 0.0, move |p| {
        let links = 0.0008 * ((p.x.abs() + p.y) / 0.0085 * TAU).cos();
        cord(&chain, Vec3::new(p.x.abs(), p.y, p.z)) - 0.0034 - links
    });
    vec![f]
}
