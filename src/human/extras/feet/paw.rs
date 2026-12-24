//! Beasts' feet: the heel and the instep of the wearer's own under a coat,
//! and in front of them broad toes with claws.

use glam::Vec3;

use super::{Coat, Leg, SOLE, Stocking, footed, loft, rows, scales, stocking};
use crate::det::DetMath;
use crate::extras::Slider;
use crate::human::extras::make::{chance, horn, ramp, scale};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};
use crate::mesh::PolyMesh;

/// What tells one beast's foot from another's, in metres of the reference
/// foot.
struct Beast {
    /// Each toe: where it starts across the foot, how far it runs, and how
    /// far it turns outward, in radians.
    toes: &'static [[f32; 3]],
    thick: f32,
    /// How long its claws are, and how much of that they hook.
    claw: f32,
    hook: f32,
    /// How far off the leg its coat stands.
    coat: f32,
}

const WOLF: Beast = Beast {
    toes: &[
        [-0.0370, 0.056, -0.10],
        [-0.0130, 0.072, -0.03],
        [0.0130, 0.072, 0.03],
        [0.0370, 0.056, 0.10],
    ],
    thick: 0.0168,
    claw: 0.026,
    hook: 0.40,
    coat: 0.006,
};
const CAT: Beast = Beast {
    toes: &[
        [-0.0340, 0.050, -0.06],
        [-0.0118, 0.064, -0.02],
        [0.0118, 0.064, 0.02],
        [0.0340, 0.050, 0.06],
    ],
    thick: 0.0172,
    claw: 0.013,
    hook: 0.55,
    coat: 0.004,
};
const DRAGON: Beast = Beast {
    toes: &[
        [-0.0330, 0.074, -0.20],
        [0.0000, 0.092, 0.0],
        [0.0330, 0.074, 0.20],
    ],
    thick: 0.0195,
    claw: 0.044,
    hook: 0.55,
    coat: 0.004,
};

/// How high the top of the foot lies, by how far before the ankle.
fn instep(along: f32) -> f32 {
    const TOP: [[f32; 2]; 6] = [
        [0.015, 0.128],
        [0.039, 0.105],
        [0.059, 0.082],
        [0.081, 0.063],
        [0.105, 0.046],
        [0.135, 0.034],
    ];
    let at = TOP
        .iter()
        .position(|own| own[0] >= along)
        .unwrap_or(TOP.len() - 1)
        .max(1);
    let ([from, high], [to, low]) = (TOP[at - 1], TOP[at]);
    high + (low - high) * ((along - from) / (to - from)).clamp(0.0, 1.0)
}

pub(super) fn grow(piece: &Piece, body: &Body, leg: &Leg, grown: &mut Grown) {
    let name = piece.style.name;
    let beast = match name {
        "cat" => CAT,
        "dragon" => DRAGON,
        _ => WOLF,
    };
    let scaly = name == "dragon";
    let shaggy = piece.grown(Slider::Detail, 1.0, 0.20);
    let pad = if name == "cat" {
        Vec3::new(0.72, 0.42, 0.40)
    } else {
        piece.colour * 0.30
    };
    // A cat's second colour is its socks, a wolf's and a dragon's their claws.
    let sock = |along: f32, high: f32| {
        let white = if name == "cat" {
            ramp(0.02, 0.075, along) * ramp(0.10, 0.055, high)
        } else {
            0.0
        };
        let own = if scaly {
            piece.colour
        } else {
            piece.colour * (0.82 + 0.18 * ramp(0.05, 0.22, high))
        };
        own.lerp(piece.tip, white)
    };
    let finish = if scaly {
        Finish::dull(0.45)
    } else {
        Finish::FEATHER
    };
    let of = Stocking {
        lift: beast.coat,
        low: -1.0,
        front: 0.092,
    };
    stocking(body, leg, grown, &of, finish, |at| {
        if at.y < 0.010 {
            pad
        } else {
            sock(at.z - SOLE, at.y) * if scaly { 0.62 } else { 0.86 }
        }
    });

    // The front of the foot, spreading out of the instep.
    const SIDES: usize = 12;
    let section = |along: f32, tall: f32, wide: f32| -> Vec<Vec3> {
        (0..SIDES)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as f32 / SIDES as f32;
                let (up, out) = (turn.det_cos(), turn.det_sin());
                // Flat below, round above.
                let up = tall * (0.42 + if up > 0.0 { 0.58 } else { 0.41 } * up);
                leg.foot(along, up.max(0.002), out * wide + 0.003)
            })
            .collect()
    };
    let spread = piece.grown(Slider::Spread, 1.0, 0.30);
    let rings = [
        section(0.028, 0.070, 0.032),
        section(0.052, 0.074, 0.043),
        section(0.076, 0.066, 0.051 * spread.det_powf(0.3)),
        section(0.105, 0.045, 0.052 * spread.det_powf(0.4)),
        section(0.122, 0.026, 0.046 * spread.det_powf(0.4)),
    ];
    let along = [0.028, 0.052, 0.080, 0.105, 0.122];
    let mesh = loft(&rings, |row, step| {
        if (4..=8).contains(&step) {
            pad
        } else {
            let tone = sock(along[row], 0.05);
            if scaly { tone * 0.62 } else { tone * 0.92 }
        }
    });
    footed(grown, leg, mesh, finish);

    let mut plates = PolyMesh::new();
    for (which, &[start, long, turn]) in beast.toes.iter().enumerate() {
        let turn = turn + (spread - 1.0) * start * 9.0;
        let start = start * spread.det_powf(0.4);
        let ahead = [turn.det_cos(), turn.det_sin()];
        let thick = beast.thick;
        let from = 0.093;
        // Where its middle runs: up over the knuckle and down to the floor.
        let place = |on: f32, up: f32, aside: f32| {
            let run = long * on;
            leg.foot(
                from + run * ahead[0] - aside * ahead[1],
                up,
                start + run * ahead[1] + aside * ahead[0],
            )
        };
        let steps = [
            (0.0, 0.80, 1.05),
            (0.22, 1.00, 1.30),
            (0.48, 1.08, 1.42),
            (0.74, 1.04, 1.12),
            (0.92, 0.82, 0.86),
            (1.0, 0.45, 0.72),
        ];
        const ROUND: usize = 9;
        let rings: Vec<Vec<Vec3>> = steps
            .iter()
            .map(|&(on, wide, high)| {
                (0..ROUND)
                    .map(|step| {
                        let round = std::f32::consts::TAU * step as f32 / ROUND as f32;
                        let up = thick * (high + wide * 1.05 * round.det_cos());
                        place(on, up.max(0.002), thick * wide * round.det_sin())
                    })
                    .collect()
            })
            .collect();
        let mesh = loft(&rings, |row, step| {
            if (3..=6).contains(&step) {
                pad
            } else {
                let tone = sock(from + long * steps[row].0, 0.03);
                if scaly { tone * 0.70 } else { tone * 1.04 }
            }
        });
        footed(grown, leg, mesh, finish);

        // The claw, out of the end of it and down to the floor.
        let claw = beast.claw * piece.grown(Slider::Curve, 1.0, 0.30);
        let path: Vec<Vec3> = (0..=5)
            .map(|step| {
                let on = step as f32 / 5.0;
                let up = thick * 0.95 + claw * (0.16 * on - beast.hook * on * on);
                place(0.86 + claw * on / long, up.max(0.003), 0.0)
            })
            .collect();
        let wide = beast.thick * if scaly { 0.62 } else { 0.44 };
        let nail = if name == "cat" {
            Vec3::new(0.86, 0.80, 0.74)
        } else {
            piece.tip
        };
        let mesh = horn(
            &path,
            6,
            |on| wide * leg.unit * leg.size * (1.0 - on.det_powf(1.6)),
            |_, _| 0.0,
            |on, _| nail * (0.72 + 0.5 * on),
        );
        footed(grown, leg, mesh, Finish::dull(0.24));

        if scaly {
            // Plates over the knuckles.
            for (row, on) in [0.0, 0.34, 0.64].into_iter().enumerate() {
                let share = 1.0 - 0.16 * row as f32;
                let own = 0.9 + 0.2 * chance(which * 5 + row);
                let root = place(on, thick * [1.72, 2.36, 2.24][row], 0.0);
                let tip = place(on + 0.40, thick * [2.55, 2.40, 1.60][row], 0.0);
                plates.append(&scale(
                    root,
                    [tip - root, Vec3::Y],
                    [0.040 * share, 0.038 * share, 0.004, 0.003].map(|of| of * leg.unit * leg.size),
                    [piece.colour * 0.8 * own, piece.colour * 1.5 * own],
                ));
            }
        }
    }

    // Where the heel's skin runs into the front of the foot, along both sides.
    let seam = |each: &mut dyn FnMut(Vec3, [Vec3; 2], usize)| {
        for which in 0..20 {
            let side = if which % 2 == 0 { 1.0 } else { -1.0 };
            let row = (which / 2) % 5;
            let up = 0.010 + 0.0125 * row as f32;
            let along = 0.040 + 0.016 * (which / 10) as f32 + 0.005 * (row % 2) as f32;
            let over = (up - 0.020).max(0.0);
            let out = 0.0415 + 0.10 * (along - 0.040) - 7.0 * over * over;
            let root = leg.foot(along, up, side * out + 0.003);
            let away = leg.side * side + Vec3::Y * (up - 0.012) * 22.0 - leg.ahead * 0.12;
            each(
                root,
                [leg.ahead + Vec3::NEG_Y * 0.25, away.normalize()],
                which,
            );
        }
    };

    if scaly {
        seam(&mut |root, [ahead, out], which| {
            let own = 0.86 + 0.28 * chance(which + 90);
            plates.append(&scale(
                root,
                [ahead, out],
                [0.030, 0.021, 0.0025, 0.002].map(|of| of * leg.unit * leg.size),
                [piece.colour * 0.8 * own, piece.colour * 1.35 * own],
            ));
        });
        // Down the instep, each over the root of the next.
        for row in 0..5 {
            for column in 0..3 {
                let aside = (column as f32 - 1.0) * 0.024 + 0.006 * (row % 2) as f32;
                let on = row as f32 / 4.0;
                let along = 0.022 + 0.066 * on;
                let high = |along: f32, aside: f32| instep(along) - 11.0 * aside * aside;
                let own = 0.86 + 0.28 * chance(row * 3 + column + 60);
                let root = leg.foot(along, high(along, aside), aside);
                let tip = leg.foot(along + 0.03, high(along + 0.03, aside), aside);
                let out = Vec3::Y + leg.side * aside * 26.0 + leg.ahead * 0.5;
                plates.append(&scale(
                    root,
                    [tip - root, out],
                    [0.036, 0.029, 0.0035, 0.004].map(|of| of * leg.unit * leg.size),
                    [piece.colour * 0.8 * own, piece.colour * 1.45 * own],
                ));
            }
        }
        footed(grown, leg, plates, Finish::dull(0.40));
        let count = [
            ((leg.top - 0.09) * 52.0 * shaggy).round().clamp(4.0, 12.0) as usize,
            11,
        ];
        scales(body, leg, grown, 0.088, count, |on| {
            let light = 1.35 - 0.25 * on;
            [piece.colour * 0.8, piece.colour * light]
        });
        // A spur behind the heel, which is the wearer's own at any size.
        let path = [
            [0.0, 0.044],
            [-0.028, 0.040],
            [-0.048, 0.024],
            [-0.056, 0.006],
        ]
        .map(|[behind, up]: [f32; 2]| {
            leg.floor + leg.ahead * (behind * leg.size - 0.034) * leg.unit + Vec3::Y * up * leg.high
        });
        let spur = horn(
            &path,
            6,
            |on| 0.0115 * leg.unit * leg.size * (1.0 - on * on),
            |_, _| 0.0,
            |on, _| piece.tip * (0.72 + 0.5 * on),
        );
        footed(grown, leg, spur, Finish::dull(0.24));
        return;
    }

    let mut fur = Coat::default();
    let count = [
        ((leg.top - 0.05) * 42.0 * shaggy).round().clamp(3.0, 14.0) as usize,
        15,
    ];
    let long = if name == "cat" { 0.030 } else { 0.046 };
    rows(body, leg, 0.060, count, |seat, on, which| {
        let own = 0.91 + 0.18 * chance(which + 17);
        let high = leg.top - (leg.top - 0.06) * on;
        let tone = sock(leg.along(seat.at), high) * own;
        let root = body.tone.lerp(tone * 0.92, ramp(-0.10, 0.25, on));
        let long = long * shaggy.det_powf(0.6) * (0.8 + 0.4 * chance(which + 5));
        // Over the instep it runs down the foot.
        let ahead = Vec3::NEG_Y + leg.ahead * ramp(0.10, 0.06, high) * 0.8;
        fur.lock(
            seat.at + seat.out * beast.coat * 0.7 * body.scale,
            [ahead, seat.out],
            [long * body.scale, 0.0130 * body.scale, 0.08],
            [root, tone * 1.12],
            seat.skin,
        );
    });
    seam(&mut |root, facing, which| {
        let tone = sock(leg.along(root), 0.04) * (0.93 + 0.14 * chance(which + 31));
        fur.lock(
            root,
            facing,
            [long * 1.1 * leg.unit, 0.016 * leg.unit, 0.06],
            [tone * 0.92, tone * 1.10],
            leg.hold(root),
        );
    });
    // Over the roots of the toes, and out at the sides.
    for step in 0..14 {
        let across = step as f32 / 13.0 * 2.0 - 1.0;
        let which = 700 + step;
        let along = 0.084 - 0.030 * across.abs().det_powf(3.0) + 0.012 * chance(which);
        let up = instep(along) * (1.0 - 0.62 * across.abs().det_powf(3.0));
        let root = leg.foot(along, up, across * 0.046 * spread.det_powf(0.4));
        let out = ((Vec3::Y + leg.ahead * 0.72) * (1.05 - across.abs()) + leg.side * across)
            .normalize_or(Vec3::Y);
        let tone = sock(along, 0.05) * (0.90 + 0.24 * chance(which + 9));
        fur.lock(
            root,
            [
                leg.ahead + leg.side * across * 0.5 + Vec3::NEG_Y * 0.75,
                out,
            ],
            [long * 0.85 * leg.unit, 0.020 * leg.unit, 0.12],
            [tone * 0.92, tone * 1.16],
            leg.hold(root),
        );
    }
    fur.done(grown);
}
