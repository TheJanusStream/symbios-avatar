//! The armour of an ankylosaurus: ovals of bone that lie in the skin in rows, each
//! a low dome with a keel that rises toward its rear end.

use glam::{Vec2, Vec3};

use super::super::body::{Woven, ease};
use super::super::net::{Net, Part, Point};
use crate::det::{self, DetMath};
use crate::human::extras::make::chance;

/// One row on either side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scutes {
    /// How far round from the back it runs, in half girths.
    pub round: f32,
    /// From where along the body, in way numbers.
    pub from: f32,
    /// Where it ends.
    pub to: f32,
    /// How many there are.
    pub many: u8,
    /// How long the largest is, in withers' heights: they are smaller toward the
    /// ends of the row, where the body is.
    pub long: f32,
    /// How broad each is, against its length.
    pub wide: f32,
    /// How high its keel stands, against its length.
    pub high: f32,
}

const SIDES: usize = 9;
/// How far out each ring lies and how high it stands.
const RINGS: [[f32; 2]; 3] = [[1.0, -0.18], [0.80, 0.42], [0.42, 0.86]];

/// Weaves the left row.
pub(super) fn weave(net: &mut Net, woven: &Woven, own: &Scutes, grown: f32, row: usize) {
    let chart = net.shields;
    for k in 0..usize::from(own.many) {
        let share = (k as f32 + 0.5) / f32::from(own.many);
        let way = own.from + (own.to - own.from) * share;
        let Some(seat) = woven.seat(net, way, own.round) else {
            continue;
        };
        let number = chance(row * 31 + k);
        // On the tail as small as the tail, on the neck half as large.
        let size = ease(-0.2, 1.1, way) * (1.0 - 0.45 * ease(2.0, 2.9, way));
        let long = own.long * grown * size * (0.92 + 0.16 * number);
        let side = seat.ahead.cross(seat.out).normalize_or(Vec3::X);
        let at = |along: f32, across: f32, up: f32| {
            seat.at
                + seat.ahead * (along * long * 0.5)
                + side * (across * long * own.wide * 0.5)
                + seat.out * (up * long * own.high)
        };
        let put = |net: &mut Net, place: Vec3, on: Vec3, uv: Vec2| {
            let point = net.point(Point {
                at: place,
                hold: seat.hold,
                part: Part::Shield,
                on,
                lay: Vec2::ZERO,
                kin: seat.kin,
            });
            net.corner(point, uv)
        };
        let mut before: Option<Vec<u32>> = None;
        for [out, up] in RINGS {
            let points: Vec<(f32, f32)> = (0..SIDES)
                .map(|i| {
                    let turn = i as f32 / SIDES as f32 * std::f32::consts::TAU;
                    let (sin, cos) = det::sin_cos(turn);
                    // The top of it lies toward its rear end.
                    (cos * out - 0.34 * (1.0 - out), sin * out)
                })
                .collect();
            let row: Vec<u32> = points
                .iter()
                .enumerate()
                .map(|(i, &(along, across))| {
                    // The keel: what lies near the middle line stands higher.
                    let keel = 1.0 - across.abs().det_powf(0.8) * 0.45;
                    let turn = i as f32 / SIDES as f32;
                    let place = at(along, across, up * if up > 0.0 { keel } else { 1.0 });
                    let high = (1.0 - out).max(0.0) * 1.2;
                    let on = Vec3::new(high, turn * 2.0 - 1.0, number);
                    put(net, place, on, chart.at(turn, 1.0 - high.min(1.0)))
                })
                .collect();
            if let Some(before) = &before {
                for i in 0..SIDES {
                    let next = (i + 1) % SIDES;
                    let (along, across) = points[i];
                    let out = seat.out + (seat.ahead * along + side * across) * 0.8;
                    net.facing([before[i], before[next], row[next]], out);
                    net.facing([before[i], row[next], row[i]], out);
                }
            }
            before = Some(row);
        }
        let top = put(
            net,
            at(-0.34, 0.0, 1.0),
            Vec3::new(1.0, 0.0, number),
            chart.at(0.5, 0.0),
        );
        if let Some(before) = before {
            for i in 0..SIDES {
                net.facing([before[i], before[(i + 1) % SIDES], top], seat.out);
            }
        }
    }
}
