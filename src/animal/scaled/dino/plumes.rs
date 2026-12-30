//! Feathers: a fan at the end of the tail, long ones along the arms and a tuft on
//! the nape. Each is one leaf with two sides, and down is no more than paint.
//!
//! **The coat says whether they are worn** ([`Patch::Feathers`]): what a raptor's
//! skin was like is known from a few finds, so one coat of it has them and another
//! has the bare scales.

use glam::{Vec2, Vec3};

use super::super::super::coat::{Coat, Place};
use super::super::super::page::Page;
use super::super::super::sculpt::place;
use super::super::body::{Kin, Woven};
use super::super::coat::Patch;
use super::super::net::{self, Held, Net, Part, Point, by_one};
use crate::det;
use crate::human::extras::make::chance;

/// What feathers a kind has where its coat has any.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plumes {
    /// How many pairs its tail has, and how long the longest is in withers' heights.
    pub tail: (u8, f32),
    /// From where to where along the tail they stand, nought its tip.
    pub from: [f32; 2],
    /// How many an arm has, and how long the longest is.
    pub arm: (u8, f32),
    /// How many stand on the nape, one behind another, and how long they are.
    pub nape: (u8, f32),
}

/// Whether a coat is one of feathers.
pub(in super::super) fn worn(coat: &Coat) -> bool {
    coat.strokes
        .iter()
        .any(|stroke| stroke.place == Place::Scaly(Patch::Feathers))
}

/// One feather: where it is rooted, which way it runs, which way its upper side
/// faces, how long and how wide it is, and how far it bends down to its end.
struct Leaf {
    root: Vec3,
    run: Vec3,
    face: Vec3,
    long: f32,
    wide: f32,
    droops: f32,
}

/// How far along it is, and how wide there against its widest.
const OUTLINE: [[f32; 2]; 5] = [
    [0.0, 0.20],
    [0.22, 0.72],
    [0.58, 1.0],
    [0.86, 0.70],
    [0.97, 0.26],
];

/// How many drawings of a feather the sheet has.
const DRAWN: usize = 6;

fn leaf(net: &mut Net, own: &Leaf, hold: Held, kin: Vec3, number: usize) {
    let chart = net::PLATES.part(number % DRAWN, DRAWN);
    let number = chance(number % DRAWN + 5);
    let run = own.run.normalize_or(Vec3::NEG_Z);
    let face = (own.face - run * own.face.dot(run)).normalize_or(Vec3::Y);
    let side = run.cross(face);
    let line = |t: f32| own.root + run * (own.long * t) - face * (own.droops * own.long * t * t);
    let put = |net: &mut Net, at: Vec3, t: f32, across: f32| {
        net.point(Point {
            at,
            hold,
            part: Part::Plume,
            on: Vec3::new(t, across, number),
            lay: Vec2::ZERO,
            kin,
        })
    };
    let mut before: Option<[[u32; 3]; 2]> = None;
    for [t, wide] in OUTLINE {
        let half = 0.5 * own.wide * wide;
        let middle = line(t);
        // Its two vanes fall off to the sides of the shaft.
        let edges = [-1.0f32, 1.0].map(|across| {
            put(
                net,
                middle + side * (across * half) - face * (0.22 * half),
                t,
                across,
            )
        });
        let thick = own.wide * 0.045 * (1.0 - 0.6 * t);
        let shafts = [1.0f32, -1.0].map(|way| put(net, middle + face * (way * thick), t, 0.0));
        let rows = shafts.map(|shaft| {
            [(edges[0], -1.0f32), (shaft, 0.0), (edges[1], 1.0)]
                .map(|(point, across)| net.corner(point, chart.at(0.5 + 0.46 * across, t)))
        });
        if let Some(before) = &before {
            for ((a, b), way) in before.iter().zip(&rows).zip([face, -face]) {
                for k in 1..3 {
                    net.facing([a[k - 1], a[k], b[k]], way);
                    net.facing([a[k - 1], b[k], b[k - 1]], way);
                }
            }
        }
        before = Some(rows);
    }
    let tip = put(net, line(1.0), 1.0, 0.0);
    let tip = net.corner(tip, chart.at(0.5, 1.0));
    if let Some(rows) = before {
        for (row, way) in rows.iter().zip([face, -face]) {
            for k in 1..3 {
                net.facing([row[k - 1], row[k], tip], way);
            }
        }
    }
}

/// Puts them on the left half of a woven skin, `grown` of their length. The arm's
/// joints are given from the elbow on.
pub(in super::super) fn weave(
    net: &mut Net,
    woven: &Woven,
    own: &Plumes,
    page: &Page,
    grown: f32,
    (arm, kin): ([usize; 3], &Kin),
) {
    let (many, long) = own.tail;
    for k in 0..usize::from(many) {
        let t = (k as f32 + 0.5) / f32::from(many);
        let way = own.from[0] + (own.from[1] - own.from[0]) * t;
        let Some(seat) = woven.seat(net, way, 0.27) else {
            continue;
        };
        let back = -seat.ahead;
        // Those at the end stream out behind, those before them to the side.
        let (sin, cos) = det::sin_cos(0.24 + 0.72 * t);
        let one = Leaf {
            root: seat.at - seat.out * 0.012 - back * 0.02,
            run: back * cos + Vec3::X * sin,
            face: Vec3::Y,
            long: long * grown * (1.0 - 0.35 * t),
            wide: long * grown * 0.34,
            droops: 0.10,
        };
        leaf(net, &one, seat.hold, seat.kin, k);
    }
    // One more over the end, on the middle.
    if many > 0
        && let Some(seat) = woven.seat(net, own.from[0], 0.10)
    {
        let one = Leaf {
            root: seat.at,
            run: -seat.ahead + Vec3::X * 0.12,
            face: Vec3::Y,
            long: long * grown,
            wide: long * grown * 0.26,
            droops: 0.06,
        };
        leaf(net, &one, seat.hold, seat.kin, 4);
    }

    let (many, long) = own.arm;
    let [elbow, wrist, knuckle] = [2, 3, 4].map(|k| place(page.fore[k]));
    let hand = (knuckle - wrist).normalize_or(Vec3::Z);
    let lower = (wrist - elbow).normalize_or(Vec3::Z);
    // Long ones along forearm and hand, and short ones over their roots.
    let short = many.saturating_sub(3);
    let rows = (0..many).map(|k| (k, many, 1.0f32));
    let rows = rows.chain((0..short).map(|k| (k, short, 0.52)));
    for (number, (k, many, part)) in rows.enumerate() {
        let t = f32::from(k) / f32::from(many.max(2) - 1);
        let on_hand = t > 0.62;
        let (at, hold) = if on_hand {
            (wrist.lerp(knuckle, (t - 0.62) / 0.38), by_one(arm[1]))
        } else {
            (elbow.lerp(wrist, t / 0.62), by_one(arm[0]))
        };
        // Back along the flank at the elbow, and on along the hand at its end.
        let back = Vec3::new(0.30, -0.22, -1.0).normalize_or(Vec3::NEG_Z);
        let ahead = (if on_hand { hand } else { lower }) * 0.55 + Vec3::new(0.35, -0.62, -0.62);
        let run = back.lerp(ahead, t * t).normalize_or(back);
        // No longer than leaves them off the ground, however short its legs are.
        let room = ((at.y - 0.10) / (0.12 - run.y).max(0.1)).max(0.02);
        let one = Leaf {
            root: at + Vec3::new(0.55 + 0.45 * (1.0 - part), 0.95 - 0.3 * part, 0.0) * page.arm[0],
            run,
            face: Vec3::new(1.0, 0.35, 0.0),
            long: (long * part * grown * (0.62 + 0.38 * det::sin_cos(2.6 * t).0)).min(room),
            wide: long * grown * 0.31 * (0.45 + 0.55 * part),
            droops: 0.12,
        };
        leaf(net, &one, hold, kin.foot(true, at), number + 2);
    }

    let (many, long) = own.nape;
    for k in 0..usize::from(many) {
        let t = k as f32 / f32::from(many.max(2) - 1);
        let Some(seat) = woven.seat(net, 3.10 - 0.62 * t, 0.045) else {
            continue;
        };
        let one = Leaf {
            root: seat.at - seat.out * 0.006,
            run: -seat.ahead + seat.out * (0.62 - 0.30 * t) + Vec3::X * 0.14,
            face: seat.out + Vec3::X * 0.5,
            long: long * grown * (1.0 - 0.45 * t),
            wide: long * grown * 0.46,
            droops: 0.16,
        };
        leaf(net, &one, seat.hold, seat.kin, k + 1);
    }
}
