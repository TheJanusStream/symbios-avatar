//! Hair of fire: tongues of flame that grow where hair would, and flicker.

use glam::Vec3;

use super::make::{chance, horn, ramp};
use super::seat::Body;
use super::skull::{EYES, MIDDLE};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Extra, Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Height"),
    (Slider::Width, "Thickness"),
    (Slider::Lean, "Blown forward"),
    (Slider::Twist, "Flicker"),
    (Slider::Detail, "More tongues"),
];

const fn style(name: &'static str, label: &'static str, [colour, tip]: [[f32; 3]; 2]) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 1.0,
        sliders: SLIDERS,
    }
}

const KIND: &str = "flames";

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: KIND,
        label: "Hair of fire",
        group: "Head",
        styles: &[
            style(
                "spirit",
                "Spirit flame",
                [[0.16, 0.42, 1.0], [0.72, 0.96, 1.0]],
            ),
            style("ember", "Ember", [[0.95, 0.22, 0.04], [1.0, 0.80, 0.28]]),
            style("fae", "Fae fire", [[0.20, 0.78, 0.36], [0.88, 1.0, 0.62]]),
            style(
                "void",
                "Void flame",
                [[0.30, 0.08, 0.52], [0.92, 0.40, 1.0]],
            ),
        ],
    },
    grow,
};

/// Whether a record's head burns, and so has no hair.
pub(super) fn burns(extras: &[Extra]) -> bool {
    extras.iter().take(super::MOST).any(|extra| {
        extra.kind == KIND && (extra.style.is_empty() || MAKER.kind.style(&extra.style).is_some())
    })
}

/// How many parts of the fire flicker each on its own.
const PARTS: usize = 5;

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let head = body.head;
    let size = head * piece.grown(Slider::Size, 1.0, 0.20);
    let long = size * piece.grown(Slider::Length, 0.086, 0.28);
    let thick = size * piece.grown(Slider::Width, 0.0185, 0.20);
    let many = (52.0 * piece.grown(Slider::Detail, 1.0, 0.18))
        .round()
        .clamp(24.0, 72.0) as usize;
    let quick = 1.0 + 0.30 * piece.extra.twist;
    let middle = Vec3::new(0.0, EYES + 0.012, MIDDLE);
    let crown = body.on_ray(middle, Vec3::Y);
    let heart_z = crown.at.z - 0.020 * size;
    let mut joints = Vec::new();
    for part in 0..PARTS {
        let turn = std::f32::consts::TAU * part as f32 / PARTS as f32;
        let at = crown.at - Vec3::Y * 0.045 * head;
        let Some(joint) = body.attach(HEAD, at, Role::Helper) else {
            return;
        };
        let part = part as f32;
        for (axis, rate, swing) in [(turn, 1.10, 0.070), (turn + 1.7, 1.73, 0.045)] {
            grown.moving.push(Moving::swinging(
                joint,
                Vec3::new(axis.det_cos(), 0.0, axis.det_sin()),
                (rate + 0.13 * part) * quick,
                swing,
                0.37 * part,
            ));
        }
        joints.push(joint);
    }
    let hot = piece.tip.lerp(Vec3::ONE, 0.45);
    let heart = Finish::dull(0.4).lit(piece.tip, piece.glow);
    let body_of = Finish::dull(0.4).lit(piece.colour.lerp(piece.tip, 0.25), piece.glow);
    let halo = Finish::dull(0.4).lit(piece.colour, piece.glow * 0.8);
    let mut cores = vec![PolyMesh::new(); PARTS];
    let mut tongues = vec![PolyMesh::new(); PARTS];
    let mut veils = vec![PolyMesh::new(); PARTS];
    for which in 0..many {
        // Even over the skull from the crown out, down to a hairline that is
        // high in front and low behind.
        let round = which as f32 * 2.399_963;
        let (aside, front) = (round.det_sin(), round.det_cos());
        let low = 0.38 + 0.44 * front - 0.16 * (1.0 - front.abs());
        let on = ((which as f32 + 0.5) / many as f32).sqrt();
        let up = 1.50 - (1.50 - low) * on;
        let way = Vec3::new(aside * up.det_cos(), up.det_sin(), front * up.det_cos());
        let seat = body.on_ray(middle, way);
        let own = chance(which * 3 + 1);
        // Tall over the crown and behind it, short along the hairline.
        let share = (1.30 - 0.70 * ramp(0.20, 1.0, on)) * (0.74 + 0.48 * own);
        let rise = Vec3::new(0.0, 1.0, -0.55 + 0.30 * piece.extra.lean);
        let ahead = (seat.out * 0.70 + rise).normalize();
        let sway = Vec3::new(chance(which + 40) - 0.5, 0.0, chance(which + 80) - 0.5);
        let whole = long * share;
        let path: Vec<Vec3> = (0..=4)
            .map(|step| {
                let on = step as f32 / 4.0;
                let curl = (on * 5.2 + own * 6.0).det_sin() * 0.10 * on;
                let free = seat.at - seat.out * 0.010 * head
                    + (seat.out * (1.0 - on) * 0.55 + ahead * on) * whole * on.max(0.12)
                    + rise.normalize() * whole * 0.45 * on * on
                    + sway * whole * (0.35 * on * on + curl);
                // Over the crown all of them lean together into one flame.
                let over = (free.y - crown.at.y) / (0.13 * size);
                let near = 1.0 - 0.60 * ramp(-0.10, 1.0, over);
                Vec3::new(free.x * near, free.y, heart_z + (free.z - heart_z) * near)
            })
            .collect();
        let swell = |on: f32| (0.75 + 0.60 * ramp(0.0, 0.28, on)) * (1.0 - on).det_powf(0.80);
        let part = which % PARTS;
        let wide = thick * (0.75 + 0.45 * share);
        tongues[part].append(&horn(
            &path,
            4,
            |on| wide * swell(on),
            |_, _| 0.0,
            |on, _| piece.tip.lerp(piece.colour, ramp(0.0, 0.85, on)),
        ));
        if which % 2 == 0 {
            let lifted: Vec<Vec3> = path
                .iter()
                .enumerate()
                .map(|(step, at)| *at + rise * whole * 0.05 * step as f32)
                .collect();
            veils[part].append(&horn(
                &lifted,
                4,
                |on| wide * 1.55 * swell(on),
                |_, _| 0.0,
                |on, _| piece.colour.lerp(piece.tip, 0.4 * (1.0 - on)),
            ));
        }
        if which % 3 == 0 {
            // A spark on its way up.
            let at = path[4] + rise * whole * (0.15 + 0.5 * own);
            cores[part].append(&horn(
                &[at, at + ahead * 0.007 * size, at + ahead * 0.020 * size],
                4,
                |on| 0.0042 * size * (1.0 - on) * (0.6 + 1.6 * on),
                |_, _| 0.0,
                |_, _| hot,
            ));
        }
    }
    for (part, joint) in joints.into_iter().enumerate() {
        let hold = Hold::Joint(joint);
        for (meshes, finish) in [(&mut cores, heart), (&mut tongues, body_of)] {
            let mesh = std::mem::take(&mut meshes[part]);
            if !mesh.is_empty() {
                grown.add(mesh, finish, &hold);
            }
        }
        let veil = std::mem::take(&mut veils[part]);
        if !veil.is_empty() {
            grown.add_veil(veil, halo, &hold);
        }
    }
}
