//! The coats of the birds.

use super::super::coat::{Coat, Ink};
use super::coat::{How, Where, dyed, on};

/// Horn: a dark beak's.
const HORN: [f32; 3] = [0.040, 0.040, 0.046];
/// What is as black as a feather gets.
const BLACK: [f32; 3] = [0.012, 0.012, 0.015];

/// The golden eagle's: dark brown, gold down the neck.
pub const GOLDEN_EAGLE: Coat = Coat {
    name: "golden eagle",
    inks: [
        [0.088, 0.048, 0.026],
        [0.030, 0.018, 0.013],
        [0.330, 0.215, 0.115],
        [0.330, 0.155, 0.045],
        [0.640, 0.400, 0.035],
    ],
    strokes: &[
        on(Where::Hood(1.05), How::Whole, Ink::Warm, 0.75),
        on(Where::Hood(1.05), How::Root(0.55), Ink::Ground, 0.60),
        on(Where::Plumes, How::Whole, Ink::Warm, 0.80),
        on(Where::Plumes, How::Root(0.45), Ink::Ground, 0.65),
        on(Where::Face(0.45), How::Whole, Ink::Ground, 0.45),
        on(Where::Breast(0.2), How::Cloudy, Ink::Dark, 0.35),
        on(Where::Coverts, How::Edge(0.30), Ink::Light, 0.30),
        on(Where::Greater, How::Tip(0.80), Ink::Light, 0.35),
        on(Where::Back, How::Edge(0.25), Ink::Light, 0.20),
        on(Where::Flight, How::Whole, Ink::Dark, 0.65),
        on(Where::Fore, How::Bars(4.0, 0.4), Ink::Light, 0.10),
        on(Where::Lining, How::Bars(5.0, 0.4), Ink::Light, 0.22),
        on(Where::Tail, How::Bars(4.0, 0.45), Ink::Light, 0.28),
        on(Where::Tail, How::Tip(0.78), Ink::Dark, 0.80),
        on(Where::Thigh, How::Whole, Ink::Warm, 0.25),
        dyed(Where::Beak, How::Whole, HORN, 0.95),
        on(Where::Cere(0.22), How::Whole, Ink::Leather, 1.0),
    ],
};

/// The eagle owl's: tawny, streaked and barred with black.
pub const EAGLE_OWL: Coat = Coat {
    name: "eagle owl",
    inks: [
        [0.400, 0.235, 0.105],
        [0.034, 0.022, 0.015],
        [0.620, 0.490, 0.330],
        [0.460, 0.220, 0.070],
        [0.400, 0.300, 0.180],
    ],
    strokes: &[
        on(Where::Belly(0.5), How::Whole, Ink::Light, 0.35),
        on(Where::Upper, How::Vermicule, Ink::Dark, 0.55),
        on(Where::Upper, How::Streak(0.45), Ink::Dark, 0.85),
        on(Where::Nape(0.6), How::Streak(0.5), Ink::Dark, 0.85),
        on(Where::Crown(0.45), How::Streak(0.55), Ink::Dark, 0.80),
        on(Where::Breast(0.55), How::Streak(0.45), Ink::Dark, 0.92),
        on(Where::Belly(0.62), How::Bars(3.0, 0.25), Ink::Dark, 0.45),
        on(Where::Disc(3.2), How::Whole, Ink::Light, 0.55),
        on(Where::Disc(3.2), How::Vermicule, Ink::Dark, 0.25),
        on(Where::Rim(3.3, 0.35), How::Whole, Ink::Dark, 0.85),
        on(Where::Lores, How::Whole, Ink::Light, 0.70),
        on(Where::Plumes, How::Whole, Ink::Dark, 0.90),
        on(Where::Plumes, How::Edge(0.45), Ink::Ground, 0.90),
        on(Where::Flight, How::Bars(6.0, 0.45), Ink::Dark, 0.80),
        on(Where::Lining, How::Whole, Ink::Light, 0.40),
        on(Where::Lining, How::Bars(6.0, 0.35), Ink::Dark, 0.40),
        on(Where::Tail, How::Bars(6.0, 0.45), Ink::Dark, 0.85),
        on(Where::Thigh, How::Whole, Ink::Light, 0.35),
        dyed(Where::Beak, How::Whole, HORN, 0.95),
    ],
};

/// The mallard drake's.
pub const MALLARD: Coat = Coat {
    name: "mallard",
    inks: [
        [0.420, 0.400, 0.370],
        [0.012, 0.012, 0.014],
        [0.820, 0.800, 0.760],
        [0.130, 0.055, 0.028],
        [0.720, 0.230, 0.030],
    ],
    strokes: &[
        on(Where::Belly(0.5), How::Whole, Ink::Light, 0.45),
        on(Where::Flank, How::Vermicule, Ink::Dark, 0.22),
        dyed(Where::Upper, How::Whole, [0.185, 0.155, 0.125], 0.85),
        on(Where::Upper, How::Vermicule, Ink::Light, 0.14),
        on(Where::Breast(0.74), How::Whole, Ink::Warm, 0.97),
        on(Where::Rump, How::Whole, Ink::Dark, 0.95),
        on(Where::Vent, How::Whole, Ink::Dark, 0.95),
        dyed(Where::Hood(1.30), How::Whole, [0.006, 0.090, 0.038], 1.0),
        on(Where::Hood(1.30), How::Sheen, Ink::Dark, 0.9),
        dyed(Where::Face(0.70), How::Whole, [0.010, 0.050, 0.055], 0.5),
        on(Where::Collar(1.26, 0.11), How::Whole, Ink::Light, 1.0),
        dyed(Where::Flight, How::Whole, [0.130, 0.105, 0.085], 0.95),
        dyed(Where::Fore, How::Whole, [0.018, 0.055, 0.330], 0.95),
        on(Where::Fore, How::Tip(0.84), Ink::Dark, 0.95),
        on(Where::Fore, How::Tip(0.92), Ink::Light, 1.0),
        dyed(Where::Coverts, How::Whole, [0.185, 0.160, 0.135], 0.95),
        on(Where::Greater, How::Tip(0.74), Ink::Light, 1.0),
        on(Where::Greater, How::Tip(0.88), Ink::Dark, 0.95),
        on(Where::Lining, How::Whole, Ink::Light, 0.75),
        on(Where::Tail, How::Whole, Ink::Light, 0.75),
        on(Where::TailCoverts, How::Whole, Ink::Dark, 0.95),
        dyed(Where::Beak, How::Whole, [0.480, 0.400, 0.050], 0.95),
        dyed(Where::BeakFrom(0.93), How::Whole, HORN, 0.8),
    ],
};

/// The flamingo's.
pub const FLAMINGO: Coat = Coat {
    name: "flamingo",
    inks: [
        [0.800, 0.330, 0.270],
        [0.020, 0.016, 0.018],
        [0.860, 0.580, 0.520],
        [0.780, 0.090, 0.060],
        [0.740, 0.270, 0.270],
    ],
    strokes: &[
        on(Where::Belly(0.45), How::Whole, Ink::Light, 0.50),
        on(Where::Hood(1.2), How::Whole, Ink::Light, 0.35),
        on(Where::Back, How::Edge(0.3), Ink::Light, 0.35),
        on(Where::Coverts, How::Whole, Ink::Warm, 0.70),
        on(Where::Coverts, How::Edge(0.35), Ink::Light, 0.35),
        on(Where::Flight, How::Whole, Ink::Dark, 0.97),
        on(Where::Inner, How::Whole, Ink::Ground, 0.95),
        on(Where::Lining, How::Whole, Ink::Warm, 0.65),
        on(Where::Lores, How::Whole, Ink::Light, 0.70),
        dyed(Where::Beak, How::Whole, [0.840, 0.480, 0.420], 0.9),
        dyed(Where::BeakFrom(0.52), How::Whole, BLACK, 1.0),
    ],
};

/// The white-headed eagle's: near black, head and tail white, the beak yellow.
pub const WHITE_HEADED: Coat = Coat {
    name: "white-headed eagle",
    inks: [
        [0.052, 0.032, 0.022],
        [0.020, 0.013, 0.011],
        [0.880, 0.860, 0.810],
        [0.150, 0.095, 0.060],
        [0.720, 0.430, 0.030],
    ],
    strokes: &[
        on(Where::Upper, How::Edge(0.30), Ink::Warm, 0.45),
        on(Where::Breast(0.2), How::Edge(0.30), Ink::Warm, 0.40),
        on(Where::Greater, How::Tip(0.85), Ink::Warm, 0.40),
        on(Where::Flight, How::Whole, Ink::Dark, 0.60),
        on(Where::Lining, How::Whole, Ink::Warm, 0.20),
        on(Where::Hood(1.12), How::Whole, Ink::Light, 1.0),
        on(Where::Plumes, How::Whole, Ink::Light, 1.0),
        on(Where::Tail, How::Whole, Ink::Light, 1.0),
        on(Where::TailCoverts, How::Whole, Ink::Light, 0.95),
        on(Where::Vent, How::Whole, Ink::Light, 0.9),
        dyed(Where::Beak, How::Whole, [0.760, 0.470, 0.030], 1.0),
        dyed(Where::Lores, How::Whole, [0.700, 0.560, 0.200], 0.5),
    ],
};

/// The peregrine's: slate above, barred below, a black moustache.
pub const PEREGRINE: Coat = Coat {
    name: "peregrine",
    inks: [
        [0.115, 0.135, 0.165],
        [0.014, 0.015, 0.019],
        [0.800, 0.760, 0.690],
        [0.620, 0.470, 0.320],
        [0.760, 0.520, 0.040],
    ],
    strokes: &[
        on(Where::Upper, How::Bars(3.0, 0.30), Ink::Dark, 0.35),
        on(Where::Upper, How::Edge(0.22), Ink::Light, 0.14),
        on(Where::Breast(0.0), How::Whole, Ink::Light, 1.0),
        on(Where::Belly(0.62), How::Whole, Ink::Light, 1.0),
        on(Where::Flank, How::Whole, Ink::Light, 1.0),
        on(Where::Thigh, How::Whole, Ink::Light, 1.0),
        on(Where::Breast(0.55), How::Whole, Ink::Warm, 0.35),
        on(Where::Belly(0.62), How::Bars(2.0, 0.34), Ink::Dark, 0.85),
        on(Where::Flank, How::Bars(2.0, 0.40), Ink::Dark, 0.88),
        on(Where::Thigh, How::Bars(2.0, 0.30), Ink::Dark, 0.75),
        on(Where::Breast(0.78), How::Streak(0.22), Ink::Dark, 0.70),
        on(Where::Hood(1.70), How::Whole, Ink::Dark, 0.95),
        on(Where::Cheek(2.5), How::Whole, Ink::Light, 1.0),
        on(Where::Throat(1.2), How::Whole, Ink::Light, 1.0),
        on(Where::Moustache(3.3, 0.85), How::Whole, Ink::Dark, 1.0),
        on(Where::Flight, How::Whole, Ink::Dark, 0.60),
        on(Where::Lining, How::Whole, Ink::Light, 0.75),
        on(Where::Lining, How::Bars(7.0, 0.42), Ink::Dark, 0.75),
        on(Where::Tail, How::Bars(8.0, 0.45), Ink::Dark, 0.75),
        on(Where::Tail, How::Tip(0.95), Ink::Light, 0.8),
        on(Where::Lids, How::Whole, Ink::Leather, 0.95),
        dyed(Where::Beak, How::Whole, [0.110, 0.130, 0.160], 0.95),
        dyed(Where::BeakFrom(0.55), How::Whole, HORN, 0.9),
        on(Where::Cere(0.24), How::Whole, Ink::Leather, 1.0),
    ],
};

/// The thunderbird's: storm blue and black, lightning along its feathers.
pub const THUNDER: Coat = Coat {
    name: "thunderbird",
    inks: [
        [0.045, 0.062, 0.110],
        [0.010, 0.012, 0.022],
        [0.820, 0.850, 0.880],
        [0.120, 0.420, 0.680],
        [0.560, 0.390, 0.060],
    ],
    strokes: &[
        on(Where::Upper, How::Edge(0.30), Ink::Warm, 0.42),
        on(Where::Breast(0.0), How::Heart(0.35), Ink::Dark, 0.60),
        on(Where::Breast(0.0), How::Edge(0.32), Ink::Warm, 0.35),
        on(Where::Hood(1.20), How::Whole, Ink::Light, 0.95),
        on(Where::Crown(0.30), How::Whole, Ink::Ground, 0.95),
        on(Where::Stripe(6.0, 2.0, 0.85), How::Whole, Ink::Dark, 0.95),
        on(Where::Collar(1.16, 0.10), How::Whole, Ink::Warm, 0.9),
        on(Where::Thigh, How::Edge(0.35), Ink::Warm, 0.40),
        on(Where::Greater, How::Band(0.62, 0.84), Ink::Light, 0.85),
        on(Where::Median, How::Band(0.60, 0.85), Ink::Warm, 0.70),
        on(Where::Flight, How::Whole, Ink::Dark, 0.75),
        on(Where::Flight, How::Band(0.48, 0.56), Ink::Light, 0.85),
        dyed(Where::Hand, How::Streak(0.13), [0.300, 0.800, 1.000], 0.95),
        dyed(Where::Hand, How::Tip(0.88), [0.300, 0.800, 1.000], 0.55),
        on(Where::Lining, How::Whole, Ink::Warm, 0.35),
        dyed(
            Where::Lining,
            How::Bars(4.0, 0.22),
            [0.400, 0.850, 1.000],
            0.55,
        ),
        on(Where::Tail, How::Whole, Ink::Dark, 0.80),
        on(Where::Tail, How::Band(0.60, 0.72), Ink::Light, 0.95),
        on(Where::Tail, How::Tip(0.86), Ink::Warm, 0.80),
        on(Where::Plumes, How::Whole, Ink::Dark, 0.80),
        on(Where::Plumes, How::Tip(0.62), Ink::Warm, 0.95),
        dyed(Where::Hand, How::Streak(0.10), [0.050, 0.420, 0.900], 0.8),
        dyed(Where::Hand, How::Glow, [0.004, 0.030, 0.070], 0.9),
        dyed(Where::Plumes, How::Ember, [0.010, 0.120, 0.260], 0.9),
        on(Where::Upper, How::Sheen, Ink::Dark, 0.45),
        dyed(Where::Beak, How::Whole, [0.520, 0.360, 0.050], 1.0),
        dyed(Where::BeakFrom(0.62), How::Whole, HORN, 0.95),
    ],
};

/// The phoenix's: crimson that runs through orange to gold, and glows at the ends.
pub const PHOENIX: Coat = Coat {
    name: "phoenix",
    inks: [
        [0.420, 0.026, 0.012],
        [0.085, 0.006, 0.010],
        [1.000, 0.720, 0.180],
        [0.860, 0.170, 0.014],
        [0.640, 0.330, 0.045],
    ],
    strokes: &[
        // Coals: dark at the root of every feather, glowing at its rim.
        on(Where::Upper, How::Root(0.60), Ink::Dark, 0.75),
        on(Where::Upper, How::Edge(0.30), Ink::Warm, 0.85),
        on(Where::Breast(0.55), How::Root(0.50), Ink::Dark, 0.55),
        on(Where::Breast(0.55), How::Edge(0.32), Ink::Warm, 0.80),
        on(Where::Belly(0.55), How::Whole, Ink::Dark, 0.35),
        on(Where::Hood(1.45), How::Edge(0.30), Ink::Warm, 0.80),
        on(Where::Crown(0.34), How::Whole, Ink::Warm, 0.80),
        on(Where::Crown(0.34), How::Edge(0.40), Ink::Light, 0.70),
        on(Where::Lores, How::Whole, Ink::Dark, 0.85),
        on(Where::Stripe(3.4, 1.4, 0.45), How::Whole, Ink::Dark, 0.85),
        on(Where::Thigh, How::Edge(0.35), Ink::Warm, 0.70),
        on(Where::Median, How::Tip(0.70), Ink::Warm, 0.90),
        on(Where::Greater, How::Tip(0.50), Ink::Warm, 0.90),
        on(Where::Greater, How::Tip(0.88), Ink::Light, 0.90),
        on(Where::Flight, How::Root(0.45), Ink::Dark, 0.80),
        on(Where::Flight, How::Tip(0.55), Ink::Warm, 0.95),
        on(Where::Flight, How::Tip(0.84), Ink::Light, 0.95),
        on(Where::Lining, How::Tip(0.40), Ink::Warm, 0.85),
        on(Where::Lining, How::Tip(0.80), Ink::Light, 0.80),
        on(Where::Tail, How::Root(0.45), Ink::Dark, 0.70),
        on(Where::Tail, How::Tip(0.50), Ink::Warm, 0.95),
        on(Where::Tail, How::Tip(0.84), Ink::Light, 0.95),
        on(Where::Plumes, How::Whole, Ink::Warm, 0.75),
        on(Where::Plumes, How::Root(0.40), Ink::Ground, 0.80),
        on(Where::Plumes, How::Tip(0.72), Ink::Light, 0.95),
        dyed(Where::Plume(0), How::Tip(0.80), [1.000, 0.940, 0.720], 0.90),
        on(Where::Plume(1), How::Spot(0.93, 0.62), Ink::Light, 1.0),
        on(Where::Plume(1), How::Spot(0.93, 0.44), Ink::Ground, 1.0),
        dyed(
            Where::Plume(1),
            How::Spot(0.93, 0.24),
            [0.050, 0.140, 0.420],
            1.0,
        ),
        dyed(Where::Flight, How::Ember, [0.850, 0.200, 0.010], 0.75),
        dyed(Where::Lining, How::Ember, [0.850, 0.220, 0.015], 0.75),
        dyed(Where::Greater, How::Ember, [0.600, 0.110, 0.006], 0.55),
        dyed(Where::Tail, How::Ember, [0.850, 0.200, 0.010], 0.75),
        dyed(Where::Plumes, How::Ember, [0.900, 0.230, 0.012], 0.80),
        dyed(Where::Hood(1.45), How::Ember, [0.300, 0.050, 0.004], 0.50),
        dyed(Where::Beak, How::Whole, [0.660, 0.360, 0.050], 1.0),
        dyed(Where::BeakFrom(0.65), How::Whole, HORN, 0.7),
    ],
};

/// The barn owl's: gold dusted with grey above, white below, a white heart.
pub const BARN_OWL: Coat = Coat {
    name: "barn owl",
    inks: [
        [0.640, 0.390, 0.150],
        [0.130, 0.075, 0.045],
        [0.900, 0.870, 0.800],
        [0.330, 0.310, 0.310],
        [0.560, 0.430, 0.330],
    ],
    strokes: &[
        on(Where::Breast(0.0), How::Whole, Ink::Light, 0.95),
        on(Where::Throat(1.02), How::Whole, Ink::Light, 1.0),
        on(Where::Belly(0.62), How::Whole, Ink::Light, 1.0),
        on(Where::Flank, How::Whole, Ink::Light, 0.90),
        on(Where::Thigh, How::Whole, Ink::Light, 0.95),
        on(Where::Upper, How::Cloudy, Ink::Warm, 0.75),
        on(Where::Upper, How::Vermicule, Ink::Warm, 0.35),
        on(Where::Upper, How::Drop(0.30), Ink::Dark, 0.80),
        on(Where::Upper, How::Drop(0.17), Ink::Light, 0.95),
        on(Where::Crown(0.55), How::Cloudy, Ink::Warm, 0.60),
        on(Where::Crown(0.55), How::Drop(0.25), Ink::Dark, 0.60),
        on(Where::Breast(0.3), How::Drop(0.16), Ink::Dark, 0.55),
        on(Where::Disc(5.2), How::Whole, Ink::Light, 1.0),
        on(Where::Rim(5.4, 0.55), How::Whole, Ink::Ground, 1.0),
        on(Where::Rim(5.4, 0.55), How::Edge(0.5), Ink::Dark, 0.55),
        on(Where::Lores, How::Whole, Ink::Ground, 0.45),
        on(Where::Lids, How::Whole, Ink::Ground, 0.35),
        on(Where::Flight, How::Bars(5.0, 0.28), Ink::Warm, 0.70),
        on(Where::Lining, How::Whole, Ink::Light, 0.95),
        on(Where::Tail, How::Whole, Ink::Light, 0.35),
        on(Where::Tail, How::Bars(5.0, 0.22), Ink::Warm, 0.80),
        dyed(Where::Beak, How::Whole, [0.700, 0.580, 0.470], 1.0),
    ],
};

/// The snowy owl's: white, a few dark bars.
pub const SNOWY_OWL: Coat = Coat {
    name: "snowy owl",
    inks: [
        [0.880, 0.880, 0.870],
        [0.060, 0.052, 0.050],
        [0.940, 0.940, 0.930],
        [0.560, 0.530, 0.490],
        [0.420, 0.390, 0.340],
    ],
    strokes: &[
        on(Where::Upper, How::Bars(2.0, 0.16), Ink::Dark, 0.62),
        on(Where::Breast(0.1), How::Bars(2.0, 0.10), Ink::Dark, 0.34),
        on(Where::Flank, How::Bars(2.0, 0.14), Ink::Dark, 0.45),
        on(Where::Crown(0.50), How::Drop(0.22), Ink::Dark, 0.55),
        on(Where::Nape(0.5), How::Drop(0.20), Ink::Dark, 0.45),
        on(Where::Hood(1.75), How::Some(0.5), Ink::Light, 0.90),
        on(Where::Face(0.35), How::Whole, Ink::Light, 1.0),
        on(Where::Flight, How::Bars(5.0, 0.15), Ink::Dark, 0.62),
        on(Where::Tail, How::Bars(4.0, 0.14), Ink::Dark, 0.55),
        on(Where::Lining, How::Whole, Ink::Light, 0.9),
        dyed(Where::Beak, How::Whole, BLACK, 0.95),
    ],
};

/// The greylag's: ash brown in pale edges, an orange bill.
pub const GREYLAG: Coat = Coat {
    name: "greylag",
    inks: [
        [0.260, 0.215, 0.170],
        [0.075, 0.062, 0.052],
        [0.780, 0.750, 0.700],
        [0.380, 0.330, 0.270],
        [0.700, 0.260, 0.110],
    ],
    strokes: &[
        on(Where::Belly(0.5), How::Whole, Ink::Light, 0.45),
        on(Where::Breast(0.4), How::Edge(0.35), Ink::Light, 0.35),
        on(Where::Flank, How::Edge(0.28), Ink::Light, 0.60),
        on(Where::Upper, How::Heart(0.3), Ink::Dark, 0.35),
        on(Where::Upper, How::Edge(0.26), Ink::Light, 0.65),
        on(Where::Nape(0.35), How::Whole, Ink::Dark, 0.25),
        on(Where::Collar(1.5, 0.8), How::Streak(0.35), Ink::Dark, 0.35),
        on(Where::Flight, How::Whole, Ink::Dark, 0.75),
        on(Where::Lining, How::Whole, Ink::Warm, 0.55),
        on(Where::Vent, How::Whole, Ink::Light, 1.0),
        on(Where::Rump, How::Whole, Ink::Light, 0.75),
        on(Where::TailCoverts, How::Whole, Ink::Light, 0.95),
        on(Where::Tail, How::Tip(0.74), Ink::Light, 0.95),
        dyed(Where::Lids, How::Whole, [0.700, 0.300, 0.140], 0.75),
        dyed(Where::Beak, How::Whole, [0.760, 0.290, 0.080], 1.0),
        dyed(
            Where::BeakFrom(0.88),
            How::Whole,
            [0.800, 0.700, 0.620],
            0.8,
        ),
    ],
};

/// The farm's white goose.
pub const WHITE_GOOSE: Coat = Coat {
    name: "white goose",
    inks: [
        [0.880, 0.870, 0.840],
        [0.400, 0.380, 0.350],
        [0.930, 0.925, 0.910],
        [0.800, 0.760, 0.680],
        [0.800, 0.300, 0.045],
    ],
    strokes: &[
        on(Where::Hood(1.4), How::Whole, Ink::Warm, 0.18),
        dyed(Where::Lids, How::Whole, [0.780, 0.340, 0.080], 0.85),
        dyed(Where::Beak, How::Whole, [0.820, 0.310, 0.035], 1.0),
    ],
};

/// The mute swan's: white all over, orange and black before the eyes.
pub const SWAN: Coat = Coat {
    name: "mute swan",
    inks: [
        [0.910, 0.905, 0.885],
        [0.014, 0.013, 0.014],
        [0.950, 0.945, 0.935],
        [0.780, 0.680, 0.480],
        [0.045, 0.042, 0.042],
    ],
    strokes: &[
        on(Where::Hood(1.6), How::Whole, Ink::Warm, 0.16),
        on(Where::Lores, How::Whole, Ink::Dark, 1.0),
        dyed(Where::Beak, How::Whole, [0.800, 0.250, 0.040], 1.0),
        on(Where::Cere(0.17), How::Whole, Ink::Dark, 1.0),
        on(Where::BeakFrom(0.95), How::Whole, Ink::Dark, 0.9),
        on(Where::LowerBeak, How::Whole, Ink::Dark, 0.7),
    ],
};

/// The black swan's.
pub const BLACK_SWAN: Coat = Coat {
    name: "black swan",
    inks: [
        [0.022, 0.021, 0.024],
        [0.009, 0.009, 0.010],
        [0.880, 0.870, 0.850],
        [0.080, 0.074, 0.074],
        [0.040, 0.038, 0.038],
    ],
    strokes: &[
        on(Where::Upper, How::Edge(0.26), Ink::Warm, 0.65),
        on(Where::Flank, How::Edge(0.26), Ink::Warm, 0.45),
        on(Where::Hand, How::Whole, Ink::Light, 1.0),
        dyed(Where::Lores, How::Whole, [0.560, 0.045, 0.030], 0.95),
        dyed(Where::Beak, How::Whole, [0.620, 0.040, 0.028], 1.0),
        dyed(
            Where::BeakFrom(0.80),
            How::Whole,
            [0.880, 0.800, 0.760],
            0.9,
        ),
        dyed(
            Where::BeakFrom(0.90),
            How::Whole,
            [0.620, 0.060, 0.045],
            1.0,
        ),
    ],
};

/// The grey heron's.
pub const HERON: Coat = Coat {
    name: "grey heron",
    inks: [
        [0.330, 0.355, 0.385],
        [0.016, 0.017, 0.022],
        [0.840, 0.835, 0.820],
        [0.520, 0.545, 0.570],
        [0.240, 0.200, 0.130],
    ],
    strokes: &[
        on(Where::Belly(0.55), How::Whole, Ink::Light, 0.92),
        on(Where::Breast(0.3), How::Whole, Ink::Light, 0.95),
        on(Where::Hood(1.02), How::Whole, Ink::Light, 0.72),
        on(Where::Hood(1.75), How::Whole, Ink::Light, 0.95),
        on(Where::Throat(1.02), How::Whole, Ink::Light, 1.0),
        on(Where::Throat(1.05), How::Streak(0.45), Ink::Dark, 0.75),
        on(Where::Stripe(9.0, -0.6, 0.85), How::Whole, Ink::Dark, 1.0),
        on(Where::Upper, How::Edge(0.25), Ink::Warm, 0.40),
        on(Where::Lesser, How::Whole, Ink::Light, 0.25),
        on(Where::Flight, How::Whole, Ink::Dark, 0.85),
        on(Where::Inner, How::Whole, Ink::Ground, 0.85),
        on(Where::Lining, How::Whole, Ink::Warm, 0.55),
        on(Where::Plume(0), How::Whole, Ink::Dark, 1.0),
        on(Where::Plume(1), How::Whole, Ink::Light, 0.95),
        dyed(Where::Lores, How::Whole, [0.520, 0.500, 0.140], 0.75),
        dyed(Where::Beak, How::Whole, [0.680, 0.440, 0.090], 1.0),
    ],
};

/// The crane's: snow, a black throat and black over the tail, a red crown.
pub const CRANE: Coat = Coat {
    name: "red-crowned crane",
    inks: [
        [0.900, 0.895, 0.880],
        [0.014, 0.014, 0.017],
        [0.940, 0.935, 0.925],
        [0.600, 0.020, 0.018],
        [0.060, 0.060, 0.062],
    ],
    strokes: &[
        on(Where::Hood(1.22), How::Whole, Ink::Dark, 1.0),
        on(Where::Nape(0.42), How::Whole, Ink::Light, 1.0),
        on(Where::Crown(0.75), How::Whole, Ink::Light, 1.0),
        on(Where::Lores, How::Whole, Ink::Dark, 0.95),
        on(Where::Crown(0.36), How::Whole, Ink::Warm, 1.0),
        on(Where::Fore, How::Whole, Ink::Dark, 1.0),
        on(Where::Inner, How::Whole, Ink::Dark, 1.0),
        on(Where::Plumes, How::Whole, Ink::Dark, 1.0),
        dyed(Where::Beak, How::Whole, [0.330, 0.330, 0.200], 1.0),
    ],
};

/// The raven's: black, blue and violet where it shines.
pub const RAVEN: Coat = Coat {
    name: "raven",
    inks: [
        [0.014, 0.014, 0.018],
        [0.006, 0.006, 0.008],
        [0.060, 0.070, 0.095],
        [0.028, 0.022, 0.050],
        [0.018, 0.018, 0.020],
    ],
    strokes: &[
        on(Where::All, How::Edge(0.28), Ink::Light, 0.50),
        on(Where::Upper, How::Heart(0.3), Ink::Warm, 0.70),
        dyed(Where::Flight, How::Lead, [0.018, 0.032, 0.062], 0.75),
        on(Where::Throat(1.05), How::Streak(0.35), Ink::Light, 0.45),
        on(Where::All, How::Sheen, Ink::Dark, 0.85),
        dyed(Where::Beak, How::Whole, [0.020, 0.020, 0.023], 1.0),
    ],
};

/// The magpie's: black and white, its wings blue and its tail green.
pub const MAGPIE: Coat = Coat {
    name: "magpie",
    inks: [
        [0.012, 0.012, 0.015],
        [0.006, 0.006, 0.008],
        [0.880, 0.875, 0.860],
        [0.012, 0.060, 0.190],
        [0.018, 0.018, 0.020],
    ],
    strokes: &[
        on(Where::Belly(0.45), How::Whole, Ink::Light, 1.0),
        on(Where::Breast(0.72), How::Whole, Ink::Ground, 1.0),
        on(Where::Vent, How::Whole, Ink::Ground, 1.0),
        on(Where::Thigh, How::Whole, Ink::Ground, 1.0),
        on(Where::Lesser, How::Whole, Ink::Light, 1.0),
        dyed(Where::Back, How::Edge(0.3), [0.020, 0.045, 0.080], 0.6),
        on(Where::Shoulder, How::Whole, Ink::Light, 1.0),
        dyed(Where::Median, How::Whole, [0.010, 0.050, 0.110], 0.9),
        dyed(Where::Greater, How::Whole, [0.010, 0.060, 0.170], 0.95),
        on(Where::Fore, How::Whole, Ink::Warm, 1.0),
        on(Where::Hand, How::Heart(0.30), Ink::Light, 0.95),
        dyed(Where::Tail, How::Whole, [0.010, 0.080, 0.050], 1.0),
        dyed(Where::Tail, How::Tip(0.76), [0.060, 0.020, 0.110], 0.9),
        dyed(Where::Tail, How::Tip(0.92), [0.010, 0.015, 0.045], 0.9),
        on(Where::Hood(0.95), How::Sheen, Ink::Dark, 0.6),
        on(Where::Fore, How::Sheen, Ink::Dark, 0.9),
        on(Where::Greater, How::Sheen, Ink::Dark, 0.9),
        on(Where::Tail, How::Sheen, Ink::Dark, 0.95),
        dyed(Where::Beak, How::Whole, [0.016, 0.016, 0.018], 1.0),
    ],
};

/// The robin's: a red face and breast on brown and white.
pub const ROBIN: Coat = Coat {
    name: "robin",
    inks: [
        [0.170, 0.115, 0.055],
        [0.075, 0.050, 0.026],
        [0.780, 0.740, 0.650],
        [0.620, 0.150, 0.018],
        [0.060, 0.038, 0.026],
    ],
    strokes: &[
        on(Where::Belly(0.45), How::Whole, Ink::Light, 1.0),
        on(Where::Vent, How::Whole, Ink::Light, 1.0),
        on(Where::Breast(0.76), How::Whole, Ink::Warm, 1.0),
        on(Where::Throat(0.80), How::Whole, Ink::Warm, 1.0),
        on(Where::Face(0.42), How::Whole, Ink::Warm, 1.0),
        on(Where::Crown(0.30), How::Whole, Ink::Ground, 1.0),
        on(Where::Flight, How::Whole, Ink::Dark, 0.55),
        on(Where::Flight, How::Edge(0.22), Ink::Ground, 0.8),
        on(Where::Tail, How::Whole, Ink::Dark, 0.4),
        dyed(Where::Greater, How::Tip(0.88), [0.520, 0.330, 0.120], 0.6),
        dyed(Where::Beak, How::Whole, [0.030, 0.024, 0.020], 1.0),
    ],
};

/// The eastern bluebird's: blue above, rust before, white below.
pub const BLUEBIRD: Coat = Coat {
    name: "bluebird",
    inks: [
        [0.025, 0.125, 0.480],
        [0.012, 0.040, 0.170],
        [0.850, 0.840, 0.810],
        [0.480, 0.150, 0.045],
        [0.030, 0.026, 0.026],
    ],
    strokes: &[
        on(Where::Belly(0.45), How::Whole, Ink::Light, 1.0),
        on(Where::Vent, How::Whole, Ink::Light, 1.0),
        on(Where::Breast(0.62), How::Whole, Ink::Warm, 1.0),
        on(Where::Throat(0.70), How::Whole, Ink::Warm, 0.9),
        on(Where::Hand, How::Whole, Ink::Dark, 0.7),
        on(Where::Hand, How::Edge(0.25), Ink::Ground, 0.9),
        on(Where::Back, How::Edge(0.25), Ink::Dark, 0.25),
        on(Where::Lores, How::Whole, Ink::Dark, 0.6),
        dyed(Where::Beak, How::Whole, [0.020, 0.018, 0.020], 1.0),
    ],
};

/// The blue tit's: a blue cap, a line through the eye, yellow below.
pub const BLUE_TIT: Coat = Coat {
    name: "blue tit",
    inks: [
        [0.190, 0.270, 0.090],
        [0.012, 0.026, 0.085],
        [0.880, 0.885, 0.860],
        [0.800, 0.610, 0.060],
        [0.050, 0.070, 0.110],
    ],
    strokes: &[
        on(Where::Belly(0.45), How::Whole, Ink::Warm, 1.0),
        on(Where::Vent, How::Whole, Ink::Warm, 0.8),
        on(Where::Breast(0.70), How::Whole, Ink::Warm, 1.0),
        on(Where::Hood(1.45), How::Whole, Ink::Light, 1.0),
        dyed(Where::Crown(0.27), How::Whole, [0.020, 0.150, 0.560], 1.0),
        on(Where::Stripe(6.0, 4.0, 0.75), How::Whole, Ink::Dark, 1.0),
        on(Where::Collar(1.35, 0.16), How::Whole, Ink::Dark, 1.0),
        on(Where::Throat(1.7), How::Whole, Ink::Dark, 0.95),
        dyed(Where::Coverts, How::Whole, [0.020, 0.140, 0.470], 0.95),
        dyed(Where::Flight, How::Whole, [0.030, 0.110, 0.300], 0.95),
        on(Where::Greater, How::Tip(0.80), Ink::Light, 1.0),
        dyed(Where::Tail, How::Whole, [0.020, 0.130, 0.430], 0.95),
        dyed(Where::Beak, How::Whole, [0.030, 0.034, 0.042], 1.0),
    ],
};

/// The house sparrow's, the cock's: a grey cap, a black bib, a streaked back.
pub const SPARROW: Coat = Coat {
    name: "sparrow",
    inks: [
        [0.260, 0.130, 0.050],
        [0.035, 0.024, 0.018],
        [0.520, 0.480, 0.420],
        [0.230, 0.085, 0.028],
        [0.260, 0.150, 0.100],
    ],
    strokes: &[
        on(Where::Belly(0.45), How::Whole, Ink::Light, 1.0),
        on(Where::Vent, How::Whole, Ink::Light, 1.0),
        on(Where::Breast(0.60), How::Whole, Ink::Light, 1.0),
        on(Where::Hood(1.2), How::Whole, Ink::Warm, 1.0),
        dyed(Where::Cheek(3.4), How::Whole, [0.600, 0.570, 0.520], 1.0),
        dyed(Where::Crown(0.22), How::Whole, [0.150, 0.140, 0.130], 1.0),
        on(Where::Throat(1.05), How::Whole, Ink::Dark, 1.0),
        on(Where::Lores, How::Whole, Ink::Dark, 1.0),
        on(Where::Back, How::Streak(0.45), Ink::Dark, 0.9),
        on(Where::Coverts, How::Heart(0.30), Ink::Dark, 0.6),
        on(Where::Median, How::Tip(0.70), Ink::Light, 1.0),
        on(Where::Flight, How::Heart(0.25), Ink::Dark, 0.85),
        on(Where::Tail, How::Whole, Ink::Dark, 0.7),
        dyed(Where::Beak, How::Whole, [0.030, 0.028, 0.030], 1.0),
    ],
};

/// The sun crow's: a raven's black with the sun behind every feather.
pub const SUN_CROW: Coat = Coat {
    name: "sun crow",
    inks: [
        [0.016, 0.012, 0.012],
        [0.006, 0.005, 0.006],
        [0.950, 0.560, 0.090],
        [0.560, 0.120, 0.018],
        [0.600, 0.300, 0.040],
    ],
    strokes: &[
        on(Where::Upper, How::Edge(0.24), Ink::Warm, 0.75),
        on(Where::Breast(0.0), How::Edge(0.24), Ink::Warm, 0.50),
        on(Where::Flight, How::Tip(0.70), Ink::Warm, 0.95),
        on(Where::Flight, How::Tip(0.88), Ink::Light, 0.95),
        on(Where::Tail, How::Tip(0.70), Ink::Warm, 0.95),
        on(Where::Tail, How::Tip(0.88), Ink::Light, 0.95),
        on(Where::Greater, How::Tip(0.80), Ink::Light, 0.80),
        on(Where::Collar(1.12, 0.13), How::Whole, Ink::Light, 0.90),
        dyed(Where::Flight, How::Ember, [0.700, 0.160, 0.008], 0.70),
        dyed(Where::Tail, How::Ember, [0.700, 0.160, 0.008], 0.70),
        on(Where::All, How::Sheen, Ink::Dark, 0.70),
        dyed(Where::Beak, How::Whole, [0.560, 0.280, 0.035], 0.95),
    ],
};

/// The scarlet macaw's.
pub const SCARLET_MACAW: Coat = Coat {
    name: "scarlet macaw",
    inks: [
        [0.610, 0.020, 0.016],
        [0.018, 0.018, 0.022],
        [0.860, 0.830, 0.780],
        [0.830, 0.520, 0.020],
        [0.120, 0.110, 0.105],
    ],
    strokes: &[
        dyed(Where::Rump, How::Whole, [0.080, 0.300, 0.620], 0.95),
        dyed(Where::Vent, How::Whole, [0.080, 0.260, 0.560], 0.90),
        on(Where::Greater, How::Whole, Ink::Warm, 1.0),
        on(Where::Median, How::Whole, Ink::Warm, 1.0),
        dyed(Where::Greater, How::Tip(0.72), [0.050, 0.340, 0.080], 0.9),
        dyed(Where::Flight, How::Whole, [0.015, 0.080, 0.440], 1.0),
        on(Where::Lining, How::Whole, Ink::Ground, 0.85),
        dyed(Where::Outer, How::Whole, [0.030, 0.150, 0.520], 0.9),
        dyed(Where::TailCoverts, How::Whole, [0.080, 0.300, 0.620], 0.95),
        on(Where::Cheek(3.1), How::Whole, Ink::Light, 1.0),
        on(Where::Lids, How::Whole, Ink::Light, 1.0),
        on(Where::Lores, How::Whole, Ink::Light, 1.0),
        on(Where::UpperBeak, How::Whole, Ink::Light, 1.0),
        on(Where::BeakFrom(0.80), How::Whole, Ink::Dark, 0.85),
        on(Where::LowerBeak, How::Whole, Ink::Dark, 1.0),
    ],
};

/// The blue and yellow macaw's.
pub const BLUE_MACAW: Coat = Coat {
    name: "blue macaw",
    inks: [
        [0.020, 0.260, 0.560],
        [0.014, 0.015, 0.018],
        [0.860, 0.840, 0.800],
        [0.860, 0.420, 0.012],
        [0.085, 0.080, 0.080],
    ],
    strokes: &[
        on(Where::Breast(0.0), How::Whole, Ink::Warm, 1.0),
        on(Where::Belly(0.62), How::Whole, Ink::Warm, 1.0),
        on(Where::Flank, How::Whole, Ink::Warm, 0.95),
        on(Where::Thigh, How::Whole, Ink::Warm, 0.90),
        on(Where::Throat(1.0), How::Whole, Ink::Warm, 1.0),
        on(Where::Upper, How::Edge(0.25), Ink::Dark, 0.18),
        dyed(Where::Face(0.42), How::Whole, [0.080, 0.360, 0.140], 0.75),
        dyed(Where::Flight, How::Whole, [0.012, 0.095, 0.460], 0.85),
        on(Where::Lining, How::Whole, Ink::Warm, 0.90),
        dyed(Where::Tail, How::Whole, [0.014, 0.130, 0.500], 0.75),
        on(Where::Cheek(3.1), How::Whole, Ink::Light, 1.0),
        on(Where::Lids, How::Whole, Ink::Light, 1.0),
        on(Where::Lores, How::Whole, Ink::Light, 1.0),
        on(Where::Throat(2.15), How::Whole, Ink::Dark, 0.95),
        dyed(Where::Beak, How::Whole, BLACK, 1.0),
    ],
};

/// The cockatoo's: white, its crest sulphur yellow.
pub const COCKATOO: Coat = Coat {
    name: "sulphur-crested cockatoo",
    inks: [
        [0.910, 0.905, 0.880],
        [0.020, 0.020, 0.023],
        [0.945, 0.940, 0.925],
        [0.880, 0.660, 0.045],
        [0.070, 0.066, 0.066],
    ],
    strokes: &[
        on(Where::Cheek(1.6), How::Whole, Ink::Warm, 0.22),
        on(Where::Lining, How::Whole, Ink::Warm, 0.38),
        on(Where::Plumes, How::Whole, Ink::Warm, 0.97),
        dyed(Where::Beak, How::Whole, [0.030, 0.030, 0.033], 1.0),
    ],
};

/// The amazon's: green, yellow about the face, red in the wing.
pub const AMAZON: Coat = Coat {
    name: "green parrot",
    inks: [
        [0.050, 0.270, 0.030],
        [0.010, 0.050, 0.020],
        [0.250, 0.480, 0.050],
        [0.850, 0.600, 0.030],
        [0.300, 0.270, 0.230],
    ],
    strokes: &[
        on(Where::Breast(0.0), How::Whole, Ink::Light, 0.35),
        on(Where::Nape(0.6), How::Edge(0.25), Ink::Dark, 0.75),
        on(Where::Back, How::Edge(0.20), Ink::Dark, 0.55),
        on(Where::Coverts, How::Edge(0.22), Ink::Light, 0.35),
        on(Where::Face(0.42), How::Whole, Ink::Warm, 0.95),
        dyed(Where::Face(0.78), How::Whole, [0.080, 0.330, 0.560], 0.90),
        dyed(Where::Lesser, How::Some(0.35), [0.600, 0.030, 0.020], 0.9),
        dyed(Where::Fore, How::Lead, [0.600, 0.030, 0.020], 0.95),
        dyed(Where::Hand, How::Tip(0.45), [0.010, 0.040, 0.200], 0.90),
        on(Where::Lining, How::Whole, Ink::Light, 0.35),
        on(Where::Tail, How::Tip(0.62), Ink::Light, 0.90),
        dyed(Where::Beak, How::Whole, [0.055, 0.052, 0.050], 0.95),
        dyed(Where::Cere(0.30), How::Whole, [0.420, 0.300, 0.200], 0.6),
    ],
};

/// The brown hen's.
pub const BROWN_HEN: Coat = Coat {
    name: "brown hen",
    inks: [
        [0.380, 0.140, 0.045],
        [0.035, 0.022, 0.018],
        [0.640, 0.360, 0.150],
        [0.560, 0.250, 0.070],
        [0.640, 0.440, 0.160],
    ],
    strokes: &[
        on(Where::Hood(0.98), How::Whole, Ink::Warm, 0.80),
        on(Where::Hood(0.98), How::Streak(0.30), Ink::Dark, 0.35),
        on(Where::Upper, How::Edge(0.24), Ink::Light, 0.55),
        on(Where::Upper, How::Vermicule, Ink::Dark, 0.18),
        on(Where::Belly(0.5), How::Whole, Ink::Light, 0.35),
        on(Where::Flight, How::Whole, Ink::Dark, 0.35),
        on(Where::Tail, How::Tip(0.35), Ink::Dark, 0.80),
        dyed(Where::Face(0.42), How::Whole, COMB, 0.95),
        dyed(Where::Flesh, How::Whole, COMB, 1.0),
        dyed(Where::Beak, How::Whole, [0.560, 0.360, 0.160], 1.0),
    ],
};

/// The white hen's.
pub const WHITE_HEN: Coat = Coat {
    name: "white hen",
    inks: [
        [0.880, 0.865, 0.820],
        [0.300, 0.280, 0.250],
        [0.930, 0.920, 0.890],
        [0.780, 0.700, 0.540],
        [0.720, 0.460, 0.080],
    ],
    strokes: &[
        on(Where::Hood(0.98), How::Whole, Ink::Warm, 0.15),
        dyed(Where::Face(0.42), How::Whole, COMB, 0.95),
        dyed(Where::Flesh, How::Whole, COMB, 1.0),
        dyed(Where::Beak, How::Whole, [0.700, 0.480, 0.150], 1.0),
    ],
};

/// The red of comb and wattles.
const COMB: [f32; 3] = [0.560, 0.018, 0.016];

/// The farm rooster's: gold before, red over the back, green in the tail.
pub const RED_ROOSTER: Coat = Coat {
    name: "red rooster",
    inks: [
        [0.300, 0.050, 0.018],
        [0.014, 0.014, 0.016],
        [0.780, 0.360, 0.045],
        [0.460, 0.110, 0.022],
        [0.640, 0.430, 0.090],
    ],
    strokes: &[
        on(Where::Breast(0.0), How::Whole, Ink::Dark, 0.95),
        on(Where::Belly(0.60), How::Whole, Ink::Dark, 0.95),
        on(Where::Flank, How::Whole, Ink::Dark, 0.85),
        on(Where::Thigh, How::Whole, Ink::Dark, 0.90),
        on(Where::Hood(0.90), How::Whole, Ink::Warm, 1.0),
        on(Where::Hood(1.15), How::Whole, Ink::Light, 0.85),
        on(Where::Hood(0.90), How::Streak(0.22), Ink::Dark, 0.45),
        on(Where::Rump, How::Whole, Ink::Light, 0.85),
        dyed(Where::Greater, How::Whole, [0.012, 0.050, 0.060], 1.0),
        dyed(Where::Median, How::Whole, [0.020, 0.018, 0.020], 0.90),
        on(Where::Fore, How::Whole, Ink::Warm, 0.85),
        on(Where::Hand, How::Whole, Ink::Dark, 0.75),
        dyed(Where::Tail, How::Whole, [0.008, 0.035, 0.030], 1.0),
        on(Where::TailCoverts, How::Whole, Ink::Dark, 0.95),
        dyed(Where::Plume(0), How::Whole, [0.007, 0.070, 0.048], 1.0),
        dyed(
            Where::Plume(0),
            How::Edge(0.35),
            [0.012, 0.030, 0.085],
            0.75,
        ),
        on(Where::Plume(0), How::Sheen, Ink::Dark, 1.0),
        on(Where::Tail, How::Sheen, Ink::Dark, 0.9),
        on(Where::Greater, How::Sheen, Ink::Dark, 0.9),
        on(Where::Plume(1), How::Whole, Ink::Light, 0.95),
        on(Where::Plume(1), How::Streak(0.25), Ink::Warm, 0.6),
        dyed(Where::Face(0.36), How::Whole, COMB, 0.97),
        dyed(Where::Flesh, How::Whole, COMB, 1.0),
        dyed(Where::Beak, How::Whole, [0.600, 0.400, 0.140], 1.0),
    ],
};

/// The peacock's: sapphire neck, bronze back, a train full of eyes.
pub const PEACOCK: Coat = Coat {
    name: "blue peacock",
    inks: [
        [0.012, 0.070, 0.340],
        [0.012, 0.014, 0.018],
        [0.840, 0.820, 0.770],
        [0.260, 0.180, 0.060],
        [0.230, 0.195, 0.160],
    ],
    strokes: &[
        dyed(
            Where::Breast(0.55),
            How::Edge(0.40),
            [0.010, 0.200, 0.260],
            0.65,
        ),
        dyed(
            Where::Hood(1.0),
            How::Edge(0.40),
            [0.015, 0.160, 0.560],
            0.60,
        ),
        on(Where::Belly(0.45), How::Whole, Ink::Dark, 0.75),
        dyed(Where::Back, How::Whole, [0.060, 0.170, 0.040], 0.95),
        dyed(Where::Back, How::Heart(0.35), [0.230, 0.170, 0.030], 0.80),
        on(Where::Back, How::Edge(0.18), Ink::Dark, 0.80),
        on(Where::Coverts, How::Whole, Ink::Light, 0.90),
        on(Where::Coverts, How::Bars(3.0, 0.38), Ink::Dark, 0.85),
        on(Where::Inner, How::Whole, Ink::Light, 0.90),
        on(Where::Inner, How::Bars(6.0, 0.38), Ink::Dark, 0.85),
        on(Where::Hand, How::Whole, Ink::Warm, 0.95),
        dyed(Where::Fore, How::Whole, [0.020, 0.050, 0.080], 0.95),
        on(Where::Tail, How::Whole, Ink::Warm, 0.85),
        on(Where::Thigh, How::Whole, Ink::Warm, 0.80),
        on(Where::Cheek(1.5), How::Whole, Ink::Light, 1.0),
        on(Where::Lids, How::Whole, Ink::Light, 1.0),
        on(Where::Stripe(3.5, 2.4, 0.42), How::Whole, Ink::Dark, 1.0),
        dyed(Where::Plume(0), How::Whole, [0.200, 0.180, 0.150], 1.0),
        dyed(Where::Plume(0), How::Tip(0.66), [0.012, 0.170, 0.420], 1.0),
        dyed(Where::Plume(1), How::Whole, [0.095, 0.210, 0.030], 1.0),
        dyed(Where::Plume(2), How::Whole, [0.095, 0.210, 0.030], 1.0),
        dyed(Where::Plume(1), How::Lead, [0.170, 0.150, 0.022], 0.60),
        dyed(Where::Plume(2), How::Lead, [0.170, 0.150, 0.022], 0.60),
        dyed(
            Where::Plume(1),
            How::Spot(0.90, 1.00),
            [0.330, 0.300, 0.035],
            1.0,
        ),
        dyed(
            Where::Plume(1),
            How::Spot(0.90, 0.82),
            [0.060, 0.230, 0.045],
            1.0,
        ),
        dyed(
            Where::Plume(1),
            How::Spot(0.90, 0.70),
            [0.360, 0.150, 0.020],
            1.0,
        ),
        dyed(
            Where::Plume(1),
            How::Spot(0.905, 0.48),
            [0.010, 0.290, 0.360],
            1.0,
        ),
        dyed(
            Where::Plume(1),
            How::Spot(0.895, 0.27),
            [0.008, 0.012, 0.120],
            1.0,
        ),
        dyed(
            Where::Plume(2),
            How::Spot(0.90, 1.00),
            [0.330, 0.300, 0.035],
            1.0,
        ),
        dyed(
            Where::Plume(2),
            How::Spot(0.90, 0.82),
            [0.060, 0.230, 0.045],
            1.0,
        ),
        dyed(
            Where::Plume(2),
            How::Spot(0.90, 0.70),
            [0.360, 0.150, 0.020],
            1.0,
        ),
        dyed(
            Where::Plume(2),
            How::Spot(0.905, 0.48),
            [0.010, 0.290, 0.360],
            1.0,
        ),
        dyed(
            Where::Plume(2),
            How::Spot(0.895, 0.27),
            [0.008, 0.012, 0.120],
            1.0,
        ),
        on(Where::Plumes, How::Sheen, Ink::Dark, 0.75),
        on(Where::Hood(0.8), How::Sheen, Ink::Dark, 0.85),
        dyed(Where::Beak, How::Whole, [0.300, 0.270, 0.230], 1.0),
    ],
};

/// The king penguin's: slate and white, gold at the ear and the breast.
pub const KING_PENGUIN: Coat = Coat {
    name: "king penguin",
    inks: [
        [0.110, 0.135, 0.180],
        [0.010, 0.011, 0.015],
        [0.900, 0.895, 0.880],
        [0.900, 0.420, 0.020],
        [0.030, 0.030, 0.034],
    ],
    strokes: &[
        on(Where::Breast(0.0), How::Whole, Ink::Light, 1.0),
        on(Where::Belly(0.56), How::Whole, Ink::Light, 1.0),
        on(Where::Breast(0.80), How::Whole, Ink::Warm, 0.75),
        on(Where::Hood(1.45), How::Whole, Ink::Dark, 1.0),
        on(Where::Throat(1.05), How::Whole, Ink::Warm, 0.85),
        on(Where::Throat(1.75), How::Whole, Ink::Dark, 1.0),
        on(Where::Ear(1.9), How::Whole, Ink::Warm, 1.0),
        on(Where::Upper, How::Edge(0.35), Ink::Light, 0.18),
        on(Where::Hand, How::Whole, Ink::Dark, 0.80),
        on(Where::Lining, How::Whole, Ink::Light, 0.95),
        on(Where::Thigh, How::Whole, Ink::Dark, 0.70),
        on(Where::Tail, How::Whole, Ink::Dark, 0.80),
        on(Where::Beak, How::Whole, Ink::Dark, 1.0),
        dyed(Where::LowerBeak, How::Whole, [0.780, 0.250, 0.060], 0.90),
        dyed(Where::BeakFrom(0.86), How::Whole, BLACK, 0.95),
    ],
};
