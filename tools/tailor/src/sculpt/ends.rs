//! More for the feet, the hands and the neck, the second time: rain boots,
//! clogs, high canvas shoes, ballet flats, geta, gloves without fingers and
//! gloves to the elbow, a ruff, a bandana and a garland of flowers.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::body::{Body, bell, keyed, ss};
use super::cloth::{LINING, MAIN, back, cord, curve, fall, front, laid};
use super::feet::{bare, even, low_cut};
use super::form::{Field, Form, edge, field, join, meet};
use super::shoes::{DARK, Foot, HIDE, Keys, Last, METAL, Plan, SOLE, room, shaft, sole};
use super::small::{Hand, chest, opened};

const TRIM: usize = 2;

/// Rain boots: rubber in one piece, round at the toe, wide at the top, with a
/// raised rim, a line round the foot and a thick ribbed sole.
pub fn rain_boots(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0250;
    let foot = Foot::new(b);
    let top = b.knee().y - 0.115;
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.064, 0.003], [-0.052, 0.028], [-0.020, 0.0420], [0.020, 0.0460], [0.060, 0.0570], [0.100, 0.0690], [0.135, 0.0700], [0.170, 0.0610],
        [0.200, 0.0410], [0.221, 0.0140], [0.227, -0.0090], [0.219, -0.0290], [0.196, -0.0430], [0.162, -0.0490], [0.125, -0.0470], [0.088, -0.0420],
        [0.050, -0.0385], [0.010, -0.0375], [-0.025, -0.0330], [-0.052, -0.0180],
    ]);
    let seat: Keys = vec![
        (-0.060, 0.001),
        (0.0, -0.001),
        (0.035, -0.006),
        (0.070, -0.0110),
        (0.145, -0.0120),
        (0.215, -0.008),
    ];
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: vec![(-0.056, 0.100), (0.010, 0.120), (0.038, 0.120), (0.060, 0.1040), (0.082, 0.0890), (0.108, 0.0770), (0.140, 0.0680), (0.172, 0.0600), (0.227, 0.0440)],
        square: vec![(0.0, 3.2), (0.06, 2.6), (0.12, 2.7), (0.20, 2.7)],
        wide: 0.040,
        lean: 0.07,
    };
    let tube = shaft(b, top, |y| {
        0.0135 + 0.0110 * ss(0.16, 0.36, y) + 0.006 * bell((y - 0.11) / 0.05)
    });
    let skin = bare(b);
    let low = seat.clone();
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let d = join(last.at(s, u, y), meet(tube(p), 0.050 - y, 0.02), 0.040);
        let d = join(d, skin(p) - 0.0060, 0.016).max(keyed(&low, s) - 0.002 - y);
        // Rubber bends in two soft rolls over the ankle.
        let roll = |at: f32, high: f32| high * bell((y - at - 0.30 * s) / 0.0120);
        d - roll(0.142, 0.0024) + roll(0.164, 0.0022)
    });
    let mut f = room(LIFT, top + 0.02, 0.0018);
    let own = upper.clone();
    f.add(HIDE, 0.0, move |p| edge(own(p), p.y - top, 0.0030));
    let own = upper.clone();
    f.cut(0.002, move |p| (own(p) + 0.0050).max(top - 0.060 - p.y));
    let own = upper.clone();
    f.paint(DARK, move |p| (own(p) + 0.0025).max(top - 0.090 - p.y));
    let own = upper.clone();
    f.add(METAL, 0.0010, move |p| {
        edge(
            (own(p) - 0.0032).max(-0.004 - own(p)),
            (p.y - top - 0.0010).max(top - 0.0190 - p.y),
            0.0024,
        )
    });
    // A tab to pull them on by, and the line above the sole.
    let own = upper.clone();
    f.add(METAL, 0.0010, move |p| {
        let (_, u, y) = foot.to(p);
        edge(
            (own(p) - 0.0044).max(-0.003 - own(p)),
            (u.abs() - 0.0105)
                .max((y - top + 0.040).abs() - 0.0280)
                .max(p.z - 0.02),
            0.0020,
        )
    });
    let own = upper;
    f.add(SOLE, 0.0010, move |p| {
        edge(
            (own(p) - 0.0034).max(-0.004 - own(p)),
            (p.y - 0.0135).max(-0.012 - p.y),
            0.0022,
        )
    });
    sole(&mut f, foot, &plan, seat, LIFT, 0.0130, true);
    vec![f]
}

/// Clogs of one piece of wood: a pointed toe that turns up, a high instep,
/// open behind the ankle, painted with a flower on the instep.
pub fn clogs(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0260;
    let foot = Foot::new(b);
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.066, 0.003], [-0.055, 0.0290], [-0.022, 0.0430], [0.020, 0.0480], [0.060, 0.0590], [0.100, 0.0710], [0.135, 0.0700], [0.170, 0.0560],
        [0.204, 0.0340], [0.232, 0.0150], [0.250, 0.0030], [0.244, -0.0100], [0.218, -0.0250], [0.184, -0.0370], [0.145, -0.0440], [0.100, -0.0420],
        [0.055, -0.0385], [0.010, -0.0390], [-0.028, -0.0340], [-0.054, -0.0190],
    ]);
    // The toe turns up.
    let seat = even(&[
        (-0.066, -0.004),
        (0.060, -0.010),
        (0.150, -0.012),
        (0.200, -0.002),
        (0.232, 0.018),
        (0.250, 0.034),
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.066, 0.076), (0.010, 0.098), (0.050, 0.099), (0.082, 0.0930), (0.108, 0.0830), (0.140, 0.0700), (0.172, 0.0600), (0.205, 0.0570), (0.232, 0.0610), (0.250, 0.0590)]),
        square: vec![(0.0, 3.4), (0.06, 2.8), (0.12, 2.6), (0.24, 2.2)],
        wide: 0.040,
        lean: 0.05,
    };
    let skin = bare(b);
    let low = seat.clone();
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        join(last.at(s, u, y), skin(p) - 0.0060, 0.014).max(keyed(&low, s) - 0.002 - y)
    });
    let mut f = room(LIFT, 0.13, 0.0017);
    let rim = even(&[
        (-0.066, 0.050),
        (0.0, 0.050),
        (0.040, 0.060),
        (0.080, 0.085),
    ]);
    let open = low_cut(&mut f, foot, &upper, rim, [0.070, 0.004, 9.0], 0.0070);
    // The band painted round the opening, and the flower.
    let (own, edge_of) = (upper.clone(), open);
    f.paint(METAL, move |p| {
        let off = -edge_of(p);
        ((off - 0.0155).abs() - 0.0032).max(own(p).abs() - 0.004)
    });
    f.paint(METAL, move |p| {
        let (s, u, y) = foot.to(p);
        let q = Vec2::new(s - 0.142, u - 0.010);
        let (far, turn) = (q.length(), q.y.atan2(q.x));
        let petals = 0.0195 * (0.62 + 0.38 * (turn * 2.5).cos().abs().sqrt());
        (far - petals).max(0.0045 - far).max(0.035 - y)
    });
    // The block they stand on: a heel, a waist, and the ball of the foot.
    let own = plan.clone();
    f.add(HIDE, 0.0030, move |p| {
        let (s, u, y) = foot.to(p);
        let high = keyed(&seat, s) + 0.002;
        let arch = -LIFT + 0.0120 * bell((s - 0.050) / 0.024) + 0.030 * ss(0.160, 0.235, s);
        edge(own.at(s, u) + 0.0010, (y - high).max(arch - y), 0.0030)
    });
    f.paint(SOLE, move |p| p.y + LIFT - 0.0050);
    vec![f]
}

/// High canvas shoes: laced to above the ankle, a cap of rubber on the toe, a
/// broad pale sole with a line round it and a round patch inside the ankle.
pub fn high_tops(b: &Body) -> Vec<Form> {
    const RUBBER: usize = 3;
    const CLOTH: usize = 4;
    const LIFT: f32 = 0.0225;
    let foot = Foot::new(b);
    let top = 0.158;
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.060, 0.003], [-0.049, 0.0255], [-0.020, 0.0385], [0.020, 0.0430], [0.060, 0.0545], [0.100, 0.0665], [0.135, 0.0665], [0.168, 0.0560],
        [0.196, 0.0350], [0.215, 0.0120], [0.221, -0.0090], [0.213, -0.0270], [0.191, -0.0390], [0.158, -0.0440], [0.122, -0.0425], [0.086, -0.0385],
        [0.050, -0.0355], [0.010, -0.0350], [-0.024, -0.0305], [-0.048, -0.0170],
    ]);
    let seat: Keys = vec![
        (-0.060, 0.0),
        (0.060, -0.004),
        (0.145, -0.006),
        (0.221, -0.002),
    ];
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.056, 0.090), (0.010, 0.112), (0.038, 0.112), (0.060, 0.0960), (0.082, 0.0800), (0.108, 0.0670), (0.140, 0.0560), (0.172, 0.0480), (0.221, 0.0360)]),
        square: vec![(0.0, 3.0), (0.06, 2.6), (0.12, 2.7), (0.20, 2.7)],
        wide: 0.038,
        lean: 0.08,
    };
    let tube = shaft(b, top, |_| 0.0090);
    let skin = bare(b);
    let low = seat.clone();
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let d = join(last.at(s, u, y), meet(tube(p), 0.045 - y, 0.02), 0.028);
        join(d, skin(p) - 0.0048, 0.012).max(keyed(&low, s) - 0.002 - y)
    });
    // The top edge is higher in front and behind than at the sides.
    let line = move |p: Vec3| {
        let (s, _, y) = foot.to(p);
        y - top + 0.10 * (0.045 - (s - 0.004).abs()).max(0.0)
    };
    // The slit the tongue shows in, from the toe up: below nought in it.
    let slit = move |p: Vec3| {
        let (s, u, y) = foot.to(p);
        let up = ss(0.118, 0.030, s) + ((y - 0.09) / 0.07).max(0.0);
        (u - 0.004).abs() - 0.0085 - 0.0050 * up - 0.4 * (s - 0.112).max(0.0)
            + if s < 0.0 { 0.1 } else { 0.0 }
    };
    let mut f = room(LIFT, top + 0.03, 0.0016);
    let own = upper.clone();
    f.add(HIDE, 0.0, move |p| {
        // The tongue lies a little lower than the two sides.
        edge(
            own(p) + 0.0026 * ss(0.0010, -0.0010, slit(p)),
            line(p),
            0.0022,
        )
    });
    let own = upper.clone();
    f.cut(0.0015, move |p| (own(p) + 0.0046).max(top - 0.045 - p.y));
    let own = upper.clone();
    f.paint(DARK, move |p| (own(p) + 0.0028).max(top - 0.060 - p.y));
    // Laces: bars across the slit, and a bow.
    let own = upper.clone();
    f.add(CLOTH, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let along = y - 0.55 * s;
        let mut best = 0.05f32;
        for k in 0..6 {
            let at = 0.004 + 0.0245 * k as f32;
            let tilt = 0.20 * (u - 0.004).abs();
            best = best.min((along - at + tilt).abs() * 0.88);
        }
        edge(
            (own(p) - 0.0034).max(-0.001 - own(p)),
            (best - 0.0030)
                .max((u - 0.004).abs() - 0.0225)
                .max(0.018 - s)
                .max(s - 0.115),
            0.0012,
        )
    });
    // The cap, the band round the foot and the patch.
    let own = upper.clone();
    f.add(RUBBER, 0.0006, move |p| {
        let (s, u, y) = foot.to(p);
        let cap = 0.158 - 6.0 * (u - 0.006).powi(2) - s;
        let band = y - 0.0165;
        edge(
            (own(p) - 0.0026).max(-0.003 - own(p)),
            cap.min(band).max(-0.010 - y),
            0.0016,
        )
    });
    let own = upper.clone();
    f.paint(SOLE, move |p| {
        ((p.y - 0.0100).abs() - 0.0018).max(own(p).abs() - 0.006)
    });
    let own = upper;
    f.add(RUBBER, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        edge(
            (own(p) - 0.0024).max(-0.002 - own(p)),
            Vec2::new(s + 0.002, y - 0.108)
                .length()
                .max(u * 0.5 + 0.004)
                - 0.0175,
            0.0012,
        )
    });
    let own = plan;
    f.add(RUBBER, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let low = -LIFT + 0.010 * ss(0.150, 0.225, s).powi(2);
        edge(own.at(s, u) - 0.0046, (y - 0.0010).max(low - y), 0.0022)
    });
    f.paint(SOLE, move |p| p.y + LIFT - 0.0040);
    vec![f]
}

/// Ballet flats: thin and cut low, a round toe, a cord round the edge with a
/// small bow.
pub fn flats(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0085;
    let foot = Foot::new(b);
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.053, 0.003], [-0.043, 0.0215], [-0.015, 0.0330], [0.020, 0.0380], [0.058, 0.0470], [0.092, 0.0550], [0.122, 0.0545], [0.149, 0.0455],
        [0.172, 0.0290], [0.186, 0.0100], [0.190, -0.0080], [0.184, -0.0230], [0.166, -0.0330], [0.140, -0.0375], [0.108, -0.0360], [0.076, -0.0315],
        [0.044, -0.0280], [0.008, -0.0275], [-0.020, -0.0235], [-0.043, -0.0135],
    ]);
    let seat = even(&[
        (-0.053, 0.001),
        (0.060, -0.002),
        (0.150, -0.003),
        (0.190, 0.0),
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: even(&[(-0.053, 0.070), (0.010, 0.100), (0.040, 0.098), (0.062, 0.0800), (0.085, 0.0620), (0.108, 0.0480), (0.132, 0.0380), (0.160, 0.0310), (0.190, 0.0240)]),
        square: vec![(0.0, 2.8), (0.06, 2.4), (0.12, 2.6), (0.19, 2.5)],
        wide: 0.034,
        lean: 0.06,
    };
    let skin = bare(b);
    let low = seat.clone();
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        join(last.at(s, u, y), skin(p) - 0.0032, 0.010).max(keyed(&low, s) - 0.002 - y)
    });
    let mut f = room(LIFT, 0.10, 0.0015);
    let rim = even(&[
        (-0.054, 0.0580),
        (-0.030, 0.0500),
        (0.000, 0.0360),
        (0.040, 0.0290),
        (0.090, 0.0290),
        (0.120, 0.0330),
    ]);
    let open = low_cut(&mut f, foot, &upper, rim, [0.128, 0.006, 11.0], 0.0030);
    let (own, edge_of) = (upper.clone(), open);
    f.add(METAL, 0.0004, move |p| {
        (own(p) - 0.0006).hypot(edge_of(p) + 0.0014) - 0.0022
    });
    let at = {
        let (s, u) = (0.131, 0.006);
        let from = foot.ankle + foot.fore * s + foot.out * u + Vec3::Y * 0.10;
        fall(&upper, from, Vec3::NEG_Y, 0.0024)
    };
    f.add(METAL, 0.0014, move |p| {
        let q = Vec3::new(p.x.abs(), p.y, p.z) - at;
        let (s, u) = (q.dot(foot.fore), q.dot(foot.out).abs());
        let wing = Vec3::new(s / 1.0, (u - 0.0115) / 1.25, (q.y - 0.0012) / 0.55).length() - 0.0072;
        let heart = Vec3::new(s, u, q.y).length() - 0.0042;
        heart.min(wing.max(s.abs() - 0.0015 - 0.52 * u))
    });
    let own = plan;
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let low = -LIFT + 0.006 * ss(0.140, 0.190, s).powi(2);
        edge(own.at(s, u) - 0.0006, (y - 0.0006).max(low - y), 0.0016)
    });
    vec![f]
}

/// Geta: a board of wood on two teeth, held by a thong between the toes.
pub fn geta(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.0520;
    let foot = Foot::new(b);
    // A long board with round corners.
    let board = move |s: f32, u: f32| {
        let q = Vec2::new((s - 0.068).abs() - 0.128, (u - 0.004).abs() - 0.0520);
        q.max(Vec2::splat(-0.022)).max(Vec2::ZERO).length().max(0.0) + edge(q.x, q.y, 0.022)
            - q.max(Vec2::splat(-0.022)).max(Vec2::ZERO).length().max(0.0)
    };
    let skin = {
        let grid = std::sync::Arc::new(b.skin.softer(3));
        field(move |p: Vec3| grid.at(Vec3::new(p.x.abs(), p.y, p.z)))
    };
    let mut f = room(LIFT, 0.10, 0.0017);
    f.add(HIDE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        edge(board(s, u), (y + 0.0010).max(-0.0185 - y), 0.0030)
    });
    for at in [0.020f32, 0.122] {
        f.add(HIDE, 0.0015, move |p| {
            let (s, u, y) = foot.to(p);
            let flare = 0.0050 * ss(-0.02, -LIFT, y);
            edge(
                ((s - at).abs() - 0.0105).max((u - 0.004).abs() - 0.0490 - flare),
                (y + 0.0150).max(-LIFT - y),
                0.0020,
            )
        });
    }
    f.paint(SOLE, move |p| p.y + LIFT - 0.0045);
    f.paint(DARK, move |p| {
        let (s, u, y) = foot.to(p);
        (board(s, u) + 0.0060).max(-0.004 - y)
    });
    // The thong: from between the toes back over both sides of the foot and
    // down to the board. It lies on the skin wherever its line passes over it.
    let line = |s: f32, u: f32, end: f32| {
        let (from, to) = (Vec2::new(0.134, -0.0140), Vec2::new(0.030, end));
        let (q, d) = (Vec2::new(s, u) - from, to - from);
        let t = (q.dot(d) / d.length_squared()).clamp(0.0, 1.0);
        // Its two sides bow outward a little.
        let bow = Vec2::new(0.0, end.signum() * 0.0100 * (t * PI).sin());
        ((q - d * t - bow).length(), t)
    };
    let own = skin.clone();
    f.add(METAL, 0.0010, move |p| {
        let (s, u, y) = foot.to(p);
        let ((a, ta), (b, tb)) = (line(s, u, 0.0480), line(s, u, -0.0400));
        let (off, t) = if a < b { (a, ta) } else { (b, tb) };
        let on = own(p);
        edge(
            (on - 0.0075).max(-0.003 - on),
            off - 0.0062 - 0.0030 * t,
            0.0024,
        )
        // Beside the ankle its line would run up the leg.
        .max((-0.004 - y).max(y - 0.078 + 0.044 * t))
    });
    f.add(METAL, 0.0020, move |p| {
        let (s, u, y) = foot.to(p);
        let post = Vec2::new(s - 0.136, u + 0.0140).length() - 0.0036;
        post.max(-0.004 - y).max(y - 0.022)
    });
    vec![f]
}

/// Gloves without fingers: cut off at the first joint, ribbed at the wrist, a
/// patch on the back of the hand.
pub fn fingerless(b: &Body) -> Vec<Form> {
    const EDGE: f32 = -0.058;
    let hand = Hand::of(b);
    let mut f = hand.room(0.065);
    let on = hand.clone();
    let wool: Field = field(move |p| {
        let q = on.to(p);
        let d = on.skin.at(p);
        if d > 0.03 {
            return d;
        }
        let cuff = ss(0.002, -0.006, q.x);
        let rib = 0.0010 * (on.round(p) * 20.0).cos();
        d - 0.0030 - cuff * (0.0010 + rib + 0.0026 * ss(-0.02, EDGE, q.x))
    });
    // How far past the end of its finger's cloth a place is.
    let ends = {
        let on = hand.clone();
        move |p: Vec3| -> f32 {
            let mut best = (f32::MAX, -1.0);
            for (k, chain) in on.fingers.iter().enumerate() {
                let (from, to) = if k < 4 { (0, 1) } else { (1, 2) };
                let way = (chain[to] - chain[from]).normalize();
                let along = (p - chain[from]).dot(way);
                let off = (p - chain[from] - way * along.clamp(-0.01, 0.09)).length();
                if off < best.0 {
                    best = (off, along - if k < 4 { 0.0230 } else { 0.0120 });
                }
            }
            if on.to(p).x < 0.035 { -0.02 } else { best.1 }
        }
    };
    let (own, on, end) = (wool.clone(), hand.clone(), ends.clone());
    f.add(MAIN, 0.0, move |p| {
        edge(own(p), (EDGE - on.to(p).x).max(end(p)), 0.0016)
    });
    // The edge of every finger and of the cuff in the second colour.
    let (end, on) = (ends.clone(), hand.clone());
    f.paint(LINING, move |p| {
        (-end(p) - 0.0055).min(on.to(p).x - EDGE - 0.0120)
    });
    let (own, on) = (wool.clone(), hand.clone());
    f.add(LINING, 0.0006, move |p| {
        let q = on.to(p);
        edge(
            (own(p) - 0.0014).max(-0.003 - own(p)),
            edge(
                (q.x - 0.046).abs() - 0.0190,
                (q.y - 0.002).abs() - 0.0215,
                0.007,
            )
            .max(0.002 - q.z),
            0.0014,
        )
    });
    // Open at both ends: the hand itself is what is taken out.
    let skin = hand.skin.clone();
    let inside: Field = field(move |p| (wool(p) + 0.0030).min(skin.at(p) - 0.0006));
    opened(&mut f, &hand, inside.clone(), EDGE, 0.040);
    f.cut(0.0008, move |p| inside(p).max(-0.0090 - ends(p)));
    vec![f]
}

/// Long gloves for the evening: satin to just below the elbow, close, with a
/// few creases at the wrist and three buttons inside it.
pub fn evening(b: &Body) -> Vec<Form> {
    let hand = Hand::of(b);
    let (arm, wrist) = (b.arm.clone(), b.arm.wrist);
    let top = b.arm.elbow + (wrist - b.arm.elbow) * 0.27;
    let deep = wrist - top;
    let mut f = hand.room(deep + 0.02);
    let (on, line) = (hand.clone(), arm.clone());
    let satin: Field = field(move |p| {
        let q = on.to(p);
        let near = on.skin.at(p);
        let d = if q.x < -0.03 {
            let at = line.find(p);
            let far = (at.off - at.reach) * 0.96;
            near + (far - near) * ss(-0.03, -0.06, q.x)
        } else {
            near
        };
        if d > 0.03 {
            return d;
        }
        let turn = on.round(p);
        // Creases where it is pushed together.
        let crease = |at: f32, tilt: f32| bell((q.x - at - tilt * turn.sin()) / 0.0070);
        let slack = 0.0018
            * (crease(-0.012, 0.006) + crease(-0.034, -0.008) + crease(-0.060, 0.007))
            - 0.0010 * (crease(-0.023, 0.004) + crease(-0.047, -0.005));
        d - 0.0020 - slack - 0.0016 * ss(-deep + 0.03, -deep, q.x)
    });
    let (own, line) = (satin.clone(), arm.clone());
    let rim = move |p: Vec3| top - line.find(p).down;
    let end = rim.clone();
    f.add(MAIN, 0.0, move |p| edge(own(p), end(p), 0.0016));
    let (own, end) = (satin.clone(), rim.clone());
    f.add(LINING, 0.0005, move |p| {
        edge(
            (own(p) - 0.0012).max(-0.004 - own(p)),
            (-end(p) - 0.0080).max(end(p) - 0.0008),
            0.0013,
        )
    });
    for k in 0..3 {
        let from = hand.at(-0.012 - 0.013 * k as f32, 0.0, -0.09);
        let at = fall(&satin, from, hand.out, 0.0012);
        f.add(METAL, 0.0, move |p| (p - at).length() - 0.0042)
            .near(at, 0.01);
    }
    let skin = hand.skin.clone();
    let own = satin;
    f.cut(0.0012, move |p| {
        (own(p) + 0.0022)
            .min(skin.at(p) - 0.0006)
            .max(-rim(p) - 0.030)
    });
    vec![f]
}

/// A ruff: starched linen in deep even folds, a wheel round the neck that
/// tilts down in front, on a narrow band.
pub fn ruff(b: &Body) -> Vec<Form> {
    const FOLDS: f32 = 17.0;
    let neck = b.neck();
    let throat = super::everyday::throat(b);
    // The wheel lies aslant: lower in front.
    let (s, c) = 0.30f32.sin_cos();
    let at = neck + Vec3::new(0.0, 0.026, 0.012);
    let up = Vec3::new(0.0, c, s);
    let fore = Vec3::new(0.0, -s, c);
    let mut f = Form::new(
        Vec3::new(-0.19, neck.y - 0.09, -0.17),
        Vec3::new(0.19, neck.y + 0.13, 0.21),
        0.0019,
    );
    // Where a place is on the wheel: how far out, how high, and how far round
    // in folds.
    let own = throat.clone();
    let on = move |p: Vec3| {
        let q = p - at;
        let out = own(p);
        let high = q.dot(up) + 0.10 * (out - 0.03).max(0.0);
        (out, high, q.x.abs().atan2(q.dot(fore)) * FOLDS)
    };
    let thick = |out: f32| 0.0150 + 0.0080 * ss(0.010, 0.080, out);
    let wheel = {
        let on = on.clone();
        move |p: Vec3| {
            let (out, high, turn) = on(p);
            // The folds stand out at the rim, above and below by turns.
            let swell = 0.0020 * ss(0.03, 0.07, out) * turn.cos() * (high / 0.010).clamp(-1.0, 1.0);
            let end = out - 0.0850 - 0.0014 * (2.0 * turn).cos();
            edge(
                high.abs() - thick(out) - swell,
                end.max(0.004 - out),
                0.0070,
            )
        }
    };
    f.add(MAIN, 0.0, wheel);
    // Looked at from outside, the edge of the cloth runs up and down in loops;
    // from above, each fold is a line outward.
    let line = {
        let on = on.clone();
        move |p: Vec3| {
            let (out, high, turn) = on(p);
            let tall = thick(out);
            if out > 0.074 {
                let run = tall * 0.86 * (turn.sin() * 1.3).sin() / 1.3f32.sin();
                (high - run).abs() / 1.0f32.hypot(tall * FOLDS * turn.cos() / 0.150)
            } else {
                let side = if high > 0.0 {
                    turn.sin() - 1.0
                } else {
                    turn.sin() + 1.0
                };
                side.abs().sqrt() * 0.0100
            }
        }
    };
    let own = line.clone();
    f.paint(TRIM, {
        let on = on.clone();
        move |p| {
            let (out, _, _) = on(p);
            (own(p) - 0.0016).max(0.076 - out)
        }
    });
    // What lies in the hollow of a loop is in its own shade.
    f.paint(LINING, move |p| {
        let (out, high, turn) = on(p);
        let tall = thick(out);
        let eye = (high - 0.40 * tall * turn.sin().signum()) / (tall * 0.44);
        let across = turn.cos() / 0.80;
        (eye.hypot(across) - 1.0).max((0.080 - out) * 100.0) * 0.004
    });
    f.groove(0.0030, 0.0032, line);
    let neck_low = neck.y - 0.05;
    f.add(LINING, 0.0020, move |p| {
        let q = p - at;
        edge(
            (throat(p) - 0.0065).abs() - 0.0030,
            (q.dot(up).abs() - 0.0230).max(neck_low - p.y),
            0.0020,
        )
    });
    vec![f]
}

/// A bandana: a square folded to a triangle that hangs over the breast, tied
/// behind the neck, printed with dots and a border.
pub fn bandana(b: &Body) -> Vec<Form> {
    let neck = b.neck();
    let lies = chest(b, 0.017);
    let throat = super::everyday::throat(b);
    let around = move |p: Vec3| p.x.abs().atan2(p.z - neck.z - 0.004);
    // How low its edge hangs: a point in front, a narrow roll behind.
    let low = move |a: f32| {
        let a = a.min(2.0);
        -0.190 + 0.178 * a - 0.0385 * a * a
    };
    let high = move |a: f32| keyed(&[(0.0, -0.012), (0.8, 0.012), (1.6, 0.040), (PI, 0.050)], a);
    let cloth: Field = {
        let lies = lies.clone();
        field(move |p| {
            let a = around(p);
            let y = p.y - neck.y;
            // Rolled round the neck, and spread below.
            let roll = {
                let mid = high(a) - 0.018;
                let out = throat(p) - 0.0150;
                Vec2::new(out, (y - mid) * 0.70).length() - 0.0165
            };
            let fold = 0.0036
                * ((y - 0.75 * p.x.abs()) * 120.0 + 1.3 * (p.x * 30.0).sin()).cos()
                * ss(-0.19, -0.05, y)
                // Its edge lies flat.
                * ss(0.0, 0.045, y - low(a));
            let sag = 0.0060 * bell((y + 0.052 + 0.4 * p.x.abs()) / 0.018);
            let d = join(lies(p) - fold - sag, roll, 0.020);
            d.max(y - high(a) - 0.004)
        })
    };
    let mut f = Form::new(
        Vec3::new(-0.25, neck.y - 0.24, -0.19),
        Vec3::new(0.25, neck.y + 0.10, 0.24),
        0.0021,
    );
    // On the shoulders it ends before the arms begin.
    let keep =
        move |p: Vec3| ((neck.y + low(around(p)) - p.y) * 0.72).max((p.x.abs() - 0.148) * 0.80);
    let own = cloth.clone();
    f.add(MAIN, 0.0, move |p| {
        let d = own(p);
        meet(d, -(d + 0.0058), 0.0030).max(keep(p))
    });
    f.paint(TRIM, move |p| {
        let off = -keep(p);
        let line = (off - 0.0125).abs() - 0.0026;
        // Dots in rows, set off against each other.
        let v = Vec2::new(p.x + 0.0140, p.y - neck.y) / 0.0280;
        let row = v.y.round();
        let x = v.x + 0.5 * (row as i32).rem_euclid(2) as f32;
        let dot = Vec2::new(x - x.round(), v.y - row).length() * 0.0280 - 0.0052;
        line.min(dot.max(0.022 - off))
    });
    // The knot behind, with its two ends.
    let knot = {
        let own = cloth;
        back(&own, 0.0, neck.y + 0.024, 0.0060)
    };
    f.add(MAIN, 0.0050, move |p| {
        let q = p - knot;
        let heart = (q / Vec3::new(1.1, 1.0, 0.8)).length() - 0.0135;
        let x = q.x.abs();
        let d = Vec3::new(0.052, -0.050, -0.020);
        let v = Vec3::new(x, q.y, q.z);
        let t = (v.dot(d) / d.length_squared()).clamp(0.0, 1.0);
        let at = v - d * t;
        let half = 0.0045 + 0.0130 * t * ss(1.0, 0.85, t);
        let side = Vec3::new(0.050, 0.052, 0.0).normalize();
        let along = (at.dot(side).abs() - half).max(0.0);
        let off = (at - side * at.dot(side)).length();
        heart.min(along.hypot(off) - 0.0034)
    })
    .near(knot, 0.11);
    vec![f]
}

/// A garland of blossoms that lies round the neck and over the breast, their
/// colours taking turns, leaves between them.
pub fn garland(b: &Body) -> Vec<Form> {
    /// Flowers from the middle of the back to the middle of the front.
    const MANY: usize = 11;
    let (neck, arm) = (b.neck(), b.shoulder());
    let lies = chest(b, 0.016);
    let ring = [
        back(&lies, 0.0, neck.y - 0.030, 0.0),
        back(&lies, 0.050, neck.y - 0.018, 0.0),
        fall(
            &lies,
            Vec3::new(0.092, neck.y + 0.12, neck.z - 0.010),
            Vec3::NEG_Y,
            0.0,
        ),
        fall(
            &lies,
            Vec3::new(0.102, neck.y + 0.12, neck.z + 0.040),
            Vec3::NEG_Y,
            0.0,
        ),
        front(&lies, 0.100, arm.y - 0.060, 0.0),
        front(&lies, 0.088, arm.y - 0.125, 0.0),
        front(&lies, 0.055, arm.y - 0.178, 0.0),
        front(&lies, 0.0, arm.y - 0.198, 0.0),
    ];
    let line: Vec<Vec3> = (0..=80)
        .map(|i| laid(&lies, curve(&ring, i as f32 / 80.0), 0.0080))
        .collect();
    // Even steps along it.
    let mut far = vec![0.0f32];
    for w in line.windows(2) {
        far.push(far[far.len() - 1] + w[0].distance(w[1]));
    }
    let at = |t: f32| -> Vec3 {
        let goal = t * far[far.len() - 1];
        let k = far.partition_point(|x| *x < goal).clamp(1, line.len() - 1);
        let u = (goal - far[k - 1]) / (far[k] - far[k - 1]).max(1e-6);
        line[k - 1].lerp(line[k], u)
    };
    let mut f = Form::new(
        Vec3::new(-0.17, arm.y - 0.260, -0.19),
        Vec3::new(0.17, neck.y + 0.12, 0.26),
        0.0022,
    );
    // The leaves lie under the blossoms.
    let stem = line.clone();
    let on = lies.clone();
    f.add(LINING, 0.0, move |p| {
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        let wave = 0.0060 * ((p.x.abs() + p.y * 1.3 + p.z * 0.7) * 160.0).sin();
        edge(
            (on(p) - 0.0110).max(0.0020 - on(p)),
            cord(&stem, q) - 0.0240 - wave,
            0.0030,
        )
    });
    for k in 0..=MANY {
        let c = at(k as f32 / MANY as f32);
        let c = if k == 0 || k == MANY {
            c.with_x(0.0)
        } else {
            c
        };
        const E: f32 = 0.003;
        let out = Vec3::new(
            lies(c + Vec3::X * E) - lies(c - Vec3::X * E),
            lies(c + Vec3::Y * E) - lies(c - Vec3::Y * E),
            lies(c + Vec3::Z * E) - lies(c - Vec3::Z * E),
        );
        let out = if k == 0 || k == MANY {
            out.with_x(0.0)
        } else {
            out
        }
        .normalize();
        let side = out.any_orthonormal_vector();
        let side = if k == 0 || k == MANY { Vec3::X } else { side };
        let up = out.cross(side);
        let r = 0.0275 - 0.0030 * (k % 2) as f32;
        let spin = if k == 0 || k == MANY {
            PI / 2.0
        } else {
            k as f32 * 0.7
        };
        let region = if k % 2 == 1 { MAIN } else { TRIM };
        let blossom = move |p: Vec3| {
            let q = Vec3::new(p.x.abs(), p.y, p.z) - c;
            let (x, y, h) = (q.dot(side), q.dot(up), q.dot(out));
            let l = x.hypot(y);
            let turn = y.atan2(x) + spin;
            let lobe = (turn * 2.5).cos().abs().powf(0.6);
            let edge_of = l - r * (0.74 + 0.26 * lobe);
            // A cup: the petals rise to their ends.
            let bowl = 0.0050 + 13.0 * l * l - 0.0035 * (1.0 - lobe) * (l / r);
            (
                edge((h - bowl).abs() * 0.86 - 0.0032, edge_of * 0.80, 0.0024),
                l,
                h,
            )
        };
        f.add(region, 0.0, move |p| blossom(p).0).near(c, r + 0.018);
        f.add(3, 0.0010, move |p| {
            let (_, l, h) = blossom(p);
            l.hypot(h - 0.0075) - 0.0060
        })
        .near(c, 0.02);
    }
    let _ = TAU;
    vec![f]
}
