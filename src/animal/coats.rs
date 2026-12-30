//! The coats there are. Each was drawn for one species and lies on any other as
//! well: see [`super::coat`].

use super::bird::coats as feathers;
use super::bug::coats as bugs;
use super::coat::{Coat, Ink, Place, Stroke};
use super::mammals::coats as mammals;
use super::scaled::coats as scales;
use super::scaled::dino::coats as dino;
use super::species::{self, Species};
use super::webbed;

const fn on(place: Place, ink: Ink, much: f32) -> Stroke {
    Stroke { place, ink, much }
}

/// Nearly black, warm: the skin of a dark nose.
const NOSE: [f32; 3] = [0.016, 0.014, 0.014];
/// The nose of a brown dog.
const LIVER: [f32; 3] = [0.085, 0.040, 0.028];

/// A wolf's marks, whatever its colours.
const WILD: &[Stroke] = &[
    on(Place::Saddle(0.76), Ink::Dark, 0.42),
    on(Place::Back, Ink::Dark, 0.50),
    on(Place::Ticks, Ink::Dark, 0.30),
    on(Place::Under, Ink::Light, 0.90),
    on(Place::Bib, Ink::Light, 0.35),
    on(Place::Socks(0.40), Ink::Light, 0.55),
    on(Place::Mask, Ink::Dark, 0.62),
    on(Place::Bridge, Ink::Warm, 0.45),
    on(Place::Cheeks, Ink::Light, 0.95),
    on(Place::Brows, Ink::Light, 0.35),
    on(Place::Rims, Ink::Dark, 0.55),
    on(Place::Ears, Ink::Warm, 0.60),
    on(Place::EarsWithin, Ink::Light, 0.60),
    on(Place::TailTop, Ink::Dark, 0.45),
    on(Place::TailFrom(0.84), Ink::Dark, 0.92),
];

/// The grey wolf's.
pub const GREY_WOLF: Coat = Coat {
    name: "grey wolf",
    inks: [
        [0.235, 0.185, 0.135],
        [0.050, 0.044, 0.040],
        [0.600, 0.550, 0.470],
        [0.270, 0.180, 0.110],
        NOSE,
    ],
    strokes: WILD,
};

/// The black wolf's.
pub const BLACK_WOLF: Coat = Coat {
    name: "black wolf",
    inks: [
        [0.034, 0.030, 0.029],
        [0.012, 0.011, 0.011],
        [0.120, 0.105, 0.095],
        [0.060, 0.046, 0.038],
        NOSE,
    ],
    strokes: WILD,
};

/// The white wolf's of the north.
pub const WHITE_WOLF: Coat = Coat {
    name: "white wolf",
    inks: [
        [0.700, 0.660, 0.580],
        [0.430, 0.385, 0.320],
        [0.830, 0.810, 0.760],
        [0.600, 0.510, 0.400],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.22),
        on(Place::Ticks, Ink::Dark, 0.12),
        on(Place::Under, Ink::Light, 0.90),
        on(Place::Cheeks, Ink::Light, 0.90),
        on(Place::Mask, Ink::Dark, 0.18),
        on(Place::Bridge, Ink::Warm, 0.18),
        on(Place::Ears, Ink::Warm, 0.35),
        on(Place::TailTop, Ink::Dark, 0.15),
    ],
};

/// The timber wolf's, brown over cream.
pub const BROWN_WOLF: Coat = Coat {
    name: "brown wolf",
    inks: [
        [0.260, 0.135, 0.062],
        [0.055, 0.034, 0.024],
        [0.560, 0.420, 0.270],
        [0.330, 0.165, 0.070],
        NOSE,
    ],
    strokes: WILD,
};

/// The husky's: dark above, white below, a white face under a cap.
pub const HUSKY: Coat = Coat {
    name: "husky",
    inks: [
        [0.115, 0.115, 0.125],
        [0.026, 0.026, 0.030],
        [0.800, 0.790, 0.770],
        [0.260, 0.250, 0.250],
        NOSE,
    ],
    strokes: &[
        on(Place::Saddle(0.78), Ink::Dark, 0.55),
        on(Place::Back, Ink::Dark, 0.60),
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Under, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Socks(0.52), Ink::Light, 1.0),
        on(Place::Mask, Ink::Dark, 0.80),
        on(Place::Cheeks, Ink::Light, 1.0),
        on(Place::Muzzle, Ink::Light, 0.95),
        on(Place::Blaze(0.035), Ink::Light, 0.90),
        on(Place::Brows, Ink::Light, 0.95),
        on(Place::Ears, Ink::Dark, 0.80),
        on(Place::EarsWithin, Ink::Light, 0.85),
        on(Place::TailTop, Ink::Dark, 0.60),
        on(Place::TailFrom(0.88), Ink::Light, 0.80),
    ],
};

/// The red fox's.
pub const RED_FOX: Coat = Coat {
    name: "red fox",
    inks: [
        [0.330, 0.098, 0.022],
        [0.024, 0.019, 0.017],
        [0.720, 0.670, 0.600],
        [0.450, 0.185, 0.050],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Under, Ink::Light, 0.75),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Socks(0.36), Ink::Dark, 1.0),
        on(Place::Cheeks, Ink::Light, 1.0),
        on(Place::Rims, Ink::Dark, 0.45),
        on(Place::Ears, Ink::Dark, 0.95),
        on(Place::EarsWithin, Ink::Light, 0.75),
        on(Place::TailTop, Ink::Dark, 0.20),
        on(Place::TailFrom(0.80), Ink::Light, 1.0),
    ],
};

/// The silver fox's: black, frosted, with a white tip to its tail.
pub const SILVER_FOX: Coat = Coat {
    name: "silver fox",
    inks: [
        [0.030, 0.030, 0.034],
        [0.010, 0.010, 0.011],
        [0.780, 0.780, 0.780],
        [0.300, 0.300, 0.320],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.55),
        on(Place::Bib, Ink::Dark, 0.60),
        on(Place::Socks(0.42), Ink::Dark, 1.0),
        on(Place::Muzzle, Ink::Dark, 0.80),
        on(Place::Ears, Ink::Dark, 1.0),
        on(Place::TailFrom(0.82), Ink::Light, 1.0),
    ],
};

/// The arctic fox's in winter.
pub const ARCTIC_FOX: Coat = Coat {
    name: "arctic fox",
    inks: [
        [0.800, 0.800, 0.790],
        [0.540, 0.560, 0.590],
        [0.860, 0.860, 0.860],
        [0.700, 0.690, 0.660],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Dark, 0.10),
        on(Place::Under, Ink::Light, 0.70),
        on(Place::Ears, Ink::Warm, 0.40),
    ],
};

/// The golden retriever's.
pub const GOLDEN: Coat = Coat {
    name: "golden",
    inks: [
        [0.480, 0.240, 0.085],
        [0.300, 0.125, 0.036],
        [0.720, 0.480, 0.250],
        [0.560, 0.300, 0.110],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.30),
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Under, Ink::Light, 0.80),
        on(Place::Bib, Ink::Light, 0.45),
        on(Place::Cheeks, Ink::Light, 0.40),
        on(Place::Bridge, Ink::Light, 0.25),
        on(Place::Ears, Ink::Dark, 0.65),
        on(Place::Rims, Ink::Dark, 0.35),
    ],
};

/// One colour all over, a little lighter below.
const PLAIN: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.35),
    on(Place::Ticks, Ink::Warm, 0.25),
    on(Place::Under, Ink::Light, 0.45),
    on(Place::Cheeks, Ink::Light, 0.20),
    on(Place::Ears, Ink::Dark, 0.40),
];

/// Cream all over.
pub const CREAM: Coat = Coat {
    name: "cream",
    inks: [
        [0.700, 0.540, 0.360],
        [0.560, 0.390, 0.225],
        [0.820, 0.720, 0.570],
        [0.740, 0.590, 0.410],
        NOSE,
    ],
    strokes: PLAIN,
};

/// Black all over.
pub const BLACK: Coat = Coat {
    name: "black",
    inks: [
        [0.022, 0.020, 0.020],
        [0.010, 0.010, 0.010],
        [0.042, 0.036, 0.033],
        [0.050, 0.044, 0.042],
        NOSE,
    ],
    strokes: PLAIN,
};

/// Chocolate brown, with a brown nose.
pub const CHOCOLATE: Coat = Coat {
    name: "chocolate",
    inks: [
        [0.094, 0.040, 0.021],
        [0.048, 0.020, 0.012],
        [0.170, 0.082, 0.045],
        [0.140, 0.064, 0.034],
        LIVER,
    ],
    strokes: PLAIN,
};

/// The marks of a corgi and a collie: white legs, breast, muzzle and blaze.
const TRIMMED: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.35),
    on(Place::Ticks, Ink::Warm, 0.25),
    on(Place::Under, Ink::Light, 1.0),
    on(Place::Bib, Ink::Light, 1.0),
    on(Place::Socks(0.36), Ink::Light, 1.0),
    on(Place::Cheeks, Ink::Light, 0.55),
    on(Place::Muzzle, Ink::Light, 0.95),
    on(Place::Blaze(0.045), Ink::Light, 1.0),
    on(Place::EarsWithin, Ink::Light, 0.40),
    on(Place::TailFrom(0.86), Ink::Light, 0.90),
];

/// The red corgi's.
pub const RED_AND_WHITE: Coat = Coat {
    name: "red and white",
    inks: [
        [0.450, 0.185, 0.055],
        [0.270, 0.095, 0.026],
        [0.820, 0.790, 0.740],
        [0.540, 0.250, 0.085],
        NOSE,
    ],
    strokes: TRIMMED,
};

/// Black, tan and white.
pub const TRICOLOUR: Coat = Coat {
    name: "tricolour",
    inks: [
        [0.390, 0.150, 0.045],
        [0.016, 0.015, 0.016],
        [0.820, 0.800, 0.770],
        [0.420, 0.180, 0.060],
        NOSE,
    ],
    strokes: &[
        on(Place::Saddle(0.62), Ink::Dark, 1.0),
        on(Place::Back, Ink::Dark, 1.0),
        on(Place::Mask, Ink::Dark, 0.95),
        on(Place::Under, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Socks(0.36), Ink::Light, 1.0),
        on(Place::Brows, Ink::Warm, 1.0),
        on(Place::Muzzle, Ink::Light, 0.95),
        on(Place::Blaze(0.040), Ink::Light, 1.0),
        on(Place::Ears, Ink::Dark, 0.95),
        on(Place::TailTop, Ink::Dark, 0.95),
        on(Place::TailFrom(0.86), Ink::Light, 1.0),
    ],
};

/// Blue grey with dark patches, tan and white.
pub const MERLE: Coat = Coat {
    name: "blue merle",
    inks: [
        [0.215, 0.235, 0.275],
        [0.026, 0.026, 0.032],
        [0.820, 0.800, 0.770],
        [0.380, 0.160, 0.055],
        NOSE,
    ],
    strokes: &[
        on(Place::Patches(0.34), Ink::Dark, 0.92),
        on(Place::Ticks, Ink::Dark, 0.20),
        on(Place::Under, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Socks(0.36), Ink::Light, 1.0),
        on(Place::Brows, Ink::Warm, 0.90),
        on(Place::Cheeks, Ink::Warm, 0.60),
        on(Place::Muzzle, Ink::Light, 0.95),
        on(Place::Blaze(0.040), Ink::Light, 1.0),
        on(Place::TailFrom(0.86), Ink::Light, 1.0),
    ],
};

/// White with black spots.
pub const SPOTTED: Coat = Coat {
    name: "spotted",
    inks: [
        [0.790, 0.780, 0.760],
        [0.020, 0.019, 0.020],
        [0.820, 0.810, 0.790],
        [0.740, 0.720, 0.690],
        NOSE,
    ],
    strokes: &[
        on(Place::Ears, Ink::Dark, 0.75),
        on(Place::Spots, Ink::Dark, 0.96),
    ],
};

/// White with brown patches.
pub const PATCHED: Coat = Coat {
    name: "patched",
    inks: [
        [0.780, 0.760, 0.720],
        [0.150, 0.058, 0.026],
        [0.820, 0.800, 0.770],
        [0.700, 0.660, 0.600],
        NOSE,
    ],
    strokes: &[
        on(Place::Patches(0.42), Ink::Dark, 1.0),
        on(Place::Mask, Ink::Dark, 0.95),
        on(Place::Ears, Ink::Dark, 1.0),
        on(Place::Blaze(0.050), Ink::Light, 1.0),
        on(Place::Ticks, Ink::Dark, 0.06),
    ],
};

/// The hound's of the underworld: black, with embers under it.
pub const EMBER: Coat = Coat {
    name: "ember",
    inks: [
        [0.020, 0.015, 0.015],
        [0.007, 0.006, 0.007],
        [0.190, 0.040, 0.016],
        [0.300, 0.060, 0.016],
        [0.014, 0.010, 0.010],
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.80),
        on(Place::Under, Ink::Light, 0.60),
        on(Place::Bib, Ink::Light, 0.45),
        on(Place::Ticks, Ink::Warm, 0.16),
        on(Place::Brows, Ink::Warm, 0.95),
        on(Place::Cheeks, Ink::Warm, 0.35),
        on(Place::Socks(0.24), Ink::Warm, 0.40),
        on(Place::EarsWithin, Ink::Warm, 0.80),
    ],
};

/// The nine-tailed fox's: white, its ends dipped in vermilion.
pub const SPIRIT_FOX: Coat = Coat {
    name: "spirit fox",
    inks: [
        [0.810, 0.780, 0.730],
        [0.460, 0.042, 0.018],
        [0.870, 0.860, 0.840],
        [0.720, 0.420, 0.240],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.12),
        on(Place::Under, Ink::Light, 0.80),
        on(Place::Bib, Ink::Light, 0.90),
        on(Place::Brows, Ink::Dark, 0.95),
        on(Place::Rims, Ink::Dark, 0.80),
        on(Place::Ears, Ink::Dark, 0.55),
        on(Place::EarsWithin, Ink::Dark, 0.40),
        on(Place::Socks(0.20), Ink::Dark, 0.75),
        on(Place::TailFrom(0.72), Ink::Dark, 0.95),
    ],
};

/// A dark nose of the great cats, warmer than a dog's: it stands in for black
/// on the tips of their ears and tails as well.
const SOOT: [f32; 3] = [0.034, 0.022, 0.019];
/// A cat's pink nose.
const PINK: [f32; 3] = [0.420, 0.170, 0.140];

/// A lion's marks, whatever its colours: hardly any.
const TAWNY: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.22),
    on(Place::Ticks, Ink::Warm, 0.30),
    on(Place::Below, Ink::Light, 0.85),
    on(Place::Bib, Ink::Light, 0.25),
    on(Place::Cheeks, Ink::Light, 0.55),
    on(Place::Bridge, Ink::Warm, 0.40),
    on(Place::Rims, Ink::Light, 0.55),
    on(Place::Ears, Ink::Leather, 0.80),
    on(Place::EarsWithin, Ink::Light, 0.75),
    on(Place::TailFrom(0.88), Ink::Leather, 0.95),
    on(Place::Mane, Ink::Dark, 0.92),
];

/// The lion's.
pub const LION: Coat = Coat {
    name: "tawny",
    inks: [
        [0.410, 0.240, 0.105],
        [0.165, 0.076, 0.029],
        [0.720, 0.590, 0.420],
        [0.500, 0.290, 0.115],
        SOOT,
    ],
    strokes: TAWNY,
};

/// The white lion's.
pub const WHITE_LION: Coat = Coat {
    name: "white lion",
    inks: [
        [0.720, 0.640, 0.510],
        [0.540, 0.440, 0.310],
        [0.850, 0.820, 0.750],
        [0.690, 0.580, 0.430],
        [0.130, 0.080, 0.064],
    ],
    strokes: TAWNY,
};

/// A tiger's marks, whatever its colours.
const TIGRINE: &[Stroke] = &[
    on(Place::Back, Ink::Warm, 0.55),
    on(Place::Ticks, Ink::Warm, 0.25),
    on(Place::Below, Ink::Light, 1.0),
    on(Place::Bib, Ink::Light, 0.35),
    on(Place::Cheeks, Ink::Light, 0.90),
    on(Place::Brows, Ink::Light, 1.0),
    on(Place::Bridge, Ink::Ground, 0.92),
    on(Place::Slashes, Ink::Dark, 0.97),
    on(Place::Ears, Ink::Dark, 1.0),
    on(Place::EarSpots, Ink::Light, 1.0),
    on(Place::EarsWithin, Ink::Light, 0.90),
];

/// The tiger's.
pub const TIGER: Coat = Coat {
    name: "tiger",
    inks: [
        [0.520, 0.190, 0.034],
        [0.014, 0.012, 0.012],
        [0.820, 0.780, 0.700],
        [0.400, 0.120, 0.020],
        SOOT,
    ],
    strokes: TIGRINE,
};

/// The white tiger's.
pub const WHITE_TIGER: Coat = Coat {
    name: "white tiger",
    inks: [
        [0.780, 0.750, 0.690],
        [0.040, 0.030, 0.027],
        [0.850, 0.840, 0.810],
        [0.700, 0.640, 0.540],
        [0.180, 0.085, 0.072],
    ],
    strokes: TIGRINE,
};

/// The leopard's.
pub const LEOPARD: Coat = Coat {
    name: "leopard",
    inks: [
        [0.560, 0.290, 0.090],
        [0.016, 0.013, 0.012],
        [0.800, 0.740, 0.620],
        [0.350, 0.145, 0.036],
        SOOT,
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.35),
        on(Place::Ticks, Ink::Warm, 0.15),
        on(Place::Below, Ink::Light, 0.95),
        on(Place::Bib, Ink::Light, 0.40),
        on(Place::Cheeks, Ink::Light, 0.75),
        on(Place::RosetteHearts, Ink::Warm, 0.80),
        on(Place::Rosettes, Ink::Dark, 0.97),
        on(Place::Ears, Ink::Dark, 0.95),
        on(Place::EarSpots, Ink::Light, 0.85),
        on(Place::EarsWithin, Ink::Light, 0.80),
    ],
};

/// The black leopard's: its rosettes show in the sun.
pub const BLACK_PANTHER: Coat = Coat {
    name: "black panther",
    inks: [
        [0.030, 0.024, 0.021],
        [0.006, 0.006, 0.006],
        [0.050, 0.040, 0.034],
        [0.024, 0.018, 0.015],
        [0.010, 0.009, 0.009],
    ],
    strokes: &[
        on(Place::Below, Ink::Light, 0.60),
        on(Place::Cheeks, Ink::Light, 0.40),
        on(Place::RosetteHearts, Ink::Warm, 0.80),
        on(Place::Rosettes, Ink::Dark, 0.95),
        on(Place::Ears, Ink::Dark, 0.80),
    ],
};

/// The snow leopard's.
pub const SNOW_LEOPARD: Coat = Coat {
    name: "snow leopard",
    inks: [
        [0.385, 0.350, 0.300],
        [0.026, 0.024, 0.024],
        [0.850, 0.840, 0.810],
        [0.235, 0.210, 0.182],
        SOOT,
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.40),
        on(Place::Below, Ink::Light, 0.90),
        on(Place::Bib, Ink::Light, 0.45),
        on(Place::Cheeks, Ink::Light, 0.70),
        on(Place::CloudHearts, Ink::Warm, 0.55),
        on(Place::Clouds, Ink::Dark, 0.94),
        on(Place::Ears, Ink::Dark, 0.75),
        on(Place::EarSpots, Ink::Light, 0.90),
        on(Place::EarsWithin, Ink::Light, 0.90),
    ],
};

/// A tabby's marks, whatever its colours.
const STRIPED: &[Stroke] = &[
    on(Place::Back, Ink::Dark, 0.30),
    on(Place::Spine(0.030), Ink::Dark, 0.65),
    on(Place::Ticks, Ink::Warm, 0.40),
    on(Place::Below, Ink::Light, 0.60),
    on(Place::Bib, Ink::Light, 0.35),
    on(Place::Stripes, Ink::Dark, 0.85),
    on(Place::Cheeks, Ink::Light, 0.45),
    on(Place::Snout(0.78), Ink::Light, 0.80),
    on(Place::Rims, Ink::Light, 0.60),
    on(Place::EarsWithin, Ink::Light, 0.45),
    on(Place::TailFrom(0.88), Ink::Dark, 0.95),
];

/// The house cat's first one.
pub const TABBY: Coat = Coat {
    name: "tabby",
    inks: [
        [0.235, 0.160, 0.095],
        [0.026, 0.020, 0.017],
        [0.640, 0.540, 0.410],
        [0.330, 0.215, 0.115],
        [0.190, 0.080, 0.062],
    ],
    strokes: STRIPED,
};

/// A tabby in white socks and a white bib.
pub const TABBY_AND_WHITE: Coat = Coat {
    name: "tabby and white",
    inks: TABBY.inks,
    strokes: &[
        on(Place::Back, Ink::Dark, 0.30),
        on(Place::Spine(0.030), Ink::Dark, 0.65),
        on(Place::Ticks, Ink::Warm, 0.40),
        on(Place::Stripes, Ink::Dark, 0.85),
        on(Place::Cheeks, Ink::Light, 0.45),
        on(Place::Rims, Ink::Light, 0.60),
        on(Place::EarsWithin, Ink::Light, 0.45),
        on(Place::TailFrom(0.88), Ink::Dark, 0.95),
        on(Place::Below, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Socks(0.20), Ink::Light, 1.0),
        on(Place::Snout(0.72), Ink::Light, 1.0),
    ],
};

/// Silver with black stripes.
pub const SILVER_TABBY: Coat = Coat {
    name: "silver tabby",
    inks: [
        [0.400, 0.400, 0.395],
        [0.026, 0.026, 0.028],
        [0.800, 0.795, 0.780],
        [0.560, 0.560, 0.555],
        [0.240, 0.110, 0.092],
    ],
    strokes: STRIPED,
};

/// Orange with darker stripes.
pub const GINGER: Coat = Coat {
    name: "ginger",
    inks: [
        [0.560, 0.245, 0.065],
        [0.340, 0.105, 0.020],
        [0.820, 0.660, 0.460],
        [0.620, 0.310, 0.100],
        PINK,
    ],
    strokes: STRIPED,
};

/// White with patches of black and of orange.
pub const CALICO: Coat = Coat {
    name: "calico",
    inks: [
        [0.810, 0.790, 0.750],
        [0.018, 0.016, 0.016],
        [0.850, 0.840, 0.820],
        [0.520, 0.205, 0.045],
        PINK,
    ],
    strokes: &[
        on(Place::Blotches(0.52), Ink::Warm, 1.0),
        on(Place::Pied(0.49), Ink::Dark, 1.0),
        on(Place::Bib, Ink::Light, 0.90),
        on(Place::Below, Ink::Light, 1.0),
        on(Place::Socks(0.26), Ink::Light, 1.0),
        on(Place::Snout(0.70), Ink::Light, 1.0),
        on(Place::Blaze(0.035), Ink::Light, 0.90),
    ],
};

/// Black, with white on breast, belly, feet and muzzle.
pub const TUXEDO: Coat = Coat {
    name: "tuxedo",
    inks: [
        [0.020, 0.018, 0.018],
        [0.010, 0.010, 0.010],
        [0.840, 0.830, 0.810],
        [0.045, 0.039, 0.037],
        [0.300, 0.130, 0.110],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.20),
        on(Place::Below, Ink::Light, 1.0),
        on(Place::Bib, Ink::Light, 1.0),
        on(Place::Socks(0.20), Ink::Light, 1.0),
        on(Place::Snout(0.72), Ink::Light, 1.0),
        on(Place::Blaze(0.028), Ink::Light, 0.95),
    ],
};

/// Cream with a dark face, dark ears, legs and tail.
pub const SIAMESE: Coat = Coat {
    name: "siamese",
    inks: [
        [0.700, 0.570, 0.410],
        [0.026, 0.015, 0.011],
        [0.820, 0.740, 0.610],
        [0.330, 0.200, 0.115],
        [0.022, 0.014, 0.012],
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.35),
        on(Place::Below, Ink::Light, 0.55),
        on(Place::Socks(0.42), Ink::Warm, 0.65),
        on(Place::Socks(0.24), Ink::Dark, 0.90),
        on(Place::Snout(0.34), Ink::Warm, 0.65),
        on(Place::Snout(0.50), Ink::Dark, 0.90),
        on(Place::Rims, Ink::Dark, 0.80),
        on(Place::Ears, Ink::Dark, 0.97),
        on(Place::EarsWithin, Ink::Warm, 0.80),
        on(Place::TailFrom(0.04), Ink::Dark, 0.88),
    ],
};

/// White all over, with a pink nose.
pub const WHITE: Coat = Coat {
    name: "white",
    inks: [
        [0.820, 0.810, 0.785],
        [0.700, 0.680, 0.640],
        [0.860, 0.855, 0.840],
        [0.780, 0.760, 0.720],
        PINK,
    ],
    strokes: PLAIN,
};

/// Slate grey all over.
pub const SLATE: Coat = Coat {
    name: "slate",
    inks: [
        [0.120, 0.130, 0.148],
        [0.072, 0.079, 0.092],
        [0.190, 0.202, 0.224],
        [0.160, 0.172, 0.192],
        [0.050, 0.046, 0.050],
    ],
    strokes: PLAIN,
};

/// A bear's marks, whatever its colours: dark legs and a frosted back.
const URSINE: &[Stroke] = &[
    on(Place::Back, Ink::Warm, 0.35),
    on(Place::Ticks, Ink::Light, 0.35),
    on(Place::Below, Ink::Dark, 0.55),
    on(Place::Socks(0.46), Ink::Dark, 0.80),
    on(Place::Snout(0.60), Ink::Light, 0.35),
    on(Place::Rims, Ink::Dark, 0.40),
    on(Place::Ears, Ink::Dark, 0.55),
];

/// The brown bear's.
pub const BROWN_BEAR: Coat = Coat {
    name: "brown bear",
    inks: [
        [0.165, 0.076, 0.033],
        [0.046, 0.022, 0.013],
        [0.370, 0.215, 0.105],
        [0.215, 0.108, 0.048],
        NOSE,
    ],
    strokes: URSINE,
};

/// The grizzly's: fair hair over dark.
pub const GRIZZLY: Coat = Coat {
    name: "grizzly",
    inks: [
        [0.270, 0.155, 0.075],
        [0.050, 0.028, 0.018],
        [0.560, 0.400, 0.235],
        [0.420, 0.265, 0.135],
        NOSE,
    ],
    strokes: URSINE,
};

/// The polar bear's.
pub const POLAR_BEAR: Coat = Coat {
    name: "polar bear",
    inks: [
        [0.780, 0.720, 0.590],
        [0.560, 0.470, 0.330],
        [0.850, 0.820, 0.740],
        [0.700, 0.610, 0.450],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Light, 0.40),
        on(Place::Ticks, Ink::Warm, 0.25),
        on(Place::Under, Ink::Dark, 0.25),
        on(Place::Snout(0.70), Ink::Warm, 0.25),
    ],
};

/// The black bear's, with its tan muzzle.
pub const BLACK_BEAR: Coat = Coat {
    name: "black bear",
    inks: [
        [0.022, 0.019, 0.019],
        [0.010, 0.009, 0.009],
        [0.330, 0.185, 0.090],
        [0.050, 0.040, 0.036],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.35),
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Snout(0.58), Ink::Light, 0.92),
    ],
};

/// The black bear's in the colour of cinnamon.
pub const CINNAMON: Coat = Coat {
    name: "cinnamon",
    inks: [
        [0.235, 0.088, 0.030],
        [0.125, 0.044, 0.018],
        [0.420, 0.235, 0.110],
        [0.310, 0.130, 0.048],
        [0.040, 0.024, 0.019],
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.35),
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Socks(0.36), Ink::Dark, 0.65),
        on(Place::Snout(0.58), Ink::Light, 0.75),
        on(Place::Ears, Ink::Dark, 0.40),
    ],
};

/// The panda's.
pub const PANDA: Coat = Coat {
    name: "panda",
    inks: [
        [0.800, 0.770, 0.700],
        [0.016, 0.014, 0.014],
        [0.850, 0.840, 0.800],
        [0.690, 0.630, 0.520],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.20),
        on(Place::Yoke, Ink::Dark, 1.0),
        on(Place::Hindlegs(0.52), Ink::Dark, 1.0),
        on(Place::Goggles, Ink::Dark, 1.0),
        on(Place::Ears, Ink::Dark, 1.0),
        on(Place::EarsWithin, Ink::Dark, 1.0),
    ],
};

/// The dark skin of a horse's nose and lips.
const MUZZLE: [f32; 3] = [0.030, 0.026, 0.026];

// The dark ink of a horse, a lion or a cow is the colour of its mane and of the
// brush of its tail as well, which are parts of their own: black on a bay, and
// flaxen on a palomino.

/// The bay horse's: brown, with black legs, mane and tail.
pub const BAY: Coat = Coat {
    name: "bay",
    inks: [
        [0.138, 0.045, 0.017],
        [0.016, 0.013, 0.012],
        [0.250, 0.105, 0.045],
        [0.185, 0.066, 0.024],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.30),
        on(Place::Ticks, Ink::Warm, 0.20),
        on(Place::Below, Ink::Light, 0.35),
        on(Place::Socks(0.34), Ink::Dark, 0.97),
        on(Place::Snout(0.80), Ink::Dark, 0.75),
        on(Place::Ears, Ink::Dark, 0.55),
        on(Place::TailFrom(0.0), Ink::Dark, 0.97),
    ],
};

/// The chestnut horse's: red all over, with a blaze and white feet.
pub const CHESTNUT: Coat = Coat {
    name: "chestnut",
    inks: [
        [0.235, 0.066, 0.018],
        [0.330, 0.115, 0.032],
        [0.820, 0.800, 0.760],
        [0.150, 0.040, 0.012],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.40),
        on(Place::Ticks, Ink::Dark, 0.22),
        on(Place::Below, Ink::Dark, 0.45),
        on(Place::TailFrom(0.0), Ink::Dark, 0.90),
        on(Place::Hindlegs(0.18), Ink::Light, 1.0),
        on(Place::Blaze(0.030), Ink::Light, 1.0),
    ],
};

/// The palomino's: gold, with a mane and a tail like cream.
pub const PALOMINO: Coat = Coat {
    name: "palomino",
    inks: [
        [0.540, 0.285, 0.090],
        [0.820, 0.740, 0.580],
        [0.850, 0.790, 0.660],
        [0.370, 0.175, 0.050],
        [0.060, 0.045, 0.040],
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.30),
        on(Place::Ticks, Ink::Dark, 0.10),
        on(Place::Below, Ink::Dark, 0.20),
        on(Place::TailFrom(0.0), Ink::Dark, 0.97),
        on(Place::Socks(0.17), Ink::Light, 1.0),
        on(Place::Blaze(0.024), Ink::Light, 1.0),
    ],
};

/// The dappled grey horse's.
pub const DAPPLE_GREY: Coat = Coat {
    name: "dapple grey",
    inks: [
        [0.150, 0.154, 0.164],
        [0.036, 0.036, 0.040],
        [0.560, 0.565, 0.575],
        [0.420, 0.425, 0.435],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Light, 0.18),
        on(Place::Dapples, Ink::Light, 0.60),
        on(Place::Below, Ink::Light, 0.45),
        on(Place::Neck, Ink::Warm, 0.40),
        on(Place::Snout(0.16), Ink::Light, 0.60),
        on(Place::Socks(0.40), Ink::Dark, 0.80),
        on(Place::Snout(0.82), Ink::Dark, 0.80),
        on(Place::TailFrom(0.0), Ink::Dark, 0.80),
    ],
};

/// Large black patches on white.
pub const PIEBALD: Coat = Coat {
    name: "piebald",
    inks: [
        [0.810, 0.795, 0.760],
        [0.018, 0.016, 0.016],
        [0.840, 0.830, 0.800],
        [0.700, 0.670, 0.610],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Pied(0.64), Ink::Dark, 1.0),
        on(Place::Snout(0.0), Ink::Dark, 1.0),
        on(Place::Blaze(0.032), Ink::Light, 1.0),
        on(Place::Socks(0.34), Ink::Light, 1.0),
        on(Place::TailFrom(0.0), Ink::Dark, 0.95),
    ],
};

/// Large brown patches on white.
pub const SKEWBALD: Coat = Coat {
    name: "skewbald",
    inks: [
        [0.810, 0.795, 0.760],
        [0.200, 0.064, 0.021],
        [0.840, 0.830, 0.800],
        [0.700, 0.670, 0.610],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Pied(0.56), Ink::Dark, 1.0),
        on(Place::Snout(0.0), Ink::Dark, 1.0),
        on(Place::Blaze(0.032), Ink::Light, 1.0),
        on(Place::Socks(0.34), Ink::Light, 1.0),
        on(Place::TailFrom(0.0), Ink::Dark, 0.95),
    ],
};

/// The donkey's: grey, with a dark cross over the withers and a pale muzzle.
pub const DONKEY: Coat = Coat {
    name: "donkey",
    inks: [
        [0.250, 0.215, 0.180],
        [0.034, 0.028, 0.025],
        [0.740, 0.700, 0.630],
        [0.320, 0.265, 0.205],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Below, Ink::Light, 0.95),
        on(Place::Snout(0.72), Ink::Light, 0.92),
        on(Place::Rims, Ink::Light, 0.40),
        on(Place::Spine(0.020), Ink::Dark, 0.92),
        on(Place::Cross(0.026), Ink::Dark, 0.92),
        on(Place::EarsWithin, Ink::Light, 0.75),
        on(Place::TailFrom(0.62), Ink::Dark, 0.92),
    ],
};

/// The brown donkey's, shaggy and dark with the same pale muzzle.
pub const BROWN_DONKEY: Coat = Coat {
    name: "brown donkey",
    inks: [
        [0.090, 0.052, 0.034],
        [0.020, 0.015, 0.013],
        [0.700, 0.640, 0.550],
        [0.150, 0.085, 0.050],
        MUZZLE,
    ],
    strokes: DONKEY.strokes,
};

/// The zebra's.
pub const ZEBRA: Coat = Coat {
    name: "zebra",
    inks: [
        [0.800, 0.770, 0.710],
        [0.016, 0.014, 0.014],
        [0.850, 0.840, 0.810],
        [0.560, 0.470, 0.360],
        MUZZLE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.12),
        on(Place::Bands, Ink::Dark, 0.98),
        on(Place::Snout(0.80), Ink::Dark, 0.92),
        on(Place::EarsWithin, Ink::Light, 0.50),
        on(Place::TailFrom(0.60), Ink::Dark, 0.95),
    ],
};

/// The red deer's in summer.
pub const RED_DEER: Coat = Coat {
    name: "red deer",
    inks: [
        [0.170, 0.066, 0.026],
        [0.070, 0.034, 0.020],
        [0.580, 0.420, 0.250],
        [0.140, 0.062, 0.030],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.35),
        on(Place::Ticks, Ink::Dark, 0.18),
        on(Place::Below, Ink::Light, 0.60),
        on(Place::Neck, Ink::Warm, 0.45),
        on(Place::Rump(0.185), Ink::Light, 0.92),
        on(Place::Cheeks, Ink::Light, 0.30),
        on(Place::Rims, Ink::Light, 0.18),
        on(Place::Snout(0.86), Ink::Light, 0.45),
        on(Place::EarsWithin, Ink::Light, 0.80),
    ],
};

/// The red deer's in winter: grey brown.
pub const WINTER_DEER: Coat = Coat {
    name: "winter deer",
    inks: [
        [0.145, 0.098, 0.066],
        [0.044, 0.030, 0.022],
        [0.560, 0.450, 0.310],
        [0.078, 0.050, 0.035],
        NOSE,
    ],
    strokes: RED_DEER.strokes,
};

/// The fallow deer's: white spots on chestnut and a white mirror.
pub const FALLOW_DEER: Coat = Coat {
    name: "fallow deer",
    inks: [
        [0.300, 0.120, 0.040],
        [0.030, 0.020, 0.016],
        [0.820, 0.770, 0.670],
        [0.200, 0.074, 0.026],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.55),
        on(Place::Ticks, Ink::Warm, 0.18),
        on(Place::Below, Ink::Light, 0.92),
        on(Place::Bib, Ink::Light, 0.20),
        on(Place::Dots, Ink::Light, 0.95),
        on(Place::Rump(0.190), Ink::Dark, 0.80),
        on(Place::Rump(0.160), Ink::Light, 1.0),
        on(Place::Spine(0.022), Ink::Dark, 0.80),
        on(Place::Cheeks, Ink::Light, 0.45),
        on(Place::Rims, Ink::Light, 0.20),
        on(Place::EarsWithin, Ink::Light, 0.75),
    ],
};

/// The reindeer's: dark, with a pale neck.
pub const REINDEER: Coat = Coat {
    name: "reindeer",
    inks: [
        [0.130, 0.094, 0.070],
        [0.044, 0.032, 0.026],
        [0.700, 0.650, 0.560],
        [0.210, 0.160, 0.120],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.30),
        on(Place::Ticks, Ink::Warm, 0.40),
        on(Place::Flank, Ink::Warm, 0.55),
        on(Place::Below, Ink::Light, 0.45),
        on(Place::Neck, Ink::Light, 0.88),
        on(Place::Socks(0.42), Ink::Dark, 0.75),
        on(Place::Socks(0.10), Ink::Light, 0.70),
        on(Place::Rump(0.160), Ink::Light, 0.92),
        on(Place::Rims, Ink::Warm, 0.55),
        on(Place::Snout(0.86), Ink::Light, 0.75),
        on(Place::EarsWithin, Ink::Light, 0.60),
    ],
};

/// The pale reindeer's of the high north.
pub const WHITE_REINDEER: Coat = Coat {
    name: "white reindeer",
    inks: [
        [0.660, 0.610, 0.530],
        [0.300, 0.250, 0.200],
        [0.850, 0.830, 0.780],
        [0.520, 0.460, 0.380],
        [0.050, 0.040, 0.038],
    ],
    strokes: REINDEER.strokes,
};

/// Large black patches on white, on a cow.
pub const HOLSTEIN: Coat = Coat {
    name: "black and white",
    inks: [
        [0.800, 0.785, 0.750],
        [0.017, 0.015, 0.015],
        [0.840, 0.830, 0.800],
        [0.690, 0.650, 0.580],
        [0.070, 0.045, 0.042],
    ],
    strokes: &[
        on(Place::Pied(0.58), Ink::Dark, 1.0),
        on(Place::Snout(0.0), Ink::Dark, 1.0),
        on(Place::Blaze(0.045), Ink::Light, 1.0),
        on(Place::Ears, Ink::Dark, 1.0),
        on(Place::Below, Ink::Light, 0.95),
        on(Place::Socks(0.34), Ink::Light, 1.0),
    ],
};

/// The brown cow's, with a pale ring round a dark muzzle.
pub const BROWN_COW: Coat = Coat {
    name: "brown cow",
    inks: [
        [0.230, 0.115, 0.055],
        [0.048, 0.027, 0.018],
        [0.740, 0.660, 0.540],
        [0.310, 0.170, 0.085],
        NOSE,
    ],
    strokes: &[
        on(Place::Back, Ink::Warm, 0.35),
        on(Place::Ticks, Ink::Warm, 0.18),
        on(Place::Neck, Ink::Dark, 0.35),
        on(Place::Below, Ink::Light, 0.45),
        on(Place::Socks(0.34), Ink::Dark, 0.55),
        on(Place::Snout(0.78), Ink::Light, 0.90),
        on(Place::Rims, Ink::Dark, 0.40),
        on(Place::Ears, Ink::Dark, 0.50),
        on(Place::EarsWithin, Ink::Light, 0.75),
        on(Place::TailFrom(0.80), Ink::Dark, 0.85),
    ],
};

/// The highland cow's: red as rust.
pub const HIGHLAND: Coat = Coat {
    name: "highland red",
    inks: [
        [0.390, 0.135, 0.034],
        [0.310, 0.098, 0.024],
        [0.620, 0.330, 0.120],
        [0.500, 0.205, 0.058],
        [0.160, 0.085, 0.070],
    ],
    strokes: &[
        on(Place::Back, Ink::Dark, 0.40),
        on(Place::Ticks, Ink::Light, 0.35),
        on(Place::Under, Ink::Dark, 0.45),
        on(Place::Mask, Ink::Warm, 0.40),
        on(Place::Snout(0.80), Ink::Light, 0.55),
    ],
};

/// The wild goat's, brown with a dark line on its back, dark legs and a dark face.
pub const BEZOAR: Coat = Coat {
    name: "wild goat",
    inks: [
        [0.260, 0.140, 0.066],
        [0.026, 0.019, 0.016],
        [0.740, 0.670, 0.550],
        [0.340, 0.200, 0.100],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.25),
        on(Place::Below, Ink::Light, 0.80),
        on(Place::Flank, Ink::Dark, 0.75),
        on(Place::Cross(0.028), Ink::Dark, 0.80),
        on(Place::Spine(0.024), Ink::Dark, 0.92),
        on(Place::Crest(0.034), Ink::Dark, 0.85),
        on(Place::Socks(0.38), Ink::Dark, 0.88),
        on(Place::Bridge, Ink::Dark, 0.75),
        on(Place::EarsWithin, Ink::Light, 0.60),
        on(Place::TailTop, Ink::Dark, 0.95),
    ],
};

/// Black before and white behind, as the goats of the Valais are.
pub const VALAIS: Coat = Coat {
    name: "blackneck",
    inks: [
        [0.810, 0.790, 0.740],
        [0.018, 0.016, 0.016],
        [0.850, 0.840, 0.810],
        [0.700, 0.660, 0.590],
        NOSE,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.15),
        on(Place::Belt(0.115), Ink::Dark, 1.0),
        on(Place::Neck, Ink::Dark, 1.0),
        on(Place::Bib, Ink::Dark, 1.0),
        on(Place::Snout(-0.25), Ink::Dark, 1.0),
        on(Place::Ears, Ink::Dark, 1.0),
        on(Place::EarsWithin, Ink::Dark, 0.90),
    ],
};

/// The sheep's: wool like cream.
pub const WOOL: Coat = Coat {
    name: "wool",
    inks: [
        [0.700, 0.620, 0.480],
        [0.460, 0.370, 0.250],
        [0.830, 0.780, 0.680],
        [0.780, 0.710, 0.580],
        [0.260, 0.150, 0.125],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.35),
        on(Place::Under, Ink::Dark, 0.35),
        on(Place::Snout(0.12), Ink::Light, 0.80),
        on(Place::Socks(0.36), Ink::Light, 0.80),
    ],
};

/// Pale wool round a black face and black legs.
pub const BLACKFACE: Coat = Coat {
    name: "blackface",
    inks: [
        [0.730, 0.660, 0.530],
        [0.020, 0.017, 0.016],
        [0.830, 0.780, 0.680],
        [0.500, 0.410, 0.290],
        [0.014, 0.012, 0.012],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Light, 0.35),
        on(Place::Under, Ink::Warm, 0.35),
        on(Place::Snout(0.10), Ink::Dark, 1.0),
        on(Place::Ears, Ink::Dark, 1.0),
        on(Place::EarsWithin, Ink::Dark, 0.90),
        on(Place::Socks(0.38), Ink::Dark, 1.0),
    ],
};

/// The wild boar's: dark bristles, grizzled on the cheeks.
pub const WILD_BOAR: Coat = Coat {
    name: "wild boar",
    inks: [
        [0.074, 0.054, 0.041],
        [0.016, 0.013, 0.012],
        [0.340, 0.260, 0.180],
        [0.170, 0.122, 0.082],
        [0.036, 0.028, 0.027],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.55),
        on(Place::Crest(0.050), Ink::Dark, 0.80),
        on(Place::Spine(0.040), Ink::Dark, 0.80),
        on(Place::Socks(0.44), Ink::Dark, 0.92),
        on(Place::Cheeks, Ink::Light, 0.30),
        on(Place::Snout(0.62), Ink::Dark, 0.55),
        on(Place::Ears, Ink::Dark, 0.80),
        on(Place::TailFrom(0.70), Ink::Dark, 0.90),
    ],
};

/// A young boar's: long stripes of cream on brown.
pub const PIGLET: Coat = Coat {
    name: "striped piglet",
    inks: [
        [0.230, 0.110, 0.048],
        [0.050, 0.030, 0.020],
        [0.640, 0.470, 0.280],
        [0.300, 0.150, 0.066],
        [0.060, 0.040, 0.036],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.30),
        on(Place::Below, Ink::Light, 0.60),
        on(Place::Lines, Ink::Light, 0.85),
        on(Place::Spine(0.026), Ink::Dark, 0.85),
        on(Place::Cheeks, Ink::Light, 0.30),
    ],
};

/// The skin of a pale pig.
const ROSY: [f32; 3] = [0.560, 0.260, 0.210];

/// The house pig's: pink, with hardly a hair.
pub const PINK_PIG: Coat = Coat {
    name: "pink",
    inks: [
        [0.700, 0.390, 0.310],
        [0.560, 0.270, 0.210],
        [0.780, 0.520, 0.440],
        [0.640, 0.310, 0.240],
        ROSY,
    ],
    strokes: &[
        on(Place::Back, Ink::Light, 0.35),
        on(Place::Below, Ink::Dark, 0.30),
        on(Place::Snout(0.70), Ink::Warm, 0.45),
        on(Place::EarsWithin, Ink::Dark, 0.55),
        on(Place::Rims, Ink::Dark, 0.35),
    ],
};

/// A pink pig's with black patches.
pub const PIED_PIG: Coat = Coat {
    name: "pied",
    inks: [
        [0.700, 0.420, 0.340],
        [0.024, 0.021, 0.022],
        [0.780, 0.520, 0.440],
        [0.560, 0.270, 0.210],
        ROSY,
    ],
    strokes: &[
        on(Place::Below, Ink::Warm, 0.25),
        on(Place::Blotches(0.38), Ink::Dark, 0.96),
    ],
};

/// A black pig's with a pale belt over its shoulders.
pub const SADDLEBACK: Coat = Coat {
    name: "saddleback",
    inks: [
        [0.026, 0.023, 0.024],
        [0.012, 0.011, 0.012],
        [0.720, 0.460, 0.380],
        [0.060, 0.048, 0.046],
        [0.050, 0.036, 0.036],
    ],
    strokes: &[
        on(Place::Ticks, Ink::Warm, 0.20),
        on(Place::Belt(0.02), Ink::Light, 1.0),
    ],
};

impl Coat {
    /// The eyes that go with a coat, whoever wears it, where they are not the
    /// species' own: the iris at the pupil and at its edge, in sRGB.
    #[must_use]
    pub fn eyes(&self) -> Option<[[f32; 3]; 2]> {
        match self.name {
            "siamese" => Some([[0.42, 0.62, 0.88], [0.24, 0.42, 0.72]]),
            "husky" | "blue merle" => Some([[0.60, 0.76, 0.88], [0.34, 0.50, 0.66]]),
            "white tiger" | "white lion" => Some([[0.62, 0.78, 0.86], [0.36, 0.54, 0.66]]),
            "white rabbit" | "white mouse" | "white hedgehog" => {
                Some([[0.72, 0.16, 0.14], [0.50, 0.08, 0.08]])
            }
            _ => None,
        }
    }
}

/// The coat of a name.
#[must_use]
pub fn named(name: &str) -> Option<&'static Coat> {
    ALL.iter().find(|coat| coat.name == name)
}

/// What a coat is drawn on, which no other kind of skin can wear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Hair,
    Feathers,
    Scales,
    /// A dinosaur's, which has a frill, plates and a beak to paint besides.
    Dinosaur,
    /// Bare skin in folds: an elephant's.
    Folds,
    /// Fur with bare skin between the limbs: a bat's.
    Webbed,
    /// Plates with their bones in them: an insect's.
    Shell,
}

impl Sort {
    fn of(species: &Species) -> Self {
        let folds = |stroke: &Stroke| stroke.place == Place::Folds;
        if species.bird.is_some() {
            Self::Feathers
        } else if species.family.is_dinosaur() {
            Self::Dinosaur
        } else if species.scaled.is_some() {
            Self::Scales
        } else if species.bug.is_some() {
            Self::Shell
        } else if species.family.webbed().is_some() {
            Self::Webbed
        } else if species.coats[0].strokes.iter().any(folds) {
            Self::Folds
        } else {
            Self::Hair
        }
    }

    /// The sort of the species that wears it.
    fn of_coat(coat: &Coat) -> Option<Self> {
        let wears = |own: &&Species| own.coats.iter().any(|worn| worn.name == coat.name);
        species::ALL.iter().find(wears).map(Self::of)
    }
}

/// The coats that are drawn for an animal like this one: of hair, of feathers, of
/// scales or of bare skin. A roll takes a coat of another species out of these; a
/// creator may give any animal any coat, but a bird has no socks and a wolf no
/// flight feathers, and what has no place on a body is not painted.
#[must_use]
pub fn fitting(species: &Species) -> Vec<&'static Coat> {
    let own = Some(Sort::of(species));
    let fits = |coat: &&Coat| Sort::of_coat(coat) == own;
    ALL.iter().filter(fits).collect()
}

/// Every coat there is.
pub static ALL: [Coat; 280] = [
    GREY_WOLF,
    BLACK_WOLF,
    WHITE_WOLF,
    BROWN_WOLF,
    HUSKY,
    RED_FOX,
    SILVER_FOX,
    ARCTIC_FOX,
    GOLDEN,
    CREAM,
    BLACK,
    CHOCOLATE,
    RED_AND_WHITE,
    TRICOLOUR,
    MERLE,
    SPOTTED,
    PATCHED,
    EMBER,
    SPIRIT_FOX,
    LION,
    WHITE_LION,
    TIGER,
    WHITE_TIGER,
    LEOPARD,
    BLACK_PANTHER,
    SNOW_LEOPARD,
    TABBY,
    TABBY_AND_WHITE,
    SILVER_TABBY,
    GINGER,
    CALICO,
    TUXEDO,
    SIAMESE,
    WHITE,
    SLATE,
    BROWN_BEAR,
    GRIZZLY,
    POLAR_BEAR,
    BLACK_BEAR,
    CINNAMON,
    PANDA,
    BAY,
    CHESTNUT,
    PALOMINO,
    DAPPLE_GREY,
    PIEBALD,
    SKEWBALD,
    DONKEY,
    BROWN_DONKEY,
    ZEBRA,
    RED_DEER,
    WINTER_DEER,
    FALLOW_DEER,
    REINDEER,
    WHITE_REINDEER,
    HOLSTEIN,
    BROWN_COW,
    HIGHLAND,
    BEZOAR,
    VALAIS,
    WOOL,
    BLACKFACE,
    WILD_BOAR,
    PIGLET,
    PINK_PIG,
    PIED_PIG,
    SADDLEBACK,
    GOLDEN_GRIFFIN,
    WHITE_HEADED_GRIFFIN,
    DAPPLED_HIPPOGRIFF,
    feathers::GOLDEN_EAGLE,
    feathers::WHITE_HEADED,
    feathers::PEREGRINE,
    feathers::THUNDER,
    feathers::PHOENIX,
    feathers::BARN_OWL,
    feathers::SNOWY_OWL,
    feathers::EAGLE_OWL,
    feathers::MALLARD,
    feathers::GREYLAG,
    feathers::WHITE_GOOSE,
    feathers::SWAN,
    feathers::BLACK_SWAN,
    feathers::FLAMINGO,
    feathers::HERON,
    feathers::CRANE,
    feathers::RAVEN,
    feathers::MAGPIE,
    feathers::ROBIN,
    feathers::BLUEBIRD,
    feathers::BLUE_TIT,
    feathers::SPARROW,
    feathers::SUN_CROW,
    feathers::SCARLET_MACAW,
    feathers::BLUE_MACAW,
    feathers::COCKATOO,
    feathers::AMAZON,
    feathers::BROWN_HEN,
    feathers::WHITE_HEN,
    feathers::RED_ROOSTER,
    feathers::PEACOCK,
    feathers::KING_PENGUIN,
    webbed::GOLDEN_MANTLE,
    webbed::GREY_HEAD,
    webbed::STRAW,
    webbed::MOUSE_BROWN,
    webbed::FROSTED,
    webbed::SUGAR_GREY,
    webbed::HONEY,
    webbed::MOONLIGHT,
    scales::KOMODO,
    scales::WATER_MONITOR,
    scales::GREEN_IGUANA,
    scales::RED_IGUANA,
    scales::LEOPARD_GECKO,
    scales::BANDED_GECKO,
    scales::TOKAY,
    scales::KING_BASILISK,
    scales::ASH_BASILISK,
    scales::NILE_CROCODILE,
    scales::MUD_CROCODILE,
    scales::WHITE_CROCODILE,
    scales::GIANT_TORTOISE,
    scales::LEOPARD_TORTOISE,
    scales::FIRE_SALAMANDER,
    scales::RED_SALAMANDER,
    scales::PALE_AXOLOTL,
    scales::WILD_AXOLOTL,
    scales::RED_DRAGON,
    scales::BLACK_DRAGON,
    scales::GOLD_DRAGON,
    scales::LEAF_DRAGON,
    scales::AUTUMN_DRAGON,
    scales::GLACIER_DRAGON,
    scales::SNOW_DRAGON,
    scales::JADE_DRAGON,
    scales::VERMILION_DRAGON,
    scales::AZURE_DRAGON,
    scales::SWAMP_HYDRA,
    scales::SEA_HYDRA,
    scales::MOSS_DRAGONET,
    scales::PLUM_DRAGONET,
    scales::COPPER_DRAGONET,
    mammals::BROWN_HARE,
    mammals::SNOW_HARE,
    mammals::WILD_RABBIT,
    mammals::DUTCH_RABBIT,
    mammals::WHITE_RABBIT,
    mammals::RED_SQUIRREL,
    mammals::GREY_SQUIRREL,
    mammals::BLACK_SQUIRREL,
    mammals::WOOD_MOUSE,
    mammals::GREY_MOUSE,
    mammals::WHITE_MOUSE,
    mammals::RIVER_OTTER,
    mammals::SILVER_OTTER,
    mammals::PINE_MARTEN,
    mammals::SABLE,
    mammals::WEASEL,
    mammals::STOAT,
    mammals::ERMINE,
    mammals::GREY_BADGER,
    mammals::RED_BADGER,
    mammals::GREY_RACCOON,
    mammals::RED_RACCOON,
    mammals::BROWN_HEDGEHOG,
    mammals::WHITE_HEDGEHOG,
    mammals::BROWN_BEAVER,
    mammals::BLACK_BEAVER,
    mammals::GREY_ELEPHANT,
    mammals::RED_ELEPHANT,
    mammals::WHITE_ELEPHANT,
    mammals::GREY_RHINO,
    mammals::BROWN_RHINO,
    mammals::SLATE_HIPPO,
    mammals::ROSE_HIPPO,
    mammals::SAND_CAMEL,
    mammals::WHITE_CAMEL,
    mammals::BROWN_CAMEL,
    mammals::WHITE_LLAMA,
    mammals::BROWN_LLAMA,
    mammals::PIED_LLAMA,
    mammals::CHESTNUT_GIRAFFE,
    mammals::DARK_GIRAFFE,
    mammals::BROWN_MOOSE,
    mammals::WHITE_MOOSE,
    mammals::BROWN_BISON,
    mammals::WHITE_BISON,
    mammals::RUSSET_MAMMOTH,
    mammals::BLACK_MAMMOTH,
    mammals::SABRE_TOOTH,
    mammals::MANTICORE,
    mammals::JADE_QILIN,
    mammals::CRIMSON_QILIN,
    dino::EARTH_TRICERATOPS,
    dino::SUNSET_TRICERATOPS,
    dino::LAGOON_TRICERATOPS,
    dino::FERN_STEGOSAURUS,
    dino::RUST_STEGOSAURUS,
    dino::TWILIGHT_STEGOSAURUS,
    dino::CLAY_ANKYLOSAURUS,
    dino::GOLDEN_ANKYLOSAURUS,
    dino::ROSE_ANKYLOSAURUS,
    dino::RIVER_BRACHIOSAURUS,
    dino::FOREST_BRACHIOSAURUS,
    dino::DAWN_BRACHIOSAURUS,
    dino::UMBER_TYRANNOSAURUS,
    dino::TIGER_TYRANNOSAURUS,
    dino::AURORA_TYRANNOSAURUS,
    dino::HAWK_VELOCIRAPTOR,
    dino::EMERALD_VELOCIRAPTOR,
    dino::SAND_VELOCIRAPTOR,
    dino::ORCHID_VELOCIRAPTOR,
    dino::RUSSET_CARNOTAURUS,
    dino::CRIMSON_CARNOTAURUS,
    dino::MIDNIGHT_CARNOTAURUS,
    dino::RIVER_SPINOSAURUS,
    dino::EMBER_SPINOSAURUS,
    dino::CORAL_SPINOSAURUS,
    dino::MOSS_PARASAUROLOPHUS,
    dino::SCARLET_PARASAUROLOPHUS,
    dino::LILAC_PARASAUROLOPHUS,
    dino::ACORN_PACHYCEPHALOSAURUS,
    dino::COBALT_PACHYCEPHALOSAURUS,
    dino::PEACH_PACHYCEPHALOSAURUS,
    dino::GULL_PTERANODON,
    dino::COBALT_PTERANODON,
    dino::DAWN_PTERANODON,
    bugs::SEVEN_SPOTS,
    bugs::LEMON,
    bugs::TWO_SPOTS,
    bugs::CHESTNUT,
    bugs::GOLDEN_STAG,
    bugs::BLUE_STAG,
    bugs::MAHOGANY,
    bugs::HERCULES,
    bugs::EMERALD,
    bugs::LAPIS,
    bugs::JET,
    bugs::WHITE_TAIL,
    bugs::CARDER,
    bugs::HONEY,
    bugs::HEATHER_BEE,
    bugs::YELLOW_JACKET,
    bugs::HORNET,
    bugs::STEEL_WASP,
    bugs::WOOD_ANT,
    bugs::GARDEN_ANT,
    bugs::AMBER_ANT,
    bugs::LEAF_GREEN,
    bugs::DRY_LEAF,
    bugs::ORCHID,
    bugs::MEADOW,
    bugs::LOCUST,
    bugs::RAINBOW,
    bugs::MONARCH,
    bugs::MORPHO,
    bugs::PEACOCK_EYES,
    bugs::BRIMSTONE,
    bugs::MOON,
    bugs::EMPEROR,
    bugs::TIGER_MOTH,
    bugs::BLUE_EMPEROR,
    bugs::RED_DARTER,
    bugs::EMERALD_DAMSEL,
    bugs::BOLD,
    bugs::ZEBRA_JUMPER,
    bugs::PEACOCK_SPIDER,
    bugs::RED_KNEE,
    bugs::COBALT,
    bugs::PINK_TOE,
    bugs::CROSS,
    bugs::WASP_SPIDER,
    bugs::CUCUMBER,
    bugs::HOURGLASS,
    bugs::REDBACK,
    bugs::FALSE_WIDOW,
    bugs::EMPEROR_SCORPION,
    bugs::DESERT,
    bugs::MOONLIT,
];

/// The griffin's: a golden eagle's before, a lion's behind.
pub const GOLDEN_GRIFFIN: Coat = Coat {
    name: "golden griffin",
    inks: [
        [0.430, 0.250, 0.092],
        [0.105, 0.050, 0.022],
        [0.660, 0.460, 0.235],
        [0.330, 0.160, 0.055],
        NOSE,
    ],
    strokes: &[
        on(Place::Under, Ink::Light, 0.70),
        on(Place::Socks(0.30), Ink::Light, 0.30),
        on(Place::Spine(0.030), Ink::Dark, 0.35),
        on(Place::Plumes, Ink::Dark, 0.92),
        on(Place::Bib, Ink::Warm, 0.45),
        on(Place::Hood, Ink::Warm, 0.90),
        on(Place::Mask, Ink::Light, 0.35),
        on(Place::Rims, Ink::Dark, 0.80),
        on(Place::Ears, Ink::Dark, 0.55),
    ],
};

/// A griffin with a white head.
pub const WHITE_HEADED_GRIFFIN: Coat = Coat {
    name: "white-headed griffin",
    inks: [
        [0.330, 0.175, 0.070],
        [0.060, 0.032, 0.018],
        [0.860, 0.830, 0.770],
        [0.140, 0.070, 0.032],
        NOSE,
    ],
    strokes: &[
        on(Place::Under, Ink::Light, 0.25),
        on(Place::Spine(0.030), Ink::Dark, 0.45),
        on(Place::Plumes, Ink::Dark, 0.90),
        on(Place::Bib, Ink::Warm, 0.40),
        on(Place::Hood, Ink::Light, 1.0),
        on(Place::Ears, Ink::Light, 0.9),
    ],
};

/// The hippogriff's: a grey horse's, dappled, and an eagle's before.
pub const DAPPLED_HIPPOGRIFF: Coat = Coat {
    name: "dappled hippogriff",
    inks: [
        [0.300, 0.290, 0.285],
        [0.052, 0.050, 0.052],
        [0.640, 0.625, 0.600],
        [0.170, 0.160, 0.155],
        NOSE,
    ],
    strokes: &[
        on(Place::Spots, Ink::Light, 0.30),
        on(Place::Under, Ink::Light, 0.40),
        on(Place::Socks(0.32), Ink::Dark, 0.80),
        on(Place::Plumes, Ink::Warm, 0.85),
        on(Place::Bib, Ink::Light, 0.35),
        on(Place::Hood, Ink::Light, 0.90),
        on(Place::Rims, Ink::Dark, 0.75),
        on(Place::Ears, Ink::Warm, 0.80),
    ],
};
