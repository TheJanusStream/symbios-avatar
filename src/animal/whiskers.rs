//! Whiskers: a fan of stiff hairs on either lip, as a cat has them.
//!
//! They stand where the coat has its dark spots (see `Chart::whisker`), in
//! three rows with every other one between the hairs of its neighbours. Drawn
//! with the eyes and the teeth, coloured by its points: they cost no sheet and
//! no draw of their own.

use glam::Vec3;

use super::page::Page;
use super::parts::{OF_HEAD, held};
use super::sculpt::{HeadFrame, Sculpt, mouth_at};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::Piece;
use crate::mesh::PolyMesh;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Droop"),
    (Slider::Spread, "Spread"),
];

const fn style(name: &'static str, label: &'static str, colour: [f32; 3]) -> Style {
    Style {
        name,
        label,
        colour,
        tip: colour,
        glow: 0.0,
        sliders: SLIDERS,
    }
}

/// The long hairs of the lips.
pub const WHISKERS: Kind = Kind {
    name: "whiskers",
    label: "Whiskers",
    group: "Head",
    styles: &[
        style("fan", "A cat's fan", [0.93, 0.92, 0.88]),
        style("short", "Short", [0.16, 0.14, 0.13]),
    ],
};

/// How many hairs a row has, from the lip up.
const ROWS: [usize; 3] = [3, 3, 2];
/// How many pieces a hair is bent in.
const BENDS: usize = 4;
/// How far apart they stand along the lip and up it, in shares of the head.
const APART: [f32; 2] = [0.030, 0.021];

/// The whiskers of a page's head, `tall` metres at the withers.
pub(super) fn grow(piece: &Piece, page: &Page, hoofed: bool, tall: f32) -> PolyMesh {
    let head = HeadFrame::of(page);
    let sculpt = Sculpt::of(page, hoofed);
    let reach = if piece.style.name == "short" {
        0.26
    } else {
        0.62
    };
    let long = piece.grown(Slider::Length, reach, 0.40);
    let thick = piece.grown(Slider::Width, 0.0044, 0.30);
    let droop = piece.moved(Slider::Curve, 0.16, 0.14);
    let spread = piece.grown(Slider::Spread, 1.0, 0.30);
    let root = Vec3::from_array(piece.extra.colour.unwrap_or(piece.style.colour));
    let tip = Vec3::from_array(piece.extra.tip.unwrap_or(root.into()));

    let mut mesh = PolyMesh::new();
    for (row, many) in ROWS.into_iter().enumerate() {
        for hair in 0..many {
            let z = 0.785 + (hair as f32 - 0.5 * (row % 2) as f32 + 0.5) * APART[0];
            let y = mouth_at(page, z) + 0.018 + row as f32 * APART[1];
            // From outside in to just under the skin.
            let mut x = 0.30;
            while x > 0.02 && sculpt.skin(head.at(x, y, z)) > -0.004 * head.long() {
                x -= 0.004;
            }
            // The first of a row is the longest, and the upper ones stand up.
            let own = long * (1.0 - 0.16 * hair as f32) * (1.0 - 0.10 * row as f32);
            let up = (row as f32 - 0.9) * 0.24 * spread + 0.05;
            let back = 0.42 - 0.16 * hair as f32 * spread;
            for side in [-1.0f32, 1.0] {
                let first = mesh.positions.len() as u32;
                for at in 0..=BENDS {
                    let share = at as f32 / BENDS as f32;
                    let run = own * share;
                    let place = head.at(
                        side * (x + run * (1.0 - 0.12 * share)),
                        y + run * (up - droop * share * share),
                        z - run * back * (0.55 + 0.45 * share),
                    ) * tall;
                    let colour = root.lerp(tip, share);
                    if at == BENDS {
                        mesh.positions.push(place);
                        mesh.colours.push(colour);
                        continue;
                    }
                    let half = thick * (1.0 - 0.72 * share) * head.long() * tall;
                    for corner in 0..3 {
                        let turn = std::f32::consts::TAU * corner as f32 / 3.0;
                        // They run sideways: their section stands along the head.
                        let off =
                            head.up() * turn.det_cos() + head.forward() * (turn.det_sin() * side);
                        mesh.positions.push(place + off * half);
                        mesh.colours.push(colour);
                    }
                }
                for at in 0..BENDS as u32 {
                    for corner in 0..3 {
                        let (a, b) = (first + at * 3 + corner, first + at * 3 + (corner + 1) % 3);
                        if at as usize == BENDS - 1 {
                            mesh.faces.push(vec![a, first + BENDS as u32 * 3, b]);
                        } else {
                            mesh.faces.push(vec![a, a + 3, b + 3, b]);
                        }
                    }
                }
            }
        }
    }
    mesh.skin = vec![held(OF_HEAD); mesh.positions.len()];
    let normals = mesh.vertex_normals();
    mesh.set_normals(normals);
    mesh
}
