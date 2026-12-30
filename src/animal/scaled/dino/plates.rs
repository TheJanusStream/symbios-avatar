//! The plates of a stegosaurus: leaves of bone that stand on edge along the back,
//! those of one side between those of the other.

use glam::{Vec2, Vec3};

use super::super::body::{Seat, Woven};
use super::super::net::{Net, Part, Point};
use crate::det;
use crate::human::extras::make::chance;

/// Two rows of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plates {
    /// Where each of the left row stands along the body, how high it is and how
    /// long, in withers' heights.
    pub at: &'static [[f32; 3]],
    /// How far round from the back they stand, in half girths.
    pub round: f32,
    /// How far the right row stands behind the left one, in shares of the way from
    /// one to the next.
    pub behind: f32,
    /// How far each leans outward and back, in degrees.
    pub lean: [f32; 2],
    /// How thick each is at its foot, against its length.
    pub thick: f32,
}

/// The outline: how far up, how wide there, and how far its middle has gone back.
const OUTLINE: [[f32; 3]; 7] = [
    [0.0, 0.62, 0.0],
    [0.16, 0.86, 0.0],
    [0.36, 1.0, 0.02],
    [0.56, 0.86, 0.05],
    [0.76, 0.54, 0.09],
    [0.92, 0.20, 0.13],
    [1.0, 0.03, 0.15],
];

pub(super) fn weave(net: &mut Net, woven: &Woven, own: &Plates, grown: f32) {
    let last = own.at.len() - 1;
    for (k, &[way, high, long]) in own.at.iter().enumerate() {
        let near = own.at[if k < last { k + 1 } else { k - 1 }][0];
        let step = (near - way).abs() * own.behind;
        let seats = [way, way - step].map(|way| woven.seat(net, way, own.round));
        let [Some(left), Some(right)] = seats else {
            continue;
        };
        let size = [high, long].map(|own| own * grown * (1.0 + 0.08 * (chance(k + 3) - 0.5)));
        plate(net, own, [&left, &right], size, chance(k + 11));
    }
}

/// One of the left row, and where its twin of the right one stands.
fn plate(net: &mut Net, own: &Plates, seats: [&Seat; 2], [high, long]: [f32; 2], number: f32) {
    let chart = net.shields;
    let [lean, back] = own.lean.map(f32::to_radians);
    let (sin, cos) = det::sin_cos(lean);
    let (aft, up_by) = det::sin_cos(back);
    let frame = |seat: &Seat| {
        let ahead = seat.ahead;
        // Up is away from the line of the back, not away from the flank's skin.
        let up = (Vec3::Y - ahead * ahead.y).normalize_or(Vec3::Y);
        let side = Vec3::X;
        let up = up * cos + side * sin;
        let side = side * cos - Vec3::Y * sin;
        let up = up * up_by - ahead * aft;
        (seat.at, ahead, up, side)
    };
    let frames = seats.map(frame);
    let thick = own.thick * long;
    let mut before: Option<Vec<u32>> = None;
    for [t, wide, gone] in OUTLINE {
        // Its foot lies in the skin.
        let rise = high * t - 0.05 * (1.0 - t).powi(3);
        let around: [f32; 7] = [0.0, 0.25, 0.5, 1.0, 1.5, 1.75, 2.0];
        let mut first = None;
        let row: Vec<u32> = around
            .iter()
            .enumerate()
            .map(|(i, &turn)| {
                let across = if turn <= 1.0 {
                    1.0 - 2.0 * turn
                } else {
                    2.0 * turn - 3.0
                };
                let sign = if turn <= 1.0 { 1.0 } else { -1.0 };
                let bulge = (1.0 - across * across).max(0.0) * (1.0 - 0.55 * t) + 0.0;
                let place = |(at, ahead, up, side): (Vec3, Vec3, Vec3, Vec3)| {
                    at + up * rise
                        + ahead * (0.5 * long * wide * across - gone * high)
                        + side * (sign * bulge * thick * 0.5 * wide.max(0.3))
                };
                let point = match first {
                    Some(first) if i + 1 == around.len() => first,
                    _ => {
                        let point = net.point(Point {
                            at: place(frames[0]),
                            hold: seats[0].hold,
                            part: Part::Shield,
                            on: Vec3::new(t, across, number),
                            lay: Vec2::ZERO,
                            kin: seats[0].kin,
                        });
                        // The right one is not across from it but between two.
                        let twin = place(frames[1]);
                        net.twins
                            .push((point, Vec3::new(-twin.x, twin.y, twin.z), seats[1].hold));
                        point
                    }
                };
                first.get_or_insert(point);
                net.corner(point, chart.at(0.5 + 0.5 * across, 1.0 - t))
            })
            .collect();
        if let Some(before) = &before {
            for k in 1..row.len() {
                let side = frames[0].3 * if around[k] <= 1.0 { 1.0 } else { -1.0 };
                net.facing([before[k - 1], before[k], row[k]], side);
                net.facing([before[k - 1], row[k], row[k - 1]], side);
            }
        }
        before = Some(row);
    }
}
