//! Scales, stripes, spots and cracks: patterns that run over the whole skin.

use glam::Vec3;

use super::strewn::Strewn;
use super::{Coat, Ground, Lie, Marker, Spot, over, roll, smooth};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::extras::Piece;
use crate::texture::shade::linear;

/// How far a pattern reaches over the body, as every pattern here means it.
#[derive(Clone, Copy)]
struct Cover {
    /// The least [`Lie::cloak`] it shows at.
    from: f32,
    soft: f32,
    /// How much of it the face and the body keep.
    face: f32,
    body: f32,
}

impl Cover {
    /// `usual` is how much of the body the design covers, from 0 to 1.
    fn of(piece: &Piece, usual: f32) -> Self {
        let place = piece.extra.place;
        Self {
            from: 1.0 - piece.moved(Slider::Spread, usual, 0.24),
            soft: 0.16,
            face: (1.0 + 0.5 * place).clamp(0.0, 1.0),
            body: (1.0 - 0.5 * place).clamp(0.0, 1.0),
        }
    }

    fn at(self, lie: &Lie, ragged: f32) -> f32 {
        let own = self.body + (self.face - self.body) * lie.head;
        smooth(
            self.from - self.soft,
            self.from + self.soft,
            lie.cloak + ragged,
        ) * own
    }
}

/// How large a pattern may be drawn on each part: a face carries small scales
/// and an atlas has fewer texels for a back.
fn by_part(at: Vec3, lie: &Lie) -> f32 {
    let trunk = 0.0150;
    let limb = 0.0125 + (0.0095 - 0.0125) * lie.arm;
    let limbs = lie.arm.max(1.0 - smooth(0.80, 0.90, at.y));
    let body = trunk + (limb - trunk) * limbs;
    let body = body * (1.0 - 0.35 * smooth(0.72, 0.95, lie.tipward));
    body + (0.0068 - body) * smooth(1.33, 1.52, at.y) * (1.0 - lie.arm)
}

const COVERING: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "How much of the body"),
    (Slider::Place, "Body or face"),
    (Slider::Width, "Gaps"),
    (Slider::Detail, "Relief"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders,
    }
}

pub(super) const SCALES: Marker = Marker {
    kind: Kind {
        name: "scales",
        label: "Scales",
        group: "Skin",
        styles: &[
            style(
                "lizard",
                "Lizard",
                [[0.20, 0.36, 0.20], [0.52, 0.62, 0.28]],
                0.0,
                COVERING,
            ),
            style(
                "dragon",
                "Dragon",
                [[0.34, 0.06, 0.05], [0.74, 0.26, 0.10]],
                0.0,
                COVERING,
            ),
            style(
                "fish",
                "Sea folk",
                [[0.10, 0.42, 0.52], [0.52, 0.86, 0.80]],
                0.0,
                COVERING,
            ),
            style(
                "snake",
                "Snake",
                [[0.50, 0.40, 0.22], [0.16, 0.11, 0.07]],
                0.0,
                COVERING,
            ),
            style(
                "plates",
                "Machine plates",
                [[0.62, 0.66, 0.72], [0.30, 0.80, 1.00]],
                0.35,
                COVERING,
            ),
        ],
    },
    lay: scales,
};

fn scales(piece: &Piece, ground: &Ground, coat: &mut Coat) {
    let kind = piece.style.name;
    let bulk = match kind {
        "dragon" => 1.35,
        "plates" => 3.4,
        "fish" => 1.05,
        "snake" => 0.90,
        _ => 0.95,
    };
    let size = piece.grown(Slider::Size, bulk, 0.32);
    let strewn = Strewn::over(ground, |at, lie| (by_part(at, lie) * size).max(0.0036), 1);
    let cover = Cover::of(piece, if kind == "plates" { 0.75 } else { 0.62 });
    let gap = piece.grown(Slider::Width, 0.035, 0.55).min(0.4);
    let relief = (1.0 + 0.45 * piece.extra.detail).max(0.0);
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    // How much of a scale is there: whole, or missing, or smaller at the edge
    // of the scaled part.
    let there = move |seed: &super::strewn::Seed| {
        smooth(
            0.30,
            0.62,
            cover.at(&Lie::of(seed.at), 0.34 * (seed.roll - 0.5)),
        )
    };
    if matches!(kind, "plates" | "lizard") {
        let plates = kind == "plates";
        coat.marks.push(Box::new(move |spot, painted| {
            let Some(near) = strewn.nearest(spot.at, spot.facet) else {
                return;
            };
            let seed = near.seed;
            let there = there(&seed) * spot.room;
            let inside = near.edge / seed.size - gap - 0.30 * (1.0 - there);
            let shown = smooth(-0.02, 0.05, inside) * smooth(0.0, 0.25, there);
            let rift = there * (1.0 - shown);
            painted.colour *= 1.0 - (0.60 * relief).min(0.88) * rift;
            painted.height -= 0.8 * relief * rift;
            if plates && glow > 0.0 {
                let seam = 1.0 - smooth(0.0004, 0.0014, near.edge);
                painted.glow += tip * (glow * seam * there);
            }
            let from = (spot.at - seed.at) / seed.size;
            let along = from.dot(seed.down);
            let dome = smooth(0.0, 0.30, inside);
            let shade = if plates {
                colour * (0.90 + 0.20 * seed.roll)
            } else {
                let patch = smooth(-0.25, 0.45, spot.noise(10.0));
                colour.lerp(tip, (0.65 * patch + 0.45 * dome).clamp(0.0, 1.0))
                    * (0.66 + 0.30 * seed.roll + 0.36 * dome)
            };
            over(painted, shade, shown * 0.96);
            let (rough, metal) = if plates { (0.34, 0.85) } else { (0.36, 0.0) };
            painted.roughness += (rough - painted.roughness) * shown;
            painted.metal += (metal - painted.metal) * shown;
            painted.height += relief * shown * (dome + 0.3 * along);
        }));
        return;
    }
    coat.marks.push(Box::new(move |spot, painted| {
        let Some(scale) = strewn.lapped(spot.at, spot.facet, 0.86) else {
            return;
        };
        let seed = scale.seed;
        let there = there(&seed) * spot.room;
        let rim = scale.inside - gap - 0.45 * (1.0 - there);
        let shown = smooth(-0.02, 0.03, rim) * smooth(0.0, 0.25, there);
        if there <= 0.0 {
            return;
        }
        let under = 1.0 - smooth(0.0, 0.30, scale.clear);
        let lie = Lie::of(seed.at);
        let worn = smooth(0.16, 0.02, rim);
        let shade = match kind {
            // A dark root, a ridge along the middle, a pale worn rim.
            "dragon" => {
                let ridge =
                    smooth(0.10, 0.02, scale.across.abs()) * smooth(0.75, 0.35, scale.along);
                colour.lerp(
                    tip,
                    (0.10 + 0.55 * scale.along + 0.45 * ridge + 0.45 * worn).clamp(0.0, 1.0),
                )
            }
            "fish" => {
                let play = 0.35 + 0.55 * spot.noise(12.0) + 0.55 * scale.along + 0.35 * worn;
                colour.lerp(tip, play.clamp(0.0, 1.0))
            }
            // Diamonds down the back, their edges darker than what they hold.
            _ => {
                let row = lie.stripes(0.105, 0.048);
                let bow = (row - row.floor() - 0.5).abs() * 2.0;
                let mark = bow + 1.3 * (1.0 - lie.cloak);
                let mark = smooth(0.62, 0.72, mark) * smooth(1.10, 1.00, mark);
                colour.lerp(tip, mark.max(0.12 * seed.roll))
            }
        };
        let light = (0.86 + 0.28 * seed.roll) * (1.0 - (0.62 * relief).min(0.9) * under);
        over(painted, shade * light, shown * 0.97);
        let (rough, metal) = if kind == "fish" {
            (0.24, 0.30)
        } else {
            (0.38, 0.0)
        };
        painted.roughness += (rough - painted.roughness) * shown;
        painted.metal += (metal - painted.metal) * shown;
        painted.height += relief * shown * (0.9 * scale.along - 0.9 * under + 0.3);
    }));
}

const LINED: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Width, "Thickness"),
    (Slider::Spread, "How much of the body"),
    (Slider::Curve, "Slant"),
    (Slider::Detail, "Raggedness"),
    (Slider::Place, "Body or face"),
];

pub(super) const STRIPES: Marker = Marker {
    kind: Kind {
        name: "stripes",
        label: "Stripes",
        group: "Skin",
        styles: &[
            style(
                "tiger",
                "Tiger",
                [[0.07, 0.05, 0.04], [0.20, 0.10, 0.05]],
                0.0,
                LINED,
            ),
            style(
                "zebra",
                "Zebra",
                [[0.05, 0.05, 0.06], [0.05, 0.05, 0.06]],
                0.0,
                LINED,
            ),
            style(
                "bands",
                "Bands",
                [[0.10, 0.35, 0.42], [0.10, 0.55, 0.60]],
                0.0,
                LINED,
            ),
            style(
                "neon",
                "Neon",
                [[0.10, 0.90, 1.00], [0.90, 0.20, 1.00]],
                0.8,
                LINED,
            ),
        ],
    },
    lay: stripes,
};

fn stripes(piece: &Piece, _: &Ground, coat: &mut Coat) {
    let kind = piece.style.name;
    let (usual, broad, torn, slant) = match kind {
        "zebra" => (1.05, 0.52, 0.55, 0.030),
        "bands" => (1.40, 0.30, 0.0, 0.0),
        "neon" => (0.72, 0.16, 0.25, 0.055),
        _ => (0.68, 0.40, 0.85, 0.045),
    };
    let size = piece.grown(Slider::Size, 1.0, 0.35);
    let broad = piece.grown(Slider::Width, broad, 0.32).min(0.92);
    let torn = (torn + 0.4 * piece.extra.detail).max(0.0);
    let slant = slant + 0.05 * piece.extra.curve;
    let cover = Cover::of(piece, usual);
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    coat.marks.push(Box::new(move |spot, painted| {
        let lie = &spot.lie;
        let (body, face) = (0.052 * size, 0.0185 * size);
        let every = body + (face - body) * smooth(1.475, 1.545, lie.height) * lie.head;
        let drift = |body: f32, face: f32| {
            let near = if lie.head > 0.0 {
                spot.noise(face) * lie.head
            } else {
                0.0
            };
            near + spot.noise(body) * (1.0 - lie.head)
        };
        let sway = 0.55 * drift(5.0 / size, 13.0 / size) + 0.22 * drift(16.0 / size, 32.0 / size);
        let run =
            lie.stripes(body, face) + slant * (1.0 - lie.cloak) * (1.0 - 0.45 * lie.head) / every;
        let run = run + sway * torn;
        let number = run.floor();
        let off = (run - number - 0.5).abs() * 2.0;
        let own = roll((number + 4096.0) as u32);
        // Each ends where it likes, running out to a point.
        let share = cover.at(lie, 0.20 * (own - 0.5) + 0.10 * torn * spot.noise(24.0));
        let half = broad * (0.75 + 0.5 * own) * share.det_powf(0.6);
        let fine = 0.0016 / every;
        let shown = smooth(half + fine, half - fine, off) * smooth(0.02, 0.12, share) * spot.room;
        let shade = colour.lerp(tip, smooth(0.3, 1.0, off / half.max(1.0e-3)));
        over(painted, shade, shown * 0.95);
        painted.glow += shade * (glow * shown);
    }));
}

const DOTTED: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Width, "Fullness"),
    (Slider::Spread, "How much of the body"),
    (Slider::Detail, "Raggedness"),
    (Slider::Place, "Body or face"),
];

pub(super) const SPOTS: Marker = Marker {
    kind: Kind {
        name: "spots",
        label: "Spots",
        group: "Skin",
        styles: &[
            style(
                "leopard",
                "Leopard",
                [[0.08, 0.05, 0.04], [0.52, 0.30, 0.13]],
                0.0,
                DOTTED,
            ),
            style(
                "dots",
                "Dots",
                [[0.10, 0.10, 0.12], [0.10, 0.10, 0.12]],
                0.0,
                DOTTED,
            ),
            style(
                "fawn",
                "Fawn",
                [[0.94, 0.90, 0.82], [0.94, 0.90, 0.82]],
                0.0,
                DOTTED,
            ),
            style(
                "giraffe",
                "Giraffe",
                [[0.36, 0.18, 0.08], [0.24, 0.11, 0.05]],
                0.0,
                DOTTED,
            ),
            style(
                "patches",
                "Patches",
                [[0.09, 0.08, 0.08], [0.16, 0.12, 0.10]],
                0.0,
                DOTTED,
            ),
            style(
                "stars",
                "Stars",
                [[1.00, 0.95, 0.80], [0.55, 0.75, 1.00]],
                0.9,
                DOTTED,
            ),
        ],
    },
    lay: spots,
};

fn spots(piece: &Piece, ground: &Ground, coat: &mut Coat) {
    let kind = piece.style.name;
    let (spread, usual, full, torn) = match kind {
        "leopard" => (2.5, 0.80, 0.42, 0.55),
        "fawn" => (2.6, 0.45, 0.20, 0.15),
        "giraffe" => (4.6, 1.10, 0.13, 0.35),
        "patches" => (6.0, 1.10, 0.50, 1.0),
        "stars" => (1.9, 1.00, 0.10, 0.0),
        _ => (2.3, 0.85, 0.30, 0.10),
    };
    let size = piece.grown(Slider::Size, spread, 0.35);
    let strewn = Strewn::over(ground, |at, lie| (by_part(at, lie) * size).max(0.006), 2);
    let cover = Cover::of(piece, usual);
    let full = piece.grown(Slider::Width, full, 0.25);
    let torn = (torn + 0.25 * piece.extra.detail).max(0.0);
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    let ragged = move |spot: &Spot, size: f32| {
        torn * (0.22 * spot.noise(0.9 / size) + 0.10 * spot.noise(2.6 / size))
    };
    coat.marks.push(Box::new(move |spot, painted| {
        let Some(near) = strewn.nearest(spot.at, spot.facet) else {
            return;
        };
        let seed = near.seed;
        let share = cover.at(&Lie::of(seed.at), 0.25 * (seed.roll - 0.5)) * spot.room;
        if share <= 0.02 {
            return;
        }
        let off = near.far / seed.size + ragged(spot, seed.size);
        let fine = 0.0009 / seed.size;
        let (shown, shade) = match kind {
            // Patches with pale lines between them.
            "giraffe" => {
                let inside = near.edge / seed.size + 0.5 * ragged(spot, seed.size);
                let shown = smooth(full - fine, full + fine, inside);
                (
                    shown * smooth(0.1, 0.5, share),
                    colour.lerp(tip, smooth(0.35, 0.05, inside)),
                )
            }
            "patches" => {
                let full = full * (0.35 + 1.0 * seed.roll);
                (
                    smooth(full + fine, full - fine, off) * share,
                    colour.lerp(tip, seed.roll),
                )
            }
            "leopard" => {
                let full = full * (0.75 + 0.35 * seed.roll) * share.det_powf(0.4);
                let core = smooth(full * 0.62 + fine, full * 0.50 - fine, off);
                // A rosette is a broken ring; small ones are whole.
                let gap =
                    smooth(0.15, 0.45, spot.noise(1.7 / seed.size)) * smooth(0.3, 0.6, off / full);
                let shown = smooth(full + fine, full - fine, off) * (1.0 - 0.9 * gap);
                (
                    shown,
                    colour.lerp(tip, core * f32::from(u8::from(seed.roll > 0.25))),
                )
            }
            "stars" => {
                // Few large ones, many faint.
                let bright = seed.roll.powi(4);
                let full = full * (0.55 + 1.5 * bright);
                let shown = smooth(full + fine * 1.6, (full - fine).max(0.0), off);
                (
                    shown * share * (0.35 + 0.65 * bright),
                    colour.lerp(tip, roll((seed.roll * 1.0e6) as u32)),
                )
            }
            _ => {
                let full = full * (0.70 + 0.6 * seed.roll) * share.det_powf(0.4);
                (
                    smooth(full + fine, full - fine, off),
                    colour.lerp(tip, seed.roll),
                )
            }
        };
        over(painted, shade, shown * 0.95);
        painted.glow += shade * (glow * shown);
    }));
}

const BROKEN: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Width, "Thickness"),
    (Slider::Spread, "How much of the body"),
    (Slider::Detail, "How many"),
    (Slider::Place, "Body or face"),
];

pub(super) const CRACKS: Marker = Marker {
    kind: Kind {
        name: "cracks",
        label: "Cracks",
        group: "Skin",
        styles: &[
            style(
                "lava",
                "Lava",
                [[1.00, 0.24, 0.03], [1.00, 0.82, 0.30]],
                1.0,
                BROKEN,
            ),
            style(
                "gold",
                "Mended with gold",
                [[0.96, 0.68, 0.26], [1.00, 0.84, 0.48]],
                0.0,
                BROKEN,
            ),
            style(
                "ice",
                "Ice",
                [[0.55, 0.85, 1.00], [0.94, 0.99, 1.00]],
                0.35,
                BROKEN,
            ),
            style(
                "porcelain",
                "Old porcelain",
                [[0.16, 0.12, 0.11], [0.10, 0.08, 0.08]],
                0.0,
                BROKEN,
            ),
        ],
    },
    lay: cracks,
};

fn cracks(piece: &Piece, ground: &Ground, coat: &mut Coat) {
    let kind = piece.style.name;
    let (spread, wide, many) = match kind {
        "gold" => (5.6, 0.0016, 0.72),
        "ice" => (3.8, 0.0009, 0.85),
        "porcelain" => (3.2, 0.0005, 0.80),
        _ => (3.6, 0.0013, 0.88),
    };
    let size = piece.grown(Slider::Size, spread, 0.35);
    let strewn = Strewn::over(ground, |at, lie| (by_part(at, lie) * size).max(0.007), 3);
    let cover = Cover::of(piece, 0.85);
    let wide = piece.grown(Slider::Width, wide, 0.45);
    let many = piece.moved(Slider::Detail, many, 0.16).clamp(0.0, 1.0);
    let (colour, tip) = (linear(piece.colour), linear(piece.tip));
    let glow = piece.glow;
    coat.marks.push(Box::new(move |spot, painted| {
        // The skin is read a little beside itself, so no crack is straight.
        let bend = Vec3::new(spot.noise(45.0), spot.noise(47.0), spot.noise(43.0)) * 0.0022
            + Vec3::new(spot.noise(150.0), spot.noise(140.0), 0.0) * 0.0007;
        let Some(near) = strewn.nearest(spot.at + bend, spot.facet) else {
            return;
        };
        if near.line > many {
            return;
        }
        let share = cover.at(&spot.lie, 0.30 * spot.noise(20.0)) * spot.room;
        // A face's cracks are finer than a back's, which has fewer texels.
        let coarse = 1.0 + 1.1 * (1.0 - spot.lie.head) * (1.0 - 0.5 * spot.lie.arm);
        let wide = wide * coarse * (0.55 + 0.9 * near.line / many.max(0.01)) * share;
        let fine = 0.00035 * coarse;
        let line =
            smooth(wide + fine, (wide - fine).max(0.0), near.edge) * smooth(0.05, 0.3, share);
        let beside = (1.0 - smooth(0.0, 5.0 * wide + 0.001, near.edge)) * share;
        match kind {
            "lava" => {
                painted.colour *= 1.0 - 0.80 * beside;
                painted.roughness += 0.25 * beside;
                let heat = smooth(wide, 0.0, near.edge);
                let shade = colour.lerp(tip, heat);
                over(painted, shade, line);
                painted.glow += shade * (glow * (line + 0.10 * beside));
            }
            "gold" => {
                over(painted, colour.lerp(tip, line), line);
                painted.metal += (0.6 - painted.metal) * line;
                painted.roughness += (0.24 - painted.roughness) * line;
                painted.height += 0.8 * line;
                return;
            }
            "ice" => {
                over(painted, tip, 0.45 * beside);
                over(painted, colour, line);
                painted.roughness -= 0.25 * beside;
                painted.glow += colour * (glow * line);
            }
            _ => over(painted, colour, line * 0.9),
        }
        painted.height -= 1.2 * line;
    }));
}
