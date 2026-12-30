//! The horny beak over the end of a dinosaur's jaws: a cap on the upper and one
//! on the lower, which goes with the jaw.

use glam::{Vec2, Vec3};

use super::super::super::bones::CRANIUM;
use super::super::super::hide::JAW;
use super::super::super::page::{Page, SKULL};
use super::super::super::sculpt::mouth_at;
use super::super::net::{Net, Part, Point, by_one};
use super::super::shape::Shape;
use crate::det::{self, DetMath};

/// How it is cut, in shares of the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beak {
    /// Where it begins, above and below, as a share of the way from the eye to the
    /// nose.
    pub from: [f32; 2],
    /// How far past the end of the jaws it reaches, above and below.
    pub past: [f32; 2],
    /// How far its tip hangs below the line between the lips.
    pub hook: f32,
    /// How broad its end is against its root: nought a parrot's, one a duck's.
    pub broad: f32,
    /// How far it stands off the skin it lies on.
    pub thick: f32,
}

const ROWS: usize = 9;
const COLUMNS: usize = 8;

/// Weaves the left half of both caps.
pub(super) fn weave(net: &mut Net, page: &Page, own: &Beak, shape: &Shape) {
    let head = &shape.head;
    let nose = page.skull[SKULL - 1][0] + page.snout();
    let eye = page.eye[0];
    let from = own
        .from
        .map(|own| eye + (page.skull[SKULL - 1][0] - eye) * own);
    // So far along the caps lie on the skin; past it they run out into their ends.
    let end = page.skull[SKULL - 1][0] + page.snout() * 0.45;
    // How far out of the line between the lips the skin lies, a way round it.
    let skin = |line: f32, along: f32, way: Vec2| {
        let at = |far: f32| head.at(way.x * far, line + way.y * far, along);
        let mut far = 0.0;
        for _ in 0..14 {
            let off = shape.off(at(far)) / head.long();
            far += -off * 0.9;
        }
        far.clamp(0.0, 0.6)
    };
    // The skin under them draws back, or it would come through where it is round.
    for k in 0..net.points.len().min(net.normals.len()) {
        let local = head.local(net.points[k].at);
        let from = from[usize::from(local.y < mouth_at(page, local.z))];
        if net.points[k].part == Part::Body && local.z > from + 0.03 {
            let deep = 0.022 * head.long() * ((local.z - from - 0.03) / 0.05).min(1.0);
            let middle = net.points[k].at.x == 0.0;
            net.points[k].at -= net.normals[k] * deep;
            if middle {
                net.points[k].at.x = 0.0;
            }
        }
    }
    for lower in [false, true] {
        let which = usize::from(lower);
        let (from, to) = (from[which], nose + own.past[which]);
        let hold = by_one(if lower { JAW } else { CRANIUM });
        let sign = if lower { -1.0 } else { 1.0 };
        let mut before: Option<Vec<u32>> = None;
        for row in 0..=ROWS {
            // Closer rows toward the tip, which is round.
            let t = row as f32 / ROWS as f32;
            let t = 1.0 - (1.0 - t).det_powf(1.35);
            let along = from + (to - from) * t;
            let on = along.min(end);
            let line = mouth_at(page, on.min(page.skull[SKULL - 1][0]));
            let past = ((along - end) / (to - end).max(1e-3)).clamp(0.0, 1.0);
            let left = (1.0 - past * past).max(0.0).sqrt();
            // Its root is worn down to the skin.
            let thick = own.thick * (0.35 + 0.65 * (t / 0.12).min(1.0));
            let falls = if lower { 0.3 } else { 1.0 } * own.hook * past.det_powf(1.6);
            let base = line - falls;
            let mut corners: Vec<u32> = (0..=COLUMNS)
                .map(|k| {
                    let turn = k as f32 / COLUMNS as f32;
                    let (sin, cos) = det::sin_cos(turn * std::f32::consts::FRAC_PI_2);
                    let (sin, cos) = (sin.max(0.0), cos.max(0.0));
                    let way = Vec2::new(sin, sign * cos);
                    let far = (skin(line, on, way) + thick) * left;
                    let narrow = 1.0 - (1.0 - own.broad) * past;
                    // The upper laps over the lower a little.
                    let edge = if lower { 0.004 } else { -0.012 * left };
                    let x = sin * far * narrow;
                    let y = base + way.y * far + edge * sin;
                    let point = net.point(Point {
                        at: head.at(if k == 0 { 0.0 } else { x }, y, along),
                        hold,
                        part: Part::Beak,
                        on: Vec3::new(t, turn, which as f32),
                        lay: Vec2::ZERO,
                        kin: head.at(x, y, along),
                    });
                    net.corner(point, net.beaks.part(which, 2).at(turn, 1.0 - t))
                })
                .collect();
            // Its inner side closes it toward the mouth, and its root toward the skin.
            let point = net.point(Point {
                at: head.at(0.0, base + sign * 0.02 * left, along),
                hold,
                part: Part::Beak,
                on: Vec3::new(t, 1.0, which as f32),
                lay: Vec2::ZERO,
                kin: head.at(0.0, base, along),
            });
            corners.push(net.corner(point, net.beaks.part(which, 2).at(1.0, 1.0 - t)));
            if let Some(before) = &before {
                for k in 1..corners.len() {
                    let turn = (k as f32 - 0.5) / COLUMNS as f32;
                    let (sin, cos) = det::sin_cos(turn * std::f32::consts::FRAC_PI_2);
                    let out = if k > COLUMNS {
                        head.up() * -sign
                    } else {
                        Vec3::X * sin + head.up() * (sign * cos) + head.forward() * (past * 0.9)
                    };
                    net.facing([before[k - 1], before[k], corners[k]], out);
                    net.facing([before[k - 1], corners[k], corners[k - 1]], out);
                }
            } else {
                let last = corners[corners.len() - 1];
                for k in 1..corners.len() - 1 {
                    net.facing([last, corners[k - 1], corners[k]], -head.forward());
                }
            }
            before = Some(corners);
        }
    }
}
