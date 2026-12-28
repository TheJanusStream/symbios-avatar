//! Quills: stiff pointed hairs as thick as they are few, a hedgehog's coat or a
//! porcupine's train.
//!
//! They are drawn as what they are and not as fur: each a thin spike of its own,
//! light at its root, dark across its middle and light again at its tip. Where
//! one stands is found on this very animal, evenly over the skin of its back,
//! so a long back has more of them and not wider gaps.

use glam::Vec3;

use super::coat::step;
use super::hide::Hide;
use super::skin::Skin;
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::make::chance;
use crate::human::extras::{Finish, Grown, Hold, Piece};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::texture::shade::srgb;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Spread, "Unruliness"),
    (Slider::Lean, "Standing up"),
    (Slider::Detail, "Number of quills"),
];

const fn style(name: &'static str, label: &'static str) -> Style {
    Style {
        name,
        label,
        colour: [0.20, 0.15, 0.11],
        tip: [0.86, 0.78, 0.62],
        glow: 0.0,
        sliders: SLIDERS,
    }
}

/// The stiff hairs of the back.
pub const QUILLS: Kind = Kind {
    name: "quills",
    label: "Quills",
    group: "Hair",
    styles: &[
        style("hedgehog", "Hedgehog's"),
        style("porcupine", "Porcupine's"),
    ],
};

/// How a design's quills stand.
struct Cut {
    /// How many there are.
    many: f32,
    /// How long one is and half how thick, in withers' heights.
    long: f32,
    thick: f32,
    /// How far they lie down along the back: nought upright, one flat.
    lies: f32,
}

/// How much of a place on the neutral animal has quills, and how long they are
/// there against the longest.
fn there(style: &str, at: Vec3, out: Vec3) -> [f32; 2] {
    let side = 0.655 - 0.05 * step(-0.2, 0.1, at.z);
    let above = step(side - 0.02, side + 0.02, at.y) * step(-0.60, -0.30, out.y);
    if style == "porcupine" {
        let back = step(0.05, -0.25, at.z);
        return [
            above * step(0.12, 0.02, at.z),
            0.35 + 0.65 * back * step(0.62, 0.90, at.y),
        ];
    }
    // From the brow back: the neutral animal's lies over the ears.
    let brow = step(0.50, 0.47, at.z - (at.y - 1.18) * 0.9);
    let neck = at.z > 0.10;
    let nape = if neck {
        step(-0.1, 0.25, out.y) * step(0.90, 0.96, at.y - at.z * 0.35)
    } else {
        1.0
    };
    let short = 0.62 + 0.38 * step(0.42, 0.10, at.z);
    [above * brow * nape, short]
}

/// Grows quills on a body whose `skin` is done, `tall` metres at the withers and
/// with these `inks`, as light: what is not asked for is the coat's.
pub(super) fn grow(piece: &Piece, skin: &Skin, tall: f32, inks: [Vec3; 2], grown: &mut Grown) {
    let porcupine = piece.style.name == "porcupine";
    let cut = if porcupine {
        Cut {
            many: 330.0,
            long: 0.50,
            thick: 0.0085,
            lies: 0.80,
        }
    } else {
        Cut {
            many: 760.0,
            long: 0.215,
            thick: 0.0088,
            lies: 0.50,
        }
    };
    let long = piece.grown(Slider::Length, cut.long * tall, 0.35);
    let thick = piece.grown(Slider::Width, cut.thick * tall, 0.30);
    let wild = piece.grown(Slider::Spread, 0.20, 0.45);
    let lies = (cut.lies - 0.18 * piece.extra.lean).clamp(0.0, 0.95);
    let many = piece.grown(Slider::Detail, cut.many, 0.20) as usize;
    let own = |asked: Option<[f32; 3]>, ink: Vec3| asked.map_or_else(|| srgb(ink), Vec3::from);
    let dark = own(piece.extra.colour, inks[0]);
    let light = own(piece.extra.tip, inks[1]);

    let hide = Hide::get();
    // The hide's triangles that have any, and how much skin lies before each.
    let mut sum = 0.0;
    let mut ground = Vec::new();
    for &triangle in &hide.triangles {
        let t = triangle.map(|corner| usize::from(hide.corners[corner as usize].point));
        if t.iter().any(|&point| hide.level[point] != 0.0) {
            continue;
        }
        let middle = t.iter().map(|&point| hide.points[point]).sum::<Vec3>() / 3.0;
        let [a, b, c] = t.map(|point| hide.points[point]);
        let out = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let [share, size] = there(piece.style.name, middle, out);
        if share < 0.5 {
            continue;
        }
        let [a, b, c] = t.map(|point| skin.points[point]);
        sum += (b - a).cross(c - a).length() * 0.5;
        ground.push((sum, t, size));
    }
    if ground.is_empty() {
        return;
    }
    // Strewn with a gap to every other: about as wide as this many have room.
    let gap = (sum / many as f32).sqrt() * 0.72;
    let mut mesh = PolyMesh::new();
    let (mut holds, mut colours) = (Vec::<VertexSkin>::new(), Vec::new());
    let mut stands: Vec<Vec3> = Vec::new();
    for tried in 0..many * 4 {
        if stands.len() >= many {
            break;
        }
        let draw = |of: usize| chance(tried * 6 + of + 11);
        // Fine enough to tell every triangle from the next.
        let to = (draw(0) + draw(1) / 251.0).fract() * sum;
        let on = ground
            .partition_point(|own| own.0 < to)
            .min(ground.len() - 1);
        let (_, t, size) = ground[on];
        let (mut u, mut v) = (draw(2), draw(3));
        if u + v > 1.0 {
            (u, v) = (1.0 - u, 1.0 - v);
        }
        let mixed = |of: &[Vec3]| of[t[0]] * (1.0 - u - v) + of[t[1]] * u + of[t[2]] * v;
        let at = mixed(&skin.points);
        if stands
            .iter()
            .any(|other| other.distance_squared(at) < gap * gap)
        {
            continue;
        }
        stands.push(at);
        let out = mixed(&skin.normals).normalize_or(Vec3::Y);
        let back = Vec3::new(0.0, -0.18, -1.0);
        let along = (back - out * back.dot(out)).normalize_or(Vec3::NEG_Z);
        let aside = out.cross(along);
        let off = along * ((draw(4) - 0.5) * 2.0) + aside * ((draw(5) - 0.5) * 2.0);
        let way = (out * (1.0 - lies * 0.72) + along * lies + off * wild).normalize_or(out);
        let long = long * size * (0.84 + 0.30 * chance(tried * 5 + 2));
        let first = mesh.positions.len() as u32;
        let (b, c) = way.any_orthonormal_pair();
        // A third one side of the triangle, a third two of them.
        let turn = draw(5) * std::f32::consts::TAU;
        for (far, half) in [(-0.10, 0.80), (0.58, 1.0)] {
            for side in 0..3 {
                let turn = turn + side as f32 * std::f32::consts::TAU / 3.0;
                let off = (b * turn.det_cos() + c * turn.det_sin()) * (thick * half);
                mesh.push_vertex(at + way * (long * far) + off);
                colours.push(if far < 0.0 {
                    light.lerp(dark, 0.45)
                } else {
                    dark
                });
            }
        }
        mesh.push_vertex(at + way * long);
        colours.push(light);
        let hold = [t[0], t[1], t[2]][if u > 0.5 {
            1
        } else if v > 0.5 {
            2
        } else {
            0
        }];
        holds.extend([skin.holds[hold]; 7]);
        for side in 0..3 {
            let next = (side + 1) % 3;
            let [a, b] = [first + side, first + next];
            mesh.push_face([a, b, b + 3, a + 3]);
            mesh.push_face([a + 3, b + 3, first + 6]);
        }
    }
    mesh.colours = colours;
    grown.add(mesh, Finish::BONE, &Hold::Each(holds));
}
