//! Robes, cloaks, armour and a suit from another century.

use std::f32::consts::TAU;

use glam::Vec3;

use super::body::{Body, bell, keyed, ss};
use super::cloth::{
    Armhole, Folds, Hang, Neck, belt, buttons, cord, flutes, front, hang, on_arm, shell, skirt,
};
use super::form::{Field, Form, edge, field, join, meet};
use super::overs::{METAL, hood, over_belt};

/// The broad border along an edge.
const TRIM: usize = 2;
const SASH: usize = 3;

/// A mage's robe: to the ankle, wide sleeves that hang, a deep neck and an
/// open front edged with a border, and a knotted sash.
pub fn robe(b: &Body) -> Vec<Form> {
    let (hip, neck) = (b.hip(), b.neck());
    let (waist, low) = (hip + 0.115, 0.085);
    let line = b.arm.clone();
    let w = hang(
        b,
        &Hang {
            lean: [0.04, 0.16, 0.10],
            hull: 0.95,
            low: low - hip,
            ease: vec![
                (low - hip, 0.110),
                (-0.40, 0.070),
                (0.0, 0.034),
                (0.095, 0.022),
                (0.130, 0.022),
                (0.175, 0.034),
                (0.30, 0.026),
                (0.47, 0.015),
            ],
            top: 0.0125,
            sleeve: vec![
                (0.0, 0.0135, 0.022),
                (0.40, 0.015, 0.036),
                (0.70, 0.017, 0.058),
                (1.0, 0.020, 0.084),
            ],
            // It falls past the feet, not round them.
            least: [vec![(-0.60, -0.30), (-0.50, 0.010)], over_belt(b)].concat(),
        },
    );
    // Below the hips it falls as a skirt does, wider and wider.
    let falls = skirt(
        b,
        &[
            (low, 0.290, 0.240),
            (0.45, 0.245, 0.195),
            (0.75, 0.212, 0.162),
            (hip, 0.196, 0.142),
        ],
        0.016,
        9.0,
        0.0220,
    );
    let w = field(move |p| {
        let q = p.x.atan2(p.z);
        let above = ss(waist + 0.15, waist + 0.045, p.y) * ss(waist + 0.004, waist + 0.030, p.y);
        let below = ss(hip + 0.10, hip - 0.02, p.y);
        let mut d = 0.0;
        if below < 1.0 {
            d += (w(p) - 0.0034 * above * flutes(q, 14.0)) * (1.0 - below);
        }
        if below > 0.0 {
            // The hands of the resting figure hang beside it.
            d += falls(p) * below;
        }
        d
    });
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0070);
    // The sleeve hangs in long folds from the elbow.
    for (a0, a1, high) in [
        (120.0, 165.0, 0.0090),
        (200.0, 190.0, 0.0090),
        (75.0, 105.0, 0.0070),
        (-110.0, -130.0, 0.0070),
    ] {
        let fold: Vec<Vec3> = (0..6)
            .map(|i| {
                let u = i as f32 / 5.0;
                on_arm(
                    b,
                    &w,
                    line.elbow - 0.10 + (line.wrist - line.elbow + 0.16) * u,
                    a0 + (a1 - a0) * u,
                    0.0,
                )
            })
            .collect();
        folds.add(&fold, high, 0.017, 0);
    }
    let n = Neck::new(b, -0.002, [0.086, 0.096], 0.030);
    // The open front: a deep neck down to the sash, and below it a gap that
    // widens to the hem.
    let gap = move |y: f32| {
        if y > waist {
            -0.006 + 0.076 * ((y - waist) / (neck.y - waist)).max(0.0).powf(0.9)
        } else {
            -0.006 + 0.075 * ((waist - y) / (waist - low)).powf(1.2)
        }
    };
    let open = move |p: Vec3| {
        let x = if p.z > 0.0 {
            gap(p.y) - p.x.abs()
        } else {
            -0.5
        };
        n.hole(p).max(x)
    };
    let hem = move |p: Vec3| low + 0.004 * (p.x.atan2(p.z) * 3.0).sin();
    let border = {
        let line = line.clone();
        move |p: Vec3| -> f32 {
            let at = line.find(p);
            if p.x.abs() > 0.24 && at.off - at.reach < 0.16 && at.down > 0.10 {
                return line.wrist + 0.012 - 0.036 - at.down;
            }
            (-open(p) - 0.034).min(p.y - hem(p) - 0.050)
        }
    };
    let w = {
        let border = border.clone();
        field(move |p| {
            let d = w(p) - folds.at(p);
            if d.abs() > 0.02 {
                return d;
            }
            let off = border(p);
            d - 0.0022 * ss(0.003, -0.002, off) + 0.0014 * bell((off + 0.008) / 0.0022)
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.70, low - 0.03, -0.36),
        Vec3::new(0.70, neck.y + 0.10, 0.40),
        0.0028,
    );
    let long = line.wrist + 0.012;
    shell(&mut f, &w, 0.0080, move |p| {
        let at = if p.x.abs() > 0.30 {
            line.along(p) - long
        } else {
            -1.0
        };
        open(p).max(hem(p) - p.y).max(at)
    });
    f.paint(TRIM, border);
    let own = w.clone();
    f.add(SASH, 0.0020, move |p| {
        let pleat = 0.0014 * (((p.y - waist) / 0.017 + 0.7 * p.x.atan2(p.z).sin()) * TAU).cos();
        belt(
            own(p) - pleat,
            p,
            p.y,
            [waist - 0.030, waist + 0.026],
            0.0070,
        )
    });
    // The knot at the side, and its two ends.
    let at = |x: f32, y: f32, lift: f32| front(&w, x, y, lift);
    let knot = at(0.052, waist - 0.004, 0.010);
    f.add(SASH, 0.006, move |p| {
        let q = (p - knot) / Vec3::new(0.022, 0.026, 0.016);
        (q.length() - 1.0) * 0.016
    })
    .near(knot, 0.03);
    for (x0, x1, long) in [(0.046, 0.070, 0.34), (0.058, 0.104, 0.27)] {
        let top = waist - 0.012;
        f.sheet(SASH, 0.003, 0.0032, [30, 6], |u, v| {
            let y = top - long * u;
            let wide = 0.010 + 0.014 * u.sqrt();
            let x = x0 + (x1 - x0) * u + (v - 0.5) * 2.0 * wide;
            at(
                x,
                y,
                0.0065 + 0.0035 * (v * 9.0 + u * 2.0).sin() * (1.0 - u * 0.4),
            )
        });
    }
    vec![f]
}

/// A cloak from the shoulders to the calf, clasped at the throat, its hood
/// down. It hangs behind the arms.
pub fn cloak(b: &Body) -> Vec<Form> {
    let (hip, neck, arm) = (b.hip(), b.neck(), b.shoulder());
    let low = 0.24;
    let soft = b.flesh(true);
    let line = b.arm.clone();
    let keys = [
        (low, 0.330),
        (hip, 0.275),
        (arm.y - 0.20, 0.262),
        (arm.y - 0.06, 0.262),
    ];
    let deep = [
        (low, 0.215),
        (hip, 0.165),
        (arm.y - 0.20, 0.118),
        (arm.y - 0.06, 0.085),
    ];
    // Its middle line runs behind the arms.
    let z0 = move |y: f32| {
        keyed(
            &[
                (low, -0.050),
                (arm.y - 0.25, -0.066),
                (arm.y - 0.05, -0.030),
            ],
            y,
        )
    };
    let w = field(move |p| {
        let up = ss(arm.y - 0.130, arm.y - 0.020, p.y);
        let mut d = 0.0;
        if up < 1.0 {
            let q = p.x.atan2(-(p.z - z0(p.y)));
            let fall = ss(arm.y - 0.05, low, p.y);
            let (rx, rz) = (keyed(&keys, p.y), keyed(&deep, p.y));
            let (a, c) = (p.x / rx, (p.z - z0(p.y)) / rz);
            let g = a.hypot(c).max(1e-3);
            let oval = (g - 1.0) * g / (a / rx).hypot(c / rz).max(1e-3);
            d += (oval - (0.006 + 0.022 * fall) * flutes(q, 8.0)) * (1.0 - up);
        }
        if up > 0.0 {
            let at = line.find(p);
            let off = if p.x.abs() > arm.x {
                soft(p).max(at.down - 0.30)
            } else {
                soft(p)
            };
            d += (off - 0.0220) * up;
        }
        d
    });
    // How far in from its edge a place is: the throat, over the shoulder, and
    // down behind the arm.
    let inside = move |p: Vec3| {
        let x = p.x.abs();
        let front = keyed(
            &[
                (arm.y - 0.35, z0(arm.y - 0.35) + 0.012),
                (arm.y - 0.18, -0.060),
                (arm.y - 0.09, -0.060),
                (arm.y - 0.05, -0.050),
                (arm.y - 0.02, -0.015),
                (arm.y + 0.01, 0.030),
                (arm.y + 0.03, 0.060),
                (neck.y + 0.03, 0.130),
            ],
            p.y,
        );
        // Over the shoulder and down behind the arm in one line, into the side
        // of the back.
        let end = keyed(
            &[
                (arm.y - 0.30, 0.420),
                (arm.y - 0.20, 0.300),
                (arm.y - 0.12, 0.262),
                (arm.y - 0.04, arm.x + 0.054),
                (arm.y + 0.06, arm.x + 0.048),
            ],
            p.y,
        ) - x;
        let below = if p.y < arm.y - 0.35 {
            z0(p.y) + 0.012
        } else {
            front
        };
        // Drawn together at the throat.
        let throat = if x < 0.07 {
            0.030 + (p.y - neck.y + 0.045) * 1.2
        } else {
            -0.5
        };
        join((below - p.z).max(throat), end, 0.055)
    };
    let n = Neck::new(b, 0.0, [0.090, 0.100], 0.034);
    let hem = move |p: Vec3| low + 0.010 * (p.x.atan2(-p.z) * 2.0).cos();
    let mut f = Form::new(
        Vec3::new(-0.40, low - 0.03, -0.32),
        Vec3::new(0.40, neck.y + 0.12, 0.20),
        0.0028,
    );
    {
        let inside = inside.clone();
        shell(&mut f, &w, 0.0080, move |p| {
            meet(-inside(p), hem(p) - p.y, 0.02).max(n.hole(p))
        });
    }
    f.paint(TRIM, move |p| inside(p).min(p.y - hem(p)) - 0.030);
    hood(&mut f, &w, &n, 1.10);
    // The clasp: two bosses and a chain.
    let two = [-1.0f32, 1.0].map(|side| front(&w, side * 0.052, neck.y - 0.035, 0.002));
    let line: Vec<Vec3> = (0..=12)
        .map(|i| {
            let u = i as f32 / 12.0;
            two[0].lerp(two[1], u) + Vec3::new(0.0, -0.024 * (4.0 * u * (1.0 - u)), 0.006)
        })
        .collect();
    let mut clasp = Form::new(
        two[0] - Vec3::splat(0.045),
        two[1] + Vec3::splat(0.035),
        0.0018,
    );
    clasp.add(METAL, 0.0, move |p| {
        let links = 0.0010 * (p.x / 0.0075 * TAU).cos();
        cord(&line, p) - 0.0032 - links
    });
    for c in two {
        clasp.add(METAL, 0.001, move |p| {
            let q = p - c;
            let r = q.x.hypot(q.y);
            edge(
                r - 0.0165,
                q.z.abs() - 0.0045 - 0.002 * bell(r / 0.006) + 0.0012 * bell((r - 0.0115) / 0.002),
                0.002,
            )
        });
    }
    vec![f, clasp]
}

/// A breastplate with a ridge down its middle, rolled edges and three lames
/// over the hips, on a leather lining.
pub fn breastplate(b: &Body) -> Vec<Form> {
    const LEATHER: usize = 3;
    let (hip, arm) = (b.hip(), b.shoulder());
    let waist = hip + 0.115;
    let base = hang(
        b,
        &Hang {
            lean: [0.16, 0.30, 0.20],
            hull: 0.98,
            low: -0.10,
            ease: vec![
                (-0.10, 0.044),
                (0.02, 0.034),
                (0.115, 0.020),
                (0.20, 0.024),
                (0.30, 0.026),
                (0.45, 0.019),
            ],
            top: 0.0170,
            sleeve: vec![(0.0, 0.0180, 0.018)],
            least: vec![(0.0, 0.0360), (0.115, 0.0290), (0.30, 0.0190)],
        },
    );
    let n = Neck::new(b, 0.002, [0.100, 0.112], 0.004);
    let arms = Armhole::new(b, 0.140, 0.125);
    let open = move |p: Vec3| n.hole(p).max(arms.hole(p));
    // The plate itself: a keel in front, a hollow down the back.
    let w: Field = {
        let base = base.clone();
        field(move |p| {
            let chest = ss(waist, waist + 0.10, p.y) * ss(arm.y + 0.02, arm.y - 0.06, p.y);
            let keel = if p.z > 0.0 {
                0.0120
                    * (1.0 - (p.x.abs() / 0.055).min(1.0)).powf(1.5)
                    * ss(waist - 0.02, waist + 0.10, p.y)
                    * ss(arm.y + 0.03, arm.y - 0.08, p.y)
            } else {
                -0.0050 * bell(p.x / 0.030) * chest
            };
            base(p) - keel
        })
    };
    let rim = {
        let open = open.clone();
        move |p: Vec3| -open(p)
    };
    let plate = {
        let (w, rim) = (w.clone(), rim.clone());
        field(move |p| {
            let off = rim(p);
            // Rolled edges, and a line cut in beside them.
            let roll =
                0.0042 * bell((off - 0.0045) / 0.0050) - 0.0014 * bell((off - 0.0175) / 0.0020);
            let foot = 0.0040 * bell((p.y - waist + 0.012) / 0.0060);
            w(p) - roll - foot
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.27, hip - 0.13, -0.24),
        Vec3::new(0.27, b.neck().y + 0.10, 0.29),
        0.0024,
    );
    {
        let open = open.clone();
        shell(&mut f, &plate, 0.0065, move |p| {
            open(p).max(waist - 0.016 - p.y)
        });
    }
    {
        // The borders are of another metal, and the breast bears a device.
        let rim = rim.clone();
        f.paint(TRIM, move |p| rim(p).min(p.y - waist + 0.004) - 0.0165);
        let at = arm.y - 0.075;
        f.paint(TRIM, move |p| {
            let (x, y) = (p.x.abs(), p.y - at);
            let star = (x / 0.030).powf(0.62)
                + (y.abs() / if y > 0.0 { 0.042 } else { 0.085 }).powf(0.62)
                - 1.0;
            if p.z > 0.0 { star * 0.02 } else { 1.0 }
        });
    }
    // The lames: each a skirt that ends over the next.
    for k in 0..3 {
        let top = waist + 0.004 - 0.045 * k as f32;
        let base = base.clone();
        let own = field(move |p| {
            let flare = 0.10 * (top - p.y) + 0.0035 * k as f32;
            let hem = 0.0026 * bell((p.y - top + 0.050) / 0.0045);
            base(p) - 0.0010 - flare.max(-0.002) - hem
        });
        let lame = own.clone();
        // Parted at the sides, where straps run over them.
        f.add(0, 0.0, move |p| {
            let d = lame(p);
            let slab = meet(d, -(d + 0.0060), 0.0025);
            let arc = 0.010 * bell(p.x / 0.09);
            slab.max(top - 0.056 - arc - p.y)
                .max(p.y - top - 0.012)
                .max(p.x.abs() - 0.25)
        });
        f.paint(super::cloth::LINING, move |p| {
            (own(p) + 0.0040)
                .max(p.y - top + 0.004)
                .max(top - 0.075 - p.y)
        });
    }
    // Straps with their buckles at the sides.
    let own = w.clone();
    f.add(LEATHER, 0.0, move |p| {
        let q = p.z.atan2(p.x.abs()) * 0.17;
        let strap = (p.y - waist - 0.055).abs().min((p.y - waist - 0.115).abs());
        edge(
            (own(p) - 0.0045).max(-own(p)),
            (strap - 0.0085).max(q.abs() - 0.055).max(0.05 - p.x.abs()),
            0.0018,
        )
    });
    let rivets: Vec<Vec3> = [(0.060, arm.y - 0.250), (0.105, arm.y - 0.215)]
        .iter()
        .map(|&(x, y)| front(&w, x, y, 0.0))
        .collect();
    vec![f, buttons(&w, &rivets, 0.0058, TRIM, true)]
}

/// A suit's upper from another century: close, closed to a high collar, with
/// hard plates over the shoulders, the chest and the forearms, and bright
/// lines between them.
pub fn suit(b: &Body) -> Vec<Form> {
    const PLATE: usize = 3;
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let w = hang(
        b,
        &Hang {
            lean: [0.26, 0.46, 0.32],
            hull: 0.75,
            low: -0.02,
            ease: vec![(0.0, 0.016), (0.16, 0.013), (0.45, 0.012)],
            top: 0.0120,
            sleeve: vec![
                (0.0, 0.0125, 0.0140),
                (0.5, 0.0125, 0.0140),
                (1.0, 0.0120, 0.0130),
            ],
            least: vec![(0.145, 0.0265), (0.215, 0.0130)],
        },
    );
    let mut folds = Folds::default();
    folds.waist(b, &w, 0.0030);
    folds.sleeve(b, &w, 0.0034);
    // Where the hard plates lie: below nought on them.
    let plates = {
        let line = line.clone();
        move |p: Vec3| -> f32 {
            let x = p.x.abs();
            let at = line.find(p);
            if x > arm.x + 0.005 && at.off - at.reach < 0.06 && at.down > 0.02 {
                let turn = at.angle.to_degrees();
                // The cap of the shoulder, and the guard of the forearm.
                let cap = (at.down - 0.105 - 0.030 * bell(turn / 40.0))
                    .max((turn.abs() - 100.0) * 0.0012);
                let guard = (line.elbow + 0.050 - at.down)
                    .max(at.down - line.wrist + 0.030)
                    .max((turn.abs() - 118.0) * 0.0007);
                return cap.min(guard);
            }
            // The breast: from the shoulder to a slant under the chest, parted
            // down the middle; the back alike, with a spine between.
            let part = if p.z > 0.0 { 0.017 } else { 0.026 };
            let foot = arm.y
                - if p.z > 0.0 {
                    0.165 + 0.35 * (x - 0.06).max(0.0)
                } else {
                    0.190 - 0.25 * x
                };
            let breast = (part - x)
                .max(foot - p.y)
                .max(p.y - arm.y - 0.030 - 0.10 * (x - 0.09));
            // A plate low on each side of the belly.
            let side = (0.072 + 0.10 * (p.y - hip - 0.10) - x)
                .max(p.y - hip - 0.185)
                .max(hip + 0.060 - p.y);
            if p.z > 0.02 { breast.min(side) } else { breast }
        }
    };
    let quilt = {
        let line = line.clone();
        move |p: Vec3| -> f32 {
            // Between the plates the cloth is ribbed at the waist and the
            // inside of the elbow.
            let x = p.x.abs();
            let at = line.find(p);
            if x > arm.x + 0.03 && at.off - at.reach < 0.06 {
                0.0011 * ((at.down / 0.0125) * TAU).cos() * bell((at.down - line.elbow) / 0.030)
            } else {
                0.0012
                    * ((p.y / 0.0135) * TAU).cos()
                    * ss(hip + 0.20, hip + 0.18, p.y)
                    * ss(hip + 0.05, hip + 0.07, p.y)
            }
        }
    };
    let own = {
        let plates = plates.clone();
        field(move |p| {
            let d = w(p) - folds.at(p);
            if d.abs() > 0.025 {
                return d;
            }
            let off = plates(p);
            // Raised, bevelled, with a gutter that holds the light.
            d - 0.0052 * ss(0.0010, -0.0045, off) + 0.0014 * bell((off - 0.0040) / 0.0022)
                - quilt(p) * ss(0.004, 0.012, off)
        })
    };
    let level = move |p: Vec3| p.y - neck.y + 0.32 * p.z;
    let mut f = Form::new(
        Vec3::new(-0.66, hip - 0.04, -0.22),
        Vec3::new(0.66, neck.y + 0.12, 0.26),
        0.0025,
    );
    let long = line.wrist - 0.002;
    {
        let line = line.clone();
        shell(&mut f, &own, 0.0070, move |p| {
            (level(p) - 0.045)
                .max(hip - 0.010 - p.y)
                .max(if p.x.abs() > 0.2 {
                    line.along(p) - long
                } else {
                    -1.0
                })
        });
    }
    {
        let plates = plates.clone();
        let line = line.clone();
        f.paint(PLATE, plates.clone());
        f.paint(TRIM, move |p| {
            let off = plates(p);
            (off - 0.0040).abs() - 0.0026
                + if p.x.abs() > 0.2 && line.along(p) < 0.0 {
                    1.0
                } else {
                    0.0
                }
        });
    }
    // The collar stands away from the neck, open in front.
    let skin = b.soft.clone();
    f.add(PLATE, 0.004, move |p| {
        let up = level(p);
        let q = Vec3::new(p.x, 0.0, p.z - 0.006 - 0.10 * up);
        let r = (q.x / 0.078).hypot(q.z / if q.z > 0.0 { 0.092 } else { 0.076 });
        let off = ((r - 1.0) * 0.080).max(0.004 - skin.at(p));
        let top = 0.074 - 0.030 * ss(0.030, 0.075, p.z);
        let gap = if p.z > 0.0 {
            0.016 + 0.25 * (up - 0.030).max(0.0) - p.x.abs()
        } else {
            -0.5
        };
        edge(
            (off - 0.004).abs() - 0.0042,
            (up - top).max(0.012 - up).max(gap),
            0.0035,
        )
    });
    // The fastening down the middle, and a band round the foot of it.
    let o = own.clone();
    f.add(TRIM, 0.0, move |p| {
        edge(
            (o(p) - 0.0022).max(-0.003 - o(p)),
            (p.x.abs() - 0.0048)
                .max(-p.z)
                .max(level(p) - 0.020)
                .max(hip + 0.045 - p.y),
            0.0014,
        )
    });
    let o = own.clone();
    f.add(PLATE, 0.0, move |p| {
        belt(o(p), p, p.y, [hip + 0.004, hip + 0.042], 0.0042)
    });
    let o = own.clone();
    f.add(METAL, 0.0, move |p| {
        edge(
            (o(p) - 0.0078).max(-o(p)),
            (p.x.abs() - 0.026)
                .max((p.y - hip - 0.023).abs() - 0.0150)
                .max(-p.z),
            0.0040,
        )
    });
    vec![f]
}
