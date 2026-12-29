//! Everyday coats: what is worn over everything else, longer than a jacket.

use std::f32::consts::TAU;

use glam::Vec3;

use super::body::{Body, bell, from, keyed, ss};
use super::cloth::{
    Collar, Folds, Hang, MAIN, Neck, belt, buttons, collar, cord, fall, flutes, front, hang, shell,
    skirt,
};
use super::everyday::{Vee, cuffed, on_sleeve, room, throat, turned};
use super::form::{Field, Form, edge, field, meet};
use super::overs::{METAL, gorge, hood, lapel, over_belt};

/// The third part of a garment: its buttons.
const HORN: usize = 2;
/// The fourth: belts and straps.
const STRAP: usize = 3;

/// The cloth from above.
fn above(w: &Field, x: f32, z: f32, y: f32, lift: f32) -> Vec3 {
    fall(w, Vec3::new(x, y + 0.20, z), Vec3::NEG_Y, lift)
}

/// A trench coat to the knee: double breasted, wide lapels and a big collar,
/// flaps on the shoulders, a storm flap before and a cape behind, drawn in by
/// a belt whose end hangs loose.
pub fn trench(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let (waist, low) = (hip + 0.118, hip - 0.500);
    let w = hang(
        b,
        &Hang {
            lean: [0.06, 0.20, 0.13],
            hull: 0.94,
            low: low - hip,
            ease: vec![
                (-0.10, 0.040),
                (0.095, 0.024),
                (0.140, 0.024),
                (0.190, 0.034),
                (0.32, 0.027),
                (0.47, 0.017),
            ],
            top: 0.0140,
            sleeve: vec![
                (0.0, 0.0150, 0.024),
                (0.40, 0.0155, 0.028),
                (0.85, 0.0170, 0.026),
                (1.0, 0.0190, 0.024),
            ],
            least: [vec![(-0.60, -0.30), (-0.50, 0.010)], over_belt(b)].concat(),
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.245, 0.200),
            (low + 0.25, 0.222, 0.172),
            (hip, 0.198, 0.144),
        ],
        0.020,
        8.0,
        0.0150,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0050);
    folds.sleeve(b, &w, 0.0070);
    // Below the belt the front parts a little.
    let gap =
        move |y: f32| -0.006 + 0.056 * ((waist - 0.06 - y) / (waist - low)).max(0.0).powf(1.3);
    let vee = Vee {
        foot: hip + 0.268,
        top: neck.y - 0.02,
        wide: 0.070,
        bow: 0.80,
    };
    let storm = {
        let line = line.clone();
        move |p: Vec3| -> f32 {
            // Below nought on the flap before and the cape behind.
            if on_sleeve(&line, p, arm.x + 0.004).is_some_and(|(down, _)| down > 0.012) {
                return 0.05;
            }
            let x = p.x.abs();
            let foot = if p.z > 0.0 {
                arm.y - 0.128 - 0.045 * bell((x - 0.105) / 0.055)
            } else {
                arm.y - 0.150 - 0.030 * bell(x / 0.09)
            };
            foot - p.y
        }
    };
    let welt = [
        Vec3::new(0.108, waist - 0.075, 0.0),
        Vec3::new(0.142, waist - 0.190, 0.0),
    ];
    let w: Field = {
        let (line, storm) = (line.clone(), storm.clone());
        field(move |p| {
            let q = p.x.atan2(p.z);
            let gather =
                ss(waist + 0.12, waist + 0.045, p.y) * ss(waist + 0.010, waist + 0.032, p.y);
            let below = ss(hip + 0.090, hip - 0.01, p.y);
            let mut d = 0.0;
            if below < 1.0 {
                d += (w(p) - folds.at(p) - 0.0034 * gather * flutes(q, 13.0)) * (1.0 - below);
            }
            if below > 0.0 {
                d += falls(p) * below;
            }
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
                return d + 0.0014 * bell((down - line.wrist + 0.012) / 0.0025);
            }
            d -= 0.0052 * ss(0.0015, -0.0015, storm(p));
            if p.z > 0.0 && p.y < vee.foot + 0.02 {
                let own = cord(&welt, Vec3::new(p.x.abs(), p.y, 0.0));
                d -= 0.0040 * ss(0.0125, 0.0100, own);
            }
            d
        })
    };
    let hem = move |p: Vec3| low + 0.004 * (p.x.atan2(p.z) * 3.0).sin();
    let n = Neck::new(b, -0.002, [0.092, 0.102], 0.034);
    let mut f = room(b, low - hip);
    {
        let line = line.clone();
        let long = line.wrist + 0.004;
        shell(&mut f, &w, 0.0085, move |p| {
            let part = if p.z > 0.0 && p.y < waist {
                gap(p.y) - p.x.abs()
            } else {
                -0.5
            };
            vee.open(p)
                .max(part)
                .max(n.hole(p))
                .max(hem(p) - p.y)
                .max(cuffed(&line, p, long))
        });
    }
    // The belt, its loops, its buckle, and the straps round the cuffs.
    let o = w.clone();
    f.add(STRAP, 0.0015, move |p| {
        belt(o(p), p, p.y, [waist - 0.0225, waist + 0.0225], 0.0066)
    });
    let o = w.clone();
    f.add(MAIN, 0.0010, move |p| {
        let q = (p.x.abs().atan2(p.z).to_degrees() - 92.0).abs();
        belt(o(p), p, p.y, [waist - 0.031, waist + 0.031], 0.0105).max(q * 0.0026 - 0.0085)
    });
    let o = w.clone();
    f.add(HORN, 0.0, move |p| {
        let (x, y) = (p.x.abs(), (p.y - waist).abs());
        let ring = edge(x - 0.030, y - 0.0310, 0.007).max(-edge(x - 0.0205, y - 0.0215, 0.005));
        edge(
            (o(p) - 0.0125).max(0.002 - o(p)),
            ring.min((x - 0.0030).max(y - 0.024)).max(-p.z),
            0.0018,
        )
    });
    {
        let (o, line) = (w.clone(), line.clone());
        f.add(STRAP, 0.0012, move |p| match on_sleeve(&line, p, 0.24) {
            Some((down, _)) => edge(
                (o(p) - 0.0050).max(-0.003 - o(p)),
                (down - line.wrist + 0.052).abs() - 0.0140,
                0.0020,
            ),
            None => 0.05,
        });
    }
    // The lapels, crossing wide, and the collar.
    let (lo, hi) = (vee.foot + 0.004, n.on(&w, 48.0, 0.0));
    let tip = Vec3::new(0.158, hi.y - 0.040, 0.0);
    let out = [
        Vec3::new(0.008, lo, 0.0),
        Vec3::new(0.092, lo + (tip.y - lo) * 0.28, 0.0),
        Vec3::new(0.136, lo + (tip.y - lo) * 0.68, 0.0),
        tip,
    ];
    let side = move |y: f32| vee.edge(y);
    lapel(&mut f, &w, [lo, hi.y], hi.x, &side, &out, 0.0085);
    let end = front(&w, 0.128, tip.y + 0.020, 0.0);
    let turned = turned(&w, &n, 0.052, end);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 48.0,
            stand: [0.028, 0.005],
            fall: &turned,
            thick: 0.0036,
            region: MAIN,
        },
    );
    gorge(&mut f, &w, &side, [hi.x, 0.124], tip.y);
    // The flaps on the shoulders.
    f.sheet(MAIN, 0.0025, 0.0032, [18, 8], |u, v| {
        let x = arm.x - 0.068 + 0.092 * u;
        let wide = 0.0165 + 0.006 * u;
        let long = if u < 0.12 { (u / 0.12).sqrt() } else { 1.0 };
        above(
            &w,
            x,
            arm.z + 0.002 + (v - 0.5) * 2.0 * wide * long.max(0.45),
            arm.y,
            0.0050,
        )
    })
    .both();
    let mut on = Vec::new();
    for (x, h) in [(0.060, 0.082), (0.064, -0.070), (0.078, -0.170)] {
        on.push(front(&w, x, waist + h, 0.0));
    }
    on.push(above(&w, arm.x - 0.050, arm.z + 0.002, arm.y, 0.0080));
    // The loose end of the belt, on its left alone.
    let mut end = Form::new(
        Vec3::new(0.010, waist - 0.26, 0.05),
        Vec3::new(0.150, waist + 0.04, 0.34),
        0.0022,
    );
    end.sheet(STRAP, 0.0, 0.0032, [30, 8], |u, v| {
        let (y, x) = (waist - 0.004 - 0.205 * u, 0.044 + 0.030 * u);
        let wide = 0.0195
            * if u > 0.92 {
                1.0 - 4.0 * (u - 0.92)
            } else {
                1.0
            };
        front(
            &w,
            x + (v - 0.5) * 2.0 * wide,
            y,
            0.0115 + 0.0020 * (v * 4.0 + u * 3.0).sin() * u,
        )
    });
    vec![f, buttons(&w, &on, 0.0118, HORN, true), end]
}

/// Where the rim of a hood that lies down behind the neck runs on the left,
/// from the middle of the back to its end in front: as [`hood`] has it.
fn rim(w: &Field, n: &Neck, size: f32) -> Vec<Vec3> {
    const N: usize = 48;
    const FROM: f32 = 14.0;
    let mut base: Vec<Vec3> = (0..=N)
        .map(|i| n.on(w, 180.0 + (FROM - 180.0) * i as f32 / N as f32, 0.002))
        .collect();
    for _ in 0..6 {
        let old = base.clone();
        for i in 1..N {
            base[i] = (old[i - 1] + old[i] * 2.0 + old[i + 1]) * 0.25;
        }
    }
    base.iter()
        .enumerate()
        .map(|(i, &base)| {
            let u = i as f32 / N as f32;
            let puff = size * (0.011 + 0.043 * ss(0.88, 0.22, u));
            base + n.out(base) * (puff * 0.86 + 0.004)
                + Vec3::Y * (size * (0.010 + 0.026 * bell((u - 0.50) / 0.26)))
        })
        .collect()
}

/// A padded winter coat to the thigh: closed under a broad band, drawn in at
/// the waist, two big pockets, and a wide hood edged with fur on its back.
pub fn parka(b: &Body) -> Vec<Form> {
    const FUR: usize = 2;
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let (waist, low) = (hip + 0.100, hip - 0.215);
    let cuff = line.wrist - 0.045;
    let w = hang(
        b,
        &Hang {
            lean: [0.04, 0.12, 0.08],
            hull: 0.97,
            low: low - hip,
            ease: vec![
                (-0.215, 0.062),
                (-0.05, 0.058),
                (0.080, 0.036),
                (0.115, 0.036),
                (0.190, 0.054),
                (0.32, 0.044),
                (0.47, 0.024),
            ],
            top: 0.0200,
            sleeve: vec![
                (0.0, 0.0240, 0.036),
                (0.30, 0.0270, 0.042),
                (0.60, 0.0270, 0.042),
                (0.84, 0.0260, 0.040),
                (0.92, 0.0190, 0.022),
                (1.0, 0.0180, 0.020),
            ],
            least: vec![(-0.215, 0.045), (0.090, 0.0385), (0.300, 0.026)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0090);
    folds.sleeve(b, &w, 0.0110);
    // The flap over the zip: as wide as a hand, down to the hem.
    let band = move |p: Vec3| if p.z > 0.0 { p.x.abs() - 0.034 } else { 0.05 };
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.04 {
                return d;
            }
            if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
                return d + 0.0022 * bell((down - cuff) / 0.0035);
            }
            let q = p.x.atan2(p.z);
            let gather = bell((p.y - waist) / 0.050) * ss(0.004, 0.016, (p.y - waist).abs());
            d -= 0.0055 * gather * flutes(q, 12.0) * ss(0.036, 0.060, p.x.abs().max(-p.z));
            d += 0.0045 * bell((p.y - waist) / 0.0050);
            d -= 0.0050 * ss(0.0015, -0.0020, band(p)) * ss(neck.y - 0.02, neck.y - 0.05, p.y);
            // Padding swells between the seams.
            let yoke = p.y - neck.y + 0.150;
            d + 0.0030 * bell(yoke / 0.0040) - 0.0030 * bell((yoke + 0.030) / 0.022)
        })
    };
    let n = Neck::new(b, 0.002, [0.090, 0.092], 0.034);
    let mut f = Form::new(
        Vec3::new(-0.74, low - 0.04, -0.34),
        Vec3::new(0.74, neck.y + 0.16, 0.34),
        0.0027,
    );
    let long = line.wrist + 0.004;
    let hem = move |p: Vec3| low - 0.020 * ss(0.02, -0.10, p.z);
    shell(&mut f, &w, 0.0110, move |p| {
        n.hole(p).max(hem(p) - p.y).max(cuffed(&line, p, long))
    });
    // The pockets: full bags under a flap.
    let o = w.clone();
    f.add(MAIN, 0.0030, move |p| {
        let (x, y) = ((p.x.abs() - 0.122).abs(), p.y - hip + 0.052);
        let bag = edge(x - 0.058, y.abs() - 0.066, 0.016);
        edge((o(p) - 0.0110).max(-0.004 - o(p)), bag.max(-p.z), 0.0070)
    });
    let o = w.clone();
    f.add(MAIN, 0.0010, move |p| {
        let (x, y) = ((p.x.abs() - 0.122).abs(), p.y - hip - 0.012);
        let flap = edge(x - 0.063, y.abs() - 0.024, 0.008);
        edge((o(p) - 0.0165).max(-0.002 - o(p)), flap.max(-p.z), 0.0030)
    });
    hood(&mut f, &w, &n, 1.32);
    // The fur, in tufts.
    let edge_of = rim(&w, &n, 1.32);
    let middle = Vec3::new(0.08, neck.y + 0.02, 0.0);
    f.add(FUR, 0.0030, move |p| {
        let d = cord(&edge_of, p);
        if d > 0.06 {
            return d - 0.03;
        }
        let q = p * 95.0;
        let tuft = (q.x + 1.3 * (q.y * 0.7).sin()).sin() * (q.y * 1.1 + 0.8 * q.z.sin()).sin()
            + 0.6 * (q.z * 1.2 + q.x * 0.6).sin();
        (d - 0.0250 - 0.0056 * tuft) * 0.75
    })
    .both()
    .near(middle, 0.28);
    let on: Vec<Vec3> = [
        neck.y - 0.085,
        waist + 0.14,
        waist + 0.045,
        waist - 0.075,
        waist - 0.185,
    ]
    .iter()
    .map(|&y| front(&w, 0.021, y, 0.0))
    .collect();
    vec![f, buttons(&w, &on, 0.0085, METAL, false)]
}

/// A jacket quilted in thick rolls, zipped up to a standing collar.
pub fn puffer(b: &Body) -> Vec<Form> {
    /// How high one roll is.
    const ROLL: f32 = 0.088;
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let low = hip - 0.020;
    let cuff = line.wrist - 0.030;
    let w = hang(
        b,
        &Hang {
            lean: [0.03, 0.10, 0.06],
            hull: 0.97,
            low: low - hip,
            ease: vec![
                (-0.02, 0.030),
                (0.03, 0.040),
                (0.15, 0.046),
                (0.32, 0.040),
                (0.47, 0.024),
            ],
            top: 0.0200,
            sleeve: vec![
                (0.0, 0.0240, 0.032),
                (0.30, 0.0280, 0.038),
                (0.70, 0.0260, 0.036),
                (0.93, 0.0170, 0.020),
                (1.0, 0.0140, 0.015),
            ],
            least: vec![(0.0, 0.032), (0.090, 0.0385), (0.300, 0.026)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0040);
    // Full between the seams, and drawn in along them.
    let roll = |along: f32| {
        let t = (along / ROLL).rem_euclid(1.0) * 2.0 - 1.0;
        0.0190 * (1.0 - t * t).max(0.0).powf(0.55) - 0.0110
    };
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.05 {
                return d;
            }
            let sleeve = on_sleeve(&line, p, arm.x - 0.05);
            let on = sleeve.map_or(0.0, |(down, _)| ss(0.0, 0.050, down));
            let small = |phase: f32, turn: f32| 0.0016 * (turn * 11.0 + phase * 1.7).sin();
            let turn = p.x.atan2(p.z);
            let trunk = roll(p.y - low - 0.022) * ss(low + 0.018, low + 0.030, p.y)
                + small(((p.y - low - 0.022) / ROLL).floor(), turn);
            let arm = sleeve.map_or(0.0, |(down, angle)| {
                roll(cuff - down) * ss(cuff + 0.002, cuff - 0.010, down)
                    + small(((cuff - down) / ROLL).floor(), angle)
            });
            d -= trunk * (1.0 - on) + arm * on;
            // The zip draws both sides in.
            let near = if p.z > 0.0 { p.x.abs() } else { 1.0 };
            d + 0.0070 * bell(near / 0.0140) - 0.0045 * ss(0.0055, 0.0035, near)
        })
    };
    let n = Neck::new(b, 0.002, [0.090, 0.088], 0.034);
    let mut f = Form::new(
        Vec3::new(-0.74, low - 0.05, -0.32),
        Vec3::new(0.74, neck.y + 0.18, 0.34),
        0.0027,
    );
    let long = line.wrist + 0.002;
    shell(&mut f, &w, 0.0100, move |p| {
        n.hole(p)
            .max(low - p.y)
            .max(p.y - neck.y - 0.070)
            .max(cuffed(&line, p, long))
    });
    f.paint(
        HORN,
        move |p| {
            if p.z > 0.0 { p.x.abs() - 0.0055 } else { 0.05 }
        },
    );
    // The collar: two rolls round the neck, open in front.
    let throat = throat(b);
    let soft = b.soft.clone();
    f.add(MAIN, 0.010, move |p| {
        let up = p.y - neck.y + 0.42 * p.z;
        let lean = 0.10 * up.max(0.0);
        let off = (throat(p) - 0.022 - lean).max(0.006 - soft.at(p));
        let t = (up / 0.052).rem_euclid(1.0) * 2.0 - 1.0;
        let full = 0.0075 + 0.0060 * (1.0 - t * t).max(0.0).sqrt();
        let part = if p.z > 0.0 {
            0.003 + 0.35 * (up - 0.012).max(0.0) - p.x.abs()
        } else {
            -0.5
        };
        edge(
            off.abs() - full,
            (up - 0.100).max(-0.004 - up).max(part),
            0.0090,
        )
    });
    vec![f]
}

/// A long soft cardigan, worn open: a broad ribbed band runs down both fronts
/// and lies round the neck as a shawl; wide sleeves, two patch pockets.
pub fn cardigan(b: &Body) -> Vec<Form> {
    const BAND: usize = 2;
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let low = hip - 0.290;
    let cuff = line.wrist - 0.060;
    let keys = from(
        &[(-0.29, 0.092), (0.02, 0.070), (0.22, 0.060), (0.42, 0.062)],
        hip,
    );
    let side = move |y: f32| keyed(&keys, y);
    let w = hang(
        b,
        &Hang {
            lean: [0.05, 0.20, 0.12],
            hull: 0.94,
            low: low - hip,
            ease: vec![
                (-0.29, 0.046),
                (0.0, 0.036),
                (0.17, 0.028),
                (0.32, 0.022),
                (0.45, 0.015),
            ],
            top: 0.0125,
            sleeve: vec![
                (0.0, 0.0135, 0.022),
                (0.40, 0.0160, 0.034),
                (0.78, 0.0180, 0.046),
                (0.885, 0.0140, 0.018),
                (1.0, 0.0140, 0.016),
            ],
            least: vec![
                (-0.29, 0.030),
                (0.145, 0.026),
                (0.215, 0.0150),
                (0.42, 0.0130),
            ],
        },
    );
    let w = {
        let side = side.clone();
        field(move |p| {
            let near = if p.z > 0.0 {
                (p.x.abs() - side(p.y)).max(0.0)
            } else {
                1.0
            };
            let fall = ss(hip + 0.16, low, p.y);
            w(p) - 0.012 * bell(near / 0.06) * fall - 0.0100 * fall * flutes(p.x.atan2(p.z), 7.0)
        })
    };
    let mut folds = Folds::default();
    folds.sleeve(b, &w, 0.0075);
    folds.pulls(b, &w, 0.0055);
    let rib = |along: f32| {
        let wave = (along * TAU).cos();
        0.0018 * wave.signum() * wave.abs().powf(0.6)
    };
    let foot = low + 0.052;
    let w: Field = {
        let (line, side) = (line.clone(), side.clone());
        field(move |p| {
            let d = w(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, angle)) = on_sleeve(&line, p, 0.24) {
                return d
                    - rib(angle * 11.0 / TAU) * ss(cuff, cuff + 0.006, down)
                    - 0.0020 * bell((down - cuff) / 0.0040);
            }
            let across = if p.z > 0.0 {
                p.x.abs() - side(p.y)
            } else {
                1.0
            };
            if across < 0.050 && p.y < neck.y - 0.03 {
                // The band: ribs along it, and proud of the cloth beside it.
                let on = ss(0.050, 0.046, across);
                return d - on * (0.0036 + rib(across / 0.0155));
            }
            d - rib(p.x.atan2(p.z) * 44.0 / TAU) * ss(foot, foot - 0.006, p.y)
                - 0.0020 * bell((p.y - foot) / 0.0040)
        })
    };
    let n = Neck::new(b, -0.002, [0.082, 0.092], 0.034);
    let mut f = room(b, low - hip);
    {
        let (line, side) = (line.clone(), side.clone());
        let long = line.wrist;
        shell(&mut f, &w, 0.0085, move |p| {
            let open = if p.z > 0.01 {
                side(p.y) - p.x.abs()
            } else {
                -0.5
            };
            meet(open, low - p.y, 0.012)
                .max(n.hole(p))
                .max(cuffed(&line, p, long))
        });
    }
    {
        let side = side.clone();
        f.paint(BAND, move |p| {
            if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
                return cuff - down;
            }
            let across = if p.z > 0.0 && p.y < neck.y {
                p.x.abs() - side(p.y) - 0.049
            } else {
                1.0
            };
            across.min(p.y - foot)
        });
    }
    // The pockets.
    let o = w.clone();
    f.add(MAIN, 0.0020, move |p| {
        let (x, y) = ((p.x.abs() - 0.156).abs(), p.y - hip + 0.085);
        let bag = edge(x - 0.050, y.abs() - 0.064, 0.010);
        let top = 0.0022 * ss(0.040, 0.043, y);
        edge(
            (o(p) - 0.0060 - top).max(-0.003 - o(p)),
            bag.max(-p.z),
            0.0035,
        )
    });
    // The shawl: the band rolls over from the chest up and round the neck.
    let (lo, hi) = (hip + 0.175, n.on(&w, 46.0, 0.0));
    let tip = Vec3::new(0.124, hi.y - 0.022, 0.0);
    let out = [
        Vec3::new(side(lo) + 0.003, lo, 0.0),
        Vec3::new(0.102, lo + (tip.y - lo) * 0.35, 0.0),
        Vec3::new(0.124, lo + (tip.y - lo) * 0.72, 0.0),
        tip,
    ];
    lapel(&mut f, &w, [lo, hi.y], hi.x, &side, &out, 0.0105);
    gorge(&mut f, &w, &side, [hi.x, 0.112], tip.y - 0.006);
    let end = front(&w, 0.124, tip.y - 0.010, 0.0);
    let fall = turned(&w, &n, 0.052, end);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 48.0,
            stand: [0.024, 0.010],
            fall: &fall,
            thick: 0.0046,
            region: MAIN,
        },
    );
    f.paint(BAND, move |p| {
        // All that lies over the shoulders and the chest as the shawl does.
        0.0055 - w(p) + 10.0 * (lo - 0.01 - p.y).max(0.0) + 10.0 * (p.x.abs() - 0.16).max(0.0)
    });
    vec![f]
}
