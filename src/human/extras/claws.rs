//! What the fingers end in. Each piece sits on its own finger's last joint.

use glam::Vec3;

use super::make::{horn, mirrored, ramp, sheet, turned};
use super::seat::{Body, Sleeve};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::template::{FIRST_DIGIT, mirrored_joint};
use crate::mesh::PolyMesh;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Hook"),
];

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "claws",
        label: "Claws",
        group: "Body",
        styles: &[
            Style {
                name: "beast",
                label: "Beast",
                colour: [0.34, 0.27, 0.22],
                tip: [0.10, 0.085, 0.08],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "talons",
                label: "Talons",
                colour: [0.13, 0.115, 0.125],
                tip: [0.035, 0.033, 0.04],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "nails",
                label: "Long nails",
                colour: [0.62, 0.05, 0.10],
                tip: [0.76, 0.09, 0.14],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "guards",
                label: "Golden guards",
                colour: [0.86, 0.62, 0.26],
                tip: [0.98, 0.84, 0.52],
                glow: 0.0,
                sliders: SLIDERS,
            },
        ],
    },
    grow,
};

/// The end of a finger: its last bone, and the skin round it.
struct Tip {
    joint: usize,
    /// Where that bone starts, and the end of the flesh.
    from: Vec3,
    end: Vec3,
    /// Out along the bone, and out of the nail.
    ahead: Vec3,
    nail: Vec3,
    /// How thick the finger is.
    thick: f32,
    sleeve: Sleeve,
}

impl Tip {
    fn of(body: &Body, digit: usize) -> Self {
        let first = FIRST_DIGIT + digit * 4;
        let [a, b, c, d] = [0, 1, 2, 3].map(|link| body.joint(first + link));
        let ahead = (d - c).normalize_or(Vec3::NEG_Y);
        // A finger bends toward its palm, so its nail is on the other side.
        let was = (c - b).normalize_or(ahead) + (b - a).normalize_or(ahead) * 0.5;
        let bend = ahead - was * (ahead.dot(was) / was.length_squared().max(1.0e-6));
        let nail = (-(bend - ahead * bend.dot(ahead))).normalize_or(Vec3::X);
        let skin = body.held(&[first + 2, first + 3]);
        let reach = skin
            .iter()
            .map(|at| (*at - c).dot(ahead))
            .fold(c.distance(d) * 0.8, f32::max);
        let near: Vec<f32> = skin
            .iter()
            .filter(|at| (**at - c).dot(ahead) > reach * 0.35)
            .map(|at| (*at - c - ahead * (*at - c).dot(ahead)).length())
            .collect();
        let thick =
            (near.iter().sum::<f32>() / near.len().max(1) as f32).clamp(0.10 * reach, 0.6 * reach);
        let end = c + ahead * reach;
        Self {
            joint: first + 2,
            from: c,
            end,
            ahead,
            nail,
            thick,
            sleeve: Sleeve::fit(&skin, c, end, nail, 0.10 * reach),
        }
    }
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let name = piece.style.name;
    let size = piece.grown(Slider::Size, 1.0, 0.30);
    let long = size * piece.grown(Slider::Length, 1.0, 0.38);
    let wide = size.det_powf(0.5) * piece.grown(Slider::Width, 1.0, 0.25);
    let hook = piece.moved(Slider::Curve, 1.0, 0.55);
    for digit in 0..5 {
        let tip = Tip::of(body, digit);
        let unit = body.scale;
        let parts: Vec<(PolyMesh, Finish)> = match name {
            "nails" => nail(piece, &tip, unit * long, wide, hook),
            "guards" => guard(piece, &tip, unit * long, wide, hook),
            _ => vec![(
                claw(piece, &tip, unit * long, wide, hook),
                Finish::dull(0.22),
            )],
        };
        for (mesh, finish) in parts {
            let finish = finish.lit(piece.tip, piece.glow);
            let other = mirrored(&mesh);
            grown.add(mesh, finish, &Hold::Joint(tip.joint));
            grown.add(other, finish, &Hold::Joint(mirrored_joint(tip.joint)));
        }
    }
}

/// A hooked claw out of the end of the finger, where its nail was.
fn claw(piece: &Piece, tip: &Tip, long: f32, wide: f32, hook: f32) -> PolyMesh {
    let talon = piece.style.name == "talons";
    let long = long * if talon { 0.046 } else { 0.026 };
    let thick = tip.thick * if talon { 0.98 } else { 0.66 } * wide;
    let back = if talon { 0.62 } else { 0.40 } * tip.from.distance(tip.end);
    const STEPS: usize = 6;
    let root = tip.end - tip.ahead * back + tip.nail * tip.thick * if talon { 0.06 } else { 0.34 };
    let whole = back + long;
    let path: Vec<Vec3> = (0..=STEPS)
        .map(|step| {
            let on = step as f32 / STEPS as f32;
            let past = ((on * whole - back * 0.4) / whole).max(0.0);
            root + tip.ahead * whole * on * (1.0 - 0.10 * hook.abs() * past)
                - tip.nail * hook * whole * 0.62 * past * past
        })
        .collect();
    horn(
        &path,
        6,
        |on| thick * (1.0 - on.det_powf(1.7)) * (0.72 + 0.28 * ramp(0.0, 0.2, on)),
        |on, _| {
            if talon {
                0.05 * (on * 34.0).det_sin() * ramp(0.5, 0.1, on)
            } else {
                0.0
            }
        },
        |on, _| piece.shade(ramp(0.2, 0.75, on)) * (1.0 + 0.5 * ramp(0.75, 1.0, on)),
    )
}

/// A long lacquered nail.
fn nail(piece: &Piece, tip: &Tip, long: f32, wide: f32, hook: f32) -> Vec<(PolyMesh, Finish)> {
    let bone = tip.from.distance(tip.end);
    let side = tip.nail.cross(tip.ahead);
    let half = tip.thick * 0.74 * wide;
    let past = 0.020 * long;
    let mesh = |under: bool| {
        sheet([5, 5], |row, column| {
            let on = [0.0, 0.18, 0.60, 0.86, 1.0][row];
            let across = (column as f32 - 2.0) / 2.0 * if under { -1.0 } else { 1.0 };
            let point = 1.0 - ramp(0.55, 1.05, on).det_powf(1.6);
            let edge = [0.78, 1.0, 1.0, 1.0, 1.0][row] * point.max(0.10);
            let out = (0.42 * bone + past) * on - 0.42 * bone;
            let arch = 1.0 - 0.55 * across * across * edge;
            let beyond = (out / past).max(0.0);
            let at = tip.end
                + tip.ahead * (out - 0.05 * bone)
                + side * -half * across * edge
                + tip.nail
                    * (tip.thick * (0.93 * arch + 0.14)
                        - 0.0026 * hook * beyond * beyond * (long / 1.75))
                - tip.nail * if under { 0.0007 } else { 0.0 };
            (at, piece.shade(on))
        })
    };
    let mut both = mesh(false);
    both.append(&mesh(true));
    vec![(both, Finish::dull(0.10))]
}

/// A sheath over the end of the finger, drawn out to a point.
fn guard(piece: &Piece, tip: &Tip, long: f32, wide: f32, hook: f32) -> Vec<(PolyMesh, Finish)> {
    let gold = Finish {
        roughness: 0.22,
        ..Finish::STEEL
    };
    let bone = tip.from.distance(tip.end);
    let past = 0.052 * long;
    let lift = 0.0010 + tip.thick * (0.10 + 0.25 * (wide - 1.0).max(-0.3));
    const SIDES: usize = 7;
    let rows = [0.05, 0.10, 0.16, 0.60, 1.0];
    let rounds = rows.len() + 3;
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for row in 0..rounds {
        for step in 0..SIDES {
            let round = step as f32 / SIDES as f32;
            let at = if row < rows.len() {
                // A rolled rim, then close along the finger.
                let rim = [0.6, 1.0, 0.0, 0.0, 0.0][row] * 0.10 * tip.thick;
                let close = if row == 4 { 0.80 } else { 1.0 };
                let on = tip.sleeve.at(rows[row], round, lift + rim);
                let axis = tip.from + tip.ahead * rows[row] * bone;
                axis + (on - axis) * close
            } else {
                let on = (row - rows.len() + 1) as f32 / 3.0;
                let axis =
                    tip.end + tip.ahead * past * on - tip.nail * past * 0.22 * hook * on * on;
                axis + tip.sleeve.out(round)
                    * (tip.thick * 0.80 * wide.min(1.6) * (1.0 - on).det_powf(0.85)).max(0.0001)
            };
            mesh.push_vertex(at);
            let share = row as f32 / (rounds - 1) as f32;
            colours.push(piece.shade(share * 0.8) * if row == 2 { 0.62 } else { 1.0 });
        }
    }
    for row in 1..rounds {
        for step in 0..SIDES {
            let of = |row: usize, step: usize| (row * SIDES + step % SIDES) as u32;
            mesh.push_face([
                of(row - 1, step),
                of(row - 1, step + 1),
                of(row, step + 1),
                of(row, step),
            ]);
        }
    }
    mesh.set_colours(colours);
    // A red stone where the nail is.
    let at = tip.sleeve.at(0.72, 0.0, lift);
    let stone = tip.thick * 0.36;
    let mut gem = turned(
        at - tip.nail * stone * 0.3,
        tip.nail,
        5,
        &[
            (0.0, stone, Vec3::ONE),
            (stone * 0.8, stone * 0.6, Vec3::ONE),
        ],
    );
    gem.paint(Vec3::new(0.62, 0.04, 0.07));
    vec![(mesh, gold), (gem, Finish::GEM)]
}
