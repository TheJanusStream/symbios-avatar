//! What is worn over a top.

use glam::Vec3;

use super::body::{Body, bell, from, keyed, ss};
use super::cloth::{
    Armhole, Collar, Folds, Hang, LINING, MAIN, Neck, back, buttons, collar, cord, curve, front,
    hang, laid, on_arm, round, seam, shell,
};
use super::form::{Field, Form, edge as edge2, field, meet};

/// Buttons, which are the third part of what is tailored.
const HORN: usize = 2;
pub const METAL: usize = 4;

/// The box round an over with sleeves, from `low` above the hip.
fn room(b: &Body, low: f32) -> Form {
    let (y, x) = (b.hip() + low - 0.05, 0.67 + if b.man { 0.05 } else { 0.0 });
    let wide = if low < -0.1 { 0.34 } else { 0.27 };
    Form::new(
        Vec3::new(-x, y, -wide),
        Vec3::new(x, b.neck().y + 0.14, wide + 0.03),
        0.0025,
    )
}

/// What tells one tailored piece from another; heights are counted from the hip.
struct Cut {
    hem: f32,
    /// How round the front corner of the hem is.
    round: f32,
    ease: Vec<(f32, f32)>,
    lean: [f32; 3],
    /// How far from the middle the open front's edge lies, by height.
    edge: Vec<(f32, f32)>,
    /// Where the lapel begins, and how wide it is.
    lapel: f32,
    wide: f32,
    flap: f32,
    buttons: Vec<f32>,
    /// How high the creases of a fitted waist stand, and a skirt's folds.
    waist: f32,
    skirt: f32,
    /// Patch pockets with pens in them instead of flaps.
    bags: bool,
}

/// Her short jacket, worn open: lapels, a collar, two buttons, flap pockets.
pub fn jacket(b: &Body) -> Vec<Form> {
    tailored(
        b,
        &Cut {
            hem: 0.040,
            round: 0.07,
            ease: vec![(0.03, 0.026), (0.17, 0.017), (0.32, 0.015), (0.45, 0.012)],
            lean: [0.10, 0.36, 0.20],
            edge: vec![(0.02, 0.074), (0.19, 0.046)],
            lapel: 0.175,
            wide: 1.0,
            flap: 0.112,
            buttons: vec![0.157, 0.092],
            waist: 0.0042,
            skirt: 0.0,
            bags: false,
        },
    )
}

/// Her long coat, open, with wide lapels.
pub fn coat(b: &Body) -> Vec<Form> {
    tailored(
        b,
        &Cut {
            hem: -0.43,
            round: 0.025,
            ease: vec![
                (-0.44, 0.050),
                (0.03, 0.032),
                (0.17, 0.024),
                (0.32, 0.019),
                (0.45, 0.014),
            ],
            lean: [0.06, 0.30, 0.16],
            edge: vec![(-0.40, 0.100), (0.02, 0.080), (0.19, 0.056)],
            lapel: 0.150,
            wide: 1.12,
            flap: 0.045,
            buttons: vec![0.130, 0.040, -0.050],
            waist: 0.0040,
            skirt: 0.0130,
            bags: false,
        },
    )
}

/// His: straighter, and a little roomier.
pub fn overcoat(b: &Body) -> Vec<Form> {
    tailored(
        b,
        &Cut {
            hem: -0.46,
            round: 0.025,
            ease: vec![
                (-0.44, 0.050),
                (0.03, 0.032),
                (0.17, 0.030),
                (0.32, 0.024),
                (0.47, 0.016),
            ],
            lean: [0.03, 0.12, 0.08],
            edge: vec![(-0.40, 0.100), (0.02, 0.080), (0.19, 0.056)],
            lapel: 0.210,
            wide: 1.12,
            flap: 0.045,
            buttons: vec![0.190, 0.100, 0.010],
            waist: 0.0,
            skirt: 0.0130,
            bags: false,
        },
    )
}

/// A coat for the laboratory: straight and plain, worn open, with patch
/// pockets and pens in the one on the breast.
pub fn lab_coat(b: &Body) -> Vec<Form> {
    tailored(
        b,
        &Cut {
            hem: -0.40,
            round: 0.012,
            ease: vec![
                (-0.44, 0.046),
                (0.03, 0.034),
                (0.17, 0.030),
                (0.32, 0.022),
                (0.47, 0.014),
            ],
            lean: [0.03, 0.10, 0.07],
            edge: vec![(-0.40, 0.088), (0.02, 0.070), (0.19, 0.050)],
            lapel: 0.265,
            wide: 0.92,
            flap: 0.0,
            buttons: vec![0.235, 0.145, 0.055, -0.035],
            waist: 0.0,
            skirt: 0.0080,
            bags: true,
        },
    )
}

/// The least an over stands off the skin: over the belt, then over a top.
pub fn over_belt(b: &Body) -> Vec<(f32, f32)> {
    if b.man {
        vec![(0.090, 0.0385), (0.300, 0.0165)]
    } else {
        vec![(0.145, 0.026), (0.215, 0.0150), (0.42, 0.0130)]
    }
}

fn tailored(b: &Body, cut: &Cut) -> Vec<Form> {
    let (neck, arm, hip) = (b.neck(), b.shoulder(), b.hip());
    let man = f32::from(u8::from(b.man));
    let low = hip + cut.hem;
    let mut keys = from(&cut.edge, hip);
    keys.push((neck.y - 0.02, 0.064 + 0.005 * man));
    let edge = move |y: f32| keyed(&keys, y);
    let hem = move |p: Vec3| low - 0.016 * ss(0.0, 0.11, p.z) - 0.008 * ss(0.0, -0.08, p.z);
    let w = hang(
        b,
        &Hang {
            lean: cut.lean,
            hull: 0.92,
            low: cut.hem,
            ease: cut.ease.clone(),
            top: 0.0105 + 0.001 * man,
            sleeve: vec![
                (0.0, 0.0115, 0.017),
                (0.36, 0.0125, 0.017),
                (0.52, 0.012, 0.015),
                (0.86, 0.015, 0.017),
                (1.0, 0.017, 0.018),
            ],
            least: over_belt(b),
        },
    );
    // The open front swings out a little below the waist.
    let w = {
        let edge = edge.clone();
        field(move |p| {
            let near = if p.z > 0.0 {
                (p.x.abs() - edge(p.y)).max(0.0)
            } else {
                1.0
            };
            w(p) - 0.010 * bell(near / 0.05) * ss(hip + 0.22, low, p.y)
        })
    };
    let mut folds = Folds::default();
    folds.sleeve(b, &w, 0.0062);
    folds.pulls(b, &w, 0.0045);
    if cut.waist > 0.0 {
        folds.waist(b, &w, cut.waist);
    }
    if cut.skirt > 0.0 {
        folds.skirt(&w, hip + 0.07, low, cut.skirt);
    }
    let line = b.arm.clone();
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if p.x.abs() > 0.12 {
                // The cuff, turned up and stitched.
                let q = line.along(p) - (line.wrist - 0.036);
                d -= 0.0026 * ss(-0.001, 0.0015, q) - 0.0022 * bell(q / 0.0028);
            }
            d
        })
    };
    let n = Neck::new(b, -0.002, [0.082 + 0.008 * man, 0.092 + 0.005 * man], 0.033);
    let mut f = room(b, cut.hem);
    {
        let (edge, corner, long) = (edge.clone(), cut.round, line.wrist);
        shell(&mut f, &w, 0.0075, move |p| {
            let open = if p.z > 0.01 {
                edge(p.y) - p.x.abs()
            } else {
                -0.5
            };
            let keep = meet(open, hem(p) - p.y, corner).max(n.hole(p));
            if p.x.abs() > 0.2 {
                keep.max(line.along(p) - long)
            } else {
                keep
            }
        });
    }
    // The lapel: rolled over at the front edge, up to the gorge; then the
    // collar, with a notch between them.
    let (lo, hi) = (hip + cut.lapel, n.on(&w, 46.0, 0.0));
    let tip = Vec3::new(0.126 * cut.wide, hi.y - 0.030, 0.0);
    let out = [
        Vec3::new(edge(lo) + 0.002, lo, 0.0),
        Vec3::new(0.080 * cut.wide, lo + (tip.y - lo) * 0.45, 0.0),
        Vec3::new(0.112 * cut.wide, lo + (tip.y - lo) * 0.80, 0.0),
        tip,
    ];
    lapel(&mut f, &w, [lo, hi.y], hi.x, &edge, &out, 0.0065);
    let (bk, sd, ft) = (
        n.on(&w, 180.0, 0.0),
        n.on(&w, 95.0, 0.0),
        n.on(&w, 58.0, 0.0),
    );
    let turned = [
        bk + Vec3::new(0.0, -0.036, -0.014),
        laid(
            &w,
            (bk.lerp(sd, 0.6) + Vec3::new(0.030, 0.0, -0.034)).with_y(bk.y - 0.028),
            0.0,
        ),
        laid(&w, sd + Vec3::new(0.036, -0.012, 0.004), 0.0),
        laid(&w, ft + Vec3::new(0.050, -0.012, 0.012), 0.0),
        front(&w, 0.104, tip.y + 0.024, 0.0),
    ];
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 46.0,
            stand: [0.019, 0.003],
            fall: &turned,
            thick: 0.0032,
            region: MAIN,
        },
    );
    gorge(&mut f, &w, &edge, [hi.x, 0.108 * cut.wide], tip.y);
    // Seams: from the armhole over the chest to the hem, the same behind, and
    // down the middle of the back.
    let long = if cut.hem < 0.0 { 6 } else { 5 };
    let z = |x: f32, y: f32| front(&w, x, y, 0.0);
    let k = |x: f32, y: f32| back(&w, x, y, 0.0);
    seam(
        &mut f,
        &w,
        &[
            z(0.158, arm.y - 0.085),
            z(0.122, arm.y - 0.13),
            z(0.098, hip + 0.25),
            z(0.086, hip + 0.18),
            z(0.100, hip + 0.03),
            z(0.112, low),
        ][..long],
        0.0020,
    );
    seam(
        &mut f,
        &w,
        &[
            k(0.160, arm.y - 0.06),
            k(0.115, arm.y - 0.12),
            k(0.075, hip + 0.22),
            k(0.070, hip + 0.16),
            k(0.090, hip + 0.03),
            k(0.105, low),
        ][..long],
        0.0020,
    );
    seam(
        &mut f,
        &w,
        &[
            k(0.0, neck.y - 0.03),
            k(0.0, hip + 0.25),
            k(0.0, low - 0.01),
        ],
        0.0020,
    );
    if cut.bags {
        for (x, y, wide, high) in [
            (0.140, hip - 0.055, 0.060, 0.078),
            (0.118, arm.y - 0.155, 0.043, 0.050),
        ] {
            let own = w.clone();
            f.add(MAIN, 0.0012, move |p| {
                let on = edge2((p.x.abs() - x).abs() - wide, (p.y - y).abs() - high, 0.012);
                let rim = 0.0012 * bell((p.y - y - high + 0.020) / 0.0030);
                edge2(
                    (own(p) - 0.0044 + rim).max(-0.004 - own(p)),
                    on.max(-p.z),
                    0.0022,
                )
            });
        }
        // Two pens, on the left alone.
        for (k, region) in [(0.0f32, HORN), (1.0, METAL)] {
            let top = front(&w, 0.098 + 0.013 * k, arm.y - 0.086 + 0.004 * k, 0.0050);
            let foot = front(&w, 0.098 + 0.013 * k, arm.y - 0.128, 0.0050);
            f.add(region, 0.0, move |p| cord(&[top, foot], p) - 0.0042)
                .near(top, 0.06);
        }
    }
    // Flap pockets.
    if !cut.bags {
        f.sheet(MAIN, 0.0035, 0.0030, [16, 8], |u, v| {
            let e = (2.0 * u - 1.0).abs().powi(6) * 0.004;
            round(
                &w,
                40.0 + 34.0 * u,
                hip + cut.flap + 0.010 * u - (0.036 - e) * v,
                0.0026,
            )
        })
        .both();
    }
    let on: Vec<Vec3> = cut
        .buttons
        .iter()
        .map(|h| z(edge(hip + h) + 0.022, hip + h))
        .collect();
    let cuff: Vec<Vec3> = [0.012, 0.027]
        .iter()
        .map(|d| on_arm(b, &w, b.arm.wrist - d, -62.0, 0.0))
        .collect();
    vec![
        f,
        buttons(&w, &on, 0.0092, HORN, false),
        buttons(&w, &cuff, 0.0062, HORN, true),
    ]
}

/// What the notch between a lapel and its collar looks onto: without it one
/// sees into the dark under the collar. `y` is the height of the lapel's tip,
/// and it reaches from the front edge, at `x` at the neck, out to `wide`.
pub fn gorge(f: &mut Form, w: &Field, edge: &dyn Fn(f32) -> f32, [x, wide]: [f32; 2], y: f32) {
    f.sheet(MAIN, 0.0030, 0.0032, [16, 16], |u, v| {
        let y = y - 0.030 + 0.062 * v;
        let inner = edge(y).min(x + 0.004) + 0.004;
        front(w, inner + (wide - inner) * u, y, 0.0034)
    })
    .both();
}

/// A front edge rolled over on itself, from the height `lo` up to the neck:
/// `out` is its outer edge, `puff` how high the roll stands.
pub fn lapel(
    f: &mut Form,
    w: &Field,
    [lo, hi]: [f32; 2],
    x: f32,
    edge: &dyn Fn(f32) -> f32,
    out: &[Vec3],
    puff: f32,
) {
    for full in [1.0, 0.0, 0.35, 0.7] {
        f.sheet(
            MAIN,
            if full == 1.0 { 0.0045 } else { 0.0 },
            0.0032,
            [40, 14],
            |u, v| {
                let y = lo + (hi - lo) * u;
                let q = Vec3::new(edge(y).min(x + 0.004) - 0.001, y, 0.0).lerp(curve(out, u), v);
                let roll = puff * (v * 5.0).min(1.0) * (-v * 2.2).exp() * (u * 6.0).min(1.0);
                front(w, q.x, q.y, 0.0028 * (0.3 + v * 7.0).min(1.0) + roll * full)
            },
        )
        .both();
    }
}

/// His shirt, worn open: a soft collar, rolled sleeves, a chest pocket, a
/// curved hem.
pub fn shirt(b: &Body) -> Vec<Form> {
    let (neck, arm, hip) = (b.neck(), b.shoulder(), b.hip());
    let line = b.arm.clone();
    let (el, end) = (line.elbow, line.elbow + 0.035);
    let keys = [
        (hip - 0.10, 0.082),
        (hip + 0.18, 0.058),
        (neck.y - 0.03, 0.066),
    ];
    let edge = move |y: f32| keyed(&keys, y);
    let hem = move |p: Vec3| {
        hip - 0.072 + 0.038 * ss(0.12, 0.215, p.x.abs()) - 0.006 * ss(0.0, -0.08, p.z)
    };
    let half = el / line.wrist;
    let w = hang(
        b,
        &Hang {
            lean: [0.03, 0.12, 0.08],
            hull: 0.96,
            low: -0.08,
            ease: vec![(-0.07, 0.040), (0.10, 0.037), (0.28, 0.024), (0.47, 0.014)],
            top: 0.0105,
            sleeve: vec![
                (0.0, 0.0115, 0.020),
                (half * 0.5, 0.014, 0.024),
                (half, 0.017, 0.024),
            ],
            least: vec![(0.090, 0.0395), (0.300, 0.0165)],
        },
    );
    let w = field(move |p| {
        let near = if p.z > 0.0 {
            (p.x.abs() - edge(p.y)).max(0.0)
        } else {
            1.0
        };
        let low = ss(hip + 0.24, hip - 0.06, p.y);
        let q = p.x.atan2(p.z - 0.01);
        w(p) - low
            * (0.013 * bell(near / 0.05)
                + 0.0050 * (q * 6.0 + 0.9).cos()
                + 0.0030 * (q * 9.0 - 1.3).cos())
    });
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0060);
    folds.falling(b, &w, 0.0085);
    for (t0, a0, t1, a1, high, wide) in [
        (el - 0.055, 0.0, el - 0.035, 160.0, 0.0085, 0.015),
        (el - 0.075, -30.0, el - 0.105, -170.0, 0.008, 0.017),
        (el - 0.10, 70.0, el - 0.075, 200.0, 0.007, 0.014),
        (0.065, 80.0, 0.14, 130.0, 0.006, 0.016),
        (0.075, -60.0, 0.15, -130.0, 0.006, 0.017),
    ] {
        let fold: Vec<Vec3> = (0..5)
            .map(|i| {
                let u = i as f32 / 4.0;
                on_arm(b, &w, t0 + (t1 - t0) * u, a0 + (a1 - a0) * u, 0.0)
            })
            .collect();
        folds.add(&fold, high, wide, 0);
    }
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            let x = p.x.abs();
            if p.z > 0.0 {
                // The button band.
                d -= 0.0022
                    * (1.0 - ss(0.0285, 0.0315, x - edge(p.y)))
                    * ss(hip + 0.35, hip + 0.31, p.y);
            }
            let at = line.find(p);
            if x > 0.14 && at.off - at.reach < 0.07 {
                // The sleeve, rolled up twice.
                let q = at.down - (end - 0.046);
                let v = ((at.down - (end - 0.024)) / 0.026).clamp(-1.0, 1.0);
                d -= 0.0085 * ss(-0.0035, 0.0035, q) * (1.0 - 0.35 * v * v)
                    + 0.0032
                        * ss(
                            -0.002,
                            0.002,
                            at.down - (end - 0.017 - 0.004 * at.angle.sin()),
                        );
            }
            d
        })
    };
    let n = Neck::new(b, -0.004, [0.088, 0.094], 0.034);
    let mut f = room(b, -0.08);
    shell(&mut f, &w, 0.0080, move |p| {
        let open = if p.z > 0.01 {
            edge(p.y) - p.x.abs()
        } else {
            -0.5
        };
        let keep = meet(open, hem(p) - p.y, 0.035).max(n.hole(p));
        if p.x.abs() > 0.2 {
            keep.max(line.along(p) - end)
        } else {
            keep
        }
    });
    let (lo, hi) = (hip + 0.315, n.on(&w, 44.0, 0.0));
    let tip = Vec3::new(0.120, hi.y - 0.040, 0.0);
    let out = [
        Vec3::new(edge(lo) + 0.002, lo, 0.0),
        Vec3::new(0.086, lo + (tip.y - lo) * 0.45, 0.0),
        Vec3::new(0.108, lo + (tip.y - lo) * 0.80, 0.0),
        tip,
    ];
    lapel(&mut f, &w, [lo, hi.y], hi.x, &edge, &out, 0.008);
    let (bk, sd, ft) = (
        n.on(&w, 180.0, 0.0),
        n.on(&w, 95.0, 0.0),
        n.on(&w, 58.0, 0.0),
    );
    let turned = [
        bk + Vec3::new(0.0, -0.040, -0.016),
        laid(
            &w,
            (bk.lerp(sd, 0.6) + Vec3::new(0.034, 0.0, -0.036)).with_y(bk.y - 0.030),
            0.0,
        ),
        laid(&w, sd + Vec3::new(0.042, -0.014, 0.004), 0.0),
        laid(&w, ft + Vec3::new(0.050, -0.016, 0.012), 0.0),
        front(&w, 0.120, hi.y - 0.030, 0.0),
    ];
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 44.0,
            stand: [0.018, 0.004],
            fall: &turned,
            thick: 0.0032,
            region: MAIN,
        },
    );
    gorge(&mut f, &w, &edge, [hi.x, 0.110], tip.y);
    // A chest pocket on his left, a yoke behind.
    let (px, py) = (0.137, arm.y - 0.150);
    f.sheet(MAIN, 0.0035, 0.0030, [20, 16], |u, v| {
        let u = u * 2.0 - 1.0;
        front(
            &w,
            px + u * 0.043,
            py - v * (0.098 + 0.012 * (1.0 - u.abs())),
            0.0022,
        )
    });
    let k = |x: f32, y: f32| back(&w, x, y, 0.0);
    seam(
        &mut f,
        &w,
        &[
            k(0.0, arm.y - 0.038),
            k(0.09, arm.y - 0.040),
            k(0.175, arm.y - 0.048),
        ],
        0.0024,
    );
    let on: Vec<Vec3> = [0.285, 0.195, 0.105, 0.015]
        .iter()
        .map(|h| front(&w, edge(hip + h) + 0.015, hip + h, 0.0))
        .collect();
    let _ = LINING;
    vec![f, buttons(&w, &on, 0.0068, HORN, false)]
}

/// A hood lying down behind the neck: a pouch that hangs from the neckline
/// down the back, open above, and runs out in a soft roll in front.
pub fn hood(f: &mut Form, w: &Field, n: &Neck, size: f32) {
    const N: usize = 48;
    const FROM: f32 = 14.0;
    // The neckline, evened out.
    let mut base: Vec<Vec3> = (0..=N)
        .map(|i| n.on(w, 180.0 + (FROM - 180.0) * i as f32 / N as f32, 0.002))
        .collect();
    for _ in 0..6 {
        let old = base.clone();
        for i in 1..N {
            base[i] = (old[i - 1] + old[i] * 2.0 + old[i + 1]) * 0.25;
        }
    }
    let n = *n;
    // A place on the pouch, `less` inside it: u from behind to the front, v
    // from the neckline down on the cloth, round, and up to its mouth.
    let at = |u: f32, v: f32, less: f32| -> Vec3 {
        let i = (u * N as f32).min(N as f32 - 1e-3);
        let base = base[i as usize].lerp(base[i as usize + 1], i.fract());
        let turn = (180.0 + (FROM - 180.0) * u).to_radians();
        let out = n.out(base);
        let f = ss(0.88, 0.22, u);
        let turn_out = turn.sin().abs().powi(2);
        let long =
            size * (0.022 + 0.150 * f * f + 0.022 * bell(u / 0.10)) * (1.0 - 0.38 * turn_out);
        let puff = size * (0.011 + 0.043 * f) - less;
        // Straight down behind and in front, out along the shoulders.
        let side = turn_out;
        let way = (out * (0.20 + 0.75 * side) - Vec3::Y * (1.0 - 0.55 * side)).normalize();
        let on = |t: f32, lift: f32| laid(w, base + way * (long - less) * t + out * lift, lift);
        // Soft creases across the pouch, deepest at the sides.
        let wave = size
            * 0.0055
            * f
            * (v * 17.0 + 2.6 * u + 0.8 * (u * 9.0).sin()).sin()
            * ss(0.42, 0.55, v)
            * ss(1.0, 0.90, v);
        let rim = base
            + out * (puff * 0.86 + 0.004)
            + Vec3::Y * (size * (0.010 + 0.026 * bell((u - 0.50) / 0.26)) - less * 0.5);
        let line = [
            base,
            on(0.45, 0.002 + less),
            on(0.88, 0.004 + less),
            on(1.02, puff * 0.42),
            on(0.84, puff * 0.88),
            on(0.52, puff * 1.04),
            on(0.22, puff * 1.02),
            rim,
        ];
        let p = curve(&line, v);
        p + (p - base).normalize_or(out).lerp(out, 0.5) * wave
    };
    f.sheet(MAIN, 0.004, 0.0030, [90, 60], |u, v| at(u, v, 0.0))
        .both();
    f.sheet(LINING, 0.0, 0.0016, [90, 20], |u, v| {
        at(u, 0.70 + 0.295 * v, 0.0034)
    })
    .both();
    // Its hollow ends where the light does: nobody looks further down, and a
    // deep pocket would cost more triangles than all the rest of the hood.
    f.sheet(LINING, 0.007, 0.0030, [90, 16], |u, v| {
        let (from, to) = (at(u, 0.02, 0.0), at(u, 0.76, 0.0));
        let sag = size * 0.020 * ss(0.95, 0.25, u) * (v * std::f32::consts::PI).sin();
        from.lerp(to, v) - Vec3::Y * sag
    })
    .both();
}

/// A hooded sweatshirt: hood down, cords, a pocket across the belly, ribs at
/// the cuffs and the hem.
pub fn hoodie(b: &Body) -> Vec<Form> {
    const CORD: usize = 2;
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let w = hang(
        b,
        &Hang {
            lean: [0.03, 0.14, 0.08],
            hull: 0.95,
            low: -0.07,
            ease: vec![
                (-0.07, 0.030),
                (0.0, 0.040),
                (0.10, 0.036),
                (0.28, 0.028),
                (0.47, 0.018),
            ],
            top: 0.0120,
            sleeve: vec![
                (0.0, 0.0130, 0.022),
                (0.40, 0.015, 0.030),
                (0.80, 0.016, 0.034),
                (0.915, 0.012, 0.014),
                (1.0, 0.012, 0.014),
            ],
            least: vec![(0.090, 0.0360), (0.300, 0.0165)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0075);
    folds.falling(b, &w, 0.0050);
    folds.sleeve(b, &w, 0.0085);
    let (cuff, hem) = (line.wrist - 0.056, hip - 0.012);
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            let at = line.find(p);
            let rib = |along: f32| 0.0010 * (along * std::f32::consts::TAU).cos();
            if p.x.abs() > 0.2 && at.off - at.reach < 0.07 {
                let on = ss(cuff, cuff + 0.005, at.down);
                d -= rib(at.angle * 20.0 / std::f32::consts::TAU) * on
                    - 0.0016 * bell((at.down - cuff) / 0.0030);
            } else {
                let on = ss(hem, hem - 0.005, p.y);
                d -= rib(p.x.atan2(p.z) * 94.0 / std::f32::consts::TAU) * on
                    - 0.0016 * bell((p.y - hem) / 0.0030);
            }
            d
        })
    };
    let n = Neck::new(b, 0.002, [0.090, 0.100], 0.030);
    let mut f = room(b, -0.06);
    let long = line.wrist;
    shell(&mut f, &w, 0.0085, move |p| {
        n.hole(p).max(hip - 0.062 - p.y).max(if p.x.abs() > 0.2 {
            line.along(p) - long
        } else {
            -1.0
        })
    });
    // The pocket: a flat piece with slanted mouths.
    let own = w.clone();
    f.add(MAIN, 0.0008, move |p| {
        let (x, y) = (p.x.abs(), p.y - hip - 0.012);
        let side = 0.128 - 0.052 * ss(0.055, 0.150, y);
        super::form::edge(
            (own(p) - 0.0042).max(-0.003 - own(p)),
            (x - side).max(y - 0.150).max(-y).max(-p.z),
            0.0020,
        )
    });
    hood(&mut f, &w, &n, 1.0);
    // The cords hang from the neck, knotted at their ends.
    for (side, long) in [(1.0f32, 0.150), (-1.0, 0.132)] {
        let line: Vec<Vec3> = (0..=14)
            .map(|i| {
                let u = i as f32 / 14.0;
                front(
                    &w,
                    side * (0.034 + 0.010 * u + 0.004 * (u * 5.0).sin()),
                    neck.y - 0.050 - long * u,
                    0.0022,
                )
            })
            .collect();
        let end = line[14];
        let middle = line[7];
        f.add(CORD, 0.0, move |p| cord(&line, p) - 0.0030)
            .near(middle, 0.10);
        f.add(CORD, 0.0, move |p| p.distance(end) - 0.0060)
            .near(end, 0.01);
    }
    vec![f]
}

/// A waistcoat: buttoned, a deep neck, two points in front, welt pockets, and
/// a back of the lining with its strap.
pub fn waistcoat(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let w = hang(
        b,
        &Hang {
            lean: [0.10, 0.36, 0.24],
            hull: 0.90,
            low: -0.08,
            ease: vec![(-0.08, 0.026), (0.10, 0.018), (0.30, 0.016), (0.47, 0.014)],
            top: 0.0115,
            sleeve: vec![(0.0, 0.0120, 0.014)],
            least: vec![(0.090, 0.0375), (0.300, 0.0150)],
        },
    );
    let mut folds = Folds::default();
    folds.waist(b, &w, 0.0030);
    folds.pulls(b, &w, 0.0022);
    let n = Neck::new(b, -0.002, [0.090, 0.096], 0.020);
    let arms = Armhole::new(b, 0.146, 0.130);
    let foot = arm.y - 0.215;
    let open = move |p: Vec3| {
        let v = if p.z > 0.0 {
            (p.y - foot).max(0.0) * 0.40 - p.x.abs()
        } else {
            -0.5
        };
        n.hole(p)
            .max(if p.y > foot { v } else { -0.5 })
            .max(arms.hole(p))
    };
    // The front parts below the last button into two points.
    let hem = move |p: Vec3| {
        let x = p.x.abs();
        if p.z > 0.0 {
            hip + 0.012 - 0.052 * ss(0.150, 0.060, x) + 0.050 * ss(0.052, 0.0, x)
        } else {
            hip + 0.012
        }
    };
    let part = move |p: Vec3| {
        if p.z > 0.0 && p.y < hip + 0.045 {
            (hip + 0.045 - p.y) * 0.75 - p.x.abs()
        } else {
            -0.5
        }
    };
    let w = {
        let open = open.clone();
        field(move |p| {
            // The left front lies over the right.
            let lap = if p.z > 0.0 {
                0.0024
                    * ss(-0.0150, -0.0125, p.x)
                    * ss(0.045, 0.030, p.x)
                    * ss(foot + 0.02, foot, p.y)
            } else {
                0.0
            };
            w(p) - folds.at(p) - lap + 0.0010 * bell((-open(p) - 0.0085) / 0.0018)
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.27, hip - 0.08, -0.22),
        Vec3::new(0.27, b.neck().y + 0.10, 0.27),
        0.0024,
    );
    shell(&mut f, &w, 0.0075, move |p| {
        meet(open(p).max(part(p)), hem(p) - p.y, 0.008)
    });
    // The back is of the lining, from the seams at the sides.
    let seam_at = move |p: Vec3| p.z + 0.012 - 0.25 * (p.y - arm.y + 0.02).max(0.0);
    f.paint(LINING, move |p| seam_at(p));
    f.groove(0.0014, 0.0030, move |p| seam_at(p).abs());
    let own = w.clone();
    f.add(LINING, 0.0010, move |p| {
        super::cloth::belt(
            own(p),
            p,
            p.y - 0.02 * p.x.abs(),
            [hip + 0.120, hip + 0.146],
            0.0036,
        )
        .max(p.z + 0.02)
        .max(p.x.abs() - 0.118)
    });
    let own = w.clone();
    f.add(METAL, 0.0, move |p| {
        let (x, y) = (p.x.abs(), (p.y - hip - 0.133).abs());
        let ring = super::form::edge(x - 0.013, y - 0.0165, 0.003).max(-super::form::edge(
            x - 0.008,
            y - 0.0115,
            0.002,
        ));
        super::form::edge((own(p) - 0.0066).max(-own(p)), ring.max(p.z), 0.0012)
    });
    for (y, wide) in [(hip + 0.100, 0.044), (hip + 0.245, 0.036)] {
        f.sheet(MAIN, 0.0030, 0.0028, [14, 6], |u, v| {
            let x = 0.118 + (u - 0.5) * 2.0 * wide;
            front(&w, x, y + 0.018 * (u - 0.5) + 0.014 * (v - 0.5), 0.0014)
        })
        .both();
    }
    let on: Vec<Vec3> = (0..5)
        .map(|k| front(&w, 0.002, hip + 0.062 + 0.0365 * k as f32, 0.0))
        .collect();
    vec![f, buttons(&w, &on, 0.0078, HORN, false)]
}
