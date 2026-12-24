//! Beards, drawn on the resting lower face: directions are seen from the
//! middle of the jaw. The chin lies near 40 degrees down, the lip's upper edge
//! near 3 up, the mouth's corners 23 round, the ears past 100.
//!
//! Every lock is held by the skin its root grows from, so a beard opens with
//! the mouth.

use super::kit::{Kit, LAY, Lay, Point, jaw};
use crate::hair::follicle::{chin, flanks, moustache};
use crate::hair::{ChinStyle, FlankStyle, MoustacheStyle};

/// Short hair lying down on the face.
const HAIR: Lay = Lay {
    flat: 0.55,
    tone: 0.62,
    root: 0.30,
    fine: true,
    ..LAY
};

/// Hair on the upper lip. No lock of it reaches below the lip's own edge
/// before the mouth's corner.
pub(crate) fn moustache(kit: &mut Kit, style: MoustacheStyle, asked: &moustache::Params) {
    let wide = 1.0 + 0.28 * asked.width;
    let low = -1.2 * asked.drop;
    let end = 1.0 + 0.8 * asked.width.max(0.0);
    // The two edges of one side, from under the nose out: the locks lie
    // between them like feathers. `out` draws the ends.
    let wing = |kit: &mut Kit, count: usize, ends: [&[Point]; 2]| {
        let mut under = vec![
            jaw(1.5, 5.0 + low, -0.004, 0.014),
            jaw(9.0 * wide, 5.8 + low, 0.020, 0.024),
            jaw(19.0 * wide, 1.8 + low, 0.026, 0.024),
        ];
        let mut over = vec![
            jaw(2.5, 8.8, -0.004, 0.014),
            jaw(9.0 * wide, 10.6, 0.022, 0.026),
            jaw(18.0 * wide, 8.4, 0.028, 0.026),
        ];
        under.extend(ends[0]);
        over.extend(ends[1]);
        kit.rows(
            count,
            &[&under, &over],
            &[[1.0, 1.0], [1.05, 1.0], [0.95, 1.0]],
            true,
            HAIR,
        );
    };
    match style {
        MoustacheStyle::None => {}
        MoustacheStyle::Chevron => wing(
            kit,
            3,
            [
                &[
                    jaw(27.0 * wide, -5.0 * end, 0.022, 0.020),
                    jaw(32.0 * wide, -13.0 * end, 0.010, 0.005),
                ],
                &[
                    jaw(27.0 * wide, 0.0, 0.022, 0.022),
                    jaw(35.0 * wide, -9.0 * end, 0.010, 0.005),
                ],
            ],
        ),
        MoustacheStyle::Handlebar { sweep } => {
            // Out along the lip, then a waxed curl up beside the cheek.
            let curl = |up: f32| {
                [
                    jaw(28.0 * wide, -3.0 + up, 0.036, 0.022),
                    jaw((36.0 + 3.0 * sweep) * wide, -2.0 + up, 0.050, 0.018),
                    jaw(
                        (41.0 + 6.0 * sweep) * wide,
                        3.0 + 6.0 * sweep + up,
                        0.060 + 0.02 * sweep,
                        0.013,
                    ),
                    jaw(
                        (39.0 + 5.0 * sweep) * wide,
                        8.0 + 11.0 * sweep + 0.5 * up,
                        0.064 + 0.03 * sweep,
                        0.004,
                    ),
                ]
            };
            wing(kit, 3, [&curl(-1.0), &curl(2.0)]);
        }
        MoustacheStyle::Pencil { ride } => {
            let up = 5.0 + 6.5 * ride + low;
            kit.pair(
                &[
                    jaw(1.6, up + 0.8, -0.003, 0.010),
                    jaw(9.0 * wide, up + 0.6, 0.010, 0.014),
                    jaw(19.0 * wide, up - 4.4, 0.012, 0.013),
                    jaw(28.0 * wide, up - 12.0 * end, 0.004, 0.004),
                ],
                Lay { flat: 0.7, ..HAIR },
            );
        }
        MoustacheStyle::Sculpted { flare } => {
            // Full and heavy, its ends from turned down to thrown wide.
            let end = |up: f32| {
                [
                    jaw(
                        (28.0 + 4.0 * flare) * wide,
                        -4.0 + 4.0 * flare + up,
                        0.044,
                        0.030,
                    ),
                    jaw(
                        (33.0 + 20.0 * flare) * wide,
                        -16.0 + 21.0 * flare + up,
                        0.022 + 0.070 * flare,
                        0.006,
                    ),
                ]
            };
            wing(kit, 4, [&end(-1.0), &end(4.0)]);
        }
    }
}

/// Hair on the chin, `low` drawing how a lock at a place round it ends.
fn pad(kit: &mut Kit, count: usize, asked: &chin::Params, end: [f32; 3], lay: Lay) {
    let wide = 1.0 + 0.30 * asked.width;
    let top = 3.0 * asked.rise;
    let [round, up, off] = end;
    // Straight down there is only throat to stand on, far below: the ends stop
    // short of that.
    let back = asked.under * if asked.under > 0.0 { 2.0 } else { 3.5 };
    kit.rows(
        count,
        &[
            &[
                jaw(0.0, -19.0 + top, -0.004, 0.026),
                jaw(0.0, -29.0, 0.026, 0.040),
                jaw(0.0, -44.0, 0.046, 0.044),
                jaw(0.0, up - back, off, 0.006),
            ],
            &[
                jaw(17.0 * wide, -22.0 + top, -0.004, 0.026),
                jaw(20.0 * wide, -32.0, 0.024, 0.040),
                jaw(20.0 * wide, -46.0, 0.042, 0.042),
                jaw(round * 0.6, up - 2.0 - back, off * 0.92, 0.006),
            ],
            &[
                jaw(29.0 * wide, -17.0 + top, -0.004, 0.024),
                jaw(32.0 * wide, -31.0, 0.022, 0.036),
                jaw(31.0 * wide, -47.0, 0.034, 0.038),
                jaw(round, up - 4.0 - back, off * 0.72, 0.006),
            ],
        ],
        &[[1.0, 1.0], [1.05, 1.12], [0.95, 0.92]],
        true,
        lay,
    );
    // Behind them, dark, from under the chin: without it a beard is a curtain.
    let back = back.min(0.0);
    kit.rows(
        2,
        &[
            &[
                jaw(0.0, -46.0, -0.004, 0.060),
                jaw(0.0, -58.0, 0.030, 0.080),
                jaw(0.0, up - 6.0 - back, off * 0.62, 0.008),
            ],
            &[
                jaw(31.0 * wide, -44.0, -0.004, 0.054),
                jaw(28.0 * wide, -58.0, 0.026, 0.060),
                jaw(round, up - 8.0 - back, off * 0.50, 0.008),
            ],
        ],
        &[[1.0, 1.0], [1.0, 1.1]],
        true,
        Lay {
            tone: lay.tone - 0.32,
            blunt: 0.0,
            ..lay
        },
    );
}

/// The beard's own body along the front of the jaw, close.
fn chinstrap(kit: &mut Kit, asked: &chin::Params, off: f32) {
    pad(kit, 4, asked, [34.0, -64.0, off], Lay { tone: 0.5, ..HAIR });
}

pub(crate) fn chin(kit: &mut Kit, style: ChinStyle, asked: &chin::Params) {
    match style {
        ChinStyle::None => {}
        ChinStyle::Goatee { point } => {
            let end = [
                30.0 - 26.0 * point,
                -58.0 - 8.0 * point,
                0.09 + 0.13 * point,
            ];
            pad(kit, 4, asked, end, HAIR);
        }
        ChinStyle::Full => {
            pad(kit, 5, asked, [40.0, -66.0, 0.17], HAIR);
            // A shorter layer over it, so that it has depth.
            pad(
                kit,
                2,
                &chin::Params {
                    width: asked.width - 0.5,
                    ..*asked
                },
                [22.0, -52.0, 0.125],
                Lay { tone: 0.78, ..HAIR },
            );
        }
        ChinStyle::Braided { twist } => {
            chinstrap(kit, asked, 0.06);
            // One thick plait at a loose turn, three at a hard one.
            let own = 0.052 - 0.020 * twist;
            let plait = Lay {
                flat: 0.95,
                tone: 0.74,
                root: 0.2,
                plait: 0.080 - 0.036 * twist,
                ..LAY
            };
            let run = |round: f32, own: f32, long: f32| {
                [
                    jaw(round, -34.0, 0.020, own * 0.9),
                    jaw(round, -50.0, 0.070, own * 1.1),
                    jaw(round * 0.9, -62.0, 0.21, own),
                    jaw(round * 0.8, -69.0, 0.21 + 0.14 * long, own * 0.85),
                    jaw(round * 0.7, -73.0, 0.21 + 0.30 * long, own * 0.35),
                ]
            };
            kit.one(&run(0.0, own, 1.0), plait);
            if twist > 0.5 {
                kit.pair(&run(19.0, own * 0.8, 0.55), plait);
            }
        }
        ChinStyle::Sculpted { length } => {
            // One clean block, its edge cut straight.
            let end = [
                34.0 - 8.0 * length,
                -61.0 - 8.0 * length,
                0.07 + 0.34 * length,
            ];
            let lay = Lay {
                blunt: 0.75,
                flat: 0.5,
                ..HAIR
            };
            pad(kit, 6, asked, end, lay);
        }
    }
}

/// Hair along the jaw to the ear.
pub(crate) fn flanks(kit: &mut Kit, style: FlankStyle, asked: &flanks::Params) {
    let cheek = 8.0 * asked.cheek;
    let fore = 6.0 * asked.sideburn;
    // Down and forward off the cheek, over the edge of the jaw: from beside
    // the chin to the ear.
    let band = |kit: &mut Kit, count: usize, off: f32, under: f32, lay: Lay| {
        let under = under + 6.0 * asked.under;
        kit.rows(
            count,
            &[
                &[
                    jaw(33.0, -10.0 + 0.5 * cheek, -0.004, 0.026),
                    jaw(35.0, -26.0, 0.7 * off, 0.044),
                    jaw(36.0, -42.0, off, 0.042),
                    jaw(33.0, -52.0 - under, 1.3 * off, 0.006),
                ],
                &[
                    jaw(58.0, 2.0 + cheek, -0.004, 0.028),
                    jaw(56.0, -16.0, 0.7 * off, 0.048),
                    jaw(53.0, -36.0, off, 0.046),
                    jaw(47.0, -48.0 - under, 1.3 * off, 0.006),
                ],
                &[
                    jaw(84.0 - fore, 19.0 + cheek, -0.004, 0.028),
                    jaw(80.0 - fore, -2.0, 0.7 * off, 0.052),
                    jaw(74.0, -25.0, off, 0.048),
                    jaw(66.0, -40.0 - under, 1.2 * off, 0.006),
                ],
                &[
                    jaw(99.0 - fore, 40.0, -0.004, 0.026),
                    jaw(98.0 - fore, 21.0, 0.6 * off, 0.040),
                    jaw(95.0, -4.0, 0.8 * off, 0.042),
                    jaw(86.0, -24.0 - under, off, 0.006),
                ],
            ],
            &[[1.0, 1.0], [1.05, 1.15], [0.95, 0.9]],
            true,
            lay,
        );
    };
    match style {
        FlankStyle::None => {}
        FlankStyle::Sideburns { drop } => {
            let end = 6.0 - 34.0 * drop;
            let strip = |round: f32, half: f32| {
                [
                    jaw(round - 0.6 * fore, 45.0, 0.000, half * 0.8),
                    jaw(round - fore, 30.0, 0.024, half),
                    jaw(round - 2.0 - fore, 0.5 * (30.0 + end), 0.026, half * 1.1),
                    jaw(round - 7.0 - 8.0 * drop - fore, end, 0.016, 0.006),
                ]
            };
            kit.rows(
                3,
                &[&strip(93.0, 0.030), &strip(106.0, 0.030)],
                &[[1.0, 1.0], [1.05, 1.12], [0.95, 0.9]],
                true,
                HAIR,
            );
        }
        FlankStyle::FullConnect { reach } => {
            band(kit, 5, 0.040, 14.0 * reach, HAIR);
        }
        FlankStyle::Sculpted => {
            let lay = Lay { blunt: 0.7, ..HAIR };
            band(kit, 5, 0.056, 2.0, lay);
        }
    }
}
