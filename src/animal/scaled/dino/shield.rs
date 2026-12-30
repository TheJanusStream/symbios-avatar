//! The bony frill of a horned dinosaur: a sheet of bone that grows out of the
//! back of the skull, over the neck and down behind the cheeks.

use glam::{Vec2, Vec3};

use super::super::super::bones::CRANIUM;
use super::super::super::page::Page;
use super::super::super::sculpt::HeadFrame;
use super::super::net::{Net, Part, Point, by_one};
use crate::det;

/// How it stands, in shares of the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shield {
    /// How far its rim reaches to the side.
    pub wide: f32,
    /// How far its rim reaches up.
    pub high: f32,
    /// How far behind the back of the skull its rim lies: in the middle of the
    /// top, at the side and at the foot behind the cheek.
    pub back: [f32; 3],
    /// How far round from the top its foot lies, in degrees.
    pub round: f32,
    /// How far its rim curls back up, against its length.
    pub curl: f32,
    /// How many studs a side has along the rim.
    pub studs: u8,
    /// How long each stud is.
    pub stud: f32,
}

const ACROSS: usize = 20;
const ALONG: usize = 7;

/// Weaves the left half.
pub(super) fn weave(net: &mut Net, own: &Shield, page: &Page, head: &HeadFrame, young: f32) {
    let hold = by_one(CRANIUM);
    let kin = Vec3::new(0.08, 1.2, 0.5);
    let grown = 1.0 - 0.34 * young;
    let chart = net.shields;
    let long = head.long();
    // It leaves the skull a little behind the eyes, from within.
    let behind = page.eye[0] * 0.66;
    let [_, middle, above, _, broad, _] = page.skull_at(behind);
    // From the skull (nought) to the rim (one), `share` of the way round.
    let place = |share: f32, r: f32| {
        let (sin, cos) = det::sin_cos(own.round.to_radians() * share);
        let root = Vec3::new(
            broad * 0.64 * sin,
            middle + above * (0.40 + 0.54 * cos),
            behind - 0.10 * (1.0 - cos.abs()),
        );
        let [top, side, foot] = own.back;
        let back = if cos > 0.0 {
            side + (top - side) * cos
        } else {
            let end = -det::sin_cos(own.round.to_radians()).1;
            side + (foot - side) * (-cos / end.max(0.05)).min(1.0)
        };
        let up = if cos > 0.0 { own.high } else { own.high * 0.86 };
        let rim = Vec3::new(own.wide * sin, middle + 0.04 + up * cos, -back);
        let out = r * grown;
        // It leaves the skull along the neck and turns outward to its rim.
        let turn = own.curl * (r * r - r) * long.recip() * long;
        let mut at = root.lerp(rim, out);
        at.z += turn * 0.5;
        at.x += turn * sin * 0.35;
        at.y += turn * cos * 0.35;
        head.at(at.x, at.y, at.z)
    };
    let facing = |share: f32, r: f32| {
        let step = 0.02;
        let a = place((share + step).min(1.0), r) - place((share - step).max(0.0), r);
        let b = place(share, r + step) - place(share, r - step);
        let out = a.cross(b).normalize_or(head.forward());
        // Before is where the face is.
        if out.dot(head.forward() + head.up() * 0.6) < 0.0 {
            -out
        } else {
            out
        }
    };
    let thick = |r: f32| long * (0.030 - 0.010 * r) + long * 0.012 * r * r * r;
    let mut sheets: Vec<Vec<Vec<u32>>> = Vec::new();
    for back in [false, true] {
        let mut down = [0.0f32; ACROSS + 1];
        let mut rows = Vec::new();
        for i in 0..=ALONG {
            let r = i as f32 / ALONG as f32;
            let mut round = 0.0;
            let mut last: Option<Vec3> = None;
            let mut row = Vec::new();
            for (k, down) in down.iter_mut().enumerate() {
                let share = k as f32 / ACROSS as f32;
                let at = place(share, r);
                let out = facing(share, r);
                let mut at_own = at + out * thick(r) * if back { -0.5 } else { 0.5 };
                if k == 0 {
                    at_own.x = 0.0;
                }
                round += last.map_or(0.0, |last| at.distance(last));
                last = Some(at);
                if i > 0 {
                    *down += at.distance(place(share, r - 1.0 / ALONG as f32));
                }
                let point = net.point(Point {
                    at: at_own,
                    hold,
                    part: Part::Frill,
                    on: Vec3::new(r, share, if back { 1.0 } else { 0.0 }),
                    lay: Vec2::new(*down, round),
                    kin,
                });
                // Both sheets wear one paint, but for the light.
                row.push(net.corner(point, chart.at(share, 1.0 - r)));
            }
            rows.push(row);
        }
        sheets.push(rows);
    }
    for (rows, back) in sheets.iter().zip([false, true]) {
        for i in 1..=ALONG {
            for k in 1..=ACROSS {
                let share = (k as f32 - 0.5) / ACROSS as f32;
                let out = facing(share, (i as f32 - 0.5) / ALONG as f32);
                let out = if back { -out } else { out };
                let (a, b) = (&rows[i - 1], &rows[i]);
                net.facing([a[k - 1], a[k], b[k]], out);
                net.facing([a[k - 1], b[k], b[k - 1]], out);
            }
        }
    }
    // The rim, and the foot behind the cheek.
    let middle = place(0.5, 0.3);
    let [front, rear] = [&sheets[0], &sheets[1]];
    for k in 1..=ACROSS {
        let (a, b) = (&front[ALONG], &rear[ALONG]);
        let out = place((k as f32 - 0.5) / ACROSS as f32, 1.0) - middle;
        net.facing([a[k - 1], a[k], b[k]], out);
        net.facing([a[k - 1], b[k], b[k - 1]], out);
    }
    for i in 1..=ALONG {
        let (a, b) = (
            [front[i - 1][ACROSS], front[i][ACROSS]],
            [rear[i - 1][ACROSS], rear[i][ACROSS]],
        );
        let out = -head.up();
        net.facing([a[0], a[1], b[1]], out);
        net.facing([a[0], b[1], b[0]], out);
    }
    // The studs that sit on the rim side by side.
    let many = usize::from(own.studs);
    for stud in 0..many {
        let share = (stud as f32 + 0.5) / many as f32;
        let half = 0.40 / many as f32;
        let out = (place(share, 1.0) - place(share, 0.9)).normalize_or(Vec3::Y);
        let face = facing(share, 1.0);
        let size = own.stud * long * (1.0 - 0.25 * (2.0 * share - 1.0).abs()) * (1.0 - 0.3 * young);
        let ends = [-1.0f32, 0.0, 1.0].map(|side| place(share + half * side, 0.965));
        let tip = place(share, 1.0) + out * size;
        let wide = size * 0.42;
        let put = |net: &mut Net, at: Vec3, t: f32, u: f32| {
            let point = net.point(Point {
                at,
                hold,
                part: Part::Horn,
                on: Vec3::new(t, u, 0.4),
                lay: Vec2::ZERO,
                kin,
            });
            net.corner(point, net.horns.at(u, 1.0 - t))
        };
        let ring = [
            put(net, ends[0], 0.0, 0.0),
            put(net, ends[1] + face * wide, 0.0, 0.25),
            put(net, ends[2], 0.0, 0.5),
            put(net, ends[1] - face * wide, 0.0, 0.75),
        ];
        let half_way = [0usize, 1, 2, 3].map(|k| {
            let from = net.place(ring[k]);
            let to = from.lerp(tip, 0.55) + out * size * 0.10;
            put(net, to, 0.5, 0.25 * k as f32)
        });
        let end = put(net, tip, 0.8, 0.5);
        for k in 0..4 {
            let next = (k + 1) % 4;
            let centre = ends[1];
            let out = (net.place(ring[k]) + net.place(ring[next])) * 0.5 - centre;
            net.facing([ring[k], ring[next], half_way[next]], out);
            net.facing([ring[k], half_way[next], half_way[k]], out);
            net.facing([half_way[k], half_way[next], end], out);
        }
    }
}
