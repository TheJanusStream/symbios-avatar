//! What floats over a head or behind it: rings, rays, stones and stars.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::craft::{chance, crystal, ease, faceted, facing, glint, hoop, joined, round};
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::sin_cos;
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const RING: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Width, "Thickness"),
    (Slider::Lean, "Tilt"),
    (Slider::Place, "Height"),
];

const RICH: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Lean, "Tilt"),
    (Slider::Place, "Height"),
    (Slider::Detail, "How many"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "halo",
        label: "Halo",
        group: "Head",
        styles: &[
            style(
                "ring",
                "Ring of light",
                [[1.0, 0.84, 0.42], [1.0, 0.95, 0.75]],
                0.85,
                RING,
            ),
            style(
                "rays",
                "Sun rays",
                [[1.0, 0.76, 0.36], [1.0, 0.90, 0.62]],
                0.35,
                RICH,
            ),
            style(
                "broken",
                "Broken ring",
                [[0.60, 0.10, 0.16], [1.0, 0.34, 0.22]],
                0.60,
                RICH,
            ),
            style(
                "stones",
                "Circling stones",
                [[0.30, 0.31, 0.36], [0.45, 0.85, 1.0]],
                0.75,
                RICH,
            ),
            style(
                "stars",
                "Circling stars",
                [[1.0, 0.88, 0.50], [1.0, 0.97, 0.85]],
                0.75,
                RICH,
            ),
            style(
                "tech",
                "Holographic ring",
                [[0.20, 0.78, 1.0], [0.75, 0.97, 1.0]],
                0.80,
                RICH,
            ),
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    if piece.style.name == "rays" {
        return rays(piece, body, grown);
    }
    let crown = body.on_head(Vec3::new(0.0, 0.413, 0.022));
    let head = body.head;
    let thick = head * piece.grown(Slider::Width, 1.0, 0.45);
    let long = piece.grown(Slider::Length, 1.0, 0.32);
    let middle = crown.at + Vec3::Y * head * piece.moved(Slider::Place, 0.058, 0.032);
    // One that hangs as low as the head goes round it, not through it.
    let low = ease(0.022, -0.012, piece.moved(Slider::Place, 0.058, 0.032));
    let least = if low > 0.0 {
        let band = body.band(0.360, 0.350, 0.012 * head);
        band.reach(0.0).max(band.reach(TAU / 2.0)) * low
    } else {
        0.0
    };
    let radius = (head * piece.grown(Slider::Size, 0.102, 0.35)).max(least);
    let axis = Vec3::new(0.0, 1.0, -0.12 + 0.25 * piece.extra.lean).normalize_or(Vec3::Y);
    let stand = facing(axis, Vec3::Z);
    let flat = |wide: f32| {
        move |turn: f32| {
            let (sin, cos) = sin_cos(turn);
            Vec3::new(sin, 0.0, cos) * wide
        }
    };
    let Some(joint) = body.attach(HEAD, middle, Role::Helper) else {
        return;
    };
    let hold = Hold::Joint(joint);
    let light = |colour: Vec3, share: f32| Finish::dull(0.3).lit(colour, share);
    match piece.style.name {
        "broken" => {
            grown.moving.push(Moving::turning(joint, axis, 0.018));
            // Pieces of what was one ring, some of them fallen out of line.
            let count = (6.0 + 1.5 * piece.extra.detail).round().clamp(3.0, 10.0) as usize;
            let (mut shards, mut cores) = (Vec::new(), Vec::new());
            for which in 0..count {
                let span = TAU / count as f32 * (0.50 + 0.36 * chance(which + 3)) * long.min(1.6);
                let from = TAU * (which as f32 + 0.25 * chance(which + 9)) / count as f32;
                let slip = (chance(which + 17) - 0.5) * radius * 0.26;
                let out = (chance(which + 23) - 0.35) * radius * 0.16;
                let place = |turn: f32, at: f32| {
                    let (sin, cos) = sin_cos(turn);
                    let flat = Vec3::new(sin, 0.0, cos) * (radius + out);
                    middle + stand * (flat + Vec3::Y * slip * (0.4 + at))
                };
                let bar = thick * 0.0054;
                shards.push(shard(
                    [from, span],
                    which,
                    place,
                    axis,
                    [bar * 0.80, bar * 1.5],
                    piece,
                ));
                cores.push(shard(
                    [from + span * 0.03, span * 0.94],
                    which,
                    place,
                    axis,
                    [bar * 0.30, bar * 1.72],
                    piece,
                ));
            }
            for core in &mut cores {
                core.paint(piece.tip);
            }
            grown.add(joined(shards), Finish::dull(0.34), &hold);
            grown.add(joined(cores), light(piece.tip, piece.glow), &hold);
        }
        "stones" | "stars" => {
            grown.moving.push(Moving::turning(joint, axis, 0.055));
            let star = piece.style.name == "stars";
            let count = (7.0 + 2.0 * piece.extra.detail).round().clamp(2.0, 13.0) as usize;
            let (mut solid, mut lit) = (Vec::new(), Vec::new());
            for which in 0..count {
                let turn = TAU * (which as f32 + 0.4 * chance(which + 5)) / count as f32;
                let (sin, cos) = sin_cos(turn);
                let over = (chance(which + 31) - 0.5) * 0.034 * head;
                let at = middle + stand * (Vec3::new(sin, 0.0, cos) * radius + Vec3::Y * over);
                let own = head
                    * 0.0135
                    * (0.62 + 0.75 * chance(which + 12))
                    * piece.grown(Slider::Width, 1.0, 0.30);
                let out = stand * Vec3::new(sin, 0.0, cos);
                if star {
                    lit.push(little_star(at, out, own * 1.25, long, piece, which));
                } else {
                    let up = Vec3::new(chance(which) - 0.5, 1.2, chance(which + 50) - 0.5)
                        .normalize_or(Vec3::Y);
                    let (tall, wide) = (own * 2.6 * long, own * 0.74);
                    // A double-ended stone, lit where its two halves meet.
                    let dark = [piece.colour * 0.7, piece.colour * 1.6];
                    solid.push(crystal(at + up * own * 0.16, up, [tall, wide], dark, which));
                    solid.push(crystal(
                        at - up * own * 0.16,
                        -up,
                        [tall * 0.7, wide],
                        dark,
                        which + 40,
                    ));
                    lit.push(crystal(
                        at - up * own * 0.42,
                        up,
                        [own * 1.05, wide * 0.86],
                        [piece.tip; 2],
                        which,
                    ));
                }
            }
            if !solid.is_empty() {
                grown.add(joined(solid), Finish::dull(0.45), &hold);
            }
            grown.add(joined(lit), light(piece.tip, piece.glow), &hold);
        }
        "tech" => {
            grown.moving.push(Moving::turning(joint, axis, 0.035));
            let bar = thick * 0.0013;
            let tall = head * 0.0135 * long;
            let line = |over: f32, wide: f32| {
                let at = middle + axis * over;
                hoop(
                    at,
                    stand,
                    52,
                    flat(wide),
                    |_| round(Vec2::splat(bar), 3),
                    |_, _| piece.tip,
                )
            };
            let lines = joined([line(tall * 0.5, radius), line(-tall * 0.5, radius)]);
            grown.add(lines, light(piece.tip, piece.glow), &hold);
            // A wall of light between them, and marks round it.
            let veil = hoop(
                middle,
                stand,
                52,
                flat(radius),
                |_| {
                    let half = tall * 0.5;
                    vec![
                        Vec2::new(0.0, -half),
                        Vec2::new(0.0, half),
                        Vec2::new(-bar, half),
                        Vec2::new(-bar, -half),
                    ]
                },
                |_, _| piece.colour,
            );
            grown.add_veil(veil, light(piece.colour, piece.glow * 0.8), &hold);
            let count = (24.0 + 6.0 * piece.extra.detail).round().clamp(8.0, 42.0) as usize;
            let marks = (0..count).filter(|which| which % 6 != 5).map(|which| {
                let turn = TAU * which as f32 / count as f32;
                let great = which % 6 == 0;
                let tall = tall * if great { 0.62 } else { 0.30 };
                let (sin, cos) = sin_cos(turn);
                let out = stand * Vec3::new(sin, 0.0, cos);
                let side = out.cross(axis) * bar * if great { 2.6 } else { 1.2 };
                block(
                    middle + out * (radius + bar * 5.0),
                    [out * bar * 0.6, axis * tall * 0.5, side],
                    piece.tip,
                )
            });
            // They turn the other way.
            let marks = joined(marks);
            let marks_on = body.attach(HEAD, middle, Role::Helper).unwrap_or(joint);
            if marks_on != joint {
                grown.moving.push(Moving::turning(marks_on, axis, -0.055));
            }
            grown.add(marks, light(piece.tip, piece.glow), &Hold::Joint(marks_on));
        }
        _ => {
            grown.moving.push(Moving::turning(joint, axis, 0.05));
            let bar = thick * 0.0058;
            let mesh = hoop(
                middle,
                stand,
                44,
                flat(radius),
                |_| round(Vec2::new(bar, bar * 0.72), 6),
                |_, side| piece.shade(if side == 3 { 1.0 } else { 0.25 }),
            );
            grown.add(mesh, light(piece.colour, piece.glow), &hold);
        }
    }
}

/// A bar with six faces: its half sides as three arrows.
fn block(middle: Vec3, [a, b, c]: [Vec3; 3], colour: Vec3) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    for z in [-1.0, 1.0] {
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            mesh.push_vertex(middle + a * x + b * y + c * z);
        }
    }
    let faces: [[u32; 4]; 6] = [
        [3, 2, 1, 0],
        [4, 5, 6, 7],
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
    ];
    let inward = a.cross(b).dot(c) < 0.0;
    for mut face in faces {
        if inward {
            face.reverse();
        }
        mesh.push_face(face);
    }
    mesh.paint(colour);
    faceted(&mesh, |_, _, own| own)
}

/// A piece broken out of a ring: a bent bar with flat sides and jagged ends.
fn shard(
    [from, span]: [f32; 2],
    which: usize,
    place: impl Fn(f32, f32) -> Vec3,
    axis: Vec3,
    [tall, wide]: [f32; 2],
    piece: &Piece,
) -> PolyMesh {
    const STEPS: usize = 6;
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for step in 0..=STEPS {
        let at = step as f32 / STEPS as f32;
        for (corner, (y, x)) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            // Each corner of an end breaks off somewhere else.
            let rough = 0.20 * chance(which * 11 + corner + step);
            let at = if step == 0 {
                rough
            } else if step == STEPS {
                1.0 - rough
            } else {
                at
            };
            let turn = from + span * at;
            let here = place(turn, at);
            let out = (place(turn + 0.02, at) - place(turn - 0.02, at))
                .cross(axis)
                .normalize_or(Vec3::X);
            mesh.push_vertex(here + axis * y * tall + out * x * wide);
            colours.push(piece.colour * (0.75 + 0.45 * chance(which * 5 + corner + step * 3)));
        }
    }
    for step in 0..STEPS as u32 {
        for corner in 0..4 {
            let next = (corner + 1) % 4;
            let at = step * 4;
            mesh.push_face([at + corner, at + 4 + corner, at + 4 + next, at + next]);
        }
    }
    mesh.push_face([0, 1, 2, 3]);
    let last = STEPS as u32 * 4;
    mesh.push_face([last + 3, last + 2, last + 1, last]);
    mesh.set_colours(colours);
    faceted(&mesh, |_, _, own| own)
}

/// A star of five points with a raised middle, its face outward.
fn little_star(at: Vec3, out: Vec3, wide: f32, long: f32, piece: &Piece, which: usize) -> PolyMesh {
    let stand = facing(out, Vec3::Y);
    let mut mesh = PolyMesh::new();
    let front = mesh.push_vertex(at + out * wide * 0.32);
    let back = mesh.push_vertex(at - out * wide * 0.32);
    for point in 0..10 {
        let (sin, cos) = sin_cos(TAU * point as f32 / 10.0);
        let reach = wide
            * if point % 2 == 0 {
                0.62 + 0.46 * long
            } else {
                0.44
            };
        mesh.push_vertex(at + stand * Vec3::new(sin, 0.0, cos) * reach);
    }
    for point in 0..10u32 {
        let next = (point + 1) % 10;
        mesh.push_face([front, 2 + point, 2 + next]);
        mesh.push_face([back, 2 + next, 2 + point]);
    }
    mesh.paint(piece.shade(chance(which + 4)));
    faceted(&mesh, |face, _, own| glint(own, face + which * 9, 0.22))
}

/// A sun behind the head, as old painters gave their saints: a ring, and rays
/// from it, long and short by turns.
fn rays(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let head = body.head;
    let size = head * piece.grown(Slider::Size, 1.0, 0.32);
    let long = piece.grown(Slider::Length, 1.0, 0.36);
    let thick = piece.grown(Slider::Width, 1.0, 0.36);
    let back = body.on_ray(Vec3::new(0.0, 0.325, super::skull::MIDDLE), Vec3::NEG_Z);
    let middle = back.at + Vec3::new(0.0, 0.028 * piece.extra.place, -0.034) * head;
    let axis = Vec3::new(0.0, 0.16 * piece.extra.lean, 1.0).normalize_or(Vec3::Z);
    let stand = facing(axis, Vec3::Y);
    let Some(joint) = body.attach(HEAD, middle, Role::Helper) else {
        return;
    };
    grown.moving.push(Moving::turning(joint, axis, 0.012));
    let radius = 0.128 * size;
    let gold = Finish {
        roughness: 0.26,
        ..Finish::STEEL
    }
    .lit(piece.colour, piece.glow);
    let ring = |radius: f32, bar: f32, tall: f32| {
        hoop(
            middle,
            stand,
            48,
            move |turn| {
                let (sin, cos) = sin_cos(turn);
                Vec3::new(sin, 0.0, cos) * radius
            },
            move |_| round(Vec2::new(bar, tall), 4),
            |_, side| piece.shade(if side == 1 { 0.9 } else { 0.2 }),
        )
    };
    let mut parts = vec![
        ring(radius, 0.0052 * size * thick, 0.0036 * size),
        ring(radius * 0.86, 0.0017 * size * thick, 0.0017 * size),
    ];
    let count = (16.0 + 3.0 * piece.extra.detail).round().clamp(7.0, 25.0) as usize * 2;
    for which in 0..count {
        let turn = TAU * which as f32 / count as f32;
        let (sin, cos) = sin_cos(turn);
        let out = stand * Vec3::new(sin, 0.0, cos);
        let great = which % 2 == 0;
        let own = size * long * if great { 0.082 } else { 0.046 };
        let half = size * thick * if great { 0.0074 } else { 0.0046 };
        let side = out.cross(axis);
        let from = middle + out * radius * 1.075;
        // A long lozenge with a ridge down its middle.
        let mut ray = PolyMesh::new();
        let ridge = axis * half * 0.55;
        let waist = from + out * own * 0.24;
        for at in [
            from,
            waist + side * half,
            from + out * own,
            waist - side * half,
            waist + ridge,
            waist - ridge,
        ] {
            ray.push_vertex(at);
        }
        for [a, b] in [[0u32, 1], [1, 2], [2, 3], [3, 0]] {
            ray.push_face([4, a, b]);
            ray.push_face([5, b, a]);
        }
        ray.paint(piece.shade(if great { 0.3 } else { 0.7 }));
        let turned = {
            let area = (waist + side * half - from).cross(ridge);
            // Outward faces, whichever way the lozenge was wound.
            area.dot(side) < 0.0
        };
        if turned {
            for face in &mut ray.faces {
                face.reverse();
            }
        }
        parts.push(faceted(&ray, |face, _, own| glint(own, face / 2, 0.12)));
    }
    grown.add(joined(parts), gold, &Hold::Joint(joint));
}
