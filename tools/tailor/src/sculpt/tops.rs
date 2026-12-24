//! What is worn next to the skin.

use glam::Vec3;

use super::body::{Body, bell, ss};
use super::cloth::{Armhole, Folds, Hang, Neck, flutes, front, hang, shell, skirt};
use super::form::{Field, Form, field};

/// The region of a neck band.
const BAND: usize = 2;

/// How far the outer face of what hangs over a waistband stands off the skin.
const OVER_BAND: f32 = 0.0275;

/// The box round a top with sleeves, from so far below the hip.
fn room(b: &Body, low: f32) -> Form {
    let (y, x) = (b.hip() + low - 0.03, 0.66 + if b.man { 0.05 } else { 0.0 });
    Form::new(
        Vec3::new(-x, y, -0.22),
        Vec3::new(x, b.neck().y + 0.10, 0.26),
        0.0025,
    )
}

/// The least a loose top stands off the skin round the waistband.
fn over_band(b: &Body) -> Vec<(f32, f32)> {
    if b.man {
        vec![(0.080, OVER_BAND), (0.260, 0.0065)]
    } else {
        vec![(0.145, OVER_BAND), (0.300, 0.0060)]
    }
}

/// A band round the neck, standing a little proud of the cloth.
fn banded(w: Field, n: Neck, wide: f32, proud: f32) -> Field {
    field(move |p| w(p) - proud * (1.0 - ss(wide - 0.003, wide + 0.006, -n.hole(p))))
}

/// A plain tee: loose, a ribbed neck, its hem over the waistband.
pub fn tee(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let w = hang(
        b,
        &Hang {
            lean: [0.06, 0.22, 0.12],
            hull: 0.94,
            low: -0.06,
            ease: vec![(-0.05, 0.021), (0.10, 0.013), (0.42, 0.009)],
            top: 0.0055,
            sleeve: vec![
                (0.0, 0.006, 0.010),
                (0.35, 0.008, 0.014),
                (1.0, 0.008, 0.012),
            ],
            least: over_band(b),
        },
    );
    let w = field(move |p| {
        let low = ss(hip + 0.13, hip - 0.04, p.y);
        let fly = if p.z > 0.0 {
            0.0030 * bell(p.x / 0.05) * ss(hip + 0.12, hip + 0.08, p.y)
        } else {
            0.0
        };
        w(p) - 0.003 * (p.x.atan2(p.z) * 5.0 + 0.6).cos() * low - fly
    });
    let n = Neck::new(b, 0.004, [0.084, 0.086], 0.024);
    let w = banded(w, n, 0.0170, 0.0018);
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.004);
    folds.falling(b, &w, 0.0048);
    let z = |x: f32, y: f32| front(&w, x, y, 0.0);
    folds.add(
        &[
            z(-0.075, hip + 0.30),
            z(-0.030, hip + 0.16),
            z(-0.022, hip - 0.02),
            z(-0.030, hip - 0.09),
        ],
        0.0095,
        0.014,
        2,
    );
    folds.add(
        &[
            z(0.080, hip + 0.33),
            z(0.045, hip + 0.18),
            z(0.030, hip + 0.02),
            z(0.036, hip - 0.09),
        ],
        0.0085,
        0.013,
        2,
    );
    folds.add(
        &[
            z(-0.050, arm.y - 0.02),
            z(0.0, arm.y - 0.050),
            z(0.055, arm.y - 0.02),
        ],
        0.0040,
        0.013,
        2,
    );
    folds.sleeve(b, &w, 0.0052);
    let w = field(move |p| w(p) - folds.at(p));
    let (line, mut f) = (b.arm.clone(), room(b, -0.04));
    let long = line.wrist - 0.010;
    shell(&mut f, &w, 0.0070, move |p| {
        n.hole(p).max(hip - 0.040 - p.y).max(if p.x.abs() > 0.12 {
            line.along(p) - long
        } else {
            -1.0
        })
    });
    neck_band(&mut f, n, 0.0170);
    vec![f]
}

/// The band's colour, and the furrow it is sewn along.
fn neck_band(f: &mut Form, n: Neck, wide: f32) {
    f.paint(BAND, move |p| -n.hole(p) - wide - 0.002);
    f.groove(0.0007, 0.0030, move |p| (-n.hole(p) - wide - 0.002).abs());
}

/// Her plain top: close to the body, a soft round neckline, tucked into the
/// waistband.
pub fn top(b: &Body) -> Vec<Form> {
    let (hip, arm) = (b.hip(), b.shoulder());
    let w = hang(
        b,
        &Hang {
            lean: [0.30, 0.50, 0.35],
            hull: 0.6,
            low: -0.02,
            ease: vec![(0.02, 0.0045), (0.16, 0.0065), (0.42, 0.0055)],
            top: 0.0045,
            sleeve: vec![(0.0, 0.0045, 0.0065), (1.0, 0.0060, 0.0080)],
            least: vec![(0.0, 0.0050)],
        },
    );
    let n = Neck::new(b, 0.012, [0.100, 0.112], -0.005);
    let w = banded(w, n, 0.0130, 0.0016);
    let mut folds = Folds::default();
    let z = |x: f32, y: f32| front(&w, x, y, 0.0);
    folds.add(
        &[
            z(-0.070, hip + 0.29),
            z(-0.040, hip + 0.20),
            z(-0.028, hip + 0.10),
            z(-0.030, hip),
        ],
        0.0062,
        0.011,
        2,
    );
    folds.add(
        &[
            z(0.066, hip + 0.28),
            z(0.030, hip + 0.19),
            z(0.018, hip + 0.10),
            z(0.020, hip),
        ],
        0.0066,
        0.011,
        2,
    );
    folds.add(
        &[
            z(-0.060, arm.y - 0.070),
            z(0.0, arm.y - 0.098),
            z(0.060, arm.y - 0.070),
        ],
        0.0028,
        0.012,
        2,
    );
    folds.sleeve(b, &w, 0.0040);
    let skin = b.flesh(false);
    let w = field(move |p| {
        // Below the band it lies on the skin.
        let up = ss(hip + 0.135, hip + 0.200, p.y);
        let d = w(p) - folds.at(p);
        if up >= 1.0 {
            return d;
        }
        let low = skin(p) - 0.0065;
        low + (d - low) * up
    });
    let (line, mut f) = (b.arm.clone(), room(b, -0.01));
    let long = line.wrist - 0.010;
    shell(&mut f, &w, 0.0060, move |p| {
        n.hole(p).max(hip - 0.010 - p.y).max(if p.x.abs() > 0.1 {
            line.along(p) - long
        } else {
            -1.0
        })
    });
    neck_band(&mut f, n, 0.0130);
    vec![f]
}

/// Ribs of knitwear: raised cords side by side, by how far along they run.
fn ribs(along: f32) -> f32 {
    let wave = (along * std::f32::consts::TAU).cos();
    0.0016 * wave.signum() * wave.abs().powf(0.6)
}

/// A thick sweater: a rolled neck, ribs at the cuffs and the hem, and two
/// cables down the front and the back.
pub fn sweater(b: &Body) -> Vec<Form> {
    let (hip, arm, neck) = (b.hip(), b.shoulder(), b.neck());
    let w = hang(
        b,
        &Hang {
            lean: [0.05, 0.20, 0.12],
            hull: 0.94,
            low: -0.06,
            ease: vec![(-0.05, 0.022), (0.02, 0.026), (0.10, 0.022), (0.44, 0.012)],
            top: 0.0085,
            sleeve: vec![
                (0.0, 0.0095, 0.016),
                (0.40, 0.012, 0.022),
                (0.82, 0.012, 0.024),
                (0.92, 0.009, 0.010),
                (1.0, 0.009, 0.010),
            ],
            least: vec![(0.080, 0.0285), (0.260, 0.0095)],
        },
    );
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0045);
    folds.falling(b, &w, 0.0035);
    folds.sleeve(b, &w, 0.0062);
    let line = b.arm.clone();
    let (cuff, hem) = (line.wrist - 0.060, hip + 0.012);
    let w: Field = {
        let line = line.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() > 0.03 {
                return d;
            }
            let x = p.x.abs();
            let at = if x > 0.14 {
                line.find(p)
            } else {
                line.find(Vec3::new(0.14, p.y, p.z))
            };
            let sleeve = x > 0.2 && at.off - at.reach < 0.06;
            if sleeve && at.down > cuff - 0.004 {
                d -= ribs(at.angle * 18.0 / std::f32::consts::TAU)
                    * ss(cuff, cuff + 0.006, at.down)
                    - 0.003 * ss(cuff + 0.006, cuff - 0.004, at.down);
            } else if !sleeve && p.y < hem + 0.004 {
                d -=
                    ribs(p.x.atan2(p.z) * 88.0 / std::f32::consts::TAU) * ss(hem, hem - 0.006, p.y);
            }
            // A cable: two cords that pass over one another, and a purl
            // furrow on either side.
            if x < 0.105 && p.y > hem + 0.01 {
                let u = (x - 0.062) / 0.019;
                let turn = p.y / 0.066 * std::f32::consts::TAU;
                let cord = |side: f32| {
                    let v = (u - side * 0.5 * turn.sin()) / 0.62;
                    (1.0 - v * v).max(0.0).sqrt() * (0.75 + 0.25 * side * turn.cos())
                };
                let run = ss(arm.y - 0.02, arm.y - 0.05, p.y) * ss(hem + 0.01, hem + 0.03, p.y);
                d -= run
                    * (0.0042 * cord(1.0).max(cord(-1.0)) - 0.0018 * bell((u.abs() - 1.45) / 0.22));
            }
            d
        })
    };
    let mut f = room(b, -0.045);
    let long = line.wrist;
    let level = move |p: Vec3| p.y - neck.y + 0.10 * p.z;
    // The cloth goes on inside the roll.
    let n = Neck::new(b, 0.004, [0.072, 0.070], 0.050);
    shell(&mut f, &w, 0.0080, move |p| {
        n.hole(p).max(hip - 0.045 - p.y).max(if p.x.abs() > 0.12 {
            line.along(p) - long
        } else {
            -1.0
        })
    });
    let line = b.arm.clone();
    f.paint(BAND, move |p| {
        let at = line.find(p);
        if p.x.abs() > 0.2 && at.off - at.reach < 0.06 {
            cuff - at.down
        } else {
            p.y - hem
        }
    });
    f.add(BAND, 0.006, move |p| {
        // A tube turned over on itself, leaning out as it falls.
        let up = level(p);
        let q = Vec3::new(p.x, 0.0, p.z - 0.004 - 0.30 * up);
        let (a, c) = (q.x / 0.084, q.z / if q.z > 0.0 { 0.078 } else { 0.080 });
        let g = a.hypot(c).max(1e-3);
        let off = (g - 1.0) * 0.080 - 0.004 * ss(0.075, 0.030, up);
        let rib = ribs(q.x.atan2(q.z) * 34.0 / std::f32::consts::TAU);
        // Behind, the cloth reaches higher.
        let low = -0.014 + 0.046 * super::body::ss(0.0, -0.05, p.z);
        super::form::edge(off.abs() - 0.0080 - rib, (up - 0.086).max(low - up), 0.0080)
    });
    vec![f]
}

/// A tank top with bound edges, worn over the waistband.
pub fn tank(b: &Body) -> Vec<Form> {
    let hip = b.hip();
    let w = hang(
        b,
        &Hang {
            lean: [0.22, 0.42, 0.28],
            hull: 0.75,
            low: -0.04,
            ease: vec![(-0.03, 0.010), (0.16, 0.0080), (0.42, 0.0055)],
            top: 0.0045,
            sleeve: vec![(0.0, 0.0045, 0.0065)],
            least: over_band(b),
        },
    );
    let mut folds = Folds::default();
    let z = |x: f32, y: f32| front(&w, x, y, 0.0);
    folds.add(
        &[
            z(-0.080, hip + 0.28),
            z(-0.050, hip + 0.18),
            z(-0.034, hip + 0.06),
            z(-0.036, hip - 0.04),
        ],
        0.0060,
        0.012,
        2,
    );
    folds.add(
        &[
            z(0.074, hip + 0.27),
            z(0.036, hip + 0.18),
            z(0.024, hip + 0.06),
            z(0.028, hip - 0.04),
        ],
        0.0064,
        0.012,
        2,
    );
    folds.falling(b, &w, 0.0030);
    let n = Neck::new(b, 0.012, [0.092, 0.118], -0.030);
    let arm = Armhole::new(b, 0.128, 0.112);
    let open = move |p: Vec3| n.hole(p).max(arm.hole(p));
    let w = {
        let open = open.clone();
        field(move |p| w(p) - folds.at(p) - 0.0014 * (1.0 - ss(0.007, 0.013, -open(p))))
    };
    let mut f = room(b, -0.03);
    let own = open.clone();
    shell(&mut f, &w, 0.0060, move |p| own(p).max(hip - 0.030 - p.y));
    f.paint(BAND, move |p| -open(p) - 0.0105);
    vec![f]
}

/// A dress: a close bodice on broad straps, a sash, and a skirt to the ankle
/// that its length takes up.
pub fn dress(b: &Body) -> Vec<Form> {
    let (hip, low) = (b.hip(), 0.085);
    let waist = hip + 0.150;
    let bodice = hang(
        b,
        &Hang {
            lean: [0.32, 0.55, 0.36],
            hull: 0.65,
            low: 0.0,
            ease: vec![(0.02, 0.0055), (0.16, 0.0060), (0.42, 0.0060)],
            top: 0.0050,
            sleeve: vec![(0.0, 0.0050, 0.0065)],
            least: vec![(0.0, 0.0055)],
        },
    );
    let falls = skirt(
        b,
        &[
            (low, 0.300, 0.265),
            (0.45, 0.245, 0.205),
            (0.70, 0.205, 0.155),
            (0.86, 0.178, 0.122),
        ],
        0.0060,
        9.0,
        0.0190,
    );
    let mut folds = Folds::default();
    folds.pulls(b, &bodice, 0.0022);
    let n = Neck::new(b, 0.012, [0.096, 0.118], -0.040);
    let arm = Armhole::new(b, 0.136, 0.108);
    let open = move |p: Vec3| n.hole(p).max(arm.hole(p));
    let w = {
        let open = open.clone();
        field(move |p| {
            let up = ss(waist - 0.012, waist + 0.012, p.y);
            let mut d = 0.0;
            if up > 0.0 {
                d += (bodice(p) - folds.at(p) - 0.0014 * (1.0 - ss(0.006, 0.012, -open(p)))) * up;
            }
            if up < 1.0 {
                d += falls(p) * (1.0 - up);
            }
            d
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.36, low - 0.02, -0.33),
        Vec3::new(0.36, b.neck().y + 0.08, 0.33),
        0.0027,
    );
    shell(&mut f, &w, 0.0060, move |p| open(p).max(low - p.y));
    let own = w.clone();
    f.add(BAND, 0.0015, move |p| {
        // The sash, in three soft pleats.
        let pleat = 0.0012
            * (((p.y - waist) / 0.0145 + 0.8 * p.x.atan2(p.z).sin()) * std::f32::consts::TAU).cos();
        super::cloth::belt(
            own(p) - pleat,
            p,
            p.y - 0.10 * p.z.max(0.0),
            [waist - 0.036, waist + 0.010],
            0.0045,
        )
    });
    vec![f]
}

/// A tunic to the middle of the thigh: a slit neck, broad woven borders, and
/// a belt it blouses over.
pub fn tunic(b: &Body) -> Vec<Form> {
    const HIDE: usize = 3;
    const METAL: usize = 4;
    let (hip, neck) = (b.hip(), b.neck());
    let (waist, low) = (hip + 0.085, hip - 0.250);
    let w = hang(
        b,
        &Hang {
            lean: [0.10, 0.34, 0.22],
            hull: 0.94,
            low: -0.25,
            ease: vec![
                (-0.25, 0.050),
                (-0.05, 0.030),
                (0.068, 0.014),
                (0.100, 0.014),
                (0.140, 0.026),
                (0.24, 0.018),
                (0.45, 0.010),
            ],
            top: 0.0070,
            sleeve: vec![
                (0.0, 0.0085, 0.014),
                (0.45, 0.010, 0.022),
                (0.86, 0.011, 0.028),
                (1.0, 0.012, 0.018),
            ],
            least: vec![(0.0, 0.0290), (0.120, 0.0270), (0.260, 0.0090)],
        },
    );
    let w = field(move |p| {
        let q = p.x.atan2(p.z);
        let below = ss(waist - 0.02, low, p.y);
        let above = ss(waist + 0.12, waist + 0.045, p.y) * ss(waist + 0.006, waist + 0.030, p.y);
        w(p) - 0.0120 * below * flutes(q, 8.0)
            - 0.0032 * above * flutes(q, 14.0)
            - 0.0020
                * ss(waist - 0.06, waist - 0.02, p.y)
                * (1.0 - above)
                * ss(waist + 0.02, waist, p.y)
                * flutes(q, 13.0)
    });
    let mut folds = Folds::default();
    folds.pulls(b, &w, 0.0050);
    folds.sleeve(b, &w, 0.0060);
    let n = Neck::new(b, 0.004, [0.090, 0.094], 0.020);
    let slit = neck.y - 0.165;
    let open = move |p: Vec3| {
        let v = if p.z > 0.0 {
            0.0035 + 0.12 * (p.y - slit) - p.x.abs()
        } else {
            -0.5
        };
        n.hole(p).max(v.min(p.y - slit))
    };
    let line = b.arm.clone();
    let long = line.wrist - 0.004;
    // How far into the border a place is, and how far along it.
    let hem = move |p: Vec3| low + 0.004 * (p.x.atan2(p.z) * 3.0).sin();
    let border = {
        let line = line.clone();
        move |p: Vec3| -> (f32, f32) {
            let round = p.x.atan2(p.z);
            let at = line.find(p);
            if p.x.abs() > 0.22 && at.off - at.reach < 0.07 && at.down > 0.10 {
                return (long - 0.040 - at.down, at.angle * 0.045);
            }
            let (neck, hem) = (-open(p) - 0.026, p.y - hem(p) - 0.042);
            if neck < hem {
                (
                    neck,
                    if p.y < slit + 0.12 && p.z > 0.0 {
                        p.y
                    } else {
                        round * 0.10
                    },
                )
            } else {
                (hem, round * 0.19)
            }
        }
    };
    let w = {
        let border = border.clone();
        field(move |p| {
            let mut d = w(p) - folds.at(p);
            if d.abs() < 0.02 {
                let (off, along) = border(p);
                // Raised, with a row of lozenges.
                let lozenge = ((along / 0.018).rem_euclid(1.0) - 0.5).abs()
                    + ((off + 0.021) / 0.026).abs()
                    - 0.34;
                d -= 0.0013 * ss(0.002, -0.002, off)
                    + 0.0014 * ss(0.10, -0.06, lozenge) * ss(0.0, -0.004, off);
            }
            d
        })
    };
    let mut f = room(b, -0.25);
    shell(&mut f, &w, 0.0075, move |p| {
        open(p).max(hem(p) - p.y).max(if p.x.abs() > 0.2 {
            line.along(p) - long
        } else {
            -1.0
        })
    });
    f.paint(BAND, move |p| border(p).0);
    let own = w.clone();
    let strap = move |p: Vec3| p.y - waist - 0.10 * (p.z - 0.02) * 0.3;
    f.add(HIDE, 0.0010, move |p| {
        super::cloth::belt(own(p), p, strap(p), [-0.020, 0.020], 0.0060)
    });
    // Its loose end hangs down beside the buckle.
    let own = w.clone();
    f.add(HIDE, 0.0010, move |p| {
        let (x, y) = (p.x + 0.040 + 0.05 * (waist - p.y), p.y - waist);
        super::form::edge(
            (own(p) - 0.0085).max(-0.002 - own(p)),
            (x.abs() - 0.0155).max(y - 0.010).max(-0.150 - y).max(-p.z),
            0.0018,
        )
    });
    let own = w.clone();
    f.add(METAL, 0.0, move |p| {
        let (x, y) = ((p.x - 0.006).abs(), strap(p).abs());
        let ring = super::form::edge(x - 0.028, y - 0.027, 0.006).max(-super::form::edge(
            x - 0.020,
            y - 0.019,
            0.004,
        ));
        let pin = (y - 0.0022).max(x - 0.026);
        super::form::edge(
            (own(p) - 0.0105).max(0.002 - own(p)),
            ring.min(pin).max(-p.z),
            0.0016,
        )
    });
    vec![f]
}
