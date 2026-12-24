//! What a skin is made of, and how it darkens toward the hands.

use glam::Vec3;

use super::{Coat, Ground, Hide, Marker, over, smooth};
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::Piece;
use crate::texture::shade::linear;

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Detail, "Mottling"),
    (Slider::Size, "Grain"),
    (Slider::Width, "Shine"),
    (Slider::Place, "Blood"),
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

pub(super) const MARKER: Marker = Marker {
    kind: Kind {
        name: "skin",
        label: "Skin of another colour",
        group: "Skin",
        styles: &[
            style(
                "tinted",
                "Any colour",
                [0.36, 0.60, 0.80],
                [0.30, 0.30, 0.62],
                0.0,
            ),
            style(
                "metal",
                "Metal",
                [1.00, 0.78, 0.42],
                [0.80, 0.50, 0.24],
                0.0,
            ),
            style(
                "stone",
                "Stone",
                [0.66, 0.65, 0.62],
                [0.38, 0.37, 0.38],
                0.0,
            ),
            style(
                "undead",
                "Undead",
                [0.55, 0.62, 0.52],
                [0.34, 0.26, 0.36],
                0.0,
            ),
            style("jade", "Jade", [0.30, 0.62, 0.46], [0.72, 0.86, 0.70], 0.0),
            style(
                "spirit",
                "Spirit",
                [0.32, 0.58, 0.76],
                [0.66, 0.92, 1.00],
                0.10,
            ),
        ],
    },
    lay,
};

pub(super) fn hide(piece: &Piece) -> Hide {
    let (tone, tip) = (linear(piece.colour), linear(piece.tip));
    let metal = f32::from(u8::from(piece.style.name == "metal"));
    let rough = match piece.style.name {
        "metal" => 0.30,
        "stone" => 0.78,
        "jade" => 0.24,
        "undead" => 0.66,
        _ => 0.52,
    };
    let blood: f32 = match piece.style.name {
        "tinted" => 0.8,
        "undead" => 0.5,
        _ => 0.0,
    };
    Hide {
        tone,
        lip: tip.lerp(tone, 0.35),
        roughness: piece.moved(Slider::Width, rough, -0.09).clamp(0.05, 0.95),
        metal,
        blood: piece.moved(Slider::Place, blood, 0.4).max(0.0),
        glow: tone * piece.glow,
    }
}

fn lay(piece: &Piece, _: &Ground, coat: &mut Coat) {
    let own = hide(piece);
    coat.hide = Some(own);
    let tip = linear(piece.tip);
    let much = (1.0 + 0.5 * piece.extra.detail).max(0.0);
    let cycles = piece.grown(Slider::Size, 1.0, -0.30);
    let kind = piece.style.name;
    coat.marks.push(Box::new(move |spot, painted| match kind {
        // Marble: thin dark veins where a bent field crosses nothing.
        "stone" | "jade" => {
            let bent = spot.noise(7.0 * cycles) + 0.45 * spot.noise(19.0 * cycles);
            let vein = 1.0 - smooth(0.0, 0.10, bent.abs());
            let cloud = 0.5 + 0.5 * spot.noise(11.0 * cycles + 3.0);
            over(painted, tip, (0.55 * vein * cloud + 0.18 * cloud) * much);
            painted.height -= 0.2 * vein * much;
        }
        "metal" => {
            let worn = smooth(
                -0.2,
                0.7,
                spot.noise(16.0 * cycles) + 0.4 * spot.noise(60.0 * cycles),
            );
            over(painted, tip, 0.40 * worn * much);
            painted.roughness += 0.10 * worn * much;
        }
        "undead" => {
            let blotch = smooth(
                0.05,
                0.75,
                spot.noise(14.0 * cycles) + 0.5 * spot.noise(40.0 * cycles),
            );
            let sunk =
                spot.lie.head * (1.0 - smooth(0.012, 0.030, spot.at.distance(super::lie::EYE)));
            over(
                painted,
                tip,
                (0.45 * blotch + 0.75 * sunk) * much * spot.room.max(0.4),
            );
        }
        _ => {
            // Deeper on the back and the outer side, as skin that sees light is.
            let cloud = 0.5 + 0.5 * spot.noise(9.0 * cycles);
            over(
                painted,
                tip,
                (0.30 * spot.lie.cloak * cloud + 0.06 * cloud) * much,
            );
        }
    }));
}

pub(super) const FADE: Marker = Marker {
    kind: Kind {
        name: "fade",
        label: "Fading colour",
        group: "Skin",
        styles: &[
            Style {
                name: "dipped",
                label: "Dipped hands and feet",
                colour: [0.05, 0.05, 0.08],
                tip: [0.16, 0.09, 0.22],
                glow: 0.0,
                sliders: &[
                    (Slider::Length, "How far up"),
                    (Slider::Curve, "Raggedness"),
                    (Slider::Detail, "Strength"),
                ],
            },
            Style {
                name: "back",
                label: "Dark back",
                colour: [0.16, 0.20, 0.30],
                tip: [0.16, 0.20, 0.30],
                glow: 0.0,
                sliders: &[
                    (Slider::Length, "How far round"),
                    (Slider::Curve, "Raggedness"),
                    (Slider::Detail, "Strength"),
                ],
            },
            Style {
                name: "ember",
                label: "Glowing hands and feet",
                colour: [1.0, 0.30, 0.05],
                tip: [1.0, 0.75, 0.20],
                glow: 0.7,
                sliders: &[
                    (Slider::Length, "How far up"),
                    (Slider::Curve, "Raggedness"),
                    (Slider::Detail, "Strength"),
                ],
            },
        ],
    },
    lay: fade,
};

fn fade(piece: &Piece, _: &Ground, coat: &mut Coat) {
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    let back = piece.style.name == "back";
    let reach = piece.moved(Slider::Length, 0.42, 0.13);
    let ragged = (0.10 + 0.08 * piece.extra.curve).max(0.0);
    let strength = piece.moved(Slider::Detail, 0.92, 0.25).clamp(0.0, 1.0);
    coat.marks.push(Box::new(move |spot, painted| {
        let torn = ragged * (spot.noise(18.0) + 0.5 * spot.noise(55.0));
        let along = if back {
            spot.lie.cloak
        } else {
            spot.lie.tipward
        } + torn;
        let cover = smooth(1.0 - reach - 0.16, 1.0 - reach + 0.16, along) * strength * spot.room;
        if glow > 0.0 {
            // Coal, with fire in its seams, hottest at the tips.
            let seam = 1.0 - (spot.noise(34.0) + 0.35 * spot.noise(90.0)).abs() * 1.9;
            let heat = smooth(0.95 - 0.55 * cover, 1.02, seam) * cover;
            over(painted, colour * 0.05, cover);
            over(painted, colour.lerp(tip, heat * heat), heat);
            painted.glow += (colour.lerp(tip, heat * heat) * heat + colour * 0.10 * cover) * glow;
            return;
        }
        // The second colour shows where the first begins.
        let edge = 1.0 - smooth(0.35, 0.95, cover);
        let shade: Vec3 = colour.lerp(tip, edge);
        over(painted, shade, cover);
    }));
}
