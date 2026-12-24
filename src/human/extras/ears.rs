//! Ears no person is born with. An elf's and a goblin's are the person's own,
//! drawn out before the body is made; a beast's grow where they sit on a beast,
//! and the person's own are put away under them.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use super::craft::{
    bell, between, blade, chance, creased, curve, ease, facing, hoop, joined, loft, round, sheet,
    swung,
};
use super::make::mirrored;
use super::seat::{Body, Seat};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Extra, Kind, Slider, Style};
use crate::human::HEAD;
use crate::human::shape::Shaped;
use crate::human::template::Template;

use crate::rig::{Moving, Role};

const OWN: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Curl of the tip"),
    (Slider::Spread, "Stand out"),
    (Slider::Lean, "Droop"),
    (Slider::Detail, "Ear-rings"),
];

const fn grown(rich: &'static str) -> [(Slider, &'static str); 8] {
    [
        (Slider::Size, "Size"),
        (Slider::Length, "Height"),
        (Slider::Width, "Breadth"),
        (Slider::Curve, "Flop"),
        (Slider::Twist, "Turn outward"),
        (Slider::Spread, "Apart"),
        (Slider::Lean, "Lean forward"),
        (Slider::Detail, rich),
    ]
}

const FURRED: &[(Slider, &str)] = &grown("Tufts");
const FINNED: &[(Slider, &str)] = &grown("Spines");

const fn style(
    name: &'static str,
    label: &'static str,
    colour: [f32; 3],
    tip: [f32; 3],
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.0,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "ears",
        label: "Ears",
        group: "Head",
        styles: &[
            style("elf", "Elf", [0.95, 0.76, 0.36], [0.95, 0.76, 0.36], OWN),
            style(
                "goblin",
                "Goblin",
                [0.72, 0.68, 0.62],
                [0.72, 0.68, 0.62],
                OWN,
            ),
            style("cat", "Cat", [0.20, 0.17, 0.17], [0.86, 0.60, 0.58], FURRED),
            style("fox", "Fox", [0.78, 0.36, 0.13], [0.95, 0.90, 0.82], FURRED),
            style(
                "wolf",
                "Wolf",
                [0.40, 0.39, 0.41],
                [0.80, 0.76, 0.72],
                FURRED,
            ),
            style(
                "rabbit",
                "Rabbit",
                [0.88, 0.84, 0.80],
                [0.93, 0.68, 0.66],
                FURRED,
            ),
            style(
                "deer",
                "Deer",
                [0.55, 0.36, 0.22],
                [0.93, 0.83, 0.73],
                FURRED,
            ),
            style(
                "bear",
                "Bear",
                [0.34, 0.22, 0.15],
                [0.62, 0.45, 0.34],
                FURRED,
            ),
            style("bat", "Bat", [0.22, 0.17, 0.18], [0.55, 0.32, 0.32], FURRED),
            style(
                "fin",
                "Sea fins",
                [0.09, 0.42, 0.46],
                [0.97, 0.56, 0.42],
                FINNED,
            ),
        ],
    },
    grow,
};

/// The points of the figure's ears, and how freely each may move: none where
/// an ear joins the head, all a finger's breadth away from there.
fn free() -> &'static [(usize, f32)] {
    static FREE: OnceLock<Vec<(usize, f32)>> = OnceLock::new();
    FREE.get_or_init(|| {
        let places = &Template::get().places;
        let skull: Vec<Vec3> = places
            .iter()
            .filter(|place| {
                place.head && !place.inside && place.ear < 0.5 && place.at.x.abs() > 0.05
            })
            .map(|place| place.at)
            .collect();
        places
            .iter()
            .enumerate()
            .filter(|(_, place)| place.ear >= 0.5)
            .map(|(point, place)| {
                let near = skull
                    .iter()
                    .fold(f32::MAX, |near, at| near.min(at.distance_squared(place.at)));
                (point, ease(0.0, 0.016, near.sqrt()))
            })
            .collect()
    })
}

/// Draws a person's own ears out to an elf's or a goblin's, or puts them away
/// for a pair that grows elsewhere.
pub(super) fn bend(extras: &[Extra], shaped: &mut Shaped) {
    let ears = extras
        .iter()
        .take(crate::extras::MOST)
        .filter(|extra| extra.kind == MAKER.kind.name)
        .filter_map(|extra| {
            let style = if extra.style.is_empty() {
                MAKER.kind.styles.first()
            } else {
                MAKER.kind.style(&extra.style)
            };
            style.map(|style| (extra, style.name))
        });
    let (mut own, mut beast) = (None, false);
    for (extra, style) in ears {
        match style {
            "elf" | "goblin" => own = Some(extra),
            _ => beast = true,
        }
    }
    match own {
        _ if beast => put_away(shaped),
        Some(extra) => drawn_out(extra, shaped),
        None => {}
    }
}

fn drawn_out(extra: &Extra, shaped: &mut Shaped) {
    let template = Template::get();
    let goblin = extra.style == "goblin";
    let (way, long, squeeze, large) = if goblin {
        (Vec3::new(0.90, 0.16, -0.40), 0.074, 0.62, 1.22)
    } else {
        (Vec3::new(0.52, 0.60, -0.70), 0.066, 0.80, 1.06)
    };
    let step = |each: f32, at: f32| (1.0 + each).det_powf(at);
    let unit = shaped.joints[HEAD + 1]
        .distance(shaped.joints[HEAD])
        .max(0.02);
    // Measured on this person's own ear, so a large one is drawn out further.
    let tall = {
        let ys = free().iter().map(|&(point, _)| shaped.points[point].y);
        ys.clone().fold(f32::MIN, f32::max) - ys.fold(f32::MAX, f32::min)
    };
    let own = (tall / 0.0575).max(0.02 * unit);
    let large = large * step(0.22, extra.size);
    let long = long * own * large * step(0.42, extra.length);
    let squeeze = 1.0 - (1.0 - squeeze) * step(0.55, extra.width).min(4.0);
    let way = (way + Vec3::new(0.0, -0.30, 0.0) * extra.lean).normalize_or(Vec3::X);
    let mut moved = Vec::new();
    for side in [1.0, -1.0] {
        let flip = Vec3::new(side, 1.0, 1.0);
        let ours: Vec<(usize, f32)> = free()
            .iter()
            .copied()
            .filter(|&(point, _)| template.places[point].at.x * side > 0.0)
            .collect();
        // Where the ear holds on, and its highest point.
        let (mut root, mut held) = (Vec3::ZERO, 0.0);
        let mut top = Vec3::splat(f32::MIN);
        for &(point, free) in &ours {
            let at = shaped.points[point] * flip;
            root += at * (1.0 - free);
            held += 1.0 - free;
            if at.y > top.y {
                top = at;
            }
        }
        let root = root / held.max(1.0e-3);
        for &(point, free) in &ours {
            let place = template.places[point].at;
            let at = shaped.points[point] * flip;
            let rise = ((place.y - 0.256) / 0.0455).clamp(0.0, 1.0);
            let share = rise.det_powf(1.55) * free;
            let mut to = root + (at - root) * (1.0 + (large - 1.0) * free);
            // Toward the line through the tip, more the nearer it is to it.
            let peak = root + (top - root) * large;
            let aside = (to - peak).reject_from(way);
            to -= aside * squeeze * share;
            let curl = Vec3::new(-0.35, 1.0, 0.15) * 0.42 * extra.curve * share;
            to += (way + curl) * long * share;
            to.x += 0.0075 * own * extra.spread * free * (0.4 + rise);
            moved.push((point, (to - at) * flip));
        }
    }
    shaped.pull(template, &moved);
}

/// Draws the ears in to a smooth spot on the head's side: every point of one
/// goes to the middle of where it held on, a little proud of it.
fn put_away(shaped: &mut Shaped) {
    let template = Template::get();
    let mut moved = Vec::new();
    let mut facing = Vec::new();
    for side in [1.0, -1.0] {
        let ours = || {
            free()
                .iter()
                .copied()
                .filter(move |&(point, _)| template.places[point].at.x * side > 0.0)
        };
        let ear: Vec<bool> = {
            let mut ear = vec![false; shaped.points.len()];
            ours().for_each(|(point, _)| ear[point] = true);
            ear
        };
        let (mut middle, mut out, mut count) = (Vec3::ZERO, Vec3::ZERO, 0.0);
        for triangle in &template.triangles {
            let points = triangle.map(|corner| template.corners[corner as usize].point as usize);
            if points.iter().any(|&at| ear[at]) {
                for at in points.into_iter().filter(|&at| !ear[at]) {
                    middle += shaped.points[at];
                    out += shaped.normals[at];
                    count += 1.0;
                }
            }
        }
        let out = out.normalize_or(Vec3::X * side);
        let middle = middle / f32::max(count, 1.0) + out * 0.0016;
        for (point, _) in ours() {
            moved.push((point, middle - shaped.points[point]));
            facing.push((point, out));
        }
    }
    shaped.pull(template, &moved);
    for (point, out) in facing {
        shaped.normals[point] = out;
    }
}

/// How a beast's ear is drawn on the left side of the reference head.
struct Design {
    root: Vec3,
    /// The way it stands, and the way its hollow faces.
    up: Vec3,
    front: Vec3,
    high: f32,
    wide: f32,
    /// How far round its edges close at the root and at the tip, in radians.
    cup: [f32; 2],
    /// How far its tip leans back, in radians.
    back: f32,
    thick: f32,
    /// Its half-width by height, evenly spaced, as shares of `wide`.
    outline: &'static [f32],
    /// How dark the tip is, and whether pale fur fills the hollow.
    dipped: f32,
    tufts: f32,
}

const CAT: Design = Design {
    root: Vec3::new(0.042, 0.394, 0.030),
    up: Vec3::new(0.40, 1.0, 0.06),
    front: Vec3::new(0.42, 0.0, 1.0),
    high: 0.074,
    wide: 0.031,
    cup: [1.75, 0.75],
    back: 0.10,
    thick: 0.0034,
    outline: &[0.92, 1.0, 0.93, 0.76, 0.53, 0.28, 0.06],
    dipped: 0.0,
    tufts: 5.0,
};
const FOX: Design = Design {
    root: Vec3::new(0.043, 0.393, 0.026),
    up: Vec3::new(0.34, 1.0, 0.0),
    front: Vec3::new(0.36, 0.0, 1.0),
    high: 0.098,
    wide: 0.034,
    cup: [1.85, 0.80],
    back: 0.14,
    thick: 0.0040,
    outline: &[0.88, 1.0, 0.98, 0.83, 0.60, 0.32, 0.06],
    dipped: 1.0,
    tufts: 7.0,
};
const WOLF: Design = Design {
    root: Vec3::new(0.043, 0.392, 0.020),
    up: Vec3::new(0.38, 1.0, -0.04),
    front: Vec3::new(0.45, 0.0, 1.0),
    high: 0.084,
    wide: 0.033,
    cup: [1.80, 0.85],
    back: 0.12,
    thick: 0.0044,
    outline: &[0.92, 1.0, 0.95, 0.82, 0.62, 0.36, 0.08],
    dipped: 0.45,
    tufts: 7.0,
};
const RABBIT: Design = Design {
    root: Vec3::new(0.026, 0.402, 0.022),
    up: Vec3::new(0.20, 1.0, -0.10),
    front: Vec3::new(0.30, 0.0, 1.0),
    high: 0.205,
    wide: 0.0275,
    cup: [2.1, 1.05],
    back: 0.30,
    thick: 0.0044,
    outline: &[0.60, 0.72, 0.92, 1.0, 0.98, 0.84, 0.56, 0.12],
    dipped: 0.0,
    tufts: 0.0,
};
const DEER: Design = Design {
    root: Vec3::new(0.064, 0.352, 0.006),
    up: Vec3::new(1.0, 0.52, -0.24),
    front: Vec3::new(0.25, -0.25, 1.0),
    high: 0.108,
    wide: 0.029,
    cup: [2.1, 0.80],
    back: 0.10,
    thick: 0.0036,
    outline: &[0.52, 0.78, 1.0, 1.0, 0.80, 0.46, 0.06],
    dipped: 0.35,
    tufts: 3.0,
};
const BEAR: Design = Design {
    root: Vec3::new(0.050, 0.388, 0.020),
    up: Vec3::new(0.62, 1.0, 0.0),
    front: Vec3::new(0.35, 0.0, 1.0),
    high: 0.050,
    wide: 0.030,
    cup: [1.55, 1.20],
    back: 0.0,
    thick: 0.0072,
    outline: &[0.86, 0.98, 1.0, 0.95, 0.82, 0.60, 0.22],
    dipped: 0.0,
    tufts: 4.0,
};
const BAT: Design = Design {
    root: Vec3::new(0.062, 0.352, 0.024),
    up: Vec3::new(0.62, 1.0, -0.10),
    front: Vec3::new(0.62, 0.0, 1.0),
    high: 0.150,
    wide: 0.050,
    cup: [1.75, 0.65],
    back: 0.12,
    thick: 0.0028,
    outline: &[0.62, 0.94, 1.0, 0.92, 0.72, 0.42, 0.05],
    dipped: 0.0,
    tufts: 0.0,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let design = match piece.style.name {
        "elf" | "goblin" => return rings(piece, body, grown),
        "fin" => {
            put_out_of_sight(grown);
            return fins(piece, body, grown);
        }
        "fox" => FOX,
        "wolf" => WOLF,
        "rabbit" => RABBIT,
        "deer" => DEER,
        "bear" => BEAR,
        "bat" => BAT,
        _ => CAT,
    };
    put_out_of_sight(grown);
    furred(piece, body, grown, &design);
}

fn put_out_of_sight(grown: &mut Grown) {
    grown.hidden.extend(free().iter().map(|&(point, _)| point));
}

/// A pair of joints an ear swings on: one at its root that flicks by itself,
/// and a loose one further up for whatever steps springs.
fn hung(
    body: &mut Body,
    grown: &mut Grown,
    [root, middle]: [Vec3; 2],
    side: f32,
    [rate, swing]: [f32; 2],
) -> Option<[usize; 2]> {
    let flip = Vec3::new(side, 1.0, 1.0);
    let base = body.attach(HEAD, root * flip, Role::Helper)?;
    let upper = body.attach(base, middle * flip, Role::Spring)?;
    let phase = if side > 0.0 { 0.0 } else { 0.37 };
    let axis = Vec3::new(0.9, 0.0, 0.45 * side);
    grown
        .moving
        .push(Moving::swinging(base, axis, rate, swing, phase));
    Some([base, upper])
}

fn furred(piece: &Piece, body: &mut Body, grown: &mut Grown, design: &Design) {
    let extra = piece.extra;
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.36);
    let high = size * piece.grown(Slider::Length, design.high, 0.34);
    let root = Vec3::new(
        (design.root.x + 0.007 * extra.spread).max(0.012),
        design.root.y,
        design.root.z,
    );
    let seat = body.on_head(root);
    // Never so broad that it is a shell with no height, or meets its image.
    let wide = size * piece.grown(Slider::Width, design.wide, 0.24);
    let wide = wide.min(high * 0.78).min(seat.at.x * 1.25);
    let turn = swung(design.front, Vec3::Y, 0.34 * extra.twist);
    let up = swung(design.up.normalize_or(Vec3::Y), Vec3::X, 0.26 * extra.lean);
    let stand = facing(up, turn);
    let rows = design.outline.len() - 1;
    let long = design.high > 0.15;
    let cols = 8;
    // The spine of the ear: leaning back as designed, or flopping over.
    // A broad short one has less to bend, and none bends far back.
    let limp = (high / (wide * 2.2)).min(1.0);
    let flop = limp * if extra.curve > 0.0 { 0.75 } else { 0.30 } * extra.curve;
    let spine: Vec<Vec3> = {
        let steps = 24;
        let mut at = Vec3::new(0.0, -0.10 * high.min(wide * 3.0), 0.0);
        let mut line = vec![at];
        for step in 0..steps {
            let share = (step as f32 + 0.5) / steps as f32;
            let fold = if long { ease(0.25, 0.70, share) } else { share };
            let bent = -design.back * share + flop * fold * if long { 1.0 } else { 0.8 };
            let (sin, cos) = sin_cos(bent);
            at += Vec3::new(0.0, cos, sin) * high / steps as f32;
            line.push(at);
        }
        line
    };
    let place = |u: f32, v: f32| {
        let off = u * 2.0 - 1.0;
        let row = v * rows as f32;
        let from = (row as usize).min(rows - 1);
        let half = design.outline[from]
            + (design.outline[from + 1] - design.outline[from]) * (row - from as f32);
        let cup = design.cup[0] + (design.cup[1] - design.cup[0]) * v.det_powf(0.7);
        let (sin, cos) = sin_cos(off * cup);
        let edge = cup.min(FRAC_PI_2).det_sin();
        let depth = (cos - cup.det_cos()) / edge;
        let along = super::craft::along(&spine, v);
        let ahead = super::craft::heading(&spine, v);
        let out = Vec3::new(0.0, -ahead.z, ahead.y);
        along + Vec3::X * sin / edge * half * wide - out * depth * half * wide * 0.85
    };
    let bat = piece.style.name == "bat";
    let dark = piece.colour * 0.32;
    let shell = sheet(
        [cols, rows],
        place,
        |u, v| {
            let rim = 1.0 - 0.55 * ease(0.55, 1.0, (u * 2.0 - 1.0).abs());
            size * design.thick * rim * (1.0 - 0.45 * v)
        },
        |u, v, face| {
            let off = (u * 2.0 - 1.0).abs();
            let grain = 0.90 + 0.20 * chance((u * 8.0) as usize * 7 + (v * 9.0) as usize * 3);
            let coat = piece.colour.lerp(dark, design.dipped * ease(0.62, 0.86, v)) * grain;
            if !face {
                return coat * (0.82 + 0.25 * v);
            }
            let inner = if design.tufts > 5.5 {
                piece.tip * 0.72
            } else {
                piece.tip
            };
            // Deep in the hollow it is darker, and ribbed on a bat.
            let deep = 1.0 - 0.45 * (1.0 - ease(0.0, 0.55, v)) * (1.0 - off * 0.6);
            let rib = if bat && ((v * rows as f32).round() as usize).is_multiple_of(2) {
                0.72
            } else {
                1.0
            };
            (inner * deep * rib).lerp(coat, ease(0.62, 0.95, off).max(ease(0.86, 1.0, v)))
        },
    );
    let mut parts = vec![shell];
    let tufts = (design.tufts * (1.0 + 0.45 * extra.detail))
        .round()
        .clamp(0.0, 14.0) as usize;
    for which in 0..tufts {
        // Long pale hair that stands out of the hollow from its inner edge.
        let share = (which as f32 + 0.5) / tufts as f32;
        let u = 0.14 + 0.52 * share;
        let v = 0.10 + 0.10 * chance(which + 3);
        let from = place(u, v);
        let reach = high.min(size * 0.10) * (0.40 + 0.26 * chance(which + 11))
            / (1.0 + 3.0 * flop.max(0.0));
        let lean = Vec3::new(0.62 - 0.9 * share, 1.0, 0.42).normalize_or(Vec3::Y);
        let path = curve(
            &[
                from,
                from + lean * reach * 0.5 + Vec3::Z * reach * 0.10,
                from + lean * reach,
            ],
            3,
        );
        let own = piece.tip.lerp(Vec3::ONE, 0.25) * (0.84 + 0.22 * chance(which + 29));
        parts.push(blade(
            &path,
            Vec3::new(0.9, 0.0, 0.45),
            |at| size * 0.0052 * (1.0 - at).max(0.0).det_powf(0.7),
            |at| size * 0.0010 * (1.0 - at),
            |at, _| own * (0.74 + 0.30 * at),
        ));
    }
    let mut mesh = joined(parts);
    for at in &mut mesh.positions {
        *at = seat.at + stand * *at;
    }
    for out in &mut mesh.normals {
        *out = stand * *out;
    }
    let middle = seat.at + stand * super::craft::along(&spine, if long { 0.45 } else { 0.75 });
    let up = (middle - seat.at).normalize_or(Vec3::Y);
    let (near, far) = (0.02 * high, 0.30 * high);
    // Two rates that seldom meet: a flick now, a slow turn of the tip then.
    let rate = if long { [0.23, 0.045] } else { [0.31, 0.050] };
    let finish = if bat {
        Finish::dull(0.60)
    } else {
        Finish::FEATHER
    };
    let finish = finish.lit(piece.colour, piece.glow);
    let other = mirrored(&mesh);
    for (mesh, side) in [(mesh, 1.0), (other, -1.0)] {
        let hold = hung(body, grown, [seat.at, middle], side, rate).map(|[base, upper]| {
            let flip = Vec3::new(side, 1.0, 1.0);
            let rise = |at: Vec3| (at * flip - seat.at).dot(up);
            if long {
                grown
                    .moving
                    .push(Moving::swinging(upper, Vec3::X, 0.41, 0.09, 0.2 * side));
                let half = middle.distance(seat.at);
                Hold::Each(between(&mesh, [base, upper], |at| {
                    ease(half * 0.7, half * 1.4, rise(at))
                }))
            } else {
                Hold::Each(between(&mesh, [HEAD, base], |at| ease(near, far, rise(at))))
            }
        });
        grown.add(mesh, finish, &hold.unwrap_or(Hold::Joint(HEAD)));
    }
}

/// Fins of the sea folk where ears would be: a fan of spines with a scalloped
/// web between them.
fn fins(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let extra = piece.extra;
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.36);
    let long = size * piece.grown(Slider::Length, 0.098, 0.36);
    let seat = body.on_ray(
        Vec3::new(0.0, 0.272, 0.022),
        Vec3::new(1.0, 0.0, -0.10).normalize_or(Vec3::X),
    );
    let spines = (6.0 + extra.detail).round().clamp(3.0, 9.0) as usize;
    let fan = 1.02 * piece.grown(Slider::Width, 1.0, 0.22).min(1.7);
    let out = 0.62 + if extra.spread > 0.0 { 0.20 } else { 0.11 } * extra.spread;
    let back = facing(Vec3::Y, Vec3::Z);
    let tilt = 0.30 - 0.22 * extra.lean;
    let ray = |share: f32| {
        // From up and back over to down and back.
        let turn = tilt + (0.5 - share) * 2.0 * fan;
        let (sin, cos) = sin_cos(turn);
        let (hide, show) = sin_cos(out.clamp(0.05, 1.5));
        back * Vec3::new(hide * cos.max(0.2), sin, -show * cos).normalize_or(Vec3::NEG_Z)
    };
    let reach = |share: f32| {
        long * (0.62 + 0.50 * (PI * (share * 0.86 + 0.10)).det_sin()) * (1.0 - 0.22 * share)
    };
    let bend = 0.10 + if extra.curve > 0.0 { 0.14 } else { 0.04 } * extra.curve;
    let bow = |at: f32| Vec3::X * long * bend * at * (1.4 - at);
    let root =
        |share: f32| seat.at - seat.out * 0.004 * size + Vec3::Y * (0.5 - share) * size * 0.038;
    let place = |share: f32, at: f32| {
        let web = (share * (spines - 1) as f32).fract();
        let sag = 1.0 - 0.24 * at * at * (PI * web).det_sin();
        root(share) + ray(share) * reach(share) * at * sag + bow(at)
    };
    let web = sheet(
        [(spines - 1) * 3, 4],
        |u, v| place(1.0 - u, 0.96 * v),
        |_, v| size * (0.0030 - 0.0018 * v),
        |u, v, _| {
            let across = ((1.0 - u) * (spines - 1) as f32).fract();
            let glow = (PI * across).det_sin();
            piece.shade(ease(0.30, 1.0, v)) * (0.72 + 0.40 * glow) * (1.0 - 0.25 * bell(v * 4.0))
        },
    );
    let mut parts = vec![web];
    for which in 0..spines {
        let share = which as f32 / (spines - 1) as f32;
        let path: Vec<Vec3> = (0..=5)
            .map(|step| place(share, 1.10 * step as f32 / 5.0))
            .collect();
        parts.push(loft(
            &path,
            Vec3::X,
            5,
            |at, turn| {
                let (sin, cos) = sin_cos(turn);
                Vec2::new(cos, sin) * size * (0.0040 * (1.0 - at).det_powf(0.6) + 0.0002)
            },
            |at, _| piece.colour.lerp(piece.tip, 0.8 * ease(0.4, 1.0, at)) * (0.60 + 0.55 * at),
        ));
    }
    let mesh = joined(parts);
    let finish = Finish::dull(0.30).lit(piece.tip, piece.glow);
    let middle = place(0.4, 0.8);
    let other = mirrored(&mesh);
    for (mesh, side) in [(mesh, 1.0), (other, -1.0)] {
        let flip = Vec3::new(side, 1.0, 1.0);
        let hold = hung(body, grown, [seat.at, middle], side, [0.27, 0.0]).map(|[base, _]| {
            if let Some(last) = grown.moving.last_mut() {
                // A fin fans to and fro about its own height.
                *last = Moving::swinging(base, Vec3::Y, 0.27, 0.10, 0.06 * side);
            }
            Hold::Each(between(&mesh, [HEAD, base], |at| {
                ease(0.0, long * 0.35, (at * flip).distance(seat.at))
            }))
        });
        grown.add(mesh, finish, &hold.unwrap_or(Hold::Joint(HEAD)));
    }
}

/// Rings through the rim of a drawn-out ear.
fn rings(piece: &Piece, body: &Body, grown: &mut Grown) {
    const HOLES: [Vec3; 3] = [
        Vec3::new(0.0870, 0.2720, 0.0030),
        Vec3::new(0.0713, 0.2435, 0.0325),
        Vec3::new(0.0905, 0.2835, 0.0040),
    ];
    let count = (piece.extra.detail).round().clamp(0.0, 3.0) as usize;
    let gold = Finish {
        roughness: 0.22,
        ..Finish::STEEL
    };
    for &hole in &HOLES[..count] {
        let Seat {
            at,
            out,
            skin,
            cloth,
        } = body.on_head(hole);
        let wide = body.head * 0.0062;
        let ring = hoop(
            at + out * wide * 0.35,
            facing(
                Vec3::new(0.15, 1.0, 0.1).cross(out).normalize_or(Vec3::Z),
                out,
            ),
            14,
            |turn| {
                let (sin, cos) = sin_cos(turn);
                Vec3::new(sin, 0.0, cos) * wide
            },
            |_| round(Vec2::splat(body.head * 0.0011), 5),
            |_, _| piece.colour,
        );
        let ring = creased(&ring, TAU);
        let seat = Seat {
            at,
            out,
            skin,
            cloth,
        }
        .mirrored();
        grown.add(mirrored(&ring), gold, &Hold::Skin(seat.skin));
        grown.add(ring, gold, &Hold::Skin(skin));
    }
}
