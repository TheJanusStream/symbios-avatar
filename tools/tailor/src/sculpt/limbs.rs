//! More for the legs, the second time: leggings, joggers, a hakama, a tutu,
//! breeches, harem trousers and plate.

use std::f32::consts::PI;
use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, Wrap, bell, ss};
use super::cloth::{Folds, LINING, MAIN, belt, buttons, cord, fall, front, round, shell, skirt};
use super::form::{Field, Form, edge, field, meet};
use super::lower::{Legs, banded, knife, raised, turned};

const TRIM: usize = 2;

/// How trousers are cut.
struct Cut {
    top: f32,
    /// How far below the body's own crotch theirs is.
    deep: f32,
    /// How far the cloth stands off the hips and off the legs.
    ease: [f32; 2],
    /// How wide the hips are at the least, at the crotch and above it.
    hips: [[f32; 2]; 2],
    /// The leg at the least: height, middle and half width across and along.
    leg: Vec<[f32; 5]>,
    /// How far apart the swellings are that the cloth spans.
    span: f32,
}

fn trousers(b: &Body, cut: &Cut) -> Arc<Legs> {
    let (hip, knee) = (b.hip(), b.knee());
    let crotch = Vec2::new(0.010, b.crotch() - cut.deep);
    let bare = Wrap::of(&b.skin, 0.02, b.crotch() + 0.13, true).drop(0.14);
    let [on, off] = cut.ease;
    let [low, high] = cut.hips;
    let hips = Wrap::of(&b.soft, crotch.y - 0.04, cut.top + 0.08, false)
        .ease(move |y, _| on * (0.35 + 0.65 * ss(hip + 0.08, crotch.y + 0.02, y)))
        .tube(&[
            [crotch.y - 0.04, 0.0, 0.000, low[0], low[1]],
            [b.crotch() + 0.06, 0.0, -0.002, high[0], high[1]],
        ])
        .span(cut.span * 0.5)
        .smooth(5);
    let eased = bare
        .clone()
        .ease(move |_, w| off * (1.0 - 0.45 * (-w.x).max(0.0)))
        .tube(&cut.leg);
    let leg = eased
        .clone()
        .span(cut.span)
        .inside(&eased)
        .smooth(6)
        .meets(&hips, crotch.y - 0.15, crotch.y - 0.025)
        .over(&bare, (off * 0.7).min(0.008))
        .smooth(2);
    Arc::new(Legs {
        hips,
        leg,
        crotch,
        middle: Vec2::new(knee.x + 0.004, 0.0),
    })
}

/// A curve round the left leg between two turns and heights, laid on cloth.
fn along(base: &Field, middle: Vec2, [a0, y0]: [f32; 2], [a1, y1]: [f32; 2]) -> Vec<Vec3> {
    (0..6)
        .map(|i| {
            let u = i as f32 / 5.0;
            let (s, c) = (a0 + (a1 - a0) * u).to_radians().sin_cos();
            let out = Vec3::new(c, 0.0, s);
            let from = Vec3::new(middle.x, y0 + (y1 - y0) * u, middle.y) + out * 0.24;
            let mut p = fall(base, from, -out, 0.0);
            p.x = p.x.max(0.006);
            p
        })
        .collect()
}

/// Leggings: close all the way down, a broad band round the waist, and a panel
/// of the second colour that winds down the outside of the leg.
pub fn leggings(b: &Body) -> Vec<Form> {
    let hip = b.hip();
    let (top, low) = (hip + 0.150, 0.092);
    let legs = trousers(
        b,
        &Cut {
            top,
            deep: 0.006,
            ease: [0.0050, 0.0036],
            hips: [[0.0, 0.0], [0.0, 0.0]],
            leg: vec![[0.05, 0.0, 0.0, 0.0, 0.0], [0.60, 0.0, 0.0, 0.0, 0.0]],
            span: 0.0,
        },
    );
    let skin = b.skin.clone();
    let own = legs.clone();
    let base: Field = field(move |p| {
        // The skin itself, but for the hollows the wrap spans.
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        let bare = skin.at(q) - 0.0042;
        own.at(p).max(bare - 0.004).min(bare)
    });
    let base = banded(b, base, top, 0.0046, 0.06);
    let middle = legs.middle;
    let panel = {
        let legs = legs.clone();
        move |p: Vec3| {
            // From the hip behind to the shin in front.
            let t = ((hip - p.y) / (hip - low)).clamp(0.0, 1.0);
            let mid = -0.75 + 1.35 * ss(0.05, 0.95, t);
            let wide = 0.30 + 0.16 * (t * PI).sin();
            ((legs.turn(p) - mid).abs() - wide) * 0.075 + ss(0.035, 0.015, p.x.abs()) * 0.05
        }
    };
    let on = panel.clone();
    let w: Field = field(move |p| {
        let d = base(p);
        if d.abs() > 0.02 {
            return d;
        }
        d + 0.0010 * bell(on(p) / 0.0022) + 0.0010 * bell((p.y - top + 0.062) / 0.0022)
    });
    let mut f = Form::new(
        Vec3::new(-0.23, low - 0.02, -0.20),
        Vec3::new(0.23, top + 0.02, 0.21),
        0.0022,
    );
    shell(&mut f, &w, 0.0050, move |p| (p.y - top).max(low - p.y));
    f.paint(TRIM, move |p| panel(p).max(p.y - top + 0.062));
    let _ = middle;
    vec![f]
}

/// Joggers: soft and loose, drawn in to knitted cuffs, a wide band with its
/// cord tied in front.
pub fn joggers(b: &Body) -> Vec<Form> {
    let (hip, knee, ankle) = (b.hip(), b.knee(), b.ankle());
    let (top, low) = (hip + 0.085, 0.072);
    let cuff = 0.142;
    let legs = trousers(
        b,
        &Cut {
            top,
            deep: 0.046,
            ease: [0.026, 0.016],
            hips: [[0.198, 0.128], [0.192, 0.122]],
            leg: vec![
                [0.05, ankle.x, ankle.z - 0.004, 0.046, 0.054],
                [cuff - 0.008, ankle.x, ankle.z - 0.004, 0.050, 0.060],
                [cuff + 0.040, ankle.x + 0.004, ankle.z - 0.004, 0.080, 0.092],
                [knee.y * 0.65, knee.x + 0.006, knee.z - 0.022, 0.090, 0.103],
                [knee.y, knee.x + 0.006, knee.z - 0.014, 0.092, 0.106],
                [b.crotch() - 0.08, knee.x + 0.004, 0.004, 0.102, 0.124],
            ],
            span: 0.16,
        },
    );
    let base: Field = {
        let legs = legs.clone();
        field(move |p| legs.at(p))
    };
    let base = banded(b, base, top, 0.0095, 0.16);
    let mut folds = Folds::default();
    let h = b.crotch();
    for (from, to, high, side) in [
        ([10.0, 0.250], [150.0, 0.205], 0.0110, 1i8),
        ([30.0, 0.215], [172.0, 0.262], 0.0105, -1),
        ([-150.0, 0.225], [-30.0, 0.195], 0.0100, 0),
        ([-160.0, 0.270], [-10.0, 0.300], 0.0080, 0),
        ([20.0, 0.330], [150.0, 0.310], 0.0070, 0),
        ([-165.0, 0.640 * h], [-55.0, 0.600 * h], 0.0085, 0),
        ([-130.0, 0.580 * h], [-20.0, 0.625 * h], 0.0070, 0),
        ([-150.0, 0.930 * h], [-60.0, 1.000 * h], 0.0070, 0),
        ([150.0, 0.930 * h], [60.0, 1.030 * h], 0.0060, 0),
    ] {
        folds.add(&along(&base, legs.middle, from, to), high, 0.018, side);
    }
    let own = legs.clone();
    let w: Field = field(move |p| {
        let mut d = base(p) - folds.at(p);
        if d.abs() > 0.03 {
            return d;
        }
        let turn = own.turn(p);
        let ribs = ss(cuff + 0.002, cuff - 0.003, p.y);
        d -= ribs * 0.0011 * (turn * 24.0).cos();
        d += 0.0016 * bell((p.y - cuff) / 0.0030);
        // Gathered under its band.
        let near = bell((p.y - top + 0.070) / 0.030) * ss(top - 0.044, top - 0.056, p.y);
        d - 0.0030 * near * (p.x.atan2(p.z) * 24.0).cos()
    });
    let mut f = Form::new(
        Vec3::new(-0.26, low - 0.02, -0.21),
        Vec3::new(0.26, top + 0.02, 0.24),
        0.0025,
    );
    shell(&mut f, &w, 0.0068, move |p| (p.y - top).max(low - p.y));
    f.paint(TRIM, move |p| p.y - cuff);
    let own = w.clone();
    f.add(MAIN, 0.0015, move |p| {
        let rib = 0.0007 * (p.x.atan2(p.z) * 80.0).cos();
        belt(own(p) - rib, p, p.y, [top - 0.046, top], 0.0030)
    });
    // The cord: two ends below a small bow.
    let knot = front(&w, 0.0, top - 0.024, 0.0045);
    let ends = [
        front(&w, 0.016, top - 0.075, 0.0055),
        front(&w, 0.021, top - 0.125, 0.0060),
    ];
    let loops = [
        front(&w, 0.022, top - 0.016, 0.0060),
        front(&w, 0.028, top - 0.036, 0.0060),
    ];
    f.add(3, 0.0010, move |p| {
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        let line = cord(&[knot, ends[0], ends[1]], q) - 0.0034;
        let bow = cord(&[knot, loops[0], loops[1], knot], q) - 0.0030;
        line.min(bow).min((q - ends[1]).length() - 0.0048)
    })
    .near(knot, 0.16);
    vec![f]
}

/// A hakama: pressed pleats from a high waist to the ankles, as wide as a
/// skirt, tied with long flat strings that cross in front.
pub fn hakama(b: &Body) -> Vec<Form> {
    const PLEATS: f32 = 5.5;
    let hip = b.hip();
    let (top, low) = (hip + 0.150, 0.055);
    let falls = skirt(
        b,
        &[
            (low, 0.290, 0.250),
            (0.45, 0.256, 0.212),
            (0.78, 0.220, 0.168),
            (hip, 0.200, 0.142),
        ],
        0.016,
        1.0,
        0.0,
    );
    let falls = banded(b, falls, top, 0.0200, 0.22);
    let w: Field = field(move |p| {
        let d = falls(p);
        if d.abs() > 0.06 {
            return d;
        }
        let open = 0.45 * ss(top - 0.02, hip - 0.04, p.y) + 0.55 * ss(hip, low, p.y);
        let s = turned(p, 0.240, 0.198);
        // Deep pleats in front, all turned to the middle; behind it is plain
        // but for one.
        let before = ss(0.56, 0.44, s);
        let fold = |s: f32| knife((0.96 - s * PLEATS).rem_euclid(1.0));
        let deep = raised(d, s, 0.68, |s| 0.0270 * open * before * (fold(s) - 0.5));
        // The legs part: the middle falls back between them.
        let middle = 0.0200 * bell(p.x / 0.018) * ss(hip - 0.10, low, p.y);
        deep + middle - 0.0100 * (1.0 - before) * open * (s * 14.0).cos()
    });
    let mut f = Form::new(
        Vec3::new(-0.36, low - 0.03, -0.31),
        Vec3::new(0.36, top + 0.04, 0.34),
        0.0027,
    );
    shell(&mut f, &w, 0.0070, move |p| (p.y - top).max(low - p.y));
    // The stiff board behind, and the strings.
    let own = w.clone();
    f.add(MAIN, 0.0020, move |p| {
        let high = top + 0.012 - 0.20 * (p.x.abs() - 0.05).max(0.0);
        edge(
            (own(p) - 0.0065).max(-0.004 - own(p)),
            (p.y - high)
                .max(top - 0.070 - p.y)
                .max(p.x.abs() - 0.105)
                .max(p.z),
            0.0030,
        )
    });
    let own = w.clone();
    f.add(TRIM, 0.0012, move |p| {
        belt(own(p), p, p.y, [top - 0.040, top + 0.001], 0.0052)
    });
    // They cross below the band and are tied; the ends hang to the thigh.
    let knot = front(&w, 0.0, top - 0.046, 0.0085);
    let own = w.clone();
    f.add(TRIM, 0.0020, move |p| {
        let q = p - knot;
        let heart = edge(
            (q.x.abs() - 0.021).max(q.y.abs() - 0.0185),
            q.z.abs() - 0.0095,
            0.0060,
        );
        let x = p.x.abs() - 0.016 - 0.12 * (knot.y - p.y).max(0.0);
        let ends = edge(
            (own(p) - 0.0125).max(0.0040 - own(p)),
            (x.abs() - 0.0125)
                .max(p.y - knot.y)
                .max(knot.y - 0.235 - p.y)
                .max(-p.z),
            0.0020,
        );
        heart.min(ends)
    })
    .near(knot - Vec3::Y * 0.10, 0.20);
    vec![f]
}

/// A dancer's tutu: a close yoke with a point in front, and under it layer on
/// layer of stiff net that stands out from the hips.
pub fn tutu(b: &Body) -> Vec<Form> {
    let hip = b.hip();
    let top = hip + 0.135;
    let from = hip + 0.040;
    let close = skirt(
        b,
        &[(hip - 0.10, 0.10, 0.08), (hip, 0.10, 0.08)],
        0.0075,
        1.0,
        0.0,
    );
    let mut f = Form::new(
        Vec3::new(-0.44, hip - 0.24, -0.40),
        Vec3::new(0.44, top + 0.02, 0.42),
        0.0027,
    );
    let own = close.clone();
    let yoke = move |p: Vec3| hip - 0.012 - 0.050 * bell(p.x / 0.055) * ss(0.0, 0.03, p.z) - p.y;
    shell(&mut f, &own, 0.0060, move |p| (p.y - top).max(yoke(p)));
    let own = close.clone();
    f.paint(TRIM, move |p| {
        (yoke(p) + 0.0105)
            .max(-yoke(p) - 0.03)
            .min(top - 0.012 - p.y)
            .max(own(p).abs() - 0.004)
    });
    // What stands out is one body: layer upon layer of net is too thin and too
    // close to be told apart but at the rim, where their edges run in waves one
    // below the other, and along the pleats.
    const PLEATS: f32 = 19.0;
    let long = 0.190;
    let place = move |p: Vec3| {
        let out = close(p.with_y(p.y.max(hip - 0.05))).max(0.0);
        let turn = p.x.abs().atan2(p.z) * PLEATS;
        let t = out / long;
        // It rises off the hip a little and droops at the end.
        let middle = from - 0.030 - 0.055 * t - 0.050 * t * t * t;
        (
            out,
            turn,
            (p.y - middle) / (0.022 + 0.034 * ss(0.0, 0.9, t)),
            t,
        )
    };
    let shape = {
        let place = place.clone();
        move |p: Vec3| {
            let (out, _, high, t) = place(p);
            let half = 0.022 + 0.034 * ss(0.0, 0.9, t);
            // The lower layers are the shorter ones.
            let rim = long - 0.022 * (0.5 - 0.5 * high).clamp(0.0, 1.0);
            edge(
                (high.abs() - 1.0) * half,
                (out - rim).max(0.002 - out),
                0.0100,
            )
        }
    };
    f.add(MAIN, 0.0120, shape);
    // Which layer's edge is at a height of the rim: each hangs in waves over
    // the next.
    let layer = {
        let place = place.clone();
        move |p: Vec3| {
            let (_, turn, high, t) = place(p);
            let wave = 0.20 * turn.sin() + 0.08 * (turn * 0.37).sin();
            ((high * 2.4 + wave) * ss(0.70, 0.95, t), t)
        }
    };
    let own = layer.clone();
    f.paint(LINING, move |p| {
        let (run, t) = own(p);
        let off = (run - run.round()).abs();
        // The hollow below each edge.
        ((off - 0.17) * 0.020).max(0.86 - t)
    });
    f.groove(0.0070, 0.0050, move |p| {
        let (run, t) = layer(p);
        ((run - run.round()).abs() * 0.020).max((0.88 - t) * 0.1)
    });
    f.groove(0.0040, 0.0040, move |p| {
        let (_, turn, _, t) = place(p);
        ((turn * 0.5).sin().abs() * 0.0130 * (0.3 + t)).max((0.12 - t) * 0.1)
    });
    vec![f]
}

/// Breeches to below the knee, of another century: a front that buttons at
/// both sides, full over the seat, a band with a buckle at the knee.
pub fn breeches(b: &Body) -> Vec<Form> {
    const METAL: usize = 3;
    let (hip, knee) = (b.hip(), b.knee());
    let (top, low) = (hip + 0.115, knee.y - 0.112);
    let cuff = low + 0.030;
    let legs = trousers(
        b,
        &Cut {
            top,
            deep: 0.022,
            ease: [0.016, 0.0095],
            hips: [[0.186, 0.118], [0.182, 0.116]],
            leg: vec![
                [low - 0.02, knee.x, knee.z - 0.022, 0.054, 0.060],
                [cuff + 0.010, knee.x, knee.z - 0.020, 0.060, 0.066],
                [knee.y + 0.005, knee.x + 0.003, knee.z - 0.012, 0.080, 0.089],
                [b.crotch() - 0.12, knee.x + 0.008, 0.002, 0.098, 0.116],
            ],
            span: 0.12,
        },
    );
    let base: Field = {
        let legs = legs.clone();
        field(move |p| legs.at(p))
    };
    let base = banded(b, base, top, 0.0085, 0.14);
    let mut folds = Folds::default();
    for (from, to, high, side) in [
        ([20.0, knee.y + 0.050], [160.0, knee.y + 0.030], 0.0055, 1i8),
        ([30.0, knee.y + 0.025], [165.0, knee.y + 0.055], 0.0050, -1),
        ([-160.0, knee.y + 0.060], [-30.0, knee.y + 0.030], 0.0065, 0),
        ([-150.0, knee.y + 0.010], [-20.0, knee.y + 0.045], 0.0050, 0),
        (
            [-150.0, b.crotch() - 0.03],
            [-60.0, b.crotch() + 0.02],
            0.0055,
            0,
        ),
        (
            [150.0, b.crotch() - 0.04],
            [60.0, b.crotch() + 0.03],
            0.0050,
            0,
        ),
    ] {
        folds.add(&along(&base, legs.middle, from, to), high, 0.015, side);
    }
    // The flap in front, below nought on it.
    let flap = move |p: Vec3| {
        if p.z > 0.0 {
            edge(p.x.abs() - 0.094, hip - 0.055 - p.y, 0.020)
        } else {
            0.05
        }
    };
    let own = legs.clone();
    let w: Field = field(move |p| {
        let mut d = base(p) - folds.at(p);
        if d.abs() > 0.02 {
            return d;
        }
        d -= 0.0034 * ss(0.0014, -0.0016, flap(p)) * ss(top - 0.030, top - 0.034, p.y);
        let side = (own.turn(p) * 0.085)
            .abs()
            .max(p.y - top + 0.05)
            .max(0.03 - p.x.abs());
        d += 0.0016 * bell(side.max(0.0) / 0.0026);
        d - 0.0030 * ss(cuff + 0.001, cuff - 0.002, p.y)
    });
    let mut f = Form::new(
        Vec3::new(-0.25, low - 0.02, -0.20),
        Vec3::new(0.25, top + 0.02, 0.23),
        0.0023,
    );
    shell(&mut f, &w, 0.0064, move |p| (p.y - top).max(low - p.y));
    let own = w.clone();
    f.add(MAIN, 0.0015, move |p| {
        belt(own(p), p, p.y, [top - 0.036, top], 0.0036)
    });
    f.paint(TRIM, move |p| p.y - cuff);
    // The buckle outside the knee.
    let (own, out) = (w.clone(), legs.clone());
    f.add(METAL, 0.0, move |p| {
        let q = Vec2::new((out.turn(p) - 0.35) * 0.062, p.y - 0.5 * (low + cuff));
        edge(
            (own(p) - 0.0050).max(0.001 - own(p)),
            super::shoes::buckle(q.x, q.y, Vec2::new(0.0120, 0.0135)),
            0.0012,
        )
    });
    let mut at = vec![
        front(&w, 0.080, top - 0.052, 0.0),
        front(&w, 0.080, top - 0.098, 0.0),
    ];
    at.push(front(&w, 0.018, top - 0.018, 0.0036));
    vec![f, buttons(&w, &at, 0.0080, METAL, true)]
}

/// Harem trousers: very full, the crotch at the middle of the thigh, gathered
/// into cuffs at the ankles and into a wide sash.
pub fn harem(b: &Body) -> Vec<Form> {
    let (hip, knee, ankle) = (b.hip(), b.knee(), b.ankle());
    let (top, low) = (hip + 0.105, 0.078);
    let cuff = 0.118;
    let legs = trousers(
        b,
        &Cut {
            top,
            deep: 0.120,
            ease: [0.036, 0.022],
            hips: [[0.232, 0.150], [0.214, 0.142]],
            leg: vec![
                [0.05, ankle.x, ankle.z - 0.004, 0.044, 0.053],
                [cuff - 0.006, ankle.x, ankle.z - 0.004, 0.048, 0.058],
                [cuff + 0.055, ankle.x + 0.014, ankle.z - 0.002, 0.108, 0.120],
                [knee.y * 0.70, knee.x + 0.020, knee.z - 0.020, 0.122, 0.138],
                [knee.y + 0.05, knee.x + 0.020, knee.z - 0.010, 0.126, 0.142],
                [b.crotch() - 0.16, knee.x + 0.012, 0.000, 0.124, 0.146],
            ],
            span: 0.10,
        },
    );
    let base: Field = {
        let legs = legs.clone();
        field(move |p| legs.at(p))
    };
    let base = banded(b, base, top, 0.0160, 0.20);
    let own = legs.clone();
    let w: Field = field(move |p| {
        let d = base(p);
        if d.abs() > 0.05 {
            return d;
        }
        let turn = own.turn(p);
        // Long folds from the sash to the cuffs, closest where it is gathered.
        let waist = ss(hip - 0.30, top - 0.03, p.y);
        let foot = ss(knee.y, cuff + 0.01, p.y);
        let round = p.x.atan2(p.z);
        let hang = 0.0070 * (round * 11.0 + 0.8 * (round * 3.0).sin()).cos() * waist;
        let gather = 0.0090 * (turn * 9.0 + 0.9 * (turn * 2.0 + p.y * 6.0).sin()).cos() * foot;
        let sag =
            0.0060 * (p.y * 40.0 + 1.4 * (turn * 2.0).sin()).sin() * bell((p.y - 0.24) / 0.07);
        d - (hang + gather * ss(cuff - 0.004, cuff + 0.012, p.y) + sag)
    });
    let mut f = Form::new(
        Vec3::new(-0.31, low - 0.02, -0.23),
        Vec3::new(0.31, top + 0.03, 0.26),
        0.0026,
    );
    shell(&mut f, &w, 0.0068, move |p| (p.y - top).max(low - p.y));
    f.paint(TRIM, move |p| p.y - cuff);
    let own = w.clone();
    f.add(TRIM, 0.0020, move |p| {
        let pleat = 0.0016 * ((p.y - top) * 230.0 + 1.6 * p.x.atan2(p.z).sin()).cos();
        belt(own(p) - pleat, p, p.y, [top - 0.082, top + 0.002], 0.0080)
    });
    // The sash is tied on the left hip, on the left alone.
    let knot = round(&w, 38.0, top - 0.045, 0.0120);
    let out = (knot * Vec3::new(1.0, 0.0, 1.0)).normalize();
    let across = Vec3::new(out.z, 0.0, -out.x);
    let own = w.clone();
    f.add(TRIM, 0.0030, move |p| {
        let q = p - knot;
        let v = Vec3::new(q.dot(across), q.y, q.dot(out));
        let heart = (v / Vec3::new(1.0, 1.1, 0.75)).length() - 0.0190;
        let end = |tilt: f32, long: f32, wide: f32| {
            let x = v.x - tilt * -v.y;
            let half = wide * (0.55 + 0.45 * ss(0.0, -0.12, v.y));
            edge(
                (own(p) - 0.0130).max(0.0055 - own(p)),
                (x.abs() - half).max(v.y).max(-long - v.y),
                0.0024,
            )
        };
        heart
            .min(end(0.16, 0.265, 0.026))
            .min(end(-0.10, 0.205, 0.022))
    })
    .near(knot - Vec3::Y * 0.11, 0.21);
    vec![f]
}

/// Plate for the thighs and the knees, on breeches of leather: a long plate
/// down the front with a keel, and a cop with a wing over the knee.
pub fn cuisses(b: &Body) -> Vec<Form> {
    let (hip, knee) = (b.hip(), b.knee());
    let (top, low) = (hip + 0.085, 0.120);
    let legs = trousers(
        b,
        &Cut {
            top,
            deep: 0.012,
            ease: [0.0110, 0.0085],
            hips: [[0.0, 0.0], [0.0, 0.0]],
            leg: vec![[0.05, 0.0, 0.0, 0.0, 0.0], [0.60, 0.0, 0.0, 0.0, 0.0]],
            span: 0.06,
        },
    );
    let base: Field = {
        let legs = legs.clone();
        field(move |p| legs.at(p))
    };
    let base = banded(b, base, top, 0.0085, 0.08);
    let mut f = Form::new(
        Vec3::new(-0.26, low - 0.02, -0.19),
        Vec3::new(0.26, top + 0.02, 0.24),
        0.0024,
    );
    // The hide beneath is the part of the lining's colour.
    let hide = base.clone();
    let shell_of = hide.clone();
    f.add(LINING, 0.0, move |p| {
        let d = shell_of(p);
        meet(d, -(d + 0.0056), 0.0030).max((p.y - top).max(low - p.y))
    });
    let thigh = [knee.y + 0.058, b.crotch() + 0.010];
    let turn = {
        let legs = legs.clone();
        // Nought in the middle of the front, a little to the outside.
        move |p: Vec3| {
            let a = legs.turn(p) - 1.18;
            (a + PI).rem_euclid(2.0 * PI) - PI
        }
    };
    let (own, round) = (base.clone(), turn.clone());
    let steel = field(move |p| {
        let a = round(p);
        let keel = 0.0090 * (1.0 - (a.abs() / 0.55).min(1.0)).powf(1.3);
        let steps = 0.0030
            * ss(0.0014, -0.0014, p.y - thigh[0] - 0.060)
            * ss(-0.055, -0.010, p.y - thigh[0] - 0.060);
        own(p) - 0.0085 - keel - steps
    });
    let (own, round) = (steel.clone(), turn.clone());
    let keep = move |p: Vec3| {
        let a = round(p);
        let high = thigh[1] - 0.16 * (0.16 - p.x.abs()).max(0.0);
        ((a.abs() - 1.42) * 0.085)
            .max(p.y - high)
            .max(thigh[0] - 0.028 - p.y)
    };
    let on = keep.clone();
    f.add(MAIN, 0.0, move |p| {
        let d = own(p);
        edge(d.max(-0.0066 - d), on(p), 0.0024)
    });
    let own = steel.clone();
    f.paint(TRIM, move |p| {
        (-keep(p) - 0.0085).max(own(p).abs() - 0.0045)
    });
    // The cop: a dome over the knee, a ridge across it, and its wing outside.
    let (own, round) = (base.clone(), turn.clone());
    let cop = field(move |p| {
        let a = round(p);
        let v = (p.y - knee.y - 0.004) / 0.070;
        let dome = 0.0260 * (1.0 - v * v).max(0.0) * bell(a / 1.05);
        let ridge = 0.0040 * bell(v / 0.10) * bell(a / 0.9);
        own(p) - 0.0110 - dome - ridge
    });
    let (own, round) = (cop.clone(), turn.clone());
    let over = move |p: Vec3| {
        let a = round(p);
        let v = (p.y - knee.y - 0.004).abs();
        (v - 0.062 + 0.012 * a.abs()).max((a.abs() - 1.45) * 0.080)
    };
    let on = over.clone();
    f.add(MAIN, 0.0, move |p| {
        let d = own(p);
        edge(d.max(-0.0070 - d), on(p), 0.0024)
    });
    let own = cop.clone();
    f.paint(TRIM, move |p| {
        (-over(p) - 0.0080).max(own(p).abs() - 0.0045)
    });
    let wing = {
        let out = Vec3::new(1.0, 0.0, 0.10).normalize();
        fall(
            &base,
            Vec3::new(knee.x, knee.y, knee.z - 0.006) + out * 0.2,
            -out,
            0.0230,
        )
    };
    f.add(MAIN, 0.0020, move |p| {
        let q = p - wing;
        let fan = Vec2::new(q.z / 0.040, q.y / 0.046);
        let rays = 0.0020 * (q.z.atan2(q.y + 0.07) * 26.0).cos();
        let bow = q.x + 6.0 * q.z * q.z;
        edge(
            bow.abs() - 0.0032 - rays,
            (fan.length() - 1.0) * 0.040,
            0.0022,
        )
    })
    .both()
    .near(wing, 0.06);
    // Straps behind the thigh.
    let (own, round) = (base.clone(), turn);
    f.add(3, 0.0010, move |p| {
        let strap = (p.y - thigh[0] - 0.040)
            .abs()
            .min((p.y - thigh[1] + 0.090).abs());
        edge(
            (own(p) - 0.0050).max(-0.003 - own(p)),
            (strap - 0.0085)
                .max((1.30 - round(p).abs()) * 0.08)
                .max(0.012 - p.x.abs()),
            0.0018,
        )
    });
    let own = base.clone();
    f.add(3, 0.0015, move |p| {
        belt(own(p), p, p.y, [top - 0.036, top], 0.0046)
    });
    vec![f]
}
