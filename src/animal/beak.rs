//! A beak: what a griffin has for a muzzle.
//!
//! Two horns, one over the upper jaw and one over the lower, drawn round the
//! muzzle the animal has: a short one makes an eagle's, a long one a stork's.
//! The lower is carried by the jaw and opens with it.

use glam::Vec3;

use super::bones::CRANIUM;
use super::hide::JAW;
use super::page::Page;
use super::sculpt::{HeadFrame, mouth_at};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::{Finish, Grown, Hold, Piece};
use crate::mesh::PolyMesh;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Breadth"),
    (Slider::Curve, "Hook"),
];

const fn style(name: &'static str, label: &'static str, [colour, tip]: [[f32; 3]; 2]) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.0,
        sliders: SLIDERS,
    }
}

/// What a bird has for a muzzle.
pub const BEAK: Kind = Kind {
    name: "beak",
    label: "Beak",
    group: "Head",
    styles: &[
        style("eagle", "Eagle", [[0.93, 0.68, 0.16], [0.30, 0.27, 0.24]]),
        style("raven", "Raven", [[0.10, 0.10, 0.12], [0.16, 0.16, 0.18]]),
        style("parrot", "Parrot", [[0.16, 0.15, 0.16], [0.55, 0.50, 0.45]]),
        style("duck", "Duck", [[0.90, 0.56, 0.14], [0.70, 0.40, 0.12]]),
    ],
};

/// What makes one bird's beak and not another's, in shares of its own length.
struct Cut {
    /// How far past the muzzle it reaches, in shares of the head.
    past: f32,
    /// How high it stands over the muzzle's root, in shares of the head.
    high: f32,
    /// How far its tip hangs below the mouth's line.
    hook: f32,
    /// Where along it the upper line begins to fall.
    falls: f32,
    /// How broad it is at the tip against its root.
    broad: f32,
}

fn cut(style: &str) -> Cut {
    match style {
        "raven" => Cut {
            past: 0.22,
            high: 0.02,
            hook: 0.02,
            falls: 0.45,
            broad: 0.0,
        },
        "parrot" => Cut {
            past: 0.05,
            high: 0.09,
            hook: 0.21,
            falls: 0.18,
            broad: 0.0,
        },
        "duck" => Cut {
            past: 0.16,
            high: 0.0,
            hook: -0.01,
            falls: 0.0,
            broad: 1.15,
        },
        _ => Cut {
            past: 0.13,
            high: 0.015,
            hook: 0.12,
            falls: 0.34,
            broad: 0.0,
        },
    }
}

/// How many rows a half has, root to tip.
const ROWS: usize = 12;
/// How sharp the ridge along the back of an upper half is.
const KEEL: f32 = 0.92;
/// How many points its round side has.
const ROUND: usize = 11;

/// Grows a beak round the muzzle of a page, `tall` metres at the withers.
pub(super) fn grow(piece: &Piece, page: &Page, tall: f32, grown: &mut Grown) {
    let head = HeadFrame::of(page);
    let cut = cut(piece.style.name);
    let size = piece.grown(Slider::Size, 1.0, 0.18);
    let broad = piece.grown(Slider::Width, size, 0.22);
    // From just before the eye to past the nose.
    let from = page.eye[0] + page.eye[3] * 1.75;
    let nose = page.skull[super::page::SKULL - 1][0] + page.snout();
    let long = (nose + cut.past - from) * piece.grown(Slider::Length, size, 0.28);
    let hook = cut.hook * size + 0.05 * piece.extra.curve;
    let [_, middle, up, down, side, _] = page.skull_at(from);
    let base = [
        middle + up + cut.high * size,
        middle - down,
        side * broad * 0.94 + 0.010,
    ];
    let lips = |along: f32| mouth_at(page, along.min(nose));

    // At a share of the length: along the head, the upper line, the mouth's,
    // the lower line, and half its width.
    let row = |share: f32| -> [f32; 5] {
        let along = from + long * share;
        let seam = lips(along);
        // What the muzzle has there has to go inside.
        let [_, middle, up, down, side, _] = page.skull_at(along.min(nose));
        let inside = if along < nose { 1.0 } else { 0.0 };
        let near = ((nose - along) / 0.06).clamp(0.0, 1.0) * inside;
        let falls = ((share - cut.falls) / (1.0 - cut.falls)).clamp(0.0, 1.0);
        let round = (1.0 - falls * falls).max(0.0).sqrt();
        let end = seam - hook;
        let top = end + (base[0] - end) * (1.0 - 0.22 * share) * (0.12 + 0.88 * round);
        let top = if share >= 1.0 { end } else { top };
        let bottom = seam - (seam - base[1] + 0.010) * (1.0 - share).det_powf(0.7) * 0.86;
        let point = (1.0 - share * share).max(0.0).sqrt();
        let half =
            base[2] * (point * (1.0 - cut.broad.min(1.0)) + cut.broad * (0.86 + 0.14 * share));
        let half = if share >= 1.0 { half * 0.55 } else { half };
        [
            along,
            top.max((middle + up + 0.010) * near + top * (1.0 - near)),
            seam,
            bottom.min((middle - down - 0.008) * near + bottom * (1.0 - near)),
            half.max((side + 0.008) * near),
        ]
    };
    // The upper half's edge follows the tip down over the lower one.
    let edge = |share: f32| {
        let over = ((share - 0.62) / 0.38).clamp(0.0, 1.0);
        hook.max(0.0) * over * over
    };
    let colour = |share: f32, light: f32| piece.shade((share * 1.5 - 0.35).clamp(0.0, 1.0)) * light;

    let mut half = |upper: bool| {
        let last = if upper { 1.0 } else { 0.86 };
        let mut mesh = PolyMesh::new();
        let mut colours = Vec::new();
        for at in 0..=ROWS {
            let share = last * at as f32 / ROWS as f32;
            let [along, top, seam, bottom, wide] = row(share);
            let (seam, far, wide) = if upper {
                (seam - edge(share), top, wide)
            } else {
                // It tapers sooner, and shuts inside the upper one.
                let own = at as f32 / ROWS as f32;
                let taper = 1.0 - (1.0 - cut.broad.min(1.0)) * own * own;
                (seam - 0.004, bottom, wide * 0.90 * taper.max(0.04))
            };
            for k in 0..ROUND {
                let turn = std::f32::consts::PI * k as f32 / (ROUND - 1) as f32;
                let (sin, cos) = (turn.det_sin(), turn.det_cos());
                // A keel along the back of an upper half that is no duck's.
                let keel = if upper && cut.broad == 0.0 { KEEL } else { 1.1 };
                let across = cos.signum() * cos.abs().det_powf(keel);
                let up = seam + (far - seam) * sin.max(0.0).det_powf(0.82);
                mesh.push_vertex(head.at(across * wide, up, along) * tall);
                colours.push(colour(share, 0.86 + 0.14 * sin));
            }
        }
        let quad = |a: usize, b: usize, c: usize, d: usize| {
            if upper { [d, c, b, a] } else { [a, b, c, d] }.map(|at| at as u32)
        };
        for at in 0..ROWS {
            for k in 0..ROUND - 1 {
                let (a, b) = (at * ROUND + k, at * ROUND + k + 1);
                mesh.push_face(quad(a, a + ROUND, b + ROUND, b));
            }
        }
        // The roof and the floor of the mouth, with corners of their own.
        let first = mesh.vertex_count();
        for at in 0..=ROWS {
            for k in [0, ROUND - 1] {
                let place = mesh.positions[at * ROUND + k];
                mesh.push_vertex(place);
                colours.push(Vec3::new(0.42, 0.16, 0.15));
            }
        }
        for at in 0..ROWS {
            let (a, b) = (first + at * 2, first + at * 2 + 1);
            mesh.push_face(quad(a, b, b + 2, a + 2));
        }
        mesh.set_colours(colours);
        let normals = mesh.vertex_normals();
        mesh.set_normals(normals);
        let carrier = if upper { CRANIUM } else { JAW };
        let skin = crate::rig::Influence {
            joint: carrier as u16,
            weight: 1.0,
        };
        let mut hold = crate::mesh::VertexSkin::default();
        hold[0] = skin;
        grown.add(mesh, Finish::HORN, &Hold::Skin(hold));
    };
    half(true);
    half(false);

    // The nostrils: a dark leaf on either side near the root.
    for side in [-1.0f32, 1.0] {
        let [along, top, seam, _, wide] = row(0.20);
        let at = head.at(side * wide * 0.86, seam + (top - seam) * 0.62, along) * tall;
        let run = head.forward();
        let out = (Vec3::X * side + head.up() * 0.55).normalize();
        let up = run.cross(out);
        let size = 0.024 * head.long() * tall;
        let mut mesh = PolyMesh::new();
        for k in 0..8 {
            let turn = std::f32::consts::TAU * k as f32 / 8.0;
            mesh.push_vertex(
                at + out * (0.35 * size)
                    + run * (turn.det_cos() * size * 1.5)
                    + up * (turn.det_sin() * size * 0.7),
            );
        }
        mesh.push_face((0..8).collect::<Vec<u32>>());
        mesh.paint(Vec3::splat(0.05));
        mesh.set_normals(vec![out; 8]);
        let mut hold = crate::mesh::VertexSkin::default();
        hold[0] = crate::rig::Influence {
            joint: CRANIUM as u16,
            weight: 1.0,
        };
        grown.add(mesh, Finish::HORN, &Hold::Skin(hold));
    }
}
