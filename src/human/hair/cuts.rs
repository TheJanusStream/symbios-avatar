//! The cuts, each drawn once on the resting head.

use glam::Vec3;

use super::cloud::Cloud;
use super::kit::{Kit, LAY, Lay, Point, at, by, fixed, on};
use super::skull::{angles, dir, smooth};
use crate::det::DetMath;
use crate::hair::ScalpStyle;

/// Draws a style.
pub(crate) fn cut(kit: &mut Kit, style: &ScalpStyle) {
    match *style {
        ScalpStyle::None => {}
        ScalpStyle::Crop => crop(kit),
        ScalpStyle::Bob { fringe } => bob(kit, fringe),
        ScalpStyle::Long { weight } => long(kit, weight),
        ScalpStyle::TiedBack { tail } => ponytail(kit, tail),
        ScalpStyle::Curly { curl } => curly(kit, curl),
        ScalpStyle::Cap { fringe } => bowl(kit, fringe),
        ScalpStyle::SlickBack { volume } => slicked(kit, volume),
        ScalpStyle::Bell { length } => bell(kit, length),
        ScalpStyle::Bun { height } => bun(kit, height),
        ScalpStyle::Crest { height } => crest(kit, height),
        ScalpStyle::Afro { size } => afro(kit, size),
        ScalpStyle::Braids { rows } => braids(kit, rows),
        ScalpStyle::Tucked => tucked(kit),
        ScalpStyle::Tousled => tousled(kit),
        ScalpStyle::SidePart => side_part(kit),
        ScalpStyle::Locs => locs(kit),
        ScalpStyle::Pixie => pixie(kit),
        ScalpStyle::Undercut => undercut(kit),
        ScalpStyle::Coily => coily(kit),
        ScalpStyle::Fringe => fringe(kit),
        ScalpStyle::TopKnot => top_knot(kit),
    }
}

/// Loose to the shoulder, parted on the left: a long wave across the forehead
/// and down the right cheek, the other side tucked behind the ear.
fn tucked(kit: &mut Kit) {
    kit.base([0.036, 0.044], 0.25);
    kit.curtain([112.0, 250.0], 0.02, -0.02, 0.1);
    let left = Lay { roll: 10.0, ..LAY };
    let right = Lay { roll: -10.0, ..LAY };
    // The full side: the first wave frames the face, the last hangs down the
    // middle of the back.
    kit.rows(
        6,
        &[
            &[
                on(29.0, 34.0, 0.020, 0.040),
                on(-6.0, 52.0, 0.092, 0.096),
                on(-46.0, 38.0, 0.105, 0.100),
                on(-66.0, 10.0, 0.080, 0.096),
                by(-78.0, 0.38, 0.066, 0.092),
                by(-72.0, 0.14, 0.110, 0.084),
                by(-52.0, -0.05, 0.070, 0.060),
                by(-64.0, -0.22, 0.100, 0.007),
            ],
            &[
                on(58.0, 54.0, 0.030, 0.050),
                on(12.0, 68.0, 0.094, 0.098),
                on(-50.0, 58.0, 0.104, 0.104),
                on(-80.0, 27.0, 0.088, 0.100),
                by(-102.0, 0.40, 0.062, 0.096),
                by(-98.0, 0.13, 0.084, 0.088),
                by(-86.0, -0.06, 0.066, 0.062),
                by(-94.0, -0.24, 0.080, 0.007),
            ],
            &[
                on(150.0, 78.0, 0.030, 0.050),
                on(-162.0, 72.0, 0.084, 0.100),
                on(-184.0, 44.0, 0.092, 0.108),
                on(-190.0, 12.0, 0.080, 0.106),
                by(-194.0, 0.36, 0.040, 0.102),
                by(-184.0, 0.12, 0.020, 0.092),
                by(-196.0, -0.10, 0.010, 0.064),
                by(-188.0, -0.28, 0.010, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.08, 1.25], [0.94, 0.85]],
        false,
        right,
    );
    // The tucked side: back over the ear, then down behind it.
    kit.rows(
        5,
        &[
            &[
                on(33.0, 31.0, -0.005, 0.040),
                on(56.0, 34.0, 0.036, 0.070),
                on(82.0, 16.0, 0.036, 0.070),
                on(106.0, -4.0, 0.034, 0.070),
                by(118.0, 0.26, 0.010, 0.076),
                by(110.0, 0.06, 0.020, 0.068),
                by(94.0, -0.11, 0.030, 0.046),
                by(98.0, -0.26, 0.070, 0.007),
            ],
            &[
                on(60.0, 53.0, 0.030, 0.050),
                on(80.0, 46.0, 0.074, 0.086),
                on(104.0, 26.0, 0.070, 0.092),
                on(122.0, 2.0, 0.056, 0.090),
                by(132.0, 0.29, 0.018, 0.088),
                by(126.0, 0.08, 0.020, 0.080),
                by(122.0, -0.10, 0.016, 0.054),
                by(122.0, -0.26, 0.040, 0.007),
            ],
            &[
                on(146.0, 77.0, 0.030, 0.050),
                on(152.0, 64.0, 0.078, 0.095),
                on(162.0, 36.0, 0.084, 0.105),
                on(166.0, 6.0, 0.074, 0.104),
                by(168.0, 0.33, 0.034, 0.100),
                by(162.0, 0.10, 0.020, 0.090),
                by(170.0, -0.10, 0.000, 0.060),
                by(164.0, -0.27, 0.010, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.06, 1.2]],
        false,
        left,
    );
    // The piece that falls off the forehead, and a loose strand before the ear.
    kit.one(
        &[
            on(30.0, 31.0, -0.005, 0.036),
            on(8.0, 38.0, 0.060, 0.074),
            on(-26.0, 30.0, 0.072, 0.076),
            on(-52.0, 8.0, 0.064, 0.062),
            by(-63.0, 0.42, 0.050, 0.052),
            by(-55.0, 0.24, 0.060, 0.036),
            by(-46.0, 0.09, 0.050, 0.007),
        ],
        Lay {
            tone: 0.95,
            ..right
        },
    );
    kit.one(
        &[
            on(40.0, 30.0, -0.005, 0.012),
            on(57.0, 18.0, 0.030, 0.022),
            on(68.0, -2.0, 0.030, 0.022),
            by(69.0, 0.40, 0.030, 0.020),
            by(62.0, 0.25, 0.030, 0.016),
            by(66.0, 0.12, 0.030, 0.006),
        ],
        Lay {
            tone: 0.9,
            flat: 0.7,
            fine: true,
            ..LAY
        },
    );
}

/// Short back and sides, `off` thick: every lock falls down and back out of
/// the top's shadow and ends over the painted scalp.
fn close_sides(kit: &mut Kit, off: f32) {
    kit.rows(
        8,
        &[
            &[
                on(40.0, 38.0, 0.004, 0.040),
                on(47.0, 27.0, off, 0.052),
                on(59.0, 11.0, off * 0.8, 0.050),
                on(70.0, -5.0, off * 0.4, 0.036),
                on(78.0, -16.0, 0.000, 0.007),
            ],
            &[
                on(70.0, 47.0, 0.024, 0.045),
                on(80.0, 32.0, off, 0.062),
                on(92.0, 14.0, off * 0.9, 0.058),
                on(103.0, -2.0, off * 0.5, 0.040),
                on(111.0, -14.0, 0.000, 0.007),
            ],
            &[
                on(118.0, 52.0, 0.024, 0.050),
                on(124.0, 30.0, off, 0.070),
                on(130.0, 4.0, off, 0.066),
                on(136.0, -20.0, off * 0.5, 0.050),
                on(142.0, -42.0, 0.000, 0.007),
            ],
            &[
                on(176.0, 56.0, 0.024, 0.050),
                on(176.0, 30.0, off * 1.1, 0.070),
                on(176.0, 3.0, off * 1.1, 0.066),
                on(176.0, -23.0, off * 0.6, 0.050),
                on(177.0, -46.0, 0.000, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.15], [0.95, 0.9]],
        true,
        Lay {
            flat: 0.30,
            tone: 0.42,
            root: 0.30,
            ..LAY
        },
    );
}

/// Short sides, the top long enough to be thrown over from the left, its ends
/// broken up.
fn side_part(kit: &mut Kit) {
    kit.base([0.012, 0.052], 0.40);
    close_sides(kit, 0.026);
    // The top, row behind row, each thrown up out of the parting and over to
    // the right.
    let top = Lay { roll: -10.0, ..LAY };
    kit.rows(
        6,
        &[
            &[
                on(54.0, 33.0, 0.010, 0.040),
                on(38.0, 40.0, 0.046, 0.066),
                on(12.0, 43.0, 0.078, 0.080),
                on(-20.0, 40.0, 0.102, 0.080),
                on(-48.0, 30.0, 0.062, 0.060),
                on(-72.0, 14.0, 0.034, 0.007),
            ],
            &[
                on(88.0, 45.0, 0.030, 0.046),
                on(70.0, 59.0, 0.056, 0.070),
                on(36.0, 74.0, 0.080, 0.084),
                on(-54.0, 70.0, 0.094, 0.086),
                on(-86.0, 46.0, 0.062, 0.064),
                on(-102.0, 24.0, 0.036, 0.007),
            ],
            &[
                on(120.0, 50.0, 0.022, 0.040),
                on(138.0, 60.0, 0.040, 0.068),
                on(172.0, 66.0, 0.060, 0.085),
                on(-166.0, 56.0, 0.064, 0.088),
                on(-158.0, 38.0, 0.060, 0.066),
                on(-164.0, 18.0, 0.036, 0.007),
            ],
            &[
                on(142.0, 48.0, 0.014, 0.040),
                on(152.0, 50.0, 0.028, 0.062),
                on(168.0, 47.0, 0.034, 0.076),
                on(-178.0, 37.0, 0.040, 0.078),
                on(-172.0, 25.0, 0.038, 0.060),
                on(-174.0, 10.0, 0.032, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.1, 1.25], [0.9, 0.85]],
        false,
        top,
    );
}

/// Hair combed forward from the crown, its ends broken over the hairline.
fn crop(kit: &mut Kit) {
    kit.base([0.010, 0.030], 0.25);
    close_sides(kit, 0.020);
    let top = Lay { flat: 0.50, ..LAY };
    // Over the temples, then the fringe, then lifted ends behind it.
    kit.rows(
        3,
        &[
            &[
                on(104.0, 50.0, 0.015, 0.040),
                on(88.0, 47.0, 0.036, 0.064),
                on(70.0, 39.0, 0.040, 0.054),
                on(54.0, 25.0, 0.026, 0.007),
            ],
            &[
                on(150.0, 62.0, 0.020, 0.040),
                on(120.0, 62.0, 0.050, 0.070),
                on(92.0, 58.0, 0.058, 0.056),
                on(68.0, 44.0, 0.056, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.08, 1.1]],
        true,
        Lay { tone: 0.55, ..top },
    );
    kit.rows(
        7,
        &[
            &[
                on(54.0, 58.0, 0.020, 0.045),
                on(52.0, 44.0, 0.054, 0.066),
                on(46.0, 33.0, 0.054, 0.054),
                on(36.0, 21.0, 0.036, 0.007),
            ],
            &[
                on(-34.0, 58.0, 0.020, 0.045),
                on(-44.0, 45.0, 0.058, 0.066),
                on(-52.0, 33.0, 0.054, 0.054),
                on(-62.0, 18.0, 0.034, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.20, 1.35], [0.85, 0.7], [1.1, 0.9]],
        false,
        top,
    );
    kit.rows(
        6,
        &[
            &[
                on(80.0, 66.0, 0.030, 0.045),
                on(58.0, 62.0, 0.070, 0.066),
                on(40.0, 54.0, 0.080, 0.054),
                on(20.0, 43.0, 0.084, 0.007),
            ],
            &[
                on(30.0, 72.0, 0.034, 0.045),
                on(-6.0, 66.0, 0.078, 0.070),
                on(-28.0, 54.0, 0.086, 0.056),
                on(-46.0, 40.0, 0.090, 0.007),
            ],
            &[
                on(-80.0, 74.0, 0.030, 0.045),
                on(-74.0, 60.0, 0.070, 0.066),
                on(-76.0, 46.0, 0.072, 0.052),
                on(-88.0, 32.0, 0.066, 0.007),
            ],
        ],
        &[[1.15, 1.3], [0.85, 0.8], [1.0, 1.0], [1.25, 1.2]],
        false,
        Lay { tone: 0.80, ..top },
    );
    // The crown, forward and then to the back.
    kit.rows(
        4,
        &[
            &[
                on(120.0, 83.0, 0.040, 0.045),
                on(94.0, 74.0, 0.066, 0.074),
                on(56.0, 76.0, 0.084, 0.058),
                on(10.0, 70.0, 0.092, 0.007),
            ],
            &[
                on(-150.0, 84.0, 0.040, 0.045),
                on(-120.0, 74.0, 0.066, 0.074),
                on(-94.0, 66.0, 0.074, 0.058),
                on(-86.0, 52.0, 0.078, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.2, 1.3]],
        false,
        top,
    );
    kit.rows(
        5,
        &[
            &[
                on(110.0, 85.0, 0.044, 0.045),
                on(116.0, 64.0, 0.066, 0.080),
                on(126.0, 44.0, 0.050, 0.058),
                on(134.0, 28.0, 0.032, 0.007),
            ],
            &[
                on(250.0, 85.0, 0.044, 0.045),
                on(244.0, 64.0, 0.066, 0.080),
                on(234.0, 44.0, 0.050, 0.058),
                on(226.0, 28.0, 0.032, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.1, 1.25]],
        false,
        Lay { tone: 0.6, ..top },
    );
}

/// A full fringe, straight over the forehead: `low` from the hairline, 0, to
/// the eyes, 1.
fn bangs(kit: &mut Kit, low: f32, off: f32) {
    let end = 23.0 - 27.0 * low;
    let mid = 28.0 + (end - 28.0) * 0.45;
    kit.rows(
        8,
        &[
            &[
                on(70.0, 74.0, 0.060, 0.045),
                on(62.0, 42.0, off + 0.026, 0.066),
                on(58.0, mid - 4.0, off + 0.020, 0.068),
                on(55.0, end - 7.0, off, 0.060),
            ],
            &[
                on(0.0, 85.0, 0.066, 0.045),
                on(0.0, 48.0, off + 0.034, 0.066),
                on(0.0, mid, off + 0.024, 0.068),
                on(0.0, end, off * 0.8, 0.060),
            ],
            &[
                on(-70.0, 74.0, 0.060, 0.045),
                on(-62.0, 42.0, off + 0.026, 0.066),
                on(-58.0, mid - 4.0, off + 0.020, 0.068),
                on(-55.0, end - 7.0, off, 0.060),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.04], [0.97, 0.97]],
        false,
        Lay {
            tone: 0.78,
            blunt: 0.80,
            roll: 4.0,
            ..LAY
        },
    );
}

/// A few long layers out of the crown, over where the partings end.
fn layers(kit: &mut Kit) {
    kit.rows(
        4,
        &[
            &[
                on(40.0, 84.0, 0.050, 0.050),
                on(84.0, 68.0, 0.098, 0.086),
                on(96.0, 46.0, 0.100, 0.078),
                on(100.0, 24.0, 0.090, 0.007),
            ],
            &[
                on(160.0, 87.0, 0.056, 0.050),
                on(166.0, 68.0, 0.106, 0.090),
                on(168.0, 42.0, 0.106, 0.082),
                on(166.0, 18.0, 0.092, 0.007),
            ],
            &[
                on(260.0, 84.0, 0.050, 0.050),
                on(238.0, 68.0, 0.100, 0.086),
                on(236.0, 46.0, 0.102, 0.078),
                on(234.0, 24.0, 0.090, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.7], [0.85, 0.7], [0.95, 1.35]],
        false,
        Lay { tone: 0.70, ..LAY },
    );
}

/// To the jaw, parted on the left, the ends turned in; the fringe swept aside,
/// or full across the forehead from the brows, up to short.
fn bob(kit: &mut Kit, fringe: f32) {
    kit.base([0.036, 0.044], 0.25);
    kit.curtain([104.0, 256.0], 0.16, -0.02, 0.1);
    let left = Lay { roll: 9.0, ..LAY };
    let right = Lay { roll: -9.0, ..LAY };
    kit.rows(
        5,
        &[
            &[
                on(33.0, 34.0, 0.000, 0.038),
                on(56.0, 36.0, 0.050, 0.076),
                on(70.0, 12.0, 0.062, 0.084),
                by(78.0, 0.42, 0.066, 0.088),
                by(70.0, 0.22, 0.076, 0.078),
                by(56.0, 0.08, 0.040, 0.044),
                by(46.0, 0.01, -0.010, 0.007),
            ],
            &[
                on(60.0, 53.0, 0.030, 0.050),
                on(82.0, 48.0, 0.074, 0.088),
                on(100.0, 20.0, 0.078, 0.096),
                by(108.0, 0.43, 0.066, 0.098),
                by(104.0, 0.24, 0.066, 0.088),
                by(98.0, 0.10, 0.016, 0.048),
                by(92.0, 0.02, -0.050, 0.007),
            ],
            &[
                on(146.0, 77.0, 0.030, 0.050),
                on(150.0, 62.0, 0.080, 0.095),
                on(158.0, 28.0, 0.086, 0.104),
                by(162.0, 0.44, 0.068, 0.106),
                by(160.0, 0.26, 0.050, 0.094),
                by(154.0, 0.13, 0.000, 0.052),
                by(148.0, 0.05, -0.070, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.06, 1.0], [0.96, 1.0]],
        false,
        left,
    );
    kit.rows(
        6,
        &[
            &[
                on(29.0, 36.0, 0.020, 0.038),
                on(-30.0, 56.0, 0.090, 0.090),
                on(-64.0, 26.0, 0.076, 0.092),
                by(-78.0, 0.42, 0.066, 0.090),
                by(-70.0, 0.22, 0.076, 0.078),
                by(-56.0, 0.08, 0.040, 0.044),
                by(-46.0, 0.00, -0.010, 0.007),
            ],
            &[
                on(58.0, 54.0, 0.030, 0.050),
                on(-44.0, 68.0, 0.094, 0.098),
                on(-92.0, 40.0, 0.092, 0.100),
                by(-104.0, 0.44, 0.068, 0.100),
                by(-100.0, 0.25, 0.066, 0.088),
                by(-98.0, 0.10, 0.016, 0.048),
                by(-92.0, 0.02, -0.050, 0.007),
            ],
            &[
                on(150.0, 78.0, 0.030, 0.050),
                on(-164.0, 66.0, 0.086, 0.098),
                on(-180.0, 32.0, 0.090, 0.106),
                by(-186.0, 0.44, 0.070, 0.108),
                by(-184.0, 0.26, 0.050, 0.096),
                by(-190.0, 0.13, 0.000, 0.054),
                by(-196.0, 0.05, -0.070, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.06, 1.0], [0.96, 1.0]],
        false,
        right,
    );
    kit.no_longer(layers);
    if fringe > 0.35 {
        bangs(kit, 0.75 - 0.60 * (fringe - 0.35) / 0.65, 0.040);
        return;
    }
    kit.one(
        &[
            on(31.0, 31.0, 0.000, 0.038),
            on(12.0, 34.0, 0.046, 0.066),
            on(-16.0, 24.0, 0.046, 0.058),
            on(-40.0, 8.0, 0.040, 0.034),
            on(-52.0, -2.0, 0.036, 0.007),
        ],
        Lay { tone: 0.6, ..right },
    );
    kit.one(
        &[
            on(31.0, 38.0, 0.020, 0.040),
            on(8.0, 43.0, 0.074, 0.084),
            on(-28.0, 28.0, 0.072, 0.080),
            on(-56.0, 4.0, 0.062, 0.056),
            by(-66.0, 0.42, 0.050, 0.030),
            by(-60.0, 0.30, 0.050, 0.007),
        ],
        Lay { tone: 0.9, ..right },
    );
    kit.one(
        &[
            on(35.0, 32.0, 0.000, 0.034),
            on(50.0, 25.0, 0.044, 0.052),
            on(64.0, 4.0, 0.050, 0.050),
            by(70.0, 0.40, 0.050, 0.030),
            by(62.0, 0.27, 0.050, 0.007),
        ],
        Lay { tone: 0.85, ..left },
    );
}

/// The back and the sides of long hair, down to between the shoulder blades,
/// and how much of it lies over the shoulders in front.
fn falls(kit: &mut Kit, weight: f32) {
    kit.curtain([106.0, 254.0], -0.30, -0.01, 0.1);
    let back = 6 + (3.0 * weight) as usize;
    kit.rows(
        back,
        &[
            &[
                on(70.0, 76.0, 0.030, 0.050),
                on(98.0, 48.0, 0.078, 0.086),
                on(110.0, 16.0, 0.080, 0.092),
                by(118.0, 0.36, 0.060, 0.092),
                by(112.0, 0.06, 0.050, 0.092),
                by(124.0, -0.24, 0.100, 0.094),
                by(120.0, -0.52, 0.180, 0.070),
                by(128.0, -0.80, 0.190, 0.007),
            ],
            &[
                on(160.0, 87.0, 0.030, 0.050),
                on(176.0, 60.0, 0.084, 0.092),
                on(182.0, 20.0, 0.084, 0.098),
                by(184.0, 0.38, 0.060, 0.098),
                by(176.0, 0.06, 0.030, 0.096),
                by(186.0, -0.26, 0.060, 0.096),
                by(178.0, -0.58, 0.100, 0.074),
                by(186.0, -0.92, 0.110, 0.007),
            ],
            &[
                on(280.0, 78.0, 0.030, 0.050),
                on(262.0, 48.0, 0.078, 0.086),
                on(250.0, 16.0, 0.080, 0.092),
                by(244.0, 0.36, 0.060, 0.092),
                by(238.0, 0.06, 0.050, 0.092),
                by(246.0, -0.24, 0.100, 0.094),
                by(236.0, -0.52, 0.180, 0.070),
                by(244.0, -0.80, 0.190, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.10, 1.3], [0.92, 0.8]],
        false,
        Lay { roll: 5.0, ..LAY },
    );
}

/// Long and loose, in slow waves: some over the shoulders in front, most down
/// the back.
fn long(kit: &mut Kit, weight: f32) {
    kit.base([0.036, 0.044], 0.25);
    falls(kit, weight);
    let left = Lay { roll: 9.0, ..LAY };
    let right = Lay { roll: -9.0, ..LAY };
    kit.no_longer(layers);
    let front = |most: f32| ((most * (1.35 - 0.7 * weight)).round() as usize).max(2);
    kit.rows(
        front(4.0),
        &[
            &[
                on(33.0, 34.0, 0.000, 0.038),
                on(56.0, 36.0, 0.052, 0.080),
                on(70.0, 12.0, 0.060, 0.088),
                by(78.0, 0.38, 0.062, 0.086),
                by(70.0, 0.12, 0.086, 0.084),
                by(66.0, -0.16, 0.140, 0.086),
                by(53.0, -0.44, 0.190, 0.072),
                by(48.0, -0.72, 0.190, 0.007),
            ],
            &[
                on(62.0, 54.0, 0.030, 0.045),
                on(80.0, 46.0, 0.070, 0.088),
                on(90.0, 14.0, 0.074, 0.094),
                by(100.0, 0.38, 0.066, 0.092),
                by(88.0, 0.12, 0.090, 0.090),
                by(80.0, -0.12, 0.170, 0.086),
                by(64.0, -0.36, 0.230, 0.070),
                by(60.0, -0.60, 0.230, 0.007),
            ],
            &[
                on(146.0, 77.0, 0.030, 0.050),
                on(100.0, 58.0, 0.082, 0.090),
                on(102.0, 20.0, 0.080, 0.094),
                by(106.0, 0.38, 0.066, 0.092),
                by(96.0, 0.12, 0.080, 0.090),
                by(90.0, -0.12, 0.170, 0.086),
                by(76.0, -0.36, 0.230, 0.070),
                by(72.0, -0.60, 0.230, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.15]],
        false,
        left,
    );
    kit.rows(
        front(4.0),
        &[
            &[
                on(29.0, 36.0, 0.020, 0.038),
                on(-20.0, 54.0, 0.084, 0.088),
                on(-62.0, 22.0, 0.076, 0.092),
                by(-78.0, 0.38, 0.062, 0.090),
                by(-70.0, 0.10, 0.094, 0.088),
                by(-66.0, -0.18, 0.140, 0.088),
                by(-53.0, -0.46, 0.190, 0.074),
                by(-50.0, -0.78, 0.190, 0.007),
            ],
            &[
                on(58.0, 54.0, 0.030, 0.050),
                on(-36.0, 67.0, 0.086, 0.094),
                on(-82.0, 24.0, 0.080, 0.095),
                by(-92.0, 0.38, 0.064, 0.091),
                by(-82.0, 0.10, 0.092, 0.089),
                by(-75.0, -0.16, 0.155, 0.087),
                by(-60.0, -0.42, 0.210, 0.070),
                by(-57.0, -0.68, 0.210, 0.007),
            ],
            &[
                on(150.0, 78.0, 0.030, 0.050),
                on(-112.0, 70.0, 0.086, 0.094),
                on(-98.0, 20.0, 0.080, 0.096),
                by(-104.0, 0.38, 0.066, 0.092),
                by(-90.0, 0.10, 0.090, 0.090),
                by(-82.0, -0.14, 0.170, 0.086),
                by(-64.0, -0.38, 0.230, 0.068),
                by(-62.0, -0.60, 0.230, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.1]],
        false,
        right,
    );
    kit.one(
        &[
            on(31.0, 32.0, 0.000, 0.038),
            on(8.0, 40.0, 0.064, 0.080),
            on(-28.0, 29.0, 0.072, 0.080),
            on(-54.0, 6.0, 0.066, 0.066),
            by(-66.0, 0.40, 0.060, 0.056),
            by(-56.0, 0.20, 0.080, 0.040),
            by(-60.0, 0.02, 0.090, 0.007),
        ],
        Lay {
            tone: 0.92,
            ..right
        },
    );
    kit.one(
        &[
            on(35.0, 32.0, 0.000, 0.034),
            on(52.0, 24.0, 0.046, 0.056),
            on(66.0, 2.0, 0.054, 0.054),
            by(70.0, 0.36, 0.060, 0.044),
            by(58.0, 0.18, 0.080, 0.030),
            by(62.0, 0.04, 0.090, 0.007),
        ],
        Lay { tone: 0.88, ..left },
    );
}

/// Long and straight under a full fringe, parted down the middle behind it.
fn fringe(kit: &mut Kit) {
    kit.base([0.036, 0.044], 0.25);
    falls(kit, 0.2);
    kit.rows(
        3,
        &[
            &[
                on(34.0, 78.0, 0.040, 0.050),
                on(60.0, 38.0, 0.074, 0.080),
                on(68.0, 8.0, 0.072, 0.084),
                by(74.0, 0.36, 0.062, 0.084),
                by(72.0, 0.10, 0.080, 0.084),
                by(68.0, -0.18, 0.130, 0.082),
                by(62.0, -0.46, 0.180, 0.066),
                by(62.0, -0.70, 0.180, 0.012),
            ],
            &[
                on(80.0, 85.0, 0.040, 0.045),
                on(94.0, 46.0, 0.076, 0.088),
                on(96.0, 14.0, 0.078, 0.092),
                by(100.0, 0.36, 0.064, 0.092),
                by(90.0, 0.10, 0.074, 0.090),
                by(76.0, -0.16, 0.150, 0.086),
                by(66.0, -0.42, 0.220, 0.068),
                by(64.0, -0.66, 0.220, 0.012),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.06]],
        true,
        LAY,
    );
    kit.no_longer(layers);
    bangs(kit, 0.72, 0.040);
}

/// Every lock combed off the hairline to one knot, `up` degrees on the back of
/// the head.
fn gathered(kit: &mut Kit, up: f32, count: usize, off: f32) {
    let knot = dir(180.0, up);
    let many = kit.bend.many.clamp(0.5, 1.4);
    let count = (count as f32 * many / if kit.far() { 2.0 } else { 1.0 }) as usize;
    let wide = 1.62 / count as f32;
    kit.still(|kit| {
        for i in 0..count {
            // The roots walk round the hairline, half on each side.
            let round = -174.0 + 348.0 * (i as f32 + 0.5) / count as f32;
            let line = kit.skull.hairline(round) - kit.skull.moved(round);
            let root = dir(round, line + 3.0);
            // Near the face hair goes up and back before it goes round.
            let lift = Vec3::Y * 0.42 * (1.0 - smooth(60.0, 130.0, round.abs()));
            let point = |t: f32, off: f32, half: f32| -> Point {
                let bow = 4.0 * t * (1.0 - t);
                let to = angles(root.lerp(knot, t) + lift * bow);
                on(to.x, to.y, off, half * wide)
            };
            let tone = 0.62 + [0.0, -0.20, 0.14, -0.10, 0.08][i % 5];
            kit.one(
                &[
                    point(0.0, -0.016, 0.80),
                    point(0.10, off * 0.55, 1.05),
                    point(0.34, off, 1.05),
                    point(0.66, off * 1.1, 0.80),
                    point(0.97, off * 1.1, 0.34),
                ],
                Lay {
                    tone,
                    root: 0.30,
                    fine: count > 30,
                    roll: if round < 0.0 { -7.0 } else { 7.0 },
                    ..LAY
                },
            );
        }
    });
}

/// Loose strands before the ears.
fn wisps(kit: &mut Kit, low: f32) {
    let wisp = Lay {
        flat: 0.7,
        tone: 0.9,
        fine: true,
        ..LAY
    };
    kit.one(
        &[
            on(38.0, 29.0, -0.010, 0.018),
            on(53.0, 19.0, 0.034, 0.030),
            on(66.0, -2.0, 0.034, 0.030),
            by(70.0, 0.36, 0.030, 0.026),
            by(60.0, low + 0.14, 0.030, 0.020),
            by(66.0, low, 0.040, 0.006),
        ],
        wisp,
    );
    kit.one(
        &[
            on(-34.0, 29.0, -0.010, 0.018),
            on(-51.0, 20.0, 0.036, 0.032),
            on(-65.0, 0.0, 0.036, 0.032),
            by(-71.0, 0.38, 0.030, 0.028),
            by(-62.0, low + 0.18, 0.030, 0.018),
            by(-68.0, low + 0.06, 0.040, 0.006),
        ],
        wisp,
    );
}

/// A ribbon round gathered hair.
fn tie(kit: &mut Kit, middle: Vec3, axis: Vec3, radius: f32) {
    let side = Vec3::X;
    let other = axis.cross(side).normalize_or(Vec3::Y);
    let unit = kit.skull.unit;
    kit.still(|kit| {
        for half in [0.0, 180.0] {
            let points: Vec<Point> = (0..5)
                .map(|step| {
                    let turn = (half + step as f32 * 47.0).to_radians();
                    fixed(
                        middle + (side * turn.det_cos() + other * turn.det_sin()) * radius * unit,
                        0.030,
                    )
                })
                .collect();
            kit.one(
                &points,
                Lay {
                    flat: 0.55,
                    tone: 0.0,
                    root: 0.0,
                    fine: true,
                    ..LAY
                },
            );
        }
    });
}

/// Tied back, the knot from low on the nape to high on the crown.
fn ponytail(kit: &mut Kit, tail: f32) {
    let up = kit.knotted(-24.0 + 86.0 * tail, 0.12);
    let tail = (up + 24.0) / 86.0;
    kit.base([0.012, 0.016], 0.25);
    gathered(kit, up, 26, 0.026);
    let [level, z] = kit.back(up);
    let high = smooth(0.2, 0.8, tail);
    // Out of the knot, over and down: a high tail springs off the head, a low
    // one lies on the neck.
    let (rise, stand) = (0.02 + 0.09 * high, 0.05 + 0.10 * high);
    let run = |x: f32, own: f32, end: f32, half: f32, sway: f32| -> [Point; 6] {
        [
            at(x * 0.3, level, z + 0.050, half * 0.55),
            at(x, level + rise * own, z - stand * own, half * 0.95),
            at(
                x * 1.2 + sway,
                level - 0.10 + 0.4 * rise * own,
                z - (stand + 0.12 * high + 0.03) * own,
                half * 1.15,
            ),
            at(
                x * 1.1 - sway,
                level - 0.40 * end,
                z - (stand + 0.10 * high) * own,
                half * 1.10,
            ),
            at(
                x * 0.9 + sway,
                level - 0.74 * end,
                z - (stand + 0.02) * own,
                half * 0.80,
            ),
            at(
                x * 0.7 + 2.0 * sway,
                level - 1.04 * end,
                z - (stand + 0.06) * own,
                0.007,
            ),
        ]
    };
    for (i, [x, own, end, half, sway]) in [
        [0.000, 1.00, 1.05, 0.074, 0.010],
        [0.060, 0.80, 0.96, 0.064, 0.012],
        [-0.060, 0.82, 1.00, 0.064, -0.010],
        [0.034, 1.02, 0.86, 0.056, -0.008],
        [-0.034, 1.04, 0.90, 0.056, 0.012],
        [0.084, 0.52, 0.80, 0.056, 0.010],
        [-0.084, 0.50, 0.84, 0.056, -0.012],
        [0.030, 0.34, 0.90, 0.060, -0.010],
        [-0.030, 0.30, 0.78, 0.060, 0.010],
    ]
    .into_iter()
    .enumerate()
    {
        if kit.far() && i % 2 == 1 {
            continue;
        }
        let half = if kit.far() { half * 1.5 } else { half };
        kit.one(
            &run(x, own, end, half, sway),
            Lay {
                flat: 0.62,
                tone: [0.80, 0.62, 0.70][i % 3],
                ..LAY
            },
        );
    }
    let knot = kit.skull.scalp(dir(180.0, up), 0.034);
    let axis = (knot - kit.skull.middle).normalize_or(Vec3::NEG_Z);
    tie(kit, knot, axis, 0.052);
    wisps(kit, 0.06);
}

/// Locks wound round into a ball that sits on the head in a direction, `size`
/// units across its middle.
fn ball(kit: &mut Kit, d: Vec3, size: f32) {
    let unit = kit.skull.unit;
    let size = size * kit.bend.long.sqrt() * kit.bend.full.sqrt();
    let seat = kit.skull.scalp(d, size * 0.62);
    let axis = (seat - kit.skull.middle).normalize_or(Vec3::Y);
    let side = axis.any_orthonormal_vector();
    let other = axis.cross(side);
    let count = if kit.far() { 5 } else { 9 };
    let full = kit.bend.full.sqrt() * kit.skull.breadth / (0.30 * unit);
    kit.still(|kit| {
        for i in 0..count {
            let first = 360.0 * i as f32 / count as f32;
            // From its middle outward and round, each lock tucked under the
            // next.
            let points: Vec<Point> = [0.0f32, 34.0, 68.0, 100.0, 134.0]
                .iter()
                .enumerate()
                .map(|(step, &down)| {
                    let turn = (first + 34.0 * step as f32).to_radians();
                    let down = down.to_radians();
                    let out = (side * turn.det_cos() + other * turn.det_sin()) * down.det_sin();
                    let at = seat + (out + axis * down.det_cos() * 0.86) * size * unit;
                    let half = [0.10, 0.42, 0.62, 0.58, 0.24][step] * size * 7.0 / count as f32;
                    fixed(at, half / full)
                })
                .collect();
            kit.one(
                &points,
                Lay {
                    tone: 0.70 + [0.0, -0.22, 0.12][i % 3],
                    root: 0.1,
                    roll: 14.0,
                    away: true,
                    ..LAY
                },
            );
        }
        let held = kit.hold(seat);
        let tip = seat + axis * size * 0.78 * unit;
        kit.puff(
            kit.clear.under(kit.skull, tip, size * 0.15),
            axis,
            size * 0.22,
            0.5,
            held,
        );
    });
}

/// Combed back into a bun, from low on the nape to high on the crown.
fn bun(kit: &mut Kit, height: f32) {
    let up = kit.knotted(-22.0 + 84.0 * height, 0.17);
    kit.base([0.012, 0.016], 0.25);
    gathered(kit, up, 26, 0.026);
    ball(kit, dir(180.0, up), 0.150);
    wisps(kit, 0.10);
}

/// Combed up into a small knot on the crown, close at the sides.
fn top_knot(kit: &mut Kit) {
    let up = kit.knotted(72.0, 0.14);
    kit.base([0.010, 0.016], 0.25);
    gathered(kit, up + 2.0, 30, 0.024);
    ball(kit, dir(180.0, up), 0.120);
}

/// Combed straight back off the forehead, flat or high.
fn slicked(kit: &mut Kit, volume: f32) {
    let high = 0.030 + 0.110 * volume;
    kit.base([0.012, 0.014 + 0.35 * high], 0.25);
    let lay = Lay { root: 0.35, ..LAY };
    // The top: up off the hairline and over to the nape.
    let side = [
        on(50.0, 26.0, -0.014, 0.050),
        on(54.0, 37.0, high * 0.55, 0.066),
        on(76.0, 58.0, high * 0.95, 0.072),
        on(136.0, 50.0, 0.050, 0.050),
        on(150.0, 14.0, 0.038, 0.066),
        on(156.0, -18.0, 0.028, 0.048),
        on(160.0, -42.0, 0.016, 0.007),
    ];
    let middle = [
        on(2.0, 28.0, -0.014, 0.050),
        on(2.0, 40.0, high * 0.60, 0.070),
        on(3.0, 62.0, high * 1.10, 0.076),
        on(178.0, 66.0, 0.060, 0.046),
        on(179.0, 22.0, 0.042, 0.070),
        on(179.0, -16.0, 0.032, 0.050),
        on(179.0, -46.0, 0.020, 0.007),
    ];
    // The other side, reached by going on past the back of the head.
    let other = [
        on(-50.0, 26.0, -0.014, 0.050),
        on(-54.0, 37.0, high * 0.55, 0.066),
        on(-76.0, 58.0, high * 0.95, 0.072),
        on(224.0, 50.0, 0.050, 0.050),
        on(210.0, 14.0, 0.038, 0.066),
        on(204.0, -18.0, 0.028, 0.048),
        on(200.0, -42.0, 0.016, 0.007),
    ];
    kit.rows(
        6,
        &[&side, &middle, &other],
        &[[1.0, 1.0], [1.05, 1.1], [0.95, 0.92]],
        false,
        Lay { roll: 5.0, ..lay },
    );
    // The sides, back over the ears.
    kit.rows(
        5,
        &[
            &[
                on(74.0, -7.0, -0.014, 0.044),
                on(84.0, 2.0, 0.018, 0.050),
                on(104.0, 2.0, 0.024, 0.050),
                on(124.0, -14.0, 0.020, 0.044),
                on(138.0, -32.0, 0.010, 0.007),
            ],
            &[
                on(50.0, 24.0, -0.012, 0.050),
                on(66.0, 40.0, 0.030, 0.070),
                on(100.0, 48.0, 0.042, 0.078),
                on(134.0, 20.0, 0.036, 0.066),
                on(150.0, -22.0, 0.016, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.1]],
        true,
        Lay { tone: 0.5, ..lay },
    );
}

/// The sides cut to nothing, the top long and thrown back and over.
fn undercut(kit: &mut Kit) {
    kit.rows(
        14,
        &[
            &[
                on(-44.0, 30.0, -0.008, 0.048),
                on(-50.0, 42.0, 0.070, 0.066),
                on(-68.0, 46.0, 0.080, 0.070),
                on(272.0, 36.0, 0.066, 0.060),
                on(260.0, 20.0, 0.050, 0.040),
                on(254.0, 6.0, 0.040, 0.007),
            ],
            &[
                on(6.0, 29.0, -0.008, 0.048),
                on(0.0, 46.0, 0.110, 0.074),
                on(-16.0, 66.0, 0.120, 0.080),
                on(272.0, 66.0, 0.100, 0.080),
                on(254.0, 42.0, 0.070, 0.066),
                on(248.0, 18.0, 0.046, 0.007),
            ],
            &[
                on(48.0, 30.0, -0.008, 0.048),
                on(44.0, 44.0, 0.090, 0.070),
                on(28.0, 62.0, 0.120, 0.080),
                on(290.0, 78.0, 0.110, 0.080),
                on(246.0, 54.0, 0.076, 0.070),
                on(236.0, 27.0, 0.046, 0.007),
            ],
            &[
                on(82.0, 40.0, -0.004, 0.050),
                on(88.0, 57.0, 0.084, 0.080),
                on(110.0, 76.0, 0.108, 0.082),
                on(222.0, 72.0, 0.096, 0.080),
                on(222.0, 48.0, 0.066, 0.066),
                on(220.0, 24.0, 0.040, 0.007),
            ],
            &[
                on(132.0, 38.0, -0.004, 0.050),
                on(142.0, 46.0, 0.030, 0.076),
                on(162.0, 46.0, 0.042, 0.080),
                on(182.0, 38.0, 0.040, 0.070),
                on(190.0, 28.0, 0.034, 0.052),
                on(189.0, 16.0, 0.026, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.08, 1.15], [0.94, 0.88]],
        false,
        Lay { roll: -9.0, ..LAY },
    );
    kit.base_over([0.000, 0.050], 0.45, 40.0);
}

/// Middling long tufts out of a whorl, over forehead, ears and neck.
fn tousled(kit: &mut Kit) {
    kit.base([0.044, 0.060], -0.05);
    let tufts: [([Point; 4], usize); 28] = [
        // The back, from the neck up.
        (
            [
                on(134.0, 0.0, 0.020, 0.050),
                on(138.0, -16.0, 0.044, 0.075),
                on(146.0, -34.0, 0.040, 0.054),
                on(140.0, -52.0, 0.060, 0.007),
            ],
            0,
        ),
        (
            [
                on(160.0, 2.0, 0.020, 0.050),
                on(164.0, -16.0, 0.046, 0.078),
                on(170.0, -36.0, 0.040, 0.056),
                on(162.0, -54.0, 0.050, 0.007),
            ],
            1,
        ),
        (
            [
                on(192.0, 0.0, 0.020, 0.050),
                on(190.0, -16.0, 0.046, 0.078),
                on(194.0, -34.0, 0.040, 0.054),
                on(186.0, -51.0, 0.050, 0.007),
            ],
            2,
        ),
        (
            [
                on(224.0, 0.0, 0.020, 0.050),
                on(220.0, -16.0, 0.044, 0.075),
                on(214.0, -34.0, 0.040, 0.054),
                on(222.0, -52.0, 0.060, 0.007),
            ],
            0,
        ),
        (
            [
                on(140.0, 44.0, 0.030, 0.055),
                on(142.0, 22.0, 0.060, 0.093),
                on(150.0, 0.0, 0.066, 0.075),
                on(144.0, -20.0, 0.080, 0.007),
            ],
            1,
        ),
        (
            [
                on(172.0, 46.0, 0.030, 0.055),
                on(176.0, 22.0, 0.064, 0.096),
                on(170.0, 0.0, 0.066, 0.078),
                on(178.0, -22.0, 0.080, 0.007),
            ],
            2,
        ),
        (
            [
                on(206.0, 46.0, 0.030, 0.055),
                on(206.0, 22.0, 0.064, 0.096),
                on(200.0, 0.0, 0.066, 0.078),
                on(208.0, -20.0, 0.084, 0.007),
            ],
            0,
        ),
        (
            [
                on(234.0, 42.0, 0.030, 0.055),
                on(232.0, 20.0, 0.060, 0.091),
                on(226.0, -2.0, 0.066, 0.073),
                on(234.0, -20.0, 0.084, 0.007),
            ],
            1,
        ),
        // The sides, half over the ears.
        (
            [
                on(70.0, 34.0, 0.020, 0.050),
                on(80.0, 14.0, 0.050, 0.080),
                on(88.0, -4.0, 0.058, 0.054),
                on(82.0, -20.0, 0.070, 0.007),
            ],
            2,
        ),
        (
            [
                on(-74.0, 34.0, 0.020, 0.050),
                on(-82.0, 14.0, 0.050, 0.080),
                on(-92.0, -4.0, 0.058, 0.054),
                on(-86.0, -21.0, 0.070, 0.007),
            ],
            0,
        ),
        (
            [
                on(100.0, 42.0, 0.030, 0.055),
                on(108.0, 18.0, 0.058, 0.089),
                on(116.0, -4.0, 0.064, 0.060),
                on(108.0, -24.0, 0.084, 0.007),
            ],
            1,
        ),
        (
            [
                on(-104.0, 42.0, 0.030, 0.055),
                on(-112.0, 18.0, 0.058, 0.089),
                on(-118.0, -4.0, 0.064, 0.060),
                on(-112.0, -24.0, 0.084, 0.007),
            ],
            2,
        ),
        (
            [
                on(56.0, 30.0, 0.020, 0.040),
                on(64.0, 14.0, 0.044, 0.060),
                on(72.0, -4.0, 0.046, 0.044),
                on(68.0, -20.0, 0.050, 0.007),
            ],
            0,
        ),
        (
            [
                on(-58.0, 30.0, 0.020, 0.040),
                on(-66.0, 14.0, 0.044, 0.060),
                on(-74.0, -4.0, 0.046, 0.044),
                on(-70.0, -18.0, 0.050, 0.007),
            ],
            1,
        ),
        // The crown to the back.
        (
            [
                on(150.0, 82.0, 0.040, 0.055),
                on(142.0, 62.0, 0.084, 0.098),
                on(140.0, 40.0, 0.090, 0.078),
                on(150.0, 22.0, 0.104, 0.007),
            ],
            0,
        ),
        (
            [
                on(190.0, 82.0, 0.040, 0.055),
                on(180.0, 62.0, 0.088, 0.103),
                on(174.0, 40.0, 0.094, 0.080),
                on(184.0, 22.0, 0.108, 0.007),
            ],
            1,
        ),
        (
            [
                on(230.0, 80.0, 0.040, 0.055),
                on(218.0, 60.0, 0.084, 0.098),
                on(212.0, 38.0, 0.090, 0.078),
                on(222.0, 20.0, 0.104, 0.007),
            ],
            2,
        ),
        // The fringe, thrown across the forehead.
        (
            [
                on(12.0, 60.0, 0.040, 0.045),
                on(6.0, 42.0, 0.056, 0.075),
                on(-6.0, 26.0, 0.048, 0.050),
                on(-18.0, 10.0, 0.030, 0.007),
            ],
            0,
        ),
        (
            [
                on(56.0, 56.0, 0.040, 0.050),
                on(54.0, 38.0, 0.066, 0.089),
                on(50.0, 20.0, 0.062, 0.060),
                on(40.0, 2.0, 0.040, 0.007),
            ],
            1,
        ),
        (
            [
                on(34.0, 64.0, 0.040, 0.055),
                on(28.0, 46.0, 0.082, 0.093),
                on(16.0, 30.0, 0.080, 0.073),
                on(-2.0, 13.0, 0.048, 0.007),
            ],
            2,
        ),
        (
            [
                on(-46.0, 56.0, 0.040, 0.050),
                on(-52.0, 38.0, 0.066, 0.089),
                on(-60.0, 18.0, 0.060, 0.060),
                on(-74.0, -2.0, 0.050, 0.007),
            ],
            0,
        ),
        (
            [
                on(-6.0, 66.0, 0.040, 0.055),
                on(-13.0, 48.0, 0.086, 0.096),
                on(-26.0, 30.0, 0.082, 0.075),
                on(-46.0, 12.0, 0.056, 0.007),
            ],
            1,
        ),
        // The crown, forward and up.
        (
            [
                on(100.0, 82.0, 0.040, 0.055),
                on(44.0, 73.0, 0.094, 0.093),
                on(18.0, 60.0, 0.112, 0.062),
                on(-4.0, 48.0, 0.128, 0.007),
            ],
            2,
        ),
        (
            [
                on(-120.0, 84.0, 0.040, 0.055),
                on(-44.0, 73.0, 0.090, 0.093),
                on(-38.0, 57.0, 0.106, 0.062),
                on(-54.0, 42.0, 0.122, 0.007),
            ],
            0,
        ),
        (
            [
                on(120.0, 78.0, 0.040, 0.055),
                on(84.0, 62.0, 0.084, 0.096),
                on(74.0, 44.0, 0.092, 0.073),
                on(78.0, 26.0, 0.108, 0.007),
            ],
            1,
        ),
        (
            [
                on(-140.0, 78.0, 0.040, 0.055),
                on(-94.0, 62.0, 0.084, 0.096),
                on(-84.0, 44.0, 0.092, 0.073),
                on(-92.0, 26.0, 0.110, 0.007),
            ],
            2,
        ),
        (
            [
                on(104.0, 70.0, 0.040, 0.050),
                on(112.0, 50.0, 0.080, 0.080),
                on(110.0, 32.0, 0.086, 0.060),
                on(120.0, 16.0, 0.100, 0.007),
            ],
            0,
        ),
        (
            [
                on(-112.0, 70.0, 0.040, 0.050),
                on(-118.0, 50.0, 0.080, 0.080),
                on(-122.0, 32.0, 0.086, 0.060),
                on(-114.0, 14.0, 0.100, 0.007),
            ],
            1,
        ),
    ];
    for (points, way) in &tufts {
        kit.tuft(
            points,
            Lay {
                tone: [0.80, 0.55, 0.68][*way],
                roll: [8.0, -10.0, 0.0][*way],
                ..LAY
            },
        );
    }
}

/// Short and soft, longest across the forehead, close on the nape.
fn pixie(kit: &mut Kit) {
    kit.base([0.022, 0.040], 0.25);
    let lay = Lay { root: 0.35, ..LAY };
    // Out of the crown all round, each lock lying on the skull.
    kit.rows(
        9,
        &[
            &[
                on(60.0, 56.0, 0.030, 0.046),
                on(66.0, 38.0, 0.056, 0.066),
                on(74.0, 16.0, 0.048, 0.060),
                on(80.0, -4.0, 0.034, 0.040),
                on(76.0, -19.0, 0.024, 0.007),
            ],
            &[
                on(110.0, 66.0, 0.034, 0.050),
                on(112.0, 44.0, 0.066, 0.076),
                on(116.0, 18.0, 0.056, 0.070),
                on(124.0, -8.0, 0.036, 0.050),
                on(130.0, -32.0, 0.018, 0.007),
            ],
            &[
                on(180.0, 74.0, 0.034, 0.050),
                on(180.0, 50.0, 0.072, 0.082),
                on(180.0, 20.0, 0.062, 0.076),
                on(180.0, -12.0, 0.034, 0.054),
                on(180.0, -46.0, 0.016, 0.007),
            ],
            &[
                on(250.0, 66.0, 0.034, 0.050),
                on(248.0, 44.0, 0.066, 0.076),
                on(244.0, 18.0, 0.056, 0.070),
                on(236.0, -8.0, 0.036, 0.050),
                on(230.0, -32.0, 0.018, 0.007),
            ],
            &[
                on(296.0, 56.0, 0.030, 0.046),
                on(292.0, 38.0, 0.056, 0.066),
                on(286.0, 16.0, 0.048, 0.060),
                on(280.0, -4.0, 0.034, 0.040),
                on(284.0, -20.0, 0.024, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.06, 1.2], [0.94, 0.85]],
        false,
        lay,
    );
    // The top, thrown from the left over the forehead.
    kit.rows(
        5,
        &[
            &[
                on(44.0, 40.0, 0.020, 0.040),
                on(22.0, 42.0, 0.066, 0.070),
                on(-8.0, 30.0, 0.066, 0.068),
                on(-36.0, 14.0, 0.050, 0.050),
                on(-56.0, -2.0, 0.036, 0.007),
            ],
            &[
                on(70.0, 62.0, 0.034, 0.045),
                on(24.0, 66.0, 0.086, 0.080),
                on(-22.0, 52.0, 0.090, 0.076),
                on(-50.0, 30.0, 0.070, 0.058),
                on(-68.0, 10.0, 0.050, 0.007),
            ],
            &[
                on(130.0, 74.0, 0.034, 0.045),
                on(-10.0, 86.0, 0.086, 0.084),
                on(-72.0, 64.0, 0.086, 0.078),
                on(-82.0, 40.0, 0.070, 0.058),
                on(-90.0, 18.0, 0.050, 0.007),
            ],
        ],
        &[[1.0, 1.0], [1.08, 1.15], [0.92, 0.9]],
        false,
        Lay {
            roll: -9.0,
            tone: 0.8,
            ..lay
        },
    );
}

/// One smooth fall from the crown to an even edge all round, as if cut under a
/// bowl: in front from the eyes, 0, up to high on the forehead, 1.
fn bowl(kit: &mut Kit, fringe: f32) {
    kit.base([0.034, 0.066], 0.25);
    let front = -5.0 + 20.0 * fringe;
    let half = 28.0 + (front - 28.0) * 0.4;
    kit.rows(
        11,
        &[
            &[
                on(0.0, 84.0, 0.066, 0.030),
                on(0.0, 62.0, 0.074, 0.060),
                on(0.0, half + 8.0, 0.076, 0.076),
                on(0.0, half - 6.0, 0.064, 0.074),
                on(0.0, front, 0.040, 0.066),
            ],
            &[
                on(62.0, 84.0, 0.066, 0.030),
                on(62.0, 58.0, 0.076, 0.060),
                on(64.0, 30.0, 0.080, 0.078),
                on(66.0, 6.0, 0.074, 0.078),
                on(66.0, front - 14.0, 0.050, 0.066),
            ],
            &[
                on(118.0, 84.0, 0.066, 0.030),
                on(118.0, 58.0, 0.078, 0.060),
                on(118.0, 28.0, 0.084, 0.082),
                on(118.0, 0.0, 0.076, 0.080),
                on(116.0, -24.0, 0.052, 0.066),
            ],
            &[
                on(180.0, 84.0, 0.066, 0.030),
                on(180.0, 58.0, 0.080, 0.060),
                on(180.0, 26.0, 0.086, 0.084),
                on(180.0, -4.0, 0.074, 0.082),
                on(180.0, -32.0, 0.046, 0.066),
            ],
        ],
        &[[1.0, 1.0], [1.04, 1.03], [0.97, 0.98]],
        true,
        Lay {
            roll: 5.0,
            blunt: 0.75,
            ..LAY
        },
    );
}

/// Parted down the middle, falling smooth and turning out at the ends, from
/// the chin to the shoulders.
fn bell(kit: &mut Kit, length: f32) {
    kit.base([0.036, 0.040], 0.25);
    let low = 0.20 - 0.36 * length;
    kit.curtain([104.0, 256.0], low + 0.10, -0.02, 0.1);
    let level = |share: f32| 0.50 + (low - 0.50) * share;
    kit.rows(
        7,
        &[
            &[
                on(1.5, 32.0, 0.014, 0.050),
                on(26.0, 42.0, 0.062, 0.072),
                on(58.0, 22.0, 0.074, 0.084),
                by(74.0, level(0.10), 0.072, 0.086),
                by(70.0, level(0.55), 0.064, 0.086),
                by(66.0, level(0.86), 0.090, 0.066),
                by(70.0, level(1.0), 0.170, 0.050),
            ],
            &[
                on(1.0, 58.0, 0.040, 0.060),
                on(66.0, 58.0, 0.082, 0.090),
                on(88.0, 24.0, 0.088, 0.096),
                by(98.0, level(0.10), 0.080, 0.096),
                by(96.0, level(0.55), 0.068, 0.094),
                by(96.0, level(0.86), 0.094, 0.070),
                by(98.0, level(1.0), 0.180, 0.050),
            ],
            &[
                on(0.5, 82.0, 0.050, 0.055),
                on(104.0, 68.0, 0.086, 0.094),
                on(112.0, 24.0, 0.090, 0.100),
                by(116.0, level(0.10), 0.080, 0.100),
                by(116.0, level(0.55), 0.058, 0.096),
                by(116.0, level(0.86), 0.082, 0.072),
                by(116.0, level(1.0), 0.165, 0.050),
            ],
            &[
                on(200.0, 88.0, 0.062, 0.050),
                on(136.0, 60.0, 0.086, 0.094),
                on(136.0, 24.0, 0.092, 0.102),
                by(138.0, level(0.10), 0.080, 0.102),
                by(138.0, level(0.55), 0.050, 0.098),
                by(138.0, level(0.86), 0.070, 0.072),
                by(138.0, level(1.0), 0.150, 0.050),
            ],
            &[
                on(184.0, 82.0, 0.062, 0.050),
                on(178.0, 58.0, 0.086, 0.094),
                on(178.0, 24.0, 0.092, 0.102),
                by(178.0, level(0.10), 0.080, 0.102),
                by(178.0, level(0.55), 0.044, 0.098),
                by(178.0, level(0.86), 0.060, 0.072),
                by(178.0, level(1.0), 0.140, 0.050),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.06], [0.96, 0.95]],
        true,
        Lay {
            roll: 6.0,
            blunt: 0.55,
            ..LAY
        },
    );
}

/// A crest down the middle of a shaved head.
fn crest(kit: &mut Kit, height: f32) {
    let tall = (0.14 + 0.26 * height) * kit.bend.long.sqrt();
    // From the forehead over the crown to the nape, highest above the brow.
    let over = |share: f32, side: f32| {
        let turn = (30.0 + 178.0 * share).to_radians();
        (Vec3::Z * turn.det_cos() + Vec3::Y * turn.det_sin() + Vec3::X * side).normalize_or(Vec3::Y)
    };
    let own = |share: f32| {
        tall * (1.10 - 0.55 * smooth(0.25, 1.0, share)) * (0.72 + 0.28 * smooth(0.0, 0.12, share))
    };
    kit.wall(0.55, |share| (over(share, 0.0), own(share) * 0.72));
    let count = if kit.far() {
        8
    } else {
        (17.0 * kit.bend.many.min(1.2) / kit.coarse) as usize
    };
    let wide = if kit.far() { 2.2 } else { 1.0 };
    kit.still(|kit| {
        for i in 0..count {
            let share = i as f32 / (count - 1) as f32;
            let own = own(share) * [1.0, 1.10, 0.90, 1.04][i % 4];
            let place = |back: f32, side: f32, off: f32, half: f32| {
                let to = angles(over(share + back / 178.0, side));
                on(to.x, to.y, off, half * wide)
            };
            for (side, late) in [(0.085, 0.0), (0.045, 2.0)] {
                if kit.far() && side < 0.05 {
                    continue;
                }
                let own = own * if side < 0.05 { 1.08 } else { 0.90 };
                let points = [
                    place(late, side, -0.010, 0.050),
                    place(late + 2.0, side * 0.95, own * 0.34, 0.066),
                    place(late + 7.0, side * 0.60, own * 0.70, 0.052),
                    place(late + 16.0, side * 0.20, own, 0.007),
                ];
                kit.pair(
                    &points,
                    Lay {
                        flat: 0.5,
                        tone: 0.72 + [0.0, -0.18, 0.14][i % 3],
                        root: 0.25,
                        fine: true,
                        broad: true,
                        ..LAY
                    },
                );
            }
        }
    });
}

/// Short tight coils, close to the head.
fn coily(kit: &mut Kit) {
    let full = kit.bend.full * kit.bend.long.sqrt();
    let many = kit.bend.many;
    kit.cloud(&Cloud {
        off: 0.050 * full,
        fine: woolly(kit, 9),
        deep: 0.016 * full.sqrt(),
        curls: (640.0 * many / kit.coarse) as usize,
        long: 0.070 * full.sqrt(),
        half: 0.021,
        rough: 0.90,
        edge: 16.0,
    });
}

/// A great round cloud of it.
fn afro(kit: &mut Kit, size: f32) {
    let full = kit.bend.full * kit.bend.long.sqrt();
    let many = kit.bend.many;
    let off = (0.10 + 0.34 * size) * full;
    // The curls grow with the cloud.
    let own = 0.66 + 1.35 * off;
    kit.cloud(&Cloud {
        off,
        fine: woolly(kit, 9),
        deep: 0.030 * own,
        curls: (640.0 * many / kit.coarse) as usize,
        long: 0.110 * own,
        half: 0.032 * own,
        rough: 0.95,
        edge: 42.0,
    });
}

/// How finely a cloud's body is cut, by the copy and the budget.
fn woolly(kit: &Kit, fine: usize) -> usize {
    if kit.far() {
        return if kit.coarse > 1.5 { 3 } else { 6 };
    }
    match kit.coarse {
        ..2.0 => fine,
        _ => 6,
    }
}

/// Curls that spring off the head and fall to the jaw, from loose waves to
/// tight ringlets.
fn curly(kit: &mut Kit, curl: f32) {
    kit.base([0.050, 0.080], 0.05);
    kit.curtain([100.0, 260.0], 0.24, 0.03, 0.0);
    let lay = Lay {
        flat: 0.55,
        tone: 0.66,
        root: 0.5,
        curl: [0.040 - 0.014 * curl, 1.2 + 2.4 * curl],
        ..LAY
    };
    // An under row to the jaw, the row over it, and the crown's own.
    kit.rows(
        3,
        &[
            &[
                on(62.0, 22.0, 0.040, 0.050),
                on(74.0, 2.0, 0.090, 0.072),
                by(84.0, 0.36, 0.090, 0.074),
                by(80.0, 0.18, 0.100, 0.066),
                by(78.0, 0.04, 0.090, 0.016),
            ],
            &[
                on(116.0, 22.0, 0.040, 0.050),
                on(118.0, 2.0, 0.090, 0.072),
                by(118.0, 0.34, 0.080, 0.074),
                by(118.0, 0.16, 0.070, 0.066),
                by(118.0, 0.00, 0.070, 0.016),
            ],
            &[
                on(174.0, 20.0, 0.040, 0.050),
                on(174.0, 0.0, 0.090, 0.072),
                by(174.0, 0.34, 0.070, 0.074),
                by(174.0, 0.15, 0.050, 0.066),
                by(174.0, -0.03, 0.040, 0.016),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.25], [0.95, 0.8]],
        true,
        Lay {
            tone: 0.42,
            fine: true,
            ..lay
        },
    );
    kit.rows(
        4,
        &[
            &[
                on(28.0, 46.0, 0.060, 0.050),
                on(44.0, 34.0, 0.120, 0.074),
                on(62.0, 14.0, 0.130, 0.074),
                by(74.0, 0.46, 0.130, 0.066),
                by(74.0, 0.30, 0.120, 0.016),
            ],
            &[
                on(90.0, 56.0, 0.070, 0.050),
                on(94.0, 36.0, 0.140, 0.074),
                on(98.0, 12.0, 0.150, 0.074),
                by(100.0, 0.42, 0.140, 0.066),
                by(100.0, 0.24, 0.130, 0.016),
            ],
            &[
                on(170.0, 60.0, 0.070, 0.050),
                on(172.0, 36.0, 0.140, 0.074),
                on(172.0, 10.0, 0.150, 0.074),
                by(172.0, 0.40, 0.140, 0.066),
                by(172.0, 0.22, 0.120, 0.016),
            ],
        ],
        &[[1.0, 1.0], [1.06, 1.25], [0.94, 0.8]],
        true,
        lay,
    );
    kit.rows(
        4,
        &[
            &[
                on(14.0, 70.0, 0.080, 0.050),
                on(10.0, 50.0, 0.130, 0.076),
                on(18.0, 36.0, 0.120, 0.070),
                on(32.0, 20.0, 0.080, 0.016),
            ],
            &[
                on(80.0, 80.0, 0.080, 0.050),
                on(82.0, 62.0, 0.150, 0.076),
                on(82.0, 44.0, 0.160, 0.072),
                on(82.0, 24.0, 0.150, 0.016),
            ],
            &[
                on(170.0, 84.0, 0.080, 0.050),
                on(168.0, 64.0, 0.150, 0.076),
                on(168.0, 44.0, 0.160, 0.072),
                on(168.0, 24.0, 0.150, 0.016),
            ],
        ],
        &[[1.0, 1.0], [1.06, 1.2]],
        true,
        Lay { tone: 0.84, ..lay },
    );
}

/// Ropes from a parting on the left down to the shoulders.
fn locs(kit: &mut Kit) {
    kit.base([0.020, 0.024], 0.0);
    kit.curtain([108.0, 252.0], 0.0, -0.05, -0.1);
    let rope = Lay {
        flat: 1.0,
        tone: 0.72,
        twist: 34.0,
        root: 0.40,
        rope: true,
        blunt: 0.5,
        ..LAY
    };
    kit.rows(
        4,
        &[
            &[
                on(78.0, 24.0, 0.000, 0.036),
                on(84.0, 4.0, 0.040, 0.040),
                by(94.0, 0.38, 0.050, 0.043),
                by(90.0, 0.18, 0.040, 0.037),
                by(96.0, 0.00, 0.050, 0.042),
                by(92.0, -0.12, 0.060, 0.020),
            ],
            &[
                on(168.0, 24.0, 0.000, 0.036),
                on(166.0, 4.0, 0.040, 0.040),
                by(168.0, 0.38, 0.030, 0.043),
                by(168.0, 0.18, 0.000, 0.037),
                by(166.0, 0.00, 0.000, 0.042),
                by(168.0, -0.16, 0.020, 0.020),
            ],
        ],
        &[[1.0, 1.0], [1.0, 1.5]],
        true,
        Lay { tone: 0.42, ..rope },
    );
    kit.rows(
        5,
        &[
            &[
                on(33.0, 33.0, 0.000, 0.034),
                on(56.0, 34.0, 0.044, 0.044),
                on(70.0, 6.0, 0.056, 0.040),
                by(76.0, 0.36, 0.060, 0.046),
                by(68.0, 0.12, 0.070, 0.040),
                by(74.0, -0.10, 0.080, 0.045),
                by(70.0, -0.26, 0.090, 0.020),
            ],
            &[
                on(62.0, 54.0, 0.014, 0.034),
                on(88.0, 44.0, 0.056, 0.045),
                on(104.0, 10.0, 0.062, 0.041),
                by(112.0, 0.36, 0.060, 0.048),
                by(110.0, 0.12, 0.054, 0.041),
                by(110.0, -0.11, 0.060, 0.047),
                by(110.0, -0.29, 0.080, 0.020),
            ],
            &[
                on(150.0, 74.0, 0.020, 0.034),
                on(156.0, 48.0, 0.060, 0.045),
                on(160.0, 12.0, 0.066, 0.041),
                by(158.0, 0.36, 0.060, 0.048),
                by(162.0, 0.12, 0.040, 0.041),
                by(158.0, -0.12, 0.050, 0.047),
                by(160.0, -0.32, 0.070, 0.020),
            ],
        ],
        &[[1.0, 1.0], [1.08, 1.4], [0.95, 0.5]],
        false,
        rope,
    );
    kit.rows(
        8,
        &[
            &[
                on(30.0, 32.0, 0.000, 0.034),
                on(-12.0, 35.0, 0.046, 0.045),
                on(-52.0, 16.0, 0.056, 0.041),
                by(-70.0, 0.38, 0.060, 0.046),
                by(-62.0, 0.14, 0.080, 0.040),
                by(-68.0, -0.08, 0.080, 0.045),
                by(-64.0, -0.24, 0.090, 0.020),
            ],
            &[
                on(58.0, 54.0, 0.014, 0.034),
                on(-36.0, 72.0, 0.060, 0.045),
                on(-88.0, 34.0, 0.062, 0.041),
                by(-104.0, 0.38, 0.060, 0.048),
                by(-100.0, 0.14, 0.060, 0.041),
                by(-106.0, -0.10, 0.064, 0.047),
                by(-102.0, -0.28, 0.080, 0.020),
            ],
            &[
                on(140.0, 76.0, 0.020, 0.034),
                on(-168.0, 56.0, 0.060, 0.045),
                on(-180.0, 12.0, 0.066, 0.041),
                by(-182.0, 0.36, 0.060, 0.048),
                by(-180.0, 0.12, 0.040, 0.041),
                by(-186.0, -0.12, 0.050, 0.047),
                by(-182.0, -0.32, 0.070, 0.020),
            ],
        ],
        &[[1.0, 1.0], [1.08, 1.4], [0.95, 0.5]],
        false,
        rope,
    );
}

/// Rows plaited close to the scalp from the hairline back, their ends hanging
/// at the nape.
fn braids(kit: &mut Kit, rows: f32) {
    let count = 7.0 + 2.0 * (2.99 * rows).floor();
    let count = ((count * kit.bend.many * 0.5) as usize * 2 + 1).max(5);
    let half = 0.40 / count as f32;
    let step = 196.0 / (count - 1) as f32;
    for i in 0..count {
        let side = i as f32 - (count - 1) as f32 * 0.5;
        // The rows leave the hairline side by side and run back over the skull
        // as lines of longitude do on a globe laid on its side.
        let lean = (side * step).to_radians();
        let ring = Vec3::new(lean.det_sin(), lean.det_cos(), 0.0);
        let over = |turn: f32| {
            let turn = turn.to_radians();
            angles(Vec3::Z * turn.det_cos() + ring * turn.det_sin())
        };
        let first = (10..60)
            .map(|step| step as f32 * 2.0)
            .find(|&turn| {
                let to = over(turn);
                to.y > kit.skull.hairline(to.x) - kit.skull.moved(to.x) + 1.0
            })
            .unwrap_or(60.0);
        let line = |share: f32, off: f32, half: f32| {
            let to = over(first + (158.0 - first) * share);
            on(to.x, to.y, off, half)
        };
        let turn = 180.0 - 34.0 * side / (count as f32 * 0.5);
        let low = -0.14 - 0.06 * (i % 2) as f32;
        kit.one(
            &[
                line(0.0, 0.004, half * 0.4),
                line(0.12, 0.014, half),
                line(0.5, 0.018, half),
                line(0.8, 0.018, half),
                line(1.0, 0.018, half),
                by(turn, 0.24, 0.020, half),
                by(turn, 0.05, 0.016, half * 0.95),
                by(turn, low, 0.030, half * 0.6),
            ],
            Lay {
                flat: 0.95,
                tone: 0.70 + 0.08 * (i % 2) as f32,
                root: 0.15,
                plait: 0.058,
                ..LAY
            },
        );
    }
}
