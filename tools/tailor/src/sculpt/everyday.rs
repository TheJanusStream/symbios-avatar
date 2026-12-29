//! Everyday clothes, the second rack: what is worn over a top to the waist or
//! the hip, and the tops that go under it.

use std::f32::consts::TAU;

use glam::Vec3;

use super::body::{Arm, Body, bell, from, keyed, ss};
use super::cloth::{
    Collar, Folds, Hang, MAIN, Neck, back, belt, buttons, clear, collar, cord, front, hang, laid,
    on_arm, round, seam, shell,
};
use super::form::{Field, Form, edge, field, meet};
use super::overs::{METAL, gorge, lapel, over_belt};

/// The third part of a garment: a trim, a band, a button.
const TRIM: usize = 2;
/// The fourth: a belt, or a second trim.
const STRAP: usize = 3;

/// The box round what has sleeves, from `low` above the hip.
pub fn room(b: &Body, low: f32) -> Form {
    let (y, x) = (b.hip() + low - 0.05, 0.67 + if b.man { 0.05 } else { 0.0 });
    let wide = if low < -0.1 { 0.36 } else { 0.28 };
    Form::new(
        Vec3::new(-x, y, -wide),
        Vec3::new(x, b.neck().y + 0.16, wide + 0.03),
        0.0025,
    )
}

/// What a sleeve is cut off at: below nought above `long` down the arm.
pub fn cuffed(line: &Arm, p: Vec3, long: f32) -> f32 {
    if p.x.abs() > 0.2 {
        line.along(p) - long
    } else {
        -1.0
    }
}

/// Whether a place is on the sleeve, how far down it, and at what angle.
pub fn on_sleeve(line: &Arm, p: Vec3, from: f32) -> Option<(f32, f32)> {
    if p.x.abs() < from {
        return None;
    }
    let at = line.find(p);
    (at.off - at.reach < 0.08 && at.down > 0.0).then_some((at.down, at.angle))
}

/// A front that is open in a V down to `foot` and closed below: how far from
/// the middle its edge lies at a height.
#[derive(Clone, Copy)]
pub struct Vee {
    pub foot: f32,
    pub top: f32,
    /// Half as wide as it is at the neck.
    pub wide: f32,
    /// How much it bows: 1 is straight, less is wide soon.
    pub bow: f32,
}

impl Vee {
    pub fn edge(&self, y: f32) -> f32 {
        let t = ((y - self.foot) / (self.top - self.foot)).clamp(0.0, 1.0);
        self.wide * t.powf(self.bow)
    }
    /// Above nought in the opening.
    pub fn open(&self, p: Vec3) -> f32 {
        if p.z > 0.01 && p.y > self.foot {
            self.edge(p.y) - p.x.abs()
        } else {
            -0.5
        }
    }
}

/// The places a turned-down collar falls to, from the middle of the back to
/// its front end at `tip`. `deep` is how far down the back it reaches.
pub fn turned(w: &Field, n: &Neck, deep: f32, tip: Vec3) -> [Vec3; 5] {
    let (bk, sd, ft) = (n.on(w, 180.0, 0.0), n.on(w, 95.0, 0.0), n.on(w, 58.0, 0.0));
    let k = deep / 0.036;
    [
        bk + Vec3::new(0.0, -deep, -0.014 * k),
        laid(
            w,
            (bk.lerp(sd, 0.6) + Vec3::new(0.030, 0.0, -0.034) * k).with_y(bk.y - deep * 0.78),
            0.0,
        ),
        laid(w, sd + Vec3::new(0.036, -0.012, 0.004) * k, 0.0),
        laid(
            w,
            (ft + Vec3::new(0.046, -0.014, 0.010) * k).lerp(tip, 0.25),
            0.0,
        ),
        tip,
    ]
}

/// A leather biker jacket to the waist, zipped half way up: the zip runs
/// aslant, wide lapels lie open above it, ribbed panels are stitched over the
/// shoulders, and a belt runs round the hem.
pub fn biker(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let low = hip + 0.022;
    let w = hang(
        b,
        &Hang {
            lean: [0.05, 0.16, 0.10],
            hull: 0.95,
            low: 0.0,
            ease: vec![
                (0.02, 0.026),
                (0.075, 0.028),
                (0.14, 0.036),
                (0.30, 0.026),
                (0.47, 0.016),
            ],
            top: 0.0130,
            sleeve: vec![
                (0.0, 0.0145, 0.022),
                (0.40, 0.0145, 0.024),
                (0.80, 0.0145, 0.022),
                (1.0, 0.0140, 0.016),
            ],
            least: over_belt(b),
        },
    );
    let mut folds = Folds::default();
    folds.sleeve(b, &w, 0.0085);
    folds.pulls(b, &w, 0.0060);
    // Leather that a belt draws in bulges over it.
    folds.waist(b, &w, 0.0050);
    let vee = Vee {
        foot: hip + 0.245,
        top: neck.y - 0.02,
        wide: 0.066,
        bow: 0.80,
    };
    // The zip: from the foot of the opening aslant to the hem on the right.
    let top = vee.foot + 0.012;
    let aslant = move |p: Vec3| p.x + 0.088 * ((top - p.y) / (top - low)).clamp(0.0, 1.0);
    let panel = {
        let line = line.clone();
        move |p: Vec3| -> f32 {
            match on_sleeve(&line, p, arm.x - 0.02) {
                Some((down, angle)) => edge(
                    (down - 0.070).abs() - 0.056,
                    (angle.to_degrees().abs() - 72.0) * 0.0010,
                    0.022,
                ),
                None => 0.05,
            }
        }
    };
    // Slanted pockets with a zip in a welt.
    let mouth = [
        Vec3::new(0.070, hip + 0.205, 0.0),
        Vec3::new(0.120, hip + 0.112, 0.0),
    ];
    let pocket = move |p: Vec3| cord(&mouth, Vec3::new(p.x.abs(), p.y, 0.0));
    let w: Field = {
        let (line, panel) = (line.clone(), panel.clone());
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            if p.z > 0.0 && p.y < top && p.x.abs() < 0.16 {
                // The left front lies over the right.
                let s = aslant(p);
                d -= 0.0036 * ss(0.004, 0.008, s) * ss(0.070, 0.030, s);
                let teeth = 0.0012 * (p.y / 0.0085 * TAU).cos();
                d -= (0.0026 + teeth) * ss(0.0050, 0.0030, s.abs());
                let own = pocket(p);
                d -= 0.0030 * ss(0.0125, 0.0095, own) - 0.0030 * ss(0.0055, 0.0035, own);
            }
            let off = panel(p);
            if off < 0.01 {
                let down = line.find(p).down;
                let rib = (down / 0.0200 * TAU).cos();
                d -= ss(0.002, -0.004, off) * 0.0030
                    + ss(-0.002, -0.014, off) * 0.0032 * rib.signum() * rib.abs().powf(0.7)
                    - 0.0016 * bell((off - 0.0030) / 0.0022);
            }
            if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
                // The cuff's seam.
                d += 0.0018 * bell((down - line.wrist + 0.046) / 0.0028);
            }
            d
        })
    };
    let n = Neck::new(b, -0.002, [0.088, 0.098], 0.033);
    let mut f = room(b, 0.0);
    {
        let line = line.clone();
        let long = line.wrist;
        shell(&mut f, &w, 0.0080, move |p| {
            vee.open(p)
                .max(low - p.y)
                .max(n.hole(p))
                .max(cuffed(&line, p, long))
        });
    }
    f.paint(TRIM, panel);
    f.paint(METAL, move |p| {
        if p.z > 0.0 && p.y < top {
            (aslant(p).abs() - 0.0044).min(pocket(p) - 0.0044)
        } else {
            0.05
        }
    });
    // The belt, its loops and its buckle.
    let (o, at) = (w.clone(), low + 0.028);
    f.add(STRAP, 0.0010, move |p| {
        belt(o(p), p, p.y, [at - 0.0175, at + 0.0175], 0.0064)
    });
    let o = w.clone();
    f.add(MAIN, 0.0010, move |p| {
        let q = (p.x.abs().atan2(p.z).to_degrees() - 47.0).abs();
        let q = q.min((p.x.abs().atan2(p.z).to_degrees() - 128.0).abs());
        belt(o(p), p, p.y, [at - 0.0235, at + 0.0235], 0.0105).max(q * 0.0026 - 0.0085)
    });
    let o = w.clone();
    f.add(METAL, 0.0, move |p| {
        let (x, y) = (p.x.abs(), (p.y - at).abs());
        let ring = edge(x - 0.027, y - 0.0245, 0.005).max(-edge(x - 0.0185, y - 0.0160, 0.004));
        let pin = (y - 0.0026).max(x - 0.025);
        edge(
            (o(p) - 0.0120).max(0.002 - o(p)),
            ring.min(pin).max(-p.z),
            0.0018,
        )
    });
    // The lapels, wide and pointed, and the collar.
    let (lo, hi) = (vee.foot + 0.004, n.on(&w, 46.0, 0.0));
    let tip = Vec3::new(0.152, hi.y - 0.044, 0.0);
    let out = [
        Vec3::new(0.006, lo, 0.0),
        Vec3::new(0.070, lo + (tip.y - lo) * 0.32, 0.0),
        Vec3::new(0.124, lo + (tip.y - lo) * 0.72, 0.0),
        tip,
    ];
    let side = move |y: f32| vee.edge(y);
    lapel(&mut f, &w, [lo, hi.y], hi.x, &side, &out, 0.0085);
    let end = front(&w, 0.118, tip.y + 0.022, 0.0);
    let fall = turned(&w, &n, 0.042, end);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 46.0,
            stand: [0.022, 0.004],
            fall: &fall,
            thick: 0.0036,
            region: MAIN,
        },
    );
    gorge(&mut f, &w, &side, [hi.x, 0.120], tip.y);
    let k = |x: f32, y: f32| back(&w, x, y, 0.0);
    // A yoke behind, and the seam down from it.
    seam(
        &mut f,
        &w,
        &[
            k(0.0, arm.y - 0.058),
            k(0.08, arm.y - 0.056),
            k(0.170, arm.y - 0.050),
        ],
        0.0026,
    );
    seam(
        &mut f,
        &w,
        &[
            k(0.092, arm.y - 0.060),
            k(0.088, hip + 0.24),
            k(0.096, low + 0.05),
        ],
        0.0026,
    );
    let snaps = [
        front(&w, 0.136, tip.y - 0.012, 0.0085),
        front(&w, 0.103, tip.y + 0.030, 0.0100),
    ];
    vec![f, buttons(&w, &snaps, 0.0062, METAL, true)]
}

/// The neck as a collar feels it: its outline half way up, carried on up and
/// down along the way it leans, so that nothing follows the chin or the
/// shoulders.
pub fn throat(b: &Body) -> Field {
    const N: usize = 32;
    let at = b.neck() + Vec3::new(0.0, 0.050, 0.018);
    let mut reach: [f32; N] = std::array::from_fn(|i| {
        let (s, c) = (i as f32 / N as f32 * TAU).sin_cos();
        let way = Vec3::new(s, 0.0, c);
        let steps = (20..240).map(|k| k as f32 * 0.0005);
        steps
            .clone()
            .find(|t| b.skin.at(at + way * *t) > 0.0)
            .unwrap_or(0.12)
    });
    for _ in 0..3 {
        let old = reach;
        for i in 0..N {
            reach[i] = 0.5 * old[i] + 0.25 * (old[(i + 1) % N] + old[(i + N - 1) % N]);
        }
    }
    field(move |p| {
        let (x, z) = (p.x, p.z - at.z - 0.40 * (p.y - at.y));
        let turn = x.atan2(z).rem_euclid(TAU) / TAU * N as f32;
        let (i, f) = (turn as usize % N, turn.fract());
        x.hypot(z) - reach[i] - (reach[(i + 1) % N] - reach[i]) * f
    })
}

/// A close turtleneck in broad ribs, tucked into the waistband: its collar
/// stands up to the jaw and is folded over once.
pub fn turtleneck(b: &Body) -> Vec<Form> {
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let w = hang(
        b,
        &Hang {
            lean: [0.26, 0.46, 0.32],
            hull: 0.7,
            low: -0.02,
            ease: vec![(0.02, 0.0085), (0.16, 0.0100), (0.42, 0.0090)],
            top: 0.0080,
            sleeve: vec![
                (0.0, 0.0080, 0.0105),
                (0.5, 0.0085, 0.0120),
                (0.86, 0.0070, 0.0085),
                (1.0, 0.0095, 0.0100),
            ],
            least: vec![(0.0, 0.0080)],
        },
    );
    let mut folds = Folds::default();
    folds.sleeve(b, &w, 0.0042);
    folds.pulls(b, &w, 0.0030);
    folds.waist(b, &w, 0.0026);
    let skin = b.flesh(false);
    let rib = |along: f32| {
        let wave = (along * TAU).cos();
        0.0004 + 0.0019 * wave.signum() * wave.abs().powf(0.7)
    };
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            // Below the band it lies on the skin.
            let up = ss(hip + 0.135, hip + 0.200, p.y);
            if up < 1.0 {
                let low = skin(p) - 0.0080;
                d = low + (d - low) * up;
            }
            if d.abs() > 0.02 {
                return d;
            }
            // The ribs run down the sleeve, and down the trunk.
            let sleeve = on_sleeve(&line, p, 0.13);
            let on = sleeve.map_or(0.0, |(down, _)| ss(0.030, 0.042, down));
            let trunk = rib(p.x.atan2(p.z + 0.02) * 40.0 / TAU);
            let arm = sleeve.map_or(0.0, |(_, angle)| rib(angle * 10.0 / TAU));
            d - trunk * (1.0 - on) - arm * on
                + 0.0016 * bell(sleeve.map_or(9.0, |(down, _)| (down - 0.036) / 0.0035))
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.66, hip - 0.04, -0.22),
        Vec3::new(0.66, neck.y + 0.16, 0.26),
        0.0025,
    );
    let long = line.wrist - 0.002;
    let n = Neck::new(b, 0.004, [0.058, 0.046], 0.055);
    shell(&mut f, &w, 0.0075, move |p| {
        n.hole(p).max(hip - 0.010 - p.y).max(cuffed(&line, p, long))
    });
    let throat = throat(b);
    f.add(TRIM, 0.007, move |p| {
        let up = p.y - neck.y + 0.28 * p.z;
        // The outer fold hangs over the inner one and leaves it at its foot.
        let off = throat(p) - 0.0115 - 0.0045 * ss(0.080, 0.036, up);
        let ribs = rib(p.x.atan2(p.z) * 20.0 / TAU);
        let foot = 0.030 + 0.006 * ss(0.0, -0.05, p.z);
        let outer = edge(
            off.abs() - 0.0055 - ribs,
            (up - 0.096).max(foot - up),
            0.0055,
        );
        let inner = edge(
            (throat(p) - 0.0070).abs() - 0.0045,
            (up - 0.090).max(-0.012 - 0.033 * ss(0.0, 0.04, p.z) - up),
            0.0040,
        );
        outer.min(inner)
    });
    vec![f]
}

/// Lines drawn on the front or the back of a jacket, for its seams: places
/// count by how far from the middle and how high they lie.
#[derive(Clone, Default)]
struct Drawn {
    front: Vec<Vec<Vec3>>,
    back: Vec<Vec<Vec3>>,
}

impl Drawn {
    fn add(&mut self, front: bool, line: &[(f32, f32)]) {
        let line = line.iter().map(|&(x, y)| Vec3::new(x, y, 0.0)).collect();
        if front {
            &mut self.front
        } else {
            &mut self.back
        }
        .push(line);
    }
    /// How far a place on the trunk is from the nearest of them.
    fn off(&self, p: Vec3) -> f32 {
        let q = Vec3::new(p.x.abs(), p.y, 0.0);
        let lines = if p.z > -0.01 { &self.front } else { &self.back };
        lines.iter().map(|l| cord(l, q)).fold(0.2, f32::min)
    }
}

/// A short denim jacket, worn open: a yoke, two chest pockets with pointed
/// flaps, seams stitched in a second colour, metal buttons, a waistband.
pub fn denim(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let (low, band) = (hip + 0.018, hip + 0.066);
    let cuff = line.wrist - 0.048;
    let keys = from(&[(0.0, 0.074), (0.20, 0.060), (0.44, 0.060)], hip);
    let side = move |y: f32| keyed(&keys, y);
    let w = hang(
        b,
        &Hang {
            lean: [0.04, 0.16, 0.09],
            hull: 0.96,
            low: 0.0,
            ease: vec![
                (0.02, 0.026),
                (0.066, 0.026),
                (0.13, 0.036),
                (0.30, 0.028),
                (0.47, 0.016),
            ],
            top: 0.0120,
            sleeve: vec![
                (0.0, 0.0130, 0.024),
                (0.40, 0.0145, 0.028),
                (0.82, 0.0150, 0.028),
                (0.92, 0.0145, 0.017),
                (1.0, 0.0145, 0.016),
            ],
            least: over_belt(b),
        },
    );
    let mut folds = Folds::default();
    folds.sleeve(b, &w, 0.0080);
    folds.pulls(b, &w, 0.0050);
    folds.waist(b, &w, 0.0034);
    let yoke = arm.y - 0.092;
    let mut seams = Drawn::default();
    seams.add(true, &[(0.0, yoke), (0.20, yoke + 0.006)]);
    seams.add(true, &[(0.088, yoke - 0.05), (0.098, band)]);
    seams.add(true, &[(0.150, yoke - 0.05), (0.132, band)]);
    seams.add(false, &[(0.0, yoke + 0.022), (0.20, yoke + 0.022)]);
    seams.add(false, &[(0.088, yoke + 0.022), (0.056, band)]);
    // The flap of a pocket: below nought on it.
    let flap = move |p: Vec3| {
        let (x, y) = ((p.x.abs() - 0.118).abs(), yoke - 0.004 - p.y);
        if p.z > 0.0 {
            (x - 0.043)
                .max(-y)
                .max(y - 0.040 - 0.016 * (1.0 - x / 0.043))
        } else {
            0.05
        }
    };
    // Where the cloth ends in front, and how far a place is from that edge.
    let open = {
        let side = side.clone();
        move |p: Vec3| {
            if p.z > 0.01 {
                side(p.y) - p.x.abs()
            } else {
                -0.5
            }
        }
    };
    let w: Field = {
        let (line, seams, side, open) = (line.clone(), seams.clone(), side.clone(), open.clone());
        field(move |p| {
            let near = if p.z > 0.0 {
                (p.x.abs() - side(p.y)).max(0.0)
            } else {
                1.0
            };
            let mut d = w(p) - folds.at(p) - 0.007 * bell(near / 0.05) * ss(hip + 0.24, low, p.y);
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
                d -= 0.0036 * ss(cuff - 0.001, cuff + 0.002, down);
                return d;
            }
            d -= 0.0034 * ss(band + 0.002, band - 0.001, p.y);
            // The band the buttons sit on.
            d -= 0.0024 * ss(-0.0345, -0.0315, open(p)) * ss(band - 0.002, band + 0.002, p.y);
            let own = flap(p);
            d -= 0.0042 * ss(0.001, -0.002, own);
            if own > 0.0 && p.y > band {
                d += 0.0022 * bell(seams.off(p) / 0.0030);
            }
            d
        })
    };
    let n = Neck::new(b, -0.003, [0.084, 0.094], 0.034);
    let mut f = room(b, 0.0);
    {
        let (line, open) = (line.clone(), open.clone());
        let long = line.wrist;
        shell(&mut f, &w, 0.0078, move |p| {
            meet(open(p), low - p.y, 0.010)
                .max(n.hole(p))
                .max(cuffed(&line, p, long))
        });
    }
    // The thread, on both sides of a seam and along every edge.
    f.paint(TRIM, move |p| {
        const HALF: f32 = 0.0016;
        if let Some((down, _)) = on_sleeve(&line, p, 0.24) {
            return (down - cuff - 0.0070).abs() - HALF;
        }
        let edges = (p.y - band + 0.0070)
            .abs()
            .min((p.y - low - 0.0070).abs())
            .min((open(p) + 0.0260).abs());
        let own = flap(p);
        let seam = if own > -0.012 {
            (seams.off(p) - 0.0062).abs().max(-own * 9.0)
        } else {
            0.05
        };
        let seam = if p.y < band { 0.05 } else { seam };
        edges.min((own + 0.0062).abs()).min(seam) - HALF
    });
    let tip = front(&w, 0.116, neck.y - 0.062, 0.0);
    let fall = turned(&w, &n, 0.040, tip);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 42.0,
            stand: [0.020, 0.004],
            fall: &fall,
            thick: 0.0034,
            region: MAIN,
        },
    );
    let mut down: Vec<Vec3> = [0.090, 0.165, 0.240, 0.315]
        .iter()
        .map(|h| front(&w, side(hip + h) + 0.0165, hip + h, 0.0))
        .collect();
    down.push(front(&w, side(hip + 0.042) + 0.0165, hip + 0.042, 0.0));
    let twice = [
        front(&w, 0.118, yoke - 0.046, 0.0),
        on_arm(b, &w, cuff + 0.024, -62.0, 0.0),
    ];
    vec![
        f,
        buttons(&w, &down, 0.0084, METAL, false),
        buttons(&w, &twice, 0.0078, METAL, true),
    ]
}

/// A plain knitted shirt with a small collar and two buttons, worn over the
/// waistband.
pub fn polo(b: &Body) -> Vec<Form> {
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let w = hang(
        b,
        &Hang {
            lean: [0.07, 0.26, 0.15],
            hull: 0.94,
            low: -0.06,
            ease: vec![(-0.05, 0.020), (0.10, 0.013), (0.42, 0.0095)],
            top: 0.0065,
            sleeve: vec![
                (0.0, 0.0070, 0.011),
                (0.35, 0.0085, 0.015),
                (1.0, 0.0085, 0.012),
            ],
            least: vec![(0.080, 0.0275), (0.260, 0.0075)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0040);
    folds.falling(b, &w, 0.0042);
    folds.sleeve(b, &w, 0.0050);
    let foot = neck.y - 0.112;
    let vee = Vee {
        foot,
        top: neck.y - 0.02,
        wide: 0.032,
        bow: 0.9,
    };
    // The band the buttons sit on, below nought on it.
    let placket = move |p: Vec3| {
        if p.z > 0.0 {
            (p.x.abs() - 0.0165 - vee.edge(p.y))
                .max(foot - 0.052 - p.y)
                .max(p.y - neck.y - 0.01)
        } else {
            0.05
        }
    };
    let w: Field = field(move |p| {
        let d = w(p) - folds.at(p);
        if d.abs() > 0.03 {
            return d;
        }
        let own = placket(p);
        let hem = p.y - hip + 0.045 - 0.022;
        d - 0.0022 * ss(0.001, -0.0015, own)
            + 0.0012 * bell((own - 0.0026) / 0.0022)
            + 0.0012 * bell(hem / 0.0025)
    });
    let n = Neck::new(b, 0.002, [0.078, 0.080], 0.034);
    let mut f = Form::new(
        Vec3::new(-0.71, hip - 0.08, -0.22),
        Vec3::new(0.71, neck.y + 0.12, 0.26),
        0.0025,
    );
    let long = line.wrist - 0.004;
    shell(&mut f, &w, 0.0070, move |p| {
        n.hole(p)
            .max(vee.open(p))
            .max(hip - 0.045 - p.y)
            .max(cuffed(&line, p, long))
    });
    f.paint(TRIM, placket);
    let tip = front(&w, 0.068, neck.y - 0.076, 0.0);
    let fall = turned(&w, &n, 0.030, tip);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 22.0,
            stand: [0.022, 0.010],
            fall: &fall,
            thick: 0.0032,
            region: TRIM,
        },
    );
    let on = [
        front(&w, 0.0075, foot - 0.012, 0.0),
        front(&w, 0.0075, foot - 0.038, 0.0),
    ];
    vec![f, buttons(&w, &on, 0.0064, STRAP, false)]
}

/// A tailored jacket to the seat, closed by the upper of two buttons: square
/// shoulders, narrow notched lapels, rounded fronts, flap pockets, and a
/// folded cloth in the breast pocket.
pub fn blazer(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let line = b.arm.clone();
    let low = hip - 0.105;
    let w = hang(
        b,
        &Hang {
            lean: [0.08, 0.30, 0.18],
            hull: 0.94,
            low: low - hip,
            ease: vec![
                (-0.10, 0.034),
                (0.03, 0.032),
                (0.15, 0.022),
                (0.32, 0.020),
                (0.47, 0.016),
            ],
            top: 0.0145,
            sleeve: vec![
                (0.0, 0.0165, 0.019),
                (0.10, 0.0165, 0.020),
                (0.45, 0.0135, 0.019),
                (0.86, 0.0150, 0.018),
                (1.0, 0.0165, 0.018),
            ],
            least: over_belt(b),
        },
    );
    let mut folds = Folds::default();
    folds.sleeve(b, &w, 0.0050);
    folds.pulls(b, &w, 0.0032);
    folds.waist(b, &w, 0.0030);
    let vee = Vee {
        foot: hip + 0.172,
        top: neck.y - 0.02,
        wide: 0.066,
        bow: 0.90,
    };
    // Below the button the fronts fall away from one another.
    let from = vee.foot - 0.030;
    let away = move |y: f32| -0.008 + 0.070 * ((from - y) / (from - low)).max(0.0).powf(1.5);
    let open = move |p: Vec3| {
        let below = if p.z > 0.01 && p.y < vee.foot {
            away(p.y) - p.x.abs()
        } else {
            -0.5
        };
        vee.open(p).max(below)
    };
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            if let Some((down, _)) = on_sleeve(&line, p, arm.x - 0.02) {
                // The sleeve's head stands up from the shoulder's seam.
                d -= 0.0030 * bell((down - 0.030) / 0.013) - 0.0022 * bell((down - 0.010) / 0.004);
            }
            if p.z > 0.0 && p.y < vee.foot && p.y > from - 0.03 {
                d += 0.0030 * bell(p.x / 0.0022);
            }
            d
        })
    };
    let hem = move |p: Vec3| low - 0.008 * ss(0.0, -0.08, p.z);
    let n = Neck::new(b, -0.002, [0.086, 0.096], 0.034);
    let mut f = room(b, low - hip);
    {
        let line = line.clone();
        let long = line.wrist;
        shell(&mut f, &w, 0.0075, move |p| {
            meet(open(p), hem(p) - p.y, 0.045)
                .max(n.hole(p))
                .max(cuffed(&line, p, long))
        });
    }
    let (lo, hi) = (vee.foot + 0.004, n.on(&w, 46.0, 0.0));
    let tip = Vec3::new(0.118, hi.y - 0.044, 0.0);
    let out = [
        Vec3::new(0.005, lo, 0.0),
        Vec3::new(0.052, lo + (tip.y - lo) * 0.36, 0.0),
        Vec3::new(0.092, lo + (tip.y - lo) * 0.74, 0.0),
        tip,
    ];
    let side = move |y: f32| vee.edge(y);
    lapel(&mut f, &w, [lo, hi.y], hi.x, &side, &out, 0.0065);
    let end = front(&w, 0.100, tip.y + 0.022, 0.0);
    let fall = turned(&w, &n, 0.034, end);
    collar(
        &mut f,
        b,
        &w,
        &n,
        &Collar {
            from: 46.0,
            stand: [0.018, 0.003],
            fall: &fall,
            thick: 0.0032,
            region: MAIN,
        },
    );
    gorge(&mut f, &w, &side, [hi.x, 0.102], tip.y);
    let z = |x: f32, y: f32| front(&w, x, y, 0.0);
    let k = |x: f32, y: f32| back(&w, x, y, 0.0);
    seam(
        &mut f,
        &w,
        &[
            z(0.108, arm.y - 0.150),
            z(0.092, hip + 0.18),
            z(0.100, hip + 0.045),
        ],
        0.0018,
    );
    seam(
        &mut f,
        &w,
        &[
            k(0.0, neck.y - 0.03),
            k(0.0, hip + 0.18),
            k(0.0, low - 0.01),
        ],
        0.0022,
    );
    f.sheet(MAIN, 0.0030, 0.0032, [16, 8], |u, v| {
        let e = (2.0 * u - 1.0).abs().powi(6) * 0.006;
        round(
            &w,
            36.0 + 40.0 * u,
            hip + 0.040 + 0.006 * u - (0.046 - e) * v,
            0.0030,
        )
    })
    .both();
    let on = [
        z(0.0105, vee.foot - 0.016),
        z(away(vee.foot - 0.112) + 0.017, vee.foot - 0.112),
    ];
    let cuff: Vec<Vec3> = [0.013, 0.030]
        .iter()
        .map(|d| on_arm(b, &w, line.wrist - d, -62.0, 0.0))
        .collect();
    // The breast pocket with its cloth, on the left alone.
    let (px, py) = (0.128, arm.y - 0.128);
    let mut pocket = Form::new(
        Vec3::new(px - 0.07, py - 0.05, 0.02),
        Vec3::new(px + 0.07, py + 0.07, 0.30),
        0.0022,
    );
    pocket.sheet(STRAP, 0.0, 0.0034, [18, 10], |u, v| {
        let peak = 0.020 + 0.024 * (1.0 - (3.0 * u - 1.0).abs().min((3.0 * u - 2.2).abs() + 0.25));
        front(
            &w,
            px + (u - 0.5) * 0.064,
            py + 0.006 * (u - 0.5) + peak * v,
            0.0034,
        )
    });
    pocket.sheet(MAIN, 0.0, 0.0032, [18, 6], |u, v| {
        front(
            &w,
            px + (u - 0.5) * 0.084,
            py + 0.010 * (u - 0.5) + 0.020 * (v - 0.5),
            0.0040,
        )
    });
    vec![
        f,
        buttons(&w, &on, 0.0105, TRIM, false),
        buttons(&w, &cuff, 0.0062, TRIM, true),
        pocket,
    ]
}

/// A soft blouse, tucked in: wide sleeves gathered into a cuff, and a bow at
/// the neck.
pub fn blouse(b: &Body) -> Vec<Form> {
    let (hip, neck) = (b.hip(), b.neck());
    let line = b.arm.clone();
    let cuff = line.wrist - 0.052;
    let c = cuff / line.wrist;
    let w = hang(
        b,
        &Hang {
            lean: [0.22, 0.36, 0.26],
            hull: 0.80,
            low: -0.02,
            ease: vec![(0.10, 0.012), (0.175, 0.020), (0.24, 0.018), (0.42, 0.0095)],
            top: 0.0070,
            sleeve: vec![
                (0.0, 0.0100, 0.013),
                (0.10, 0.0165, 0.018),
                (0.45, 0.0190, 0.032),
                (0.74, 0.0260, 0.052),
                (c - 0.050, 0.0260, 0.050),
                (c, 0.0100, 0.012),
                (1.0, 0.0095, 0.0105),
            ],
            least: vec![(0.0, 0.0065)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0042);
    let skin = b.flesh(false);
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            let up = ss(hip + 0.135, hip + 0.195, p.y);
            if up < 1.0 {
                let low = skin(p) - 0.0070;
                d = low + (d - low) * up;
            }
            if d.abs() > 0.04 {
                return d;
            }
            if let Some((down, angle)) = on_sleeve(&line, p, 0.17) {
                // Gathered into the cuff and into the shoulder's seam, long
                // soft folds between.
                let wave = (angle * 9.0 + 0.9 * (angle * 2.0).sin()).cos();
                let near =
                    ss(cuff - 0.17, cuff - 0.030, down) * ss(cuff + 0.002, cuff - 0.012, down);
                let head = ss(0.026, 0.045, down) * ss(0.13, 0.05, down);
                d -= wave * (0.0058 * near + 0.0026 * head);
                d -= 0.0014 * bell((down - cuff - 0.004) / 0.0030);
            } else {
                // Gathered under the neckband.
                let q = p.x.atan2(p.z);
                let near = ss(neck.y - 0.17, neck.y - 0.06, p.y) * ss(0.0, 0.03, p.z);
                let waist = ss(hip + 0.29, hip + 0.19, p.y) * ss(hip + 0.150, hip + 0.175, p.y);
                d -= 0.0022 * near * (q * 17.0).cos() + 0.0030 * waist * (q * 11.0 + 0.4).cos();
            }
            d
        })
    };
    let n = Neck::new(b, 0.004, [0.064, 0.066], 0.036);
    let mut f = Form::new(
        Vec3::new(-0.66, hip - 0.04, -0.22),
        Vec3::new(0.66, neck.y + 0.12, 0.28),
        0.0025,
    );
    {
        let line = line.clone();
        let long = line.wrist - 0.004;
        shell(&mut f, &w, 0.0065, move |p| {
            n.hole(p).max(hip - 0.010 - p.y).max(cuffed(&line, p, long))
        });
    }
    // The band round the neck.
    let throat = throat(b);
    f.add(TRIM, 0.003, move |p| {
        let up = p.y - neck.y + 0.42 * p.z;
        edge(
            (throat(p) - 0.0125).abs() - 0.0060,
            (up - 0.066).max(0.002 - up),
            0.0050,
        )
    });
    // The bow: a knot, two loops, two ends, well clear of the cloth.
    let at = front(&w, 0.0, neck.y - 0.022, 0.020);
    f.add(TRIM, 0.004, move |p| {
        let q = (p - at) / Vec3::new(0.015, 0.019, 0.018);
        (q.length() - 1.0) * 0.015
    })
    .near(at, 0.04);
    let own = w.clone();
    f.sheet(TRIM, 0.003, 0.0034, [40, 10], |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let out = 0.5 - 0.5 * c;
        let high = (0.012 + 0.024 * out.powf(0.7)) * (v * 2.0 - 1.0);
        let p = at
            + Vec3::new(
                0.006 + 0.094 * out,
                high - 0.022 * out * out,
                0.017 * s * (1.0 - 0.3 * out) - 0.012 * out,
            );
        clear(&own, p, 0.0095)
    })
    .both();
    f.sheet(TRIM, 0.003, 0.0034, [30, 8], |u, v| {
        let wide = 0.012 + 0.017 * u.sqrt();
        let x = 0.010 + 0.042 * u + (v - 0.5) * 2.0 * wide;
        let y = at.y - 0.010 - 0.165 * u - 0.020 * u * v;
        front(
            &own,
            x,
            y,
            0.0100 + 0.0040 * (v * 5.0 + u * 6.0).sin() * u + 0.008 * (1.0 - u),
        )
    })
    .both();
    vec![f]
}
