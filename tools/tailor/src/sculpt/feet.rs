//! More for the feet: loafers, a pair with a heel, riding boots of the far west
//! and the legs of a suit of armour. Heels and cowboy boots are sculpted on a
//! foot that already stands in them.

use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, bell, keyed, ss};
use super::form::{Field, Form, Grid, edge, field, join, meet};
use super::shoes::{DARK, Foot, HIDE, Keys, Last, METAL, Plan, SOLE, buckle, room, shaft, sole};

/// The skin of either foot.
pub(super) fn bare(b: &Body) -> Field {
    let grid: Arc<Grid> = b.skin.clone();
    field(move |p| grid.at(Vec3::new(p.x.abs(), p.y, p.z)))
}

/// Keys close enough together that the line through them runs without a wave:
/// between two far apart it would lie level at each.
pub(super) fn even(keys: &[(f32, f32)]) -> Keys {
    const STEP: f32 = 0.004;
    let straight = |x: f32| {
        let k = keys
            .partition_point(|key| key.0 < x)
            .clamp(1, keys.len() - 1);
        let ((a, from), (b, to)) = (keys[k - 1], keys[k]);
        from + (to - from) * ((x - a) / (b - a)).clamp(0.0, 1.0)
    };
    let (first, last) = (keys[0].0, keys[keys.len() - 1].0);
    (0..=((last - first) / STEP) as usize)
        .map(|k| {
            let x = first + k as f32 * STEP;
            let sum: f32 = (-3..=3).map(|by| straight(x + by as f32 * 0.005)).sum();
            (x, sum / 7.0)
        })
        .collect()
}

/// A low shoe's upper, less the opening the foot goes in by: `rim` is how high
/// it reaches at the sides and behind, `throat` how far forward the opening
/// runs in the middle, and `round` how fast its corners do.
pub(super) fn low_cut(
    f: &mut Form,
    foot: Foot,
    upper: &Field,
    rim: Keys,
    [throat, middle, round]: [f32; 3],
    thick: f32,
) -> Field {
    let open: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let end = throat - round * (u - middle).powi(2);
        join(y - keyed(&rim, s), end - s, 0.010)
    });
    let (own, edge_of) = (upper.clone(), open.clone());
    f.add(HIDE, 0.0, move |p| edge(own(p), edge_of(p), 0.0022));
    let (own, edge_of) = (upper.clone(), open.clone());
    f.cut(0.0015, move |p| (own(p) + thick).max(-0.030 - edge_of(p)));
    let (own, edge_of) = (upper.clone(), open.clone());
    f.paint(DARK, move |p| {
        (own(p) + thick * 0.55).max(-0.045 - edge_of(p))
    });
    // A binding along the edge.
    let (own, edge_of) = (upper.clone(), open.clone());
    f.add(HIDE, 0.0008, move |p| {
        let off = edge_of(p);
        edge(
            (own(p) - 0.0012).max(-thick - own(p)),
            (off - 0.0008).max(-0.0050 - off),
            0.0014,
        )
    });
    open
}

/// Loafers: a low shoe without laces, a raised seam round the toe and a band
/// with a slot in it across the instep.
pub fn loafers(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0205;
    let foot = Foot::new(b);
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.056, 0.003], [-0.046, 0.024], [-0.018, 0.036], [0.020, 0.0420], [0.060, 0.0540], [0.100, 0.0670], [0.135, 0.0665], [0.168, 0.0560],
        [0.196, 0.0350], [0.214, 0.0140], [0.220, -0.0050], [0.212, -0.0220], [0.190, -0.0330], [0.158, -0.0380], [0.120, -0.0360], [0.085, -0.0325],
        [0.050, -0.0320], [0.010, -0.0325], [-0.022, -0.0290], [-0.045, -0.0160],
    ]);
    let seat = even(&[
        (-0.056, 0.001),
        (0.0, -0.001),
        (0.035, -0.006),
        (0.070, -0.0105),
        (0.145, -0.0120),
        (0.215, -0.006),
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.056, 0.080), (0.010, 0.104), (0.038, 0.104), (0.060, 0.0870), (0.082, 0.0710), (0.108, 0.0590), (0.140, 0.0480), (0.172, 0.0400), (0.220, 0.0290)]),
        square: vec![(0.0, 3.0), (0.06, 2.6), (0.12, 2.8), (0.20, 2.8)],
        wide: 0.038,
        lean: 0.09,
    };
    let skin = bare(b);
    let (low, around) = (seat.clone(), plan.clone());
    // How far in from the outline the raised seam runs, over the toes only.
    let apron = move |s: f32, u: f32| (around.at(s, u) + 0.0190).max(0.060 - s);
    let ring = apron.clone();
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let d = join(last.at(s, u, y), skin(p) - 0.0042, 0.012).max(keyed(&low, s) - 0.002 - y);
        let on = ss(0.020, 0.030, y);
        let off = ring(s, u);
        // The side is drawn up over the middle and sewn to it in a ridge.
        d - on * (0.0030 * bell((off - 0.0020) / 0.0034) + 0.0008 * ss(0.0, 0.004, off))
            + on * 0.0016 * bell((off + 0.0040) / 0.0024)
    });
    let mut f = room(LIFT, 0.13, 0.0017);
    let rim = even(&[
        (-0.058, 0.070),
        (-0.025, 0.058),
        (0.020, 0.047),
        (0.050, 0.049),
        (0.080, 0.058),
    ]);
    low_cut(&mut f, foot, &upper, rim, [0.079, 0.006, 6.0], 0.0040);
    // The tongue, over the instep.
    let (own, inner) = (upper.clone(), bare(b));
    f.add(HIDE, 0.0010, move |p| {
        let (s, u, _) = foot.to(p);
        let v = u - 0.006;
        let shape = (0.067 + 7.0 * v * v - s)
            .max(s - 0.108)
            .max(v.abs() - 0.030);
        edge(
            (inner(p) - 0.0062)
                .max(-0.004 - inner(p))
                .max(-own(p) - 0.02),
            shape,
            0.0018,
        )
    });
    // The band, and its slot.
    let own = upper.clone();
    f.add(HIDE, 0.0006, move |p| {
        let (s, u, y) = foot.to(p);
        let v = u - 0.012;
        let across = (s - 0.102 + 3.2 * v * v).abs() - 0.0125 - 0.10 * v.abs();
        edge(
            (own(p) - 0.0034).max(-0.003 - own(p)),
            across.max(0.008 - y),
            0.0016,
        )
    });
    let own = upper.clone();
    f.cut(0.0006, move |p| {
        let (s, u, y) = foot.to(p);
        let v = u - 0.012;
        ((s - 0.103 + 3.2 * v * v).abs() - 0.0022 - 0.0035 * bell(v / 0.008))
            .max(v.abs() - 0.0165)
            .max(0.0002 - own(p))
            .max(0.03 - y)
    });
    f.paint(DARK, move |p| {
        let (s, u, y) = foot.to(p);
        let v = u - 0.012;
        ((s - 0.103 + 3.2 * v * v).abs() - 0.0026 - 0.0035 * bell(v / 0.008))
            .max(v.abs() - 0.0170)
            .max(upper(p) - 0.0016)
            .max(0.03 - y)
    });
    sole(&mut f, foot, &plan, seat, LIFT, 0.0085, true);
    vec![f]
}

/// Shoes with a moderate heel: cut low, a slender toe, a small block of a heel.
pub fn heels(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0075;
    let foot = Foot::new(b);
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.053, 0.003], [-0.043, 0.0210], [-0.015, 0.0320], [0.020, 0.0410], [0.058, 0.0510], [0.092, 0.0570], [0.122, 0.0520], [0.150, 0.0370],
        [0.174, 0.0190], [0.190, 0.0070], [0.1955, -0.0010], [0.190, -0.0080], [0.170, -0.0160], [0.142, -0.0220], [0.110, -0.0245], [0.078, -0.0245],
        [0.045, -0.0240], [0.008, -0.0260], [-0.020, -0.0225], [-0.043, -0.0130],
    ]);
    let seat = even(&[
        (-0.053, 0.0490),
        (-0.020, 0.0425),
        (0.005, 0.0360),
        (0.025, 0.0285),
        (0.045, 0.0205),
        (0.065, 0.0115),
        (0.085, 0.0045),
        (0.105, 0.0005),
        (0.150, -0.0005),
        (0.195, 0.0030),
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.053, 0.112), (-0.010, 0.128), (0.030, 0.120), (0.050, 0.0980), (0.075, 0.0680), (0.100, 0.0480), (0.125, 0.0350), (0.150, 0.0275), (0.195, 0.0170)]),
        square: vec![(0.0, 2.8), (0.06, 2.4), (0.12, 2.5), (0.19, 2.4)],
        wide: 0.034,
        lean: 0.05,
    };
    let skin = bare(b);
    let low = seat.clone();
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        join(last.at(s, u, y), skin(p) - 0.0034, 0.010).max(keyed(&low, s) - 0.002 - y)
    });
    let mut f = room(LIFT, 0.14, 0.0015);
    let rim = even(&[
        (-0.054, 0.1080),
        (-0.030, 0.0960),
        (0.000, 0.0740),
        (0.030, 0.0560),
        (0.060, 0.0400),
        (0.090, 0.0330),
    ]);
    low_cut(&mut f, foot, &upper, rim, [0.112, 0.008, 9.0], 0.0032);
    // A thin sole that follows the arch.
    let (own, line) = (plan.clone(), seat.clone());
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let high = keyed(&line, s) + 0.0010;
        let low = (high - 0.0075).max(-LIFT + 0.0060 * ss(0.140, 0.195, s).powi(2));
        edge(own.at(s, u) - 0.0018, (y - high).max(low - y), 0.0016)
    });
    // The heel: broad under the foot, slender at the floor.
    f.add(SOLE, 0.004, move |p| {
        let (s, u, y) = foot.to(p);
        let high = keyed(&seat, s) - 0.0020;
        let t = ss(0.040, -LIFT, y);
        let half = Vec2::new(0.0250 - 0.0100 * t, 0.0245 - 0.0085 * t);
        let q = Vec2::new(s + 0.0245 - 0.0010 * t, u - 0.0035).abs() / half;
        let round = (q.x.powf(3.0) + q.y.powf(3.0)).powf(1.0 / 3.0);
        edge(
            (round - 1.0) * half.min_element(),
            (y - high).max(-LIFT - y),
            0.0014,
        )
    });
    // It stands on a cap of metal.
    f.paint(METAL, move |p| {
        (p.y + LIFT - 0.0035).max(foot.to(p).0 - 0.02)
    });
    vec![f]
}

/// Cowboy boots: a pointed toe, a heel that slants in under the foot, and a
/// wide shaft whose top dips before and behind, stitched all over.
pub fn cowboy(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0210;
    const THREAD: usize = 3;
    let foot = Foot::new(b);
    let top = b.knee().y - 0.110;
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.062, 0.003], [-0.050, 0.0260], [-0.020, 0.0400], [0.020, 0.0440], [0.060, 0.0550], [0.100, 0.0655], [0.135, 0.0640], [0.168, 0.0510],
        [0.202, 0.0310], [0.232, 0.0145], [0.249, 0.0020], [0.243, -0.0100], [0.216, -0.0205], [0.180, -0.0300], [0.140, -0.0345], [0.095, -0.0350],
        [0.050, -0.0335], [0.010, -0.0350], [-0.025, -0.0310], [-0.050, -0.0170],
    ]);
    let seat = even(&[
        (-0.060, 0.0240),
        (-0.020, 0.0190),
        (0.020, 0.0150),
        (0.045, 0.0075),
        (0.070, -0.0035),
        (0.100, -0.0100),
        (0.150, -0.0115),
        (0.249, -0.0010),
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.058, 0.115), (0.010, 0.132), (0.038, 0.128), (0.060, 0.1060), (0.082, 0.0860), (0.108, 0.0690), (0.140, 0.0540), (0.172, 0.0440), (0.210, 0.0340), (0.249, 0.0240)]),
        square: vec![(0.0, 3.2), (0.06, 2.6), (0.12, 2.6), (0.20, 2.5)],
        wide: 0.038,
        lean: 0.09,
    };
    let tube = shaft(b, top, |y| {
        0.0110 + 0.0100 * ss(0.20, 0.42, y) + 0.005 * bell((y - 0.13) / 0.05)
    });
    // Two deep scallops, before and behind.
    let line = move |p: Vec3| {
        let (_, u, y) = foot.to(p);
        y - top + 0.056 * (1.0 - ((u - 0.002).abs() / 0.052).min(1.0)).powf(1.25)
    };
    let (skin, low) = (bare(b), seat.clone());
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let d = join(last.at(s, u, y), meet(tube(p), 0.060 - y, 0.02), 0.032);
        let d = join(d, skin(p) - 0.0050, 0.014).max(keyed(&low, s) - 0.002 - y);
        // Creases round the ankle.
        let slump = |at: f32, tilt: f32, high: f32| high * bell((y - at - tilt * s) / 0.0100);
        d - slump(0.158, 0.35, 0.0026) + slump(0.180, 0.30, 0.0024) - slump(0.203, -0.25, 0.0022)
    });
    let mut f = room(LIFT, top + 0.04, 0.0019);
    let own = upper.clone();
    f.add(HIDE, 0.0, move |p| edge(own(p), line(p), 0.0028));
    let own = upper.clone();
    f.cut(0.002, move |p| (own(p) + 0.0050).max(-0.060 - line(p)));
    let own = upper.clone();
    f.paint(DARK, move |p| (own(p) + 0.0025).max(-0.090 - line(p)));
    // Foot and shaft are cut from two hides.
    let own = upper.clone();
    f.add(DARK, 0.0006, move |p| {
        let (s, u, y) = foot.to(p);
        // Over the instep it rises to a point, and round the heel to another.
        let high = 0.118 - 0.030 * bell((s - 0.012) / 0.030) + 0.020 * bell(u / 0.016);
        edge(
            (own(p) - 0.0016).max(-0.003 - own(p)),
            (y - high).max(-0.004 - y),
            0.0014,
        )
    });
    // The stitching: three flames, one in the other, all round the shaft.
    let thread = move |p: Vec3| -> f32 {
        let (s, u, y) = foot.to(p);
        let q = u.abs().atan2((s - 0.004).abs() + 1e-4);
        // Twice up and down from the front to the side.
        let wave = (q * 4.0).cos();
        let flame = |mid: f32, high: f32| {
            let slope = high * 4.0 * (q * 4.0).sin().abs() / 0.058;
            (y - mid - high * wave).abs() / 1.0f32.hypot(slope)
        };
        flame(top - 0.110, 0.034)
            .min(flame(top - 0.128, 0.030))
            .min(flame(top - 0.146, 0.026))
    };
    let own = upper.clone();
    f.add(THREAD, 0.0006, move |p| {
        edge(
            (own(p) - 0.0012).max(-0.002 - own(p)),
            thread(p) - 0.0024,
            0.0010,
        )
    });
    // And one round the toe.
    let own = upper.clone();
    f.add(THREAD, 0.0006, move |p| {
        let (s, u, y) = foot.to(p);
        let v = (u - 0.014).abs();
        let bug = (s - 0.150 - 0.016 * (v / 0.0085).cos() * ss(0.030, 0.020, v)).abs() - 0.0019;
        edge(
            (own(p) - 0.0012).max(-0.002 - own(p)),
            bug.max(0.018 - y),
            0.0010,
        )
    });
    // Piping round the top, and a loop on either side to pull it on by.
    let own = upper.clone();
    f.add(THREAD, 0.0006, move |p| {
        edge(
            (own(p) - 0.0020).max(-0.0055 - own(p)),
            (line(p) - 0.0015).max(-0.0050 - line(p)),
            0.0020,
        )
    });
    let own = upper.clone();
    f.add(DARK, 0.0006, move |p| {
        let (s, _, _) = foot.to(p);
        let off = line(p);
        edge(
            (own(p) - 0.0038).max(-0.0085 - own(p)),
            ((s - 0.004).abs() - 0.0125)
                .max(off - 0.0120)
                .max(-0.055 - off),
            0.0022,
        )
    });
    // The sole, thin at the waist, and the heel.
    let (own, along) = (plan.clone(), seat.clone());
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let high = keyed(&along, s) + 0.0015;
        let low = (high - 0.0095).max(-LIFT + 0.012 * ss(0.150, 0.249, s).powi(2));
        edge(own.at(s, u) - 0.0034, (y - high).max(low - y), 0.0020)
    });
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let high = keyed(&seat, s) - 0.004;
        let t = (high - y).max(0.0);
        // Behind it comes forward as it goes down.
        let behind = (-0.058 + 0.42 * t - s) * 0.92;
        edge(
            (plan.at(s, u) - 0.0028 + 0.07 * t).max(behind),
            (y - high).max(-LIFT - y).max(s - 0.006 + 0.05 * t),
            0.0018,
        )
    });
    vec![f]
}

/// Greaves: a boot of leather under steel, a plate with a keel up the shin
/// that rises before the knee, another round the calf, and lames over the foot.
pub fn greaves(b: &Body) -> Vec<Form> {
    const TRIM: usize = 3;
    const LIFT: f32 = 0.024;
    let foot = Foot::new(b);
    let top = b.knee().y - 0.058;
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.064, 0.003], [-0.052, 0.0280], [-0.020, 0.0420], [0.020, 0.0460], [0.060, 0.0560], [0.100, 0.0660], [0.135, 0.0655], [0.170, 0.0530],
        [0.202, 0.0310], [0.226, 0.0110], [0.234, -0.0040], [0.224, -0.0190], [0.198, -0.0340], [0.162, -0.0420], [0.125, -0.0430], [0.088, -0.0400],
        [0.050, -0.0370], [0.010, -0.0370], [-0.025, -0.0330], [-0.052, -0.0180],
    ]);
    let seat = even(&[
        (-0.060, 0.001),
        (0.0, -0.001),
        (0.035, -0.008),
        (0.070, -0.0135),
        (0.145, -0.0145),
        (0.232, -0.006),
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.058, 0.095), (0.010, 0.112), (0.038, 0.112), (0.060, 0.0960), (0.082, 0.0800), (0.108, 0.0670), (0.140, 0.0560), (0.172, 0.0470), (0.232, 0.0330)]),
        square: vec![(0.0, 3.0), (0.06, 2.5), (0.12, 2.4), (0.20, 2.3)],
        wide: 0.038,
        lean: 0.09,
    };
    let tube = shaft(b, top + 0.05, |y| 0.0105 + 0.0020 * ss(0.14, 0.30, y));
    let (skin, low) = (bare(b), seat.clone());
    let base: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let d = join(last.at(s, u, y), meet(tube(p), 0.050 - y, 0.02), 0.030);
        join(d, skin(p) - 0.0055, 0.014).max(keyed(&low, s) - 0.002 - y)
    });
    let mid = 0.004f32;
    // Its top runs level behind and rises to a point before the knee.
    let line = move |p: Vec3| {
        let (s, u, y) = foot.to(p);
        let fore = ss(0.0, 0.040, s);
        y - top - fore * 0.052 * bell((u - mid) / 0.034) + 0.012 * (1.0 - fore)
    };
    let ankle = 0.128f32;
    // The leather, seen at the ankle and inside the top.
    let mut f = room(LIFT, top + 0.07, 0.0019);
    let own = base.clone();
    f.add(DARK, 0.0, move |p| {
        edge(own(p) + 0.0005, line(p) + 0.030, 0.0030)
    });
    // The plates of the leg: a keel in front, and a step at the sides where
    // the front one lies over the other.
    let front = move |p: Vec3| {
        let (s, u, _) = foot.to(p);
        0.006 + 0.12 * (u - mid).abs() - s
    };
    let own = base.clone();
    let leg: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let ahead = ss(0.010, 0.040, s);
        let keel = 0.0130 * (1.0 - ((u - mid).abs() / 0.040).min(1.0)).powf(1.4) * ahead;
        let over = 0.0030 * ss(0.0015, -0.0015, front(p));
        // It opens a little over the foot and at its top.
        let flare =
            0.0100 * ss(ankle + 0.035, ankle - 0.012, y) + 0.0085 * ss(-0.045, 0.004, line(p));
        own(p) - 0.0050 - keel - over - flare
    });
    let foot_edge = move |p: Vec3| {
        let (s, u, y) = foot.to(p);
        // Over the instep the front plate comes down in an arch.
        ankle - 0.030 * ss(0.0, -0.050, s) + 0.10 * (u - mid).abs() * ss(0.0, 0.04, s) - y
    };
    let own = leg.clone();
    f.add(HIDE, 0.0, move |p| {
        let d = own(p);
        edge(d, line(p).max(foot_edge(p)), 0.0022)
    });
    // Rolled borders of another metal, and a line down beside the keel.
    let own = leg.clone();
    f.add(TRIM, 0.0008, move |p| {
        let rim = line(p) + 0.0040;
        let hem = foot_edge(p) + 0.0040;
        let d = own(p) + 0.0005;
        let ring = |off: f32| off.hypot(d) - 0.0050;
        ring(rim).min(ring(hem)).max(line(p) - 0.003)
    });
    let own = leg.clone();
    f.groove(0.0016, 0.0022, move |p| {
        let (s, u, _) = foot.to(p);
        ((u - mid).abs() - 0.026 - 0.05 * (top - p.y))
            .abs()
            .max(0.015 - s)
            .max(own(p).abs() - 0.003)
            .max(line(p) + 0.016)
            .max(foot_edge(p) + 0.016)
    });
    // Straps round the calf, buckled outside.
    for at in [top - 0.070, ankle + 0.075] {
        let own = leg.clone();
        f.add(DARK, 0.0, move |p| {
            edge(
                (own(p) - 0.0030).max(-0.003 - own(p)),
                ((p.y - at).abs() - 0.0085).max(-front(p) - 0.022),
                0.0016,
            )
        });
        let own = leg.clone();
        f.add(TRIM, 0.0, move |p| {
            let (s, u, _) = foot.to(p);
            edge(
                (own(p) - 0.0078).max(0.0010 - own(p)),
                buckle(s + 0.004, p.y - at, Vec2::new(0.0115, 0.0130)).max(-u),
                0.0012,
            )
        });
    }
    // The foot: five lames, each over the next toward the toes.
    let own = base.clone();
    let lames: Field = field(move |p| {
        let (s, u, _) = foot.to(p);
        let along = (s - 0.046 + 1.6 * (u - 0.010).powi(2)) / 0.0300;
        let step = along.clamp(0.0, 4.98);
        let own_step = step.fract();
        let ridge = 0.0045 * (1.0 - ((u - 0.008).abs() / 0.030).min(1.0));
        own(p)
            - 0.0030
            - ridge
            - 0.0034 * own_step * ss(1.0, 0.90, own_step)
            - 0.0010 * bell((own_step - 0.82) / 0.07)
    });
    let sides = seat.clone();
    f.add(HIDE, 0.0, move |p| {
        let (s, _, y) = foot.to(p);
        let d = lames(p);
        let heel = y - 0.082 + 0.25 * (s + 0.05).max(0.0);
        let shape = heel.min(0.040 - s).max(0.004 + keyed(&sides, s) - y);
        edge(d, shape.max(y - 0.125), 0.0022)
    });
    // Hollow at the top, where the leg goes in.
    let own = leg.clone();
    f.cut(0.002, move |p| (own(p) + 0.0046).max(-0.060 - line(p)));
    f.paint(DARK, move |p| {
        (leg(p) + 0.0030).max(-0.080 - line(p)).max(line(p))
    });
    sole(&mut f, foot, &plan, seat, LIFT, 0.0095, true);
    vec![f]
}
