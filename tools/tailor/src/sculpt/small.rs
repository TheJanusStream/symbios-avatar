//! What is worn on the hands and round the neck.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, bell, keyed, ss};
use super::cloth::{Collar, Hang, LINING, MAIN, Neck, collar, cord, front, hang, laid};
use super::form::{Field, Form, Grid, edge, field, join, meet};
use super::overs::METAL;

/// The third part of what has more than two.
const TRIM: usize = 2;

/// The left hand of the resting figure: down the arm to the knuckles, across
/// toward the thumb, and out of its back.
#[derive(Clone)]
pub(super) struct Hand {
    pub(super) skin: Arc<Grid>,
    wrist: Vec3,
    down: Vec3,
    across: Vec3,
    pub(super) out: Vec3,
    /// Four fingers of four joints, the one beside the thumb first, and the
    /// thumb.
    pub(super) fingers: [[Vec3; 4]; 5],
}

impl Hand {
    pub(super) fn of(b: &Body) -> Self {
        let fingers: [[Vec3; 4]; 5] =
            std::array::from_fn(|k| std::array::from_fn(|i| b.joint(37 + 4 * k + i)));
        let wrist = b.joint(34);
        let down = ((fingers[1][0] + fingers[2][0]) * 0.5 - wrist).normalize();
        let across = fingers[0][0] - fingers[3][0];
        let across = (across - down * across.dot(down)).normalize();
        let out = across.cross(down);
        Self {
            skin: b.hand(),
            wrist,
            down,
            across,
            out: if out.x > 0.0 { out } else { -out },
            fingers,
        }
    }
    /// Down from the wrist, across toward the thumb, and out of the back.
    pub(super) fn to(&self, p: Vec3) -> Vec3 {
        let q = p - self.wrist;
        Vec3::new(q.dot(self.down), q.dot(self.across), q.dot(self.out))
    }
    /// A place by those three.
    pub(super) fn at(&self, down: f32, across: f32, out: f32) -> Vec3 {
        self.wrist + self.down * down + self.across * across + self.out * out
    }
    /// Which way round the wrist: nought out of the back of the hand.
    pub(super) fn round(&self, p: Vec3) -> f32 {
        let q = self.to(p);
        q.y.atan2(q.z)
    }
    pub(super) fn room(&self, up: f32) -> Form {
        let ends = self.fingers.iter().flatten().copied();
        let (low, high) = ends
            .chain([self.wrist, self.at(-up, 0.0, 0.0)])
            .fold((Vec3::MAX, Vec3::MIN), |(l, h), p| (l.min(p), h.max(p)));
        Form::new(low - 0.052, high + 0.052, 0.00125)
    }
}

/// How far a place is along a finger, in joints, and how far to the side.
fn on_finger(chain: &[Vec3; 4], p: Vec3) -> (f32, Vec3) {
    let mut best = (f32::MAX, 0.0, Vec3::ZERO);
    for i in 0..3 {
        let d = chain[i + 1] - chain[i];
        let t = (p - chain[i]).dot(d) / d.length_squared();
        let own = t.clamp(
            if i == 0 { -1.0 } else { 0.0 },
            if i == 2 { 2.0 } else { 1.0 },
        );
        let off = p - chain[i] - d * own;
        if off.length_squared() < best.0 {
            best = (off.length_squared(), i as f32 + own, off);
        }
    }
    (best.1, best.2)
}

/// Cuts a hand's opening into what is solid so far, a finger's length deep.
pub(super) fn opened(f: &mut Form, hand: &Hand, wall: Field, end: f32, deep: f32) {
    let hand = hand.clone();
    f.cut(0.0012, move |p| {
        let t = hand.to(p).x;
        wall(p).max(t - end - deep)
    });
}

/// Gloves of thin leather: a bound edge at the wrist, a strap with a stud, and
/// three ridges down the back of the hand.
pub fn gloves(b: &Body) -> Vec<Form> {
    const EDGE: f32 = -0.046;
    let hand = Hand::of(b);
    let mut f = hand.room(0.05);
    let on = hand.clone();
    let hide: Field = field(move |p| {
        let q = on.to(p);
        let d = on.skin.at(p);
        if d > 0.03 {
            return d;
        }
        let palm = ss(0.115, 0.080, q.x);
        // It gives a little at the wrist, and stands off above it.
        let mut off = 0.0021 + 0.0010 * palm + 0.0040 * ss(-0.010, EDGE, q.x);
        off += 0.0016 * bell((q.x + 0.004 + 0.10 * q.y) / 0.0050)
            + 0.0013 * bell((q.x - 0.012 - 0.12 * q.y) / 0.0050);
        // The three ridges, each toward the gap between two fingers.
        if q.z > 0.0 {
            for k in 0..3 {
                let knuckle = (on.fingers[k][0] + on.fingers[k + 1][0]) * 0.5;
                let to = on.to(knuckle);
                let line = to.y * ss(-0.02, to.x, q.x);
                let along = ss(0.018, 0.026, q.x) * ss(to.x + 0.002, to.x - 0.008, q.x);
                off += 0.0019 * bell((q.y - line) / 0.0021) * along;
            }
        }
        d - off
    });
    let (own, on) = (hide.clone(), hand.clone());
    f.add(MAIN, 0.0, move |p| edge(own(p), EDGE - on.to(p).x, 0.0014));
    // The binding, the strap across the wrist and its stud.
    let (own, on) = (hide.clone(), hand.clone());
    f.add(LINING, 0.0005, move |p| {
        let t = on.to(p).x;
        edge(
            (own(p) - 0.0013).max(-0.004 - own(p)),
            (t - EDGE - 0.0075).max(EDGE - 0.0008 - t),
            0.0013,
        )
    });
    let (own, on) = (hide.clone(), hand.clone());
    f.add(LINING, 0.0005, move |p| {
        let q = on.to(p);
        edge(
            (own(p) - 0.0020).max(-0.004 - own(p)),
            ((q.x + 0.019).abs() - 0.0075).max(-0.014 - q.z),
            0.0014,
        )
    });
    let own = hide.clone();
    let stud = super::cloth::fall(&hide, hand.at(-0.019, 0.0, 0.08), -hand.out, 0.0020);
    let way = hand.out;
    f.add(METAL, 0.0, move |p| {
        let q = p - stud;
        let up = q.dot(way);
        edge((q - way * up).length() - 0.0058, up.abs() - 0.0021, 0.0014)
    });
    let skin = hand.skin.clone();
    opened(
        &mut f,
        &hand,
        field(move |p| (own(p) + 0.0022).min(skin.at(p) - 0.0006)),
        EDGE,
        0.028,
    );
    vec![f]
}

/// Mittens, knitted thick: a thumb of its own, the fingers together, a long
/// ribbed cuff and a band of the second colour.
pub fn mittens(b: &Body) -> Vec<Form> {
    const EDGE: f32 = -0.066;
    let hand = Hand::of(b);
    let mut f = hand.room(0.07);
    // Lines between the fingers, close enough to be one piece.
    let mut lines: Vec<Vec<Vec3>> = Vec::new();
    for k in 0..3 {
        for i in 0..6 {
            let u = i as f32 / 6.0;
            lines.push(
                (0..4)
                    .map(|j| hand.fingers[k][j].lerp(hand.fingers[k + 1][j], u))
                    .collect(),
            );
        }
    }
    lines.push(hand.fingers[3].to_vec());
    let on = hand.clone();
    let wool: Field = field(move |p| {
        let q = on.to(p);
        let d = on.skin.at(p);
        if d > 0.045 {
            return d - 0.02;
        }
        let mut four = 1.0f32;
        for line in &lines {
            four = join(four, cord(line, p) - 0.0125, 0.012);
        }
        let mut d = join(four, d - 0.0062, 0.016);
        d = join(d, cord(&on.fingers[4][1..], p) - 0.0150, 0.010);
        // The cuff's ribs draw it in at the wrist.
        let cuff = ss(0.004, -0.006, q.x);
        let rib = (on.round(p) * 18.0).cos();
        d - cuff * (0.0008 + 0.0012 * rib + 0.0030 * ss(-0.02, EDGE, q.x))
            - 0.0028 * bell((q.x - 0.016) / 0.016)
    });
    let (own, on) = (wool.clone(), hand.clone());
    f.add(MAIN, 0.0, move |p| edge(own(p), EDGE - on.to(p).x, 0.0030));
    // The coloured band with its row of diamonds, and the cuff's end.
    let (own, on) = (wool.clone(), hand.clone());
    f.paint(LINING, move |p| {
        let q = on.to(p);
        let step = on.round(p) * 14.0 / TAU;
        let saw = (step - step.round()).abs() * 2.0;
        let stripe = |at: f32| (q.x - at).abs() - 0.0030;
        let diamond = (q.x - 0.052).abs() - 0.0085 * (1.0 - saw);
        let end = q.x - EDGE - 0.012;
        stripe(0.037)
            .min(stripe(0.067))
            .min(diamond)
            .min(end)
            .max(own(p) - 0.004)
    });
    let skin = hand.skin.clone();
    opened(
        &mut f,
        &hand,
        field(move |p| (wool(p) + 0.0046).min(skin.at(p) - 0.0008)),
        EDGE,
        0.034,
    );
    vec![f]
}

/// Gauntlets: a glove of leather, plates on its back and its fingers, and a
/// wide cuff of steel that goes over the sleeve.
pub fn gauntlets(b: &Body) -> Vec<Form> {
    let hand = Hand::of(b);
    let (arm, end) = (b.arm.clone(), b.arm.wrist);
    let mut f = hand.room(0.19);
    let on = hand.clone();
    let hide: Field = field(move |p| on.skin.at(p) - 0.0022 - 0.0010 * ss(0.09, 0.07, on.to(p).x));
    let (own, on) = (hide.clone(), hand.clone());
    f.add(LINING, 0.0, move |p| {
        edge(own(p), -0.035 - on.to(p).x, 0.0014)
    });
    // The back of the hand: one plate, and over the knuckles another.
    let on = hand.clone();
    let steel: Field = {
        let own = hide.clone();
        field(move |p| {
            let q = on.to(p);
            let keel = 0.0040 * (1.0 - ((q.y - 0.002).abs() / 0.030).min(1.0));
            own(p) - 0.0042 - keel
        })
    };
    let (own, on) = (steel.clone(), hand.clone());
    f.add(MAIN, 0.0, move |p| {
        let q = on.to(p);
        edge(
            own(p),
            (q.x - 0.070).max(-0.012 - q.x).max(0.004 - q.z),
            0.0016,
        )
    });
    let (own, on) = (steel, hand.clone());
    f.add(TRIM, 0.0, move |p| {
        let q = on.to(p);
        // It follows the knuckles, which lie aslant.
        let row = q.x - 0.084 + 5.0 * (q.y - 0.006).powi(2);
        edge(
            own(p) - 0.0030,
            (row.abs() - 0.0095).max(0.002 - q.z),
            0.0020,
        )
    });
    // Three lames down each finger, each over the next.
    for k in 0..5 {
        let (own, on) = (hide.clone(), hand.clone());
        let chain = hand.fingers[k];
        f.add(MAIN, 0.0, move |p| {
            let d = own(p);
            if d > 0.02 {
                return d;
            }
            let (at, off) = on_finger(&chain, p);
            let along = chain[3] - chain[0];
            let back = if k < 4 {
                on.out
            } else {
                // The thumb's back looks to the front.
                (on.out + on.across * 1.2).normalize()
            };
            let back = (back - along * (back.dot(along) / along.length_squared())).normalize();
            let step = (at + 0.02).rem_euclid(1.0);
            let first = if k < 4 { 0.35 } else { 0.10 };
            let wall = d - 0.0022 - 0.0019 * (1.0 - step);
            edge(
                wall,
                (0.0035 - off.dot(back))
                    .max((first - at) * 0.03)
                    .max((at - 3.10) * 0.022),
                0.0012,
            )
        });
    }
    // The cuff, drawn in at the wrist and wide above it.
    let (low, high) = (end - 0.132, end - 0.004);
    let cuff: Field = field(move |p| {
        let at = arm.find(p);
        let t = at.down - low;
        let flare = 0.0070 + 0.0250 * ss(0.105, 0.0, t) + 0.0040 * ss(0.115, 0.128, t);
        // A keel down the outside.
        let keel = 0.0050 * bell(at.angle / 0.22);
        let d = (at.off - at.reach - flare - keel) * 0.95;
        // It ends in a point outside.
        let top = low - 0.016 * bell(at.angle / 0.55) - at.down;
        d.max((top * 0.9).max(-0.030)).max(at.down - high)
    });
    let own = cuff.clone();
    f.add(MAIN, 0.0, move |p| own(p) - 0.0);
    let arm = b.arm.clone();
    let rim = move |p: Vec3| {
        let at = arm.find(p);
        at.down - low + 0.016 * bell(at.angle / 0.55)
    };
    let (own, line) = (cuff.clone(), rim.clone());
    f.add(TRIM, 0.0008, move |p| {
        (line(p) - 0.0025).hypot(own(p) + 0.0008) - 0.0036
    });
    let (own, line) = (cuff.clone(), rim.clone());
    f.add(TRIM, 0.0008, move |p| {
        edge(
            (own(p) - 0.0018).max(-0.003 - own(p)),
            (line(p) - 0.112).abs() - 0.0060,
            0.0016,
        )
    });
    let (own, line) = (cuff, rim);
    let wall: Field = field(move |p| (own(p) + 0.0040).max(-0.02 - line(p)));
    opened(&mut f, &hand, wall, -0.145, 0.095);
    vec![f]
}

/// Cloth over a shirt and whatever else is worn on the shoulders.
pub(super) fn chest(b: &Body, off: f32) -> Field {
    hang(
        b,
        &Hang {
            lean: [0.05, 0.16, 0.10],
            hull: 0.97,
            low: -0.05,
            ease: vec![(0.0, off + 0.014), (0.30, off + 0.010), (0.45, off)],
            top: off * 0.75,
            sleeve: vec![(0.0, off, off)],
            least: vec![(0.0, off), (0.30, off)],
        },
    )
}

/// A scarf, wound once: a thick soft roll round the neck, and one end hanging
/// down on the left, its fringe of the second colour.
pub fn scarf(b: &Body) -> Vec<Form> {
    let neck = b.neck();
    let middle = Vec2::new(0.0, 0.006);
    // Round the neck, nought in front: how far out the roll's middle runs, how
    // high, and half its thickness and height.
    let roll = move |p: Vec3| {
        let q = Vec2::new(p.x, p.z) - middle;
        let a = q.x.abs().atan2(q.y);
        let far = keyed(&[(0.0, 0.104), (0.9, 0.098), (1.7, 0.088), (PI, 0.084)], a);
        let high = keyed(
            &[
                (0.0, -0.040),
                (0.8, 0.002),
                (1.6, 0.048),
                (2.4, 0.066),
                (PI, 0.070),
            ],
            a,
        );
        let half = Vec2::new(
            keyed(&[(0.0, 0.034), (1.5, 0.028), (PI, 0.027)], a),
            keyed(&[(0.0, 0.050), (1.5, 0.040), (PI, 0.042)], a),
        );
        // It leans out at its foot, as the shoulders do.
        let up = p.y - neck.y - high;
        let out = q.length() - far + 0.22 * up;
        (a, Vec2::new(out, up), half)
    };
    let skin = b.skin.clone();
    let wool: Field = field(move |p| {
        let (a, q, half) = roll(p);
        let e = q / half;
        let g = e.length().max(1e-3);
        let d = (g - 1.0) * g / (e / half).length().max(1e-3);
        if d > 0.03 {
            return d;
        }
        // Soft folds that run round with it, wandering up and down.
        let turn = e.x.atan2(e.y);
        let fold = (turn * 3.0 + 1.1 * (a * 1.7).sin()).cos()
            + 0.5 * (turn * 5.0 - 1.4 * (a * 2.0).cos()).cos();
        let d = d * 0.9 - 0.0060 * fold * ss(-0.5, 0.2, e.x);
        // Never in the skin, and never through the chin.
        meet(d, 0.0030 - skin.at(p), 0.003)
    });
    let chin = b.chin();
    let own = wool.clone();
    let ring: Field = field(move |p| meet(own(p), chin(p) - 0.004, 0.012));
    let grid = 0.0022;
    let mut f = Form::new(
        Vec3::new(-0.19, neck.y - 0.13, -0.16),
        Vec3::new(0.19, neck.y + 0.15, 0.20),
        grid,
    );
    f.add(MAIN, 0.0, move |p| ring(p));
    // The end that hangs: from under the roll, and down the chest.
    let low = b.hip() + 0.115;
    let under = chest(b, 0.024);
    let high = neck.y - 0.022;
    let line = move |y: f32| {
        let u = ((high - y) / (high - low)).clamp(0.0, 1.0);
        (
            0.060 + 0.014 * u + 0.004 * (u * 6.0).sin(),
            0.040 + 0.012 * u,
        )
    };
    let own = under.clone();
    let strip: Field = field(move |p| {
        let (mid, _) = line(p.y);
        let x = p.x - mid;
        // Two folds run down it, softer toward its end.
        let deep = 0.0050 * ss(low - 0.05, high, p.y) + 0.0014;
        own(p) - 0.0110 - deep * (x * 150.0 + 0.6 * (p.y * 9.0).sin()).cos()
    });
    let mut g = Form::new(
        Vec3::new(-0.01, low - 0.02, 0.0),
        Vec3::new(0.16, high + 0.05, 0.28),
        0.0020,
    );
    let own = strip.clone();
    g.add(MAIN, 0.0, move |p| {
        let (mid, half) = line(p.y);
        let side = ((p.x - mid).abs() - half).max(p.y - high).max(low - p.y);
        let d = own(p);
        edge(d.max(-0.0125 - d), side.max(-p.z), 0.0045)
    });
    let own = strip.clone();
    g.paint(TRIM, move |p| {
        let stripe = |at: f32, half: f32| (p.y - low - at).abs() - half;
        stripe(0.075, 0.010)
            .min(stripe(0.105, 0.0045))
            .max(own(p) - 0.004)
    });
    // The fringe.
    g.paint(TRIM, move |p| p.y - low - 0.038);
    let own = strip;
    g.groove(0.0040, 0.0017, move |p| {
        let (mid, _) = line(p.y);
        let step = (p.x - mid) / 0.0092;
        ((step - step.round()).abs() * 0.0092)
            .max(p.y - low - 0.036)
            .max(own(p).abs() - 0.02)
    });
    vec![f, g]
}

/// The collar a tie and a bow are worn with: a band round the neck, closed in
/// front, and its two leaves turned down. The cloth it lies on comes back.
fn collared(b: &Body, f: &mut Form) -> (Field, Neck) {
    let w = chest(b, 0.0125);
    let n = Neck::new(b, 0.002, [0.070, 0.074], 0.044);
    let (bk, sd, ft) = (
        n.on(&w, 180.0, 0.0),
        n.on(&w, 95.0, 0.0),
        n.on(&w, 40.0, 0.0),
    );
    let tip = front(&w, 0.056, b.neck().y - 0.058, 0.0);
    let turned = [
        bk + Vec3::new(0.0, -0.036, -0.014),
        laid(
            &w,
            (bk.lerp(sd, 0.6) + Vec3::new(0.026, 0.0, -0.030)).with_y(bk.y - 0.026),
            0.0,
        ),
        laid(&w, sd + Vec3::new(0.032, -0.014, 0.006), 0.0),
        laid(&w, ft + Vec3::new(0.026, -0.012, 0.018), 0.0),
        tip,
    ];
    collar(
        f,
        b,
        &w,
        &n,
        &Collar {
            from: 7.0,
            stand: [0.022, 0.010],
            fall: &turned,
            thick: 0.0030,
            region: LINING,
        },
    );
    (w, n)
}

/// A long tie with its knot, and the collar it is tied round.
pub fn tie(b: &Body) -> Vec<Form> {
    let (neck, hip) = (b.neck(), b.hip());
    let mut f = Form::new(
        Vec3::new(-0.17, neck.y - 0.14, -0.15),
        Vec3::new(0.17, neck.y + 0.12, 0.20),
        0.0018,
    );
    let (w, n) = collared(b, &mut f);
    let knot = n.on(&w, 0.0, 0.0);
    let (top, low) = (knot.y - 0.020, hip + 0.070);
    let mut g = Form::new(
        Vec3::new(-0.06, low - 0.02, 0.0),
        Vec3::new(0.06, knot.y + 0.04, 0.30),
        0.0018,
    );
    let half = move |y: f32| keyed(&[(low, 0.0410), (low + 0.12, 0.0395), (top, 0.0130)], y);
    let own = w.clone();
    let silk: Field = field(move |p| {
        // Folded along its middle, and hollow below the knot.
        let x = (p.x.abs() / half(p.y)).min(1.0);
        own(p) - 0.0085 - 0.0030 * (1.0 - x * x)
            + 0.0045 * bell(p.x / 0.0050) * ss(top - 0.09, top, p.y)
    });
    let own = silk.clone();
    g.add(MAIN, 0.0, move |p| {
        // Its end is cut to a point.
        let side = p.x.abs() - half(p.y);
        let point = (low + 0.86 * p.x.abs() - p.y) * 0.76;
        let d = own(p);
        edge(
            d.max(-0.0075 - d),
            side.max(point).max(p.y - top - 0.012).max(-p.z),
            0.0028,
        )
    });
    // Stripes of the second colour, aslant.
    let own = silk;
    g.paint(TRIM, move |p| {
        let step = (p.y + 0.75 * p.x) / 0.052;
        ((step - step.round()).abs() * 0.052 - 0.0062).max(own(p).abs() - 0.012)
    });
    g.add(MAIN, 0.0010, move |p| {
        let y = p.y - knot.y + 0.008;
        // Broad above, narrow below, and rounded.
        let wide = 0.0185 + 0.32 * y.clamp(-0.022, 0.022);
        let deep = (w(p) - 0.0205 + 0.0070 * (p.x / wide).powi(2)).max(-0.002 - w(p));
        edge(
            deep,
            (p.x.abs() - wide).max(y.abs() - 0.0215).max(-p.z),
            0.0055,
        )
    });
    vec![f, g]
}

/// A bow tie, and the collar it is tied round.
pub fn bow(b: &Body) -> Vec<Form> {
    let neck = b.neck();
    let mut f = Form::new(
        Vec3::new(-0.17, neck.y - 0.14, -0.15),
        Vec3::new(0.17, neck.y + 0.12, 0.20),
        0.0018,
    );
    let (w, n) = collared(b, &mut f);
    let knot = n.on(&w, 0.0, 0.0) + Vec3::new(0.0, -0.004, 0.0);
    let mut g = Form::new(
        knot - Vec3::new(0.10, 0.05, 0.04),
        knot + Vec3::new(0.10, 0.05, 0.06),
        0.0014,
    );
    // Two wings that open away from the knot and bend back round the neck.
    g.add(MAIN, 0.0, move |p| {
        let x = p.x.abs();
        let y = p.y - knot.y;
        let mid = knot.z + 0.0150 - 1.6 * x * x;
        let open = ss(0.004, 0.050, x);
        let high = 0.0110 + 0.0190 * open;
        let thick = 0.0060 + 0.0045 * bell((x - 0.034) / 0.020);
        // Creases that run out of the knot.
        let crease = 0.0030 * ((y / high) * 5.5).cos() * ss(0.056, 0.012, x);
        let z = (p.z - mid).abs() - thick * (1.0 - 0.45 * (y / high).powi(2)) - crease;
        edge(
            z * 0.85,
            (y.abs() - high).max(x - 0.064 + 0.10 * y.abs()),
            0.0040,
        )
    });
    g.add(MAIN, 0.0008, move |p| {
        let q = (p - knot - Vec3::new(0.0, 0.0, 0.0165)).abs();
        edge(
            q.z - 0.0110 + 0.0040 * (q.x / 0.0105).powi(2),
            (q.x - 0.0105).max(q.y - 0.0135),
            0.0045,
        )
    });
    g.groove(0.0010, 0.0014, move |p| {
        let step = (p.x) / 0.0062;
        ((step - step.round()).abs() * 0.0062)
            .max(p.x.abs() - 0.0085)
            .max(0.018 - p.z + knot.z)
    });
    vec![f, g]
}
