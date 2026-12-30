//! Clothes of courts, temples and battlefields: a toga, a hanbok, a cheongsam,
//! a caftan and a harness of plate.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::body::{Body, bell, ss};
use super::cloth::{
    Folds, Hang, LINING, MAIN, Neck, back, buttons, cord, fall, front, hang, shell, skirt,
};
use super::everyday::{cuffed, on_sleeve, throat};
use super::form::{Field, Form, edge, field, join, meet};
use super::overs::over_belt;

const TRIM: usize = 2;
const FOURTH: usize = 3;

/// A toga: a long wrap of wool, its purple border running down the front, one
/// end thrown over the left shoulder and the bulk of it gathered across the
/// lap. The right shoulder is left free.
pub fn toga(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let (waist, low) = (hip + 0.130, 0.115);
    let upper = hang(
        b,
        &Hang {
            lean: [0.06, 0.16, 0.12],
            hull: 0.95,
            low: -0.06,
            ease: vec![(0.0, 0.034), (0.14, 0.026), (0.30, 0.0240), (0.45, 0.018)],
            top: 0.0160,
            sleeve: vec![(0.0, 0.0160, 0.0200)],
            least: over_belt(b),
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.262, 0.226),
            (0.45, 0.240, 0.196),
            (0.75, 0.222, 0.170),
            (hip, 0.208, 0.152),
        ],
        0.018,
        7.0,
        0.0150,
    );
    // Its upper edge runs down to under the arms on both sides: what goes over
    // the left shoulder is a cloth of its own.
    let top = move |p: Vec3| arm.y - 0.112 - 1.1 * p.x * p.x;
    let w = field(move |p| {
        let below = ss(waist + 0.02, waist - 0.12, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            d += upper(p) * (1.0 - below);
        }
        if below > 0.0 {
            d += falls(p) * below;
        }
        if p.y > waist - 0.10 {
            // Drawn up to the shoulder it lies in folds that fan out from it.
            let from = Vec2::new(p.x - arm.x + 0.04, p.y - arm.y - 0.16);
            let run = (from.x.atan2(-from.y) * 21.0).cos();
            d -= 0.0035 * run * ss(waist - 0.10, waist + 0.02, p.y);
        }
        // Great curves that hang from hip to hip, one below the other.
        if p.z > 0.0 {
            let sag = p.y - hip - 2.6 * p.x * p.x;
            let fold = (sag * 58.0 + 0.8 * (sag * 17.0).sin()).cos();
            d -= 0.0110 * fold * bell((p.y - hip + 0.06) / 0.21) * ss(0.0, 0.06, p.z);
        }
        d
    });
    let mut f = Form::new(
        Vec3::new(-0.34, low - 0.03, -0.31),
        Vec3::new(0.34, arm.y + 0.06, 0.33),
        0.0028,
    );
    shell(&mut f, &w, 0.0080, move |p| {
        (p.y - top(p))
            .max(low - 0.02 * (p.x * 9.0).sin() - p.y)
            .max(p.x.abs() - 0.27)
    });
    f.paint(TRIM, move |p| p.y - low - 0.052);
    // The roll of cloth across the breast, from under the right arm.
    let own = w.clone();
    f.add(MAIN, 0.0100, move |p| {
        let along = (p.y - top(p) + 0.018) * 0.92;
        let thick = 0.0125 + 0.0022 * (p.x * 46.0 + along * 90.0).sin();
        (Vec2::new(along * 0.72, own(p) - 0.0020).length() - thick).max(p.x.abs() - 0.150)
    });

    // Over the left shoulder: a broad fold down the front to the shin and down
    // the back to the knee, on the left alone.
    let over = {
        let w = w.clone();
        let skin = b.flesh(true);
        field(move |p| join(w(p), skin(p) - 0.0200, 0.012))
    };
    let turn = Vec3::new(0.0, arm.y - 0.090, -0.015);
    let (first, last) = (0.250, 0.420);
    let lay = move |u: f32, v: f32, lift: f32| -> Vec3 {
        let (a, c) = (0.46, 0.58);
        let shoulder = 0.068 + 0.126 * v;
        if u < a {
            // From its lower end up the front.
            let up = u / a;
            let y = first + (turn.y - first) * up;
            let x = 0.012
                + (shoulder - 0.012) * ss(0.35, 1.0, up)
                + 0.145 * v * (1.0 - ss(0.35, 1.0, up));
            front(&over, x, y, lift)
        } else if u < c {
            let angle = (90.0 - 180.0 * (u - a) / (c - a)).to_radians();
            let out = Vec3::new(0.0, angle.cos(), angle.sin());
            // From under the jaw, or it would lie on that.
            let from = Vec3::new(shoulder, out.y * 0.200, out.z * 0.34);
            fall(&over, turn.with_x(0.0) + from, -out, lift)
        } else {
            let down = (u - c) / (1.0 - c);
            let x = shoulder - 0.026 * down + 0.030 * down * v;
            let y = turn.y + (last - turn.y) * down;
            let trunk = fall(&over, Vec3::new(0.27, y, -0.02), Vec3::NEG_X, lift).x;
            back(&over, x.min(0.75 * trunk).min(0.120), y, lift).with_x(x)
        }
    };
    let folded = move |u: f32, v: f32| {
        // Few and unequal, deeper where it hangs free.
        let deep = 0.0055 + 0.0060 * (ss(0.35, 0.0, u) + ss(0.65, 1.0, u));
        let run = v + 0.10 * (v * 5.0 + u * 3.0).sin();
        // Where it hangs free it stands off what it hangs before.
        let off = 0.0135 + 0.0130 * ss(0.30, 0.0, u) + 0.0190 * ss(0.62, 0.85, u);
        let deep = deep * (1.0 - 0.45 * ss(0.62, 0.85, u));
        off + deep * (run * 2.6 * TAU + 0.6 + 0.8 * (u * 5.0).sin()).cos()
    };
    let mut g = Form::new(
        Vec3::new(-0.02, first - 0.05, -0.35),
        Vec3::new(0.34, arm.y + 0.18, 0.40),
        0.0028,
    );
    for (region, from, to) in [(MAIN, 0.0, 1.0), (TRIM, 0.0, 0.17)] {
        let lift = if region == MAIN { 0.0 } else { 0.0010 };
        let (lay, folded) = (lay.clone(), folded);
        g.sheet(region, 0.0, 0.0042, [84, 26], move |u, v| {
            let v = from + (to - from) * v;
            // Its lower end is cut aslant.
            let u = u + (1.0 - u) * 0.10 * v;
            lay(u, v, folded(u, v) + lift)
        });
    }
    vec![f, g]
}

/// A hanbok: a short jacket that closes across the breast with a white collar
/// and a long ribbon, over a skirt that swells from high under the arms.
pub fn hanbok(b: &Body) -> Vec<Form> {
    const COLLAR: usize = 4;
    const RIBBON: usize = 5;
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let (high, low) = (arm.y - 0.165, 0.045);
    let long = line.wrist - 0.004;
    let bodice = hang(
        b,
        &Hang {
            lean: [0.12, 0.24, 0.16],
            hull: 0.92,
            low: 0.10,
            ease: vec![(0.10, 0.030), (0.24, 0.022), (0.42, 0.013)],
            top: 0.0095,
            sleeve: vec![
                (0.0, 0.0100, 0.022),
                (0.30, 0.0130, 0.052),
                (0.55, 0.0140, 0.074),
                (0.80, 0.0130, 0.050),
                (1.0, 0.0110, 0.016),
            ],
            least: vec![(0.10, 0.020)],
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.375, 0.345),
            (0.35, 0.350, 0.318),
            (0.65, 0.300, 0.262),
            (0.90, 0.232, 0.190),
            (hip + 0.10, 0.190, 0.150),
        ],
        0.012,
        12.0,
        0.0130,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &bodice, 0.0040);
    folds.sleeve(b, &bodice, 0.0050);
    // The skirt from under the jacket: pleats run out from its band.
    let under = {
        let bodice = bodice.clone();
        field(move |p| {
            let below = ss(hip + 0.20, hip + 0.02, p.y);
            let turn = p.x.atan2(p.z);
            let pleat = 0.0036
                * (turn * 26.0).cos()
                * ss(hip + 0.24, hip + 0.12, p.y)
                * ss(0.20, 0.75, p.y);
            let mut d = 0.0;
            if below < 1.0 {
                d += (bodice(p) + 0.0060) * (1.0 - below);
            }
            if below > 0.0 {
                d += falls(p) * below;
            }
            d - pleat
        })
    };
    let mut g = Form::new(
        Vec3::new(-0.42, low - 0.02, -0.40),
        Vec3::new(0.42, high + 0.07, 0.40),
        0.0030,
    );
    shell(&mut g, &under, 0.0065, move |p| {
        (p.y - high - 0.030)
            .max(low - p.y)
            .max(if p.y > hip + 0.12 {
                p.x.abs() - 0.215
            } else {
                -1.0
            })
    });
    g.paint(TRIM, move |p| (p.y - low - 0.090).abs() - 0.026);

    // The jacket. Its left side closes over the right.
    let n = Neck::new(b, 0.000, [0.071, 0.074], 0.026);
    let closes = arm.y - 0.128;
    let foot = arm.y - 0.052;
    // The edge of the side that lies on top, which runs on past the middle to
    // the hem, and that of the side below it.
    let lap = move |p: Vec3, side: f32| (0.60 * (p.y - foot) - side * p.x) * 0.857;
    let open = move |p: Vec3| {
        if p.z < 0.0 {
            return n.hole(p);
        }
        n.hole(p).max(lap(p, 1.0).min(lap(p, -1.0)).min(0.2))
    };
    // How far in from that edge a place on the collar is.
    let strip = move |p: Vec3| {
        if p.x.abs() > 0.17 {
            return 1.0;
        }
        if p.z < 0.0 {
            return -n.hole(p);
        }
        let (over, below) = (-lap(p, 1.0), -lap(p, -1.0));
        if over >= 0.0 {
            over.min(-n.hole(p)).max(0.0)
        } else if p.y > foot - 0.012 {
            below.min(-n.hole(p)).max(0.0)
        } else {
            1.0
        }
    };
    let hem = move |p: Vec3| high - 0.012 * bell(p.x / 0.10) - 0.012 * ss(0.08, 0.17, p.x.abs());
    let w = {
        let line = line.clone();
        field(move |p| {
            let d = bodice(p) - folds.at(p);
            if d.abs() > 0.02 || on_sleeve(&line, p, 0.22).is_some() {
                return d;
            }
            d - 0.0026 * ss(0.036, 0.033, strip(p))
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.66, high - 0.32, -0.24),
        Vec3::new(0.66, neck.y + 0.09, 0.28),
        0.0025,
    );
    {
        let line = line.clone();
        shell(&mut f, &w, 0.0065, move |p| {
            open(p)
                .max(if p.x.abs() < 0.24 { hem(p) - p.y } else { -1.0 })
                .max(cuffed(&line, p, long))
        });
    }
    // All of it is of another colour than the skirt.
    f.paint(FOURTH, move |p| high - 0.2 - p.y);
    f.paint(COLLAR, move |p| strip(p) - 0.0110);
    f.paint(RIBBON, move |p| {
        let off = strip(p);
        (off - 0.0350).max(0.0110 - off)
    });
    {
        let line = line.clone();
        f.paint(COLLAR, move |p| match on_sleeve(&line, p, 0.24) {
            Some((down, _)) => long - 0.036 - down,
            None => 0.05,
        });
    }
    // The ribbon: one loop to the left, two long ends down the skirt.
    let lies = {
        let (w, under) = (w.clone(), under.clone());
        field(move |p| {
            if p.y > high {
                w(p).min(under(p))
            } else {
                under(p)
            }
        })
    };
    let knot = front(&lies, 0.032, closes - 0.012, 0.0060);
    let mut r = Form::new(
        Vec3::new(-0.05, hip - 0.34, 0.02),
        Vec3::new(0.16, closes + 0.04, 0.40),
        0.0024,
    );
    for (x0, x1, end) in [(0.034, 0.066, hip - 0.30), (0.028, 0.030, hip - 0.20)] {
        let lies = lies.clone();
        r.sheet(RIBBON, 0.0010, 0.0026, [40, 8], move |u, v| {
            let y = knot.y + (end - knot.y) * u;
            let wide = 0.007 + 0.014 * ss(0.0, 0.25, u);
            let x = x0 + (x1 - x0) * u + (v - 0.5) * 2.0 * wide;
            front(&lies, x, y, 0.0060 + 0.0080 * ss(0.0, 0.3, u))
        });
    }
    r.add(RIBBON, 0.0020, move |p| {
        let q = p - knot;
        let heart = (q / Vec3::new(1.0, 0.9, 0.7)).length() - 0.0125;
        let d = Vec3::new(0.066, -0.020, -0.006);
        let t = (q.dot(d) / d.length_squared()).clamp(0.0, 1.0);
        let at = q - d * t;
        let half = 0.016 * (0.4 + 0.6 * ss(0.0, 0.5, t));
        let bow = Vec3::new(at.x, (at.y.abs() - half).max(0.0), at.z).length() - 0.0052;
        heart.min(bow)
    });
    vec![g, f, r]
}

/// A cheongsam: close from its standing collar to the calf, slit at the sides,
/// piped in its second colour along the edge that closes under the right arm.
pub fn cheongsam(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let low = 0.330;
    let bodice = hang(
        b,
        &Hang {
            lean: [0.34, 0.60, 0.40],
            hull: 0.62,
            low: -0.05,
            ease: vec![(-0.05, 0.0090), (0.16, 0.0075), (0.42, 0.0065)],
            top: 0.0055,
            sleeve: vec![(0.0, 0.0070, 0.0110), (1.0, 0.0080, 0.0130)],
            least: vec![(0.0, 0.0065)],
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.176, 0.128),
            (0.55, 0.176, 0.128),
            (0.78, 0.186, 0.130),
            (hip - 0.03, 0.184, 0.126),
        ],
        0.0085,
        3.0,
        0.0030,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &bodice, 0.0022);
    folds.waist(b, &bodice, 0.0026);
    let w = field(move |p| {
        let below = ss(hip + 0.06, hip - 0.05, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            d += (bodice(p) - folds.at(p)) * (1.0 - below);
        }
        if below > 0.0 {
            d += falls(p) * below;
        }
        d
    });
    let line = b.arm.clone();
    let long = 0.085;
    let n = Neck::new(b, 0.004, [0.066, 0.064], 0.030);
    // The slits at the sides open from the thigh down.
    let slit = move |p: Vec3| {
        let up = 0.645 - p.y;
        if p.x.abs() < 0.10 {
            -0.05
        } else if up > 0.0 {
            (0.004 + 0.050 * up - (p.z - 0.002).abs()).min(0.05)
        } else {
            -(0.004 - 0.2 * up).hypot((p.z - 0.002).abs())
        }
    };
    let keep = {
        let line = line.clone();
        move |p: Vec3| {
            n.hole(p)
                .max(low - p.y)
                .max(slit(p))
                .max(if p.x.abs() > 0.19 {
                    line.along(p) - long
                } else {
                    -1.0
                })
        }
    };
    let mut f = Form::new(
        Vec3::new(-0.34, low - 0.02, -0.21),
        Vec3::new(0.34, neck.y + 0.10, 0.25),
        0.0024,
    );
    shell(&mut f, &w, 0.0058, keep.clone());
    f.paint(TRIM, move |p| {
        let edge = -keep(p);
        // The collar covers the neckline.
        edge - 0.0075
    });
    // From the hollow of the neck in a curve to under the right arm.
    let runs = [
        front(&w, -0.004, neck.y - 0.062, 0.0),
        front(&w, -0.030, neck.y - 0.082, 0.0),
        front(&w, -0.080, neck.y - 0.100, 0.0),
        front(&w, -0.118, neck.y - 0.142, 0.0),
        front(&w, -0.140, arm.y - 0.150, 0.0),
    ];
    let piping: Vec<Vec3> = (0..=32)
        .map(|i| super::cloth::curve(&runs, i as f32 / 32.0))
        .collect();
    let pipe = piping.clone();
    f.paint(TRIM, move |p| cord(&pipe, p) - 0.0058);
    // Three knots of cord along it.
    let on = w.clone();
    let knots: Vec<Vec3> = [2, 13, 26].iter().map(|&i| piping[i]).collect();
    for (i, at) in knots.into_iter().enumerate() {
        let on = on.clone();
        let lean = [0.0f32, 1.1, 0.5][i];
        f.add(TRIM, 0.0008, move |p| {
            let q = p - at;
            let (s, c) = lean.sin_cos();
            let v = Vec2::new(q.x * c + q.y * s, q.y * c - q.x * s);
            let loops = (Vec2::new(v.y.abs() - 0.0125, v.x).length() - 0.0070).abs() - 0.0022;
            let bar = Vec2::new((v.y.abs() - 0.010).max(0.0), v.x).length() - 0.0032;
            edge((on(p) - 0.0062).max(-0.002 - on(p)), loops.min(bar), 0.0016)
        })
        .near(at, 0.03);
    }
    // The collar stands close and is open a little in front.
    let throat = throat(b);
    f.add(MAIN, 0.0030, move |p| {
        let out = throat(p) - 0.0090;
        let high = p.y - neck.y - 0.058 - 0.30 * (neck.z - p.z).max(-0.02);
        let gap = if p.z > 0.0 {
            0.0035 + 0.42 * (p.y - neck.y - 0.004).max(0.0) - p.x.abs()
        } else {
            -0.05
        };
        edge(
            out.abs() - 0.0026,
            meet(high, gap, 0.014).max(neck.y - 0.030 - p.y),
            0.0022,
        )
    });
    // Sprays of blossom, one up the skirt and one on the breast.
    for (x, y, r) in [
        (0.055, 0.470, 0.030),
        (0.092, 0.560, 0.024),
        (0.040, 0.590, 0.017),
        (0.105, 0.665, 0.020),
        (0.074, 0.715, 0.013),
        (0.082, arm.y - 0.115, 0.024),
        (0.112, arm.y - 0.170, 0.016),
        (0.060, arm.y - 0.170, 0.012),
    ] {
        f.paint(FOURTH, move |p| {
            if p.z < 0.0 {
                return 0.05;
            }
            let q = Vec2::new(p.x - x, p.y - y);
            let (far, turn) = (q.length(), q.x.atan2(q.y));
            let petals = 0.66 + 0.34 * (turn * 2.5).cos().abs().sqrt();
            (far - r * petals).max(r * 0.17 - far)
        });
    }
    vec![f]
}

/// A caftan to the ankles: straight and wide, wide sleeves, a broad woven
/// border round a long slit at the neck, along the sleeves and the hem.
pub fn caftan(b: &Body) -> Vec<Form> {
    let (hip, neck, arm) = (b.hip(), b.neck(), b.shoulder());
    let line = b.arm.clone();
    let low = 0.070;
    let long = line.wrist - 0.055;
    let w = hang(
        b,
        &Hang {
            lean: [0.02, 0.03, 0.03],
            hull: 0.99,
            low: low - hip,
            ease: vec![
                (low - hip, 0.090),
                (0.0, 0.032),
                (0.15, 0.030),
                (0.32, 0.026),
                (0.47, 0.012),
            ],
            top: 0.0090,
            sleeve: vec![
                (0.0, 0.0110, 0.026),
                (0.40, 0.0130, 0.060),
                (0.85, 0.0150, 0.098),
                (1.0, 0.0160, 0.104),
            ],
            least: vec![
                (-0.60, -0.30),
                (-0.50, 0.010),
                (0.090, 0.0300),
                (0.300, 0.012),
            ],
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.276, 0.232),
            (0.45, 0.254, 0.206),
            (0.75, 0.238, 0.186),
            (hip, 0.228, 0.174),
        ],
        0.018,
        7.0,
        0.0170,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0070);
    folds.falling(b, &w, 0.0080);
    let w = field(move |p| {
        let below = ss(hip + 0.20, hip - 0.02, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            d += (w(p) - folds.at(p)) * (1.0 - below);
        }
        if below > 0.0 {
            d += falls(p) * below;
        }
        d
    });
    let n = Neck::new(b, 0.002, [0.084, 0.084], 0.020);
    let foot = arm.y - 0.200;
    let open = move |p: Vec3| {
        let slit = if p.z > 0.0 {
            (0.004 + 0.085 * (p.y - foot).max(0.0) - p.x.abs()).min(p.y - foot)
        } else {
            -0.5
        };
        -join(-n.hole(p), -slit, 0.008)
    };
    let mut f = Form::new(
        Vec3::new(-0.70, low - 0.03, -0.33),
        Vec3::new(0.70, neck.y + 0.09, 0.33),
        0.0028,
    );
    {
        let line = line.clone();
        shell(&mut f, &w, 0.0068, move |p| {
            open(p).max(low - p.y).max(cuffed(&line, p, long))
        });
    }
    // The borders: a band, and a line of lozenges beside it.
    let border = move |off: f32, along: f32| {
        let band = (off - 0.0180).max(0.0060 - off);
        let row =
            ((along / 0.026).rem_euclid(1.0) - 0.5).abs() * 0.026 + (off - 0.0300).abs() - 0.0085;
        band.min(row)
    };
    f.paint(TRIM, move |p| {
        if let Some((down, angle)) = on_sleeve(&line, p, 0.24) {
            return border(long - down, angle * 0.10);
        }
        if p.y < hip {
            return border(p.y - low, p.x.atan2(p.z) * 0.26);
        }
        border(-open(p), p.y)
    });
    vec![f]
}

/// A harness of plate over the trunk and the arms: a keeled breast, a collar,
/// broad domes over the shoulders, cops at the elbows and a skirt of lames.
pub fn plate(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let waist = hip + 0.120;
    let base = hang(
        b,
        &Hang {
            lean: [0.16, 0.32, 0.22],
            hull: 0.98,
            low: -0.12,
            ease: vec![
                (-0.12, 0.056),
                (0.02, 0.038),
                (0.120, 0.022),
                (0.20, 0.028),
                (0.30, 0.030),
                (0.45, 0.021),
            ],
            top: 0.0185,
            sleeve: vec![
                (0.0, 0.0180, 0.021),
                (0.45, 0.0150, 0.018),
                (0.60, 0.0175, 0.021),
                (0.90, 0.0140, 0.016),
                (1.0, 0.0165, 0.019),
            ],
            least: vec![(0.0, 0.0360), (0.120, 0.0290), (0.30, 0.0190)],
        },
    );
    let n = Neck::new(b, 0.002, [0.094, 0.098], 0.014);
    let elbow = line.elbow;
    let w: Field = {
        let (base, line) = (base.clone(), line.clone());
        field(move |p| {
            let d = base(p);
            if d.abs() > 0.05 {
                return d;
            }
            if let Some((down, angle)) = on_sleeve(&line, p, arm.x + 0.02) {
                // Ridges where one plate slides over the next, a keel down the
                // forearm, and the cop over the elbow.
                let mut own = 0.0;
                for at in [
                    elbow - 0.105,
                    elbow + 0.052,
                    line.wrist - 0.075,
                    line.wrist - 0.022,
                ] {
                    let q = down - at;
                    own += 0.0034 * ss(-0.0015, 0.0010, q) * ss(0.034, 0.004, q);
                }
                let turn = (angle.to_degrees() + 60.0).abs();
                let cop = bell((down - elbow) / 0.036);
                own += 0.0110 * cop + 0.0130 * cop * cop * bell(turn / 55.0);
                return d - own;
            }
            let chest = ss(waist, waist + 0.10, p.y) * ss(arm.y + 0.02, arm.y - 0.06, p.y);
            let keel = if p.z > 0.0 {
                0.0150
                    * (1.0 - (p.x.abs() / 0.075).min(1.0)).powf(1.4)
                    * ss(waist - 0.02, waist + 0.08, p.y)
                    * ss(arm.y + 0.03, arm.y - 0.10, p.y)
            } else {
                -0.0050 * bell(p.x / 0.030) * chest
            };
            // Flutes that fan out from the waist over the breast.
            let fan = if p.z > 0.0 {
                let from = Vec2::new(p.x, p.y - waist + 0.10);
                0.0016
                    * (from.x.atan2(from.y) * 30.0).cos().max(-0.2)
                    * chest
                    * ss(0.018, 0.034, p.x.abs())
            } else {
                0.0
            };
            let foot = 0.0040 * bell((p.y - waist + 0.012) / 0.0060);
            d - keel - fan - foot
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.70, hip - 0.17, -0.26),
        Vec3::new(0.70, neck.y + 0.13, 0.31),
        0.0027,
    );
    {
        let line = line.clone();
        let long = line.wrist - 0.004;
        shell(&mut f, &w, 0.0070, move |p| {
            n.hole(p)
                .max(waist - 0.016 - p.y)
                .max(cuffed(&line, p, long))
        });
    }
    // Leather between the plates, inside the elbow.
    {
        let line = line.clone();
        f.paint(LINING, move |p| match on_sleeve(&line, p, arm.x + 0.02) {
            Some((down, angle)) => {
                let inside = (angle.to_degrees() - 110.0).abs();
                ((down - elbow).abs() - 0.026).max((inside - 68.0) * 0.0009)
            }
            None => 0.05,
        });
    }
    // Borders in the second metal.
    {
        let line = line.clone();
        let long = line.wrist - 0.004;
        f.paint(TRIM, move |p| match on_sleeve(&line, p, arm.x + 0.02) {
            Some((down, _)) => long - 0.013 - down,
            None => p.y - waist + 0.002,
        });
    }
    // The collar of plate, in two steps.
    let throat = throat(b);
    f.add(MAIN, 0.0040, move |p| {
        let lean = p.y - neck.y + 0.30 * (neck.z - p.z).max(-0.05);
        let step = 0.0050 * ss(0.020, 0.016, lean);
        let flare = 0.16 * (0.030 - lean).max(0.0);
        let out = throat(p) - 0.0200 - step - flare;
        edge(
            out.abs() - 0.0032,
            (lean - 0.050).max(neck.y - 0.045 + 0.040 * ss(0.02, -0.03, p.z - neck.z) - p.y),
            0.0024,
        )
    });
    let throat = super::everyday::throat(b);
    f.add(TRIM, 0.0010, move |p| {
        let lean = p.y - neck.y + 0.30 * (neck.z - p.z).max(-0.05);
        Vec2::new(throat(p) - 0.0200, lean - 0.0500).length() - 0.0052
    });
    // The domes over the shoulders: three plates, each from under the last.
    for k in (0..3).rev() {
        let (line, base) = (line.clone(), base.clone());
        let from = [-0.035, 0.040, 0.078][k];
        let to = [0.062, 0.100, 0.136][k];
        let proud = [0.0190, 0.0145, 0.0110][k];
        let dome = field(move |p| {
            let at = line.find(p);
            let round = proud * (1.0 - (at.down - 0.012).powi(2) * if k == 0 { 40.0 } else { 0.0 });
            let rim = 0.0040 * bell((at.down - to + 0.004) / 0.0050);
            base(p) - round - rim
        });
        let line = b.arm.clone();
        let keep = move |p: Vec3| {
            let at = line.find(p);
            let turn = at.angle.to_degrees().abs();
            // Open below, where the arm meets the side.
            let under = (turn - [104.0, 112.0, 118.0][k]) * 0.0011;
            let inner = 0.092 - p.x.abs() + 0.35 * (arm.y - p.y).max(0.0);
            (at.down - to).max(from - at.down).max(under).max(inner)
        };
        let (own, on) = (dome.clone(), keep.clone());
        f.add(MAIN, 0.0, move |p| {
            if p.x.abs() < 0.07 {
                return 0.05;
            }
            let d = own(p);
            edge(d.max(-0.0062 - d), on(p), 0.0026)
        });
        let own = dome.clone();
        f.paint(TRIM, move |p| {
            if p.x.abs() < 0.07 || k != 0 {
                return 0.05;
            }
            (-keep(p) - 0.0085).max(own(p).abs() - 0.0030)
        });
    }
    // The skirt: lames that end each over the next.
    for k in 0..3 {
        let top = waist + 0.004 - 0.046 * k as f32;
        let base = base.clone();
        let own = field(move |p| {
            let flare = 0.12 * (top - p.y) + 0.0040 * k as f32;
            let hem = 0.0028 * bell((p.y - top + 0.050) / 0.0045);
            base(p) - 0.0010 - flare.max(-0.002) - hem
        });
        let lame = own.clone();
        f.add(MAIN, 0.0, move |p| {
            let d = lame(p);
            let slab = meet(d, -(d + 0.0060), 0.0025);
            let arc = 0.010 * bell(p.x / 0.09);
            slab.max(top - 0.056 - arc - p.y)
                .max(p.y - top - 0.012)
                .max(p.x.abs() - 0.255)
        });
        f.paint(LINING, move |p| {
            (own(p) + 0.0040)
                .max(p.y - top + 0.004)
                .max(top - 0.075 - p.y)
                .max(p.x.abs() - 0.26)
        });
    }
    let rivets: Vec<Vec3> = [(0.070, arm.y - 0.205), (0.118, arm.y - 0.170)]
        .iter()
        .map(|&(x, y)| front(&w, x, y, 0.0))
        .collect();
    vec![f, buttons(&w, &rivets, 0.0058, TRIM, true)]
}
