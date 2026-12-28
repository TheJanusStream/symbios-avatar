//! What stands on the skin: a crest of single spines, rows of plates, spikes
//! along a jaw, teeth past the lips and the blade at a tail's end.
//!
//! All of it is woven into the skin's own net and painted on its sheet, so it
//! costs no further material, and each piece is held as the skin under it is.

use glam::{Vec2, Vec3};

use super::super::sculpt::HeadFrame;
use super::body::{Seat, Woven, ease};
use super::net::{self, Net, Part, Point, by_one};
use crate::det::{self, DetMath};
use crate::human::extras::make::chance;

/// A row of spines or plates along the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crest {
    /// How far round from the back it stands, in half girths: nought is the one
    /// row down the middle, anything else a row on either side.
    pub round: f32,
    /// How high it is along the body, in withers' heights: places of the line
    /// (see [`super::coat::Patch`]) from the tail forward, and the height there.
    pub high: &'static [[f32; 2]],
    /// How long the foot of each is along the body, against its height.
    pub long: f32,
    /// How far it is from one to the next, in lengths of a foot.
    pub apart: f32,
    /// How thick each is, against the length of its foot.
    pub thick: f32,
    /// How far they lie back toward the tail, in degrees.
    pub lean: f32,
    /// How far each narrows toward its end: nought a plate, one a thorn.
    pub sharp: f32,
}

fn height(high: &[[f32; 2]], at: f32) -> f32 {
    let last = high.len() - 1;
    if at <= high[0][0] || at >= high[last][0] {
        return 0.0;
    }
    let k = (1..last).take_while(|&k| high[k][0] <= at).count();
    let ([a, from], [b, to]) = (high[k], high[k + 1]);
    from + (to - from) * (at - a) / (b - a)
}

/// The most a row down the middle has, and one on either side: a longer body has
/// them further apart, not more of them.
const MOST: [usize; 2] = [160, 34];

/// Puts one on the left half of a woven skin. `grown` is how much of its height
/// it has.
pub(super) fn crest(net: &mut Net, woven: &Woven, own: &Crest, grown: f32, row: usize) {
    let most = MOST[usize::from(own.round > 0.0)];
    let mut all = seats(net, woven, own, grown, 1.0);
    if all.len() > most {
        #[expect(clippy::cast_precision_loss, reason = "a few hundred at most")]
        let wider = all.len() as f32 / most as f32;
        all = seats(net, woven, own, grown, wider);
    }
    for (k, (pair, high)) in all.iter().enumerate() {
        let k = row * 97 + k;
        let jitter = 1.0 + 0.12 * (chance(k) - 0.5);
        spine(net, [&pair[0], &pair[1]], own, high * jitter, chance(k + 7));
    }
}

/// Where each of a row stands, before and behind, and how high it is there, all
/// of them this much `wider` apart than the row says.
fn seats(net: &Net, woven: &Woven, own: &Crest, grown: f32, wider: f32) -> Vec<([Seat; 2], f32)> {
    let mut all = Vec::new();
    let [first, .., last] = own.high else {
        return all;
    };
    let mut way = last[0];
    while way > first[0] {
        let high = height(own.high, way) * grown;
        let foot = (high * own.long).max(0.012);
        // How much of the line that foot is there.
        let pair = [way, way - 0.02].map(|way| woven.seat(net, way, own.round));
        let [Some(here), Some(near)] = pair else {
            way -= 0.02;
            continue;
        };
        let run = 0.02 * foot / here.at.distance(near.at).max(1e-4);
        if high > 0.006
            && let Some(rear) = woven.seat(net, way - run, own.round)
        {
            all.push(([here, rear], high));
        }
        // A young one has as many as it will ever have, only smaller.
        way -= (run / grown.max(0.1) * own.apart * wider).max(0.004);
    }
    all
}

fn spine(net: &mut Net, [front, rear]: [&Seat; 2], own: &Crest, high: f32, number: f32) {
    let middle = own.round == 0.0;
    let foot = front.at.distance(rear.at);
    let out = (front.out + rear.out).normalize_or(Vec3::Y);
    let ahead = (front.at - rear.at).normalize_or(Vec3::Z);
    let (sin, cos) = det::sin_cos(own.lean.to_radians());
    let up = out * cos - ahead * sin;
    let side = up.cross(ahead).normalize_or(Vec3::X);
    let side = if side.x < 0.0 { -side } else { side };
    let sunk = -(0.10 * foot + 0.006);
    let root = (front.at + rear.at) * 0.5 + out * sunk;
    let thick = 0.5 * own.thick * foot;
    let chart = net::SHIELDS;
    const ROWS: [f32; 4] = [0.0, 0.34, 0.70, 1.0];
    // The two edges and the sides between them, the right one only off the middle.
    let around: &[f32] = if middle {
        &[0.0, 0.5, 1.0]
    } else {
        &[0.0, 0.5, 1.0, 1.5, 2.0]
    };
    let mut before: Option<Vec<u32>> = None;
    for t in ROWS {
        let left = 1.0 - t;
        let wide = left.det_powf(0.35 + 0.65 * own.sharp).max(0.02);
        let bend = -ahead * (0.35 * own.sharp * high * t * t * sin);
        let centre = root + up * ((high - sunk) * t) + bend;
        let row: Vec<u32> = around
            .iter()
            .enumerate()
            .map(|(i, &turn)| {
                let across =
                    1.0 - 2.0 * (turn - 2.0 * f32::from(u8::from(turn > 1.0)) * (turn - 1.0));
                let aside = match i {
                    1 => 1.0,
                    3 => -1.0,
                    _ => 0.0,
                };
                let mut at = centre
                    + ahead * (0.5 * foot * across * wide)
                    + side * (thick * aside * wide.max(0.10) * (1.0 - 0.6 * t));
                if middle && aside == 0.0 {
                    at.x = 0.0;
                }
                let point = net.point(Point {
                    at,
                    hold: front.hold,
                    part: Part::Shield,
                    on: Vec3::new(t, across, number),
                    lay: Vec2::ZERO,
                    kin: front.kin,
                });
                net.corner(point, chart.at(0.5 + 0.5 * across, 1.0 - t))
            })
            .collect();
        if let Some(before) = &before {
            for k in 1..row.len() {
                let facing = side * if k > 2 { -1.0 } else { 1.0 };
                net.facing([before[k - 1], before[k], row[k]], facing);
                net.facing([before[k - 1], row[k], row[k - 1]], facing);
            }
        }
        before = Some(row);
    }
}

/// Leaves that stand out round the neck side by side, each across the body and not
/// along it: a frill, a hood, a salamander's gills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frill {
    /// Where along the body it stands: see [`super::coat::Patch`].
    pub way: f32,
    /// From how far round to how far, in half girths from the back.
    pub round: [f32; 2],
    /// How many leaves a side has.
    pub many: u8,
    /// How high the first, the middle and the last are, in withers' heights.
    pub high: [f32; 3],
    /// How wide each is against its height.
    pub wide: f32,
    /// How far they lie back, in degrees.
    pub lean: f32,
    /// How far each narrows toward its end: see [`Crest::sharp`].
    pub sharp: f32,
}

/// Puts one on the left half of a woven skin.
pub(super) fn frill(net: &mut Net, woven: &Woven, own: &Frill, grown: f32) {
    let chart = net::SHIELDS;
    let count = f32::from(own.many.max(2) - 1);
    for k in 0..own.many {
        let share = f32::from(k) / count;
        let round = own.round[0] + (own.round[1] - own.round[0]) * share;
        let seats = [0.0, -0.03, 0.03].map(|off| woven.seat(net, own.way, round + off));
        let [Some(seat), Some(above), Some(below)] = seats else {
            continue;
        };
        let [first, most, last] = own.high;
        let high = grown
            * if share < 0.5 {
                first + (most - first) * share * 2.0
            } else {
                most + (last - most) * (share * 2.0 - 1.0)
            };
        let (sin, cos) = det::sin_cos(own.lean.to_radians());
        let up = seat.out * cos - seat.ahead * sin;
        let width = (above.at - below.at).normalize_or(Vec3::Y);
        let facing = up.cross(width).normalize_or(Vec3::Z);
        let root = seat.at - up * (0.06 * high);
        let number = chance(usize::from(k) * 5 + 31);
        let mut before: Option<Vec<u32>> = None;
        for t in [0.0f32, 0.22, 0.48, 0.76, 1.0] {
            // Closed at its foot, for some lie so flat that one sees into it,
            // widest at a third, and a point or a round end.
            let foot = if t > 0.0 { 0.45 + 1.8 * t } else { 0.03 };
            let leaf = foot.min(1.0)
                * (1.0 - t)
                    .max(0.0)
                    .det_powf(0.35 + 0.65 * own.sharp)
                    .max(0.03);
            let bend = -seat.ahead * (0.22 * high * t * t);
            let middle = root + up * (high * 1.06 * t) + bend;
            let around: [f32; 5] = [0.0, 0.5, 1.0, 1.5, 2.0];
            let row: Vec<u32> = around
                .iter()
                .enumerate()
                .map(|(i, &turn)| {
                    let across = if turn <= 1.0 {
                        1.0 - 2.0 * turn
                    } else {
                        2.0 * turn - 3.0
                    };
                    let aside = [0.0, 1.0, 0.0, -1.0, 0.0][i];
                    let at = middle
                        + width * (0.5 * own.wide * high * across * leaf)
                        + facing * (aside * 0.020 * high * (1.3 - t));
                    let point = net.point(Point {
                        at,
                        hold: seat.hold,
                        part: Part::Shield,
                        on: Vec3::new(t, across, number),
                        lay: Vec2::ZERO,
                        kin: seat.kin,
                    });
                    net.corner(point, chart.at(0.5 + 0.5 * across, 1.0 - t))
                })
                .collect();
            if let Some(before) = &before {
                for k in 1..row.len() {
                    let out = facing * if k > 2 { -1.0 } else { 1.0 };
                    net.facing([before[k - 1], before[k], row[k]], out);
                    net.facing([before[k - 1], row[k], row[k - 1]], out);
                }
            }
            before = Some(row);
        }
    }
}

/// A long feeler beside the nose, one a side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feeler {
    /// Where it grows: along the body, and round it from the back.
    pub at: [f32; 2],
    /// How long it is, in withers' heights.
    pub long: f32,
    /// How thick at its root, against its length.
    pub thick: f32,
    /// How far it rises before it falls, against its length.
    pub rise: f32,
}

/// Puts one on the left half of a woven skin.
pub(super) fn feeler(net: &mut Net, woven: &Woven, own: &Feeler, grown: f32) {
    let Some(seat) = woven.seat(net, own.at[0], own.at[1]) else {
        return;
    };
    let chart = net::SHIELDS;
    let long = own.long * grown;
    let aside = (seat.out * Vec3::new(1.0, 0.3, 1.0)).normalize_or(Vec3::X);
    // Out and up, back past the cheek, and up again at its end.
    let knots = [
        seat.at - seat.out * (own.thick * long),
        seat.at + (aside * 0.30 + Vec3::Y * own.rise + seat.ahead * 0.10) * long,
        seat.at + (aside * 0.52 - Vec3::Y * 0.10 - seat.ahead * 0.42) * long,
        seat.at + (aside * 0.66 + Vec3::Y * 0.02 - seat.ahead * 0.90) * long,
    ];
    let place = |t: f32| {
        let u = 1.0 - t;
        knots[0] * (u * u * u)
            + knots[1] * (3.0 * u * u * t)
            + knots[2] * (3.0 * u * t * t)
            + knots[3] * (t * t * t)
    };
    const ROWS: usize = 10;
    const SIDES: usize = 5;
    let mut before: Option<Vec<u32>> = None;
    for k in 0..=ROWS {
        let t = k as f32 / ROWS as f32;
        let run = (place((t + 0.03).min(1.0)) - place((t - 0.03).max(0.0))).normalize_or(Vec3::X);
        let side = run.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = side.cross(run);
        let r = own.thick * long * (1.0 - 0.92 * t);
        let points: Vec<(u16, Vec3)> = (0..SIDES)
            .map(|i| {
                let (sin, cos) = det::sin_cos(i as f32 / SIDES as f32 * std::f32::consts::TAU);
                let out = side * cos + up * sin;
                let point = net.point(Point {
                    at: place(t) + out * r,
                    hold: seat.hold,
                    part: Part::Shield,
                    on: Vec3::new(0.3 + 0.7 * t, 0.0, 0.5),
                    lay: Vec2::ZERO,
                    kin: seat.kin,
                });
                (point, out)
            })
            .collect();
        let row: Vec<u32> = (0..=SIDES)
            .map(|i| {
                net.corner(
                    points[i % SIDES].0,
                    chart.at(0.3 + 0.4 * i as f32 / SIDES as f32, 0.7 - 0.7 * t),
                )
            })
            .collect();
        if let Some(before) = &before {
            for i in 1..row.len() {
                let out = points[i - 1].1 + points[i % SIDES].1;
                net.facing([before[i - 1], before[i], row[i]], out);
                net.facing([before[i - 1], row[i], row[i - 1]], out);
            }
        }
        before = Some(row);
    }
}

/// Lets the skin under the throat hang, `deep` withers' heights at its deepest: the
/// middle of it comes down, and what is beside it closes in to a fold.
pub(super) fn dewlap(net: &mut Net, deep: f32) {
    for own in net.points.iter_mut().filter(|own| own.part == Part::Body) {
        let along = ease(2.42, 2.86, own.on.x) * ease(3.46, 3.08, own.on.x);
        let under = ease(0.74, 0.98, own.on.y);
        // Never into the ground, however low the head is carried.
        let deep = deep * along * under * under;
        own.at.y -= deep.min((own.at.y - 0.10).max(0.0));
        own.at.x *= 1.0 - 0.80 * along * ease(0.72, 0.90, own.on.y);
    }
}

/// Lifts a tortoise's shell off its skin: a lip round its edge, and nothing else
/// of it, since the trunk already has its form.
/// It is one piece of bone: all of it goes with `joint` of the trunk.
pub(super) fn shell(net: &mut Net, joint: usize) {
    let mut kept = vec![false; net.points.len()];
    for &(corner, ..) in &net.seen {
        kept[usize::from(net.of(corner))] = true;
    }
    for (k, own) in net.points.iter_mut().enumerate() {
        let along = own.on.x - 1.0;
        if own.part == Part::Body && (0.0..1.0).contains(&along) {
            own.hold = by_one(joint);
        }
        // The skin before and behind it is drawn in under its edge.
        if own.part == Part::Body && !kept[k] && (own.on.x >= 2.0 || own.on.x < 1.0) {
            let deep = ease(2.55, 2.05, own.on.x) * ease(0.6, 0.95, own.on.x);
            let deep = deep * ease(0.75, 0.45, own.on.y);
            own.at -= net.normals[k] * (0.085 * deep);
            own.at.z -= 0.07 * deep * (own.on.x - 1.5).signum();
            // And under the front of it, which comes down over the neck.
            if own.on.x >= 2.0 {
                own.at.y -= 0.08 * ease(2.5, 2.0, own.on.x) * ease(0.45, 0.0, own.on.y);
            }
            if own.on.y == 0.0 {
                own.at.x = 0.0;
            }
            continue;
        }
        if own.part != Part::Body || kept[k] || !(0.0..1.0).contains(&along) || own.on.y > 0.56 {
            continue;
        }
        let ends = ease(0.80, 0.94, along).max(ease(0.20, 0.06, along));
        let rim = ease(0.36, 0.48, own.on.y);
        let lift = 0.065 * ends.max(rim);
        let mut out = net.normals[k];
        out.y -= 0.7 * rim;
        own.at += out.normalize_or(Vec3::Y) * lift;
        // Its front is round: it comes down to its edge, reaches ahead over the neck
        // and stands back over the legs, where a cut across it would be upright.
        let front = ease(0.55, 1.0, along);
        let top = ease(0.52, 0.0, own.on.y);
        own.at.y -= 0.17 * front * front * top;
        own.at.z += 0.20 * front * (top - 0.75);
        if own.on.y == 0.0 {
            own.at.x = 0.0;
        }
    }
}

/// Teeth that show past the lips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Teeth {
    /// How many a side has above and below.
    pub many: [u8; 2],
    /// How long the longest are, in shares of the head.
    pub long: f32,
}

/// Puts them on, over the lips' edges.
pub(super) fn teeth(net: &mut Net, woven: &Woven, own: &Teeth, head: &HeadFrame) {
    let chart = net::TEETH;
    for (k, many) in own.many.into_iter().enumerate() {
        let upper = k == 0;
        let lip: Vec<usize> = woven.lip(upper).into_iter().map(usize::from).collect();
        let far: Vec<f32> = lip
            .windows(2)
            .scan(0.0, |sum, pair| {
                *sum += net.points[pair[0]].at.distance(net.points[pair[1]].at);
                Some(*sum)
            })
            .collect();
        let whole = far.last().copied().unwrap_or(0.0);
        let down = head.up() * if upper { -1.0 } else { 1.0 };
        for tooth in 0..many {
            // From the corner of the mouth to its front, the lower between the
            // upper ones.
            let share = (f32::from(tooth) + if upper { 0.75 } else { 0.3 }) / f32::from(many);
            let to = whole * (0.12 + 0.84 * share);
            let i = far
                .iter()
                .take_while(|&&far| far < to)
                .count()
                .min(far.len() - 1);
            let from = if i == 0 { 0.0 } else { far[i - 1] };
            let on = ((to - from) / (far[i] - from).max(1e-5)).clamp(0.0, 1.0);
            let (a, b) = (net.points[lip[i]], net.points[lip[i + 1]]);
            let out = net.normals[lip[i]].lerp(net.normals[lip[i + 1]], on);
            let out = (out - down * out.dot(down)).normalize_or(Vec3::X);
            // Fangs before, and lower ones toward the corner.
            let place = (share * 2.6).fract();
            let size = own.long * head.long() * (0.55 + 0.45 * ease(0.3, 0.9, place));
            let size = size * (0.6 + 0.4 * ease(0.0, 0.5, share));
            let wide = size * 0.24;
            let root = a.at.lerp(b.at, on) - down * wide * 0.6 - out * wide * 0.55;
            let along = down.cross(out).normalize_or(Vec3::Z);
            let mut before: Option<Vec<u32>> = None;
            for t in [0.0f32, 0.5, 1.0] {
                let r = wide * (1.0 - t).max(0.02).det_powf(0.8);
                let middle =
                    root + down * (size * t) + out * (wide * 0.9 * (1.0 - (1.0 - t) * (1.0 - t)));
                let points: Vec<u16> = (0..4)
                    .map(|k| {
                        let (sin, cos) = det::sin_cos(k as f32 * std::f32::consts::FRAC_PI_2);
                        net.point(Point {
                            at: middle + (out * cos + along * sin) * r,
                            part: Part::Tooth,
                            on: Vec3::new(t, 0.0, 0.0),
                            ..a
                        })
                    })
                    .collect();
                let row: Vec<u32> = (0..=4)
                    .map(|k| net.corner(points[k % 4], chart.at(k as f32 / 4.0, t)))
                    .collect();
                if let Some(before) = &before {
                    for k in 1..row.len() {
                        let turn = (k as f32 - 0.5) * std::f32::consts::FRAC_PI_2;
                        let (sin, cos) = det::sin_cos(turn);
                        let facing = out * cos + along * sin;
                        net.facing([before[k - 1], before[k], row[k]], facing);
                        net.facing([before[k - 1], row[k], row[k - 1]], facing);
                    }
                }
                before = Some(row);
            }
        }
    }
}

/// A flat blade at the tail's end, `size` withers' heights long.
pub(super) fn blade(net: &mut Net, woven: &Woven, size: f32) {
    let Some(tip) = woven.seat(net, 0.04, 0.0) else {
        return;
    };
    let back = -tip.ahead;
    let up = back.cross(Vec3::X).normalize_or(Vec3::Y);
    let up = if up.y < 0.0 { -up } else { up };
    let chart = net::SHIELDS;
    // How far along it is how wide: barbs that point forward, and a long point.
    // It begins in a point too, within the tail, so nobody looks into it.
    const ROWS: [[f32; 3]; 7] = [
        [-0.10, 0.0, 0.0],
        [0.0, 0.05, 0.055],
        [0.16, 0.12, 0.060],
        [0.24, 0.42, 0.055],
        [0.46, 0.30, 0.045],
        [0.74, 0.13, 0.030],
        [1.0, 0.0, 0.004],
    ];
    for over in [1.0f32, -1.0] {
        let mut before: Option<[u32; 2]> = None;
        for [t, wide, thick] in ROWS {
            let barb = if wide > 0.4 { -0.14 } else { 0.0 };
            let row = [0.0, 1.0].map(|across| {
                let at = tip.at * Vec3::new(0.0, 1.0, 1.0)
                    + back * (size * (t + barb * across))
                    + Vec3::X * (size * wide * across)
                    + up * (over * size * thick * (1.0 - across));
                let point = net.point(Point {
                    at,
                    hold: tip.hold,
                    part: Part::Shield,
                    on: Vec3::new(0.25 + 0.75 * across.max(t * 0.6), across, 0.4),
                    lay: Vec2::ZERO,
                    kin: tip.kin,
                });
                net.corner(point, chart.at(0.5 + 0.5 * across, 1.0 - t))
            });
            if let Some(before) = before {
                // Cut this way about, for a barb reaches ahead of the row before it.
                net.facing([before[0], before[1], row[0]], up * over);
                net.facing([before[1], row[1], row[0]], up * over);
            }
            before = Some(row);
        }
    }
}
