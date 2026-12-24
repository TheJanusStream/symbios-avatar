//! Antennae: feathered, jointed, stalked and wired, all of them swaying a
//! little.

use glam::{Quat, Vec2, Vec3};

use super::craft::{
    along, between, blade, bowed, chance, creased, curve, ease, egg, facing, heading, joined, loft,
    turned,
};
use super::make::mirrored;
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::sin_cos;
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const fn sliders(wide: &'static str, rich: &'static str) -> [(Slider, &'static str); 8] {
    [
        (Slider::Size, "Size"),
        (Slider::Length, "Length"),
        (Slider::Width, wide),
        (Slider::Curve, "Curl"),
        (Slider::Spread, "Apart"),
        (Slider::Lean, "Lean forward"),
        (Slider::Place, "Place"),
        (Slider::Detail, rich),
    ]
}

const FEATHERED: &[(Slider, &str)] = &sliders("Breadth of the feather", "More barbs");
const JOINTED: &[(Slider, &str)] = &sliders("Thickness", "More joints");
const STALKED: &[(Slider, &str)] = &sliders("Size of the ball", "Thickness of the stalk");
const WIRED: &[(Slider, &str)] = &sliders("Thickness", "More rings");

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "antennae",
        label: "Antennae",
        group: "Head",
        styles: &[
            style(
                "moth",
                "Moth",
                [[0.42, 0.30, 0.20], [0.90, 0.78, 0.58]],
                0.0,
                FEATHERED,
            ),
            style(
                "bug",
                "Beetle",
                [[0.10, 0.09, 0.10], [0.42, 0.20, 0.10]],
                0.0,
                JOINTED,
            ),
            style(
                "butterfly",
                "Butterfly",
                [[0.10, 0.08, 0.09], [0.93, 0.55, 0.16]],
                0.0,
                STALKED,
            ),
            style(
                "alien",
                "Alien",
                [[0.36, 0.58, 0.32], [0.60, 1.0, 0.55]],
                0.75,
                STALKED,
            ),
            style(
                "robot",
                "Robot",
                [[0.62, 0.65, 0.70], [1.0, 0.24, 0.14]],
                0.80,
                WIRED,
            ),
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let extra = piece.extra;
    let head = body.head;
    let size = head * piece.grown(Slider::Size, 1.0, 0.34);
    let name = piece.style.name;
    let (root, knots, axis): (Vec3, [Vec3; 5], Vec3) = match name {
        "moth" => (
            Vec3::new(0.024, 0.372, 0.092),
            [
                Vec3::ZERO,
                Vec3::new(0.022, 0.044, 0.030),
                Vec3::new(0.058, 0.090, 0.046),
                Vec3::new(0.100, 0.120, 0.038),
                Vec3::new(0.140, 0.126, 0.014),
            ],
            Vec3::new(0.2, 0.0, 1.0),
        ),
        "bug" => (
            Vec3::new(0.026, 0.374, 0.090),
            [
                Vec3::ZERO,
                Vec3::new(0.026, 0.060, 0.026),
                Vec3::new(0.054, 0.112, 0.060),
                Vec3::new(0.084, 0.136, 0.112),
                Vec3::new(0.106, 0.124, 0.160),
            ],
            Vec3::new(1.0, 0.0, 0.2),
        ),
        "butterfly" => (
            Vec3::new(0.018, 0.378, 0.088),
            [
                Vec3::ZERO,
                Vec3::new(0.016, 0.060, 0.016),
                Vec3::new(0.040, 0.118, 0.024),
                Vec3::new(0.074, 0.170, 0.022),
                Vec3::new(0.112, 0.206, 0.010),
            ],
            Vec3::new(0.0, 0.0, 1.0),
        ),
        "robot" => (
            Vec3::new(0.079, 0.330, 0.022),
            [
                Vec3::ZERO,
                Vec3::new(0.006, 0.046, -0.004),
                Vec3::new(0.009, 0.092, -0.010),
                Vec3::new(0.012, 0.138, -0.018),
                Vec3::new(0.014, 0.184, -0.028),
            ],
            Vec3::new(1.0, 0.0, 0.0),
        ),
        _ => (
            Vec3::new(0.030, 0.385, 0.068),
            [
                Vec3::ZERO,
                Vec3::new(0.014, 0.046, 0.002),
                Vec3::new(0.036, 0.090, 0.004),
                Vec3::new(0.056, 0.126, 0.018),
                Vec3::new(0.064, 0.150, 0.046),
            ],
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let robot = name == "robot";
    let place = Vec3::new(
        (root.x + if robot { 0.0 } else { 0.0065 * extra.spread }).max(0.004),
        root.y + 0.006 * extra.place,
        root.z - 0.014 * extra.place,
    );
    let seat = body.on_head(place);
    let long = size * piece.grown(Slider::Length, 1.0, 0.34);
    let knots = knots.map(|knot| knot * long);
    let mut line = bowed(
        &curve(&knots, 24),
        axis,
        if name == "moth" || name == "butterfly" {
            -0.75
        } else {
            0.75
        } * extra.curve,
        0.0,
    );
    if robot {
        line = line
            .iter()
            .map(|&at| at + Vec3::X * 0.12 * extra.spread * at.y.max(0.0))
            .collect();
    }
    let line = bowed(&line, Vec3::X, 0.30 * extra.lean, 0.0);
    let path: Vec<Vec3> = line
        .iter()
        .map(|&at| seat.at - seat.out * 0.002 * head + at)
        .collect();
    let (solid, finish, lit) = match name {
        "moth" => (feather(piece, &path, size), Finish::FEATHER, None),
        "bug" => (jointed(piece, &path, size), Finish::dull(0.22), None),
        "robot" => {
            let (solid, lamp) = wired(piece, &path, size, seat.out);
            let metal = Finish {
                roughness: 0.30,
                ..Finish::STEEL
            };
            (solid, metal, Some(lamp))
        }
        _ => {
            let (solid, ball) = stalk(piece, &path, size, name == "alien");
            (solid, Finish::dull(0.34), Some(ball))
        }
    };
    let glow = Finish::dull(0.24).lit(piece.tip, piece.glow);
    let middle = path[path.len() / 2];
    let up = heading(&path, 0.4);
    let reach = middle.distance(seat.at);
    for side in [1.0f32, -1.0] {
        let flip = Vec3::new(side, 1.0, 1.0);
        let Some(base) = body.attach(HEAD, seat.at * flip, Role::Helper) else {
            return;
        };
        let upper = body
            .attach(base, middle * flip, Role::Spring)
            .unwrap_or(base);
        let phase = if side > 0.0 { 0.0 } else { 0.31 };
        let (rate, swing) = if robot { (0.9, 0.012) } else { (0.24, 0.055) };
        grown.moving.push(Moving::swinging(
            base,
            Vec3::new(1.0, 0.0, 0.5 * side),
            rate,
            swing,
            phase,
        ));
        grown.moving.push(Moving::swinging(
            upper,
            Vec3::new(1.0, 0.0, -0.4 * side),
            rate * 1.37,
            swing * 1.5,
            phase + 0.2,
        ));
        let put = |mesh: &PolyMesh| {
            if side > 0.0 {
                mesh.clone()
            } else {
                mirrored(mesh)
            }
        };
        let hold = |mesh: &PolyMesh| {
            Hold::Each(between(mesh, [base, upper], |at| {
                ease(reach * 0.6, reach * 1.5, (at * flip - seat.at).dot(up))
            }))
        };
        let mesh = put(&solid);
        grown.add(mesh.clone(), finish, &hold(&mesh));
        if let Some(lamp) = &lit {
            let mesh = put(lamp);
            grown.add(mesh.clone(), glow, &hold(&mesh));
        }
    }
}

/// A stem that thins toward its end, wider at its foot.
fn stem(path: &[Vec3], thick: f32, sides: usize, shade: impl Fn(f32, f32) -> Vec3) -> PolyMesh {
    loft(
        path,
        Vec3::X,
        sides,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let foot = 0.9 * super::craft::bell(at * 16.0);
            Vec2::new(cos, sin) * thick * (1.0 - 0.72 * at + foot)
        },
        shade,
    )
}

/// How long a line is.
fn run(path: &[Vec3]) -> f32 {
    path.windows(2).map(|pair| pair[0].distance(pair[1])).sum()
}

fn sampled(path: &[Vec3], steps: usize) -> Vec<Vec3> {
    (0..=steps)
        .map(|step| along(path, step as f32 / steps as f32))
        .collect()
}

/// A moth's: a stem with a comb of barbs to either side, long in the middle.
fn feather(piece: &Piece, path: &[Vec3], size: f32) -> PolyMesh {
    let mut parts = vec![stem(&sampled(path, 12), size * 0.0038, 5, |at, _| {
        piece.shade(0.5 * at)
    })];
    let barbs = (17.0 + 4.0 * piece.extra.detail).round().clamp(6.0, 29.0) as usize;
    let wide = size * piece.grown(Slider::Width, 0.050, 0.34);
    let wide = wide.min(run(path) * 0.50);
    for which in 0..barbs {
        let at = 0.16 + 0.84 * which as f32 / (barbs - 1) as f32;
        let from = along(path, at);
        let ahead = heading(path, at);
        // The comb lies open to the front.
        let side = ahead.cross(Vec3::Z).normalize_or(Vec3::X);
        let front = side.cross(ahead);
        let own = wide * (ease(0.0, 0.30, (at - 0.12) / 0.88) * (1.0 - 0.72 * at * at)).max(0.10);
        for hand in [1.0f32, -1.0] {
            let way = (side * hand + ahead * 0.62 + front * 0.22).normalize_or(ahead);
            let tip = from + way * own + ahead * own * 0.18;
            let line = [from, from + way * own * 0.55, tip];
            let light = 0.84 + 0.26 * chance(which * 2 + usize::from(hand > 0.0));
            parts.push(blade(
                &line,
                ahead,
                |t| size * 0.0034 * (1.0 - 0.80 * t),
                |t| size * 0.0008 * (1.0 - 0.7 * t),
                |t, _| piece.shade(0.25 + 0.75 * t) * light,
            ));
        }
    }
    joined(parts)
}

/// A beetle's: beads on a string, each slimmer than the last.
fn jointed(piece: &Piece, path: &[Vec3], size: f32) -> PolyMesh {
    let beads = (10.0 + 2.0 * piece.extra.detail).round().clamp(4.0, 16.0) as usize;
    let thick = size * piece.grown(Slider::Width, 0.0064, 0.34);
    let thick = thick.min(run(path) * 0.07);
    let steps = beads * 3;
    let line = sampled(path, steps);
    loft(
        &line,
        Vec3::X,
        7,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let step = (at * steps as f32).round() as usize;
            let bead = [0.42, 1.0, 0.92][step % 3];
            // The first is a long one, the last drawn to a point.
            let slim = 1.0 - 0.62 * at;
            let end = if step == steps { 0.05 } else { 1.0 };
            Vec2::new(cos, sin) * thick * bead * slim * end * if step < 3 { 1.35 } else { 1.0 }
        },
        |at, _| {
            let step = (at * steps as f32).round() as usize;
            piece.shade(at) * [0.55, 1.0, 1.25][step % 3]
        },
    )
}

/// A stalk with a ball, or a butterfly's club, on its end.
fn stalk(piece: &Piece, path: &[Vec3], size: f32, ball: bool) -> (PolyMesh, PolyMesh) {
    let thick = size * piece.grown(Slider::Detail, if ball { 0.0054 } else { 0.0033 }, 0.30);
    let line = sampled(path, 14);
    let wood = stem(&line, thick, 7, |at, _| {
        let band = if ball {
            1.0
        } else {
            0.8 + 0.35 * f32::from(((at * 14.0).round() as usize).is_multiple_of(2))
        };
        piece.colour * (0.78 + 0.45 * at) * band
    });
    let end = along(path, 1.0);
    let way = heading(path, 1.0);
    let own = size * piece.grown(Slider::Width, if ball { 0.0148 } else { 0.0074 }, 0.32);
    let own = own.min(run(path) * if ball { 0.26 } else { 0.10 });
    let shape = if ball {
        Vec3::ONE
    } else {
        Vec3::new(0.85, 2.3, 0.85)
    };
    let stand = facing(way, Vec3::Z);
    let middle = end + way * own * shape.y * 0.75;
    let head = egg(middle, stand, shape * own, [7, 12], |at| {
        if ball {
            piece.tip * (0.80 + 0.20 * at.y)
        } else {
            piece.shade(ease(-0.9, 0.2, at.y))
        }
    });
    (wood, head)
}

/// A robot's: a turned foot on the temple, a thin mast with collars on it and
/// a lamp at its end.
fn wired(piece: &Piece, path: &[Vec3], size: f32, out: Vec3) -> (PolyMesh, PolyMesh) {
    let thick = size * piece.grown(Slider::Width, 0.0028, 0.36);
    let thick = thick.min(run(path) * 0.045);
    let line = sampled(path, 10);
    let mut parts = vec![loft(
        &line,
        Vec3::X,
        6,
        |_, turn| {
            let (sin, cos) = sin_cos(turn);
            Vec2::new(cos, sin) * thick
        },
        |_, _| piece.colour * 0.85,
    )];
    let foot = facing(out, Vec3::Y);
    let wide = size * 0.0125 + thick;
    let profile = [
        (1.25, -0.5),
        (1.25, 0.15),
        (1.05, 0.40),
        (0.72, 0.42),
        (0.62, 0.85),
        (0.0, 0.95),
    ];
    let profile = profile.map(|(r, y)| Vec2::new(r, y) * wide);
    parts.push(turned(path[0], foot, &profile, 14, |station, _| {
        piece.colour * [0.6, 0.9, 1.05, 0.5, 0.95, 0.95][station]
    }));
    let collars = (3.0 + piece.extra.detail).round().clamp(0.0, 6.0) as usize;
    for which in 0..collars {
        let at = 0.16 + 0.16 * which as f32;
        let stand = facing(heading(path, at.min(1.0)), Vec3::Z);
        let own = thick * (2.4 - 0.22 * which as f32);
        let profile = [(1.0, -0.5), (1.0, 0.5)].map(|(r, y)| Vec2::new(r * own, y * thick * 1.8));
        parts.push(turned(
            along(path, at.min(1.0)),
            stand,
            &profile,
            9,
            |_, _| piece.colour * 1.1,
        ));
    }
    let end = along(path, 1.0);
    let lamp = egg(
        end,
        Quat::IDENTITY,
        Vec3::splat(thick * 3.0),
        [6, 10],
        |_| piece.tip,
    );
    (creased(&joined(parts), 0.6), lamp)
}
