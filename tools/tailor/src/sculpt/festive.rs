//! What is worn to a feast, and at sea.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::body::{Body, bell, keyed, ss};
use super::cloth::{
    Armhole, Collar, Folds, Hang, MAIN, Neck, back, belt, buttons, collar, cord, curve, flutes,
    front, hang, laid, on_arm, seam, shell, skirt,
};
use super::form::{Form, field, join, meet};
use super::overs::over_belt;

/// The second colour of what is festive.
const TRIM: usize = 2;

/// A ball gown: a close bodice that ends in a point, a band of folds round the
/// shoulders below bare collarbones, and a very wide skirt to the ground whose
/// upper layer is taken up in swags.
pub fn gown(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let (waist, low) = (hip + 0.150, 0.040);
    let line = b.arm.clone();
    let bodice = hang(
        b,
        &Hang {
            lean: [0.32, 0.60, 0.40],
            hull: 0.70,
            low: 0.0,
            ease: vec![
                (0.02, 0.0060),
                (0.16, 0.0070),
                (0.34, 0.0110),
                (0.42, 0.0120),
            ],
            top: 0.0060,
            sleeve: vec![(0.0, 0.0080, 0.0110), (0.3, 0.0090, 0.0120)],
            least: vec![(0.0, 0.0060)],
        },
    );
    // Wide only below the hands, which hang beside it.
    let falls = skirt(
        b,
        &[
            (low, 0.520, 0.500),
            (0.25, 0.485, 0.465),
            (0.48, 0.385, 0.385),
            (0.66, 0.275, 0.295),
            (0.78, 0.216, 0.212),
            (0.90, 0.180, 0.140),
        ],
        0.0060,
        8.0,
        0.0520,
    );
    // The neckline: level over the breast, up and over the round of the
    // shoulders.
    let edge = move |p: Vec3| {
        let x = p.x.abs();
        let dip = 0.012 * bell(x / 0.030) * ss(0.0, 0.05, p.z);
        // Behind, it hides the vest that is the skin's own.
        arm.y - 0.082 + 0.022 * ss(0.0, -0.05, p.z) - dip + 0.092 * (x / 0.215).powf(1.6).min(1.1)
    };
    let mut folds = Folds::default();
    folds.pulls(b, &bodice, 0.0016);
    // The swags: how high the upper layer ends, hung up at eight places.
    let swag = move |a: f32| 0.500 - 0.105 * (a * 4.0).cos().abs().powf(0.75);
    // Where the bodice ends: in a point in front, and less of one behind.
    let point = move |a: f32| waist - 0.055 * bell(a / 0.30) - 0.015 * bell((a.abs() - PI) / 0.5);
    let below = move |p: Vec3| {
        let a = p.x.atan2(p.z);
        let line = point(a);
        // Gathered close where it meets the bodice, from under which it springs.
        let tight = 0.0034 * (a * 24.0).cos() * bell((line - p.y - 0.02) / 0.040);
        meet(falls(p) - tight, p.y - line, 0.012)
    };
    let under = below.clone();
    let w = field(move |p| {
        let mut d = under(p);
        if p.y > waist - 0.10 {
            let off = edge(p) - p.y;
            // The band: soft folds, fuller toward its lower edge.
            let on = ss(0.076, 0.069, off);
            let fold = (off / 0.0235 * TAU).sin();
            let band = on * (0.0040 + 0.0040 * (off / 0.07).clamp(0.0, 1.0) + 0.0018 * fold);
            let own = bodice(p) - folds.at(p) - band;
            d = join(d, own.max(waist - 0.085 - p.y), 0.004);
        }
        d
    });
    // The upper layer, which lies on the skirt and ends in the swags.
    let upper = field(move |p| {
        let a = p.x.atan2(p.z);
        let above = p.y - swag(a);
        // It hangs in curves from where it is taken up.
        let taken = (a * 4.0).cos().abs();
        let curves = (above / 0.060 * TAU).cos() * 0.0075 * bell((above - 0.03) / 0.13);
        let full = 0.012 + 0.012 * bell((above - 0.02) / 0.05);
        let down = ss(0.0, 0.12, point(a) - p.y);
        let own = below(p) - (full + curves * taken) * down;
        meet(own, -above, 0.008)
    });
    let mut f = Form::new(
        Vec3::new(-0.60, low - 0.02, -0.58),
        Vec3::new(0.60, arm.y + 0.08, 0.58),
        0.0032,
    );
    {
        let line = line.clone();
        shell(&mut f, &w, 0.0065, move |p| {
            let end = if p.x.abs() > 0.19 && p.y > hip + 0.05 {
                line.along(p) - 0.112
            } else {
                -1.0
            };
            (p.y - edge(p)).max(low - p.y).max(end)
        });
    }
    f.paint(TRIM, move |p| {
        if p.y > waist {
            edge(p) - p.y - 0.0735
        } else {
            p.y - 0.60
        }
    });
    // Filled down to the skirt, so that nothing opens between the two.
    {
        let (own, w) = (upper.clone(), w.clone());
        f.add(MAIN, 0.0, move |p| {
            own(p).max(-0.003 - w(p)).max(p.y - waist + 0.03)
        });
    }
    // A covered button where each swag is taken up.
    let own = upper.clone();
    let knots: Vec<Vec3> = (0..4)
        .map(|i| {
            let angle = 22.5 + 45.0 * i as f32;
            super::cloth::fall(
                &own,
                Vec3::new(0.0, 0.512, 0.0)
                    + Vec3::new(angle.to_radians().sin(), 0.0, angle.to_radians().cos()) * 0.60,
                -Vec3::new(angle.to_radians().sin(), 0.0, angle.to_radians().cos()),
                0.004,
            )
        })
        .collect();
    for at in knots {
        let out = Vec3::new(at.x, 0.0, at.z).normalize();
        f.add(TRIM, 0.008, move |p| {
            let q = p - at;
            let high = q.dot(out);
            ((q - out * high).length() / 0.024).hypot(high / 0.015) * 0.015 - 0.015
        })
        .near(at, 0.045)
        .both();
    }
    vec![f]
}

/// What a tailcoat's lapels are faced with, and its buttons.
const FACING: usize = 2;
const METAL: usize = 4;

/// A tailcoat: cut off at the waist in front, two long tails behind, peaked
/// lapels faced with silk that rise to a high collar, and two rows of buttons
/// that never close.
pub fn tailcoat(b: &Body) -> Vec<Form> {
    let (neck, arm, hip) = (b.neck(), b.shoulder(), b.hip());
    let line = b.arm.clone();
    let (front_hem, low) = (hip + 0.100, 0.430);
    let base = hang(
        b,
        &Hang {
            lean: [0.10, 0.34, 0.20],
            hull: 0.92,
            low: low - hip - 0.02,
            ease: vec![
                (low - hip, 0.052),
                (-0.10, 0.036),
                (0.05, 0.026),
                (0.17, 0.022),
                (0.32, 0.020),
                (0.47, 0.015),
            ],
            top: 0.0125,
            sleeve: vec![
                (0.0, 0.0140, 0.018),
                (0.36, 0.0130, 0.017),
                (0.86, 0.0140, 0.017),
                (1.0, 0.0150, 0.018),
            ],
            least: over_belt(b),
        },
    );
    let keys = [
        (hip + 0.09, 0.070),
        (hip + 0.21, 0.050),
        (neck.y - 0.02, 0.070),
    ];
    let edge_at = move |y: f32| keyed(&keys, y);
    // How far round it is still the short front, and how the tails begin.
    let hem = move |p: Vec3| {
        let a = p.x.abs().atan2(p.z);
        let nose = 0.022 * ss(0.55, 0.20, a);
        front_hem - nose - (front_hem - low) * ss(1.45, 1.86, a).powf(0.8)
            + 0.016 * ss(2.4, 1.9, a) * ss(1.7, 1.9, a)
    };
    let mut folds = Folds::default();
    folds.sleeve(b, &base, 0.0058);
    folds.pulls(b, &base, 0.0045);
    folds.waist(b, &base, 0.0036);
    let arms = line.clone();
    let w = field(move |p| {
        let mut d = base(p) - folds.at(p);
        let a = p.x.abs().atan2(p.z);
        if p.y < hip + 0.10 {
            // The tails: two long pleats that open from the waist down.
            let down = ss(hip + 0.09, hip - 0.12, p.y);
            d -= 0.011 * down * (bell((a - 2.62) / 0.20) - 0.5 * bell((a - 2.25) / 0.14));
        }
        if p.x.abs() > 0.12 {
            // A deep cuff, turned back.
            let q = arms.along(p) - (arms.wrist - 0.075);
            d -= 0.0034 * ss(-0.0015, 0.0020, q) - 0.0020 * bell(q / 0.0030);
        }
        d
    });
    let n = Neck::new(b, -0.002, [0.090, 0.098], 0.033);
    let mut f = Form::new(
        Vec3::new(-0.72, low - 0.04, -0.34),
        Vec3::new(0.72, neck.y + 0.14, 0.30),
        0.0026,
    );
    {
        let (line, edge_at) = (line.clone(), edge_at);
        shell(&mut f, &w, 0.0075, move |p| {
            let open = if p.z > 0.01 {
                edge_at(p.y) - p.x.abs()
            } else {
                -0.5
            };
            let mut keep = meet(open, hem(p) - p.y, 0.018).max(n.hole(p));
            if p.x.abs() > 0.2 && p.y > hip - 0.06 {
                keep = keep.max(line.along(p) - line.wrist);
            }
            if p.z < 0.0 && p.y < hip + 0.08 {
                // Between the tails.
                let slit = 0.002 + 0.040 * ((hip + 0.06 - p.y) / 0.50).max(0.0);
                keep = keep.max((slit - p.x.abs()).min(hip + 0.06 - p.y));
            }
            keep
        });
    }
    let (lo, hi) = (hip + 0.240, n.on(&w, 46.0, 0.0));
    let tip = Vec3::new(0.152, hi.y - 0.018, 0.0);
    let out = [
        Vec3::new(edge_at(lo) + 0.002, lo, 0.0),
        Vec3::new(0.092, lo + (tip.y - lo) * 0.40, 0.0),
        Vec3::new(0.128, lo + (tip.y - lo) * 0.74, 0.0),
        tip,
    ];
    for full in [1.0, 0.0, 0.35, 0.7] {
        let k = if full == 1.0 { 0.0045 } else { 0.0 };
        f.sheet(FACING, k, 0.0034, [40, 14], |u, v| {
            let y = lo + (hi.y - lo) * u;
            // Its upper edge falls from the peak to the collar.
            let peak = 0.030 * (1.0 - v) * ss(0.75, 1.0, u);
            let inner = Vec3::new(edge_at(y).min(hi.x + 0.004) - 0.001, y - peak, 0.0);
            let q = inner.lerp(curve(&out, u), v);
            let roll = 0.0085 * (v * 5.0).min(1.0) * (-v * 2.0).exp() * (u * 6.0).min(1.0);
            front(
                &w,
                q.x,
                q.y,
                0.0030 * (0.3 + v * 7.0).min(1.0) + roll * full,
            )
        })
        .both();
    }
    let (bk, sd, ft) = (
        n.on(&w, 180.0, 0.0),
        n.on(&w, 95.0, 0.0),
        n.on(&w, 58.0, 0.0),
    );
    let turned = [
        bk + Vec3::new(0.0, -0.030, -0.016),
        laid(
            &w,
            (bk.lerp(sd, 0.6) + Vec3::new(0.032, 0.0, -0.036)).with_y(bk.y - 0.022),
            0.0,
        ),
        laid(&w, sd + Vec3::new(0.040, -0.010, 0.004), 0.0),
        laid(&w, ft + Vec3::new(0.052, -0.010, 0.012), 0.0),
        front(&w, 0.108, hi.y - 0.018, 0.0),
    ];
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 46.0,
            stand: [0.034, 0.012],
            fall: &turned,
            thick: 0.0036,
            region: MAIN,
        },
    );
    // Seams down the back, and where the tails are set on.
    let k = |x: f32, y: f32| back(&w, x, y, 0.0);
    seam(
        &mut f,
        &w,
        &[
            k(0.150, arm.y - 0.07),
            k(0.105, arm.y - 0.14),
            k(0.058, hip + 0.22),
            k(0.046, hip + 0.09),
        ],
        0.0022,
    );
    seam(
        &mut f,
        &w,
        &[
            k(0.0, neck.y - 0.03),
            k(0.0, hip + 0.25),
            k(0.0, hip + 0.07),
        ],
        0.0020,
    );
    // Two rows of buttons in front, spreading upward, and two at the back
    // where the tails begin.
    let mut on: Vec<Vec3> = [(0.094, 0.130), (0.100, 0.178), (0.110, 0.226)]
        .iter()
        .map(|&(x, y)| front(&w, x, hip + y, 0.0))
        .collect();
    on.push(k(0.048, hip + 0.078));
    let cuff: Vec<Vec3> = [0.020, 0.046]
        .iter()
        .map(|d| on_arm(b, &w, line.wrist - d, -40.0, 0.0))
        .collect();
    vec![
        f,
        buttons(&w, &on, 0.0130, METAL, true),
        buttons(&w, &cuff, 0.0070, METAL, true),
    ]
}

/// A light summer dress to the knee: a heart-shaped neckline on thin straps, a
/// tie round a high waist, a dotted skirt that swings, and a frill at its hem.
pub fn sundress(b: &Body) -> Vec<Form> {
    const DOTS: usize = 3;
    let (hip, arm) = (b.hip(), b.shoulder());
    let (waist, low) = (hip + 0.165, 0.290);
    let frill = low + 0.100;
    let bodice = hang(
        b,
        &Hang {
            lean: [0.32, 0.60, 0.40],
            hull: 0.68,
            low: 0.0,
            ease: vec![(0.02, 0.0060), (0.16, 0.0060), (0.42, 0.0070)],
            top: 0.0055,
            sleeve: vec![(0.0, 0.0055, 0.0070)],
            least: vec![(0.0, 0.0060)],
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.300, 0.250),
            (0.52, 0.246, 0.204),
            (0.72, 0.210, 0.170),
            (0.88, 0.176, 0.128),
        ],
        0.0060,
        9.0,
        0.0300,
    );
    let level = move |p: Vec3| {
        let heart = 0.020 * bell(p.x / 0.028) - 0.010 * bell((p.x.abs() - 0.075) / 0.045);
        // Behind, it hides the vest that is the skin's own.
        arm.y - 0.082 + 0.006 * ss(0.0, -0.05, p.z) - heart * ss(0.0, 0.05, p.z)
    };
    let hole = Armhole::new(b, 0.150, 0.112);
    // How far inside its upper edges a place lies, the straps left out.
    let inside = move |p: Vec3| (level(p) - p.y).min(-hole.hole(p));
    let strap = |p: Vec3| (p.x.abs() - 0.092).abs() - 0.0105;
    let mut folds = Folds::default();
    folds.pulls(b, &bodice, 0.0022);
    let deep = inside.clone();
    let w = field(move |p| {
        let up = ss(waist - 0.012, waist + 0.012, p.y);
        let mut d = 0.0;
        if up > 0.0 {
            let band = 0.0022 * (1.0 - ss(0.013, 0.016, deep(p)));
            // Gathered between the breasts.
            let small = 0.0020
                * (p.y / 0.0125 * TAU).cos()
                * bell(p.x / 0.018)
                * ss(0.02, 0.06, p.z)
                * ss(waist + 0.02, waist + 0.05, p.y);
            d += (bodice(p) - folds.at(p) - band - small) * up;
        }
        if up < 1.0 {
            let a = p.x.atan2(p.z);
            let gather = 0.0034 * (a * 26.0).cos() * bell((waist - p.y - 0.03) / 0.040);
            // The frill is set on in small folds of its own.
            let on = ss(frill + 0.002, frill - 0.004, p.y);
            let full = 0.0070 + 0.0100 * (frill - p.y).max(0.0) / 0.10;
            let small = 0.0060 * (a * 25.0 + 0.5 * (a * 4.0).sin()).cos();
            d += (falls(p) - gather - on * (full + small)) * (1.0 - up);
        }
        d
    });
    let mut f = Form::new(
        Vec3::new(-0.38, low - 0.02, -0.36),
        Vec3::new(0.38, b.neck().y + 0.08, 0.36),
        0.0027,
    );
    let own = inside.clone();
    shell(&mut f, &w, 0.0060, move |p| {
        let up = if p.x.abs() < 0.13 && p.y > level(p) - 0.03 {
            strap(p)
        } else {
            1.0
        };
        (-own(p)).min(up).max(low - p.y)
    });
    // Printed dots, in rows that stand between one another.
    f.paint(DOTS, move |p| {
        let a = p.x.atan2(p.z);
        let (row, rise) = {
            let r = p.y / 0.052;
            (r.round(), (r - r.round()) * 0.052)
        };
        let wide = if p.y > waist {
            0.135
        } else {
            0.135 + 0.33 * (waist - p.y)
        };
        let count = if p.y > waist { 14.0 } else { 18.0 };
        let shift = if (row as i32).rem_euclid(2) == 0 {
            0.5
        } else {
            0.0
        };
        let turn = a / TAU * count + shift;
        let along = (turn - turn.round()) * TAU / count * wide;
        along.hypot(rise) - 0.0105
    });
    f.paint(TRIM, move |p| {
        if p.y > waist {
            inside(p) - 0.0145
        } else {
            (p.y - frill).max(low - p.y - 1.0)
        }
    });
    let own = w.clone();
    f.add(TRIM, 0.0015, move |p| {
        let pleat = 0.0010 * ((p.y - waist) / 0.013 * TAU).cos();
        belt(
            own(p) - pleat,
            p,
            p.y,
            [waist - 0.020, waist + 0.018],
            0.0050,
        )
    });
    // It is tied behind: two loops and two ends.
    let own = w.clone();
    let knot = back(&own, 0.0, waist, 0.010);
    f.add(TRIM, 0.004, move |p| {
        let q = p - knot;
        let (x, y) = (q.x.abs(), q.y);
        let heart = q.length() - 0.013;
        let mid = Vec3::new(0.052, -0.008 + 0.02 * (x / 0.1), -0.010);
        let l = (Vec3::new(x, y, q.z) - mid) / Vec3::new(0.046, 0.027, 0.013);
        heart.min((l.length() - 1.0) * 0.013)
    })
    .near(knot, 0.11);
    f.sheet(TRIM, 0.002, 0.0028, [26, 6], |u, v| {
        let wide = 0.010 + 0.010 * u;
        let x = 0.010 + 0.035 * u + (v - 0.5) * 2.0 * wide;
        let wave = 0.0040 * (v * 7.0 + u * 3.0).sin();
        back(&w, x, waist - 0.008 - 0.27 * u, 0.0060 + wave)
    })
    .both();
    vec![f]
}

/// A seafarer's shirt: far too wide, open at the neck on a laced slit with a
/// broad soft collar, sleeves like sails gathered into frilled cuffs, and a
/// long sash wound round the waist.
pub fn pirate(b: &Body) -> Vec<Form> {
    const SASH: usize = 2;
    const LACE: usize = 3;
    let (hip, neck, arm) = (b.hip(), b.neck(), b.shoulder());
    let line = b.arm.clone();
    let (waist, low) = (hip + 0.075, hip - 0.110);
    let long = line.wrist + 0.004;
    let cuff = 0.90;
    let base = hang(
        b,
        &Hang {
            lean: [0.04, 0.12, 0.08],
            hull: 0.97,
            low: low - hip,
            ease: vec![
                (-0.12, 0.052),
                (0.02, 0.026),
                (0.060, 0.018),
                (0.095, 0.018),
                (0.150, 0.046),
                (0.27, 0.036),
                (0.47, 0.012),
            ],
            top: 0.0080,
            sleeve: vec![
                (0.0, 0.0140, 0.024),
                (0.30, 0.0300, 0.052),
                (0.62, 0.0360, 0.078),
                (0.80, 0.0300, 0.072),
                (cuff, 0.0070, 0.0085),
                (0.925, 0.0070, 0.0085),
                (1.01, 0.0240, 0.0260),
            ],
            least: vec![(0.0, 0.0290), (0.110, 0.0270), (0.260, 0.0100)],
        },
    );
    let arms = line.clone();
    let w = field(move |p| {
        let q = p.x.atan2(p.z);
        let below = ss(waist - 0.02, low, p.y);
        let above = ss(waist + 0.16, waist + 0.050, p.y) * ss(waist + 0.010, waist + 0.040, p.y);
        let mut d = base(p) - 0.0110 * below * flutes(q, 9.0) - 0.0050 * above * flutes(q, 13.0);
        if p.x.abs() > 0.22 && p.y > hip - 0.10 {
            let at = arms.find(p);
            let t = at.down / arms.wrist;
            // Gathered into the shoulder and the cuff, and a frill past that.
            let small = 0.0042
                * (at.angle * 11.0).cos()
                * (bell((t - 0.80) / 0.075) + 0.7 * bell((t - 0.14) / 0.09));
            let frill = 0.0060 * (at.angle * 8.0).cos() * ss(0.935, 1.0, t);
            let big = 0.0070 * (at.angle * 4.0 + 0.8).cos() * bell((t - 0.52) / 0.26);
            d -= small + frill + big;
        }
        d
    });
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0075);
    let w = field(move |p| w(p) - folds.at(p));
    let n = Neck::new(b, 0.002, [0.092, 0.098], 0.026);
    let slit = neck.y - 0.205;
    let gap = move |y: f32| 0.0040 + 0.24 * (y - slit).max(0.0);
    let open = move |p: Vec3| {
        let v = if p.z > 0.0 {
            gap(p.y) - p.x.abs()
        } else {
            -0.5
        };
        n.hole(p).max(v.min(p.y - slit))
    };
    let w = field(move |p| w(p) - 0.0022 * (1.0 - ss(0.011, 0.014, -open(p))));
    let mut f = Form::new(
        Vec3::new(-0.74, low - 0.03, -0.27),
        Vec3::new(0.74, neck.y + 0.12, 0.30),
        0.0027,
    );
    {
        let line = line.clone();
        let hem = move |p: Vec3| low + 0.030 * bell((p.x.abs() - 0.19) / 0.05);
        shell(&mut f, &w, 0.0070, move |p| {
            open(p).max(hem(p) - p.y).max(if p.x.abs() > 0.2 {
                line.along(p) - long
            } else {
                -1.0
            })
        });
    }
    // The collar lies broad on the shoulders.
    let (bk, sd, ft) = (
        n.on(&w, 180.0, 0.0),
        n.on(&w, 95.0, 0.0),
        n.on(&w, 58.0, 0.0),
    );
    let turned = [
        bk + Vec3::new(0.0, -0.052, -0.018),
        laid(
            &w,
            (bk.lerp(sd, 0.6) + Vec3::new(0.040, 0.0, -0.046)).with_y(bk.y - 0.040),
            0.0,
        ),
        laid(&w, sd + Vec3::new(0.056, -0.022, 0.004), 0.0),
        laid(&w, ft + Vec3::new(0.070, -0.034, 0.012), 0.0),
        front(&w, 0.122, arm.y - 0.078, 0.0),
    ];
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 42.0,
            stand: [0.022, 0.006],
            fall: &turned,
            thick: 0.0034,
            region: MAIN,
        },
    );
    // The lace, crossed four times, its ends hanging.
    let at = |x: f32, y: f32| front(&w, x, y, 0.0045);
    for k in 0..4 {
        let (y0, y1) = (
            slit + 0.012 + 0.024 * k as f32,
            slit + 0.034 + 0.024 * k as f32,
        );
        for turn in [-1.0f32, 1.0] {
            let (from, to) = (
                at(turn * (gap(y0) + 0.010), y0),
                at(-turn * (gap(y1) + 0.010), y1),
            );
            f.add(LACE, 0.0, move |p| {
                let d = to - from;
                let t = ((p - from).dot(d) / d.length_squared()).clamp(0.0, 1.0);
                let bow = 0.004 * 4.0 * t * (1.0 - t);
                (p - from - d * t - Vec3::Z * bow).length() - 0.0032
            })
            .near((from + to) * 0.5, 0.06);
        }
    }
    for (x, y, long) in [(0.030, 0.0, 0.085), (-0.026, 0.004, 0.070)] {
        let line: Vec<Vec3> = (0..=6)
            .map(|i| {
                let u = i as f32 / 6.0;
                at(x * (0.35 + 0.65 * u), slit + 0.010 + y - long * u)
            })
            .collect();
        f.add(LACE, 0.0, move |p| cord(&line, p) - 0.0032)
            .near(Vec3::new(0.0, slit - 0.03, 0.12), 0.14);
    }
    // The sash, wound three times and knotted on the left hip.
    let own = w.clone();
    f.add(SASH, 0.0020, move |p| {
        let q = p.x.atan2(p.z);
        let turns = (p.y - waist) / 0.024 + 0.5 * q.sin();
        let pleat = 0.0022 * (turns * TAU).cos();
        belt(
            own(p) - pleat,
            p,
            p.y,
            [waist - 0.040, waist + 0.036],
            0.0085,
        )
    });
    vec![f]
}

/// A corset worn over a shirt or a dress: boned panels from under the breast
/// to the hips, in points above and below, laced up the front.
pub fn corset(b: &Body) -> Vec<Form> {
    const DARK: usize = 3;
    let hip = b.hip();
    let base = hang(
        b,
        &Hang {
            lean: [0.34, 0.62, 0.42],
            hull: 0.80,
            low: -0.06,
            ease: vec![
                (-0.04, 0.0270),
                (0.06, 0.0200),
                (0.15, 0.0150),
                (0.30, 0.0175),
            ],
            top: 0.0150,
            sleeve: vec![(0.0, 0.0150, 0.0150)],
            least: vec![(0.02, 0.0265), (0.150, 0.0175), (0.30, 0.0160)],
        },
    );
    let round = |p: Vec3| p.x.abs().atan2(p.z);
    let top = move |a: f32| hip + 0.290 + 0.036 * bell(a / 0.24) - 0.022 * bell((a - 1.55) / 0.45);
    let foot = move |a: f32| {
        hip + 0.040 - 0.062 * bell(a / 0.30) + 0.030 * bell((a - 1.55) / 0.55)
            - 0.016 * bell((a - PI) / 0.5)
    };
    // How far inside its edges a place lies.
    let inside = move |p: Vec3| {
        let a = round(p);
        (top(a) - p.y).min(p.y - foot(a))
    };
    let w = field(move |p| {
        let d = base(p);
        if d.abs() > 0.02 {
            return d;
        }
        let a = round(p);
        // Bones between the panels, and a gap in front where it is laced.
        let bones = [0.30f32, 0.62, 0.98, 1.38, 1.80, 2.22, 2.66, PI]
            .iter()
            .map(|k| bell((a - k) * 0.135 / 0.0042))
            .sum::<f32>();
        let gap = if p.z > 0.0 {
            ss(0.0150, 0.0115, p.x.abs())
        } else {
            0.0
        };
        let lip = if p.z > 0.0 {
            bell((p.x.abs() - 0.021) / 0.006)
        } else {
            0.0
        };
        d - 0.0024 * bones - 0.0022 * (1.0 - ss(0.010, 0.013, inside(p))) + 0.0046 * gap
            - 0.0016 * lip
    });
    let mut f = Form::new(
        Vec3::new(-0.25, hip - 0.06, -0.22),
        Vec3::new(0.25, hip + 0.37, 0.26),
        0.0022,
    );
    shell(&mut f, &w, 0.0070, move |p| {
        (-inside(p)).max(p.x.abs() - 0.24)
    });
    f.paint(TRIM, move |p| inside(p) - 0.0115);
    let own = w.clone();
    f.paint(DARK, move |p| {
        if p.z > 0.0 && own(p) > -0.0045 {
            (p.x.abs() - 0.0130).max(0.0115 - inside(p))
        } else {
            1.0
        }
    });
    // The lace, crossed all the way up, and the bow it ends in.
    let at = |x: f32, y: f32| front(&w, x, y, 0.0035);
    let (from, to) = (hip + 0.004, hip + 0.286);
    let turns = 9;
    let step = (to - from) / turns as f32;
    for k in 0..turns {
        let y = from + step * (k as f32 + 0.5);
        for turn in [-1.0f32, 1.0] {
            let (one, two) = (
                at(turn * 0.022, y - step * 0.46),
                at(-turn * 0.022, y + step * 0.46),
            );
            let line = [one, one.lerp(two, 0.5) + Vec3::Z * 0.004, two];
            f.add(TRIM, 0.0, move |p| cord(&line, p) - 0.0027)
                .near((one + two) * 0.5, 0.04);
        }
    }
    let knot = at(0.0, to + 0.004) + Vec3::Z * 0.006;
    f.add(TRIM, 0.003, move |p| {
        let q = p - knot;
        let q = Vec3::new(q.x.abs(), q.y, q.z);
        let loop_ = (q - Vec3::new(0.030, 0.004, 0.0)) / Vec3::new(0.026, 0.0150, 0.007);
        ((loop_.length() - 1.0) * 0.007).min(q.length() - 0.0080)
    })
    .near(knot, 0.06);
    let ends: Vec<Vec3> = (0..=6)
        .map(|i| {
            let u = i as f32 / 6.0;
            at(0.004 + 0.026 * u.sqrt(), to - 0.095 * u) + Vec3::Z * 0.005
        })
        .collect();
    f.add(TRIM, 0.001, move |p| cord(&ends, p) - 0.0028)
        .both()
        .near(knot - Vec3::Y * 0.05, 0.09);
    let eyes: Vec<Vec3> = (0..turns)
        .map(|k| at(0.0235, from + step * (k as f32 + 0.04)) - Vec3::Z * 0.003)
        .collect();
    f.paint(METAL, move |p| {
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        eyes.iter().map(|e| q.distance(*e)).fold(9.0, f32::min) - 0.0052
    });
    vec![f]
}
