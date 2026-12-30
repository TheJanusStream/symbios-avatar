//! How the other mammals go: one row each, as [`super`] has them for the first
//! seven families.

use super::{Fast, Terms};

/// A hare's and a rabbit's: it hops at every speed, both hind feet together
/// past where the fore ones were.
pub(super) const HARE: Terms = Terms {
    up: [0.45, 1.6, 3.0],
    fast: Fast::Hop,
    stride: 2.25,
    walk: [0.45, 0.45],
    pair: 0.25,
    ground: [0.80, 0.70, 0.60],
    low: [0.0, -0.020, -0.045],
    hips: [0.06, 0.08, 0.260],
    withers: [0.05, 0.07, 0.200],
    peel: [0.55, 0.85, 1.0],
    lift: [1.0, 1.1, 1.2],
    fold: [0.75, 0.90, 1.0],
    sway: 0.0,
    flex: 0.62,
    shoulders: 0.0,
    pelvis: 0.0,
    blade: 0.45,
    nod: [0.0, 0.0, 0.0],
    neck: [0.0, 0.0, 0.10],
    level: 0.9,
    steady: [0.5, 0.6, 0.6],
    tail: [0.0, 0.0, 0.0],
    stream: [0.0, 0.0, 0.0],
};

/// A squirrel's and a mouse's: a few quick steps, and then it bounds.
pub(super) const SQUIRREL: Terms = Terms {
    up: [0.35, 1.6, 3.0],
    fast: Fast::Leap,
    stride: 2.10,
    walk: [0.68, 0.58],
    pair: 0.23,
    ground: [0.80, 0.84, 0.88],
    low: [0.010, 0.010, 0.012],
    hips: [0.020, 0.040, 0.210],
    withers: [0.016, 0.036, 0.170],
    peel: [0.55, 0.85, 1.0],
    lift: [0.9, 1.0, 1.1],
    fold: [0.75, 0.90, 1.0],
    sway: 0.10,
    flex: 0.58,
    shoulders: 0.05,
    pelvis: 0.05,
    blade: 0.48,
    nod: [0.02, 0.0, 0.0],
    neck: [0.06, 0.06, 0.12],
    level: 0.9,
    steady: [0.7, 0.7, 0.7],
    tail: [0.05, 0.03, 0.0],
    stream: [0.0, 0.0, 0.0],
};

/// A marten's, a weasel's, an otter's: low and winding at a walk, and away in
/// bounds with the back in an arch.
pub(super) const WEASEL: Terms = Terms {
    up: [0.40, 1.6, 3.0],
    fast: Fast::Leap,
    stride: 2.20,
    walk: [0.68, 0.58],
    pair: 0.22,
    ground: [0.84, 0.88, 0.92],
    low: [0.016, 0.018, 0.012],
    hips: [0.020, 0.040, 0.200],
    withers: [0.016, 0.036, 0.180],
    peel: [0.55, 0.85, 1.0],
    lift: [0.9, 1.0, 1.1],
    fold: [0.75, 0.90, 1.0],
    sway: 0.24,
    flex: 0.76,
    shoulders: 0.10,
    pelvis: 0.08,
    blade: 0.50,
    nod: [0.02, 0.0, 0.0],
    neck: [0.16, 0.12, 0.16],
    level: 0.85,
    steady: [0.8, 0.8, 0.7],
    tail: [0.10, 0.06, 0.02],
    stream: [0.05, 0.10, 0.25],
};

/// A mouse's and an otter's: a weasel's way, and no more of an arch in it than
/// a belly near the ground has room for; its tail comes up behind it.
pub(super) const SCAMPER: Terms = Terms {
    stride: 1.75,
    ground: [0.80, 0.66, 0.62],
    hips: [0.020, 0.036, 0.130],
    withers: [0.016, 0.032, 0.115],
    sway: 0.16,
    flex: 0.34,
    low: [0.010, 0.006, 0.0],
    tail: [0.07, 0.05, 0.02],
    stream: [0.05, 0.25, 0.35],
    ..WEASEL
};

/// A badger's, a hedgehog's, a beaver's: broad and near the ground, it bustles
/// along with quick short steps and rolls a little.
pub(super) const BADGER: Terms = Terms {
    up: [0.50, 3.2, 5.0],
    fast: Fast::Transverse,
    stride: 1.80,
    walk: [0.68, 0.58],
    pair: 0.20,
    ground: [0.70, 0.76, 0.82],
    low: [0.004, 0.006, 0.010],
    hips: [0.014, 0.018, 0.040],
    withers: [0.012, 0.018, 0.044],
    peel: [0.45, 0.70, 0.85],
    lift: [0.9, 0.9, 1.0],
    fold: [0.65, 0.75, 0.80],
    sway: 0.12,
    flex: 0.20,
    shoulders: 0.09,
    pelvis: 0.10,
    blade: 0.46,
    nod: [0.03, 0.01, 0.0],
    neck: [0.06, 0.04, 0.06],
    level: 0.6,
    steady: [0.4, 0.5, 0.5],
    tail: [0.05, 0.05, 0.03],
    stream: [0.0, 0.05, 0.1],
};

/// A badger's with a belly that all but touches: no arch, hardly any rise,
/// and no gallop: quicker steps are all a hedgehog or a beaver has.
pub(super) const TRUNDLE: Terms = Terms {
    up: [0.50, 90.0, 95.0],
    low: [0.0, 0.0, 0.0],
    stride: 1.25,
    ground: [0.66, 0.54, 0.46],
    hips: [0.010, 0.012, 0.020],
    withers: [0.008, 0.010, 0.018],
    peel: [0.45, 0.60, 0.65],
    flex: 0.03,
    ..BADGER
};

/// An elephant's: it walks at every speed, one foot after the other, and only
/// takes longer and quicker steps.
pub(super) const ELEPHANT: Terms = Terms {
    up: [1.60, 90.0, 95.0],
    fast: Fast::Amble,
    stride: 1.22,
    walk: [0.75, 0.50],
    pair: 0.22,
    ground: [0.80, 0.63, 0.46],
    low: [0.0, -0.018, -0.018],
    hips: [0.016, 0.016, 0.016],
    withers: [0.012, 0.012, 0.012],
    peel: [0.32, 0.40, 0.40],
    lift: [0.75, 0.80, 0.80],
    fold: [0.55, 0.60, 0.60],
    sway: 0.05,
    flex: 0.0,
    shoulders: 0.05,
    pelvis: 0.07,
    blade: 0.42,
    nod: [0.045, 0.04, 0.04],
    neck: [0.02, -0.06, -0.10],
    level: 0.4,
    steady: [0.2, 0.2, 0.2],
    tail: [0.08, 0.06, 0.05],
    stream: [0.0, 0.1, 0.2],
};

/// A rhinoceros's and a hippopotamus's: heavy, the head low and still, and
/// quick when it must be.
pub(super) const RHINO: Terms = Terms {
    up: [0.55, 2.4, 3.8],
    fast: Fast::Transverse,
    stride: 1.85,
    walk: [0.72, 0.61],
    pair: 0.22,
    ground: [0.74, 0.80, 0.86],
    low: [0.004, 0.008, 0.020],
    hips: [0.020, 0.030, 0.050],
    withers: [0.016, 0.030, 0.056],
    peel: [0.36, 0.60, 0.75],
    lift: [0.8, 0.9, 1.0],
    fold: [0.55, 0.70, 0.80],
    sway: 0.05,
    flex: 0.14,
    shoulders: 0.06,
    pelvis: 0.07,
    blade: 0.44,
    nod: [0.04, 0.015, 0.0],
    neck: [0.06, 0.0, -0.04],
    level: 0.5,
    steady: [0.4, 0.5, 0.4],
    tail: [0.06, 0.05, 0.03],
    stream: [0.0, 0.2, 0.7],
};

/// A hippopotamus's: a rhinoceros's with next to no room under it.
pub(super) const HIPPO: Terms = Terms {
    up: [0.55, 90.0, 95.0],
    low: [0.0, 0.0, 0.0],
    stride: 1.30,
    ground: [0.60, 0.38, 0.26],
    hips: [0.012, 0.016, 0.022],
    withers: [0.010, 0.014, 0.020],
    flex: 0.03,
    ..RHINO
};

/// A camel's and a llama's: it swings both legs of a side together, and its
/// long neck goes to and fro with them.
pub(super) const CAMEL: Terms = Terms {
    up: [0.55, 2.2, 3.6],
    fast: Fast::Pacing,
    stride: 2.05,
    walk: [0.68, 0.59],
    pair: 0.12,
    ground: [0.80, 0.86, 0.90],
    low: [0.004, 0.004, 0.016],
    hips: [0.030, 0.036, 0.058],
    withers: [0.024, 0.034, 0.062],
    peel: [0.50, 0.80, 0.90],
    lift: [0.95, 1.0, 1.1],
    fold: [0.60, 0.80, 0.90],
    sway: 0.05,
    flex: 0.14,
    shoulders: 0.05,
    pelvis: 0.06,
    blade: 0.45,
    nod: [0.09, 0.03, 0.0],
    neck: [0.06, 0.04, 0.12],
    level: 0.8,
    steady: [0.1, 0.3, 0.3],
    tail: [0.05, 0.04, 0.03],
    stream: [0.0, 0.2, 0.6],
};

/// A giraffe's: a walk with both legs of a side nearly together, and from it
/// straight into a slow rocking gallop, the neck swinging far.
pub(super) const GIRAFFE: Terms = Terms {
    up: [0.55, 1.6, 3.0],
    fast: Fast::Rocking,
    stride: 2.00,
    walk: [0.68, 0.58],
    pair: 0.12,
    ground: [0.78, 0.82, 0.86],
    low: [0.0, 0.0, 0.010],
    hips: [0.022, 0.030, 0.050],
    withers: [0.020, 0.030, 0.056],
    peel: [0.50, 0.80, 0.95],
    lift: [1.0, 1.0, 1.1],
    fold: [0.65, 0.85, 0.95],
    sway: 0.03,
    flex: 0.12,
    shoulders: 0.03,
    pelvis: 0.05,
    blade: 0.42,
    nod: [0.10, 0.05, 0.0],
    neck: [0.12, 0.12, 0.16],
    level: 0.8,
    steady: [0.0, 0.0, 0.0],
    tail: [0.05, 0.04, 0.03],
    stream: [0.0, 0.2, 0.7],
};

/// A tyrannosaurus's and a duckbill's: it strides along level and heavy, and faster it
/// goes on striding, with the least of a spring.
/// Provenance: **the trackways and the bones**: its stride grows with its speed as
/// Alexander has it, its feet hardly leave the ground (Hutchinson 2004), and what a
/// great body does of rising and falling is little beside a small one's.
pub(super) const STRIDER: Terms = Terms {
    up: [0.55, 9.0, 14.0],
    fast: Fast::Run,
    stride: 2.05,
    walk: [0.66, 0.56],
    pair: 0.25,
    ground: [0.94, 0.94, 0.94],
    low: [0.016, 0.034, 0.034],
    hips: [0.026, 0.040, 0.040],
    withers: [0.026, 0.040, 0.040],
    peel: [0.55, 0.80, 0.80],
    lift: [1.9, 2.3, 2.3],
    fold: [0.85, 1.05, 1.05],
    sway: 0.0,
    flex: 0.0,
    shoulders: 0.012,
    pelvis: 0.045,
    blade: 0.0,
    nod: [0.0, 0.0, 0.0],
    neck: [0.03, 0.16, 0.16],
    level: 0.85,
    steady: [0.7, 0.7, 0.7],
    tail: [0.0, 0.0, 0.0],
    stream: [0.0, 0.0, 0.0],
};

/// A raptor's: quick and light, up on its toes, its head still in the air over a body
/// that springs.
/// Provenance: **the literature** on running birds of its build: an ostrich's and an
/// emu's steps, whose hips rise and fall by about a twentieth of their height.
pub(super) const RUNNER: Terms = Terms {
    up: [0.50, 9.0, 14.0],
    stride: 2.20,
    walk: [0.64, 0.54],
    ground: [0.98, 0.98, 0.98],
    low: [0.012, 0.024, 0.024],
    hips: [0.028, 0.060, 0.060],
    withers: [0.028, 0.060, 0.060],
    peel: [0.60, 0.95, 0.95],
    lift: [2.0, 2.7, 2.7],
    fold: [0.95, 1.20, 1.20],
    pelvis: 0.035,
    neck: [0.0, 0.20, 0.20],
    steady: [0.9, 0.9, 0.9],
    ..STRIDER
};
