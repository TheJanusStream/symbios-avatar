//! Lines and paint: glowing veins, runes, circuits, war paint.

use glam::{Vec2, Vec3};

use super::lie::{ARM, EYE, OUTER, SHOULDER};
use super::strewn::Strewn;
use super::strokes::{Drawn, Foot, HALO, Pen, nib, turned};
use super::{Coat, Ground, Lie, Marker, Spot, over, roll, smooth};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::Piece;
use crate::texture::shade::linear;

/// The left arm's line on the resting figure, and the side of it that shows.
fn on_arm(along: f32, outer: f32, front: f32) -> Vec3 {
    SHOULDER + ARM * along + OUTER * outer + Vec3::Z * front
}

/// Lays finished lines on the coat: ink, and light on the skin beside it.
fn ink(coat: &mut Coat, drawn: Drawn, piece: &Piece, [metal, sunk]: [f32; 2]) {
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    coat.marks.push(Box::new(move |spot, painted| {
        let Some((deep, along)) = drawn.at(spot.at, spot.facet) else {
            return;
        };
        let fine = 0.00035 + 0.0008 * (1.0 - spot.lie.head) * (1.0 - 0.5 * spot.lie.arm);
        let line = smooth(-fine, fine, deep) * spot.room;
        let shade = colour.lerp(tip, along);
        if glow > 0.0 {
            let halo = smooth(-HALO * (0.6 + 0.4 * spot.lie.head), 0.0, deep) * spot.room;
            painted.glow += shade * (glow * (line + 0.16 * halo * halo));
        }
        over(painted, shade, line * 0.94);
        painted.metal += (metal - painted.metal) * line;
        painted.roughness += (0.34 - painted.roughness) * line * metal.max(0.4);
        painted.height -= sunk * line;
    }));
}

const GROWING: &[(Slider, &str)] = &[
    (Slider::Spread, "How much of the body"),
    (Slider::Length, "Reach"),
    (Slider::Width, "Thickness"),
    (Slider::Detail, "Branches"),
    (Slider::Curve, "Winding"),
];

pub(super) const VEINS: Marker = Marker {
    kind: Kind {
        name: "veins",
        label: "Veins",
        group: "Skin",
        styles: &[
            Style {
                name: "corrupted",
                label: "Corrupted",
                colour: [0.10, 0.02, 0.12],
                tip: [0.30, 0.08, 0.30],
                glow: 0.0,
                sliders: GROWING,
            },
            Style {
                name: "glowing",
                label: "Glowing",
                colour: [0.20, 1.00, 0.75],
                tip: [0.10, 0.60, 1.00],
                glow: 0.8,
                sliders: GROWING,
            },
            Style {
                name: "roots",
                label: "Roots",
                colour: [0.20, 0.13, 0.07],
                tip: [0.28, 0.36, 0.14],
                glow: 0.0,
                sliders: GROWING,
            },
        ],
    },
    lay: veins,
};

/// How a vein grows: what its slider settings make of every branch.
struct Growth {
    wide: f32,
    winding: f32,
    branching: f32,
}

fn vein(
    pen: &mut Pen,
    growth: &Growth,
    (from, ahead): (Vec3, Vec3),
    [length, wide]: [f32; 2],
    (level, number): (u32, u32),
) {
    let mut forks: Vec<(Vec3, Vec3, f32)> = Vec::new();
    let mut count = 0u32;
    let lean = roll(number + 5) - 0.5;
    pen.walk(
        from,
        ahead,
        [length, 0.0055],
        |share, foot: &Foot, ahead| {
            count += 1;
            let wag = (roll(number.wrapping_mul(97) + count) - 0.5) * 1.3 + 0.05 * lean;
            if count.is_multiple_of(3)
                && share < 0.85
                && roll(number.wrapping_mul(53) + count) < growth.branching
            {
                let side = if roll(number.wrapping_mul(29) + count) < 0.5 {
                    -1.0
                } else {
                    1.0
                };
                forks.push((foot.at, turned(ahead, foot.out, side * 0.75), share));
            }
            turned(ahead, foot.out, wag * growth.winding)
        },
        |share| growth.wide * wide * nib(from) * (share * 6.0 + 0.3).min(1.0) * (1.0 - 0.8 * share),
    );
    if level == 0 {
        return;
    }
    for (index, (at, ahead, share)) in forks.into_iter().enumerate() {
        let left = length * (1.0 - share) * 0.75;
        vein(
            pen,
            growth,
            (at, ahead),
            [left, wide * (0.75 - 0.35 * share)],
            (
                level - 1,
                number.wrapping_mul(17).wrapping_add(index as u32 + 3),
            ),
        );
    }
}

fn veins(piece: &Piece, ground: &Ground, coat: &mut Coat) {
    let mut pen = Pen::on(ground);
    let growth = Growth {
        wide: piece.grown(Slider::Width, 1.0, 0.40),
        winding: piece.moved(Slider::Curve, 0.75, 0.25).max(0.0),
        branching: piece.moved(Slider::Detail, 0.34, 0.11).clamp(0.0, 0.85),
    };
    let reach = piece.grown(Slider::Length, 1.0, 0.35).min(2.4);
    // Where they spring from and where they head, the first ones first: the
    // eyes, the throat, then hands and arms, the heart, the legs.
    let mut from: Vec<(Vec3, Vec3, f32, f32)> = Vec::new();
    for (turn, long) in [
        (2.45, 0.055),
        (1.75, 0.050),
        (1.10, 0.062),
        (0.45, 0.070),
        (-0.10, 0.045),
        (3.00, 0.040),
    ] {
        // Outward and round, from straight down.
        let round = Vec2::new(f32::det_sin(turn), -f32::det_cos(turn));
        let at = EYE + Vec3::new(round.x * 0.020, round.y * 0.013, 0.0);
        from.push((at, Vec3::new(round.x, round.y, -0.2), long, 0.75));
    }
    let rest = [
        (
            Vec3::new(0.030, 1.440, 0.060),
            Vec3::new(0.2, 1.0, 0.1),
            0.14,
            0.55,
        ),
        (
            Vec3::new(0.055, 1.430, 0.040),
            Vec3::new(0.2, 1.0, 0.0),
            0.18,
            0.60,
        ),
        (on_arm(0.60, 0.02, 0.0), -ARM, 0.34, 1.5),
        (on_arm(0.58, 0.0, 0.03), -ARM, 0.38, 1.5),
        (on_arm(0.56, 0.0, -0.03), -ARM, 0.30, 1.3),
        (on_arm(0.60, 0.02, 0.01), ARM, 0.12, 0.9),
        (
            Vec3::new(0.055, 1.300, 0.130),
            Vec3::new(0.7, 0.7, 0.0),
            0.22,
            1.2,
        ),
        (
            Vec3::new(0.045, 1.290, 0.135),
            Vec3::new(0.2, -1.0, 0.0),
            0.24,
            1.2,
        ),
        (
            Vec3::new(0.180, 0.040, 0.080),
            Vec3::new(0.1, 1.0, 0.0),
            0.55,
            1.3,
        ),
        (
            Vec3::new(0.195, 0.080, -0.030),
            Vec3::new(0.1, 1.0, 0.0),
            0.60,
            1.3,
        ),
        (
            Vec3::new(0.060, 1.380, -0.080),
            Vec3::new(0.3, -1.0, 0.0),
            0.35,
            1.3,
        ),
        (
            Vec3::new(0.070, 1.640, 0.110),
            Vec3::new(0.4, 0.8, -0.5),
            0.08,
            0.9,
        ),
    ];
    from.extend(rest);
    let many = piece
        .moved(Slider::Spread, 13.0, 4.0)
        .round()
        .clamp(1.0, 19.0) as usize;
    for (number, (at, ahead, length, wide)) in from.into_iter().take(many).enumerate() {
        let number = 11 + number as u32 * 101;
        vein(
            &mut pen,
            &growth,
            (at, ahead),
            [length * reach, wide],
            (2, number),
        );
    }
    let raised = if piece.style.name == "roots" {
        -0.9
    } else {
        -0.3
    };
    ink(coat, pen.done(), piece, [0.0, raised]);
    if piece.style.name == "corrupted" {
        // Bruised round the eyes, where it comes from.
        let shade = linear(piece.tip) * 0.6;
        coat.marks.push(Box::new(move |spot, painted| {
            let near = 1.0 - smooth(0.010, 0.030, spot.at.distance(EYE));
            over(painted, shade, 0.65 * near * spot.lie.head * spot.room);
        }));
    }
}

const SIGNS: &[(Slider, &str)] = &[
    (Slider::Spread, "How much of the body"),
    (Slider::Size, "Size"),
    (Slider::Width, "Thickness"),
    (Slider::Detail, "Another set"),
];

const fn sign(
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
        sliders: SIGNS,
    }
}

pub(super) const TATTOO: Marker = Marker {
    kind: Kind {
        name: "tattoo",
        label: "Signs and lines",
        group: "Skin",
        styles: &[
            sign(
                "runes",
                "Glowing runes",
                [0.25, 0.80, 1.00],
                [0.45, 0.95, 1.00],
                0.9,
            ),
            sign(
                "circuits",
                "Circuits",
                [0.10, 0.95, 0.85],
                [0.20, 0.60, 1.00],
                0.9,
            ),
            sign(
                "tribal",
                "Tribal ink",
                [0.05, 0.05, 0.07],
                [0.05, 0.05, 0.07],
                0.0,
            ),
            sign(
                "constellation",
                "Constellations",
                [1.00, 0.90, 0.60],
                [1.00, 0.95, 0.85],
                0.7,
            ),
        ],
    },
    lay: tattoo,
};

/// Rows of places for signs: from, to, how many, how large. The first ones
/// first, as a slider lets more of them in.
fn rows() -> [(Vec3, Vec3, u32, f32); 13] {
    let v = Vec3::new;
    [
        (v(0.0, 1.664, 0.155), v(0.0, 1.664, 0.155), 1, 0.030),
        (v(0.050, 1.583, 0.115), v(0.046, 1.536, 0.100), 3, 0.0165),
        (on_arm(0.31, 0.045, 0.0), on_arm(0.47, 0.035, 0.0), 5, 0.032),
        (on_arm(0.05, 0.055, 0.0), on_arm(0.24, 0.050, 0.0), 5, 0.038),
        (
            on_arm(0.585, 0.020, 0.0),
            on_arm(0.585, 0.020, 0.0),
            1,
            0.036,
        ),
        (v(0.055, 1.415, 0.070), v(0.150, 1.432, 0.030), 4, 0.022),
        (v(0.070, 1.640, 0.100), v(0.086, 1.600, 0.070), 2, 0.0125),
        (v(0.050, 1.505, 0.045), v(0.056, 1.460, 0.035), 2, 0.019),
        (v(0.148, 0.420, 0.045), v(0.166, 0.140, -0.015), 6, 0.034),
        (v(0.195, 0.780, 0.010), v(0.180, 0.540, 0.010), 5, 0.040),
        (v(0.0, 1.400, -0.090), v(0.0, 1.000, -0.110), 8, 0.038),
        (v(0.0, 1.340, 0.130), v(0.0, 1.140, 0.150), 5, 0.034),
        (v(0.030, 1.678, 0.145), v(0.058, 1.662, 0.115), 2, 0.0135),
    ]
}

/// Strokes of a sign, from the left edge and the top, each `x, y` to `x, y`.
const RUNES: [&[[f32; 4]]; 14] = [
    &[
        [0.2, 0.0, 0.2, 1.0],
        [0.2, 0.1, 0.8, 0.3],
        [0.2, 0.4, 0.8, 0.6],
    ],
    &[
        [0.2, 1.0, 0.2, 0.0],
        [0.2, 0.0, 0.8, 0.4],
        [0.8, 0.4, 0.8, 1.0],
    ],
    &[
        [0.2, 0.0, 0.2, 1.0],
        [0.2, 0.25, 0.75, 0.5],
        [0.75, 0.5, 0.2, 0.75],
    ],
    &[
        [0.2, 0.0, 0.2, 1.0],
        [0.2, 0.0, 0.75, 0.25],
        [0.75, 0.25, 0.2, 0.5],
        [0.2, 0.5, 0.8, 1.0],
    ],
    &[[0.75, 0.05, 0.25, 0.5], [0.25, 0.5, 0.75, 0.95]],
    &[[0.15, 0.1, 0.85, 0.9], [0.85, 0.1, 0.15, 0.9]],
    &[
        [0.2, 0.0, 0.2, 1.0],
        [0.8, 0.0, 0.8, 1.0],
        [0.2, 0.35, 0.8, 0.65],
    ],
    &[[0.5, 0.0, 0.5, 1.0], [0.2, 0.65, 0.8, 0.35]],
    &[
        [0.5, 0.0, 0.5, 1.0],
        [0.15, 0.3, 0.5, 0.0],
        [0.5, 0.0, 0.85, 0.3],
    ],
    &[
        [0.2, 1.0, 0.2, 0.0],
        [0.2, 0.0, 0.5, 0.35],
        [0.5, 0.35, 0.8, 0.0],
        [0.8, 0.0, 0.8, 1.0],
    ],
    &[
        [0.5, 0.0, 0.85, 0.35],
        [0.85, 0.35, 0.5, 0.7],
        [0.5, 0.7, 0.15, 0.35],
        [0.15, 0.35, 0.5, 0.0],
        [0.5, 0.7, 0.2, 1.0],
        [0.5, 0.7, 0.8, 1.0],
    ],
    &[
        [0.5, 0.0, 0.5, 1.0],
        [0.5, 0.45, 0.15, 0.05],
        [0.5, 0.45, 0.85, 0.05],
    ],
    &[
        [0.8, 0.0, 0.3, 0.35],
        [0.3, 0.35, 0.75, 0.6],
        [0.75, 0.6, 0.2, 1.0],
    ],
    &[
        [0.15, 0.0, 0.15, 1.0],
        [0.85, 0.0, 0.85, 1.0],
        [0.15, 0.0, 0.85, 1.0],
        [0.85, 0.0, 0.15, 1.0],
    ],
];

fn tattoo(piece: &Piece, ground: &Ground, coat: &mut Coat) {
    let size = piece.grown(Slider::Size, 1.0, 0.28);
    let wide = piece.grown(Slider::Width, 1.0, 0.35);
    let share = piece.moved(Slider::Spread, 0.62, 0.19).clamp(0.05, 1.0);
    let set = (piece.extra.detail * 10.0).round() as i32 as u32;
    let mut pen = Pen::on(ground);
    match piece.style.name {
        "runes" => runes(&mut pen, [size, wide, share], set),
        "circuits" => circuits(&mut pen, [size, wide, share], set),
        "tribal" => tribal(&mut pen, [size, wide, share], set),
        _ => constellations(&mut pen, ground, [size, wide, share], set),
    }
    ink(coat, pen.done(), piece, [0.0, 0.0]);
}

fn runes(pen: &mut Pen, [size, wide, share]: [f32; 3], set: u32) {
    let rows = rows();
    let many = ((rows.len() as f32 * share).round() as usize).max(1);
    let mut number = set.wrapping_mul(31);
    for (from, to, count, tall) in rows.into_iter().take(many) {
        for index in 0..count {
            number = number.wrapping_add(1);
            let along = if count > 1 {
                index as f32 / (count - 1) as f32
            } else {
                0.0
            };
            let at = from.lerp(to, along);
            let lie = Lie::of(at);
            let down = if lie.head > 0.5 {
                Vec3::NEG_Y
            } else {
                lie.down(at)
            };
            let which = (roll(number) * RUNES.len() as f32) as usize % RUNES.len();
            pen.glyph(at, down, tall * size, nib(at) * wide, RUNES[which]);
        }
    }
}

/// Bundles of lines that run down the body and turn by eighths, as the traces
/// of a circuit board do, each ending in a ring.
fn circuits(pen: &mut Pen, [size, wide, share]: [f32; 3], set: u32) {
    let v = Vec3::new;
    let bundles: [(Vec3, f32, u32); 13] = [
        (v(0.060, 1.640, 0.115), 0.105, 3),
        (v(0.014, 1.690, 0.145), 0.050, 2),
        (on_arm(0.29, 0.045, 0.0), 0.30, 4),
        (on_arm(0.04, 0.055, 0.0), 0.26, 4),
        (v(0.045, 1.500, 0.050), 0.070, 2),
        (v(0.040, 1.420, 0.070), 0.20, 3),
        (v(0.050, 1.585, 0.115), 0.060, 2),
        (v(0.150, 0.430, 0.045), 0.36, 4),
        (v(0.195, 0.780, 0.000), 0.30, 4),
        (v(0.030, 1.400, -0.090), 0.42, 4),
        (on_arm(0.30, 0.0, 0.04), 0.24, 2),
        (v(0.080, 1.660, 0.040), 0.090, 3),
        (v(0.090, 1.300, 0.130), 0.24, 3),
    ];
    let many = ((bundles.len() as f32 * share).round() as usize).max(1);
    for (bundle, (from, length, lanes)) in bundles.into_iter().take(many).enumerate() {
        let number = set.wrapping_mul(577).wrapping_add(bundle as u32 * 89);
        let nib = nib(from) * wide * 0.8;
        let Some(start) = pen.foot(from) else {
            continue;
        };
        let way = |at: Vec3| {
            let lie = Lie::of(at);
            Vec3::NEG_Y.lerp(lie.down(at), 1.0 - lie.head)
        };
        let side = way(start.at).cross(start.out).normalize_or(Vec3::X);
        // The turns are the bundle's, so that its lanes keep beside each other.
        let turns: [f32; 6] = std::array::from_fn(|index| {
            let pick = roll(number + index as u32);
            if index % 2 == 0 {
                0.0
            } else if pick < 0.5 {
                -std::f32::consts::FRAC_PI_4
            } else {
                std::f32::consts::FRAC_PI_4
            }
        });
        for lane in 0..lanes {
            let beside = (lane as f32 - (lanes - 1) as f32 * 0.5) * nib * 6.2 * size;
            let own = 0.55 + 0.45 * roll(number + 40 + lane);
            let at = start.at + side * beside;
            let end = pen.walk(
                at,
                way(at),
                [length * own * size.min(1.6), 0.006],
                |share, foot, _| {
                    let leg = ((share * own * 6.0) as usize).min(5);
                    turned(
                        super::strokes::level(way(foot.at), foot.out),
                        foot.out,
                        turns[leg],
                    )
                },
                |_| nib,
            );
            if let Some((foot, _)) = end {
                pen.dot(foot.at, nib * 2.6, 0.45);
            }
            if roll(number + 60 + lane) < 0.6 {
                pen.dot(at, nib * 2.0, 0.0);
            }
        }
    }
}

/// Hooked blades of ink that follow a cheekbone, a shoulder, a forearm.
fn tribal(pen: &mut Pen, [size, wide, share]: [f32; 3], set: u32) {
    let v = Vec3::new;
    let blades: [(Vec3, Vec3, f32, f32, f32); 20] = [
        // From, heading, length, breadth, how far it curls.
        (v(0.054, 1.612, 0.110), v(0.6, 1.0, -0.4), 0.060, 4.6, 1.9),
        (v(0.056, 1.596, 0.110), v(0.3, -1.0, 0.0), 0.068, 5.0, -1.7),
        (v(0.060, 1.604, 0.105), v(1.0, 0.1, -0.8), 0.040, 3.4, -1.2),
        (v(0.026, 1.640, 0.150), v(0.8, 0.6, 0.0), 0.052, 3.8, -1.6),
        (on_arm(0.02, 0.05, 0.02), v(0.7, -0.7, 0.3), 0.20, 5.5, 2.6),
        (
            on_arm(0.05, 0.05, -0.02),
            v(0.7, -0.7, -0.3),
            0.20,
            5.5,
            -2.6,
        ),
        (on_arm(0.10, 0.05, 0.0), ARM, 0.16, 4.5, 1.4),
        (on_arm(0.30, 0.04, 0.01), v(0.7, -0.7, 0.4), 0.17, 4.2, -2.4),
        (
            on_arm(0.32, 0.04, -0.01),
            v(0.7, -0.7, -0.4),
            0.17,
            4.2,
            2.4,
        ),
        (on_arm(0.40, 0.04, 0.0), ARM, 0.14, 3.4, 1.0),
        (v(0.050, 1.500, 0.045), v(0.2, -1.0, 0.0), 0.080, 4.0, 1.8),
        (v(0.060, 1.420, 0.060), v(1.0, 0.0, -0.2), 0.12, 4.0, -1.8),
        (v(0.190, 0.760, 0.040), v(0.0, -1.0, 0.4), 0.26, 4.6, 2.4),
        (v(0.195, 0.740, -0.010), v(0.0, -1.0, -0.4), 0.26, 4.6, -2.4),
        (v(0.150, 0.420, 0.045), v(0.3, -1.0, 0.0), 0.24, 3.8, 2.0),
        (v(0.120, 0.400, 0.040), v(-0.3, -1.0, 0.0), 0.22, 3.8, -2.0),
        (v(0.020, 1.380, -0.090), v(1.0, 0.4, 0.0), 0.20, 4.6, 2.2),
        (v(0.020, 1.340, -0.080), v(1.0, -0.2, 0.0), 0.22, 4.6, -2.2),
        (v(0.020, 1.120, -0.050), v(1.0, 0.5, 0.0), 0.16, 4.2, -2.0),
        (on_arm(0.58, 0.02, 0.0), v(0.76, -0.64, 0.2), 0.08, 2.6, 1.6),
    ];
    let many = ((blades.len() as f32 * share).round() as usize).max(1);
    for (index, (from, ahead, length, broad, curl)) in blades.into_iter().take(many).enumerate() {
        let number = set.wrapping_mul(311).wrapping_add(index as u32 * 7);
        let curl = curl * (0.75 + 0.6 * roll(number)) * if set % 2 == 1 { -1.0 } else { 1.0 };
        let nib = nib(from) * broad * wide * 0.95;
        let blade = |share: f32| {
            let share = share.clamp(0.0, 1.0);
            nib * (share * 5.0).min(1.0)
                * (1.0 - share).det_powf(0.8)
                * (1.0 + 0.5 * smooth(0.0, 0.35, share))
        };
        let steps = length * size / 0.005;
        let mut hooks = Vec::new();
        pen.walk(
            from,
            ahead,
            [length * size, 0.005],
            |share, foot, ahead| {
                if hooks.len() < 2 && share > 0.28 + 0.27 * hooks.len() as f32 {
                    hooks.push((foot.at, turned(ahead, foot.out, -0.9 * curl.signum())));
                }
                turned(ahead, foot.out, curl * 2.0 * share / steps)
            },
            blade,
        );
        for (at, ahead) in hooks {
            let steps = length * 0.42 * size / 0.004;
            pen.walk(
                at,
                ahead,
                [length * 0.42 * size, 0.004],
                |_, foot, ahead| turned(ahead, foot.out, curl.signum() * 1.5 / steps),
                |share| 0.85 * nib * (1.0 - share),
            );
        }
    }
}

/// Stars, each joined to one or two of its neighbours.
fn constellations(pen: &mut Pen, ground: &Ground, [size, wide, share]: [f32; 3], set: u32) {
    let apart = |_: Vec3, lie: &Lie| (0.062 + (0.026 - 0.062) * lie.head - 0.018 * lie.arm) * size;
    let strewn = Strewn::over(ground, apart, set.wrapping_add(100));
    let stars: Vec<_> = strewn
        .all()
        .iter()
        .filter(|seed| {
            let lie = Lie::of(seed.at);
            seed.at.x >= 0.0 && lie.cloak + 0.25 * (seed.roll - 0.5) > 1.0 - 1.25 * share
        })
        .copied()
        .collect();
    for (index, star) in stars.iter().enumerate() {
        let nib = nib(star.at) * wide;
        pen.dot(star.at, nib * (1.2 + 1.9 * star.roll * star.roll), 0.0);
        let mut others: Vec<(f32, usize)> = stars
            .iter()
            .enumerate()
            .skip(index + 1)
            .map(|(other, seed)| (seed.at.distance(star.at), other))
            .filter(|(far, _)| *far < star.size * 2.0)
            .collect();
        others.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let joined = if star.roll > 0.6 { 2 } else { 1 };
        for (far, other) in others.into_iter().take(joined) {
            let aim = stars[other].at;
            let step = 0.006f32.min(far * 0.5);
            pen.walk(
                star.at,
                aim - star.at,
                [far, step],
                |_, foot, ahead| {
                    if foot.at.distance_squared(aim) > step * step {
                        aim - foot.at
                    } else {
                        ahead
                    }
                },
                |_| nib * 0.38,
            );
        }
    }
}

const PAINTED: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Width, "Thickness"),
    (Slider::Place, "Height"),
    (Slider::Lean, "Slant"),
    (Slider::Detail, "Roughness"),
];

const fn paint(name: &'static str, label: &'static str, colour: [f32; 3], tip: [f32; 3]) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.0,
        sliders: PAINTED,
    }
}

pub(super) const WARPAINT: Marker = Marker {
    kind: Kind {
        name: "facepaint",
        label: "Face paint",
        group: "Skin",
        styles: &[
            paint("bars", "War paint", [0.55, 0.06, 0.05], [0.55, 0.06, 0.05]),
            paint("kohl", "Dark eyes", [0.05, 0.04, 0.06], [0.30, 0.10, 0.28]),
            paint("mask", "Mask", [0.06, 0.07, 0.10], [0.10, 0.20, 0.30]),
            paint(
                "claws",
                "Three slashes",
                [0.62, 0.08, 0.06],
                [0.40, 0.03, 0.03],
            ),
            paint("skull", "Skull", [0.90, 0.88, 0.82], [0.05, 0.05, 0.06]),
            paint(
                "half",
                "Half a face",
                [0.10, 0.16, 0.42],
                [0.85, 0.70, 0.35],
            ),
            paint(
                "tears",
                "Golden tears",
                [0.94, 0.72, 0.28],
                [0.98, 0.86, 0.55],
            ),
            paint(
                "festival",
                "Festival dots",
                [0.96, 0.96, 0.94],
                [0.20, 0.75, 0.85],
            ),
        ],
    },
    lay: warpaint,
};

fn warpaint(piece: &Piece, _: &Ground, coat: &mut Coat) {
    let kind = piece.style.name;
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    let look = Look {
        size: piece.grown(Slider::Size, 1.0, 0.25),
        wide: piece.grown(Slider::Width, 1.0, 0.35),
        up: 0.006 * piece.extra.place,
        slant: 0.18 * piece.extra.lean,
        rough: (1.0 + 0.6 * piece.extra.detail).max(0.0),
    };
    coat.marks.push(Box::new(move |spot, painted| {
        if spot.lie.head < 0.02 {
            return;
        }
        let (first, second) = look.at(kind, spot);
        // Dry bristles leave streaks across the brow's line.
        let streak = spot.at * Vec3::new(0.25, 1.0, 0.4);
        let streak = super::noise(spot.field, streak, 420.0) + 0.6 * spot.noise(60.0);
        let brushed = 1.0 - 0.30 * (look.rough - 0.5).clamp(0.0, 1.6) * smooth(0.15, 1.0, streak);
        let first = first * brushed * spot.lie.head;
        let second = second * brushed * spot.lie.head;
        over(painted, colour, first * 0.95);
        over(painted, tip, second * 0.95);
        painted.lips *= 1.0 - first.max(second);
        if kind == "tears" {
            painted.metal += (1.0 - painted.metal) * first;
            painted.roughness += (0.26 - painted.roughness) * first;
        } else {
            painted.roughness += (0.62 - painted.roughness) * first.max(second);
        }
        painted.glow += (colour * first * (1.0 - second) + tip * second) * glow;
    }));
}

/// What the sliders make of a painted face.
struct Look {
    size: f32,
    wide: f32,
    up: f32,
    slant: f32,
    rough: f32,
}

impl Look {
    /// How much of its first and of its second colour a face paint lays on a
    /// spot. Distances are in metres on the resting figure's head.
    fn at(&self, kind: &str, spot: &Spot) -> (f32, f32) {
        let at = spot.at;
        let edge = 0.0006 + 0.0006 * self.rough;
        let torn = self.rough * (0.0011 * spot.noise(120.0) + 0.0006 * spot.noise(330.0));
        let front = smooth(0.02, 0.06, at.z);
        let x = at.x;
        let y = at.y - self.up - self.slant * (x - EYE.x) + torn;
        // How far inside something `half` across a value lies, as cover.
        let within = |off: f32, half: f32| smooth(half + edge, half - edge, off.abs());
        let between = |from: f32, to: f32, value: f32| {
            smooth(from - edge, from + edge, value) * smooth(to + edge, to - edge, value)
        };
        let eye = Vec2::new(x - EYE.x, y - EYE.y);
        match kind {
            "bars" => {
                let half = 0.0030 * self.wide;
                let every = 0.0060 * self.wide.max(0.6) + 0.0055;
                let bars = (0..2)
                    .map(|bar| within(y - (1.5850 - every * bar as f32) - 0.10 * (x - 0.03), half))
                    .fold(0.0, f32::max);
                let run = between(0.020, 0.020 + 0.040 * self.size, x);
                (bars * run * front, 0.0)
            }
            "kohl" => {
                // A shadow that lifts at the outer corner.
                let out = eye.x.max(0.0);
                let bent = eye.y - 0.45 * out * (out / 0.03).min(1.0);
                let reach =
                    Vec2::new(eye.x / (0.024 * self.size), bent / (0.0115 * self.wide)).length();
                let dark = smooth(1.05, 0.55, reach);
                (
                    dark * front,
                    smooth(1.55, 0.85, reach) * (1.0 - dark) * 0.7 * front,
                )
            }
            "mask" => {
                let half = 0.0150 * self.wide * (1.0 + 0.25 * smooth(0.010, 0.032, x));
                let end = 0.055 + 0.03 * self.size;
                let sharp = half * (1.0 - smooth(0.045, end, x));
                let line = y - EYE.y - 0.0025 - 0.16 * (x - 0.030).max(0.0);
                let body = smooth(sharp + edge, sharp - edge, line.abs());
                let rim = body * (1.0 - smooth(0.0, 0.0030, sharp - line.abs()));
                (body * front, rim * front)
            }
            "claws" => {
                if !spot.left {
                    return (0.0, 0.0);
                }
                let across = eye.x + 0.42 * eye.y;
                let slash = (0..3)
                    .map(|claw| {
                        let along = (eye.y + 0.004 + 0.004 * claw as f32) / (0.036 * self.size);
                        let half = 0.0021 * self.wide * (1.0 - along * along).max(0.0);
                        let off = across - (claw as f32 - 1.0) * 0.0105 * self.size;
                        if half <= 0.0 {
                            0.0
                        } else {
                            within(off + torn, half)
                        }
                    })
                    .fold(0.0, f32::max);
                (slash * front, 0.0)
            }
            "skull" => {
                let base = smooth(0.0, 0.035, at.z) * smooth(1.482, 1.494, y);
                let socket =
                    Vec2::new(eye.x / 0.0225, (eye.y + 0.001) / 0.0195).length() / self.size.sqrt();
                let socket = smooth(1.06, 0.92, socket);
                let nose = smooth(
                    1.0,
                    0.86,
                    x / (0.0035 + 0.45 * (1.588 - y).max(0.0)).max(1.0e-4),
                ) * between(1.566, 1.588, y);
                let hollow = Vec2::new(
                    (x - 0.054) / 0.016,
                    (y - 1.553 - 0.35 * (x - 0.054)) / 0.0085,
                )
                .length();
                let hollow = smooth(1.10, 0.55, hollow) * 0.85;
                // Teeth: a line along the mouth and short ones across it.
                let bow = 1.5355 + 0.14 * (x - 0.012).max(0.0);
                let reach = smooth(0.052, 0.046, x);
                let seam = within(y - bow, 0.0011 * self.wide) * reach;
                let tooth = (x / 0.0072 - (x / 0.0072).floor() - 0.5).abs() * 0.0072;
                let roots = smooth(0.0009 * self.wide + edge * 0.6, 0.0004, 0.0036 - tooth)
                    * within(y - bow, 0.0125 * (1.0 - 0.5 * smooth(0.02, 0.05, x)))
                    * reach;
                (
                    base,
                    socket.max(nose).max(hollow).max(seam).max(roots) * front,
                )
            }
            "half" => {
                let side = if spot.left { x } else { -x };
                let border =
                    side + 0.006 * self.rough * spot.noise(38.0) + self.slant * (at.y - 1.60) * 2.0;
                let half = smooth(-0.0008, 0.0008, border) * smooth(1.44, 1.47, at.y);
                let line = within(border, 0.0016 * self.wide) * smooth(1.44, 1.47, at.y);
                (half, line * front)
            }
            "tears" => {
                let runs = [(0.0262, 0.030), (0.0320, 0.052), (0.0378, 0.024)];
                let shown = runs
                    .iter()
                    .map(|&(from, long)| {
                        let long = long * self.size;
                        let down = (1.5965 - y) / long;
                        let sway = 0.0012 * (y * 160.0 + from * 900.0).det_sin();
                        let drop = 1.0 + 0.9 * smooth(0.70, 0.95, down);
                        within(x - from - sway, 0.00125 * self.wide * drop)
                            * between(1.5965 - long, 1.5985, y)
                    })
                    .fold(0.0, f32::max);
                (shown * front, 0.0)
            }
            _ => {
                // Dots over each brow, down the middle of the forehead and
                // round the eye's outer corner, by turns in either colour.
                const DOTS: [(f32, f32, f32); 14] = [
                    (0.0095, 1.6300, 0.0013),
                    (0.0175, 1.6340, 0.0016),
                    (0.0260, 1.6365, 0.0019),
                    (0.0345, 1.6365, 0.0021),
                    (0.0425, 1.6335, 0.0019),
                    (0.0495, 1.6280, 0.0016),
                    (0.0540, 1.6090, 0.0020),
                    (0.0530, 1.5990, 0.0018),
                    (0.0490, 1.5905, 0.0016),
                    (0.0430, 1.5845, 0.0013),
                    (0.0000, 1.6330, 0.0030),
                    (0.0000, 1.6430, 0.0022),
                    (0.0000, 1.6510, 0.0016),
                    (0.0000, 1.6575, 0.0011),
                ];
                let mut cover = (0.0f32, 0.0f32);
                for (index, (dot_x, dot_y, half)) in DOTS.into_iter().enumerate() {
                    let from = Vec2::new(x - dot_x * self.size.powi(2).min(1.3), y - dot_y);
                    let half = half * self.wide;
                    let dot = smooth(half + 0.0004, half - 0.0004, from.length());
                    let kept = if index % 2 == 0 {
                        &mut cover.0
                    } else {
                        &mut cover.1
                    };
                    *kept = kept.max(dot);
                }
                (cover.0 * front, cover.1 * front)
            }
        }
    }
}
