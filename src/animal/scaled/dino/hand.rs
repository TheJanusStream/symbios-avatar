//! Hands: what an arm ends in that carries no weight, a palm and long curved
//! fingers with claws.
//!
//! The palms face each other, as a hunter's did that held on to what it caught, and
//! never the ground.

use glam::{Vec2, Vec3};

use super::super::body::{Ankle, Kin, ease};
use super::super::net::{self, Net, Part, Point, by_one, mixed};
use crate::det::{self, DetMath};

/// How a kind's hands are made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hand {
    /// How many fingers it has.
    pub many: u8,
    /// How long the longest is, in withers' heights.
    pub long: f32,
    /// How thick a finger is at its root, in the same.
    pub thick: f32,
    /// How far the fingers spread to each side, in degrees.
    pub spread: f32,
    /// How far a finger curls from its root to its end, in degrees.
    pub curl: f32,
    /// How long a claw is, in withers' heights.
    pub claw: f32,
}

const SIDES: usize = 6;

/// Weaves the left hand of an arm whose last bone runs `along`.
pub(in super::super) fn weave(net: &mut Net, wrist: &Ankle, along: Vec3, hand: &Hand, kin: &Kin) {
    let hold = by_one(wrist.joint);
    let chart = net::LEGS[1];
    let many = wrist.ring.len();
    // Along the arm, toward the other hand, and from the first finger to the last.
    let ahead = along.normalize_or(Vec3::NEG_Y);
    let palm = (Vec3::NEG_X + ahead * ahead.x).normalize_or(Vec3::NEG_X);
    let across = ahead.cross(palm);
    let put = |net: &mut Net, place: Vec3, part: Part, on: Vec3, lay: Vec2| {
        net.point(Point {
            at: place,
            hold,
            part,
            on,
            lay,
            kin: kin.foot(true, place),
        })
    };
    let broad = (hand.thick * f32::from(hand.many) * 0.62).max(wrist.radius);
    let from: Vec<Vec3> = wrist
        .ring
        .iter()
        .map(|&k| net.points[usize::from(k)].at)
        .collect();
    let hub = from.iter().sum::<Vec3>() / many as f32;
    let deep = hand.thick * 1.5;
    let mut before = wrist.corners.clone();
    let mut lay = wrist.lay;
    for (row, (far, share)) in [(0.45f32, 0.6f32), (1.0, 1.0), (1.35, 0.72)]
        .into_iter()
        .enumerate()
    {
        lay += deep * 0.45;
        let ring: Vec<u16> = from
            .iter()
            .enumerate()
            .map(|(i, own)| {
                let off = *own - hub;
                let round = Vec2::new(off.dot(across), off.dot(palm)).normalize_or(Vec2::X);
                let wide = wrist.radius + (broad - wrist.radius) * share;
                let flat = wrist.radius + (hand.thick * 0.80 - wrist.radius) * share;
                let place = hub
                    + across * (round.x * wide)
                    + palm * (round.y * flat)
                    + ahead * (deep * far);
                let turn = i as f32 / many as f32;
                let point = put(
                    net,
                    place,
                    Part::Leg,
                    Vec3::new(2.0, turn, 1.0),
                    Vec2::new(lay, turn * broad * std::f32::consts::TAU),
                );
                if row == 0 {
                    let above = net.points[usize::from(wrist.ring[i])].hold;
                    net.points[usize::from(point)].hold = mixed(&above, &hold, 0.72);
                }
                point
            })
            .collect();
        let down = net::ANKLE + (1.0 - net::ANKLE) * (0.3 + 0.35 * row as f32);
        let next: Vec<u32> = (0..=many)
            .map(|i| net.corner(ring[i % many], chart.at(down, i as f32 / many as f32)))
            .collect();
        net.strip(&before, &next);
        before = next;
    }
    let end = put(
        net,
        hub + ahead * (deep * 1.45),
        Part::Leg,
        Vec3::new(2.0, 0.0, 1.0),
        Vec2::new(lay, 0.0),
    );
    let end = net.corner(end, chart.at(1.0, 0.5));
    for i in 0..many {
        net.triangle([before[i], before[i + 1], end]);
    }

    let count = usize::from(hand.many);
    for finger in 0..count {
        let side = if count > 1 {
            finger as f32 / (count - 1) as f32 * 2.0 - 1.0
        } else {
            0.0
        };
        let (sin, cos) = det::sin_cos((side * hand.spread).to_radians());
        let one = Finger {
            root: hub + ahead * (deep * 0.85) + across * (side * broad * 0.62),
            way: (ahead * cos + across * sin).normalize_or(ahead),
            inward: palm,
            long: hand.long * (1.0 - 0.18 * side * side - 0.06 * side),
            thick: hand.thick,
            curl: hand.curl,
            claw: hand.claw,
            bends: 0.55,
        };
        weave_finger(
            net,
            &one,
            wrist.joint,
            net::TOES.part(finger + 5, 10),
            &|at| kin.foot(true, at),
        );
    }
}

/// One finger, and the claw it ends in.
struct Finger {
    root: Vec3,
    /// Which way it sets off, and to which side it curls.
    way: Vec3,
    inward: Vec3,
    long: f32,
    thick: f32,
    /// In degrees.
    curl: f32,
    claw: f32,
    /// How far the claw bends on over its length.
    bends: f32,
}

/// The raised claw on the inner toe of a raptor's left foot, `size` withers' heights
/// long: it stands off the ground on a toe that is drawn back.
pub(in super::super) fn sickle(net: &mut Net, ankle: &Ankle, size: f32, kin: &Kin) {
    let one = Finger {
        root: ankle.at
            + Vec3::new(
                -ankle.radius * 0.40,
                -ankle.radius * 0.10,
                ankle.radius * 0.45,
            ),
        way: Vec3::new(-0.14, 0.94, 0.32).normalize(),
        inward: Vec3::new(0.0, -0.32, 0.94),
        long: size * 0.95,
        thick: size * 0.36,
        curl: 48.0,
        claw: size,
        bends: 0.62,
    };
    weave_finger(net, &one, ankle.joint, net::TOES.part(9, 10), &|at| {
        kin.foot(false, at)
    });
}

fn weave_finger(
    net: &mut Net,
    finger: &Finger,
    joint: usize,
    own: net::Chart,
    kin: &dyn Fn(Vec3) -> Vec3,
) {
    let hold = by_one(joint);
    let Finger {
        root,
        way,
        inward: palm,
        long,
        thick,
        claw,
        bends,
        ..
    } = *finger;
    let across = way.cross(palm).normalize_or(Vec3::X);
    let put = |net: &mut Net, place: Vec3, part: Part, on: Vec3, lay: Vec2| {
        net.point(Point {
            at: place,
            hold,
            part,
            on,
            lay,
            kin: kin(place),
        })
    };
    let curl = finger.curl.to_radians().max(0.05);
    // A piece of a circle toward the palm, and the claw goes on along it.
    let line = |t: f32| {
        let (sin, cos) = det::sin_cos(curl * t);
        root + (way * sin + palm * (1.0 - cos)) * (long / curl)
    };
    let run = |t: f32| {
        let (sin, cos) = det::sin_cos(curl * t);
        way * cos + palm * sin
    };
    let ring = |net: &mut Net, at: Vec3, run: Vec3, wide: f32, t: f32, part: Part| {
        let side = -across;
        let up = side.cross(run);
        let points: Vec<u16> = (0..SIDES)
            .map(|k| {
                let turn = std::f32::consts::TAU * (k as f32 + 0.5) / SIDES as f32;
                let (sin, cos) = det::sin_cos(turn);
                let round = (turn / std::f32::consts::PI - 1.0).abs();
                put(
                    net,
                    at + side * (sin * wide * 0.88) + up * (cos * wide),
                    part,
                    Vec3::new(t, 1.0 - round, 1.0),
                    Vec2::new(t * long, turn * wide),
                )
            })
            .collect();
        let chart = if part == Part::Claw { net::CLAWS } else { own };
        (0..=SIDES)
            .map(|k| net.corner(points[k % SIDES], chart.at(k as f32 / SIDES as f32, t)))
            .collect::<Vec<u32>>()
    };
    let strip = |net: &mut Net, before: &[u32], next: &[u32]| {
        // From the middle of the piece, which may bend sharply.
        let rings = before[..SIDES].iter().chain(&next[..SIDES]);
        let middle = rings.map(|&corner| net.place(corner)).sum::<Vec3>() / (2 * SIDES) as f32;
        for k in 0..SIDES {
            let at = |net: &Net, corner: u32| net.points[usize::from(net.of(corner))].at;
            let out = (at(net, before[k]) + at(net, next[k + 1])) * 0.5 - middle;
            net.facing([before[k], before[k + 1], next[k + 1]], out);
            net.facing([before[k], next[k + 1], next[k]], out);
        }
    };
    let mut before: Option<Vec<u32>> = None;
    for t in [0.0f32, 0.34, 0.62, 1.0] {
        let knuckle = 1.0 + 0.14 * ease(0.16, 0.0, (t - 0.62).abs());
        let wide = thick * 0.5 * (1.0 - 0.28 * t) * knuckle;
        let next = ring(net, line(t), run(t), wide, t, Part::Toe);
        if let Some(before) = &before {
            strip(net, before, &next);
        }
        before = Some(next);
    }
    let Some(edge) = before else { return };
    // The claw, bent on past the finger's end.
    let (tip, last) = (line(1.0), run(1.0));
    let inward = (palm - last * palm.dot(last)).normalize_or(palm);
    let bent = |t: f32| tip + (last * t + inward * (bends * t * t)) * claw;
    let mut before: Vec<u32> = (0..=SIDES)
        .map(|k| {
            let point = net.of(edge[k]);
            net.corner(point, net::CLAWS.at(k as f32 / SIDES as f32, 0.0))
        })
        .collect();
    for t in [0.14f32, 0.55] {
        let wide = thick * 0.40 * (1.0 - t).det_powf(0.7);
        let run = (bent(t + 0.05) - bent(t - 0.05)).normalize_or(last);
        let next = ring(net, bent(t), run, wide, t, Part::Claw);
        strip(net, &before, &next);
        before = next;
    }
    let end = put(
        net,
        bent(1.0),
        Part::Claw,
        Vec3::new(1.0, 0.0, 1.0),
        Vec2::ZERO,
    );
    let end = net.corner(end, net::CLAWS.at(0.5, 1.0));
    for k in 0..SIDES {
        let at = |net: &Net, corner: u32| net.points[usize::from(net.of(corner))].at;
        let out = (at(net, before[k]) + at(net, before[k + 1])) * 0.5 - bent(0.55);
        net.facing([before[k], before[k + 1], end], out);
    }
}
