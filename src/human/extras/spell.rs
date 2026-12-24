//! Magic about the hands: runes that circle a wrist, a hand on fire, a hand
//! of ice.

use glam::Vec3;

use super::aura::{flake, mote, rune};
use super::make::{chance, crystal, horn, mirrored, ramp};
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece, make};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::template::{MIRROR, mirrored_joint};
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "Off the hand"),
    (Slider::Place, "Up the arm"),
    (Slider::Twist, "Speed"),
    (Slider::Lean, "Left, both, right"),
    (Slider::Detail, "Richness"),
];

const fn style(name: &'static str, label: &'static str, [colour, tip]: [[f32; 3]; 2]) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 1.0,
        sliders: SLIDERS,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "spell",
        label: "Spells in hand",
        group: "Body",
        styles: &[
            style(
                "runes",
                "Circling runes",
                [[0.95, 0.60, 0.16], [1.0, 0.92, 0.62]],
            ),
            style(
                "fire",
                "Burning hand",
                [[0.96, 0.26, 0.05], [1.0, 0.82, 0.30]],
            ),
            style(
                "frost",
                "Frozen hand",
                [[0.36, 0.70, 0.95], [0.92, 0.98, 1.0]],
            ),
        ],
    },
    grow,
};

/// The left wrist, the root of its hand, and the middle finger's knuckle.
const WRIST: usize = 34;
const PALM: usize = 36;
const KNUCKLE: usize = 45;

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let unit = body.scale;
    let size = unit * piece.grown(Slider::Size, 1.0, 0.26);
    let away = piece.grown(Slider::Spread, 1.0, 0.24);
    let quick = 1.0 + 0.6 * piece.extra.twist;
    let (wrist, knuckle) = (body.joint(WRIST), body.joint(KNUCKLE));
    let along = (knuckle - wrist).normalize_or(Vec3::NEG_Y);
    let middle = wrist + along * (0.012 - 0.030 * piece.extra.place) * unit;
    // The left hand, the right hand or both, by which way the slider leans.
    let hands: &[bool] = match piece.extra.lean {
        lean if lean > 0.75 => &[true],
        lean if lean < -0.75 => &[false],
        _ => &[false, true],
    };
    let (u, v) = along.any_orthonormal_pair();
    let ring = |turn: f32| u * turn.det_cos() + v * turn.det_sin();
    let light = piece.colour.lerp(piece.tip, 0.5);
    let lamp = Finish::dull(0.3).lit(light, piece.glow);

    // Built once for the left hand: what lies still, and what goes round.
    let mut still: Vec<(PolyMesh, Finish, bool)> = Vec::new();
    let mut round: [Vec<(PolyMesh, Finish)>; 2] = [Vec::new(), Vec::new()];
    let rich = piece.grown(Slider::Detail, 1.0, 0.22);
    match piece.style.name {
        "fire" => {
            let many = (12.0 * rich).round().clamp(5.0, 20.0) as usize;
            let (mut inner, mut outer) = (PolyMesh::new(), PolyMesh::new());
            for which in 0..many {
                let own = chance(which * 5 + 3);
                let turn = which as f32 * 2.399_963;
                let out = ring(turn);
                let start = middle + along * (0.105 * (which as f32 + 0.5) / many as f32) * unit;
                // A hanging hand burns up along its arm.
                let whole = size * (0.105 + 0.075 * own);
                let path: Vec<Vec3> = (0..=4)
                    .map(|step| {
                        let on = step as f32 / 4.0;
                        let lick = (on * 5.0 + own * 6.0).det_sin() * 0.14 * on;
                        start + out * (0.020 * away * unit + whole * 0.20 * (on * 3.0).det_sin())
                            - along * whole * on
                            + ring(turn + 1.6) * whole * lick
                    })
                    .collect();
                let wide = 0.0135 * size * (0.8 + 0.5 * own);
                let swell = |on: f32| (0.5 + 0.8 * ramp(0.0, 0.3, on)) * (1.0 - on).det_powf(0.8);
                inner.append(&horn(
                    &path,
                    4,
                    |on| wide * swell(on),
                    |_, _| 0.0,
                    |on, _| piece.tip.lerp(piece.colour, ramp(0.1, 0.9, on)),
                ));
                outer.append(&horn(
                    &path,
                    4,
                    |on| wide * 1.7 * swell(on),
                    |_, _| 0.0,
                    |on, _| piece.colour.lerp(piece.tip, 0.3 * (1.0 - on)),
                ));
            }
            let glow = Finish::dull(0.4).lit(piece.colour.lerp(piece.tip, 0.35), piece.glow);
            still.push((inner, glow, false));
            still.push((
                outer,
                Finish::dull(0.4).lit(piece.colour, piece.glow * 0.8),
                true,
            ));
            let mut sparks = PolyMesh::new();
            for which in 0..6 {
                let turn = which as f32 * 1.05;
                let up = 0.02 - 0.030 * which as f32;
                let at = middle + ring(turn) * 0.075 * away * unit + along * up * unit;
                sparks.append(&mote(piece, at, 0.0042 * size));
            }
            round[0].push((sparks, lamp));
        }
        "frost" => {
            let mut ice = PolyMesh::new();
            let many = (12.0 * rich).round().clamp(5.0, 26.0) as usize;
            for which in 0..many {
                let own = chance(which * 5 + 11);
                let turn = which as f32 * 2.399_963;
                let start = middle - along * (0.075 * (which as f32 + 0.5) / many as f32) * unit;
                let out = ring(turn);
                ice.append(&crystal(
                    start + out * 0.012 * unit,
                    (out * 0.9 - along * 0.75).normalize(),
                    [size * (0.040 + 0.045 * own), 0.0085 * size, 0.62],
                    5,
                    [piece.colour * 0.8, piece.tip],
                ));
            }
            still.push((ice, Finish::GEM.lit(piece.colour, piece.glow * 0.25), false));
            for (which, parts) in round.iter_mut().enumerate() {
                let mut snow = PolyMesh::new();
                for step in 0..5 {
                    let turn = std::f32::consts::TAU * (step as f32 + 0.5 * which as f32) / 5.0;
                    let out = ring(turn);
                    let wave = 0.030 * (step as f32 * 2.4 + which as f32).det_sin();
                    let at = middle
                        + out * (0.090 + 0.022 * which as f32) * away * unit
                        + along * (0.03 + wave) * unit;
                    let tilt = Vec3::new(chance(step + 3), chance(step + 13), chance(step + 23));
                    snow.append(&flake(piece, at, [out, tilt], 0.020 * size));
                }
                parts.push((snow, lamp));
            }
        }
        _ => {
            let many = (8.0 * rich).round().clamp(4.0, 14.0) as usize;
            let wide = 0.098 * away * unit;
            let mut signs = PolyMesh::new();
            for which in 0..many {
                let out = ring(std::f32::consts::TAU * which as f32 / many as f32);
                signs.append(&rune(
                    piece,
                    middle + out * wide,
                    [out, -along],
                    0.021 * size,
                    which,
                ));
            }
            for lift in [-0.030, 0.030] {
                let mut hoop = make::ring(
                    middle + along * lift * size,
                    along,
                    [28, 3],
                    |_| wide,
                    |_| glam::Vec2::splat(0.0014 * size),
                );
                hoop.paint(light);
                signs.append(&hoop);
            }
            round[0].push((signs, lamp));
            // An outer ring the other way about, with its points.
            let mut star = make::ring(
                middle + along * 0.052 * size,
                along,
                [28, 3],
                |_| wide * 0.72,
                |_| glam::Vec2::splat(0.0012 * size),
            );
            star.paint(light);
            for step in 0..6 {
                let out = ring(std::f32::consts::TAU * step as f32 / 6.0);
                let at = middle + along * 0.052 * size + out * wide * 0.72;
                star.append(&mote(piece, at, 0.0050 * size));
            }
            round[1].push((star, lamp));
        }
    }
    for &right in hands {
        let of = |mesh: &PolyMesh| if right { mirrored(mesh) } else { mesh.clone() };
        let (palm, at, axis) = if right {
            (mirrored_joint(PALM), middle * MIRROR, along * MIRROR)
        } else {
            (PALM, middle, along)
        };
        for (mesh, finish, veil) in &still {
            if *veil {
                grown.add_veil(of(mesh), *finish, &Hold::Joint(palm));
            } else {
                grown.add(of(mesh), *finish, &Hold::Joint(palm));
            }
        }
        for (which, parts) in round.iter().enumerate() {
            if parts.is_empty() {
                continue;
            }
            let Some(joint) = body.attach(palm, at, Role::Helper) else {
                return;
            };
            let rate = 0.16 * quick * [1.0, -1.4][which];
            grown.moving.push(Moving::turning(joint, axis, rate));
            for (mesh, finish) in parts {
                grown.add(of(mesh), *finish, &Hold::Joint(joint));
            }
        }
    }
}
