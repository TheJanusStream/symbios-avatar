//! The sail of a spinosaurus: skin between spines of bone, one sheet along the
//! back that bends with it.

use glam::{Vec2, Vec3};

use super::super::body::Woven;
use super::super::net::{Net, Part, Point};

/// One sail.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sail {
    /// How high it is along the body, in withers' heights: way numbers from the
    /// tail forward, and the height there.
    pub high: &'static [[f32; 2]],
    /// How far its spines lean back at its rear end and ahead at its front, against
    /// their height.
    pub fans: f32,
    /// How thick it is at its foot, in withers' heights.
    pub thick: f32,
}

/// How many spines it has.
const SPINES: usize = 25;
/// How far up its rows lie.
const ROWS: [f32; 6] = [0.0, 0.16, 0.40, 0.66, 0.88, 1.0];

/// How high the outline is at `way`, in soft bends through its places.
fn height(high: &[[f32; 2]], way: f32) -> f32 {
    let last = high.len() - 1;
    let k = (1..last).take_while(|&k| high[k][0] <= way).count();
    let ([a, from], [b, to]) = (high[k], high[(k + 1).min(last)]);
    let t = ((way - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
    from + (to - from) * t * t * (3.0 - 2.0 * t)
}

/// Weaves the left side of it.
pub(super) fn weave(net: &mut Net, woven: &Woven, own: &Sail, grown: f32) {
    let ([first, _], [last, _]) = (own.high[0], own.high[own.high.len() - 1]);
    let chart = net.shields;
    let mut before: Option<Vec<u32>> = None;
    for k in 0..SPINES {
        let along = k as f32 / (SPINES - 1) as f32;
        let way = first + (last - first) * along;
        let Some(seat) = woven.seat(net, way, 0.0) else {
            continue;
        };
        let high = height(own.high, way) * grown;
        let up = (seat.out + seat.ahead * (own.fans * (2.0 * along - 1.0))).normalize_or(Vec3::Y);
        // The skin sinks in between two spines, and the edge with it.
        let spine = k % 2 == 0;
        let row: Vec<u32> = ROWS
            .iter()
            .enumerate()
            .map(|(i, &t)| {
                let sunk = if spine { 0.0 } else { 0.012 * high * t };
                let mut at = seat.at - seat.out * (0.02 * (1.0 - t)) + up * (high * t - sunk);
                let thick = own.thick * (1.0 - 0.75 * t) * if spine { 1.0 } else { 0.45 };
                at.x = if i + 1 == ROWS.len() { 0.0 } else { thick };
                let point = net.point(Point {
                    at,
                    hold: seat.hold,
                    part: Part::Shield,
                    on: Vec3::new(t, along * 5.0, 0.4),
                    lay: Vec2::ZERO,
                    kin: seat.kin,
                });
                net.corner(point, chart.at(0.01 + 0.98 * along, 1.0 - t))
            })
            .collect();
        if let Some(before) = &before {
            for i in 1..ROWS.len() {
                net.facing([before[i - 1], before[i], row[i]], Vec3::X);
                net.facing([before[i - 1], row[i], row[i - 1]], Vec3::X);
            }
        }
        before = Some(row);
    }
}
