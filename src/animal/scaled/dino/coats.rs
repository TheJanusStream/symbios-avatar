//! What the dinosaurs wear. Nobody knows their colours but for a few feathers, so
//! each has one as an animal of its size and way of life would have today, one as
//! bold as a lizard's in spring, and one nobody ever had.
//!
//! The colours are in linear light, in the order of [`Ink`]: the ground, the
//! dark, the light, the second colour, and the bare skin of lips and lids.

use super::super::super::coat::{Coat, Ink, Place, Stroke};
use super::super::coat::Patch;

use Ink::{Dark, Light, Warm};
use Patch::{
    Back, Bands, Bared, Barred, Beaks, Belly, Between, Crown, Eyes, Feathers, Horns, Legs, Mask,
    Mottle, Net, Plumes, Rim, Shields, Spots, Stripe, Throat,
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

const HORNED: &[Stroke] = &[
    on(Mottle(0.34, 0.45), Dark, 0.45),
    on(Back(0.42), Dark, 0.75),
    on(Bands(0.2, 2.2, 13.0, 0.40), Dark, 0.40),
    on(Belly(0.80), Light, 0.80),
    on(Throat, Light, 0.8),
    on(Legs(1.3), Dark, 0.45),
    on(Rim(0.70), Warm, 0.85),
    on(Eyes(0.36, 0.56, 0.25), Warm, 1.0),
    on(Eyes(0.36, 0.56, 0.18), Light, 1.0),
    on(Eyes(0.36, 0.56, 0.115), Dark, 1.0),
    on(Mask, Warm, 0.35),
    on(Beaks, Dark, 0.35),
];

/// Brown as the ground after rain, with rust on its frill.
pub const EARTH_TRICERATOPS: Coat = coat(
    "earth triceratops",
    [
        [0.180, 0.130, 0.078],
        [0.050, 0.036, 0.024],
        [0.480, 0.380, 0.230],
        [0.330, 0.095, 0.030],
        [0.060, 0.040, 0.030],
    ],
    HORNED,
);

/// Orange and slate.
pub const SUNSET_TRICERATOPS: Coat = coat(
    "sunset triceratops",
    [
        [0.105, 0.130, 0.140],
        [0.022, 0.030, 0.042],
        [0.700, 0.440, 0.170],
        [0.620, 0.150, 0.024],
        [0.040, 0.030, 0.034],
    ],
    HORNED,
);

/// Sea green and violet, which no ground is.
pub const LAGOON_TRICERATOPS: Coat = coat(
    "lagoon triceratops",
    [
        [0.045, 0.230, 0.230],
        [0.014, 0.062, 0.110],
        [0.600, 0.720, 0.560],
        [0.300, 0.070, 0.330],
        [0.030, 0.050, 0.070],
    ],
    HORNED,
);

const PLATED: &[Stroke] = &[
    on(Mottle(0.30, 0.45), Dark, 0.50),
    on(Back(0.36), Dark, 0.70),
    on(Bands(0.0, 2.6, 17.0, 0.34), Dark, 0.35),
    on(Belly(0.76), Light, 0.80),
    on(Throat, Light, 0.8),
    on(Legs(1.3), Dark, 0.45),
    on(Mask, Dark, 0.45),
    on(Beaks, Dark, 0.4),
    on(Shields(0.0), Dark, 0.80),
    on(Shields(0.22), Warm, 1.0),
    on(Shields(0.74), Light, 0.75),
];

/// Green as a fern, its plates brown to cream.
pub const FERN_STEGOSAURUS: Coat = coat(
    "fern stegosaurus",
    [
        [0.150, 0.165, 0.070],
        [0.042, 0.052, 0.026],
        [0.500, 0.450, 0.230],
        [0.300, 0.140, 0.046],
        [0.050, 0.044, 0.030],
    ],
    PLATED,
);

/// Sand and rust, its plates like embers.
pub const RUST_STEGOSAURUS: Coat = coat(
    "ember stegosaurus",
    [
        [0.360, 0.200, 0.085],
        [0.105, 0.044, 0.024],
        [0.780, 0.560, 0.280],
        [0.560, 0.075, 0.022],
        [0.070, 0.036, 0.026],
    ],
    PLATED,
);

/// Dusk blue, with plates the evening shines through.
pub const TWILIGHT_STEGOSAURUS: Coat = coat(
    "twilight stegosaurus",
    [
        [0.120, 0.130, 0.300],
        [0.034, 0.030, 0.110],
        [0.900, 0.560, 0.480],
        [0.560, 0.130, 0.330],
        [0.040, 0.034, 0.070],
    ],
    PLATED,
);

const ARMOURED: &[Stroke] = &[
    on(Mottle(0.26, 0.45), Dark, 0.55),
    on(Mottle(0.60, 0.35), Warm, 0.40),
    on(Back(0.50), Dark, 0.55),
    on(Belly(0.66), Light, 0.75),
    on(Throat, Light, 0.7),
    on(Legs(1.2), Dark, 0.4),
    on(Crown, Dark, 0.45),
    on(Beaks, Dark, 0.4),
    on(Shields(0.0), Dark, 0.55),
    on(Shields(0.18), Warm, 0.90),
    on(Shields(0.72), Light, 0.70),
];

/// The red of dried clay.
pub const CLAY_ANKYLOSAURUS: Coat = coat(
    "clay ankylosaurus",
    [
        [0.200, 0.120, 0.075],
        [0.062, 0.038, 0.028],
        [0.520, 0.420, 0.280],
        [0.280, 0.170, 0.095],
        [0.060, 0.040, 0.032],
    ],
    ARMOURED,
);

/// Black with golden shields.
pub const GOLDEN_ANKYLOSAURUS: Coat = coat(
    "golden ankylosaurus",
    [
        [0.074, 0.070, 0.060],
        [0.020, 0.019, 0.020],
        [0.860, 0.620, 0.220],
        [0.520, 0.270, 0.040],
        [0.030, 0.026, 0.024],
    ],
    ARMOURED,
);

/// Rose quartz.
pub const ROSE_ANKYLOSAURUS: Coat = coat(
    "rose ankylosaurus",
    [
        [0.440, 0.190, 0.250],
        [0.160, 0.060, 0.120],
        [0.900, 0.760, 0.740],
        [0.640, 0.330, 0.420],
        [0.110, 0.044, 0.070],
    ],
    ARMOURED,
);

const LONG_NECKED: &[Stroke] = &[
    on(Mottle(0.22, 0.45), Dark, 0.40),
    on(Mottle(0.55, 0.40), Warm, 0.45),
    on(Back(0.40), Dark, 0.65),
    on(Bands(1.6, 3.0, 9.0, 0.36), Dark, 0.35),
    on(Belly(0.82), Light, 0.60),
    on(Throat, Light, 0.45),
    on(Legs(1.2), Dark, 0.35),
    on(Crown, Warm, 0.55),
];

/// Grey as a river stone.
pub const RIVER_BRACHIOSAURUS: Coat = coat(
    "river brachiosaurus",
    [
        [0.205, 0.205, 0.180],
        [0.066, 0.068, 0.064],
        [0.500, 0.470, 0.390],
        [0.240, 0.180, 0.120],
        [0.060, 0.054, 0.050],
    ],
    LONG_NECKED,
);

const FOREST: &[Stroke] = &[
    on(Net(0.16, 0.12), Dark, 0.80),
    on(Back(0.34), Dark, 0.45),
    on(Belly(0.72), Light, 0.85),
    on(Throat, Light, 0.8),
    on(Legs(1.0), Dark, 0.4),
    on(Between(2.86, 4.1), Warm, 0.55),
    on(Mask, Dark, 0.6),
];

/// A net of leaf shadows on bright green.
pub const FOREST_BRACHIOSAURUS: Coat = coat(
    "forest brachiosaurus",
    [
        [0.165, 0.270, 0.070],
        [0.030, 0.076, 0.030],
        [0.640, 0.600, 0.280],
        [0.460, 0.260, 0.040],
        [0.040, 0.050, 0.030],
    ],
    FOREST,
);

const DAWN: &[Stroke] = &[
    on(Mottle(0.50, 0.50), Warm, 0.55),
    on(Back(0.46), Dark, 0.75),
    on(Belly(0.62), Light, 0.90),
    on(Throat, Light, 0.9),
    on(Spots(0.060, 0.40), Light, 0.55),
    on(Stripe(0.52, 0.035, 0.1, 3.4), Warm, 0.8),
    on(Legs(1.1), Dark, 0.5),
];

/// The sky before the sun is up, some stars left.
pub const DAWN_BRACHIOSAURUS: Coat = coat(
    "dawn brachiosaurus",
    [
        [0.200, 0.300, 0.520],
        [0.056, 0.070, 0.250],
        [0.960, 0.740, 0.580],
        [0.700, 0.300, 0.420],
        [0.070, 0.060, 0.120],
    ],
    DAWN,
);

const HUNTER: &[Stroke] = &[
    on(Bared, Light, 0.0),
    on(Mottle(0.30, 0.45), Dark, 0.50),
    on(Mottle(0.62, 0.40), Warm, 0.35),
    on(Back(0.40), Dark, 0.80),
    on(Bands(0.1, 2.9, 15.0, 0.42), Dark, 0.55),
    on(Belly(0.70), Light, 0.85),
    on(Throat, Light, 0.85),
    on(Legs(1.2), Dark, 0.50),
    on(Mask, Warm, 0.55),
];

/// Brown and buff, for a wood's edge.
pub const UMBER_TYRANNOSAURUS: Coat = coat(
    "umber tyrannosaurus",
    [
        [0.175, 0.115, 0.062],
        [0.044, 0.030, 0.020],
        [0.500, 0.400, 0.250],
        [0.300, 0.105, 0.040],
        [0.050, 0.034, 0.028],
    ],
    HUNTER,
);

const STRIPED: &[Stroke] = &[
    on(Mottle(0.45, 0.40), Warm, 0.55),
    on(Back(0.30), Dark, 0.55),
    on(Belly(0.66), Light, 0.90),
    on(Throat, Light, 0.9),
    on(Bands(0.0, 3.4, 21.0, 0.46), Dark, 1.0),
    on(Legs(1.3), Dark, 0.85),
    on(Mask, Dark, 0.75),
];

/// Orange with the stripes of a tiger.
pub const TIGER_TYRANNOSAURUS: Coat = coat(
    "tiger tyrannosaurus",
    [
        [0.520, 0.190, 0.036],
        [0.024, 0.018, 0.018],
        [0.820, 0.640, 0.380],
        [0.600, 0.090, 0.020],
        [0.030, 0.022, 0.022],
    ],
    STRIPED,
);

const AURORA: &[Stroke] = &[
    on(Mottle(0.50, 0.50), Warm, 0.45),
    on(Back(0.44), Dark, 0.85),
    on(Stripe(0.40, 0.050, 0.1, 3.5), Warm, 0.95),
    on(Belly(0.64), Light, 0.75),
    on(Throat, Light, 0.8),
    on(Spots(0.050, 0.36), Light, 0.45),
    on(Legs(1.2), Dark, 0.65),
    on(Mask, Warm, 0.7),
];

/// The night sky of the north, green light over deep blue.
pub const AURORA_TYRANNOSAURUS: Coat = coat(
    "aurora tyrannosaurus",
    [
        [0.050, 0.105, 0.240],
        [0.014, 0.018, 0.080],
        [0.420, 0.820, 0.700],
        [0.060, 0.560, 0.330],
        [0.020, 0.030, 0.060],
    ],
    AURORA,
);

const HAWK: &[Stroke] = &[
    on(Feathers, Light, 0.0),
    on(Mottle(0.10, 0.45), Dark, 0.45),
    on(Back(0.44), Dark, 0.60),
    on(Belly(0.56), Light, 0.90),
    on(Throat, Light, 0.9),
    on(Between(3.0, 4.1), Warm, 0.35),
    on(Mask, Dark, 0.9),
    on(Legs(0.92), Warm, 0.85),
    on(Barred(6.0), Dark, 0.85),
    on(Plumes(0.86), Dark, 0.90),
];

/// Feathers of brown and cream, barred like a hawk's.
pub const HAWK_VELOCIRAPTOR: Coat = coat(
    "hawk velociraptor",
    [
        [0.270, 0.155, 0.075],
        [0.050, 0.030, 0.020],
        [0.720, 0.590, 0.400],
        [0.420, 0.250, 0.070],
        [0.050, 0.038, 0.034],
    ],
    HAWK,
);

const JEWEL: &[Stroke] = &[
    on(Feathers, Light, 0.0),
    on(Mottle(0.16, 0.45), Dark, 0.45),
    on(Between(2.35, 4.1), Dark, 0.80),
    on(Belly(0.62), Dark, 0.55),
    on(Stripe(0.30, 0.075, 0.6, 2.4), Warm, 0.55),
    on(Mask, Light, 0.95),
    on(Legs(0.92), Light, 0.75),
    on(Plumes(0.55), Dark, 0.85),
    on(Plumes(0.84), Warm, 1.0),
];

/// Green that shines like a sunbird, its long feathers tipped with copper.
pub const EMERALD_VELOCIRAPTOR: Coat = coat(
    "emerald velociraptor",
    [
        [0.024, 0.250, 0.110],
        [0.010, 0.045, 0.100],
        [0.780, 0.500, 0.100],
        [0.640, 0.180, 0.034],
        [0.030, 0.028, 0.034],
    ],
    JEWEL,
);

const RUNNER: &[Stroke] = &[
    on(Mottle(0.14, 0.45), Dark, 0.45),
    on(Back(0.28), Dark, 0.65),
    on(Bands(0.1, 2.9, 24.0, 0.40), Dark, 0.80),
    on(Belly(0.62), Light, 0.90),
    on(Throat, Light, 0.9),
    on(Legs(1.2), Dark, 0.55),
    on(Mask, Dark, 0.85),
];

/// Bare scales in the colours of a dune, banded.
pub const SAND_VELOCIRAPTOR: Coat = coat(
    "sand velociraptor",
    [
        [0.430, 0.265, 0.115],
        [0.090, 0.048, 0.028],
        [0.780, 0.640, 0.420],
        [0.420, 0.130, 0.050],
        [0.050, 0.036, 0.030],
    ],
    RUNNER,
);

const PETALS: &[Stroke] = &[
    on(Feathers, Light, 0.0),
    on(Mottle(0.20, 0.50), Warm, 0.45),
    on(Back(0.36), Dark, 0.75),
    on(Belly(0.58), Light, 0.90),
    on(Throat, Light, 0.9),
    on(Mask, Dark, 0.85),
    on(Legs(0.92), Dark, 0.7),
    on(Plumes(0.40), Warm, 0.80),
    on(Plumes(0.78), Light, 0.95),
];

/// Violet and rose, its feathers paling like petals.
pub const ORCHID_VELOCIRAPTOR: Coat = coat(
    "orchid velociraptor",
    [
        [0.300, 0.090, 0.340],
        [0.070, 0.020, 0.140],
        [0.900, 0.700, 0.800],
        [0.680, 0.160, 0.380],
        [0.050, 0.024, 0.060],
    ],
    PETALS,
);

const KNOBBED: &[Stroke] = &[
    on(Mottle(0.26, 0.45), Dark, 0.55),
    on(Mottle(0.55, 0.40), Warm, 0.45),
    on(Back(0.40), Dark, 0.65),
    on(Belly(0.68), Light, 0.85),
    on(Throat, Light, 0.8),
    on(Legs(1.2), Dark, 0.50),
    on(Mask, Dark, 0.50),
    on(Shields(0.0), Warm, 0.65),
    on(Horns(0.0), Dark, 0.35),
];

/// Russet and grey, for dry brush.
pub const RUSSET_CARNOTAURUS: Coat = coat(
    "russet carnotaurus",
    [
        [0.235, 0.105, 0.055],
        [0.058, 0.032, 0.026],
        [0.560, 0.420, 0.280],
        [0.360, 0.200, 0.100],
        [0.060, 0.036, 0.030],
    ],
    KNOBBED,
);

const DEVIL: &[Stroke] = &[
    on(Mottle(0.40, 0.45), Dark, 0.35),
    on(Bands(0.0, 2.7, 13.0, 0.52), Dark, 0.95),
    on(Back(0.26), Dark, 0.80),
    on(Belly(0.72), Light, 0.75),
    on(Throat, Warm, 0.85),
    on(Between(3.1, 4.1), Dark, 0.55),
    on(Mask, Warm, 0.9),
    on(Legs(1.0), Dark, 0.90),
    on(Shields(0.2), Warm, 0.90),
    on(Horns(0.0), Dark, 0.80),
];

/// Red and black, with a throat of fire.
pub const CRIMSON_CARNOTAURUS: Coat = coat(
    "inferno carnotaurus",
    [
        [0.430, 0.040, 0.026],
        [0.024, 0.016, 0.018],
        [0.560, 0.300, 0.170],
        [0.760, 0.230, 0.030],
        [0.024, 0.018, 0.020],
    ],
    DEVIL,
);

const STARRED: &[Stroke] = &[
    on(Mottle(0.50, 0.50), Warm, 0.50),
    on(Back(0.46), Dark, 0.70),
    on(Belly(0.66), Light, 0.55),
    on(Throat, Light, 0.6),
    on(Legs(1.2), Dark, 0.60),
    on(Mask, Light, 0.65),
    on(Shields(0.0), Light, 0.95),
    on(Horns(0.0), Light, 0.80),
];

/// Deep violet, every knob a star.
pub const MIDNIGHT_CARNOTAURUS: Coat = coat(
    "midnight carnotaurus",
    [
        [0.090, 0.050, 0.210],
        [0.018, 0.012, 0.066],
        [0.740, 0.800, 0.900],
        [0.240, 0.060, 0.260],
        [0.030, 0.020, 0.060],
    ],
    STARRED,
);

const SAILED: &[Stroke] = &[
    on(Mottle(0.28, 0.45), Dark, 0.50),
    on(Back(0.36), Dark, 0.70),
    on(Bands(0.0, 2.6, 15.0, 0.36), Dark, 0.55),
    on(Belly(0.66), Light, 0.90),
    on(Throat, Light, 0.85),
    on(Mask, Dark, 0.50),
    on(Legs(1.2), Dark, 0.50),
    on(Shields(0.0), Dark, 0.45),
    on(Shields(0.30), Warm, 0.90),
    on(Shields(0.86), Dark, 0.85),
];

/// Green and grey as a river, its sail like clay.
pub const RIVER_SPINOSAURUS: Coat = coat(
    "river spinosaurus",
    [
        [0.150, 0.165, 0.105],
        [0.040, 0.050, 0.040],
        [0.520, 0.500, 0.360],
        [0.380, 0.150, 0.060],
        [0.044, 0.044, 0.036],
    ],
    SAILED,
);

/// Slate, with a sail like a bed of coals.
pub const EMBER_SPINOSAURUS: Coat = coat(
    "ember spinosaurus",
    [
        [0.120, 0.120, 0.130],
        [0.026, 0.026, 0.034],
        [0.600, 0.500, 0.380],
        [0.780, 0.140, 0.020],
        [0.036, 0.030, 0.032],
    ],
    SAILED,
);

const REEF: &[Stroke] = &[
    on(Mottle(0.36, 0.50), Warm, 0.35),
    on(Back(0.40), Dark, 0.65),
    on(Stripe(0.42, 0.045, 0.1, 3.4), Light, 0.90),
    on(Belly(0.62), Light, 0.85),
    on(Throat, Light, 0.85),
    on(Mask, Dark, 0.70),
    on(Legs(1.1), Dark, 0.65),
    on(Shields(0.0), Warm, 0.90),
    on(Shields(0.62), Light, 0.90),
];

/// Sea blue under a sail of coral.
pub const CORAL_SPINOSAURUS: Coat = coat(
    "coral spinosaurus",
    [
        [0.060, 0.330, 0.420],
        [0.018, 0.080, 0.190],
        [0.880, 0.800, 0.640],
        [0.820, 0.230, 0.210],
        [0.024, 0.040, 0.070],
    ],
    REEF,
);

const CRESTED: &[Stroke] = &[
    on(Mottle(0.30, 0.45), Dark, 0.45),
    on(Back(0.38), Dark, 0.65),
    on(Bands(0.1, 2.8, 14.0, 0.40), Dark, 0.55),
    on(Belly(0.62), Light, 0.90),
    on(Throat, Light, 0.90),
    on(Mask, Warm, 0.70),
    on(Legs(1.2), Dark, 0.45),
    on(Horns(0.0), Ink::Ground, 0.90),
    on(Horns(0.30), Warm, 0.90),
    on(Horns(0.86), Dark, 0.85),
];

/// Moss and bark, a red band on its crest.
pub const MOSS_PARASAUROLOPHUS: Coat = coat(
    "moss parasaurolophus",
    [
        [0.190, 0.180, 0.085],
        [0.052, 0.052, 0.030],
        [0.600, 0.540, 0.340],
        [0.420, 0.110, 0.040],
        [0.056, 0.044, 0.032],
    ],
    CRESTED,
);

/// Cream and scarlet, as loud as it is.
pub const SCARLET_PARASAUROLOPHUS: Coat = coat(
    "scarlet parasaurolophus",
    [
        [0.620, 0.430, 0.220],
        [0.360, 0.050, 0.026],
        [0.880, 0.780, 0.580],
        [0.700, 0.050, 0.022],
        [0.090, 0.040, 0.032],
    ],
    CRESTED,
);

const MEADOW: &[Stroke] = &[
    on(Mottle(0.44, 0.50), Warm, 0.55),
    on(Back(0.42), Dark, 0.70),
    on(Belly(0.62), Light, 0.90),
    on(Throat, Light, 0.90),
    on(Spots(0.075, 0.42), Light, 0.70),
    on(Mask, Dark, 0.60),
    on(Legs(1.2), Dark, 0.50),
    on(Horns(0.0), Dark, 0.80),
    on(Horns(0.42), Light, 0.85),
];

/// Lilac and mint, as no meadow has them together.
pub const LILAC_PARASAUROLOPHUS: Coat = coat(
    "lilac parasaurolophus",
    [
        [0.360, 0.260, 0.560],
        [0.130, 0.080, 0.320],
        [0.760, 0.920, 0.760],
        [0.260, 0.560, 0.440],
        [0.080, 0.060, 0.140],
    ],
    MEADOW,
);

const DOMED: &[Stroke] = &[
    on(Mottle(0.24, 0.45), Dark, 0.50),
    on(Back(0.36), Dark, 0.70),
    on(Bands(0.1, 2.8, 17.0, 0.36), Dark, 0.50),
    on(Belly(0.64), Light, 0.90),
    on(Throat, Light, 0.90),
    on(Legs(1.2), Dark, 0.45),
    on(Mask, Dark, 0.70),
    on(Crown, Warm, 0.95),
];

/// Brown as an acorn, and its dome the cup.
pub const ACORN_PACHYCEPHALOSAURUS: Coat = coat(
    "acorn pachycephalosaurus",
    [
        [0.250, 0.150, 0.070],
        [0.062, 0.040, 0.026],
        [0.620, 0.500, 0.320],
        [0.430, 0.260, 0.120],
        [0.056, 0.040, 0.032],
    ],
    DOMED,
);

/// Olive under a dome of cobalt.
pub const COBALT_PACHYCEPHALOSAURUS: Coat = coat(
    "cobalt pachycephalosaurus",
    [
        [0.230, 0.220, 0.080],
        [0.050, 0.056, 0.030],
        [0.700, 0.640, 0.360],
        [0.030, 0.120, 0.560],
        [0.044, 0.044, 0.040],
    ],
    DOMED,
);

const BLOSSOM: &[Stroke] = &[
    on(Mottle(0.40, 0.50), Warm, 0.55),
    on(Back(0.40), Dark, 0.55),
    on(Belly(0.62), Light, 0.90),
    on(Throat, Light, 0.90),
    on(Spots(0.060, 0.36), Light, 0.65),
    on(Legs(1.2), Dark, 0.55),
    on(Mask, Light, 0.80),
    on(Crown, Dark, 0.85),
    on(Horns(0.0), Light, 0.60),
];

/// Peach and plum.
pub const PEACH_PACHYCEPHALOSAURUS: Coat = coat(
    "peach pachycephalosaurus",
    [
        [0.760, 0.360, 0.220],
        [0.330, 0.060, 0.170],
        [0.950, 0.800, 0.640],
        [0.800, 0.220, 0.240],
        [0.110, 0.040, 0.060],
    ],
    BLOSSOM,
);

const SAILOR: &[Stroke] = &[
    on(Feathers, Dark, 0.0),
    on(Mottle(0.16, 0.40), Dark, 0.25),
    on(Back(0.34), Dark, 0.45),
    on(Belly(0.62), Light, 0.90),
    on(Throat, Light, 0.85),
    on(Legs(1.0), Ink::Leather, 0.70),
    on(Beaks, Warm, 0.90),
    on(Horns(0.0), Warm, 0.90),
    on(Horns(0.55), Dark, 0.75),
];

/// Grey above and white below, as whatever lives over the sea.
pub const GULL_PTERANODON: Coat = coat(
    "gull pteranodon",
    [
        [0.420, 0.390, 0.340],
        [0.070, 0.066, 0.070],
        [0.860, 0.820, 0.740],
        [0.560, 0.270, 0.090],
        [0.150, 0.110, 0.090],
    ],
    SAILOR,
);

/// Cobalt, with a crest and a beak as yellow as a warning.
pub const COBALT_PTERANODON: Coat = coat(
    "cobalt pteranodon",
    [
        [0.050, 0.130, 0.400],
        [0.016, 0.030, 0.110],
        [0.700, 0.740, 0.780],
        [0.860, 0.460, 0.030],
        [0.060, 0.050, 0.070],
    ],
    SAILOR,
);

/// The sky before the sun is up: rose, and violet at the wings' tips.
pub const DAWN_PTERANODON: Coat = coat(
    "dawn pteranodon",
    [
        [0.700, 0.400, 0.420],
        [0.200, 0.080, 0.330],
        [0.960, 0.840, 0.760],
        [0.900, 0.440, 0.300],
        [0.200, 0.080, 0.160],
    ],
    SAILOR,
);
