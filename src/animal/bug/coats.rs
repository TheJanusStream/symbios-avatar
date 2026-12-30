//! What they wear, in linear light.

use super::super::coat::{Coat, Ink, Place, Stroke};
use super::coat::Patch::{self, *};
use super::net::Piece::*;

const fn on(patch: Patch, ink: Ink, much: f32) -> Stroke {
    Stroke {
        place: Place::Shell(patch),
        ink,
        much,
    }
}

use Ink::{Dark, Ground, Leather, Light, Warm};

/// A coat: its name, its five inks - ground, dark, light, warm, leather - and what
/// lies on the ground.
const fn coat(name: &'static str, inks: [[f32; 3]; 5], strokes: &'static [Stroke]) -> Coat {
    Coat {
        name,
        inks,
        strokes,
    }
}

const LADYBIRDS: &[Stroke] = &[
    on(All(Cases), Warm, 1.0),
    on(
        Spots(
            Cases,
            &[
                [0.86, 0.0, 0.085],
                [0.66, 0.50, 0.075],
                [0.42, 0.16, 0.080],
                [0.26, 0.56, 0.070],
            ],
        ),
        Ground,
        1.0,
    ),
    on(Spots(Cases, &[[0.955, 0.12, 0.030]]), Light, 0.9),
    on(Spots(Chest, &[[0.72, 0.42, 0.16]]), Light, 1.0),
    on(Spots(Head, &[[0.62, 0.22, 0.10]]), Light, 0.9),
    on(Legs(0.75), Leather, 0.7),
    on(All(Feeler), Leather, 0.6),
];

/// The seven-spotted ladybird.
pub const SEVEN_SPOTS: Coat = coat(
    "seven spots",
    [
        [0.012, 0.012, 0.014],
        [0.020, 0.016, 0.014],
        [0.80, 0.76, 0.66],
        [0.62, 0.030, 0.012],
        [0.05, 0.04, 0.035],
    ],
    LADYBIRDS,
);

/// A yellow one with many spots.
pub const LEMON: Coat = coat(
    "lemon ladybird",
    [
        [0.014, 0.013, 0.012],
        [0.020, 0.016, 0.014],
        [0.84, 0.74, 0.44],
        [0.82, 0.50, 0.030],
        [0.30, 0.18, 0.03],
    ],
    &[
        on(All(Cases), Warm, 1.0),
        on(
            Spots(
                Cases,
                &[
                    [0.88, 0.10, 0.050],
                    [0.84, 0.62, 0.052],
                    [0.68, 0.32, 0.060],
                    [0.62, 0.78, 0.050],
                    [0.52, 0.08, 0.055],
                    [0.42, 0.52, 0.060],
                    [0.30, 0.22, 0.052],
                    [0.28, 0.80, 0.045],
                    [0.16, 0.50, 0.045],
                ],
            ),
            Ground,
            1.0,
        ),
        on(All(Chest), Light, 1.0),
        on(
            Spots(
                Chest,
                &[[0.52, 0.10, 0.11], [0.40, 0.42, 0.09], [0.76, 0.20, 0.07]],
            ),
            Ground,
            1.0,
        ),
        on(Legs(0.25), Leather, 0.8),
        on(All(Feeler), Leather, 0.8),
    ],
);

/// A black one with two red spots.
pub const TWO_SPOTS: Coat = coat(
    "two red spots",
    [
        [0.012, 0.011, 0.012],
        [0.020, 0.016, 0.014],
        [0.80, 0.74, 0.62],
        [0.62, 0.045, 0.014],
        [0.05, 0.04, 0.035],
    ],
    &[
        on(Spots(Cases, &[[0.62, 0.42, 0.150]]), Warm, 1.0),
        on(Spots(Chest, &[[0.72, 0.42, 0.16]]), Light, 0.8),
        on(Legs(0.75), Leather, 0.7),
    ],
);

/// A stag beetle: black before, chestnut behind and in the jaws.
pub const CHESTNUT: Coat = coat(
    "chestnut stag",
    [
        [0.014, 0.010, 0.010],
        [0.030, 0.012, 0.008],
        [0.34, 0.22, 0.10],
        [0.105, 0.024, 0.010],
        [0.20, 0.13, 0.04],
    ],
    &[
        on(All(Cases), Warm, 1.0),
        on(Line(Cases, 0.0, 0.05), Ground, 0.6),
        on(All(Jaw), Warm, 1.0),
        on(Along(Jaw, 0.80, 1.1), Ground, 0.7),
    ],
);

/// A golden stag beetle, which shines like brass.
pub const GOLDEN_STAG: Coat = coat(
    "golden stag",
    [
        [0.62, 0.36, 0.075],
        [0.05, 0.02, 0.01],
        [0.88, 0.66, 0.24],
        [0.42, 0.20, 0.04],
        [0.06, 0.03, 0.02],
    ],
    &[
        on(Legs(0.0), Dark, 0.85),
        on(All(Jaw), Warm, 0.7),
        on(Along(Jaw, 0.75, 1.1), Dark, 0.8),
        on(All(Hind), Dark, 0.7),
        on(Metal(Cases), Ground, 0.80),
        on(Metal(Chest), Ground, 0.80),
        on(Metal(Head), Ground, 0.80),
        on(Metal(Jaw), Ground, 0.65),
    ],
);

/// A blue one.
pub const BLUE_STAG: Coat = coat(
    "steel blue stag",
    [
        [0.020, 0.060, 0.16],
        [0.010, 0.012, 0.022],
        [0.10, 0.34, 0.52],
        [0.045, 0.16, 0.34],
        [0.014, 0.014, 0.020],
    ],
    &[
        on(All(Cases), Warm, 1.0),
        on(Legs(0.0), Dark, 0.8),
        on(All(Hind), Dark, 0.7),
        on(Metal(Cases), Ground, 0.85),
        on(Metal(Chest), Ground, 0.85),
        on(Metal(Head), Ground, 0.80),
        on(Metal(Jaw), Ground, 0.70),
    ],
);

/// A rhinoceros beetle: dark red wood, polished.
pub const MAHOGANY: Coat = coat(
    "mahogany",
    [
        [0.036, 0.012, 0.008],
        [0.012, 0.007, 0.006],
        [0.36, 0.17, 0.06],
        [0.090, 0.024, 0.010],
        [0.24, 0.11, 0.035],
    ],
    &[
        on(All(Cases), Warm, 1.0),
        on(Below(Cases, 0.86), Ground, 0.6),
        on(All(Horn), Dark, 0.6),
        on(Below(Chest, 0.60), Leather, 0.5),
    ],
);

/// A Hercules beetle: olive cases with dark spots, all else black.
pub const HERCULES: Coat = coat(
    "hercules",
    [
        [0.012, 0.010, 0.009],
        [0.020, 0.018, 0.012],
        [0.42, 0.40, 0.19],
        [0.30, 0.29, 0.12],
        [0.46, 0.25, 0.06],
    ],
    &[
        on(All(Cases), Warm, 1.0),
        on(Mottle(Cases, 0.050, 0.22), Ground, 0.95),
        on(Along(Cases, 0.94, 1.1), Ground, 0.9),
        on(Line(Cases, 0.0, 0.03), Ground, 0.8),
        on(Below(Chest, 0.60), Leather, 0.7),
    ],
);

/// A scarab of green gold.
pub const EMERALD: Coat = coat(
    "emerald scarab",
    [
        [0.045, 0.30, 0.070],
        [0.010, 0.050, 0.020],
        [0.52, 0.62, 0.16],
        [0.34, 0.40, 0.060],
        [0.020, 0.10, 0.045],
    ],
    &[
        on(Below(Cases, 0.55), Warm, 0.45),
        on(Below(Chest, 0.55), Warm, 0.40),
        on(Legs(0.0), Leather, 0.6),
        on(All(Hind), Dark, 0.7),
        on(Metal(Cases), Ground, 0.88),
        on(Metal(Chest), Ground, 0.88),
        on(Metal(Head), Ground, 0.85),
        on(Metal(Horn), Ground, 0.85),
    ],
);

/// A blue one, as the old craftsmen of the Nile had them.
pub const LAPIS: Coat = coat(
    "lapis scarab",
    [
        [0.020, 0.075, 0.34],
        [0.008, 0.018, 0.070],
        [0.72, 0.46, 0.11],
        [0.030, 0.25, 0.42],
        [0.62, 0.38, 0.085],
    ],
    &[
        on(Mottle(Cases, 0.20, 0.45), Warm, 0.5),
        on(Line(Cases, 0.0, 0.04), Light, 0.9),
        on(Along(Cases, 0.955, 1.1), Light, 0.9),
        on(Below(Cases, 0.93), Light, 0.9),
        on(Along(Chest, -0.1, 0.10), Light, 0.9),
        on(Legs(0.0), Leather, 0.8),
        on(All(Horn), Light, 0.9),
        on(All(Hind), Dark, 0.7),
        on(Metal(Cases), Ground, 0.80),
        on(Metal(Chest), Ground, 0.80),
        on(Metal(Head), Ground, 0.80),
        on(Metal(Horn), Ground, 0.80),
    ],
);

/// The dung beetle's plain black.
pub const JET: Coat = coat(
    "jet",
    [
        [0.012, 0.012, 0.014],
        [0.008, 0.008, 0.010],
        [0.12, 0.10, 0.09],
        [0.030, 0.026, 0.030],
        [0.05, 0.035, 0.025],
    ],
    &[on(Legs(0.75), Leather, 0.5)],
);

/// A bumblebee with two yellow bands and a white tail.
pub const WHITE_TAIL: Coat = coat(
    "white-tailed bumblebee",
    [
        [0.016, 0.014, 0.013],
        [0.010, 0.010, 0.010],
        [0.80, 0.76, 0.66],
        [0.80, 0.46, 0.035],
        [0.06, 0.04, 0.03],
    ],
    &[
        on(Along(Chest, 0.62, 1.1), Warm, 1.0),
        on(Along(Hind, 0.62, 0.86), Warm, 1.0),
        on(Along(Hind, -0.1, 0.26), Light, 1.0),
        on(Below(Chest, 0.72), Dark, 0.6),
        on(Legs(0.75), Leather, 0.7),
    ],
);

/// One the colour of a fox.
pub const CARDER: Coat = coat(
    "carder bee",
    [
        [0.40, 0.165, 0.035],
        [0.030, 0.022, 0.018],
        [0.62, 0.46, 0.24],
        [0.62, 0.26, 0.045],
        [0.06, 0.04, 0.03],
    ],
    &[
        on(Along(Chest, 0.25, 1.1), Warm, 0.9),
        on(Bands(Hind, 0.05, 0.85, 4.0, 0.40), Dark, 0.7),
        on(All(Head), Light, 0.7),
        on(Below(Chest, 0.60), Light, 0.7),
        on(Legs(0.0), Dark, 0.9),
        on(All(Feeler), Dark, 1.0),
    ],
);

/// A honeybee.
pub const HONEY: Coat = coat(
    "honey",
    [
        [0.085, 0.045, 0.018],
        [0.018, 0.012, 0.009],
        [0.66, 0.47, 0.20],
        [0.58, 0.27, 0.045],
        [0.05, 0.03, 0.02],
    ],
    &[
        on(All(Hind), Dark, 1.0),
        on(Bands(Hind, 0.16, 0.92, 5.0, 0.52), Warm, 1.0),
        on(All(Chest), Light, 0.75),
        on(Spots(Chest, &[[0.55, 0.0, 0.18]]), Dark, 0.5),
        on(All(Head), Light, 0.40),
        on(Legs(0.0), Dark, 0.7),
        on(All(Feeler), Dark, 0.9),
    ],
);

/// A dark one.
pub const HEATHER_BEE: Coat = coat(
    "dark bee",
    [
        [0.030, 0.022, 0.018],
        [0.012, 0.010, 0.009],
        [0.42, 0.34, 0.22],
        [0.24, 0.17, 0.09],
        [0.03, 0.02, 0.02],
    ],
    &[
        on(All(Hind), Dark, 1.0),
        on(Bands(Hind, 0.16, 0.92, 5.0, 0.26), Light, 0.8),
        on(All(Chest), Warm, 0.7),
        on(Legs(0.0), Dark, 0.7),
    ],
);

/// A wasp.
pub const YELLOW_JACKET: Coat = coat(
    "yellow jacket",
    [
        [0.014, 0.013, 0.012],
        [0.010, 0.010, 0.010],
        [0.88, 0.80, 0.42],
        [0.88, 0.56, 0.018],
        [0.62, 0.34, 0.03],
    ],
    &[
        on(Bands(Hind, 0.02, 0.86, 6.0, 0.55), Warm, 1.0),
        on(
            Spots(
                Hind,
                &[
                    [0.36, 0.34, 0.034],
                    [0.50, 0.34, 0.034],
                    [0.64, 0.34, 0.032],
                ],
            ),
            Ground,
            1.0,
        ),
        on(
            Spots(
                Chest,
                &[[0.86, 0.40, 0.12], [0.24, 0.30, 0.09], [0.10, 0.28, 0.08]],
            ),
            Warm,
            1.0,
        ),
        on(Along(Head, 0.45, 1.1), Warm, 0.95),
        on(Along(Head, -0.1, 0.18), Warm, 0.6),
        on(Spots(Head, &[[0.72, 0.0, 0.07]]), Ground, 1.0),
        on(Legs(0.36), Warm, 1.0),
        on(Along(Jaw, -0.1, 0.6), Warm, 0.9),
    ],
);

/// A hornet: red brown and gold.
pub const HORNET: Coat = coat(
    "hornet",
    [
        [0.15, 0.040, 0.014],
        [0.040, 0.014, 0.008],
        [0.84, 0.66, 0.26],
        [0.80, 0.42, 0.030],
        [0.20, 0.07, 0.02],
    ],
    &[
        on(Along(Hind, -0.1, 0.74), Warm, 1.0),
        on(Bands(Hind, 0.06, 0.76, 5.0, 0.24), Dark, 0.9),
        on(All(Head), Warm, 0.85),
        on(Mottle(Chest, 0.10, 0.35), Dark, 0.7),
        on(Legs(0.55), Warm, 0.4),
    ],
);

/// A wasp of blue steel.
pub const STEEL_WASP: Coat = coat(
    "steel blue wasp",
    [
        [0.020, 0.055, 0.15],
        [0.008, 0.012, 0.030],
        [0.10, 0.42, 0.50],
        [0.050, 0.17, 0.32],
        [0.40, 0.12, 0.02],
    ],
    &[
        on(Bands(Hind, 0.02, 0.86, 6.0, 0.45), Warm, 0.7),
        on(Legs(0.0), Dark, 0.7),
        on(All(Feeler), Leather, 0.9),
        on(Metal(Hind), Ground, 0.82),
        on(Metal(Chest), Ground, 0.82),
        on(Metal(Head), Ground, 0.80),
    ],
);

/// A wood ant: red before and black behind.
pub const WOOD_ANT: Coat = coat(
    "wood ant",
    [
        [0.22, 0.052, 0.018],
        [0.016, 0.012, 0.011],
        [0.50, 0.24, 0.09],
        [0.30, 0.080, 0.024],
        [0.05, 0.02, 0.012],
    ],
    &[
        on(Along(Hind, -0.1, 0.62), Dark, 1.0),
        on(Along(Head, -0.1, 0.42), Leather, 0.75),
        on(Legs(0.28), Leather, 0.6),
        on(Along(Jaw, 0.62, 1.1), Dark, 0.8),
    ],
);

/// A black garden ant.
pub const GARDEN_ANT: Coat = coat(
    "garden ant",
    [
        [0.020, 0.015, 0.013],
        [0.010, 0.009, 0.009],
        [0.24, 0.15, 0.08],
        [0.050, 0.028, 0.018],
        [0.10, 0.05, 0.025],
    ],
    &[
        on(Legs(0.75), Leather, 0.8),
        on(All(Feeler), Leather, 0.5),
        on(Bands(Hind, 0.0, 0.62, 5.0, 0.16), Warm, 0.8),
    ],
);

/// A honeypot ant: gold, and clear as amber behind.
pub const AMBER_ANT: Coat = coat(
    "amber ant",
    [
        [0.56, 0.26, 0.050],
        [0.16, 0.050, 0.012],
        [0.88, 0.62, 0.20],
        [0.76, 0.34, 0.035],
        [0.26, 0.10, 0.02],
    ],
    &[
        on(Along(Hind, -0.1, 0.62), Warm, 1.0),
        on(Bands(Hind, 0.02, 0.62, 4.0, 0.14), Dark, 0.8),
        on(Along(Jaw, 0.62, 1.1), Dark, 0.9),
        on(Legs(0.75), Leather, 0.6),
    ],
);

/// A green mantis.
pub const LEAF_GREEN: Coat = coat(
    "leaf green",
    [
        [0.150, 0.36, 0.045],
        [0.045, 0.14, 0.020],
        [0.56, 0.66, 0.20],
        [0.26, 0.48, 0.060],
        [0.42, 0.28, 0.09],
    ],
    &[
        on(Below(Hind, 0.55), Light, 0.6),
        on(Below(Chest, 0.60), Light, 0.6),
        on(All(Upper(0)), Warm, 0.8),
        on(All(Lower(0)), Warm, 0.6),
        on(Veins(0.012), Dark, 0.55),
        on(Legs(0.75), Leather, 0.5),
        on(All(Feeler), Leather, 0.7),
        on(Along(Arm, 0.27, 0.48), Light, 0.4),
        on(Spots(Arm, &[[0.10, 0.6, 0.030]]), Dark, 1.0),
    ],
);

/// A brown one, like a dead leaf.
pub const DRY_LEAF: Coat = coat(
    "dry leaf",
    [
        [0.27, 0.150, 0.065],
        [0.090, 0.045, 0.020],
        [0.54, 0.38, 0.20],
        [0.34, 0.18, 0.070],
        [0.12, 0.06, 0.03],
    ],
    &[
        on(Mottle(Hind, 0.12, 0.4), Dark, 0.4),
        on(Mottle(Chest, 0.10, 0.35), Dark, 0.4),
        on(All(Upper(0)), Warm, 0.7),
        on(Mottle(Upper(0), 0.10, 0.35), Dark, 0.45),
        on(Veins(0.012), Dark, 0.6),
        on(Knees(0.10), Dark, 0.6),
        on(Bands(Arm, 0.26, 0.74, 5.0, 0.35), Dark, 0.5),
    ],
);

/// An orchid mantis: white and rose.
pub const ORCHID: Coat = coat(
    "orchid",
    [
        [0.84, 0.70, 0.72],
        [0.55, 0.20, 0.30],
        [0.92, 0.86, 0.84],
        [0.80, 0.42, 0.52],
        [0.30, 0.42, 0.16],
    ],
    &[
        on(Mottle(Hind, 0.22, 0.5), Warm, 0.55),
        on(Mottle(Chest, 0.18, 0.5), Warm, 0.50),
        on(All(Upper(0)), Light, 0.8),
        on(Along(Upper(0), 0.0, 0.25), Warm, 0.6),
        on(Veins(0.012), Warm, 0.55),
        on(Knees(0.20), Warm, 0.8),
        on(Along(Chest, 0.40, 0.55), Leather, 0.6),
    ],
);

/// A grasshopper of the meadow.
pub const MEADOW: Coat = coat(
    "meadow",
    [
        [0.180, 0.33, 0.045],
        [0.030, 0.040, 0.015],
        [0.62, 0.60, 0.22],
        [0.42, 0.26, 0.10],
        [0.52, 0.10, 0.03],
    ],
    &[
        on(Below(Hind, 0.50), Light, 0.7),
        on(Bands(Hind, 0.0, 0.9, 8.0, 0.18), Dark, 0.45),
        on(Line(Chest, 0.32, 0.030), Dark, 0.8),
        on(Line(Chest, 0.24, 0.030), Light, 0.8),
        on(All(Upper(0)), Warm, 0.75),
        on(Mottle(Upper(0), 0.08, 0.30), Dark, 0.5),
        on(Veins(0.010), Dark, 0.4),
        on(Bands(Leg(2), 0.25, 0.48, 8.0, 0.28), Dark, 0.55),
        on(Along(Leg(2), 0.50, 0.75), Leather, 0.9),
        on(Knees(0.06), Dark, 0.7),
        on(All(Feeler), Warm, 0.7),
    ],
);

/// A locust: sand with dark flecks.
pub const LOCUST: Coat = coat(
    "locust",
    [
        [0.44, 0.30, 0.120],
        [0.050, 0.030, 0.016],
        [0.70, 0.54, 0.28],
        [0.54, 0.37, 0.16],
        [0.40, 0.18, 0.14],
    ],
    &[
        on(Mottle(Chest, 0.09, 0.32), Dark, 0.6),
        on(Bands(Hind, 0.0, 0.9, 8.0, 0.20), Dark, 0.5),
        on(All(Upper(0)), Light, 0.7),
        on(Mottle(Upper(0), 0.07, 0.36), Dark, 0.8),
        on(Bands(Leg(2), 0.25, 0.48, 3.0, 0.30), Dark, 0.7),
        on(Along(Leg(2), 0.50, 0.75), Leather, 0.9),
        on(Below(Head, 0.55), Light, 0.6),
    ],
);

/// One in warning colours, which nobody eats twice.
pub const RAINBOW: Coat = coat(
    "rainbow",
    [
        [0.020, 0.16, 0.34],
        [0.012, 0.018, 0.030],
        [0.86, 0.72, 0.10],
        [0.74, 0.070, 0.030],
        [0.10, 0.42, 0.16],
    ],
    &[
        on(Bands(Hind, 0.0, 0.95, 8.0, 0.45), Light, 0.95),
        on(Bands(Hind, 0.06, 1.01, 8.0, 0.16), Warm, 0.95),
        on(
            Spots(
                Chest,
                &[[0.30, 0.20, 0.09], [0.62, 0.30, 0.08], [0.75, 0.55, 0.07]],
            ),
            Warm,
            1.0,
        ),
        on(Line(Chest, 0.42, 0.04), Light, 0.95),
        on(Along(Head, 0.25, 0.42), Light, 0.95),
        on(Along(Head, 0.60, 0.74), Warm, 0.9),
        on(All(Upper(0)), Leather, 0.85),
        on(Veins(0.012), Light, 0.6),
        on(Bands(Leg(2), 0.25, 0.5, 4.0, 0.40), Light, 0.9),
        on(Along(Leg(2), 0.50, 0.75), Warm, 0.85),
    ],
);

/// A monarch.
pub const MONARCH: Coat = coat(
    "monarch",
    [
        [0.014, 0.012, 0.012],
        [0.012, 0.010, 0.010],
        [0.86, 0.84, 0.80],
        [0.80, 0.200, 0.012],
        [0.82, 0.42, 0.10],
    ],
    &[
        on(All(Upper(0)), Warm, 1.0),
        on(All(Upper(1)), Warm, 1.0),
        on(All(Lower(0)), Leather, 1.0),
        on(All(Lower(1)), Leather, 1.0),
        on(Veins(0.013), Ground, 1.0),
        on(Margin(0.87), Ground, 1.0),
        on(Dots(2.0), Light, 1.0),
        on(
            Spots(
                Chest,
                &[[0.70, 0.42, 0.05], [0.45, 0.50, 0.05], [0.88, 0.25, 0.05]],
            ),
            Light,
            1.0,
        ),
        on(Spots(Head, &[[0.70, 0.10, 0.10]]), Light, 1.0),
    ],
);

/// A morpho: blue that shines.
pub const MORPHO: Coat = coat(
    "blue morpho",
    [
        [0.016, 0.013, 0.014],
        [0.055, 0.032, 0.022],
        [0.74, 0.72, 0.66],
        [0.010, 0.17, 0.80],
        [0.150, 0.080, 0.042],
    ],
    &[
        on(All(Upper(0)), Warm, 1.0),
        on(All(Upper(1)), Warm, 1.0),
        on(Veins(0.006), Ground, 0.5),
        on(Margin(0.88), Ground, 1.0),
        on(Dots(1.0), Light, 0.9),
        on(All(Lower(0)), Leather, 1.0),
        on(All(Lower(1)), Leather, 1.0),
        on(Eyed(2, [0.45, 0.62, 0.090, 1.0]), Dark, 1.0),
        on(Eyed(2, [0.45, 0.62, 0.090, -0.72]), Light, 0.9),
        on(Eyed(2, [0.45, 0.62, 0.026, 1.0]), Light, 0.9),
        on(Eyed(2, [0.66, 0.66, 0.062, 1.0]), Dark, 1.0),
        on(Eyed(2, [0.66, 0.66, 0.062, -0.70]), Light, 0.9),
        on(Eyed(3, [0.35, 0.60, 0.100, 1.0]), Dark, 1.0),
        on(Eyed(3, [0.35, 0.60, 0.100, -0.72]), Light, 0.9),
        on(Eyed(3, [0.35, 0.60, 0.028, 1.0]), Light, 0.9),
        on(Eyed(3, [0.70, 0.62, 0.085, 1.0]), Dark, 1.0),
        on(Eyed(3, [0.70, 0.62, 0.085, -0.72]), Light, 0.9),
        on(Metal(Upper(0)), Warm, 0.55),
        on(Metal(Upper(1)), Warm, 0.55),
    ],
);

/// A peacock butterfly: an eye on each wing.
pub const PEACOCK_EYES: Coat = coat(
    "peacock eyes",
    [
        [0.050, 0.026, 0.016],
        [0.012, 0.010, 0.012],
        [0.86, 0.70, 0.34],
        [0.42, 0.055, 0.022],
        [0.10, 0.22, 0.62],
    ],
    &[
        on(All(Upper(0)), Warm, 1.0),
        on(All(Upper(1)), Warm, 1.0),
        on(Margin(0.92), Ground, 0.95),
        on(Eyed(0, [0.18, 0.74, 0.150, 1.0]), Light, 1.0),
        on(Eyed(0, [0.20, 0.74, 0.115, 1.0]), Warm, 0.9),
        on(Eyed(0, [0.16, 0.76, 0.080, 1.0]), Leather, 0.95),
        on(Eyed(0, [0.20, 0.72, 0.050, 1.0]), Dark, 1.0),
        on(
            Spots(Upper(0), &[[0.06, 0.42, 0.05], [0.08, 0.56, 0.04]]),
            Dark,
            1.0,
        ),
        on(Eyed(1, [0.32, 0.72, 0.170, 1.0]), Light, 0.9),
        on(Eyed(1, [0.32, 0.72, 0.130, 1.0]), Dark, 1.0),
        on(Eyed(1, [0.32, 0.72, 0.075, 1.0]), Leather, 1.0),
        on(All(Lower(0)), Dark, 0.75),
        on(All(Lower(1)), Dark, 0.75),
        on(Mottle(Lower(0), 0.10, 0.4), Ground, 0.6),
        on(Mottle(Lower(1), 0.10, 0.4), Ground, 0.6),
    ],
);

/// A brimstone: plain yellow with one orange dot.
pub const BRIMSTONE: Coat = coat(
    "brimstone",
    [
        [0.20, 0.17, 0.11],
        [0.30, 0.33, 0.06],
        [0.88, 0.86, 0.58],
        [0.84, 0.74, 0.060],
        [0.80, 0.24, 0.02],
    ],
    &[
        on(All(Upper(0)), Warm, 1.0),
        on(All(Upper(1)), Warm, 1.0),
        on(All(Lower(0)), Light, 0.8),
        on(All(Lower(1)), Light, 0.8),
        on(Veins(0.008), Dark, 0.35),
        on(Eyed(0, [0.40, 0.56, 0.026, 1.0]), Leather, 1.0),
        on(Eyed(1, [0.45, 0.52, 0.028, 1.0]), Leather, 1.0),
    ],
);

/// A moon moth: pale green with an eye on each wing.
pub const MOON: Coat = coat(
    "moon moth",
    [
        [0.82, 0.82, 0.72],
        [0.10, 0.045, 0.060],
        [0.92, 0.92, 0.84],
        [0.50, 0.72, 0.46],
        [0.62, 0.36, 0.10],
    ],
    &[
        on(All(Upper(0)), Warm, 1.0),
        on(All(Upper(1)), Warm, 1.0),
        on(All(Lower(0)), Warm, 0.85),
        on(All(Lower(1)), Warm, 0.85),
        on(Line(Upper(0), 0.0, 0.055), Dark, 0.9),
        on(Margin(0.965), Light, 0.7),
        on(Eyed(0, [0.42, 0.60, 0.060, 1.0]), Dark, 1.0),
        on(Eyed(0, [0.42, 0.60, 0.046, 1.0]), Light, 1.0),
        on(Eyed(0, [0.42, 0.60, 0.022, 1.0]), Leather, 1.0),
        on(Eyed(1, [0.45, 0.58, 0.075, 1.0]), Dark, 1.0),
        on(Eyed(1, [0.45, 0.58, 0.058, 1.0]), Light, 1.0),
        on(Eyed(1, [0.45, 0.58, 0.028, 1.0]), Leather, 1.0),
        on(All(Feeler), Leather, 0.9),
        on(Legs(0.0), Leather, 0.6),
    ],
);

/// An emperor moth: grey and brown rings.
pub const EMPEROR: Coat = coat(
    "emperor moth",
    [
        [0.30, 0.22, 0.17],
        [0.040, 0.026, 0.024],
        [0.76, 0.68, 0.56],
        [0.46, 0.22, 0.10],
        [0.70, 0.36, 0.05],
    ],
    &[
        on(Along(Upper(0), 0.0, 0.40), Dark, 0.35),
        on(Along(Upper(1), 0.0, 0.40), Warm, 0.60),
        on(Along(Lower(1), 0.0, 0.40), Warm, 0.50),
        on(Along(Upper(0), 0.40, 0.72), Light, 0.45),
        on(Mottle(Upper(0), 0.12, 0.42), Warm, 0.45),
        on(Margin(0.90), Light, 0.75),
        on(Eyed(0, [0.42, 0.58, 0.105, 1.0]), Light, 0.95),
        on(Eyed(0, [0.42, 0.58, 0.085, 1.0]), Leather, 1.0),
        on(Eyed(0, [0.42, 0.58, 0.056, 1.0]), Dark, 1.0),
        on(Eyed(1, [0.45, 0.56, 0.120, 1.0]), Light, 0.95),
        on(Eyed(1, [0.45, 0.56, 0.095, 1.0]), Leather, 1.0),
        on(Eyed(1, [0.45, 0.56, 0.064, 1.0]), Dark, 1.0),
        on(Bands(Hind, 0.05, 0.9, 5.0, 0.4), Light, 0.5),
        on(Along(Chest, 0.70, 1.1), Light, 0.8),
        on(All(Feeler), Dark, 0.6),
    ],
);

/// A tiger moth: brown maps on cream, and hind wings of red.
pub const TIGER_MOTH: Coat = coat(
    "tiger moth",
    [
        [0.150, 0.055, 0.025],
        [0.012, 0.012, 0.020],
        [0.86, 0.76, 0.58],
        [0.72, 0.095, 0.020],
        [0.10, 0.05, 0.03],
    ],
    &[
        on(All(Upper(0)), Light, 1.0),
        on(Mottle(Upper(0), 0.16, 0.62), Ground, 1.0),
        on(All(Upper(1)), Warm, 1.0),
        on(Eyed(1, [0.30, 0.62, 0.080, 1.0]), Dark, 1.0),
        on(Eyed(1, [0.62, 0.70, 0.075, 1.0]), Dark, 1.0),
        on(Eyed(1, [0.55, 0.36, 0.060, 1.0]), Dark, 1.0),
        on(Eyed(1, [0.88, 0.62, 0.060, 1.0]), Dark, 1.0),
        on(All(Lower(0)), Light, 0.6),
        on(All(Lower(1)), Warm, 0.7),
        on(All(Hind), Warm, 1.0),
        on(
            Spots(
                Hind,
                &[
                    [0.25, 0.0, 0.05],
                    [0.42, 0.0, 0.05],
                    [0.60, 0.0, 0.05],
                    [0.78, 0.0, 0.05],
                ],
            ),
            Dark,
            1.0,
        ),
        on(Along(Chest, 0.84, 1.1), Warm, 0.8),
        on(All(Feeler), Light, 0.7),
    ],
);

/// A blue emperor dragonfly.
pub const BLUE_EMPEROR: Coat = coat(
    "blue emperor",
    [
        [0.055, 0.28, 0.080],
        [0.010, 0.012, 0.016],
        [0.62, 0.72, 0.22],
        [0.020, 0.22, 0.62],
        [0.03, 0.02, 0.015],
    ],
    &[
        on(All(Hind), Warm, 1.0),
        on(Line(Hind, 0.0, 0.16), Dark, 0.95),
        on(Bands(Hind, 0.0, 0.92, 9.0, 0.12), Dark, 0.9),
        on(Line(Chest, 0.36, 0.030), Dark, 0.7),
        on(Line(Chest, 0.58, 0.030), Dark, 0.7),
        on(Along(Head, 0.55, 1.1), Light, 0.7),
        on(Legs(0.0), Leather, 0.95),
    ],
);

/// A red darter.
pub const RED_DARTER: Coat = coat(
    "red darter",
    [
        [0.32, 0.085, 0.030],
        [0.030, 0.012, 0.010],
        [0.70, 0.40, 0.10],
        [0.70, 0.040, 0.016],
        [0.03, 0.02, 0.015],
    ],
    &[
        on(All(Hind), Warm, 1.0),
        on(Bands(Hind, 0.0, 0.92, 9.0, 0.08), Dark, 0.6),
        on(
            Spots(Hind, &[[0.06, 0.2, 0.020], [0.14, 0.2, 0.020]]),
            Dark,
            0.9,
        ),
        on(Line(Chest, 0.48, 0.040), Light, 0.7),
        on(Along(Head, 0.35, 1.1), Warm, 0.8),
        on(Legs(0.0), Leather, 0.95),
    ],
);

/// An emerald one, all of metal.
pub const EMERALD_DAMSEL: Coat = coat(
    "emerald damsel",
    [
        [0.030, 0.36, 0.140],
        [0.008, 0.040, 0.030],
        [0.45, 0.72, 0.62],
        [0.020, 0.42, 0.34],
        [0.02, 0.05, 0.04],
    ],
    &[
        on(All(Hind), Warm, 0.7),
        on(Along(Hind, 0.03, 0.14), Light, 0.9),
        on(Bands(Hind, 0.0, 0.92, 9.0, 0.10), Dark, 0.8),
        on(Below(Chest, 0.62), Light, 0.7),
        on(Legs(0.0), Leather, 0.9),
        on(Metal(Hind), Ground, 0.75),
        on(Metal(Chest), Ground, 0.80),
        on(Metal(Head), Ground, 0.80),
    ],
);

/// A bold jumping spider: black with white marks, and jaws that shine green.
pub const BOLD: Coat = coat(
    "bold jumper",
    [
        [0.030, 0.027, 0.026],
        [0.010, 0.010, 0.011],
        [0.70, 0.66, 0.60],
        [0.16, 0.10, 0.06],
        [0.02, 0.30, 0.24],
    ],
    &[
        on(
            Spots(
                Hind,
                &[[0.40, 0.0, 0.10], [0.24, 0.26, 0.05], [0.58, 0.26, 0.045]],
            ),
            Light,
            0.95,
        ),
        on(Bands(Hind, 0.84, 0.96, 1.0, 0.5), Light, 0.8),
        on(Knees(0.18), Light, 0.6),
        on(Legs(0.75), Warm, 0.7),
        on(All(Arm), Light, 0.45),
        on(All(Jaw), Leather, 1.0),
        on(Metal(Jaw), Leather, 0.7),
        on(Below(Chest, 0.62), Dark, 0.8),
    ],
);

/// A zebra jumper.
pub const ZEBRA_JUMPER: Coat = coat(
    "zebra jumper",
    [
        [0.050, 0.036, 0.028],
        [0.016, 0.013, 0.012],
        [0.80, 0.76, 0.68],
        [0.30, 0.20, 0.12],
        [0.05, 0.035, 0.03],
    ],
    &[
        on(Bands(Hind, 0.02, 0.98, 4.0, 0.42), Light, 0.95),
        on(Along(Chest, 0.86, 1.1), Light, 0.7),
        on(Line(Chest, 0.46, 0.060), Light, 0.8),
        on(Bands(Leg(0), 0.02, 0.98, 6.0, 0.40), Light, 0.7),
        on(Bands(Leg(1), 0.02, 0.98, 6.0, 0.40), Light, 0.7),
        on(Bands(Leg(2), 0.02, 0.98, 6.0, 0.40), Light, 0.7),
        on(Bands(Leg(3), 0.02, 0.98, 6.0, 0.40), Light, 0.7),
        on(All(Arm), Light, 0.7),
        on(All(Jaw), Leather, 0.9),
    ],
);

/// A peacock spider: a fan of colours on its back.
pub const PEACOCK_SPIDER: Coat = coat(
    "peacock spider",
    [
        [0.110, 0.075, 0.050],
        [0.020, 0.045, 0.34],
        [0.80, 0.70, 0.54],
        [0.72, 0.090, 0.020],
        [0.05, 0.42, 0.36],
    ],
    &[
        on(Along(Hind, 0.02, 0.98), Leather, 1.0),
        on(Line(Hind, 0.0, 0.09), Warm, 1.0),
        on(Line(Hind, 0.30, 0.07), Warm, 1.0),
        on(Line(Hind, 0.155, 0.045), Dark, 1.0),
        on(Line(Hind, 0.44, 0.045), Dark, 1.0),
        on(Below(Hind, 0.56), Light, 0.9),
        on(Line(Chest, 0.0, 0.05), Light, 0.8),
        on(Line(Chest, 0.30, 0.05), Warm, 0.8),
        on(Along(Chest, 0.90, 1.1), Warm, 0.8),
        on(Knees(0.20), Light, 0.7),
        on(All(Arm), Light, 0.9),
        on(All(Jaw), Light, 0.6),
    ],
);

/// A tarantula with orange knees.
pub const RED_KNEE: Coat = coat(
    "red knee",
    [
        [0.034, 0.024, 0.020],
        [0.014, 0.011, 0.011],
        [0.56, 0.40, 0.24],
        [0.72, 0.200, 0.040],
        [0.30, 0.16, 0.09],
    ],
    &[
        on(Knees(0.24), Warm, 1.0),
        on(Legs(0.75), Dark, 0.4),
        on(Below(Chest, 0.40), Light, 0.55),
        on(Along(Chest, 0.02, 0.10), Light, 0.5),
        on(Mottle(Hind, 0.10, 0.25), Leather, 0.35),
    ],
);

/// A cobalt blue one.
pub const COBALT: Coat = coat(
    "cobalt tarantula",
    [
        [0.036, 0.036, 0.045],
        [0.014, 0.014, 0.020],
        [0.40, 0.36, 0.32],
        [0.022, 0.085, 0.46],
        [0.18, 0.15, 0.13],
    ],
    &[
        on(Legs(0.24), Warm, 1.0),
        on(Along(Chest, 0.0, 1.1), Leather, 0.5),
        on(Mottle(Hind, 0.16, 0.35), Dark, 0.7),
    ],
);

/// A pink toe: dark with rosy feet.
pub const PINK_TOE: Coat = coat(
    "pink toe",
    [
        [0.040, 0.034, 0.040],
        [0.016, 0.014, 0.018],
        [0.42, 0.40, 0.38],
        [0.78, 0.30, 0.30],
        [0.060, 0.13, 0.17],
    ],
    &[
        on(Legs(0.78), Warm, 1.0),
        on(All(Chest), Leather, 0.7),
        on(Bands(Hind, 0.1, 0.8, 4.0, 0.3), Light, 0.25),
    ],
);

/// A garden spider with a white cross.
pub const CROSS: Coat = coat(
    "cross spider",
    [
        [0.36, 0.165, 0.060],
        [0.070, 0.032, 0.018],
        [0.86, 0.80, 0.66],
        [0.50, 0.24, 0.080],
        [0.16, 0.08, 0.04],
    ],
    &[
        on(Below(Hind, 0.50), Dark, 0.75),
        on(Mottle(Hind, 0.16, 0.40), Dark, 0.45),
        on(Line(Hind, 0.30, 0.030), Dark, 0.55),
        on(
            Spots(
                Hind,
                &[
                    [0.84, 0.0, 0.030],
                    [0.77, 0.0, 0.034],
                    [0.70, 0.0, 0.038],
                    [0.62, 0.0, 0.034],
                    [0.54, 0.0, 0.028],
                    [0.46, 0.0, 0.022],
                    [0.70, 0.09, 0.032],
                    [0.70, 0.165, 0.028],
                    [0.36, 0.10, 0.018],
                    [0.26, 0.10, 0.016],
                ],
            ),
            Light,
            1.0,
        ),
        on(Line(Chest, 0.0, 0.08), Dark, 0.6),
        on(Bands(Leg(0), 0.02, 0.98, 7.0, 0.42), Dark, 0.8),
        on(Bands(Leg(1), 0.02, 0.98, 7.0, 0.42), Dark, 0.8),
        on(Bands(Leg(2), 0.02, 0.98, 7.0, 0.42), Dark, 0.8),
        on(Bands(Leg(3), 0.02, 0.98, 7.0, 0.42), Dark, 0.8),
        on(Bands(Arm, 0.02, 0.98, 6.0, 0.42), Dark, 0.7),
        on(All(Jaw), Leather, 0.9),
    ],
);

/// A wasp spider: yellow, black and silver bands.
pub const WASP_SPIDER: Coat = coat(
    "wasp spider",
    [
        [0.66, 0.60, 0.48],
        [0.014, 0.012, 0.012],
        [0.88, 0.86, 0.78],
        [0.84, 0.56, 0.030],
        [0.30, 0.20, 0.11],
    ],
    &[
        on(All(Hind), Warm, 1.0),
        on(Bands(Hind, 0.02, 0.98, 7.0, 0.72), Light, 0.95),
        on(Bands(Hind, 0.02, 0.98, 7.0, 0.36), Dark, 1.0),
        on(Below(Hind, 0.62), Dark, 0.8),
        on(Bands(Leg(0), 0.02, 0.98, 8.0, 0.40), Dark, 0.9),
        on(Bands(Leg(1), 0.02, 0.98, 8.0, 0.40), Dark, 0.9),
        on(Bands(Leg(2), 0.02, 0.98, 8.0, 0.40), Dark, 0.9),
        on(Bands(Leg(3), 0.02, 0.98, 8.0, 0.40), Dark, 0.9),
        on(All(Jaw), Leather, 0.9),
    ],
);

/// A green one from under the leaves.
pub const CUCUMBER: Coat = coat(
    "cucumber spider",
    [
        [0.22, 0.46, 0.060],
        [0.050, 0.16, 0.030],
        [0.74, 0.80, 0.30],
        [0.50, 0.66, 0.10],
        [0.52, 0.10, 0.03],
    ],
    &[
        on(All(Hind), Warm, 1.0),
        on(Bands(Hind, 0.05, 0.85, 4.0, 0.18), Light, 0.9),
        on(Along(Hind, -0.1, 0.05), Leather, 0.95),
        on(
            Spots(
                Hind,
                &[
                    [0.30, 0.16, 0.014],
                    [0.46, 0.18, 0.014],
                    [0.62, 0.18, 0.014],
                ],
            ),
            Dark,
            1.0,
        ),
        on(Below(Hind, 0.6), Dark, 0.4),
    ],
);

/// A black widow: polished, with a red hourglass beneath and a red mark above.
pub const HOURGLASS: Coat = coat(
    "black widow",
    [
        [0.010, 0.009, 0.010],
        [0.008, 0.008, 0.009],
        [0.60, 0.52, 0.42],
        [0.76, 0.030, 0.014],
        [0.05, 0.03, 0.025],
    ],
    &[
        on(
            Spots(
                Hind,
                &[
                    [0.26, 1.0, 0.115],
                    [0.35, 1.0, 0.075],
                    [0.44, 1.0, 0.045],
                    [0.53, 1.0, 0.075],
                    [0.62, 1.0, 0.115],
                ],
            ),
            Warm,
            1.0,
        ),
        on(
            Spots(
                Hind,
                &[
                    [0.13, 0.0, 0.046],
                    [0.25, 0.0, 0.042],
                    [0.37, 0.0, 0.036],
                    [0.48, 0.0, 0.030],
                ],
            ),
            Warm,
            1.0,
        ),
    ],
);

/// A redback.
pub const REDBACK: Coat = coat(
    "redback",
    [
        [0.012, 0.010, 0.010],
        [0.008, 0.008, 0.009],
        [0.62, 0.40, 0.26],
        [0.78, 0.050, 0.016],
        [0.06, 0.03, 0.02],
    ],
    &[
        on(Line(Hind, 0.0, 0.085), Warm, 1.0),
        on(Along(Hind, 0.82, 1.1), Ground, 1.0),
        on(Spots(Hind, &[[0.44, 1.0, 0.09]]), Warm, 1.0),
        on(Bands(Leg(0), 0.02, 0.98, 5.0, 0.2), Leather, 0.8),
        on(Bands(Leg(3), 0.02, 0.98, 5.0, 0.2), Leather, 0.8),
    ],
);

/// A steatoda that shines like brown glass, with cream marks.
pub const FALSE_WIDOW: Coat = coat(
    "false widow",
    [
        [0.085, 0.032, 0.022],
        [0.024, 0.012, 0.011],
        [0.72, 0.58, 0.38],
        [0.25, 0.080, 0.035],
        [0.32, 0.13, 0.05],
    ],
    &[
        on(Along(Hind, 0.78, 0.92), Light, 0.9),
        on(
            Spots(
                Hind,
                &[
                    [0.56, 0.0, 0.06],
                    [0.40, 0.0, 0.045],
                    [0.52, 0.26, 0.04],
                    [0.34, 0.24, 0.035],
                ],
            ),
            Light,
            0.85,
        ),
        on(Legs(0.0), Warm, 0.9),
        on(Knees(0.10), Dark, 0.7),
    ],
);

/// An emperor scorpion: black with a green sheen.
pub const EMPEROR_SCORPION: Coat = coat(
    "emperor scorpion",
    [
        [0.012, 0.018, 0.018],
        [0.008, 0.009, 0.010],
        [0.16, 0.22, 0.20],
        [0.030, 0.018, 0.012],
        [0.20, 0.060, 0.020],
    ],
    &[
        on(Along(Arm, 0.75, 1.1), Warm, 0.7),
        on(Along(Tail, 0.86, 1.1), Leather, 0.9),
        on(Below(Hind, 0.6), Warm, 0.7),
    ],
);

/// A desert scorpion: the colour of sand.
pub const DESERT: Coat = coat(
    "desert scorpion",
    [
        [0.62, 0.40, 0.140],
        [0.20, 0.10, 0.035],
        [0.80, 0.62, 0.32],
        [0.50, 0.26, 0.070],
        [0.08, 0.04, 0.02],
    ],
    &[
        on(Bands(Hind, 0.0, 1.0, 7.0, 0.24), Dark, 0.55),
        on(Line(Hind, 0.0, 0.05), Dark, 0.4),
        on(Mottle(Chest, 0.10, 0.4), Warm, 0.6),
        on(Along(Tail, 0.70, 0.84), Dark, 0.7),
        on(Along(Tail, 0.92, 1.1), Leather, 0.9),
        on(Legs(0.0), Light, 0.45),
        on(Along(Arm, 0.86, 1.1), Warm, 0.8),
    ],
);

/// One that glows as they do in moonlight.
pub const MOONLIT: Coat = coat(
    "moonlit scorpion",
    [
        [0.035, 0.42, 0.46],
        [0.012, 0.10, 0.20],
        [0.30, 0.84, 0.78],
        [0.030, 0.26, 0.52],
        [0.62, 0.94, 0.70],
    ],
    &[
        on(Bands(Hind, 0.0, 1.0, 7.0, 0.30), Light, 0.7),
        on(Mottle(Chest, 0.12, 0.45), Warm, 0.6),
        on(Knees(0.12), Light, 0.7),
        on(Along(Tail, 0.86, 1.1), Leather, 0.95),
        on(Below(Hind, 0.55), Dark, 0.7),
    ],
);
