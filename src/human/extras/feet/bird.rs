//! A bird of prey's foot: feathers down to the ankle, a thin scaled shank and
//! four long toes, one of them behind.

use glam::Vec3;

use super::{Coat, Leg, Stocking, footed, loft, rows, stocking};
use crate::det::DetMath;
use crate::extras::Slider;
use crate::human::extras::make::{chance, horn, ramp, scale};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};
use crate::mesh::PolyMesh;

pub(super) fn grow(piece: &Piece, body: &Body, leg: &Leg, grown: &mut Grown) {
    let rich = piece.grown(Slider::Detail, 1.0, 0.20);
    let horny = Finish::dull(0.40);
    let of = Stocking {
        lift: 0.004,
        low: 0.128,
        front: 1.0,
    };
    stocking(body, leg, grown, &of, Finish::FEATHER, |_| {
        piece.colour * 0.72
    });

    // The shank, thinning out of the ankle and set on the middle of the foot.
    const SIDES: usize = 10;
    let rings = [
        leg.cuff(0.158, SIDES, 0.0),
        leg.cuff(0.134, SIDES, 0.0015 * body.scale),
        leg.oval([-0.006, 0.108, 0.0], [0.032, 0.026, 0.0], SIDES),
        leg.oval([0.000, 0.080, 0.0], [0.022, 0.019, 0.0], SIDES),
        leg.oval([0.006, 0.054, 0.0], [0.020, 0.018, 0.0], SIDES),
        leg.oval([0.012, 0.032, 0.0], [0.026, 0.024, 0.0], SIDES),
        leg.oval([0.014, 0.012, 0.0], [0.026, 0.026, 0.0], SIDES),
    ];
    let mesh = loft(&rings, |row, step| {
        let front = (step as f32 / SIDES as f32 * std::f32::consts::TAU).det_cos();
        piece.tip * (0.62 + 0.16 * front + 0.05 * (row % 2) as f32)
    });
    footed(grown, leg, mesh, horny);

    // Shields down its front, and on along the toes.
    let mut shields = PolyMesh::new();
    let mut shield = |root: Vec3, tip: Vec3, out: Vec3, [long, wide]: [f32; 2], own: f32| {
        shields.append(&scale(
            root,
            [tip - root, out],
            [long, wide, 0.0022, 0.0008].map(|of| of * leg.unit * leg.size),
            [piece.tip * 0.72 * own, piece.tip * 1.10 * own],
        ));
    };
    for row in 0..5 {
        let up = 0.118 - 0.019 * row as f32;
        let at = |up: f32| {
            leg.foot(
                0.026 - 0.004 * ramp(0.11, 0.08, up) + 0.012 * ramp(0.06, 0.03, up),
                up,
                0.0,
            )
        };
        shield(
            at(up),
            at(up - 0.02),
            leg.ahead,
            [0.026, 0.030 - 0.002 * row as f32],
            0.92 + 0.16 * chance(row + 80),
        );
    }

    let spread = piece.grown(Slider::Spread, 1.0, 0.30);
    let claw = 0.036 * piece.grown(Slider::Curve, 1.0, 0.30);
    // Which way each toe points, how long it is, and where it starts.
    for (which, (turn, long, start)) in [
        (-0.44, 0.112, 0.022),
        (0.02, 0.132, 0.026),
        (0.48, 0.108, 0.022),
        (std::f32::consts::PI, 0.050, -0.006),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = if which == 3 { turn } else { turn * spread };
        let ahead = [turn.det_cos(), turn.det_sin()];
        let place = |run: f32, up: f32, aside: f32| {
            leg.foot(
                start + run * ahead[0] - aside * ahead[1],
                up,
                run * ahead[1] + aside * ahead[0],
            )
        };
        // Pads at the joints, waists between them.
        const STEPS: usize = 7;
        const ROUND: usize = 8;
        let radius = |on: f32| {
            let joints = 1.0 + 0.16 * (on * 3.0 * std::f32::consts::TAU).det_cos();
            0.0128 * (1.0 - 0.34 * on) * joints * leg.wide.det_powf(0.6)
        };
        let rise = |on: f32| 0.011 * ramp(0.0, 0.25, on) * ramp(0.95, 0.35, on);
        let rings: Vec<Vec<Vec3>> = (0..STEPS)
            .map(|step| {
                let on = step as f32 / (STEPS - 1) as f32;
                let thick = radius(on) * if step == STEPS - 1 { 0.7 } else { 1.0 };
                (0..ROUND)
                    .map(|side| {
                        let round = std::f32::consts::TAU * side as f32 / ROUND as f32;
                        let up = radius(on) + rise(on) + thick * 1.06 * round.det_cos();
                        place(long * on, up.max(0.0015), thick * round.det_sin())
                    })
                    .collect()
            })
            .collect();
        let mesh = loft(&rings, |row, side| {
            let under = (3..=5).contains(&side);
            piece.tip
                * if under {
                    0.46
                } else {
                    0.70 + 0.10 * (row % 2) as f32
                }
        });
        footed(grown, leg, mesh, horny);
        let many = if which == 3 { 2 } else { 5 };
        for row in 0..many {
            let on = row as f32 / many as f32 * 0.96;
            let top = |on: f32| radius(on) * 1.98 + rise(on);
            shield(
                place(long * on, top(on), 0.0),
                place(long * (on + 0.2), top(on + 0.2), 0.0),
                Vec3::Y,
                [1.35 * long / many as f32, 0.022 * (1.0 - 0.3 * on)],
                0.92 + 0.16 * chance(which * 9 + row),
            );
        }
        let path: Vec<Vec3> = (0..=6)
            .map(|step| {
                let on = step as f32 / 6.0;
                let up = 0.0105 + claw * (0.72 * on - 1.02 * on * on);
                place(long - 0.007 + claw * 0.85 * on, up.max(0.0025), 0.0)
            })
            .collect();
        let mesh = horn(
            &path,
            6,
            |on| 0.0080 * leg.unit * leg.size * (1.0 - on.det_powf(1.5)),
            |_, _| 0.0,
            |on, _| Vec3::new(0.09, 0.08, 0.08) * (1.0 + 1.2 * on),
        );
        footed(grown, leg, mesh, Finish::dull(0.20));
    }
    footed(grown, leg, shields, horny);

    // The feathers, longest where they end over the shank.
    let mut coat = Coat::default();
    let count = [
        ((leg.top - 0.13) * 58.0 * rich).round().clamp(3.0, 14.0) as usize,
        12,
    ];
    rows(body, leg, 0.140, count, |seat, on, which| {
        let own = 0.84 + 0.34 * chance(which + 17);
        let root = body
            .tone
            .lerp(piece.colour * 0.75 * own, ramp(-0.10, 0.25, on));
        let long = (0.034 + 0.034 * on) * (0.85 + 0.3 * chance(which + 5));
        coat.lock(
            seat.at + seat.out * 0.003 * body.scale,
            [Vec3::NEG_Y, seat.out],
            [long * body.scale, 0.025 * body.scale, 0.10 + 0.10 * on],
            [root, piece.colour * 1.25 * own],
            seat.skin,
        );
    });
    coat.done(grown);
}
