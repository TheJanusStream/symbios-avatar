//! Feet that were built: a robot's, and a runner's blades.

use glam::Vec3;

use super::{ANKLE, KNEE, Leg, both, footed, loft, two};
use crate::extras::Slider;
use crate::human::extras::make::{cut, ramp, turned};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};
use crate::human::template::mirrored_joint;
use crate::mesh::PolyMesh;

const SHELL: Finish = Finish {
    roughness: 0.32,
    ..Finish::STEEL
};
const RUBBER: Vec3 = Vec3::new(0.070, 0.072, 0.080);

/// Adds a piece the shin alone carries, and its image.
fn shin(grown: &mut Grown, mesh: PolyMesh, finish: Finish) {
    let skins = vec![two(KNEE, mirrored_joint(KNEE), 0.0); mesh.vertex_count()];
    both(grown, mesh, finish, skins);
}

/// The skin of the leg goes from a hand under the cuff's edge down.
fn bare(body: &Body, leg: &Leg, grown: &mut Grown) {
    for (at, place) in body.template.places.iter().enumerate() {
        let on = !place.head && !place.inside && place.at.x.abs() < 0.30;
        if on && place.at.y < leg.top - 0.030 {
            grown.hidden.push(at);
        }
    }
}

/// A shell round the shin from the cuff's edge down to `low`, with lit rings.
fn cuff(piece: &Piece, body: &Body, leg: &Leg, grown: &mut Grown, low: f32) {
    const SIDES: usize = 14;
    // Nobody sees it in trousers, and it would only wear them through.
    if leg.clothed {
        return;
    }
    let thick = |of: f32| of * body.scale;
    let tall = leg.top - low;
    let rows = [
        (1.0, -0.003, 0.5),
        (1.0, 0.0085, 1.15),
        (0.93, 0.0100, 1.15),
        (0.90, 0.0060, 0.40),
        (0.84, 0.0060, 0.40),
        (0.81, 0.0095, 1.0),
        (0.30, 0.0085, 1.0),
        (0.10, 0.0100, 1.1),
        (0.0, 0.0070, 0.9),
        (0.0, -0.006, 0.4),
    ];
    let rings: Vec<Vec<Vec3>> = rows
        .iter()
        .map(|&(on, lift, _)| leg.cuff(low + tall * on, SIDES, thick(lift)))
        .collect();
    let mesh = loft(&rings, |row, _| piece.colour * rows[row].2);
    shin(grown, cut(&mesh), SHELL);
    if piece.extra.detail > -2.0 {
        let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
        let rings = [0.856, 0.884].map(|on| leg.cuff(low + tall * on, SIDES, thick(0.0072)));
        shin(grown, loft(&rings, |_, _| piece.tip), lamp);
    }
}

pub(super) fn robot(piece: &Piece, body: &Body, leg: &Leg, grown: &mut Grown) {
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let lights = piece.extra.detail;
    bare(body, leg, grown);
    cuff(piece, body, leg, grown, 0.125);

    // The ankle: a boot of black rubber between shell and foot.
    let rings = [
        leg.cuff(0.145, 12, -0.003 * body.scale),
        leg.cuff(0.122, 12, 0.002 * body.scale),
        leg.oval([-0.002, 0.106, 0.0], [0.042, 0.032, 0.0], 12),
        leg.oval([0.000, 0.096, 0.0], [0.046, 0.036, 0.0], 12),
        leg.oval([0.002, 0.086, 0.0], [0.042, 0.032, 0.0], 12),
        leg.oval([0.004, 0.076, 0.0], [0.047, 0.037, 0.0], 12),
        leg.oval([0.006, 0.050, 0.0], [0.045, 0.036, 0.0], 12),
    ];
    let mesh = loft(&rings, |row, _| {
        RUBBER * if row % 2 == 1 { 1.5 } else { 0.9 }
    });
    footed(grown, leg, mesh, Finish::dull(0.6));

    // A foot in three blocks, each with its edges broken.
    // A hem falls over the heel.
    let hem = if leg.clothed { 0.80 } else { 1.0 };
    let block = |stations: &[[f32; 3]], low: f32| -> PolyMesh {
        let rings: Vec<Vec<Vec3>> = stations
            .iter()
            .map(|&[along, high, wide]| {
                [
                    [1.0, 0.0],
                    [1.0, 0.55],
                    [0.72, 1.0],
                    [-0.72, 1.0],
                    [-1.0, 0.55],
                    [-1.0, 0.0],
                ]
                .map(|[out, up]: [f32; 2]| leg.foot(along, low + (high - low) * up, out * wide))
                .to_vec()
            })
            .collect();
        loft(&rings, |_, step| {
            piece.colour * [0.8, 1.0, 1.15, 1.15, 1.0, 0.8][step]
        })
    };
    let blocks: [&[[f32; 3]]; 3] = [
        &[
            [-0.060, 0.040, 0.026],
            [-0.052, 0.060 * hem, 0.034],
            [-0.018, 0.066 * hem, 0.038],
            [-0.012, 0.052, 0.036],
        ],
        &[
            [-0.006, 0.056, 0.036],
            [0.002, 0.074, 0.040],
            [0.050, 0.070, 0.044],
            [0.112, 0.044, 0.049],
            [0.122, 0.034, 0.047],
        ],
        &[
            [0.129, 0.034, 0.047],
            [0.137, 0.040, 0.049],
            [0.178, 0.030, 0.044],
            [0.196, 0.017, 0.032],
        ],
    ];
    for stations in blocks {
        footed(grown, leg, cut(&block(stations, 0.012)), SHELL);
        // Its sole, a little wider, and the light between the two.
        let slab = |low: f32, high: f32, more: f32| {
            [low, high].map(|up| {
                let edge = |side: f32| {
                    stations
                        .iter()
                        .map(move |&[along, _, wide]| leg.foot(along, up, side * (wide + more)))
                };
                edge(1.0).chain(edge(-1.0).rev()).collect::<Vec<Vec3>>()
            })
        };
        let sole = loft(&slab(0.0008, 0.0095, 0.002), |_, _| RUBBER);
        footed(grown, leg, cut(&sole), Finish::dull(0.7));
        if lights > -1.0 {
            let strip = loft(&slab(0.0085, 0.0135, 0.0006), |_, _| piece.tip);
            footed(grown, leg, strip, lamp);
        }
    }

    // Drums on the ankle's hinge.
    let size = leg.unit * leg.size;
    for side in [1.0f32, -1.0] {
        let out = leg.side * side;
        let at = leg.foot(0.0, 0.0764, side * 0.026);
        let drum = turned(
            at,
            out,
            12,
            &[
                (0.0, 0.026 * size, piece.colour * 0.5),
                (0.016 * size, 0.026 * size, piece.colour),
                (0.020 * size, 0.022 * size, piece.colour * 1.2),
                (0.020 * size, 0.015 * size, piece.colour * 0.4),
                (0.016 * size, 0.013 * size, piece.colour * 0.4),
            ],
        );
        footed(grown, leg, cut(&drum), SHELL);
        if lights > -0.5 {
            let lens = turned(
                at + out * 0.0165 * size,
                out,
                8,
                &[
                    (0.0, 0.012 * size, piece.tip),
                    (0.003 * size, 0.009 * size, piece.tip),
                ],
            );
            footed(grown, leg, lens, lamp);
        }
    }
}

pub(super) fn blades(piece: &Piece, body: &Body, leg: &Leg, grown: &mut Grown) {
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    bare(body, leg, grown);
    let low = leg.top - 0.120;
    cuff(piece, body, leg, grown, low);
    // The end of the socket.
    let cup = [
        leg.cuff(low + 0.010, 12, 0.0),
        leg.cuff(low - 0.004, 12, -0.004 * body.scale),
        leg.cuff(low - 0.014, 12, -0.014 * body.scale),
        leg.cuff(low - 0.019, 12, -0.030 * body.scale),
    ];
    if !leg.clothed {
        shin(grown, loft(&cup, |_, _| RUBBER), Finish::dull(0.5));
    }

    // The spring: from behind the calf down, back, and under the leg to the
    // toes. In trousers it stays inside the leg as far as they reach.
    let bow = piece.grown(Slider::Curve, 1.0, 0.30);
    let start = if leg.clothed {
        [
            [-0.014, low + 0.070],
            [-0.014, low + 0.020],
            [-0.016, low - 0.045],
            [-0.024 - 0.008 * bow, 0.074],
            [-0.018 - 0.008 * bow, 0.032],
        ]
    } else {
        [
            [-0.050, low + 0.070],
            [-0.052, low + 0.020],
            [-0.052 - 0.022 * bow, low - 0.045],
            [-0.050 - 0.026 * bow, 0.082],
            [-0.024 - 0.014 * bow, 0.034],
        ]
    };
    let end = [
        [0.030, 0.0115],
        [0.090, 0.0095],
        [0.140, 0.0115],
        [0.172, 0.0220],
    ];
    let knots: Vec<Vec3> = start
        .iter()
        .chain(&end)
        .map(|&[along, up]| Vec3::new(along, up, 0.0))
        .collect();
    let line = crate::human::extras::make::through(&knots, 2);
    let last = line.len() - 1;
    let ring = |row: usize, thick: f32, share: f32| -> Vec<Vec3> {
        let ahead = (line[(row + 1).min(last)] - line[row.saturating_sub(1)]).normalize_or(Vec3::X);
        // Across the blade's face, away from the leg and the floor's side up.
        let face = Vec3::new(-ahead.y, ahead.x, 0.0);
        let on = row as f32 / last as f32;
        let wide = (0.021 + 0.013 * ramp(0.35, 0.75, on)) * (1.0 - 0.35 * ramp(0.88, 1.0, on));
        [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]]
            .map(|[out, up]: [f32; 2]| {
                let at = line[row] + face * up * thick;
                leg.foot(at.x, at.y.max(0.0008), out * wide * share)
            })
            .to_vec()
    };
    let carried = |mesh: &PolyMesh| {
        mesh.positions
            .iter()
            .map(|&at| {
                let high = at.y / leg.high;
                if high > 0.06 {
                    two(ANKLE, KNEE, ramp(0.06, low, high))
                } else {
                    leg.hold(at)
                }
            })
            .collect()
    };
    let rings: Vec<Vec<Vec3>> = (0..=last).map(|row| ring(row, 0.0052, 1.0)).collect();
    let blade = cut(&loft(&rings, |_, step| {
        piece.colour * if step == 0 || step == 3 { 1.5 } else { 1.0 }
    }));
    let skins = carried(&blade);
    both(grown, blade, Finish::dull(0.22), skins);
    if piece.extra.detail > -2.0 {
        // A stripe of light down the back of it, wide enough to show from
        // either side.
        let rings: Vec<Vec<Vec3>> = (1..last - 1).map(|row| ring(row, 0.0030, 1.03)).collect();
        let stripe = loft(&rings, |_, _| piece.tip);
        let skins = carried(&stripe);
        both(grown, stripe, lamp, skins);
    }
    // The tread under the toes.
    let tread: Vec<Vec<Vec3>> = [
        (0.040, 0.030),
        (0.090, 0.036),
        (0.140, 0.035),
        (0.160, 0.028),
    ]
    .iter()
    .map(|&(along, wide): &(f32, f32)| {
        let lift = 0.008 * ramp(0.135, 0.165, along);
        [[1.0, 0.0065], [1.0, 0.0006], [-1.0, 0.0006], [-1.0, 0.0065]]
            .map(|[out, up]: [f32; 2]| leg.foot(along, up + lift, out * wide))
            .to_vec()
    })
    .collect();
    footed(
        grown,
        leg,
        cut(&loft(&tread, |_, _| RUBBER)),
        Finish::dull(0.8),
    );
}
