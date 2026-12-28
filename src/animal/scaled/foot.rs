//! Feet with long toes and claws.

use glam::{Vec2, Vec3};

use super::body::{Ankle, Kin, ease};
use super::net::{self, Net, Part, Point, by_one, mixed};
use crate::det::{self, DetMath};

/// How a kind's toes stand, before and behind alike but for how many.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toes {
    /// How many it has on a fore foot and on a hind one.
    pub many: [u8; 2],
    /// How long the longest is, in half widths of the foot.
    pub long: f32,
    /// How thick they are, in the same.
    pub thick: f32,
    /// How far they spread to each side, in degrees.
    pub spread: f32,
    /// How far the whole foot is turned outward, in degrees.
    pub turned: f32,
    /// How long the claws are, in half widths of the foot.
    pub claw: f32,
    /// How broad the end of a toe is against the rest: a gecko's sticks.
    pub pad: f32,
    /// How high the toes are arched over the ground: a lizard's lie flat, a
    /// dragon's stand on their ends.
    pub arch: f32,
    /// How much longer the outer toes are than the inner: a lizard's fourth.
    pub outer: f32,
}

const SIDES: usize = 6;

/// Weaves the left foot of a leg.
pub(super) fn weave(net: &mut Net, ankle: &Ankle, size: f32, toes: &Toes, kin: &Kin) {
    let Ankle {
        at, radius, joint, ..
    } = *ankle;
    let fore = if ankle.fore { 1.0 } else { 0.0 };
    let many = ankle.ring.len();
    let hold = by_one(joint);
    let chart = net::LEGS[usize::from(ankle.fore)];
    let put = |net: &mut Net, place: Vec3, part: Part, on: Vec3, lay: Vec2| {
        net.point(Point {
            at: place,
            hold,
            part,
            on,
            lay,
            kin: kin.foot(ankle.fore, place),
        })
    };
    // The heel and the ball: the leg goes on into a low round cushion.
    let ball = size * 0.62;
    let (sin, cos) = det::sin_cos(toes.turned.to_radians());
    let ahead = Vec3::new(sin, 0.0, cos);
    let aside = Vec3::new(cos, 0.0, -sin);
    let centre = Vec3::new(at.x, 0.0, at.z);
    let from: Vec<Vec3> = ankle
        .ring
        .iter()
        .map(|&k| net.points[usize::from(k)].at)
        .collect();
    // What is before and what behind is told from the ring's own middle.
    let hub = from.iter().sum::<Vec3>() / many as f32;
    let mut before = ankle.corners.clone();
    let high = at.y;
    // How far down the leg each ring is, by the skin itself.
    let mut lay = ankle.lay;
    let mut last = from.clone();
    for (row, (up, wide, share)) in [(0.62, 0.90, 0.6), (0.20, 1.0, 1.0), (0.0, 0.72, 1.0)]
        .into_iter()
        .enumerate()
    {
        let places: Vec<Vec3> = from
            .iter()
            .map(|own| {
                let off = Vec3::new(own.x - hub.x, 0.0, own.z - hub.z).normalize_or(ahead);
                let round = off * (radius + (ball * wide - radius) * share);
                // Longer before the leg than behind it.
                let round = round + ahead * (round.dot(ahead) * 0.25 + ball * 0.18 * share);
                centre + round + Vec3::Y * high * up
            })
            .collect();
        let run = places.iter().zip(&last).map(|(a, b)| a.distance(*b));
        lay += run.sum::<f32>() / many as f32;
        last.clone_from(&places);
        let ring: Vec<u16> = places
            .iter()
            .enumerate()
            .map(|(i, &place)| {
                let turn = i as f32 / many as f32;
                let point = put(
                    net,
                    place,
                    Part::Leg,
                    Vec3::new(2.0, turn, fore),
                    Vec2::new(lay, turn * ball * std::f32::consts::TAU),
                );
                if row == 0 {
                    // The ankle bends over three rings and not in one.
                    let above = net.points[usize::from(ankle.ring[i])].hold;
                    net.points[usize::from(point)].hold = mixed(&above, &hold, 0.72);
                }
                point
            })
            .collect();
        let next: Vec<u32> = (0..=many)
            .map(|i| {
                net.corner(
                    ring[i % many],
                    chart.at(
                        net::ANKLE + (1.0 - net::ANKLE) * (1.0 - up),
                        i as f32 / many as f32,
                    ),
                )
            })
            .collect();
        net.strip(&before, &next);
        before = next;
    }
    let under = put(
        net,
        centre + ahead * ball * 0.18,
        Part::Leg,
        Vec3::new(2.0, 0.0, fore),
        Vec2::new(lay + ball, 0.0),
    );
    let hub = net.corner(under, chart.at(1.0, 0.5));
    for i in 0..many {
        net.triangle([before[i], before[i + 1], hub]);
    }

    let count = usize::from(toes.many[usize::from(!ankle.fore)]);
    for toe in 0..count {
        // From the inner toe to the outer.
        let across = if count > 1 {
            toe as f32 / (count - 1) as f32 * 2.0 - 1.0
        } else {
            0.0
        };
        let turn = (across * toes.spread).to_radians();
        let (sin, cos) = det::sin_cos(turn);
        let way = ahead * cos + aside * sin;
        // The middle ones are the longest, or the last but one.
        let peak = 0.55 * toes.outer;
        let off = (across - peak).abs();
        let long =
            size * toes.long * (1.0 - 0.34 * off * off) * if ankle.fore { 0.88 } else { 1.0 };
        let thick = size * toes.thick;
        let root = centre + aside * (across * ball * 0.62) + way * ball * 0.35;
        let arch = toes.arch * long;
        let line = |t: f32| {
            let up = thick * (1.05 - 0.30 * t) + arch * 4.0 * t * (1.0 - t) * (1.15 - 0.45 * t);
            root + way * long * t + Vec3::Y * up
        };
        let mut before: Option<Vec<u32>> = None;
        // Toes and claws are painted once for a fore foot and once for a hind one.
        let own = net::TOES.part(toe + if ankle.fore { 5 } else { 0 }, 10);
        const ROWS: [f32; 5] = [0.0, 0.30, 0.55, 0.80, 1.0];
        let ring = |net: &mut Net, at: Vec3, run: Vec3, wide: [f32; 2], t: f32, part: Part| {
            let side = Vec3::Y.cross(run).normalize_or(aside);
            let up = run.cross(side);
            let points: Vec<u16> = (0..SIDES)
                .map(|k| {
                    let turn = std::f32::consts::TAU * (k as f32 + 0.5) / SIDES as f32;
                    let (sin, cos) = det::sin_cos(turn);
                    let mut place = at + side * (sin * wide[0]) + up * (cos * wide[1]);
                    place.y = place.y.max(0.0);
                    let round = (turn / std::f32::consts::PI - 1.0).abs();
                    let on = Vec3::new(t, 1.0 - round, fore);
                    put(net, place, part, on, Vec2::new(t * long, turn * wide[0]))
                })
                .collect();
            let chart = if part == Part::Claw { net::CLAWS } else { own };
            (0..=SIDES)
                .map(|k| net.corner(points[k % SIDES], chart.at(k as f32 / SIDES as f32, t)))
                .collect::<Vec<u32>>()
        };
        for t in ROWS {
            let run = (line(t + 0.05) - line(t - 0.05)).normalize_or(way);
            let knuckle = 1.0 + 0.16 * ease(0.12, 0.0, (t - 0.55).abs());
            let end = 1.0 + (toes.pad - 1.0) * ease(0.5, 0.9, t);
            let wide = thick * (1.0 - 0.30 * t) * knuckle;
            let next = ring(
                net,
                line(t),
                run,
                [wide * end, wide * (0.92 / end.max(1.0))],
                t,
                Part::Toe,
            );
            if let Some(before) = &before {
                net.strip(&next, before);
            } else {
                // Its near end, which a thin heel lets one see.
                let inner = put(net, line(t), Part::Toe, Vec3::new(t, 0.5, fore), Vec2::ZERO);
                let hub = net.corner(inner, own.at(0.5, t));
                for k in 0..SIDES {
                    net.triangle([next[k], next[k + 1], hub]);
                }
            }
            before = Some(next);
        }
        let Some(edge) = before else { continue };
        // The claw, or the round end of a toe that has none.
        let tip = line(1.0);
        let run = (line(1.0) - line(0.92)).normalize_or(way);
        let claw = size * toes.claw;
        let r = thick * 0.60;
        let bent = |t: f32| {
            let on = tip + (way * 0.96 + Vec3::Y * 0.28) * claw * t - Vec3::Y * claw * 0.62 * t * t;
            on + run * r * 0.15
        };
        let points: Vec<u16> = edge.iter().map(|&k| net.of(k)).collect();
        let mut before: Vec<u32> = points
            .iter()
            .enumerate()
            .map(|(k, &point)| net.corner(point, net::CLAWS.at(k as f32 / SIDES as f32, 0.0)))
            .collect();
        for t in [0.12f32, 0.55] {
            let run = (bent(t + 0.05) - bent(t - 0.05)).normalize_or(way);
            let wide = r * (1.0 - t).det_powf(0.7) * if t < 0.2 { 1.05 } else { 0.95 };
            let mut at = bent(t);
            at.y = at.y.max(wide * 0.6);
            let next = ring(net, at, run, [wide * 0.8, wide], t, Part::Claw);
            net.strip(&next, &before);
            before = next;
        }
        let mut end = bent(1.0);
        end.y = end.y.max(0.002);
        let point = put(net, end, Part::Claw, Vec3::new(1.0, 0.0, fore), Vec2::ZERO);
        let hub = net.corner(point, net::CLAWS.at(0.5, 1.0));
        for k in 0..SIDES {
            net.triangle([before[k + 1], before[k], hub]);
        }
    }
}
