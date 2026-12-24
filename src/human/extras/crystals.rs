//! Crystals that broke out of a head.

use glam::Vec3;

use super::craft::{chance, crystal, joined};
use super::make::mirrored;
use super::seat::Body;
use super::skull::MIDDLE;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::sin_cos;
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Spread, "Spread"),
    (Slider::Lean, "Lean forward"),
    (Slider::Place, "Place"),
    (Slider::Detail, "More crystals"),
];

const fn style(name: &'static str, label: &'static str, colour: [f32; 3], tip: [f32; 3]) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.16,
        sliders: SLIDERS,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "crystals",
        label: "Crystals",
        group: "Head",
        styles: &[
            style("crest", "Crest", [0.36, 0.13, 0.62], [0.88, 0.66, 1.0]),
            style(
                "horns",
                "Crystal horns",
                [0.05, 0.42, 0.45],
                [0.62, 0.98, 0.90],
            ),
            style(
                "temples",
                "Temple clusters",
                [0.66, 0.10, 0.22],
                [1.0, 0.62, 0.55],
            ),
        ],
    },
    grow,
};

/// One crystal: where it stands on the reference head, which way, how long
/// and how thick.
struct Grain {
    root: Vec3,
    way: Vec3,
    long: f32,
    thick: f32,
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let extra = piece.extra;
    let mut grains: Vec<Grain> = Vec::new();
    let mut paired = true;
    match piece.style.name {
        "horns" => {
            // A leaning cluster on each side of the brow, its middle one tall.
            let count = (6.0 + 1.6 * extra.detail).round().clamp(2.0, 11.0) as usize;
            for which in 0..count {
                let turn = which as f32 * 2.4;
                let (sin, cos) = sin_cos(turn);
                let off = if which == 0 {
                    0.0
                } else {
                    0.009 + 0.0011 * which as f32
                };
                let long = if which == 0 {
                    0.112
                } else {
                    0.074 * (1.0 - 0.085 * which as f32)
                };
                grains.push(Grain {
                    root: Vec3::new(
                        0.038 + 0.006 * extra.spread + off * cos,
                        0.375 + off * 0.5 * sin,
                        0.078 - off * sin,
                    ),
                    way: Vec3::new(
                        0.42 + 0.13 * extra.spread + 0.42 * cos * off / 0.012,
                        1.0,
                        0.10 - 0.45 * sin * off / 0.012,
                    ),
                    long: long.max(0.02),
                    thick: if which == 0 {
                        0.0100
                    } else {
                        0.0068 - 0.0003 * which as f32
                    },
                });
            }
        }
        "temples" => {
            let count = (8.0 + 2.0 * extra.detail).round().clamp(3.0, 14.0) as usize;
            for which in 0..count {
                let along = which as f32 / (count - 1).max(1) as f32;
                let turn = 1.02 + 0.55 * along + 0.10 * (chance(which + 3) - 0.5);
                let height = 0.334 + 0.030 * along + 0.016 * (chance(which + 21) - 0.5);
                let (sin, cos) = sin_cos(turn);
                let bulk = 1.0 - (along * 2.0 - 0.9).abs() * 0.55;
                grains.push(Grain {
                    root: Vec3::new(sin * 0.082, height, MIDDLE + cos * 0.095),
                    way: Vec3::new(
                        1.0 + 0.2 * extra.spread,
                        0.75 + 0.7 * along + 0.3 * chance(which),
                        -0.75 * along - 0.05,
                    ),
                    long: 0.054 * bulk * (0.75 + 0.5 * chance(which + 9)),
                    thick: 0.0066 * (0.7 + 0.5 * bulk),
                });
            }
        }
        _ => {
            paired = false;
            // Along the middle from the brow over the crown, small ones beside.
            let count = (9.0 + 2.0 * extra.detail).round().clamp(4.0, 15.0) as usize;
            for which in 0..count {
                let along = which as f32 / (count - 1) as f32;
                let turn = 0.26 + 1.55 * along;
                let (sin, cos) = sin_cos(turn);
                let bulk = 1.0 - (along * 2.0 - 0.72).abs().min(1.2) * 0.60;
                let lean = (chance(which + 5) - 0.5) * 0.30;
                grains.push(Grain {
                    root: Vec3::new(lean * 0.012, 0.325 + 0.085 * sin, MIDDLE + 0.100 * cos),
                    way: Vec3::new(lean, 0.72 + 0.5 * sin, 0.95 * cos - 0.22),
                    long: 0.098 * bulk * (0.85 + 0.30 * chance(which + 11)),
                    thick: 0.0098 * (0.60 + 0.45 * bulk),
                });
                for side in [1.0f32, -1.0] {
                    let own = chance(which * 2 + usize::from(side > 0.0) + 30);
                    let off = side * (0.012 + 0.007 * own) * (1.0 + 0.22 * extra.spread);
                    grains.push(Grain {
                        root: Vec3::new(off, 0.325 + 0.083 * sin, MIDDLE + 0.099 * cos - 0.004),
                        way: Vec3::new(
                            side * (0.55 + 0.45 * own + 0.18 * extra.spread),
                            0.62 + 0.5 * sin,
                            0.8 * cos - 0.10,
                        ),
                        long: 0.046 * bulk * (0.55 + 0.75 * own),
                        thick: 0.0058 * (0.7 + 0.4 * bulk),
                    });
                }
            }
        }
    }
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.34);
    let long = size * piece.grown(Slider::Length, 1.0, 0.36);
    let wide = size * piece.grown(Slider::Width, 1.0, 0.28);
    let shift = Vec3::new(0.0, 0.007, if paired { -0.010 } else { -0.012 }) * extra.place;
    let made: Vec<PolyMesh> = grains
        .iter()
        .enumerate()
        .map(|(which, grain)| {
            let seat = body.on_head(grain.root + shift);
            let way = grain.way + Vec3::Z * 0.28 * extra.lean;
            // Never into the head, however far they are leaned.
            let way = way.normalize_or(seat.out);
            let way = (way + seat.out * (0.45 - way.dot(seat.out)).max(0.0)).normalize_or(seat.out);
            let measure = [long * grain.long, wide * grain.thick];
            crystal(
                seat.at - seat.out * 0.002 * body.head,
                way,
                measure,
                [piece.colour, piece.tip],
                which,
            )
        })
        .collect();
    let mesh = joined(made);
    let finish = Finish::GEM.lit(piece.colour, piece.glow);
    if paired {
        grown.add(mirrored(&mesh), finish, &Hold::Joint(HEAD));
    }
    grown.add(mesh, finish, &Hold::Joint(HEAD));
}
