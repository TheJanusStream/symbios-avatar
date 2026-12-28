//! The coats of the animals with scales.
//!
//! The colours are in linear light, in the order of [`Ink`]: the ground, the
//! dark, the light, the second colour, and the bare skin of lips and lids. The
//! second one is also what a leather wing is between its fingers, and the dark
//! what its fingers are.

use super::super::coat::{Coat, Ink, Place, Stroke};
use super::coat::Patch;

use Ink::{Dark, Ground, Leather, Light, Warm};
use Patch::{
    Back, Bands, Belly, Between, Crown, Edges, Flecks, Keels, Legs, Lips, Mask, Mottle, Net, Rings,
    Shields, Spots, Throat,
};

const fn on(patch: Patch, ink: Ink, much: f32) -> Stroke {
    Stroke {
        place: Place::Scaly(patch),
        ink,
        much,
    }
}

const fn coat(name: &'static str, inks: [[f32; 3]; 5], strokes: &'static [Stroke]) -> Coat {
    Coat {
        name,
        inks,
        strokes,
    }
}

/// How the dragons are painted, each in its own colours.
const DRAGON: &[Stroke] = &[
    on(Mottle(0.5, 0.5), Warm, 0.35),
    on(Back(0.34), Dark, 0.85),
    on(Bands(0.1, 2.4, 15.0, 0.38), Dark, 0.35),
    on(Legs(1.2), Dark, 0.7),
    on(Belly(0.79), Light, 1.0),
    on(Throat, Light, 0.7),
    on(Crown, Dark, 0.7),
    on(Edges, Warm, 0.35),
    on(Shields(0.0), Dark, 1.0),
];

/// A red dragon.
pub const RED_DRAGON: Coat = coat(
    "red dragon",
    [
        [0.30, 0.022, 0.014],
        [0.055, 0.010, 0.012],
        [0.62, 0.36, 0.13],
        [0.42, 0.10, 0.030],
        [0.03, 0.012, 0.012],
    ],
    DRAGON,
);

/// A black one, with embers under its wings.
pub const BLACK_DRAGON: Coat = coat(
    "black dragon",
    [
        [0.030, 0.030, 0.036],
        [0.008, 0.008, 0.010],
        [0.155, 0.130, 0.115],
        [0.20, 0.030, 0.022],
        [0.012, 0.010, 0.010],
    ],
    DRAGON,
);

/// A golden one.
pub const GOLD_DRAGON: Coat = coat(
    "gold dragon",
    [
        [0.52, 0.27, 0.045],
        [0.19, 0.065, 0.012],
        [0.80, 0.64, 0.34],
        [0.66, 0.36, 0.075],
        [0.06, 0.025, 0.012],
    ],
    DRAGON,
);

const WOOD: &[Stroke] = &[
    on(Mottle(0.38, 0.45), Dark, 0.55),
    on(Mottle(0.9, 0.35), Warm, 0.30),
    on(Back(0.40), Dark, 0.60),
    on(Belly(0.79), Light, 1.0),
    on(Throat, Light, 0.8),
    on(Mask, Dark, 0.8),
    on(Edges, Light, 0.22),
    on(Shields(0.0), Warm, 1.0),
];

/// A wood dragon in summer leaves.
pub const LEAF_DRAGON: Coat = coat(
    "leaf dragon",
    [
        [0.055, 0.165, 0.040],
        [0.014, 0.050, 0.020],
        [0.46, 0.47, 0.20],
        [0.27, 0.29, 0.055],
        [0.018, 0.030, 0.016],
    ],
    WOOD,
);

/// And in autumn ones.
pub const AUTUMN_DRAGON: Coat = coat(
    "autumn dragon",
    [
        [0.30, 0.115, 0.028],
        [0.080, 0.028, 0.014],
        [0.60, 0.43, 0.19],
        [0.40, 0.060, 0.018],
        [0.030, 0.014, 0.010],
    ],
    WOOD,
);

const FROST: &[Stroke] = &[
    on(Mottle(0.6, 0.45), Light, 0.45),
    on(Back(0.42), Dark, 0.55),
    on(Bands(0.1, 2.0, 13.0, 0.32), Dark, 0.30),
    on(Belly(0.79), Light, 1.0),
    on(Throat, Light, 0.9),
    on(Crown, Dark, 0.4),
    on(Edges, Light, 0.40),
    on(Shields(0.0), Warm, 1.0),
];

/// A frost dragon, blue as a glacier.
pub const GLACIER_DRAGON: Coat = coat(
    "glacier dragon",
    [
        [0.25, 0.44, 0.58],
        [0.055, 0.145, 0.27],
        [0.80, 0.88, 0.92],
        [0.40, 0.66, 0.80],
        [0.035, 0.060, 0.090],
    ],
    FROST,
);

/// And one white as snow.
pub const SNOW_DRAGON: Coat = coat(
    "snow dragon",
    [
        [0.70, 0.74, 0.78],
        [0.30, 0.37, 0.46],
        [0.90, 0.91, 0.92],
        [0.52, 0.62, 0.74],
        [0.060, 0.070, 0.085],
    ],
    FROST,
);

const EASTERN: &[Stroke] = &[
    on(Mottle(0.5, 0.40), Warm, 0.30),
    on(Back(0.24), Dark, 0.70),
    on(Belly(0.72), Light, 1.0),
    on(Throat, Light, 0.8),
    on(Mask, Warm, 0.7),
    on(Legs(1.4), Warm, 0.45),
    on(Edges, Warm, 0.28),
    on(Shields(0.0), Warm, 1.0),
];

/// An eastern dragon of jade.
pub const JADE_DRAGON: Coat = coat(
    "jade dragon",
    [
        [0.035, 0.230, 0.165],
        [0.010, 0.070, 0.070],
        [0.76, 0.66, 0.40],
        [0.58, 0.36, 0.070],
        [0.030, 0.030, 0.024],
    ],
    EASTERN,
);

/// One of vermilion and gold.
pub const VERMILION_DRAGON: Coat = coat(
    "vermilion dragon",
    [
        [0.46, 0.045, 0.018],
        [0.15, 0.012, 0.012],
        [0.80, 0.60, 0.26],
        [0.70, 0.40, 0.060],
        [0.045, 0.016, 0.012],
    ],
    EASTERN,
);

/// And one the blue of deep water.
pub const AZURE_DRAGON: Coat = coat(
    "azure dragon",
    [
        [0.030, 0.105, 0.34],
        [0.010, 0.026, 0.110],
        [0.70, 0.74, 0.70],
        [0.36, 0.52, 0.62],
        [0.020, 0.024, 0.045],
    ],
    EASTERN,
);

const HYDRA: &[Stroke] = &[
    on(Mottle(0.34, 0.50), Dark, 0.70),
    on(Back(0.36), Dark, 0.60),
    on(Bands(0.1, 2.9, 19.0, 0.30), Warm, 0.28),
    on(Belly(0.79), Light, 1.0),
    on(Throat, Light, 0.8),
    on(Mask, Warm, 0.6),
    on(Edges, Dark, 0.35),
    on(Shields(0.0), Warm, 0.9),
];

/// A hydra out of a swamp.
pub const SWAMP_HYDRA: Coat = coat(
    "swamp hydra",
    [
        [0.085, 0.115, 0.048],
        [0.022, 0.034, 0.020],
        [0.42, 0.39, 0.20],
        [0.26, 0.19, 0.045],
        [0.022, 0.024, 0.016],
    ],
    HYDRA,
);

/// And one out of the sea.
pub const SEA_HYDRA: Coat = coat(
    "sea hydra",
    [
        [0.035, 0.115, 0.165],
        [0.012, 0.032, 0.062],
        [0.50, 0.55, 0.47],
        [0.33, 0.095, 0.22],
        [0.016, 0.022, 0.034],
    ],
    HYDRA,
);

const DRAGONET: &[Stroke] = &[
    on(Mottle(0.55, 0.45), Warm, 0.35),
    on(Back(0.36), Dark, 0.65),
    on(Spots(0.20, 0.45), Dark, 0.45),
    on(Belly(0.77), Light, 1.0),
    on(Throat, Light, 0.9),
    on(Lips, Light, 0.35),
    on(Edges, Light, 0.20),
    on(Shields(0.0), Warm, 1.0),
];

/// A small dragon the colour of moss.
pub const MOSS_DRAGONET: Coat = coat(
    "moss dragonet",
    [
        [0.125, 0.265, 0.075],
        [0.035, 0.100, 0.040],
        [0.72, 0.68, 0.38],
        [0.55, 0.40, 0.080],
        [0.026, 0.036, 0.020],
    ],
    DRAGONET,
);

/// One the colour of plums.
pub const PLUM_DRAGONET: Coat = coat(
    "plum dragonet",
    [
        [0.175, 0.080, 0.270],
        [0.050, 0.020, 0.100],
        [0.72, 0.56, 0.62],
        [0.56, 0.19, 0.31],
        [0.030, 0.018, 0.040],
    ],
    DRAGONET,
);

/// And one the colour of copper.
pub const COPPER_DRAGONET: Coat = coat(
    "copper dragonet",
    [
        [0.40, 0.135, 0.050],
        [0.125, 0.034, 0.020],
        [0.78, 0.58, 0.36],
        [0.10, 0.27, 0.23],
        [0.040, 0.018, 0.014],
    ],
    DRAGONET,
);

/// A Komodo dragon.
pub const KOMODO: Coat = coat(
    "komodo",
    [
        [0.140, 0.112, 0.082],
        [0.052, 0.044, 0.036],
        [0.250, 0.205, 0.145],
        [0.215, 0.140, 0.075],
        [0.035, 0.030, 0.028],
    ],
    &[
        on(Mottle(0.5, 0.45), Dark, 0.55),
        on(Mottle(0.25, 0.35), Warm, 0.40),
        on(Belly(0.80), Light, 0.7),
        on(Crown, Dark, 0.4),
        on(Lips, Warm, 0.5),
        on(Legs(1.0), Dark, 0.4),
    ],
);

/// A water monitor: dark, with rows of yellow rings.
pub const WATER_MONITOR: Coat = coat(
    "water monitor",
    [
        [0.042, 0.040, 0.034],
        [0.014, 0.014, 0.013],
        [0.55, 0.46, 0.20],
        [0.50, 0.38, 0.110],
        [0.030, 0.026, 0.024],
    ],
    &[
        on(Rings(0.30, 0.75), Warm, 0.95),
        on(Bands(0.05, 0.95, 12.0, 0.35), Warm, 0.75),
        on(Flecks(0.14), Warm, 0.6),
        on(Belly(0.76), Light, 0.95),
        on(Throat, Light, 0.8),
        on(Lips, Light, 0.6),
    ],
);

/// A green iguana.
pub const GREEN_IGUANA: Coat = coat(
    "green iguana",
    [
        [0.135, 0.285, 0.060],
        [0.030, 0.050, 0.026],
        [0.44, 0.52, 0.24],
        [0.090, 0.270, 0.200],
        [0.040, 0.050, 0.030],
    ],
    &[
        on(Mottle(0.7, 0.40), Warm, 0.35),
        on(Bands(1.05, 1.95, 6.0, 0.22), Dark, 0.40),
        on(Bands(0.05, 0.92, 9.0, 0.52), Dark, 0.88),
        on(Belly(0.78), Light, 0.7),
        on(Crown, Light, 0.35),
        on(Shields(0.0), Light, 0.7),
    ],
);

/// One that has gone the red of old ones.
pub const RED_IGUANA: Coat = coat(
    "red iguana",
    [
        [0.400, 0.120, 0.045],
        [0.070, 0.032, 0.026],
        [0.60, 0.38, 0.22],
        [0.46, 0.215, 0.060],
        [0.055, 0.030, 0.026],
    ],
    &[
        on(Mottle(0.7, 0.45), Warm, 0.55),
        on(Bands(1.05, 1.95, 6.0, 0.22), Dark, 0.35),
        on(Bands(0.05, 0.92, 9.0, 0.52), Dark, 0.88),
        on(Belly(0.78), Light, 0.6),
        on(Crown, Light, 0.45),
        on(Shields(0.0), Warm, 0.9),
    ],
);

/// A leopard gecko.
pub const LEOPARD_GECKO: Coat = coat(
    "leopard gecko",
    [
        [0.68, 0.46, 0.110],
        [0.030, 0.020, 0.018],
        [0.80, 0.74, 0.62],
        [0.56, 0.42, 0.29],
        [0.42, 0.29, 0.24],
    ],
    &[
        on(Between(-0.1, 1.0), Light, 0.70),
        on(Belly(0.68), Light, 1.0),
        on(Bands(0.05, 0.95, 5.0, 0.40), Warm, 0.55),
        on(Spots(0.150, 0.80), Dark, 0.95),
        on(Belly(0.72), Light, 1.0),
        on(Legs(1.3), Light, 0.5),
    ],
);

/// One with the bands of a young one.
pub const BANDED_GECKO: Coat = coat(
    "banded gecko",
    [
        [0.70, 0.52, 0.165],
        [0.050, 0.030, 0.030],
        [0.82, 0.78, 0.70],
        [0.120, 0.070, 0.062],
        [0.40, 0.28, 0.24],
    ],
    &[
        on(Between(-0.1, 1.0), Light, 0.85),
        on(Bands(0.03, 0.97, 4.0, 0.52), Dark, 0.90),
        on(Bands(1.05, 2.45, 3.0, 0.50), Dark, 0.88),
        on(Crown, Warm, 0.75),
        on(Belly(0.68), Light, 1.0),
    ],
);

/// A tokay: grey blue with orange spots.
pub const TOKAY: Coat = coat(
    "tokay",
    [
        [0.200, 0.300, 0.360],
        [0.090, 0.130, 0.170],
        [0.56, 0.62, 0.62],
        [0.60, 0.150, 0.045],
        [0.120, 0.120, 0.130],
    ],
    &[
        on(Bands(0.05, 0.95, 7.0, 0.35), Light, 0.45),
        on(Belly(0.70), Light, 0.9),
        on(Spots(0.140, 0.62), Warm, 0.95),
    ],
);

/// A basilisk, green with a golden eye for whoever looks.
pub const KING_BASILISK: Coat = coat(
    "king basilisk",
    [
        [0.040, 0.150, 0.080],
        [0.010, 0.034, 0.030],
        [0.56, 0.52, 0.20],
        [0.55, 0.36, 0.045],
        [0.020, 0.026, 0.018],
    ],
    &[
        on(Net(0.30, 0.16), Dark, 0.80),
        on(Bands(0.05, 1.0, 14.0, 0.42), Dark, 0.75),
        on(Back(0.22), Dark, 0.7),
        on(Belly(0.78), Light, 1.0),
        on(Mask, Warm, 0.7),
        on(Shields(0.0), Warm, 0.95),
    ],
);

/// One of ash.
pub const ASH_BASILISK: Coat = coat(
    "ash basilisk",
    [
        [0.200, 0.180, 0.165],
        [0.040, 0.036, 0.038],
        [0.56, 0.50, 0.42],
        [0.360, 0.055, 0.040],
        [0.030, 0.026, 0.026],
    ],
    &[
        on(Net(0.30, 0.16), Dark, 0.75),
        on(Bands(0.05, 1.0, 14.0, 0.42), Dark, 0.75),
        on(Back(0.22), Dark, 0.6),
        on(Belly(0.78), Light, 0.9),
        on(Mask, Warm, 0.75),
        on(Shields(0.0), Warm, 0.95),
    ],
);

const CROCODILE: &[Stroke] = &[
    on(Mottle(0.45, 0.42), Dark, 0.65),
    on(Bands(0.05, 1.9, 13.0, 0.42), Dark, 0.60),
    on(Belly(0.72), Light, 1.0),
    on(Lips, Light, 0.30),
    on(Keels, Light, 0.10),
    on(Shields(0.0), Dark, 0.55),
];

/// A Nile crocodile.
pub const NILE_CROCODILE: Coat = coat(
    "nile crocodile",
    [
        [0.170, 0.150, 0.075],
        [0.045, 0.042, 0.026],
        [0.58, 0.50, 0.29],
        [0.24, 0.18, 0.080],
        [0.060, 0.050, 0.036],
    ],
    CROCODILE,
);

/// One black as river mud.
pub const MUD_CROCODILE: Coat = coat(
    "mud crocodile",
    [
        [0.052, 0.054, 0.046],
        [0.015, 0.016, 0.015],
        [0.44, 0.42, 0.32],
        [0.110, 0.095, 0.060],
        [0.026, 0.024, 0.022],
    ],
    CROCODILE,
);

/// And a white one.
pub const WHITE_CROCODILE: Coat = coat(
    "white crocodile",
    [
        [0.72, 0.66, 0.53],
        [0.48, 0.41, 0.31],
        [0.84, 0.80, 0.70],
        [0.66, 0.50, 0.38],
        [0.46, 0.29, 0.25],
    ],
    CROCODILE,
);

/// A giant tortoise.
pub const GIANT_TORTOISE: Coat = coat(
    "giant tortoise",
    [
        [0.105, 0.092, 0.074],
        [0.030, 0.027, 0.024],
        [0.200, 0.165, 0.115],
        [0.155, 0.125, 0.082],
        [0.030, 0.026, 0.024],
    ],
    &[
        on(Mottle(0.35, 0.40), Warm, 0.45),
        on(Edges, Dark, 0.75),
        on(Belly(0.80), Light, 0.7),
    ],
);

/// A leopard tortoise: blotched black on straw.
pub const LEOPARD_TORTOISE: Coat = coat(
    "leopard tortoise",
    [
        [0.50, 0.36, 0.135],
        [0.032, 0.024, 0.018],
        [0.58, 0.46, 0.22],
        [0.36, 0.22, 0.080],
        [0.060, 0.045, 0.032],
    ],
    &[
        on(Mottle(0.20, 0.46), Dark, 0.92),
        on(Edges, Warm, 0.70),
        on(Belly(0.80), Light, 0.9),
        on(Between(2.0, 4.2), Light, 0.75),
        on(Legs(-1.0), Light, 0.7),
    ],
);

/// A fire salamander.
pub const FIRE_SALAMANDER: Coat = coat(
    "fire salamander",
    [
        [0.014, 0.013, 0.015],
        [0.006, 0.006, 0.007],
        [0.050, 0.046, 0.050],
        [0.80, 0.46, 0.020],
        [0.010, 0.010, 0.012],
    ],
    &[
        on(Mottle(0.34, 0.42), Warm, 1.0),
        on(Belly(0.72), Light, 0.95),
        on(Legs(1.6), Ground, 1.0),
    ],
);

/// A red one, with black dots.
pub const RED_SALAMANDER: Coat = coat(
    "red salamander",
    [
        [0.52, 0.075, 0.022],
        [0.030, 0.014, 0.014],
        [0.66, 0.22, 0.100],
        [0.60, 0.130, 0.030],
        [0.16, 0.035, 0.020],
    ],
    &[
        on(Spots(0.115, 0.75), Dark, 0.90),
        on(Belly(0.70), Light, 0.8),
    ],
);

/// A pale axolotl with rosy gills.
pub const PALE_AXOLOTL: Coat = coat(
    "pale axolotl",
    [
        [0.80, 0.56, 0.52],
        [0.58, 0.32, 0.32],
        [0.88, 0.72, 0.68],
        [0.64, 0.075, 0.110],
        [0.62, 0.30, 0.32],
    ],
    &[
        on(Belly(0.62), Light, 0.7),
        on(Lips, Leather, 0.12),
        on(Shields(0.05), Warm, 0.95),
    ],
);

/// And a wild one, dark and dotted.
pub const WILD_AXOLOTL: Coat = coat(
    "wild axolotl",
    [
        [0.085, 0.080, 0.058],
        [0.022, 0.022, 0.020],
        [0.180, 0.160, 0.115],
        [0.150, 0.040, 0.060],
        [0.028, 0.026, 0.024],
    ],
    &[
        on(Mottle(0.18, 0.40), Dark, 0.75),
        on(Spots(0.070, 0.30), Light, 0.75),
        on(Belly(0.70), Light, 0.6),
        on(Shields(0.05), Warm, 0.95),
    ],
);
