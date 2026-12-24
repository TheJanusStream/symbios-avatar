//! What sits in the middle of a brow: an eye, a jewel, a plate with a rune.

use std::f32::consts::TAU;

use glam::{Quat, Vec2, Vec3};

use super::craft::{ease, egg, facing, hoop, joined, loft, sheet, stone};
use super::seat::Body;
use super::skull::MIDDLE;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Kind, Slider, Style};
use crate::face::EyeParams;
use crate::face::eye::iris_of;
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "brow",
        label: "Brow",
        group: "Face",
        styles: &[
            Style {
                name: "eye",
                label: "Third eye",
                colour: [0.95, 0.70, 0.18],
                tip: [0.55, 0.16, 0.05],
                glow: 0.0,
                sliders: &[
                    (Slider::Size, "Size"),
                    (Slider::Length, "Length"),
                    (Slider::Width, "Open"),
                    (Slider::Twist, "Turn"),
                    (Slider::Curve, "Iris size"),
                    (Slider::Place, "Height"),
                ],
            },
            Style {
                name: "gem",
                label: "Jewel",
                colour: [0.10, 0.52, 0.42],
                tip: [0.98, 0.80, 0.46],
                glow: 0.0,
                sliders: &[
                    (Slider::Size, "Size"),
                    (Slider::Length, "Length"),
                    (Slider::Width, "Breadth"),
                    (Slider::Spread, "Side stones apart"),
                    (Slider::Place, "Height"),
                    (Slider::Detail, "More side stones"),
                ],
            },
            Style {
                name: "rune",
                label: "Rune plate",
                colour: [0.34, 0.36, 0.42],
                tip: [0.35, 0.85, 1.0],
                glow: 0.85,
                sliders: &[
                    (Slider::Size, "Size"),
                    (Slider::Length, "Height"),
                    (Slider::Width, "Breadth"),
                    (Slider::Place, "Height on the brow"),
                    (Slider::Detail, "Which rune"),
                ],
            },
            Style {
                name: "scales",
                label: "Dragon scales",
                colour: [0.10, 0.36, 0.33],
                tip: [0.55, 0.80, 0.52],
                glow: 0.0,
                sliders: &[
                    (Slider::Size, "Size of a scale"),
                    (Slider::Length, "Length"),
                    (Slider::Curve, "Stand up"),
                    (Slider::Spread, "Over the temples"),
                    (Slider::Place, "Height"),
                    (Slider::Detail, "More rows"),
                ],
            },
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    match piece.style.name {
        "gem" => jewel(piece, body, grown),
        "rune" => plate(piece, body, grown),
        "scales" => scales(piece, body, grown),
        _ => eye(piece, body, grown),
    }
}

/// The spot of the brow at an angle from the front and a height.
fn spot(body: &Body, turn: f32, height: f32) -> super::seat::Seat {
    let (sin, cos) = sin_cos(turn);
    body.on_ray(Vec3::new(0.0, height, MIDDLE), Vec3::new(sin, 0.0, cos))
}

/// An eye in lids of the wearer's own skin, standing upright, that looks about.
fn eye(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    const SEGMENTS: usize = 20;
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.32);
    let long = size * 0.0128 * piece.grown(Slider::Length, 1.0, 0.18);
    let open = (0.52 * piece.grown(Slider::Width, 1.0, 0.24)).min(0.95);
    let seat = spot(body, 0.0, 0.338 + 0.008 * piece.extra.place);
    let turn = std::f32::consts::FRAC_PI_6 * piece.extra.twist;
    // Local axes: along the eye, out of the brow, across it.
    let stand = facing(seat.out, super::craft::swung(Vec3::Y, seat.out, turn));
    let ball = long * 1.10;
    // Out far enough that no skin stands in front of it anywhere.
    let proud = (0..8)
        .map(|step| {
            let (sin, cos) = sin_cos(TAU * step as f32 / 8.0);
            let off = stand * Vec3::new(sin * open, 0.0, cos) * long;
            (nearest(body, seat.at + off).0 - seat.at - off).dot(seat.out)
        })
        .fold(0.0f32, f32::max);
    let middle = seat.at + seat.out * (proud - ball * 0.46);
    let iris = (1.0 + 0.16 * piece.extra.curve).clamp(0.5, 1.6);
    let params = EyeParams {
        inner: piece.colour.to_array(),
        outer: piece.tip.to_array(),
        ring: (piece.tip * 0.30).to_array(),
        ..EyeParams::default()
    };
    // Its colours are a person's eye's, its gaze out of the brow.
    let polars = [
        0.0f32, 0.09, 0.175, 0.20, 0.27, 0.36, 0.455, 0.485, 0.53, 0.75, 1.15, 1.6,
    ];
    let profile: Vec<Vec2> = polars
        .iter()
        .rev()
        .map(|&polar| {
            let (sin, cos) = sin_cos((polar * iris).min(1.7));
            Vec2::new(if polar == 0.0 { 0.0 } else { sin }, cos) * ball
        })
        .collect();
    let stations = polars.len() - 1;
    let globe = super::craft::turned(middle, stand, &profile, SEGMENTS, |station, round| {
        let (sin, cos) = sin_cos(polars[stations - station]);
        let (side, up) = sin_cos(round);
        iris_of(Vec3::new(sin * side, sin * up, cos), &params) * 1.05
    });
    let wet = Finish::dull(0.05).lit(piece.colour, piece.glow);
    let hold = body.attach(crate::human::HEAD, middle, Role::Helper);
    if let Some(joint) = hold {
        let axis = stand * Vec3::new(0.35, 0.0, 1.0);
        grown
            .moving
            .push(Moving::swinging(joint, axis, 0.083, 0.20, 0.0));
    }
    grown.add(globe, wet, &Hold::Joint(hold.unwrap_or(crate::human::HEAD)));

    // The lids: from the line of lashes over the globe out into the skin.
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    let tone = body.tone;
    for ring in 0..4 {
        for step in 0..SEGMENTS {
            let (sin, cos) = sin_cos(TAU * step as f32 / SEGMENTS as f32);
            // An almond: pointed above and below.
            let across = sin * sin.abs().det_powf(0.35) * open;
            let along = cos;
            let wide = [0.93, 1.06, 1.34, 1.72][ring];
            let at = Vec2::new(across * [1.0, 1.22, 1.75, 2.5][ring], along * wide) * long;
            let lift = (ball * ball - at.length_squared()).max(0.0).sqrt() * 1.015;
            let point = match ring {
                0 | 1 => {
                    let over = [0.0, 0.17][ring] * long;
                    middle + stand * Vec3::new(at.x, lift.max(ball * 0.40) + over, at.y)
                }
                _ => {
                    let flat = seat.at + stand * Vec3::new(at.x, 0.0, at.y);
                    let found = nearest(body, flat);
                    let place = found.0 + found.1 * [0.0, 0.0, 0.16, -0.03][ring] * long;
                    // Over the globe wherever that still reaches.
                    let over = lift + 0.08 * long - (place - middle).dot(seat.out);
                    let covers = lift > 0.0 && ring == 2;
                    place + seat.out * if covers { over.max(0.0) } else { 0.0 }
                }
            };
            mesh.push_vertex(point);
            colours.push(tone * [0.14, 0.42, 0.94, 1.0][ring]);
        }
    }
    for ring in 0..3 {
        for step in 0..SEGMENTS {
            let next = (step + 1) % SEGMENTS;
            let of = |ring: usize, step: usize| (ring * SEGMENTS + step) as u32;
            mesh.push_face([
                of(ring, step),
                of(ring + 1, step),
                of(ring + 1, next),
                of(ring, next),
            ]);
        }
    }
    mesh.set_colours(colours);
    // With the skull, as the globe is: a raised brow slides under them both.
    grown.add(mesh, Finish::SKIN, &Hold::Joint(crate::human::HEAD));
}

/// The skin nearest a place in the person's own space, and the way it faces.
fn nearest(body: &Body, at: Vec3) -> (Vec3, Vec3) {
    // The brow is close to a ball there: walk to it over the reference head.
    let mut guess = Vec3::new(0.0, 0.338, 0.12);
    let mut found = body.on_ray(Vec3::new(0.0, guess.y, MIDDLE), Vec3::Z);
    for _ in 0..4 {
        let off = (at - found.at).reject_from(found.out) / body.head;
        guess += off;
        let way = Vec3::new(guess.x, 0.0, guess.z - MIDDLE).normalize_or(Vec3::Z);
        found = body.on_ray(Vec3::new(0.0, guess.y, MIDDLE), way);
        guess.z = MIDDLE + (guess.z - MIDDLE).max(0.05);
    }
    (found.at, found.out)
}

/// A cut stone in a gold setting, smaller ones in a line beside it.
fn jewel(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.34);
    let long = piece.grown(Slider::Length, 1.0, 0.24);
    let wide = piece.grown(Slider::Width, 1.0, 0.20);
    let height = 0.336 + 0.009 * piece.extra.place;
    let pairs = (2.0 + piece.extra.detail).round().clamp(0.0, 5.0) as usize;
    let gold = Finish {
        roughness: 0.24,
        ..Finish::STEEL
    };
    let gem = Finish::GEM.lit(piece.colour, piece.glow.max(0.08));
    let mut set = |body: &Body, turn: f32, radii: Vec2, which: usize| {
        let arch = 0.010 * (turn * 1.4).det_cos();
        let seat = spot(body, turn, height - 0.010 + arch);
        let stand = facing(seat.out, Vec3::Y);
        let hold = Hold::Skin(seat.skin);
        let cut = stone(
            seat.at + seat.out * radii.x * 0.18,
            stand,
            radii,
            radii.x * 0.62,
            piece.colour,
            which,
        );
        grown.add(cut, gem, &hold);
        let rim = hoop(
            seat.at,
            stand,
            if which == 0 { 20 } else { 10 },
            |turn| {
                let (sin, cos) = sin_cos(turn);
                Vec3::new(sin * radii.x, 0.0, cos * radii.y)
            },
            |_| {
                let bar = radii.x * 0.20;
                vec![
                    Vec2::new(bar * 1.5, -bar),
                    Vec2::new(bar * 0.9, bar * 1.0),
                    Vec2::new(-bar * 0.2, bar * 1.25),
                    Vec2::new(-bar, -bar),
                ]
            },
            |_, side| piece.tip * if side == 2 { 1.0 } else { 0.86 },
        );
        grown.add(rim, gold, &hold);
    };
    set(body, 0.0, Vec2::new(0.0072 * wide, 0.0108 * long) * size, 0);
    for which in 1..=pairs {
        let turn =
            (0.10 + 0.115 * which as f32 * wide.min(1.6)) * piece.grown(Slider::Spread, 1.0, 0.16);
        let share = 0.0043 - 0.00045 * which as f32;
        for side in [turn, -turn] {
            set(body, side, Vec2::splat(share * size * wide.min(1.5)), which);
        }
    }
}

/// Which lines make a rune, on a field one wide and two high.
const RUNES: [&[[f32; 4]]; 7] = [
    &[
        [0.0, -0.9, 0.0, 0.9],
        [0.0, 0.25, 0.42, 0.65],
        [0.0, 0.25, -0.42, 0.65],
    ],
    &[
        [-0.3, -0.9, -0.3, 0.9],
        [-0.3, 0.9, 0.35, 0.40],
        [0.35, 0.40, -0.3, 0.05],
        [-0.3, 0.05, 0.38, -0.9],
    ],
    &[
        [0.0, 0.9, 0.40, 0.45],
        [0.40, 0.45, 0.0, 0.0],
        [0.0, 0.0, -0.40, 0.45],
        [-0.40, 0.45, 0.0, 0.9],
        [0.0, 0.0, 0.0, -0.9],
    ],
    &[
        [0.0, 0.90, 0.42, 0.22],
        [0.42, 0.22, -0.42, -0.22],
        [-0.42, -0.22, 0.0, -0.90],
        [0.0, 0.90, -0.42, 0.22],
        [-0.42, 0.22, 0.42, -0.22],
        [0.42, -0.22, 0.0, -0.90],
    ],
    &[
        [0.0, -0.9, 0.0, 0.9],
        [-0.42, 0.45, 0.0, 0.9],
        [0.42, 0.45, 0.0, 0.9],
    ],
    &[
        [0.30, 0.9, -0.30, 0.25],
        [-0.30, 0.25, 0.30, -0.25],
        [0.30, -0.25, -0.30, -0.9],
    ],
    &[
        [-0.35, -0.9, -0.35, 0.9],
        [0.35, -0.9, 0.35, 0.9],
        [-0.35, 0.35, 0.35, -0.35],
        [-0.35, -0.35, 0.35, 0.35],
    ],
];

/// A small shield of metal bent to the brow, a rune burning in it.
fn plate(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = piece.grown(Slider::Size, 1.0, 0.24);
    let tall = 0.0190 * size * piece.grown(Slider::Length, 1.0, 0.18);
    let wide = 0.0142 * size * piece.grown(Slider::Width, 1.0, 0.24);
    let middle = 0.342 + 0.008 * piece.extra.place;
    let hold = Hold::Skin(spot(body, 0.0, middle).skin);
    let skin = |x: f32, y: f32, off: f32| {
        // Low spots of the brow are bridged: the plate is stiff.
        let seat = spot(body, x * wide / 0.095, middle + y * tall);
        seat.at + seat.out * off * body.head
    };
    let outline = |u: f32, v: f32| {
        // Broad above, drawn in to a point below.
        let half =
            1.0 - 0.10 * ease(0.75, 1.0, v) - 0.92 * (1.0 - ease(-0.10, 0.62, v)).det_powf(1.5);
        let y = v * 2.0 - 1.0 + 0.16 * (1.0 - (u * 2.0 - 1.0).abs()) * ease(0.7, 1.0, v);
        Vec2::new((u * 2.0 - 1.0) * half, y)
    };
    let body_of = sheet(
        [6, 7],
        |u, v| {
            let at = outline(u, v);
            let rim = (u - 0.5).abs() > 0.45 || !(0.05..=0.95).contains(&v);
            skin(at.x, at.y, if rim { 0.0008 } else { 0.0030 })
        },
        |_, _| 0.0014 * body.head,
        |u, v, _| {
            let rim = (u - 0.5).abs() > 0.45 || !(0.05..=0.95).contains(&v);
            piece.colour * if rim { 1.45 } else { 0.86 + 0.22 * v }
        },
    );
    let metal = Finish {
        roughness: 0.34,
        ..Finish::STEEL
    };
    grown.add(body_of, metal, &hold);
    let which = (3.0 + piece.extra.detail).round().clamp(0.0, 6.0) as usize;
    let lines = RUNES[which].iter().map(|&[ax, ay, bx, by]| {
        let place = |t: f32| {
            skin(
                (ax + (bx - ax) * t) * 0.92,
                0.10 + (ay + (by - ay) * t) * 0.62,
                0.0039,
            )
        };
        let path = [place(0.0), place(0.5), place(1.0)];
        let across = (path[2] - path[0]).cross(Vec3::Z).normalize_or(Vec3::X);
        loft(
            &path,
            across,
            4,
            |_, turn| {
                let (sin, cos) = sin_cos(turn);
                Vec2::new(cos * 0.0013, sin * 0.0007) * body.head * size
            },
            |_, _| piece.tip,
        )
    });
    grown.add(
        joined(lines),
        Finish::dull(0.3).lit(piece.tip, piece.glow),
        &hold,
    );
}

/// Scales that come out of the skin over the brow and run down the temples.
fn scales(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = piece.grown(Slider::Size, 1.0, 0.20).min(2.4);
    let rows = (4.0 + piece.extra.detail).round().clamp(1.0, 7.0) as usize;
    let reach = (1.02 + 0.13 * piece.extra.spread).clamp(0.45, 1.45);
    let step = 0.0098 * size;
    let mut parts = Vec::new();
    let mut skins = Vec::new();
    for row in 0..rows {
        let across = step / 0.090;
        let count = (reach / across) as usize;
        for at in 0..=count {
            for side in [1.0f32, -1.0] {
                let turn = (at as f32 + 0.5 * (row % 2) as f32) * across;
                if side < 0.0 && turn == 0.0 {
                    continue;
                }
                // A widow's peak in the middle, falling away to the temples.
                let share = turn / reach;
                let edge = 0.352 - 0.010 * (1.0 - (share * 6.0).min(1.0)) - 0.040 * share * share;
                let height = edge + row as f32 * step * 0.72 + 0.008 * piece.extra.place;
                let small = 1.0 - 0.45 * share - if row == 0 { 0.25 } else { 0.0 };
                if share > 1.0 || small < 0.2 {
                    continue;
                }
                let seat = spot(body, turn * side, height);
                let stand = facing(seat.out, Vec3::NEG_Y);
                let wide = step * 0.62 * small * body.head;
                let long = wide * 1.55 * piece.grown(Slider::Length, 1.0, 0.22);
                let lift = 0.24 + 0.16 * piece.extra.curve;
                let mut scale = PolyMesh::new();
                let mut colours = Vec::new();
                let own = piece
                    .colour
                    .lerp(piece.tip, 0.55 * super::craft::chance(at * 13 + row * 5));
                for (x, y, z, tone) in [
                    (0.0, -0.05, -0.55, 0.60),
                    (0.95, -0.12, -0.10, 0.70),
                    (0.62, -0.02, 0.55, 0.90),
                    (0.0, lift.max(0.02), 1.0, 1.25),
                    (-0.62, -0.02, 0.55, 0.90),
                    (-0.95, -0.12, -0.10, 0.70),
                    (0.0, 0.30, 0.20, 1.05),
                ] {
                    scale.push_vertex(seat.at + stand * Vec3::new(x * wide, y * wide, z * long));
                    colours.push(own * tone);
                    skins.push(seat.skin);
                }
                for edge in 0..6u32 {
                    scale.push_face([6, (edge + 1) % 6, edge]);
                }
                scale.set_colours(colours);
                scale.set_normals(scale.vertex_normals());
                parts.push(scale);
            }
        }
    }
    let mesh = joined(parts);
    if !mesh.is_empty() {
        grown.add(
            mesh,
            Finish::dull(0.22).lit(piece.tip, piece.glow),
            &Hold::Each(skins),
        );
    }
}

/// A teardrop of stone on a short chain, for circlets.
pub(super) fn drop(at: Vec3, long: f32, colour: Vec3) -> PolyMesh {
    let turn = Quat::IDENTITY;
    let mut mesh = egg(at, turn, Vec3::new(0.42, 1.0, 0.36) * long, [4, 6], |_| {
        colour
    });
    for point in &mut mesh.positions {
        let rise = ((point.y - at.y) / long).clamp(-1.0, 1.0);
        let slim = 1.0 - 0.55 * ease(-0.2, 1.0, rise);
        point.x = at.x + (point.x - at.x) * slim;
        point.z = at.z + (point.z - at.z) * slim;
    }
    super::craft::faceted(&mesh, |face, _, own| {
        super::craft::glint(own, face * 5 + 3, 0.4)
    })
}
