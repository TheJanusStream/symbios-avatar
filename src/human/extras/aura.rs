//! Small things that float round a body: a few of them, on three rings that
//! turn at their own pace, so no two seem to go together.

use glam::{Vec3, Vec3Swizzles};

use super::make::{chance, crystal, sheet};
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size of each"),
    (Slider::Spread, "Distance"),
    (Slider::Length, "How far up and down"),
    (Slider::Place, "Height"),
    (Slider::Twist, "Speed"),
    (Slider::Detail, "How many"),
];

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "aura",
        label: "Aura",
        group: "Body",
        styles: &[
            Style {
                name: "motes",
                label: "Fireflies",
                colour: [1.0, 0.80, 0.30],
                tip: [1.0, 0.96, 0.72],
                glow: 0.9,
                sliders: SLIDERS,
            },
            Style {
                name: "leaves",
                label: "Leaves",
                colour: [0.30, 0.48, 0.12],
                tip: [0.88, 0.52, 0.12],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "petals",
                label: "Petals",
                colour: [0.93, 0.52, 0.64],
                tip: [1.0, 0.88, 0.92],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "runes",
                label: "Runes",
                colour: [0.20, 0.62, 1.0],
                tip: [0.72, 0.95, 1.0],
                glow: 0.9,
                sliders: SLIDERS,
            },
            Style {
                name: "snow",
                label: "Snowflakes",
                colour: [0.70, 0.86, 1.0],
                tip: [0.96, 0.99, 1.0],
                glow: 0.3,
                sliders: SLIDERS,
            },
            Style {
                name: "shards",
                label: "Floating stones",
                colour: [0.52, 0.47, 0.50],
                tip: [0.86, 0.82, 0.80],
                glow: 0.0,
                sliders: SLIDERS,
            },
        ],
    },
    grow,
};

/// The joint the rings hang from: the pelvis, so they stay with the body.
const PELVIS: usize = 0;

/// How many rings there are.
const RINGS: usize = 3;

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let name = piece.style.name;
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.35);
    let plain = match name {
        "motes" => 24.0,
        "runes" => 12.0,
        "shards" => 13.0,
        "snow" => 15.0,
        _ => 22.0,
    };
    let many = (plain * piece.grown(Slider::Detail, 1.0, 0.28))
        .round()
        .clamp(3.0, 60.0) as usize;
    let away = body.scale * piece.grown(Slider::Spread, 0.50, 0.20);
    let middle = body.scale * (0.98 + 0.16 * piece.extra.place);
    let tall = body.scale * piece.grown(Slider::Length, 0.66, 0.28);
    let speed = 0.028 * (1.0 + 0.6 * piece.extra.twist);
    let mut rings = Vec::new();
    for ring in 0..RINGS {
        let at = Vec3::new(0.0, middle + tall * (ring as f32 - 1.0) * 0.5, 0.0);
        let Some(joint) = body.attach(PELVIS, at, Role::Helper) else {
            return;
        };
        let axis = Vec3::new(0.10, 1.0, 0.06 - 0.08 * ring as f32);
        let pace = speed * [1.0, -0.72, 1.35][ring];
        grown.moving.push(Moving::turning(joint, axis, pace));
        rings.push(joint);
    }
    let mut meshes = vec![PolyMesh::new(); RINGS];
    for which in 0..many {
        let [a, b, c, d] = [0, 1, 2, 3].map(|of| chance(which * 7 + of * 131 + 5));
        // Even turns of the golden angle never line up.
        let turn = which as f32 * 2.399_963 + a * 0.5;
        let ring = which % RINGS;
        let high = middle + tall * ((ring as f32 - 1.0) * 0.5 + (b - 0.5) * 0.62) * 0.95;
        let out = away * (0.86 + 0.42 * c);
        // Wider about the arms, whatever the height.
        let at = Vec3::new(
            turn.det_cos() * out * 1.10,
            high.max(0.08 * body.scale),
            turn.det_sin() * out * 0.92,
        );
        let outward = Vec3::new(at.x, 0.0, at.z).normalize_or(Vec3::Z);
        let tilt = Vec3::new(a - 0.5, b - 0.5, c - 0.5) * 2.0;
        let own = 0.75 + 0.55 * d;
        meshes[ring].append(&match name {
            "motes" => mote(piece, at, 0.0092 * size * own),
            "runes" => rune(piece, at, [outward, Vec3::Y], 0.046 * size, which),
            "snow" => flake(
                piece,
                at,
                [(outward + tilt * 0.5).normalize_or(outward), tilt],
                0.032 * size * own,
            ),
            "shards" => shard(piece, at, tilt, 0.042 * size * own),
            _ => leaf(piece, at, tilt, 0.066 * size * own, d, name == "petals"),
        });
    }
    let light = piece.colour.lerp(piece.tip, 0.5);
    let finish = match name {
        "motes" | "runes" | "snow" => Finish::dull(0.3).lit(light, piece.glow),
        "shards" => Finish::dull(0.75).lit(light, piece.glow),
        _ => Finish::dull(0.55).lit(light, piece.glow),
    };
    for (mesh, joint) in meshes.into_iter().zip(rings) {
        if !mesh.is_empty() {
            grown.add(mesh, finish, &Hold::Joint(joint));
        }
    }
}

/// A grain of light: eight faces.
pub(super) fn mote(piece: &Piece, at: Vec3, wide: f32) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let points = [
        Vec3::Y * 1.35,
        Vec3::X,
        Vec3::Z,
        Vec3::NEG_X,
        Vec3::NEG_Z,
        Vec3::NEG_Y * 1.35,
    ];
    for point in points {
        mesh.push_vertex(at + point * wide);
    }
    for side in 0..4u32 {
        let (a, b) = (1 + side, 1 + (side + 1) % 4);
        mesh.push_face([0, b, a]);
        mesh.push_face([5, a, b]);
    }
    mesh.set_colours(vec![
        piece.tip,
        piece.colour,
        piece.tip,
        piece.colour,
        piece.tip,
        piece.colour,
    ]);
    mesh
}

/// A leaf or a petal: folded along its middle and curled.
fn leaf(piece: &Piece, at: Vec3, tilt: Vec3, long: f32, age: f32, petal: bool) -> PolyMesh {
    let ahead = (tilt + Vec3::new(0.2, 0.1, 0.3)).normalize_or(Vec3::X);
    let over = Vec3::new(at.x * 2.0, 0.7 + age, at.z * 2.0) + tilt.yzx() * 0.9;
    let out = (over - ahead * over.dot(ahead)).normalize_or(ahead.any_orthonormal_vector());
    let side = out.cross(ahead);
    let widths = if petal {
        [0.10, 0.62, 0.78, 0.42]
    } else {
        [0.04, 0.60, 0.46, 0.0]
    };
    let tone = piece.colour.lerp(piece.tip, age);
    sheet([4, 3], |row, column| {
        let on = [0.0, 0.36, 0.72, 1.0][row];
        let across = (column as f32 - 1.0) * widths[row] * 0.5;
        let notch = if petal && row == 3 && column == 1 {
            0.86
        } else {
            1.0
        };
        let curl = 0.30 * on * on + across.abs() * 0.45;
        let point = at + (ahead * (on * notch - 0.5) - side * across + out * curl) * long;
        let shade = if petal {
            piece.tip.lerp(piece.colour, 0.25 + 0.75 * (1.0 - on))
        } else {
            tone * if column == 1 { 0.78 } else { 1.05 }
        };
        (point, shade)
    })
}

/// A rune: a few strokes of light on one upright plate of air, drawn from
/// both sides.
pub(super) fn rune(
    piece: &Piece,
    at: Vec3,
    [out, up]: [Vec3; 2],
    high: f32,
    which: usize,
) -> PolyMesh {
    const GLYPHS: [&[[f32; 4]]; 8] = [
        &[
            [-0.3, -1.0, -0.3, 1.0],
            [-0.3, 1.0, 0.45, 0.45],
            [-0.3, 0.35, 0.45, -0.2],
        ],
        &[
            [0.0, -1.0, 0.0, 1.0],
            [0.0, 1.0, 0.5, 0.4],
            [0.0, 1.0, -0.5, 0.4],
        ],
        &[
            [-0.4, -1.0, -0.4, 1.0],
            [0.4, -1.0, 0.4, 1.0],
            [-0.4, 0.35, 0.4, -0.25],
        ],
        &[[-0.45, -0.9, 0.45, 0.9], [-0.45, 0.9, 0.45, -0.9]],
        &[
            [0.0, 1.0, -0.5, 0.35],
            [-0.5, 0.35, 0.0, -0.3],
            [0.0, -0.3, 0.5, 0.35],
            [0.5, 0.35, 0.0, 1.0],
            [0.0, -0.3, -0.4, -1.0],
            [0.0, -0.3, 0.4, -1.0],
        ],
        &[
            [-0.35, -1.0, -0.35, 1.0],
            [-0.35, 1.0, 0.4, 0.5],
            [0.4, 0.5, -0.35, 0.0],
            [-0.35, 0.0, 0.45, -1.0],
        ],
        &[[0.0, -1.0, 0.0, 1.0], [-0.45, -0.45, 0.45, 0.45]],
        &[
            [-0.4, 1.0, 0.35, 0.33],
            [0.35, 0.33, -0.35, -0.33],
            [-0.35, -0.33, 0.4, -1.0],
        ],
    ];
    let side = up.cross(out).normalize_or(Vec3::X);
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for &[x0, y0, x1, y1] in GLYPHS[which % GLYPHS.len()] {
        let (from, to) = (side * x0 + up * y0, side * x1 + up * y1);
        let along = (to - from).normalize_or(up);
        let across = along.cross(out).normalize_or(side);
        let first = mesh.vertex_count() as u32;
        // Cut on a slant at both ends, like something carved.
        for (end, hand, share) in [
            (from, -1.0, -0.12),
            (from, 1.0, 0.02),
            (to, 1.0, 0.12),
            (to, -1.0, -0.02),
        ] {
            mesh.push_vertex(at + (end + across * hand * 0.095 + along * share) * high);
            colours.push(if end == to { piece.tip } else { piece.colour });
        }
        mesh.push_face([first, first + 1, first + 2, first + 3]);
    }
    mesh.set_colours(colours);
    mesh
}

/// A flake of snow: three crossed needles with small branches.
pub(super) fn flake(piece: &Piece, at: Vec3, [out, tilt]: [Vec3; 2], wide: f32) -> PolyMesh {
    let (u, v) = out.any_orthonormal_pair();
    let start = tilt.x * 2.0;
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for arm in 0..6 {
        let turn = start + std::f32::consts::TAU * arm as f32 / 6.0;
        let ahead = u * turn.det_cos() + v * turn.det_sin();
        let side = v * turn.det_cos() - u * turn.det_sin();
        // A needle that widens to a small spearhead.
        let first = mesh.vertex_count() as u32;
        for (along, across, tone) in [
            (0.0, 0.0, 0.0),
            (0.52, 0.10, 0.6),
            (0.68, 0.24, 1.0),
            (1.0, 0.0, 1.0),
            (0.68, -0.24, 1.0),
            (0.52, -0.10, 0.6),
        ] {
            mesh.push_vertex(at + (ahead * along + side * across) * wide);
            colours.push(piece.shade(tone));
        }
        mesh.push_face([first, first + 1, first + 5]);
        mesh.push_face([first + 1, first + 2, first + 3, first + 4, first + 5]);
    }
    mesh.set_colours(colours);
    mesh
}

/// A splinter of stone, pointed at both ends.
fn shard(piece: &Piece, at: Vec3, tilt: Vec3, long: f32) -> PolyMesh {
    let ahead = (Vec3::Y + tilt * 0.35).normalize_or(Vec3::Y);
    let mut mesh = crystal(
        at,
        ahead,
        [long * 0.75, long * 0.42, 0.22],
        4,
        [piece.colour, piece.tip],
    );
    mesh.append(&crystal(
        at + ahead * long * 0.02,
        -ahead,
        [long * 1.15, long * 0.40, 0.12],
        4,
        [piece.colour, piece.colour * 0.7],
    ));
    mesh
}
