//! What people work and play in: a jersey, a bomber jacket, an apron, a
//! raincoat and a jumpsuit.

use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, Wrap, bell, from, keyed, ss};
use super::cloth::{
    Collar, Folds, Hang, LINING, MAIN, Neck, back, belt, buttons, collar, cord, fall, flutes,
    front, hang, shell, skirt,
};
use super::everyday::{Vee, cuffed, on_sleeve, room, turned};
use super::form::{Field, Form, edge, field, join};
use super::lower::Legs;
use super::overs::{METAL, hood, over_belt};

const TRIM: usize = 2;
const STRAP: usize = 3;

/// An eight, `high` metres high, below nought on it: the one number that is
/// the same on both halves of a chest.
fn eight(q: Vec2, high: f32) -> f32 {
    let ring = |y: f32, a: f32, b: f32| {
        let g = Vec2::new(q.x / a, (q.y - y) / b).length();
        ((g - 1.0) * a.min(b)).abs()
    };
    ring(high * 0.215, high * 0.185, high * 0.195).min(ring(
        -high * 0.195,
        high * 0.225,
        high * 0.215,
    )) - high * 0.075
}

/// A player's jersey: wide, a notched neck, short wide sleeves with two
/// stripes, panels down the sides and a number on the chest and the back.
pub fn jersey(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let line = b.arm.clone();
    let low = hip - 0.085;
    let long = line.elbow - 0.020;
    let w = hang(
        b,
        &Hang {
            lean: [0.04, 0.12, 0.08],
            hull: 0.97,
            low: low - hip,
            ease: vec![(-0.10, 0.030), (0.10, 0.024), (0.30, 0.018), (0.45, 0.011)],
            top: 0.0065,
            sleeve: vec![
                (0.0, 0.009, 0.020),
                (0.30, 0.013, 0.036),
                (1.0, 0.014, 0.040),
            ],
            least: vec![(0.080, 0.0285), (0.260, 0.0080)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0055);
    folds.falling(b, &w, 0.0070);
    let w = field(move |p| {
        let below = ss(hip + 0.16, low, p.y);
        w(p) - folds.at(p) - 0.0045 * below * flutes(p.x.atan2(p.z), 6.0)
    });
    let n = Neck::new(b, 0.004, [0.086, 0.084], 0.022);
    // The notch below the round of the neck.
    let foot = b.neck().y - 0.118;
    let open = move |p: Vec3| {
        let notch = if p.z > 0.0 {
            (0.62 * (p.y - foot) - p.x.abs()) * 0.85
        } else {
            -0.5
        };
        -join(-n.hole(p), -notch, 0.010)
    };
    let banded = {
        let w = w.clone();
        field(move |p| w(p) - 0.0018 * (1.0 - ss(0.013, 0.019, -open(p))))
    };
    let mut f = room(b, low - hip);
    let own = line.clone();
    shell(&mut f, &banded, 0.0070, move |p| {
        open(p).max(low - p.y).max(cuffed(&own, p, long))
    });
    f.paint(TRIM, move |p| -open(p) - 0.0160);
    let own = line.clone();
    f.paint(TRIM, move |p| match on_sleeve(&own, p, 0.20) {
        Some((down, _)) => {
            ((down - long + 0.040).abs() - 0.0085).min((down - long + 0.013).abs() - 0.0085)
        }
        None => 0.05,
    });
    f.paint(TRIM, move |p| {
        let side = (p.z + 0.004).abs() - 0.020 - 0.05 * (arm.y - 0.10 - p.y).max(0.0);
        side.max(p.y - arm.y + 0.085).max(0.10 - p.x.abs())
    });
    let on = arm.y - 0.165;
    f.paint(TRIM, move |p| {
        let (high, y) = if p.z > 0.0 {
            (0.165, on - 0.015)
        } else {
            (0.235, on)
        };
        eight(Vec2::new(p.x, p.y - y), high)
    });
    vec![f]
}

/// How a ribbed band stands: `turn` round it, so many ribs.
fn ribs(turn: f32, count: f32) -> f32 {
    0.0011 * (turn * count).cos()
}

/// A bomber jacket: full in the body and the sleeves, drawn in to ribbed
/// bands at the hip, the wrists and the neck, a zip half way up and a pocket on
/// the sleeve.
pub fn bomber(b: &Body) -> Vec<Form> {
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let (low, band) = (hip + 0.000, hip + 0.062);
    let cuff = line.wrist - 0.052;
    let w = hang(
        b,
        &Hang {
            lean: [0.02, 0.08, 0.05],
            hull: 0.98,
            low: -0.02,
            ease: vec![
                (0.0, 0.028),
                (0.058, 0.030),
                (0.110, 0.060),
                (0.20, 0.056),
                (0.34, 0.042),
                (0.47, 0.020),
            ],
            top: 0.0165,
            sleeve: vec![
                (0.0, 0.0190, 0.034),
                (0.35, 0.0220, 0.046),
                (0.70, 0.0220, 0.046),
                (0.86, 0.0200, 0.040),
                (0.915, 0.0140, 0.016),
                (1.0, 0.0125, 0.013),
            ],
            least: over_belt(b),
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0085);
    folds.sleeve(b, &w, 0.0110);
    folds.waist(b, &w, 0.0060);
    let vee = Vee {
        foot: hip + 0.300,
        top: neck.y + 0.02,
        wide: 0.056,
        bow: 0.75,
    };
    let n = Neck::new(b, 0.000, [0.074, 0.078], 0.040);
    let open = move |p: Vec3| n.hole(p).max(vee.open(p));
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, angle)) = on_sleeve(&line, p, 0.24) {
                let on = ss(cuff, cuff + 0.006, down);
                let gather = bell((down - cuff + 0.022) / 0.020);
                return d - on * ribs(angle, 20.0) - 0.0032 * gather * (angle * 9.0).cos();
            }
            let turn = p.x.atan2(p.z);
            let on = ss(band + 0.002, band - 0.004, p.y);
            d -= on * ribs(turn, 74.0);
            d -= 0.0036 * bell((p.y - band - 0.028) / 0.022) * flutes(turn, 15.0);
            // The zip draws both sides in.
            let near = if p.z > 0.0 { p.x.abs() } else { 1.0 };
            d += 0.0040 * bell(near / 0.010) * ss(vee.foot + 0.02, vee.foot, p.y);
            let off = -n.hole(p);
            let collar = if p.x.abs() < 0.16 && p.y > neck.y - 0.12 {
                ss(0.032, 0.028, off)
            } else {
                0.0
            };
            let round = p.x.atan2(p.z - neck.z);
            d - collar * (0.0022 + ribs(round, 46.0))
        })
    };
    let mut f = room(b, -0.02);
    {
        let line = line.clone();
        let long = line.wrist;
        shell(&mut f, &w, 0.0085, move |p| {
            open(p).max(low - p.y).max(cuffed(&line, p, long))
        });
    }
    {
        let line = line.clone();
        f.paint(TRIM, move |p| match on_sleeve(&line, p, 0.24) {
            Some((down, _)) => cuff - down,
            None => p.y - band,
        });
    }
    f.paint(METAL, move |p| {
        if p.z > 0.0 && p.y < vee.foot + 0.004 {
            p.x.abs() - 0.0052
        } else {
            0.05
        }
    });
    // The neck is a knitted band as well.
    f.paint(TRIM, move |p| {
        if p.x.abs() < 0.16 && p.y > neck.y - 0.12 {
            -n.hole(p) - 0.0300
        } else {
            0.05
        }
    });
    // A slanting welt on each side, and the zipped pocket on the left sleeve.
    let welt = [
        Vec3::new(0.105, hip + 0.200, 0.0),
        Vec3::new(0.148, hip + 0.105, 0.0),
    ];
    let own = w.clone();
    f.add(MAIN, 0.0012, move |p| {
        edge(
            (own(p) - 0.0042).max(-0.004 - own(p)),
            (cord(&welt, Vec3::new(p.x.abs(), p.y, 0.0)) - 0.0105).max(-p.z),
            0.0022,
        )
    });
    vec![f]
}

/// An apron with a bib: a strap round the neck, a broad pocket, and strings
/// that go round the waist and are tied in a bow behind.
pub fn apron(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let (waist, low) = (hip + 0.105, hip - 0.400);
    let upper = hang(
        b,
        &Hang {
            lean: [0.04, 0.12, 0.10],
            hull: 0.99,
            low: -0.08,
            ease: vec![(0.0, 0.030), (0.12, 0.021), (0.30, 0.021), (0.45, 0.018)],
            top: 0.0165,
            sleeve: vec![(0.0, 0.0180, 0.018)],
            least: over_belt(b),
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.232, 0.190),
            (low + 0.22, 0.214, 0.166),
            (hip, 0.196, 0.140),
        ],
        0.022,
        5.0,
        0.0110,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &upper, 0.0030);
    let w = field(move |p| {
        let below = ss(hip + 0.10, hip - 0.01, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            d += (upper(p) - folds.at(p)) * (1.0 - below);
        }
        if below > 0.0 {
            d += falls(p) * below;
        }
        // Drawn in under the strings.
        d - 0.0030 * bell((p.y - waist + 0.050) / 0.035) * (p.x.atan2(p.z) * 13.0).cos()
    });
    let top = arm.y - 0.085;
    // How far from the middle its edge runs: round the hips, and up the bib.
    let keep = move |p: Vec3| {
        let turn = p.x.abs().atan2(p.z);
        let skirt = (turn - 2.05) * 0.15;
        let bib = p.x.abs()
            - keyed(
                &[(waist - 0.02, 0.200), (waist + 0.070, 0.128), (top, 0.092)],
                p.y,
            );
        let bib = bib.max(-p.z + 0.01);
        let up = ss(waist - 0.03, waist + 0.02, p.y);
        (skirt + (bib - skirt) * up).max(p.y - top).max(low - p.y)
    };
    let mut f = Form::new(
        Vec3::new(-0.28, low - 0.03, -0.25),
        Vec3::new(0.28, neck.y + 0.12, 0.30),
        0.0025,
    );
    shell(&mut f, &w, 0.0060, keep);
    // A hem all round, in the second colour.
    f.paint(TRIM, move |p| (-keep(p) - 0.0105).max(-0.03 - keep(p)));
    // The strap round the neck: from the bib's corners up and round behind.
    let lies = {
        let (w, soft) = (w.clone(), b.flesh(true));
        field(move |p| join(w(p) - 0.0015, soft(p) - 0.0165, 0.012))
    };
    let strap: Vec<Vec3> = {
        let ends = [
            front(&lies, 0.084, top - 0.012, 0.0),
            front(&lies, 0.086, arm.y - 0.030, 0.0),
            fall(
                &lies,
                Vec3::new(0.086, neck.y + 0.12, neck.z + 0.020),
                Vec3::NEG_Y,
                0.0,
            ),
            fall(
                &lies,
                Vec3::new(0.078, neck.y + 0.12, neck.z - 0.032),
                Vec3::NEG_Y,
                0.0,
            ),
            back(&lies, 0.040, neck.y - 0.012, 0.0),
            back(&lies, 0.0, neck.y - 0.018, 0.0),
        ];
        (0..=40)
            .map(|i| super::cloth::laid(&lies, super::cloth::curve(&ends, i as f32 / 40.0), 0.0010))
            .collect()
    };
    let on = lies.clone();
    f.add(STRAP, 0.0010, move |p| {
        if p.y < top - 0.03 {
            return 0.05;
        }
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        edge(
            (on(p) - 0.0034).max(-0.0022 - on(p)),
            cord(&strap, q) - 0.0125,
            0.0020,
        )
    });
    // The strings, round and tied behind.
    let round = {
        let (w, soft) = (w.clone(), b.flesh(true));
        let least = over_belt(b);
        let least = from(&least, hip);
        field(move |p| {
            let bare = soft(p) - keyed(&least, p.y) - 0.002;
            let own = if keep(p) < 0.0 { w(p) } else { bare };
            own.min(bare)
        })
    };
    let own = round.clone();
    f.add(STRAP, 0.0012, move |p| {
        belt(
            own(p),
            p,
            p.y - 0.02 * p.z,
            [waist - 0.0125, waist + 0.0125],
            0.0052,
        )
    });
    let knot = back(&round, 0.0, waist, 0.004);
    f.add(STRAP, 0.0040, move |p| {
        let q = p - knot;
        let q = Vec3::new(q.x.abs(), q.y, q.z);
        let heart = (q / Vec3::new(1.0, 1.0, 0.8)).length() - 0.0150;
        // Two loops and two ends.
        let run = |from: Vec3, to: Vec3, wide: f32| {
            let d = to - from;
            let t = ((q - from).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let at = q - from - d * t;
            let half = wide * (0.45 + 0.55 * ss(0.0, 0.5, t));
            let flat = Vec3::new(at.x, (at.y.abs() - half).max(0.0), at.z);
            (flat.length() - 0.0042, t)
        };
        let (bow, t) = run(
            Vec3::new(0.008, 0.002, -0.004),
            Vec3::new(0.066, -0.016, -0.010),
            0.022,
        );
        let bow = bow - 0.0050 * ss(0.2, 0.6, t);
        let end = {
            let from = Vec3::new(0.006, -0.004, -0.004);
            let d = Vec3::new(0.034, -0.170, -0.012);
            let t = ((q - from).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let at = q - from - d * t;
            Vec3::new((at.x.abs() - 0.0085).max(0.0), at.y, at.z).length() - 0.0040
        };
        heart.min(bow).min(end)
    })
    .near(knot, 0.22);
    // One pocket across the lap, sewn through in the middle.
    let own = w.clone();
    let pocket = hip - 0.055;
    f.add(MAIN, 0.0015, move |p| {
        let q = Vec2::new(p.x.atan2(p.z) * 0.165, p.y - pocket);
        let bag = edge(q.x.abs() - 0.115, q.y.abs() - 0.072, 0.014);
        edge(
            (own(p) - 0.0052).max(-0.004 - own(p)),
            bag.max(-p.z),
            0.0026,
        )
    });
    let own = w.clone();
    f.paint(TRIM, move |p| {
        let q = Vec2::new(p.x.atan2(p.z) * 0.165, p.y - pocket);
        ((q.y - 0.063).abs() - 0.0085)
            .max(q.x.abs() - 0.118)
            .max(-p.z)
            .max(0.001 - own(p))
    });
    f.groove(0.0014, 0.0020, move |p| {
        p.x.abs().max((p.y - pocket).abs() - 0.070).max(-p.z)
    });
    vec![f]
}

/// A raincoat to the knee: cut like a bell, a flap over its buttons, big
/// pockets and a hood that lies down behind.
pub fn raincoat(b: &Body) -> Vec<Form> {
    let (hip, neck, arm) = (b.hip(), b.neck(), b.shoulder());
    let line = b.arm.clone();
    let low = hip - 0.385;
    let w = hang(
        b,
        &Hang {
            lean: [0.02, 0.04, 0.03],
            hull: 0.99,
            low: low - hip,
            ease: vec![
                (-0.40, 0.080),
                (-0.05, 0.060),
                (0.12, 0.048),
                (0.32, 0.034),
                (0.47, 0.020),
            ],
            top: 0.0170,
            sleeve: vec![
                (0.0, 0.0200, 0.034),
                (0.40, 0.0220, 0.042),
                (0.85, 0.0240, 0.044),
                (1.0, 0.0250, 0.042),
            ],
            least: [vec![(-0.45, 0.030)], over_belt(b)].concat(),
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.292, 0.246),
            (low + 0.20, 0.262, 0.212),
            (hip, 0.226, 0.172),
        ],
        0.030,
        6.0,
        0.0150,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0070);
    folds.sleeve(b, &w, 0.0080);
    let flap = move |p: Vec3| if p.z > 0.0 { p.x.abs() - 0.030 } else { 0.05 };
    let yoke = move |p: Vec3| {
        // A cape over the shoulders keeps the rain off the seams.
        arm.y - 0.130 + 0.030 * bell(p.x / 0.09) - p.y
    };
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let below = ss(hip + 0.14, hip - 0.02, p.y);
            let mut d = 0.0;
            if below < 1.0 {
                d += (w(p) - folds.at(p)) * (1.0 - below);
            }
            if below > 0.0 {
                d += falls(p) * below;
            }
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
                return d - 0.0030 * ss(0.002, -0.002, line.wrist - 0.050 - down);
            }
            d -= 0.0046 * ss(0.0015, -0.0020, flap(p)) * ss(neck.y - 0.02, neck.y - 0.05, p.y);
            d - 0.0042 * ss(0.0015, -0.0015, yoke(p)) * ss(0.030, 0.034, p.x.abs().max(-p.z))
        })
    };
    let n = Neck::new(b, 0.002, [0.090, 0.092], 0.034);
    let mut f = Form::new(
        Vec3::new(-0.74, low - 0.04, -0.36),
        Vec3::new(0.74, neck.y + 0.16, 0.38),
        0.0027,
    );
    {
        let line = line.clone();
        let long = line.wrist + 0.002;
        shell(&mut f, &w, 0.0085, move |p| {
            n.hole(p).max(low - p.y).max(cuffed(&line, p, long))
        });
    }
    let own = w.clone();
    f.add(MAIN, 0.0025, move |p| {
        let (x, y) = ((p.x.abs() - 0.130).abs(), p.y - hip + 0.085);
        let bag = edge(x - 0.066, y.abs() - 0.078, 0.016);
        edge(
            (own(p) - 0.0075).max(-0.004 - own(p)),
            bag.max(-p.z),
            0.0040,
        )
    });
    let own = w.clone();
    f.add(MAIN, 0.0010, move |p| {
        let (x, y) = ((p.x.abs() - 0.130).abs(), p.y - hip - 0.004);
        let own_flap = edge(x - 0.071, y.abs() - 0.025, 0.008);
        edge(
            (own(p) - 0.0125).max(-0.002 - own(p)),
            own_flap.max(-p.z),
            0.0028,
        )
    });
    hood(&mut f, &w, &n, 1.22);
    let on: Vec<Vec3> = [0.300, 0.190, 0.080, -0.030, -0.140]
        .iter()
        .map(|h| front(&w, 0.0, hip + h, 0.0))
        .collect();
    vec![f, buttons(&w, &on, 0.0095, METAL, false)]
}

/// The legs of a work suit.
fn legs(b: &Body, waist: f32, crotch: Vec2) -> Arc<Legs> {
    let (hip, knee, ankle) = (b.hip(), b.knee(), b.ankle());
    let bare = Wrap::of(&b.skin, 0.02, crotch.y + 0.16, true).drop(0.14);
    let hips = Wrap::of(&b.soft, crotch.y - 0.04, waist + 0.12, false)
        .ease(move |y, _| 0.020 + 0.004 * ss(hip + 0.02, crotch.y + 0.02, y))
        .tube(&[
            [crotch.y - 0.04, 0.0, 0.002, 0.190, 0.120],
            [crotch.y + 0.08, 0.0, 0.000, 0.186, 0.116],
        ])
        .span(0.10)
        .smooth(5);
    let eased = bare
        .clone()
        .ease(|_, w| 0.016 - 0.007 * (-w.x).max(0.0))
        .tube(&[
            [0.04, ankle.x + 0.004, ankle.z - 0.006, 0.070, 0.082],
            [0.20, ankle.x + 0.005, ankle.z - 0.004, 0.076, 0.088],
            [knee.y, knee.x + 0.007, knee.z - 0.016, 0.086, 0.098],
            [crotch.y - 0.04, knee.x + 0.002, 0.002, 0.094, 0.118],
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
    Arc::new(Legs {
        hips,
        leg,
        crotch,
        middle: Vec2::new(knee.x + 0.004, 0.0),
    })
}

/// Soft folds round the legs: turns in degrees from the outside, heights in
/// shares of the crotch's.
fn creases(folds: &mut Folds, base: &Field, legs: &Legs, high: f32) {
    let mid = legs.middle;
    for (a0, y0, a1, y1, deep, wide, side) in [
        (10.0f32, 0.200f32, 150.0f32, 0.155f32, 1.0f32, 0.018f32, 1i8),
        (20.0, 0.165, 165.0, 0.205, 1.0, 0.018, -1),
        (5.0, 0.280, 130.0, 0.250, 0.8, 0.016, 0),
        (-150.0, 0.185, -25.0, 0.150, 1.0, 0.017, 0),
        (-165.0, 0.665, -55.0, 0.620, 1.0, 0.017, 1),
        (-130.0, 0.610, -20.0, 0.655, 1.0, 0.017, -1),
        (-150.0, 0.960, -65.0, 1.015, 0.7, 0.016, 0),
        (150.0, 0.970, 60.0, 1.040, 0.6, 0.014, 0),
    ] {
        let line: Vec<Vec3> = (0..6)
            .map(|i| {
                let u = i as f32 / 5.0;
                let (s, c) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
                let out = Vec3::new(c, 0.0, s);
                let y = legs.crotch.y * (y0 + (y1 - y0) * u);
                let mut p = fall(base, Vec3::new(mid.x, y, mid.y) + out * 0.17, -out, 0.0);
                p.x = p.x.max(0.006);
                p
            })
            .collect();
        folds.add(&line, high * deep, wide, side);
    }
}

/// A mechanic's jumpsuit: one piece from the collar to the ankles, zipped down
/// the front, belted, its sleeves rolled up above the elbow.
pub fn jumpsuit(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let (waist, low) = (hip + 0.105, 0.052);
    let long = line.elbow - 0.030;
    let crotch = Vec2::new(0.010, b.crotch() - 0.030);
    let legs = legs(b, waist, crotch);
    let trunk = hang(
        b,
        &Hang {
            lean: [0.05, 0.14, 0.08],
            hull: 0.97,
            low: -0.05,
            ease: vec![
                (0.0, 0.026),
                (0.105, 0.022),
                (0.170, 0.036),
                (0.32, 0.026),
                (0.46, 0.015),
            ],
            top: 0.0120,
            sleeve: vec![
                (0.0, 0.0130, 0.024),
                (0.30, 0.0160, 0.032),
                (1.0, 0.0160, 0.030),
            ],
            least: vec![(0.0, 0.020), (0.30, 0.0150)],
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
    let mut folds = Folds::default();
    creases(&mut folds, &base, &legs, 0.0085);
    folds.pulls(b, &base, 0.0060);
    let vee = Vee {
        foot: arm.y - 0.120,
        top: neck.y - 0.01,
        wide: 0.050,
        bow: 0.80,
    };
    let near_waist = move |p: Vec3| p.y > waist - 0.14 && p.y < waist + 0.14;
    let w: Field = {
        let (line, legs) = (line.clone(), legs.clone());
        field(move |p| {
            let mut d = base(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, _)) = on_sleeve(&line, p, 0.20) {
                // The roll, in two turns.
                let on = down - long + 0.046;
                return d - 0.0060 * ss(-0.002, 0.003, on) - 0.0030 * bell((on - 0.034) / 0.010);
            }
            if near_waist(p) {
                let off = (p.y - waist).abs();
                d -= 0.0040
                    * bell((off - 0.046) / 0.030)
                    * flutes(p.x.atan2(p.z), 11.0)
                    * ss(0.018, 0.030, off);
            }
            // A seam down the outside of each leg, and the flap over the zip.
            let side = (legs.turn(p) * 0.085)
                .abs()
                .max(p.y - waist + 0.05)
                .max(0.03 - p.x.abs());
            d += 0.0016 * bell(side.max(0.0) / 0.0026);
            if p.z > 0.0 && p.y > crotch.y + 0.055 {
                d -= 0.0030 * ss(0.0215, 0.0185, p.x.abs());
                d += 0.0022 * bell(p.x / 0.0040);
            }
            d
        })
    };
    let n = Neck::new(b, 0.0, [0.084, 0.090], 0.034);
    let mut f = Form::new(
        Vec3::new(-0.52, low - 0.03, -0.24),
        Vec3::new(0.52, neck.y + 0.14, 0.28),
        0.0026,
    );
    {
        let line = line.clone();
        shell(&mut f, &w, 0.0075, move |p| {
            n.hole(p)
                .max(vee.open(p))
                .max(low - p.y)
                .max(cuffed(&line, p, long))
        });
    }
    {
        let line = line.clone();
        f.paint(LINING, move |p| match on_sleeve(&line, p, 0.20) {
            Some((down, _)) => long - 0.046 - down,
            None => 0.05,
        });
    }
    f.paint(METAL, move |p| {
        if p.z > 0.0 && p.y > crotch.y + 0.075 && p.y < vee.foot + 0.004 {
            p.x.abs() - 0.0044
        } else {
            0.05
        }
    });
    let own = w.clone();
    f.add(TRIM, 0.0012, move |p| {
        belt(own(p), p, p.y, [waist - 0.0195, waist + 0.0195], 0.0058)
    });
    let own = w.clone();
    f.add(METAL, 0.0, move |p| {
        let q = Vec2::new(p.x.abs(), (p.y - waist).abs());
        edge(
            (own(p) - 0.0105).max(0.001 - own(p)),
            edge(q.x - 0.026, q.y - 0.0235, 0.005).max(-p.z),
            0.0020,
        )
    });
    // Two pockets on the breast and one on each thigh.
    for (x0, y0, half) in [
        (0.088, arm.y - 0.155, Vec2::new(0.043, 0.047)),
        (0.142, crotch.y - 0.120, Vec2::new(0.052, 0.074)),
    ] {
        let own = w.clone();
        f.add(MAIN, 0.0012, move |p| {
            let bag = edge(
                (p.x.abs() - x0).abs() - half.x,
                (p.y - y0).abs() - half.y,
                0.010,
            );
            edge(
                (own(p) - 0.0048).max(-0.004 - own(p)),
                bag.max(-p.z),
                0.0024,
            )
        });
        let own = w.clone();
        f.add(MAIN, 0.0008, move |p| {
            let y = p.y - y0 - half.y + 0.008;
            let flap = edge(
                (p.x.abs() - x0).abs() - half.x - 0.003,
                y.abs() - 0.017,
                0.006,
            );
            edge(
                (own(p) - 0.0085).max(-0.002 - own(p)),
                flap.max(-p.z),
                0.0022,
            )
        });
    }
    let tip = front(&w, 0.092, neck.y - 0.072, 0.0);
    let turned = turned(&w, &n, 0.040, tip);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 46.0,
            stand: [0.020, 0.004],
            fall: &turned,
            thick: 0.0034,
            region: MAIN,
        },
    );
    vec![f]
}
