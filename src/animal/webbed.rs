//! The animals with skin between their limbs: two bats and a sugar glider.
//!
//! They stand on four legs in the hide every other animal here has. A bat goes
//! on its wrists: its forearm is the page's, its hand lies folded back along it,
//! and what the page calls a forefoot is the pad under the wrist. What spans
//! the limbs, and how it folds and beats, is [`crate::wing`]'s.

use super::coat::{Coat, Hair, Ink, Place, Stroke};
use super::page::Page;
use super::parts::{Foot, Nose};
use super::species::{Born, Family, Species};
use crate::plan::Pupil;

/// A flying fox's: a fox's face on a round body, high at the shoulders.
pub const FRUIT_BAT: Page = Page {
    trunk: [
        [-1.030, 0.740, 0.560, 0.050, 0.500],
        [-0.940, 0.830, 0.400, 0.135, 0.500],
        [-0.770, 0.900, 0.280, 0.185, 0.500],
        [-0.560, 0.940, 0.240, 0.213, 0.500],
        [-0.330, 0.960, 0.240, 0.228, 0.500],
        [-0.120, 0.965, 0.240, 0.230, 0.500],
        [0.060, 0.965, 0.245, 0.214, 0.480],
        [0.200, 0.920, 0.340, 0.178, 0.460],
        [0.300, 0.850, 0.480, 0.112, 0.500],
    ],
    neck: [
        [0.690, 0.080, 0.215, 0.210, 0.172],
        [0.790, 0.200, 0.200, 0.195, 0.165],
        [0.865, 0.295, 0.176, 0.178, 0.155],
        [0.920, 0.375, 0.152, 0.157, 0.143],
        [0.960, 0.445, 0.130, 0.137, 0.130],
    ],
    head: [0.985, 0.405, 4.0, 0.56],
    skull: [
        [0.0, 0.0, 0.14, 0.18, 0.16, 2.0],
        [0.15, 0.02, 0.215, 0.235, 0.245, 2.1],
        [0.32, 0.02, 0.225, 0.255, 0.275, 2.2],
        [0.47, 0.0, 0.185, 0.235, 0.225, 2.3],
        [0.6, -0.035, 0.130, 0.185, 0.158, 2.4],
        [0.74, -0.055, 0.103, 0.150, 0.122, 2.5],
        [0.86, -0.06, 0.092, 0.125, 0.105, 2.5],
        [0.915, -0.06, 0.073, 0.095, 0.082, 2.3],
    ],
    eye: [0.52, 0.40, 0.085, 0.078, 36.0],
    lids: [0.0, 12.0, 8.0],
    brow: 0.2,
    cheek: 0.7,
    pads: 0.8,
    nose: [0.047, 0.038],
    muzzle: [0.085, 0.01, 0.014, 1.0, 1.0, 0.0, 0.0, 0.0, 0.22],
    ears: [0.14, 0.17, 0.12, 0.36, 0.115, 24.0, 4.0],
    lobe: [0.45, 0.35, 30.0, 0.0, 0.3],
    fore: [
        [0.930, -0.020, 0.110],
        [0.660, 0.160, 0.185],
        [0.665, -0.190, 0.335],
        [0.150, 0.100, 0.310],
        [0.055, 0.130, 0.312],
    ],
    hind: [
        [0.730, -0.770, 0.115],
        [0.420, -0.620, 0.235],
        [0.195, -0.900, 0.215],
        [0.055, -0.850, 0.218],
        [0.680, -0.940, 0.075],
    ],
    arm: [0.046, 0.034, 0.030, 0.105, 0.080],
    leg: [0.046, 0.032, 0.028, 0.130, 0.075],
    foot: 0.050,
    tail: [
        [0.700, -0.980, 0.040],
        [0.685, -1.005, 0.038],
        [0.670, -1.030, 0.034],
        [0.656, -1.050, 0.029],
        [0.643, -1.070, 0.023],
        [0.632, -1.085, 0.016],
        [0.624, -1.097, 0.008],
    ],
    soft: 1.2,
};

/// A mouse-eared bat's: smaller, rounder, short in the face, with long ears.
pub const MOUSE_EARED_BAT: Page = Page {
    trunk: [
        [-0.990, 0.740, 0.560, 0.055, 0.500],
        [-0.900, 0.830, 0.400, 0.149, 0.500],
        [-0.730, 0.900, 0.280, 0.204, 0.500],
        [-0.520, 0.940, 0.240, 0.234, 0.500],
        [-0.290, 0.960, 0.240, 0.251, 0.500],
        [-0.080, 0.965, 0.240, 0.253, 0.500],
        [0.060, 0.965, 0.245, 0.235, 0.480],
        [0.200, 0.920, 0.340, 0.196, 0.460],
        [0.300, 0.850, 0.480, 0.123, 0.500],
    ],
    neck: [
        [0.680, 0.070, 0.235, 0.230, 0.192],
        [0.765, 0.180, 0.218, 0.215, 0.186],
        [0.830, 0.265, 0.195, 0.196, 0.177],
        [0.880, 0.335, 0.170, 0.176, 0.165],
        [0.915, 0.395, 0.146, 0.156, 0.152],
    ],
    head: [0.93, 0.36, 2.0, 0.56],
    skull: [
        [0.0, 0.0, 0.17, 0.20, 0.20, 2.0],
        [0.16, 0.02, 0.255, 0.28, 0.295, 2.05],
        [0.34, 0.02, 0.265, 0.30, 0.325, 2.1],
        [0.50, 0.0, 0.225, 0.28, 0.275, 2.2],
        [0.62, -0.035, 0.165, 0.225, 0.205, 2.3],
        [0.73, -0.06, 0.128, 0.180, 0.158, 2.5],
        [0.80, -0.07, 0.110, 0.145, 0.130, 2.4],
        [0.845, -0.07, 0.085, 0.108, 0.095, 2.2],
    ],
    eye: [0.57, 0.40, 0.055, 0.062, 34.0],
    lids: [0.0, 12.0, 8.0],
    brow: 0.1,
    cheek: 0.8,
    pads: 0.9,
    nose: [0.050, 0.036],
    muzzle: [0.085, 0.01, 0.014, 1.0, 1.0, 0.0, 0.0, 0.0, 0.22],
    ears: [0.24, 0.17, 0.19, 0.72, 0.195, 18.0, 10.0],
    lobe: [0.50, 0.30, 24.0, 0.0, 0.3],
    fore: [
        [0.930, -0.020, 0.121],
        [0.660, 0.160, 0.204],
        [0.665, -0.190, 0.369],
        [0.150, 0.100, 0.341],
        [0.055, 0.130, 0.343],
    ],
    hind: [
        [0.730, -0.730, 0.127],
        [0.420, -0.580, 0.259],
        [0.195, -0.860, 0.237],
        [0.055, -0.810, 0.240],
        [0.680, -0.900, 0.075],
    ],
    arm: [0.046, 0.034, 0.030, 0.105, 0.080],
    leg: [0.046, 0.032, 0.028, 0.130, 0.075],
    foot: 0.050,
    tail: [
        [0.680, -0.950, 0.040],
        [0.600, -1.050, 0.034],
        [0.510, -1.140, 0.029],
        [0.420, -1.220, 0.024],
        [0.340, -1.290, 0.020],
        [0.270, -1.360, 0.015],
        [0.220, -1.420, 0.008],
    ],
    soft: 1.2,
};

/// A sugar glider's: a squirrel's body, low and long, with eyes for the night.
pub const SUGAR_GLIDER: Page = Page {
    trunk: [
        [-1.28, 0.74, 0.56, 0.06, 0.5],
        [-1.17, 0.85, 0.42, 0.150, 0.5],
        [-0.98, 0.93, 0.33, 0.200, 0.5],
        [-0.73, 0.96, 0.30, 0.212, 0.5],
        [-0.45, 0.955, 0.30, 0.208, 0.5],
        [-0.17, 0.955, 0.315, 0.196, 0.5],
        [0.05, 0.965, 0.34, 0.180, 0.48],
        [0.18, 0.93, 0.41, 0.152, 0.45],
        [0.27, 0.86, 0.54, 0.095, 0.5],
    ],
    neck: [
        [0.72, 0.05, 0.20, 0.20, 0.155],
        [0.84, 0.15, 0.185, 0.185, 0.150],
        [0.93, 0.235, 0.165, 0.170, 0.142],
        [1.00, 0.305, 0.146, 0.152, 0.133],
        [1.055, 0.365, 0.127, 0.135, 0.123],
    ],
    head: [1.08, 0.33, 6.0, 0.58],
    skull: [
        [0.0, 0.0, 0.15, 0.19, 0.18, 2.0],
        [0.16, 0.02, 0.24, 0.26, 0.275, 2.05],
        [0.34, 0.02, 0.255, 0.285, 0.310, 2.1],
        [0.50, 0.0, 0.215, 0.265, 0.262, 2.2],
        [0.63, -0.04, 0.152, 0.205, 0.182, 2.3],
        [0.76, -0.065, 0.110, 0.152, 0.128, 2.4],
        [0.85, -0.07, 0.090, 0.120, 0.100, 2.4],
        [0.90, -0.07, 0.070, 0.090, 0.075, 2.2],
    ],
    eye: [0.55, 0.36, 0.085, 0.098, 40.0],
    lids: [0.0, 14.0, 9.0],
    brow: 0.0,
    cheek: 0.7,
    pads: 0.8,
    nose: [0.040, 0.032],
    muzzle: [0.085, 0.01, 0.014, 1.0, 1.0, 0.0, 0.0, 0.0, 0.22],
    ears: [0.20, 0.19, 0.17, 0.46, 0.165, 30.0, 6.0],
    lobe: [0.70, 0.20, 26.0, 0.0, 0.3],
    fore: [
        [0.94, -0.02, 0.09],
        [0.62, 0.16, 0.140],
        [0.42, -0.03, 0.160],
        [0.18, 0.045, 0.150],
        [0.062, 0.06, 0.153],
    ],
    hind: [
        [0.72, -0.93, 0.10],
        [0.43, -0.74, 0.175],
        [0.215, -1.03, 0.150],
        [0.062, -0.97, 0.153],
        [0.66, -1.13, 0.075],
    ],
    arm: [0.052, 0.037, 0.032, 0.105, 0.080],
    leg: [0.060, 0.039, 0.033, 0.175, 0.090],
    foot: 0.056,
    tail: [
        [0.72, -1.22, 0.050],
        [0.66, -1.40, 0.062],
        [0.60, -1.60, 0.070],
        [0.58, -1.81, 0.072],
        [0.62, -2.01, 0.066],
        [0.72, -2.18, 0.052],
        [0.85, -2.30, 0.022],
    ],
    soft: 1.1,
};

/// Black skin.
const NIGHT: [f32; 3] = [0.020, 0.016, 0.015];

const fn on(place: Place, ink: Ink, much: f32) -> Stroke {
    Stroke { place, ink, much }
}

const MANTLED: &[Stroke] = &[
    on(Place::Ticks, Ink::Dark, 0.30),
    on(Place::Under, Ink::Ground, 0.40),
    on(Place::Yoke, Ink::Warm, 0.35),
    on(Place::Neck, Ink::Warm, 0.95),
    on(Place::Collar, Ink::Warm, 1.0),
    on(Place::Crest(0.12), Ink::Warm, 0.80),
    on(Place::Socks(0.46), Ink::Dark, 0.95),
    on(Place::Snout(0.44), Ink::Dark, 0.45),
    on(Place::Rims, Ink::Dark, 0.80),
    on(Place::Ears, Ink::Dark, 0.97),
    on(Place::EarsWithin, Ink::Dark, 0.92),
];

/// A spectacled flying fox's: nearly black, in a mantle of gold.
pub const GOLDEN_MANTLE: Coat = Coat {
    name: "golden mantle",
    inks: [
        [0.075, 0.042, 0.026],
        [0.020, 0.015, 0.013],
        [0.450, 0.300, 0.150],
        [0.420, 0.180, 0.045],
        NIGHT,
    ],
    strokes: MANTLED,
};

/// A grey-headed flying fox's.
pub const GREY_HEAD: Coat = Coat {
    name: "grey head",
    inks: [
        [0.110, 0.085, 0.070],
        [0.026, 0.022, 0.022],
        [0.420, 0.400, 0.380],
        [0.430, 0.170, 0.050],
        NIGHT,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Light, 0.25),
        on(Place::Hood, Ink::Light, 0.85),
        on(Place::Collar, Ink::Warm, 1.0),
        on(Place::Neck, Ink::Warm, 0.55),
        on(Place::Socks(0.46), Ink::Dark, 0.95),
        on(Place::Snout(0.50), Ink::Dark, 0.35),
        on(Place::Rims, Ink::Dark, 0.80),
        on(Place::Ears, Ink::Dark, 0.97),
        on(Place::EarsWithin, Ink::Dark, 0.90),
    ],
};

/// A straw-coloured fruit bat's.
pub const STRAW: Coat = Coat {
    name: "straw",
    inks: [
        [0.420, 0.280, 0.130],
        [0.040, 0.028, 0.022],
        [0.620, 0.470, 0.270],
        [0.520, 0.260, 0.070],
        NIGHT,
    ],
    strokes: &[
        on(Place::Ticks, Ink::Light, 0.35),
        on(Place::Under, Ink::Light, 0.45),
        on(Place::Collar, Ink::Warm, 0.80),
        on(Place::Socks(0.46), Ink::Dark, 0.90),
        on(Place::Rims, Ink::Dark, 0.80),
        on(Place::Ears, Ink::Dark, 0.90),
        on(Place::EarsWithin, Ink::Dark, 0.80),
    ],
};

const MOUSY: &[Stroke] = &[
    on(Place::Ticks, Ink::Warm, 0.30),
    on(Place::Under, Ink::Light, 0.90),
    on(Place::Bib, Ink::Light, 0.75),
    on(Place::Cheeks, Ink::Light, 0.40),
    on(Place::Socks(0.44), Ink::Dark, 0.85),
    on(Place::Snout(0.52), Ink::Leather, 0.55),
    on(Place::Rims, Ink::Dark, 0.55),
    on(Place::Ears, Ink::Dark, 0.80),
    on(Place::EarsWithin, Ink::Leather, 0.75),
    on(Place::TailFrom(0.05), Ink::Dark, 0.90),
];

/// A mouse-eared bat's: brown above, off-white below.
pub const MOUSE_BROWN: Coat = Coat {
    name: "mouse brown",
    inks: [
        [0.130, 0.074, 0.042],
        [0.052, 0.035, 0.028],
        [0.600, 0.545, 0.470],
        [0.240, 0.145, 0.080],
        [0.200, 0.115, 0.095],
    ],
    strokes: MOUSY,
};

/// A silver-haired bat's: near black, each hair tipped with frost.
pub const FROSTED: Coat = Coat {
    name: "frosted",
    inks: [
        [0.052, 0.046, 0.046],
        [0.018, 0.016, 0.017],
        [0.330, 0.320, 0.320],
        [0.480, 0.470, 0.470],
        [0.060, 0.045, 0.043],
    ],
    strokes: MOUSY,
};

/// Pink skin.
const PINK: [f32; 3] = [0.560, 0.270, 0.220];

const GLIDERS: &[Stroke] = &[
    on(Place::Ticks, Ink::Light, 0.18),
    on(Place::Under, Ink::Light, 0.95),
    on(Place::Bib, Ink::Light, 0.90),
    on(Place::Cheeks, Ink::Light, 0.75),
    on(Place::Flank, Ink::Dark, 0.35),
    on(Place::Spine(0.050), Ink::Dark, 0.95),
    on(Place::Crest(0.050), Ink::Dark, 0.95),
    on(Place::Blaze(0.050), Ink::Dark, 0.85),
    on(Place::Rims, Ink::Dark, 0.95),
    on(Place::Goggles, Ink::Dark, 0.35),
    on(Place::Ears, Ink::Dark, 0.55),
    on(Place::EarsWithin, Ink::Leather, 0.70),
    on(Place::Socks(0.10), Ink::Leather, 0.55),
    on(Place::TailFrom(0.72), Ink::Dark, 0.90),
];

/// A sugar glider's: grey, with a dark line from the nose to the tail.
pub const SUGAR_GREY: Coat = Coat {
    name: "sugar grey",
    inks: [
        [0.270, 0.255, 0.250],
        [0.034, 0.028, 0.027],
        [0.720, 0.670, 0.570],
        [0.420, 0.330, 0.230],
        PINK,
    ],
    strokes: GLIDERS,
};

/// A honey-coloured one's.
pub const HONEY: Coat = Coat {
    name: "honey glider",
    inks: [
        [0.440, 0.260, 0.135],
        [0.120, 0.052, 0.025],
        [0.780, 0.680, 0.540],
        [0.500, 0.300, 0.150],
        PINK,
    ],
    strokes: GLIDERS,
};

/// A white one's, whose eyes stay dark.
pub const MOONLIGHT: Coat = Coat {
    name: "moonlight",
    inks: [
        [0.780, 0.750, 0.700],
        [0.520, 0.480, 0.430],
        [0.860, 0.840, 0.800],
        [0.700, 0.640, 0.560],
        PINK,
    ],
    strokes: GLIDERS,
};

/// The flying fox.
pub const FLYING_FOX: Species = Species {
    name: "fruit bat",
    family: Family::Bats,
    often: 1.0,
    page: &FRUIT_BAT,
    tall: 0.40,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: [[0.42, 0.22, 0.08], [0.24, 0.11, 0.04]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.022,
        ruff: 0.036,
        belly: 0.018,
        tail: 0.020,
        legs: 0.004,
        face: 0.012,
        ears: 0.003,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[GOLDEN_MANTLE, GREY_HEAD, STRAW],
};

/// The mouse-eared bat.
pub const MOUSE_EARED: Species = Species {
    name: "mouse-eared bat",
    page: &MOUSE_EARED_BAT,
    tall: 0.30,
    iris: [[0.10, 0.06, 0.04], [0.06, 0.035, 0.025]],
    hair: Hair {
        body: 0.026,
        ruff: 0.036,
        belly: 0.020,
        tail: 0.004,
        legs: 0.004,
        face: 0.020,
        ears: 0.003,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[MOUSE_BROWN, FROSTED],
    ..FLYING_FOX
};

/// The sugar glider.
pub const GLIDER: Species = Species {
    name: "sugar glider",
    family: Family::Gliders,
    page: &SUGAR_GLIDER,
    tall: 0.32,
    iris: [[0.10, 0.06, 0.04], [0.05, 0.03, 0.02]],
    hair: Hair {
        body: 0.034,
        ruff: 0.036,
        belly: 0.040,
        tail: 0.075,
        legs: 0.012,
        face: 0.016,
        ears: 0.004,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    born: &[Born::new("whiskers", "fan")],
    coats: &[SUGAR_GREY, HONEY, MOONLIGHT],
    ..FLYING_FOX
};
