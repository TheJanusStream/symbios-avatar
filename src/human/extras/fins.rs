//! Fins of the sea folk on forearms and calves, and the small wings at a
//! messenger's ankles.

use glam::Vec3;

use super::make::{horn, mirrored, ramp, settle, sheet, turned};
use super::seat::{Body, Seat, Sleeve};
use super::wings::feathered::Feather;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::{Moving, Role};

const FINS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length of the rays"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Bow"),
    (Slider::Spread, "Fanned out"),
    (Slider::Lean, "Swept"),
    (Slider::Detail, "Number of rays"),
];

const WINGS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Feather width"),
    (Slider::Curve, "Curl"),
    (Slider::Spread, "Fanned out"),
    (Slider::Lean, "Swept"),
    (Slider::Detail, "Number of feathers"),
];

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "fins",
        label: "Fins and ankle wings",
        group: "Body",
        styles: &[
            Style {
                name: "sea",
                label: "Arms and calves",
                colour: [0.10, 0.42, 0.46],
                tip: [0.62, 0.90, 0.78],
                glow: 0.0,
                sliders: FINS,
            },
            Style {
                name: "arms",
                label: "Forearms",
                colour: [0.12, 0.30, 0.55],
                tip: [0.95, 0.56, 0.42],
                glow: 0.0,
                sliders: FINS,
            },
            Style {
                name: "calves",
                label: "Calves",
                colour: [0.12, 0.30, 0.55],
                tip: [0.95, 0.56, 0.42],
                glow: 0.0,
                sliders: FINS,
            },
            Style {
                name: "hermes",
                label: "Ankle wings",
                colour: [0.95, 0.93, 0.90],
                tip: [0.88, 0.84, 0.76],
                glow: 0.0,
                sliders: WINGS,
            },
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let name = piece.style.name;
    if name == "hermes" {
        ankles(piece, body, grown);
        return;
    }
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.32);
    let many = (6.0 + 1.3 * piece.extra.detail).round().clamp(3.0, 11.0) as usize;
    if name != "calves" {
        // The edge of the forearm behind the little finger, elbow to wrist.
        let line = |along: f32| {
            Vec3::new(0.377, 1.233, -0.013).lerp(Vec3::new(0.568, 1.072, 0.012), along)
                + Vec3::new(0.012, 0.012, -0.055)
        };
        let seats: Vec<Seat> = (0..many)
            .map(|at| body.on_body(line(0.16 + 0.66 * at as f32 / (many - 1) as f32)))
            .collect();
        let along = (body.joint(34) - body.joint(29)).normalize_or(Vec3::X);
        fin(piece, grown, &seats, [along, Vec3::ZERO], 0.135 * size);
    }
    if name != "arms" {
        let line = |along: f32| Vec3::new(0.122, 0.405 - 0.255 * along, -0.075);
        let seats: Vec<Seat> = (0..many)
            .map(|at| body.on_body(line(at as f32 / (many - 1) as f32)))
            .collect();
        // Turned a little outward, clear of the other leg.
        fin(
            piece,
            grown,
            &seats,
            [Vec3::NEG_Y, Vec3::X * 0.62],
            0.150 * size,
        );
    }
}

/// A fin on a row of seats that runs `along` a limb toward its end: its rays
/// sweep back against that and fan out, turned `aside` from straight off the
/// skin.
fn fin(piece: &Piece, grown: &mut Grown, seats: &[Seat], [along, aside]: [Vec3; 2], long: f32) {
    const ROWS: usize = 4;
    const SPAN: usize = 3;
    let long = long * piece.grown(Slider::Length, 1.0, 0.35);
    let thick = piece.grown(Slider::Width, 1.0, 0.30);
    let last = seats.len() - 1;
    let fan = piece.moved(Slider::Spread, 0.85, 0.35);
    let lean = piece.moved(Slider::Lean, 0.62, 0.32);
    let bow = piece.moved(Slider::Curve, 0.30, 0.30);
    let out = seats
        .iter()
        .map(|seat| seat.out)
        .sum::<Vec3>()
        .normalize_or(Vec3::NEG_Z)
        + aside;
    let out = (out - along * out.dot(along)).normalize_or(Vec3::NEG_Z);
    let ray = |at: usize, on: f32| {
        let share = at as f32 / last as f32;
        // The longest are the first ones, and they sweep back the most.
        let reach = long
            * (0.42 + 0.58 * ramp(1.15, 0.05, share))
            * (0.72 + 0.28 * ramp(-0.05, 0.22, share));
        let ahead = (out - along * (lean + fan * (0.5 - share))).normalize_or(out);
        let sink = 0.05 * long;
        seats[at].at + ahead * (reach * on - sink) + along * bow * on * on * reach * 0.6
    };
    let columns = last * SPAN + 1;
    let web = sheet([ROWS, columns], |row, column| {
        let from = (column / SPAN).min(last - 1);
        let share = (column - from * SPAN) as f32 / SPAN as f32;
        let hollow = 4.0 * share * (1.0 - share);
        let on = row as f32 / (ROWS - 1) as f32;
        let end = on * (1.0 - 0.20 * hollow);
        (
            ray(from, end).lerp(ray(from + 1, end), share),
            piece.shade(on * 1.1) * (0.82 + 0.18 * hollow),
        )
    });
    let skins: Vec<VertexSkin> = (0..web.vertex_count())
        .map(|at| seats[((at % columns) + 1) / SPAN].skin)
        .collect();
    let other: Vec<VertexSkin> = (0..web.vertex_count())
        .map(|at| seats[((at % columns) + 1) / SPAN].mirrored().skin)
        .collect();
    let shine = Finish::dull(0.16).lit(piece.tip, piece.glow);
    grown.add_veil(mirrored(&web), shine, &Hold::Each(other));
    grown.add_veil(web, shine, &Hold::Each(skins));
    for (at, seat) in seats.iter().enumerate() {
        let path: Vec<Vec3> = (0..=4)
            .map(|step| ray(at, step as f32 / 4.0 * 1.08))
            .collect();
        let base = 0.036 * long * thick;
        let mesh: PolyMesh = horn(
            &path,
            4,
            |on| base * (1.0 - 0.92 * on) * (1.0 + 0.8 * ramp(0.25, 0.0, on)),
            |_, _| 0.0,
            |on, _| piece.shade(on) * (0.62 + 0.30 * on),
        );
        grown.add(
            mirrored(&mesh),
            Finish::dull(0.30),
            &Hold::Skin(seat.mirrored().skin),
        );
        grown.add(mesh, Finish::dull(0.30), &Hold::Skin(seat.skin));
    }
}

/// The left ankle, and the knees, which carry the shins.
const ANKLE: usize = 9;
const KNEES: [usize; 2] = [6, 5];

fn ankles(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.35);
    let long = size * piece.grown(Slider::Length, 0.185, 0.30);
    let broad = piece.grown(Slider::Width, 1.0, 0.25);
    let fan = piece.moved(Slider::Spread, 0.92, 0.35);
    let many = (6.0 + 1.3 * piece.extra.detail).round().clamp(3.0, 11.0) as usize;
    let (ankle, knee) = (body.joint(ANKLE), body.joint(KNEES[0]));
    let up = (knee - ankle).normalize_or(Vec3::Y);
    let skin = body.held(&[KNEES[0], ANKLE]);
    let sleeve = Sleeve::fit(
        &skin,
        ankle + up * 0.030 * body.scale,
        ankle + up * 0.100 * body.scale,
        Vec3::X,
        0.013 * body.scale,
    );
    // A golden anklet to carry them.
    let gold = Finish {
        roughness: 0.24,
        ..Finish::STEEL
    };
    let tone = Vec3::new(0.90, 0.66, 0.28);
    const ROUND: usize = 14;
    let rows = [
        (0.30, -0.003),
        (0.30, 0.0032),
        (0.42, 0.0050),
        (0.58, 0.0050),
        (0.70, 0.0032),
        (0.70, -0.003),
    ];
    let mut strap = PolyMesh::new();
    for (along, lift) in rows {
        for step in 0..ROUND {
            strap.push_vertex(sleeve.at(along, step as f32 / ROUND as f32, lift * body.scale));
        }
    }
    for row in 1..rows.len() {
        for step in 0..ROUND {
            let of = |row: usize, step: usize| (row * ROUND + step % ROUND) as u32;
            strap.push_face([
                of(row - 1, step),
                of(row - 1, step + 1),
                of(row, step + 1),
                of(row, step),
            ]);
        }
    }
    strap.paint(tone);
    // On the outside, a little behind.
    let round = if sleeve.out(0.25).z < 0.0 {
        0.10
    } else {
        -0.10
    };
    let hinge = sleeve.at(0.5, round, 0.004 * body.scale);
    let out = sleeve.out(round);
    // Back past the heel and a little away from the other leg.
    let back = Vec3::new(0.42, 0.0, -1.0).normalize();
    let lift = (Vec3::X - back * back.x).normalize_or(Vec3::X);
    // The wing's own frame: back, up, and away from the leg.
    let place = |at: Vec3| {
        let away = 0.006 * body.scale + at.x.max(0.0) * 0.12 + at.z;
        hinge + back * at.x + Vec3::Y * at.y + lift * away
    };
    let mut wing = PolyMesh::new();
    let lean = 0.25 * piece.extra.lean;
    let curl = 0.25 + 0.30 * piece.extra.curve;
    // The lowest feather may point down no further than the floor allows.
    let room = ((hinge.y - 0.035 * body.scale) / long).clamp(0.05, 0.95);
    let lowest = -room.det_asin() + 0.5 * curl.max(0.0);
    for (layer, share, count) in [
        (0usize, 1.0f32, many),
        (1, 0.62, many),
        (2, 0.36, many.saturating_sub(1).max(2)),
    ] {
        for at in 0..count {
            let on = at as f32 / (count - 1) as f32;
            let feather = Feather {
                root: Vec3::new(0.012 * on, 0.016 - 0.030 * on, 0.0) * size
                    + Vec3::Z * layer as f32 * 0.0045 * size,
                heading: (0.98 - fan * on * 1.15 - lean).max(lowest),
                length: long * share * (1.0 - 0.42 * on),
                wide: 0.036 * size * broad * (1.0 - 0.18 * layer as f32),
                bend: -curl,
                slope: 0.0,
                aslant: -0.16,
                lead: 0.42,
                round: 2.4,
            };
            let shade = |along: f32, across: f32| {
                piece.shade(along * (1.0 - 0.3 * layer as f32))
                    * (0.74 + 0.26 * ramp(0.1, 0.7, along))
                    * (0.97 + 0.05 * across.abs())
            };
            let mut mesh = feather.vane(&[0.0, 0.22, 0.60, 0.88, 1.0], shade);
            for at in &mut mesh.positions {
                *at = place(*at);
            }
            wing.append(&mesh);
        }
    }
    settle(&mut wing.positions, 0.03 * body.scale);
    let boss = turned(
        hinge - out * 0.004 * size,
        out,
        10,
        &[
            (0.0, 0.015 * size, tone),
            (0.012 * size, 0.014 * size, tone),
            (0.018 * size, 0.008 * size, tone * 1.1),
        ],
    );
    for (side, knee) in KNEES.into_iter().enumerate() {
        let flip = |mesh: &PolyMesh| {
            if side == 0 {
                mesh.clone()
            } else {
                mirrored(mesh)
            }
        };
        let at = if side == 0 {
            hinge
        } else {
            hinge * crate::human::template::MIRROR
        };
        grown.add(flip(&strap), gold, &Hold::Joint(knee));
        grown.add(flip(&boss), gold, &Hold::Joint(knee));
        let Some(flutter) = body.attach(knee, at, Role::Helper) else {
            return;
        };
        let axis = if side == 0 { Vec3::Y } else { Vec3::NEG_Y };
        grown
            .moving
            .push(Moving::swinging(flutter, axis, 0.55, 0.16, 0.0));
        grown.add(flip(&wing), Finish::FEATHER, &Hold::Joint(flutter));
    }
}
