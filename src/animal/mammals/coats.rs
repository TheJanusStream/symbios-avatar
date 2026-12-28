//! The coats of the wild mammals.

use super::super::coat::{Coat, Ink, Place, Stroke};

const fn on(place: Place, ink: Ink, much: f32) -> Stroke {
    Stroke { place, ink, much }
}

/// Nearly black, warm: the skin of a dark nose.
const NOSE: [f32; 3] = [0.016, 0.014, 0.014];
/// A nose with the blood showing through it.
const PINK: [f32; 3] = [0.420, 0.180, 0.150];
/// And one between the two.
const DUSKY: [f32; 3] = [0.130, 0.062, 0.050];

/// A hare's and a wild rabbit's marks, but for the ears.
const HARE: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.22),
    on(Place::Ticks, Ink::Dark, 0.50),
    on(Place::Neck, Ink::Warm, 0.45),
    on(Place::Bib, Ink::Warm, 0.40),
    on(Place::Socks(0.45), Ink::Warm, 0.45),
    on(Place::Below, Ink::Light, 0.95),
    on(Place::Cheeks, Ink::Light, 0.35),
    on(Place::Rims, Ink::Light, 0.14),
    on(Place::EarsWithin, Ink::Warm, 0.45),
    on(Place::EarTips(0.80), Ink::Dark, 1.0),
    on(Place::TailFrom(0.0), Ink::Light, 1.0),
    on(Place::TailTop, Ink::Dark, 0.95),
];

/// The brown hare's.
pub const BROWN_HARE: Coat = Coat {
    name: "brown hare",
    inks: [
        [0.300, 0.185, 0.092],
        [0.026, 0.017, 0.012],
        [0.800, 0.740, 0.620],
        [0.400, 0.195, 0.075],
        DUSKY,
    ],
    strokes: HARE,
};

/// The mountain hare's in winter: white but for the tips of its ears.
pub const SNOW_HARE: Coat = Coat {
    name: "snow hare",
    inks: [
        [0.800, 0.785, 0.750],
        [0.022, 0.018, 0.016],
        [0.880, 0.875, 0.860],
        [0.620, 0.540, 0.440],
        DUSKY,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.16),
        on(Place::Bridge, Ink::Warm, 0.25),
        on(Place::Below, Ink::Light, 0.90),
        on(Place::EarTips(0.80), Ink::Dark, 1.0),
    ],
};

/// The wild rabbit's.
pub const WILD_RABBIT: Coat = Coat {
    name: "wild rabbit",
    inks: [
        [0.235, 0.172, 0.112],
        [0.030, 0.023, 0.018],
        [0.780, 0.735, 0.650],
        [0.330, 0.165, 0.072],
        DUSKY,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.20),
        on(Place::Ticks, Ink::Dark, 0.50),
        on(Place::Crest(0.07), Ink::Warm, 0.65),
        on(Place::Below, Ink::Light, 0.95),
        on(Place::Cheeks, Ink::Light, 0.40),
        on(Place::Rims, Ink::Light, 0.14),
        on(Place::EarsWithin, Ink::Light, 0.35),
        on(Place::EarTips(0.90), Ink::Dark, 0.55),
        on(Place::TailFrom(0.0), Ink::Light, 1.0),
        on(Place::TailTop, Ink::Dark, 0.80),
    ],
};

/// The Dutch rabbit's: black, with a white face, white shoulders and white
/// hind feet.
pub const DUTCH_RABBIT: Coat = Coat {
    name: "dutch rabbit",
    inks: [
        [0.024, 0.021, 0.021],
        [0.012, 0.011, 0.011],
        [0.850, 0.835, 0.800],
        [0.070, 0.055, 0.045],
        PINK,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.20),
        on(Place::Yoke, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Collar, Ink::Light, 1.0),
        on(Place::Blaze(0.075), Ink::Light, 1.0),
        on(Place::Snout(0.70), Ink::Light, 1.0),
        on(Place::Hindlegs(0.20), Ink::Light, 1.0),
    ],
};

/// The white rabbit's, with red eyes.
pub const WHITE_RABBIT: Coat = Coat {
    name: "white rabbit",
    inks: [
        [0.840, 0.825, 0.790],
        [0.560, 0.500, 0.440],
        [0.900, 0.895, 0.880],
        [0.760, 0.690, 0.600],
        PINK,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.15),
        on(Place::Below, Ink::Light, 0.90),
        on(Place::EarsWithin, Ink::Leather, 0.45),
    ],
};

const SQUIRREL: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.16),
    on(Place::Ticks, Ink::Dark, 0.32),
    on(Place::Flank, Ink::Warm, 0.40),
    on(Place::Socks(0.36), Ink::Warm, 0.60),
    on(Place::Below, Ink::Light, 1.0),
    on(Place::Bib, Ink::Light, 1.0),
    on(Place::Cheeks, Ink::Light, 0.40),
    on(Place::Rims, Ink::Light, 0.14),
    on(Place::Ears, Ink::Warm, 0.35),
];

/// The red squirrel's.
pub const RED_SQUIRREL: Coat = Coat {
    name: "red squirrel",
    inks: [
        [0.250, 0.062, 0.017],
        [0.050, 0.020, 0.010],
        [0.820, 0.770, 0.680],
        [0.350, 0.105, 0.028],
        NOSE,
    ],
    strokes: SQUIRREL,
};

/// The grey squirrel's.
pub const GREY_SQUIRREL: Coat = Coat {
    name: "grey squirrel",
    inks: [
        [0.215, 0.200, 0.180],
        [0.035, 0.031, 0.028],
        [0.800, 0.785, 0.750],
        [0.300, 0.190, 0.105],
        NOSE,
    ],
    strokes: SQUIRREL,
};

/// The black squirrel's.
pub const BLACK_SQUIRREL: Coat = Coat {
    name: "black squirrel",
    inks: [
        [0.026, 0.020, 0.018],
        [0.010, 0.009, 0.009],
        [0.075, 0.050, 0.036],
        [0.055, 0.034, 0.024],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.40),
        on(Place::Below, Ink::Light, 0.80),
        on(Place::Rims, Ink::Light, 0.60),
    ],
};

/// A mouse's: whatever its colours, its tail, its feet and its ears are bare.
const MOUSE: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.22),
    on(Place::Ticks, Ink::Dark, 0.30),
    on(Place::Flank, Ink::Warm, 0.45),
    on(Place::Below, Ink::Light, 1.0),
    on(Place::Cheeks, Ink::Light, 0.55),
    on(Place::Socks(0.12), Ink::Leather, 0.60),
    on(Place::Ears, Ink::Leather, 0.55),
    on(Place::EarsWithin, Ink::Leather, 0.80),
    on(Place::TailFrom(0.0), Ink::Leather, 0.85),
];

/// The wood mouse's.
pub const WOOD_MOUSE: Coat = Coat {
    name: "wood mouse",
    inks: [
        [0.300, 0.165, 0.076],
        [0.052, 0.034, 0.024],
        [0.800, 0.765, 0.700],
        [0.420, 0.220, 0.090],
        [0.400, 0.205, 0.165],
    ],
    strokes: MOUSE,
};

/// The house mouse's.
pub const GREY_MOUSE: Coat = Coat {
    name: "grey mouse",
    inks: [
        [0.180, 0.165, 0.150],
        [0.052, 0.047, 0.043],
        [0.470, 0.440, 0.400],
        [0.230, 0.190, 0.155],
        [0.380, 0.210, 0.180],
    ],
    strokes: MOUSE,
};

/// The white mouse's, with red eyes.
pub const WHITE_MOUSE: Coat = Coat {
    name: "white mouse",
    inks: [
        [0.850, 0.835, 0.805],
        [0.620, 0.570, 0.520],
        [0.900, 0.895, 0.880],
        [0.780, 0.720, 0.650],
        [0.560, 0.290, 0.250],
    ],
    strokes: MOUSE,
};

const OTTER: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.30),
    on(Place::Ticks, Ink::Dark, 0.25),
    on(Place::Under, Ink::Light, 0.55),
    on(Place::Bib, Ink::Light, 0.70),
    on(Place::Cheeks, Ink::Light, 0.95),
    on(Place::Snout(0.70), Ink::Light, 0.40),
];

/// The river otter's.
pub const RIVER_OTTER: Coat = Coat {
    name: "river otter",
    inks: [
        [0.125, 0.066, 0.034],
        [0.045, 0.024, 0.015],
        [0.470, 0.350, 0.230],
        [0.200, 0.110, 0.055],
        NOSE,
    ],
    strokes: OTTER,
};

/// A dark otter's, silver round the face: a sea otter's.
pub const SILVER_OTTER: Coat = Coat {
    name: "silver otter",
    inks: [
        [0.060, 0.038, 0.028],
        [0.022, 0.015, 0.012],
        [0.530, 0.470, 0.390],
        [0.120, 0.078, 0.052],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.40),
        on(Place::Hood, Ink::Light, 0.85),
        on(Place::Bib, Ink::Light, 0.60),
    ],
};

const MARTEN: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.20),
    on(Place::Ticks, Ink::Dark, 0.30),
    on(Place::Socks(0.42), Ink::Dark, 0.85),
    on(Place::TailFrom(0.15), Ink::Dark, 0.60),
    on(Place::Bib, Ink::Light, 1.0),
    on(Place::EarsWithin, Ink::Light, 0.65),
    on(Place::EarTips(0.72), Ink::Light, 0.90),
];

/// The pine marten's, with its yellow bib.
pub const PINE_MARTEN: Coat = Coat {
    name: "pine marten",
    inks: [
        [0.140, 0.062, 0.026],
        [0.034, 0.017, 0.010],
        [0.820, 0.590, 0.250],
        [0.230, 0.115, 0.050],
        NOSE,
    ],
    strokes: MARTEN,
};

/// The sable's: nearly black, the face paler.
pub const SABLE: Coat = Coat {
    name: "sable",
    inks: [
        [0.060, 0.033, 0.020],
        [0.018, 0.011, 0.009],
        [0.340, 0.240, 0.155],
        [0.150, 0.092, 0.056],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Hood, Ink::Light, 0.50),
        on(Place::Bib, Ink::Light, 0.55),
        on(Place::Socks(0.42), Ink::Dark, 0.85),
        on(Place::TailFrom(0.25), Ink::Dark, 0.75),
        on(Place::EarTips(0.65), Ink::Light, 0.70),
    ],
};

/// The weasel's: russet over white.
pub const WEASEL: Coat = Coat {
    name: "russet weasel",
    inks: [
        [0.255, 0.092, 0.030],
        [0.024, 0.015, 0.011],
        [0.850, 0.800, 0.700],
        [0.320, 0.135, 0.048],
        DUSKY,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Below, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Cheeks, Ink::Light, 0.90),
    ],
};

/// The stoat's: a weasel's with a black tip to the tail.
pub const STOAT: Coat = Coat {
    name: "stoat",
    inks: [
        [0.270, 0.112, 0.044],
        [0.016, 0.013, 0.012],
        [0.830, 0.745, 0.560],
        [0.350, 0.160, 0.066],
        DUSKY,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Below, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Cheeks, Ink::Light, 0.90),
        on(Place::TailFrom(0.62), Ink::Dark, 1.0),
    ],
};

/// The ermine's: the stoat's in winter.
pub const ERMINE: Coat = Coat {
    name: "ermine",
    inks: [
        [0.850, 0.830, 0.780],
        [0.016, 0.013, 0.012],
        [0.900, 0.890, 0.870],
        [0.720, 0.620, 0.440],
        DUSKY,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.10),
        on(Place::Below, Ink::Light, 0.80),
        on(Place::TailFrom(0.62), Ink::Dark, 1.0),
    ],
};

/// A badger's: dark below and light above, and the striped face.
const BADGER: &[Stroke] = &[
    on(Place::Ticks, Ink::Dark, 0.60),
    on(Place::Under, Ink::Dark, 1.0),
    on(Place::Bib, Ink::Dark, 1.0),
    on(Place::Neck, Ink::Dark, 0.25),
    on(Place::Socks(0.44), Ink::Dark, 1.0),
    on(Place::Hood, Ink::Light, 1.0),
    on(Place::EyeStripes, Ink::Dark, 1.0),
    on(Place::EarTips(0.62), Ink::Light, 1.0),
    on(Place::TailFrom(0.30), Ink::Light, 0.60),
];

/// The badger's.
pub const GREY_BADGER: Coat = Coat {
    name: "grey badger",
    inks: [
        [0.330, 0.310, 0.275],
        [0.020, 0.018, 0.018],
        [0.830, 0.810, 0.760],
        [0.300, 0.240, 0.170],
        NOSE,
    ],
    strokes: BADGER,
};

/// The badger's that some are born with: russet for black.
pub const RED_BADGER: Coat = Coat {
    name: "red badger",
    inks: [
        [0.520, 0.360, 0.215],
        [0.185, 0.064, 0.024],
        [0.850, 0.800, 0.700],
        [0.480, 0.300, 0.160],
        LIVER,
    ],
    strokes: BADGER,
};

/// The nose of a brown animal.
const LIVER: [f32; 3] = [0.085, 0.040, 0.028];

const RACCOON: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.30),
    on(Place::Ticks, Ink::Dark, 0.65),
    on(Place::Under, Ink::Light, 0.45),
    on(Place::Cheeks, Ink::Light, 0.70),
    on(Place::Snout(0.62), Ink::Light, 1.0),
    on(Place::Brows, Ink::Light, 1.0),
    on(Place::Blaze(0.030), Ink::Dark, 0.75),
    on(Place::Bandit, Ink::Dark, 1.0),
    on(Place::EarTips(0.60), Ink::Light, 0.95),
    on(Place::EarsWithin, Ink::Light, 0.60),
    on(Place::Socks(0.14), Ink::Dark, 0.45),
    on(Place::TailFrom(0.0), Ink::Warm, 0.85),
    on(Place::Rings(5.0), Ink::Dark, 1.0),
];

/// The raccoon's.
pub const GREY_RACCOON: Coat = Coat {
    name: "grey raccoon",
    inks: [
        [0.260, 0.225, 0.180],
        [0.022, 0.019, 0.018],
        [0.780, 0.745, 0.680],
        [0.390, 0.310, 0.220],
        NOSE,
    ],
    strokes: RACCOON,
};

/// A fair raccoon's: russet where the other is black.
pub const RED_RACCOON: Coat = Coat {
    name: "red raccoon",
    inks: [
        [0.430, 0.225, 0.095],
        [0.105, 0.038, 0.018],
        [0.830, 0.760, 0.640],
        [0.560, 0.340, 0.165],
        LIVER,
    ],
    strokes: RACCOON,
};

/// A hedgehog's hair and face: what its quills are is their own.
const HEDGEHOG: &[Stroke] = &[
    on(Place::Ticks, Ink::Warm, 0.35),
    on(Place::Back, Ink::Dark, 0.85),
    on(Place::Bib, Ink::Light, 0.35),
    on(Place::Bridge, Ink::Dark, 0.45),
    on(Place::Rims, Ink::Dark, 0.55),
    on(Place::Socks(0.16), Ink::Dark, 0.55),
];

/// The hedgehog's.
pub const BROWN_HEDGEHOG: Coat = Coat {
    name: "brown hedgehog",
    inks: [
        [0.300, 0.205, 0.120],
        [0.042, 0.027, 0.019],
        [0.700, 0.590, 0.430],
        [0.400, 0.280, 0.165],
        NOSE,
    ],
    strokes: HEDGEHOG,
};

/// A white hedgehog's.
pub const WHITE_HEDGEHOG: Coat = Coat {
    name: "white hedgehog",
    inks: [
        [0.760, 0.690, 0.580],
        [0.480, 0.350, 0.225],
        [0.880, 0.850, 0.780],
        [0.660, 0.560, 0.430],
        PINK,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Rims, Ink::Warm, 0.40),
    ],
};

/// A beaver's: the tail is bare and dark.
const BEAVER: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.20),
    on(Place::Ticks, Ink::Dark, 0.35),
    on(Place::Cheeks, Ink::Warm, 0.55),
    on(Place::Under, Ink::Warm, 0.30),
    on(Place::Socks(0.12), Ink::Leather, 0.75),
    on(Place::Ears, Ink::Dark, 0.80),
    on(Place::TailFrom(0.10), Ink::Leather, 1.0),
];

/// The beaver's.
pub const BROWN_BEAVER: Coat = Coat {
    name: "brown beaver",
    inks: [
        [0.180, 0.080, 0.032],
        [0.048, 0.022, 0.012],
        [0.500, 0.330, 0.180],
        [0.300, 0.155, 0.068],
        [0.036, 0.031, 0.030],
    ],
    strokes: BEAVER,
};

/// A black beaver's.
pub const BLACK_BEAVER: Coat = Coat {
    name: "black beaver",
    inks: [
        [0.040, 0.027, 0.021],
        [0.014, 0.011, 0.010],
        [0.190, 0.130, 0.085],
        [0.110, 0.068, 0.040],
        [0.026, 0.023, 0.023],
    ],
    strokes: BEAVER,
};

/// Bare grey skin in folds.
const BARE: &[Stroke] = &[
    on(Place::Back, Ink::Light, 0.18),
    on(Place::Under, Ink::Dark, 0.22),
    on(Place::Folds, Ink::Dark, 0.50),
    on(Place::Rims, Ink::Dark, 0.35),
    on(Place::EarsWithin, Ink::Warm, 0.40),
    on(Place::Socks(0.10), Ink::Dark, 0.25),
];

/// The grey elephant's.
pub const GREY_ELEPHANT: Coat = Coat {
    name: "grey elephant",
    inks: [
        [0.168, 0.150, 0.134],
        [0.062, 0.053, 0.046],
        [0.270, 0.240, 0.205],
        [0.330, 0.200, 0.160],
        [0.085, 0.066, 0.056],
    ],
    strokes: BARE,
};

/// An elephant's that has bathed in red dust.
pub const RED_ELEPHANT: Coat = Coat {
    name: "red elephant",
    inks: [
        [0.232, 0.146, 0.100],
        [0.085, 0.052, 0.036],
        [0.350, 0.236, 0.165],
        [0.350, 0.200, 0.150],
        [0.098, 0.063, 0.049],
    ],
    strokes: BARE,
};

/// The white elephant's.
pub const WHITE_ELEPHANT: Coat = Coat {
    name: "white elephant",
    inks: [
        [0.600, 0.500, 0.430],
        [0.330, 0.240, 0.195],
        [0.720, 0.640, 0.570],
        [0.640, 0.390, 0.320],
        [0.360, 0.220, 0.185],
    ],
    strokes: BARE,
};

/// The rhinoceros's.
pub const GREY_RHINO: Coat = Coat {
    name: "grey rhinoceros",
    inks: [
        [0.205, 0.188, 0.166],
        [0.076, 0.067, 0.058],
        [0.330, 0.300, 0.255],
        [0.300, 0.215, 0.170],
        [0.090, 0.074, 0.064],
    ],
    strokes: BARE,
};

/// A rhinoceros's that comes out of the mud.
pub const BROWN_RHINO: Coat = Coat {
    name: "brown rhinoceros",
    inks: [
        [0.150, 0.098, 0.064],
        [0.055, 0.037, 0.026],
        [0.265, 0.180, 0.115],
        [0.230, 0.140, 0.090],
        [0.066, 0.048, 0.039],
    ],
    strokes: BARE,
};

const HIPPO: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.35),
    on(Place::Below, Ink::Warm, 0.80),
    on(Place::Bib, Ink::Warm, 0.35),
    on(Place::Cheeks, Ink::Warm, 0.75),
    on(Place::Snout(0.82), Ink::Warm, 0.22),
    on(Place::Folds, Ink::Dark, 0.28),
    on(Place::Rims, Ink::Warm, 0.85),
    on(Place::EarsWithin, Ink::Warm, 0.80),
];

/// The hippopotamus's: slate over rose.
pub const SLATE_HIPPO: Coat = Coat {
    name: "slate hippopotamus",
    inks: [
        [0.140, 0.108, 0.108],
        [0.055, 0.044, 0.046],
        [0.300, 0.235, 0.220],
        [0.480, 0.250, 0.205],
        [0.150, 0.082, 0.076],
    ],
    strokes: HIPPO,
};

/// A hippopotamus's that is rose nearly all over.
pub const ROSE_HIPPO: Coat = Coat {
    name: "rose hippopotamus",
    inks: [
        [0.420, 0.225, 0.195],
        [0.170, 0.088, 0.082],
        [0.560, 0.360, 0.310],
        [0.640, 0.355, 0.300],
        [0.260, 0.125, 0.110],
    ],
    strokes: HIPPO,
};

const CAMEL: &[Stroke] = &[
    on(Place::Ticks, Ink::Warm, 0.30),
    on(Place::Back, Ink::Dark, 0.28),
    on(Place::Crest(0.05), Ink::Dark, 0.45),
    on(Place::Under, Ink::Light, 0.35),
    on(Place::Socks(0.46), Ink::Light, 0.45),
    on(Place::Cheeks, Ink::Light, 0.40),
    on(Place::Rims, Ink::Dark, 0.35),
    on(Place::TailFrom(0.62), Ink::Dark, 0.75),
];

/// The camel's.
pub const SAND_CAMEL: Coat = Coat {
    name: "sand camel",
    inks: [
        [0.470, 0.268, 0.118],
        [0.180, 0.088, 0.036],
        [0.680, 0.500, 0.300],
        [0.560, 0.330, 0.150],
        [0.120, 0.072, 0.052],
    ],
    strokes: CAMEL,
};

/// A white camel's.
pub const WHITE_CAMEL: Coat = Coat {
    name: "white camel",
    inks: [
        [0.760, 0.670, 0.530],
        [0.560, 0.430, 0.290],
        [0.850, 0.800, 0.700],
        [0.700, 0.570, 0.400],
        [0.240, 0.150, 0.115],
    ],
    strokes: CAMEL,
};

/// A dark camel's.
pub const BROWN_CAMEL: Coat = Coat {
    name: "brown camel",
    inks: [
        [0.140, 0.068, 0.032],
        [0.045, 0.024, 0.015],
        [0.260, 0.150, 0.080],
        [0.200, 0.104, 0.050],
        [0.050, 0.034, 0.028],
    ],
    strokes: CAMEL,
};

/// A white llama's.
pub const WHITE_LLAMA: Coat = Coat {
    name: "white llama",
    inks: [
        [0.800, 0.750, 0.660],
        [0.560, 0.450, 0.330],
        [0.870, 0.850, 0.800],
        [0.700, 0.590, 0.450],
        [0.130, 0.090, 0.076],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.22),
        on(Place::Back, Ink::Warm, 0.20),
        on(Place::Bridge, Ink::Dark, 0.30),
    ],
};

/// A brown llama's, its face and its legs dark.
pub const BROWN_LLAMA: Coat = Coat {
    name: "brown llama",
    inks: [
        [0.290, 0.140, 0.060],
        [0.036, 0.022, 0.016],
        [0.620, 0.450, 0.280],
        [0.390, 0.205, 0.095],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Under, Ink::Light, 0.35),
        on(Place::Socks(0.40), Ink::Dark, 0.85),
        on(Place::Snout(0.35), Ink::Dark, 0.80),
        on(Place::Mask, Ink::Dark, 0.50),
        on(Place::Ears, Ink::Dark, 0.70),
    ],
};

/// A llama's of brown and white.
pub const PIED_LLAMA: Coat = Coat {
    name: "pied llama",
    inks: [
        [0.800, 0.750, 0.660],
        [0.105, 0.050, 0.026],
        [0.860, 0.830, 0.770],
        [0.300, 0.150, 0.066],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.10),
        on(Place::Pied(0.42), Ink::Warm, 1.0),
        on(Place::Hood, Ink::Warm, 0.92),
        on(Place::Snout(0.55), Ink::Dark, 0.75),
        on(Place::Ears, Ink::Dark, 0.60),
    ],
};

/// A giraffe's: a net of light lines over chestnut.
const GIRAFFE: &[Stroke] = &[
    on(Place::Tiles, Ink::Dark, 1.0),
    on(Place::Below, Ink::Light, 0.75),
    on(Place::Socks(0.24), Ink::Light, 0.70),
    on(Place::Mask, Ink::Warm, 0.55),
    on(Place::Bridge, Ink::Warm, 0.35),
    on(Place::Rims, Ink::Leather, 0.55),
    on(Place::EarsWithin, Ink::Light, 0.60),
    on(Place::Crest(0.028), Ink::Warm, 1.0),
    on(Place::TailFrom(0.70), Ink::Leather, 1.0),
];

/// The giraffe's.
pub const CHESTNUT_GIRAFFE: Coat = Coat {
    name: "chestnut giraffe",
    inks: [
        [0.740, 0.555, 0.315],
        [0.285, 0.095, 0.026],
        [0.830, 0.730, 0.560],
        [0.380, 0.175, 0.062],
        [0.060, 0.036, 0.028],
    ],
    strokes: GIRAFFE,
};

/// A dark giraffe's.
pub const DARK_GIRAFFE: Coat = Coat {
    name: "dark giraffe",
    inks: [
        [0.620, 0.420, 0.205],
        [0.085, 0.036, 0.016],
        [0.740, 0.590, 0.390],
        [0.190, 0.085, 0.036],
        [0.036, 0.024, 0.020],
    ],
    strokes: GIRAFFE,
};

/// The moose's: nearly black on pale legs.
pub const BROWN_MOOSE: Coat = Coat {
    name: "brown moose",
    inks: [
        [0.080, 0.043, 0.026],
        [0.024, 0.016, 0.013],
        [0.360, 0.270, 0.190],
        [0.150, 0.086, 0.050],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Yoke, Ink::Dark, 0.35),
        on(Place::Flank, Ink::Dark, 0.45),
        on(Place::Socks(0.50), Ink::Light, 0.75),
        on(Place::Snout(0.70), Ink::Warm, 0.55),
        on(Place::EarsWithin, Ink::Light, 0.60),
    ],
};

/// The white moose's of the far north.
pub const WHITE_MOOSE: Coat = Coat {
    name: "white moose",
    inks: [
        [0.740, 0.680, 0.570],
        [0.480, 0.380, 0.270],
        [0.840, 0.810, 0.750],
        [0.620, 0.510, 0.370],
        [0.220, 0.130, 0.105],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Yoke, Ink::Warm, 0.25),
        on(Place::Socks(0.50), Ink::Light, 0.75),
    ],
};

const BISON: &[Stroke] = &[
    on(Place::Ticks, Ink::Warm, 0.30),
    on(Place::Belt(0.05), Ink::Warm, 0.45),
    on(Place::Yoke, Ink::Dark, 0.60),
    on(Place::Neck, Ink::Dark, 0.75),
    on(Place::Hood, Ink::Dark, 0.92),
    on(Place::Socks(0.50), Ink::Dark, 0.85),
    on(Place::TailFrom(0.60), Ink::Dark, 0.95),
];

/// The bison's.
pub const BROWN_BISON: Coat = Coat {
    name: "brown bison",
    inks: [
        [0.165, 0.076, 0.032],
        [0.030, 0.017, 0.012],
        [0.420, 0.270, 0.145],
        [0.270, 0.140, 0.060],
        NOSE,
    ],
    strokes: BISON,
};

/// The white bison's.
pub const WHITE_BISON: Coat = Coat {
    name: "white bison",
    inks: [
        [0.780, 0.710, 0.590],
        [0.540, 0.430, 0.310],
        [0.860, 0.830, 0.770],
        [0.690, 0.570, 0.410],
        [0.190, 0.120, 0.100],
    ],
    strokes: BISON,
};

const MAMMOTH: &[Stroke] = &[
    on(Place::Ticks, Ink::Warm, 0.40),
    on(Place::Back, Ink::Dark, 0.35),
    on(Place::Crest(0.10), Ink::Dark, 0.60),
    on(Place::Under, Ink::Dark, 0.45),
    on(Place::Mask, Ink::Dark, 0.40),
    on(Place::Socks(0.14), Ink::Dark, 0.60),
];

/// The mammoth's: russet.
pub const RUSSET_MAMMOTH: Coat = Coat {
    name: "russet mammoth",
    inks: [
        [0.215, 0.088, 0.032],
        [0.060, 0.028, 0.015],
        [0.420, 0.220, 0.095],
        [0.340, 0.155, 0.056],
        [0.050, 0.034, 0.028],
    ],
    strokes: MAMMOTH,
};

/// A black mammoth's.
pub const BLACK_MAMMOTH: Coat = Coat {
    name: "black mammoth",
    inks: [
        [0.046, 0.029, 0.021],
        [0.017, 0.012, 0.010],
        [0.120, 0.072, 0.045],
        [0.090, 0.052, 0.031],
        [0.028, 0.022, 0.020],
    ],
    strokes: MAMMOTH,
};

/// The sabre-toothed cat's: sand with soft spots.
pub const SABRE_TOOTH: Coat = Coat {
    name: "sabre-tooth",
    inks: [
        [0.400, 0.250, 0.125],
        [0.110, 0.055, 0.026],
        [0.740, 0.630, 0.470],
        [0.480, 0.300, 0.140],
        [0.050, 0.030, 0.026],
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.30),
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Spots, Ink::Dark, 0.50),
        on(Place::Below, Ink::Light, 0.80),
        on(Place::Cheeks, Ink::Light, 0.80),
        on(Place::Rims, Ink::Light, 0.60),
        on(Place::Ears, Ink::Dark, 0.70),
        on(Place::TailFrom(0.70), Ink::Dark, 0.80),
    ],
};

/// The manticore's: blood red with a black mane.
pub const MANTICORE: Coat = Coat {
    name: "manticore",
    inks: [
        [0.300, 0.048, 0.022],
        [0.028, 0.012, 0.010],
        [0.520, 0.200, 0.095],
        [0.400, 0.085, 0.030],
        [0.022, 0.014, 0.013],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Back, Ink::Dark, 0.30),
        on(Place::Below, Ink::Light, 0.45),
        on(Place::Socks(0.26), Ink::Dark, 0.75),
        on(Place::Mane, Ink::Dark, 0.90),
        // Its mane is shot through with the red of the rest.
        on(Place::Ticks, Ink::Ground, 0.55),
        on(Place::Rims, Ink::Dark, 0.60),
        on(Place::TailFrom(0.0), Ink::Dark, 0.55),
    ],
};

/// A qilin's: scales with a light rim, a pale belly and dark legs.
const QILIN: &[Stroke] = &[
    on(Place::Mail, Ink::Warm, 0.80),
    on(Place::Socks(0.17), Ink::Dark, 1.0),
    on(Place::Back, Ink::Dark, 0.55),
    on(Place::Under, Ink::Light, 0.80),
    on(Place::Bib, Ink::Light, 0.85),
    on(Place::Bridge, Ink::Light, 0.45),
    on(Place::Cheeks, Ink::Light, 0.55),
    on(Place::Rims, Ink::Warm, 0.70),
];

/// The jade qilin's.
pub const JADE_QILIN: Coat = Coat {
    name: "jade qilin",
    inks: [
        [0.040, 0.230, 0.165],
        [0.012, 0.080, 0.075],
        [0.690, 0.700, 0.480],
        [0.760, 0.560, 0.190],
        [0.060, 0.050, 0.040],
    ],
    strokes: QILIN,
};

/// The crimson qilin's.
pub const CRIMSON_QILIN: Coat = Coat {
    name: "crimson qilin",
    inks: [
        [0.360, 0.036, 0.022],
        [0.110, 0.012, 0.014],
        [0.830, 0.620, 0.330],
        [0.860, 0.560, 0.150],
        [0.060, 0.034, 0.028],
    ],
    strokes: QILIN,
};
