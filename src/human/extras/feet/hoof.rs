//! Hooves: a faun's two claws, a horse's one, and a fiend's with the fire
//! still in them.

use glam::Vec3;

use super::{Coat, Leg, Stocking, footed, loft, rows, stocking};
use crate::det::DetMath;
use crate::extras::Slider;
use crate::human::extras::make::{chance, horn, ramp};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};

/// One claw of a cloven hoof seen from above, from its tip round by the
/// outside: how far before the ankle, and how far out of the cleft.
const CLAW: [[f32; 2]; 10] = [
    [0.147, 0.007],
    [0.138, 0.024],
    [0.112, 0.041],
    [0.075, 0.050],
    [0.032, 0.047],
    [0.002, 0.032],
    [-0.004, 0.014],
    [0.018, 0.004],
    [0.060, 0.002],
    [0.110, 0.002],
];

/// A whole hoof, the same way.
const WHOLE: [[f32; 2]; 14] = [
    [0.147, 0.0],
    [0.139, 0.026],
    [0.115, 0.045],
    [0.078, 0.054],
    [0.038, 0.052],
    [0.006, 0.040],
    [-0.008, 0.024],
    [0.006, 0.0],
    [-0.008, -0.024],
    [0.006, -0.040],
    [0.038, -0.052],
    [0.078, -0.054],
    [0.115, -0.045],
    [0.139, -0.026],
];

pub(super) fn grow(piece: &Piece, body: &Body, leg: &Leg, grown: &mut Grown) {
    let name = piece.style.name;
    let fiend = name == "fiend";
    let coat = piece.colour;
    // A fiend's hoof is as black as its coat; its second colour is the fire.
    let nail = if fiend {
        piece.colour * 0.75
    } else {
        piece.tip
    };
    let curl = 0.010 * piece.extra.curve.max(-0.5) + 0.002;
    let shaggy = piece.grown(Slider::Detail, 1.0, 0.20);

    let shade = |high: f32| {
        // Darker toward the hoof, as a deer's leg is; a horse's sock is not.
        let dark = if name == "horse" { 0.95 } else { 0.72 };
        coat * (dark + (1.0 - dark) * ramp(0.08, 0.24, high))
    };
    let of = Stocking {
        lift: 0.006,
        low: 0.082,
        front: 0.060,
    };
    stocking(body, leg, grown, &of, Finish::FEATHER, |at| {
        shade(at.y) * 0.86
    });

    // The pastern: out of the ankle, down and forward into the hoof.
    const SIDES: usize = 12;
    let rings = [
        leg.cuff(0.128, SIDES, 0.002 * body.scale),
        leg.cuff(0.104, SIDES, 0.0065 * body.scale),
        leg.oval([0.010, 0.082, 0.0], [0.050, 0.037, 0.010], SIDES),
        leg.oval([0.030, 0.066, 0.0], [0.052, 0.039, 0.010], SIDES),
        leg.oval([0.046, 0.050, 0.0], [0.050, 0.038, 0.006], SIDES),
    ];
    let mesh = loft(&rings, |row, _| {
        shade([0.13, 0.10, 0.08, 0.07, 0.06][row]) * 0.86
    });
    footed(grown, leg, mesh, Finish::FEATHER);

    // The hoof itself: straight walls that lean back, worn pale at the floor.
    let horny = Finish::dull(if fiend { 0.24 } else { 0.34 });
    let rings: [(f32, f32, f32); 6] = [
        (0.0012, 0.95, 0.0),
        (0.0060, 1.00, 0.0),
        (0.0240, 0.95, -0.006),
        (0.0400, 0.90, -0.012),
        (0.0570, 0.84, -0.018),
        (0.0640, 0.72, -0.019),
    ];
    let wall = |outline: &[[f32; 2]], side: f32, gap: f32| {
        let middle = [
            0.066,
            if outline.len() == CLAW.len() {
                0.025
            } else {
                0.0
            },
        ];
        let rings: Vec<Vec<Vec3>> = rings
            .iter()
            .map(|&(up, share, back)| {
                outline
                    .iter()
                    .map(|&[ahead, out]| {
                        let along = middle[0] + (ahead - middle[0]) * share + back;
                        let aside = middle[1] + (out - middle[1]) * share;
                        let tip = ramp(0.075, 0.150, ahead);
                        // Higher in front than at the heel, the tips turned up.
                        let up = up * (0.90 + 0.22 * tip) + curl * tip * tip;
                        let splay = gap * (0.35 + 0.65 * ramp(0.0, 0.14, ahead));
                        leg.foot(along, up.max(0.001), side * (aside + splay))
                    })
                    .collect()
            })
            .collect();
        loft(&rings, |row, _| {
            nail * [0.55, 1.35, 1.10, 0.95, 1.05, 0.7][row]
        })
    };
    if name == "horse" {
        footed(grown, leg, wall(&WHOLE, 1.0, 0.0), horny);
        // The shoe under it.
        let iron = |up: f32, share: f32| -> Vec<Vec3> {
            WHOLE
                .iter()
                .map(|&[ahead, out]| {
                    let tip = ramp(0.075, 0.150, ahead);
                    let along = 0.066 + (ahead - 0.066) * share;
                    leg.foot(along, up + curl * tip * tip, out * share)
                })
                .collect()
        };
        let shoe = loft(&[iron(0.0004, 1.0), iron(0.0050, 1.025)], |_, _| {
            Vec3::splat(0.52)
        });
        footed(grown, leg, shoe, Finish::STEEL);
    } else {
        let gap = 0.0030 * piece.grown(Slider::Spread, 1.0, 0.55);
        for side in [1.0, -1.0] {
            footed(grown, leg, wall(&CLAW, side, gap), horny);
        }
        // The two small claws behind, clear of the floor.
        for side in [1.0f32, -1.0] {
            let path = [
                [-0.030, 0.062, 0.018],
                [-0.046, 0.050, 0.021],
                [-0.054, 0.034, 0.022],
            ]
            .map(|[along, up, out]: [f32; 3]| leg.foot(along, up, side * out));
            let claw = horn(
                &path,
                6,
                |on| 0.0125 * body.scale * leg.size * (1.0 - 0.85 * on * on),
                |_, _| 0.0,
                |on, _| nail * (0.9 + 0.4 * on),
            );
            footed(grown, leg, claw, horny);
        }
    }
    if fiend {
        // Fire in the cleft, and where the horn meets the hide.
        let lamp = Finish::dull(0.4).lit(piece.tip, piece.glow);
        let slab = [0.004, 0.058].map(|up| leg.oval([0.060, up, 0.0], [0.064, 0.007, 0.0], 8));
        footed(grown, leg, loft(&slab, |_, _| piece.tip), lamp);
        let band = [(0.0575, 0.86), (0.0660, 0.76)].map(|(up, share)| -> Vec<Vec3> {
            let edge = WHOLE.iter().map(|&[ahead, out]| {
                let up = up * (0.90 + 0.22 * ramp(0.075, 0.150, ahead));
                leg.foot(0.048 + (ahead - 0.066) * share, up, out * share)
            });
            edge.collect()
        });
        footed(grown, leg, loft(&band, |_, _| piece.tip), lamp);
    }

    // The coat, and the long hair that falls over the hoof.
    let mut fur = Coat::default();
    let count = [
        ((leg.top - 0.09) * 48.0 * shaggy).round().clamp(3.0, 14.0) as usize,
        16,
    ];
    rows(body, leg, 0.092, count, |seat, on, which| {
        let own = 0.90 + 0.20 * chance(which + 17);
        let tone = shade(leg.top - (leg.top - 0.09) * on) * own;
        let root = body.tone.lerp(tone * 0.9, ramp(-0.10, 0.30, on));
        let long = (0.042 + 0.014 * on) * shaggy.det_powf(0.6) * (0.8 + 0.4 * chance(which + 5));
        fur.lock(
            seat.at + seat.out * 0.004 * body.scale,
            [Vec3::NEG_Y, seat.out],
            [long * body.scale, 0.0135 * body.scale, 0.08 + 0.06 * on],
            [root, tone * 1.14],
            seat.skin,
        );
    });
    let horse = name == "horse";
    let around = 15;
    for (layer, (up, reach)) in [(0.104, 0.9), (0.088, 0.9), (0.074, 1.0)]
        .into_iter()
        .enumerate()
    {
        for step in 0..around {
            let which = layer * around + step + 500;
            let turn = std::f32::consts::TAU
                * (step as f32 + 0.5 * layer as f32 + 0.5 * (chance(which) - 0.5))
                / around as f32;
            let (ahead, aside) = (turn.det_cos(), turn.det_sin());
            let back = ramp(0.6, -0.9, ahead);
            let along = 0.010 + 0.012 * layer as f32;
            let root = leg.foot(along + ahead * 0.050, up + 0.008 * ahead, aside * 0.038);
            let out = (leg.ahead * ahead * 0.8 + leg.side * aside).normalize_or(Vec3::Z);
            let long = if horse {
                0.044 + 0.026 * back
            } else {
                0.026 + 0.020 * back
            } * reach
                * shaggy
                * (0.8 + 0.4 * chance(which + 3));
            let stand = if horse { 0.34 } else { 0.30 };
            let tone = shade(0.09) * (0.88 + 0.26 * chance(which + 29));
            fur.lock(
                root,
                [Vec3::NEG_Y, out],
                [
                    long.min(up * 0.95) * leg.unit * leg.size,
                    0.026 * leg.unit * leg.size,
                    stand,
                ],
                [tone * 0.86, tone * 1.2],
                leg.hold(root),
            );
        }
    }
    fur.done(grown);
}
