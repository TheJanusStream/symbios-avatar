//! Horns, spikes and knobs: a round taper along a bent line.

use glam::{Vec2, Vec3};

use super::super::super::bones::CRANIUM;
use super::super::super::page::Page;
use super::super::body::Woven;
use super::super::net::{Held, Net, Part, Point, by_one};
use super::super::shape::Shape;
use super::on_head;
use crate::det::{self, DetMath};
use crate::human::extras::make::chance;

/// Where a horn grows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Root {
    /// Out of the skull at a place as `on_head` reads it, drawn onto the
    /// skin along the way it sets out. Its lengths are shares of the head.
    Head([f32; 3]),
    /// Out of the skin: how far along the body and how far round it, as a crest
    /// has them. Its lengths are withers' heights.
    Skin([f32; 2]),
}

/// One horn, on both sides if its root is off the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horn {
    /// Where it grows.
    pub root: Root,
    /// Which way it sets out: across, up and ahead.
    pub aim: [f32; 3],
    /// What its way is bent by toward the end, against the length of `aim`.
    pub bend: [f32; 3],
    /// How long it is.
    pub long: f32,
    /// How thick at its root, half through, and how much flatter it is across
    /// than along the body.
    pub thick: [f32; 2],
    /// How it narrows: one is a cone, less a finger that ends blunt.
    pub sharp: f32,
    /// How much of its length a hatchling has yet to grow.
    pub grows: f32,
}

impl Horn {
    /// A knob to write the others down by.
    pub const KNOB: Self = Self {
        root: Root::Head([0.0, 0.0, 0.0]),
        aim: [0.0, 1.0, 0.0],
        bend: [0.0, 0.0, 0.0],
        long: 0.1,
        thick: [0.05, 1.0],
        sharp: 0.8,
        grows: 0.5,
    };
}

/// Weaves the left one, or the left half of one in the middle.
pub(super) fn weave(
    net: &mut Net,
    woven: &Woven,
    own: &Horn,
    (page, shape): (&Page, &Shape),
    young: f32,
    number: usize,
) {
    let head = &shape.head;
    let to = |[across, up, ahead]: [f32; 3], turned: bool| {
        if turned {
            Vec3::X * across + head.up() * up + head.forward() * ahead
        } else {
            Vec3::new(across, up, ahead)
        }
    };
    let (root, hold, kin, by, turned): (Vec3, Held, Vec3, f32, bool) = match own.root {
        Root::Head(root) => {
            let mut at = on_head(page, head, root);
            let way = to(own.aim, true).normalize_or(Vec3::Y);
            for _ in 0..12 {
                at -= way * shape.off(at).clamp(-0.1, 0.1);
            }
            if root[0] == 0.0 {
                at.x = 0.0;
            }
            // What stands on the skull answers to the neutral one's crown.
            let kin = Vec3::new(0.05 * at.x.signum(), 1.25, 0.62);
            (at, by_one(CRANIUM), kin, head.long(), true)
        }
        Root::Skin([way, round]) => {
            let Some(seat) = woven.seat(net, way, round) else {
                return;
            };
            (seat.at, seat.hold, seat.kin, 1.0, false)
        }
    };
    let middle = root.x.abs() < 1e-6;
    let long = own.long * by * (1.0 - own.grows * young);
    let thick = own.thick[0] * by * (1.0 - 0.45 * own.grows * young);
    let aim = to(own.aim, turned).normalize_or(Vec3::Y);
    let bend = to(own.bend, turned);
    // One that lies back along the skull is sunk into it, or its front would stand off.
    let lies = if turned {
        (-aim.dot(head.forward()) - 0.6).max(0.0) * 1.8
    } else {
        0.0
    };
    let root = root - head.up() * (lies * thick);
    // Whatever it is not near to all along, so that it does not turn on its way.
    let before_it = match (turned, aim.dot(head.forward()).abs() > 0.8) {
        (true, true) => head.up(),
        (true, false) => head.forward(),
        (false, _) => Vec3::Z,
    };
    let line = |t: f32| root + (aim * t + bend * (t * t)) * long;
    // As many rows as it is long for its thickness.
    let rows = ((long / thick) * 1.4).clamp(4.0, 12.0) as usize;
    let sides = if thick > 0.035 { 10 } else { 7 };
    // Half of them lies on the left of the middle.
    let (many, whole) = if middle {
        (sides / 2 + 1, std::f32::consts::PI)
    } else {
        (sides + 1, std::f32::consts::TAU)
    };
    let own_number = chance(number * 13 + 5);
    let chart = net.horns;
    let mut before: Option<(Vec<u32>, Vec<Vec3>)> = None;
    for row in 0..=rows {
        // It begins under the skin it grows out of.
        let t = row as f32 / rows as f32;
        let at = line(t) - aim * (thick * 0.7 * (1.0 - t));
        let run = (line(t + 0.03) - line(t - 0.03)).normalize_or(aim);
        // Round it from before over the left side to behind.
        let ahead = {
            let own = before_it - run * run.dot(before_it);
            if own.length() > 0.2 {
                own.normalize_or(Vec3::Y)
            } else {
                (Vec3::Y - run * run.y).normalize_or(Vec3::Z)
            }
        };
        let side = {
            let own = ahead.cross(run);
            if own.x < 0.0 { -own } else { own }
        };
        let left = (1.0 - t).max(0.0);
        let r = thick * left.det_powf(own.sharp).max(0.03) * (1.0 + 0.12 * left * left);
        let mut corners = Vec::with_capacity(many);
        let mut outs = Vec::with_capacity(many);
        let mut first = None;
        for k in 0..many {
            let share = k as f32 / (many - 1) as f32;
            let (sin, cos) = det::sin_cos(share * whole);
            let out = ahead * cos + side * (sin * own.thick[1]);
            let mut place = at + out * r;
            if middle && (k == 0 || k + 1 == many) {
                place.x = 0.0;
            }
            let point = match first {
                Some(first) if !middle && k + 1 == many => first,
                _ => net.point(Point {
                    at: place,
                    hold,
                    part: Part::Horn,
                    on: Vec3::new(t, share, own_number),
                    lay: Vec2::new(t * long, share * r * whole),
                    kin,
                }),
            };
            first.get_or_insert(point);
            corners.push(net.corner(point, chart.at(share, 1.0 - t)));
            outs.push(out);
        }
        if let Some((before, from)) = &before {
            for k in 1..many {
                let out = outs[k] + outs[k - 1] + from[k] + run * 0.2;
                net.facing([before[k - 1], before[k], corners[k]], out);
                net.facing([before[k - 1], corners[k], corners[k - 1]], out);
            }
        }
        before = Some((corners, outs));
    }
}
