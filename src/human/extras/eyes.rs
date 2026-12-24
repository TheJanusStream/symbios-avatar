//! Eyes nobody is born with: a cat's slit, a star, a lamp.
//!
//! A globe of its own in the place of the ordinary one, on the same joint, so
//! it looks and blinks as that one does.

use glam::Vec3;

use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::template::FIRST_LID;
use crate::mesh::PolyMesh;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Iris"),
    (Slider::Width, "Pupil width"),
    (Slider::Length, "Pupil height"),
    (Slider::Twist, "Pupil turned"),
    (Slider::Detail, "Rays"),
    (Slider::Spread, "Left, both, right"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    colour: [f32; 3],
    tip: [f32; 3],
    glow: f32,
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders: SLIDERS,
    }
}

const WHITE: [f32; 3] = [0.92, 0.91, 0.88];

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "eyes",
        label: "Eyes of another kind",
        group: "Eyes",
        styles: &[
            style("slit", "Cat", [0.78, 0.72, 0.16], WHITE, 0.0),
            style("goat", "Goat", [0.80, 0.56, 0.18], WHITE, 0.0),
            style("star", "Star", [0.96, 0.62, 0.20], WHITE, 0.0),
            style("heart", "Heart", [0.94, 0.40, 0.62], WHITE, 0.0),
            style("sparkle", "Sparkle", [0.30, 0.55, 0.95], WHITE, 0.0),
            style(
                "rings",
                "Rings",
                [0.62, 0.52, 0.86],
                [0.76, 0.70, 0.90],
                0.0,
            ),
            style(
                "void",
                "Black",
                [0.80, 0.08, 0.05],
                [0.02, 0.02, 0.025],
                0.7,
            ),
            style(
                "blank",
                "Blank and shining",
                [0.80, 0.94, 1.00],
                [0.84, 0.95, 1.00],
                0.8,
            ),
            style(
                "ember",
                "Ember",
                [1.00, 0.40, 0.06],
                [0.16, 0.05, 0.03],
                0.9,
            ),
            style(
                "robot",
                "Machine",
                [0.15, 0.85, 1.00],
                [0.10, 0.11, 0.13],
                1.0,
            ),
        ],
    },
    grow,
};

/// How many facets round a globe: enough for a star's five points.
const SEGMENTS: usize = 40;

/// Half the gap between the two rings that carry an edge, in radians.
const EDGE: f32 = 0.010;

/// The pupil's edge as a polar angle, at an azimuth round the gaze: zero toward
/// `+X`, a quarter turn up.
fn pupil(kind: &str, turn: f32) -> f32 {
    let (sin, cos) = (turn.det_sin(), turn.det_cos());
    let rounded = |across: f32, up: f32, power: f32| {
        ((cos.abs() / across).det_powf(power) + (sin.abs() / up).det_powf(power))
            .det_powf(-1.0 / power)
    };
    let pointed = |points: f32, inner: f32, outer: f32, sharp: f32| {
        let share = (turn - std::f32::consts::FRAC_PI_2) * points / std::f32::consts::TAU;
        let off = (share - share.round()).abs() * 2.0;
        inner + (outer - inner) * (1.0 - off).det_powf(sharp)
    };
    match kind {
        "slit" => rounded(0.050, 0.42, 1.25),
        "goat" => rounded(0.33, 0.095, 3.5),
        "star" => pointed(5.0, 0.115, 0.330, 1.15),
        "sparkle" => pointed(4.0, 0.060, 0.400, 1.9),
        "heart" => {
            let bow = 2.0 - 2.0 * sin + sin * cos.abs().sqrt() / (sin + 1.4);
            0.090 * bow.max(0.75)
        }
        "ember" => rounded(0.040, 0.36, 1.25),
        "robot" => 0.080,
        "rings" => 0.062,
        "void" => 0.100,
        _ => 0.0,
    }
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let kind = piece.style.name;
    let limbus = piece.grown(Slider::Size, 0.52, 0.16).clamp(0.2, 1.05);
    let wide = piece.grown(Slider::Width, 1.0, 0.45);
    let tall = piece.grown(Slider::Length, 1.0, 0.25);
    let rays = (1.0 + 0.6 * piece.extra.detail).max(0.0);
    let twist = 0.35 * piece.extra.twist;
    let side = piece.extra.spread;
    // The pupil keeps inside the iris whatever is asked of it.
    let edge: Vec<f32> = (0..SEGMENTS)
        .map(|segment| {
            let turn = std::f32::consts::TAU * segment as f32 / SEGMENTS as f32 - twist;
            let (sin, cos) = (turn.det_sin(), turn.det_cos());
            let stretch = ((cos * wide).powi(2) + (sin * tall).powi(2)).sqrt();
            (pupil(kind, turn) * stretch).clamp(0.004, limbus - 0.10)
        })
        .collect();
    let radius = body.shaped.globe;
    let globe = |rings: &[Vec<f32>], colour: &dyn Fn(usize, usize, Vec3) -> Vec3, capped: bool| {
        band(radius, rings, colour, capped)
    };
    let same = |at: f32| vec![at; SEGMENTS];
    let between = |share: f32| -> Vec<f32> {
        edge.iter()
            .map(|&from| from + EDGE + (limbus - 0.05 - from - EDGE) * share)
            .collect()
    };
    // The lid's own shadow, which no light here draws.
    let shade = |out: Vec3| 1.0 - 0.40 * ramp(0.02, 0.44, out.y);
    let (iris, white) = (piece.colour, piece.tip);
    let dark = if matches!(kind, "blank") {
        iris
    } else {
        Vec3::new(0.012, 0.012, 0.016)
    };
    let rim = if kind == "void" { white } else { iris * 0.22 };

    let pupil = globe(
        &[
            edge.iter().map(|at| at * 0.5).collect(),
            edge.iter().map(|at| at - EDGE).collect(),
            edge.iter().map(|at| at + EDGE).collect(),
        ],
        &|ring, _, out| {
            if ring < 3 {
                dark * shade(out)
            } else {
                iris * shade(out)
            }
        },
        true,
    );
    let shares = [0.0, 0.12, 0.26, 0.42, 0.58, 0.74, 0.88, 1.0];
    let disc = globe(
        &shares.map(between),
        &|ring, segment, out| {
            let share = shares[ring];
            let fibre =
                1.0 + 0.13 * rays * if segment % 2 == 0 { 1.0 } else { -1.0 } * (1.0 - 0.5 * share);
            let lit = match kind {
                // Bright and dark by turns.
                "rings" => return if ring % 2 == 0 { iris * 0.38 } else { iris } * shade(out),
                // Two bright rings, the outer one broken into dashes.
                "robot" => {
                    let on = matches!(ring, 1 | 2) || (matches!(ring, 5 | 6) && segment % 10 < 7);
                    if on { 1.0 } else { 0.10 }
                }
                "blank" => 1.0,
                _ => (0.78 + 0.50 * (1.0 - share).powi(2) + 0.12 * share) * fibre,
            };
            iris * lit * shade(out) * (1.0 + 0.25 * ramp(0.0, 0.4, -out.y))
        },
        false,
    );
    let ball = globe(
        &[
            same(limbus - 0.05),
            same(limbus - 0.012),
            same(limbus + 0.018),
            same(0.80f32.max(limbus + 0.05)),
            same(1.15),
            same(1.6),
            same(2.2),
        ],
        &|ring, _, out| match ring {
            0 | 1 => (if kind == "blank" { iris } else { rim }) * shade(out),
            _ => white * shade(out),
        },
        false,
    );

    // A glowing eye's iris is a lamp, its white is not, unless it has none.
    let wet = Finish::dull(0.08);
    let lamp = wet.lit(iris, piece.glow);
    for index in 0..2 {
        if (index == 0 && side >= 0.5) || (index == 1 && side <= -0.5) {
            continue;
        }
        let joint = FIRST_LID + 4 + index;
        let middle = body.joint(joint);
        let hold = Hold::Joint(joint);
        for (mesh, finish) in [
            (&pupil, if kind == "blank" { lamp } else { wet }),
            (&disc, lamp),
            (&ball, if kind == "blank" { lamp } else { wet }),
        ] {
            let mut mesh = mesh.clone();
            for at in &mut mesh.positions {
                *at += middle;
            }
            grown.add(mesh, finish, &hold);
        }
        grown.eyes[index] = true;
    }
}

fn ramp(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A band of a ball round `+Z`, ring by ring from the gaze outward, each ring
/// given as its polar angle at every segment. `capped` closes it at the gaze.
fn band(
    radius: f32,
    rings: &[Vec<f32>],
    colour: &dyn Fn(usize, usize, Vec3) -> Vec3,
    capped: bool,
) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let (mut colours, mut normals) = (Vec::new(), Vec::new());
    let mut put = |mesh: &mut PolyMesh, ring: usize, segment: usize, out: Vec3| {
        colours.push(colour(ring, segment, out));
        normals.push(out);
        mesh.push_vertex(out * radius)
    };
    for (ring, polars) in rings.iter().enumerate() {
        for (segment, polar) in polars.iter().enumerate() {
            let turn = std::f32::consts::TAU * segment as f32 / SEGMENTS as f32;
            let flat = polar.det_sin();
            let out = Vec3::new(
                flat * turn.det_cos(),
                flat * turn.det_sin(),
                polar.det_cos(),
            );
            put(&mut mesh, ring, segment, out);
        }
    }
    let at = |ring: usize, segment: usize| (ring * SEGMENTS + segment % SEGMENTS) as u32;
    for ring in 1..rings.len() {
        for segment in 0..SEGMENTS {
            mesh.push_face([
                at(ring - 1, segment),
                at(ring, segment),
                at(ring, segment + 1),
                at(ring - 1, segment + 1),
            ]);
        }
    }
    if capped {
        let middle = put(&mut mesh, 0, 0, Vec3::Z);
        for segment in 0..SEGMENTS {
            mesh.push_face([middle, at(0, segment), at(0, segment + 1)]);
        }
    }
    mesh.set_colours(colours);
    mesh.set_normals(normals);
    mesh
}
