//! The club at the end of an ankylosaurus's tail: two great knobs of bone side by
//! side and two small ones behind, grown into one.

use glam::{Vec2, Vec3};

use super::super::body::Woven;
use super::super::net::{Net, Part, Point};
use crate::det;

/// How far along it is how wide and how high, against its length.
const OUTLINE: [[f32; 3]; 9] = [
    [0.0, 0.10, 0.09],
    [0.10, 0.30, 0.17],
    [0.24, 0.49, 0.235],
    [0.40, 0.56, 0.25],
    [0.56, 0.49, 0.235],
    [0.70, 0.36, 0.20],
    [0.82, 0.31, 0.18],
    [0.93, 0.20, 0.12],
    [1.0, 0.03, 0.02],
];
const ROUND: usize = 12;

/// Weaves the left half, `long` withers' heights long.
pub(super) fn weave(net: &mut Net, woven: &Woven, long: f32) {
    let Some(tip) = woven.seat(net, 0.05, 0.0) else {
        return;
    };
    let back = -tip.ahead;
    let up = (Vec3::Y - back * back.y).normalize_or(Vec3::Y);
    let middle = tip.at * Vec3::new(0.0, 1.0, 1.0) - up * (0.09 * long);
    let mut before: Option<Vec<u32>> = None;
    for [t, wide, high] in OUTLINE {
        let at = middle + back * (long * (t - 0.12));
        let row: Vec<u32> = (0..=ROUND)
            .map(|k| {
                let share = k as f32 / ROUND as f32;
                let (sin, cos) = det::sin_cos(share * std::f32::consts::PI);
                // A furrow between the two knobs.
                let waist = 1.0 - 0.22 * (1.0 - sin) * (1.0 - sin);
                let mut place = at + up * (cos * high * waist * long);
                place.x = sin * wide * long;
                // Never into the ground, however low the tail is carried.
                place.y = place.y.max(0.02);
                if k == 0 || k == ROUND {
                    place.x = 0.0;
                }
                let point = net.point(Point {
                    at: place,
                    hold: tip.hold,
                    part: Part::Shield,
                    on: Vec3::new(0.25 + 0.75 * sin * (1.0 - (2.0 * t - 1.0).abs()), t, 0.3),
                    lay: Vec2::ZERO,
                    kin: tip.kin,
                });
                net.corner(point, net.shields.at(t, share))
            })
            .collect();
        if let Some(before) = &before {
            for k in 1..row.len() {
                let turn = (k as f32 - 0.5) / ROUND as f32 * std::f32::consts::PI;
                let (sin, cos) = det::sin_cos(turn);
                let out = Vec3::X * sin + up * cos + back * (t - 0.45);
                net.facing([before[k - 1], before[k], row[k]], out);
                net.facing([before[k - 1], row[k], row[k - 1]], out);
            }
        }
        before = Some(row);
    }
}
