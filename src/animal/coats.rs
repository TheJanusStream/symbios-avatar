//! The coats there are. Each was drawn for one species and lies on any other as
//! well: see [`super::coat`].

use super::coat::{Coat, Ink, Place, Stroke};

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

/// The coat of a name.
#[must_use]
pub fn named(name: &str) -> Option<&'static Coat> {
    ALL.iter().find(|coat| coat.name == name)
}

/// Every coat there is.
pub static ALL: [Coat; 19] = [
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
];
