//! Machines worn on the back and the chest, and the small ones that fly round
//! their owner.

use glam::{Vec2, Vec3};

use super::make::{band, cut, dome, horn, mirrored, plate, ramp, ring, sheet, turned};
use super::seat::{Body, Seat};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::VertexSkin;
use crate::rig::{Moving, Role};

const PACK: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Height"),
    (Slider::Width, "Bulk"),
    (Slider::Spread, "Apart"),
    (Slider::Lean, "Tilt"),
    (Slider::Place, "Place on the back"),
    (Slider::Detail, "Flame"),
];

const CHEST: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Width, "How far it stands out"),
    (Slider::Place, "Higher"),
    (Slider::Detail, "Lit lines on the skin"),
];

const FLYING: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Spread, "Distance"),
    (Slider::Place, "Height"),
    (Slider::Twist, "Speed"),
    (Slider::Detail, "How many"),
];

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "machines",
        label: "Machines",
        group: "Back",
        styles: &[
            Style {
                name: "jetpack",
                label: "Jet pack",
                colour: [0.78, 0.79, 0.80],
                tip: [0.95, 0.42, 0.10],
                glow: 0.9,
                sliders: PACK,
            },
            Style {
                name: "thrusters",
                label: "Thruster fins",
                colour: [0.20, 0.22, 0.26],
                tip: [0.25, 0.80, 1.0],
                glow: 0.9,
                sliders: PACK,
            },
            Style {
                name: "core",
                label: "Power core",
                colour: [0.50, 0.52, 0.56],
                tip: [0.55, 0.92, 1.0],
                glow: 1.0,
                sliders: CHEST,
            },
            Style {
                name: "drones",
                label: "Drones",
                colour: [0.84, 0.85, 0.87],
                tip: [0.25, 0.80, 1.0],
                glow: 0.9,
                sliders: FLYING,
            },
            Style {
                name: "orbs",
                label: "Orbs",
                colour: [0.62, 0.36, 1.0],
                tip: [0.96, 0.88, 1.0],
                glow: 0.9,
                sliders: FLYING,
            },
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    match piece.style.name {
        "jetpack" => jetpack(piece, body, grown),
        "thrusters" => thrusters(piece, body, grown),
        "core" => core(piece, body, grown),
        _ => flying(piece, body, grown),
    }
}

/// The joint a pack hangs on, and what circles the shoulders circles.
const UPPER_CHEST: usize = 7;

/// A flame: a bright heart in a veil of its colour, `long` out of a nozzle.
fn flame(
    piece: &Piece,
    grown: &mut Grown,
    at: Vec3,
    ahead: Vec3,
    [wide, long]: [f32; 2],
    hold: &Hold,
    both: bool,
) {
    let hot = piece.tip.lerp(Vec3::ONE, 0.75);
    let heart = Finish::dull(0.3).lit(hot, piece.glow);
    let veil = Finish::dull(0.3).lit(piece.tip, piece.glow * 0.8);
    let shape = |swell: f32, reach: f32, low: Vec3, high: Vec3| {
        let rows: Vec<(f32, f32, Vec3)> = [0.0, 0.12, 0.30, 0.60, 1.0]
            .iter()
            .map(|&on: &f32| {
                let round = wide
                    * swell
                    * (0.85 + 0.35 * ramp(0.0, 0.2, on))
                    * (1.0 - on).max(0.0).det_powf(0.75);
                (long * reach * on, round, low.lerp(high, on))
            })
            .collect();
        turned(at, ahead, 8, &rows)
    };
    for (mesh, finish, clear) in [
        (shape(0.55, 0.62, Vec3::ONE, hot), heart, false),
        (
            shape(1.0, 1.0, piece.tip.lerp(Vec3::ONE, 0.3), piece.tip),
            veil,
            true,
        ),
    ] {
        for image in [false, true] {
            if image && !both {
                continue;
            }
            let mesh = if image { mirrored(&mesh) } else { mesh.clone() };
            if clear {
                grown.add_veil(mesh, finish, hold)
            } else {
                grown.add(mesh, finish, hold)
            }
        }
    }
}

/// Places in a plane that lies on the back: `x` to the left, `y` up it, `z`
/// off it.
struct Rack {
    at: Vec3,
    up: Vec3,
    out: Vec3,
}

impl Rack {
    fn new(body: &Body, high: f32, tilt: f32) -> Self {
        let (top, low) = (body.on_spine(high + 0.09), body.on_spine(high - 0.09));
        let up = (top.at - low.at).normalize_or(Vec3::Y);
        // The furthest any part of the back there stands out.
        let sides = [0.06, 0.10].into_iter().flat_map(|x| {
            [-0.07, 0.0, 0.07].map(|y| body.on_body(Vec3::new(x, high + y, -0.10)).at)
        });
        let back = Vec3::NEG_Z;
        let out = (back - up * back.dot(up)).normalize_or(back);
        let middle = (top.at + low.at) * 0.5;
        let clear = sides.map(|at| (at - middle).dot(out)).fold(0.0, f32::max);
        let turn = crate::det::Rot::x(tilt);
        Self {
            at: middle + out * clear,
            up: turn * up,
            out: turn * out,
        }
    }

    fn place(&self, of: Vec3) -> Vec3 {
        self.at + Vec3::X * of.x + self.up * of.y + self.out * of.z
    }
}

/// Straps over both shoulders and back under the arms, laid on the skin.
fn straps(body: &Body, grown: &mut Grown, size: f32, tone: Vec3) {
    let line = [
        [0.075, 1.400, -0.095],
        [0.090, 1.455, -0.075],
        [0.100, 1.492, -0.030],
        [0.103, 1.482, 0.022],
        [0.105, 1.430, 0.070],
        [0.112, 1.370, 0.100],
        [0.128, 1.310, 0.105],
        [0.152, 1.262, 0.075],
        [0.166, 1.232, 0.020],
        [0.156, 1.215, -0.040],
        [0.118, 1.205, -0.075],
        [0.070, 1.205, -0.080],
    ];
    let line = super::make::through(&line.map(Vec3::from), 2);
    let last = line.len() - 1;
    // Every point across it finds the skin for itself, so it neither sinks in
    // over a muscle nor stands off in a hollow.
    let middles: Vec<Seat> = line.iter().map(|&at| body.on_body(at)).collect();
    let mut seats: Vec<Seat> = Vec::with_capacity(5 * line.len());
    for row in 0..=last {
        let ahead = (line[(row + 1).min(last)] - line[row.saturating_sub(1)]).normalize_or(Vec3::Y);
        let side = ahead.cross(middles[row].out).normalize_or(Vec3::X);
        seats.extend(
            [-1.0f32, -0.94, 0.0, 0.94, 1.0]
                .map(|across| body.on_body(line[row] + side * across * 0.017)),
        );
    }
    let wide = 0.034 * size;
    if body.worn && body.clothes.is_some() {
        taut(&mut seats, 0.0045 * size);
    }
    let mesh = sheet([line.len(), 5], |row, column| {
        let seat = &seats[row * 5 + column];
        let edge = column % 4 == 0;
        (
            seat.at + seat.out * if edge { -0.002 } else { 0.0065 } * size,
            tone * if edge { 0.7 } else { 1.0 },
        )
    });
    let count = mesh.vertex_count();
    let skins: Vec<VertexSkin> = (0..count).map(|at| seats[at].skin).collect();
    let others: Vec<VertexSkin> = (0..count).map(|at| seats[at].mirrored().skin).collect();
    grown.add(mirrored(&mesh), Finish::dull(0.72), &Hold::Each(others));
    grown.add(mesh, Finish::dull(0.72), &Hold::Each(skins));
    // A buckle on each.
    let seat = &Seat {
        at: seats[11 * 5 + 2].at,
        ..middles[11]
    };
    let ahead = (middles[12].at - middles[10].at).normalize_or(Vec3::NEG_Y);
    let side = ahead.cross(seat.out).normalize_or(Vec3::X);
    let square = [[-1.0, -0.62], [1.0, -0.62], [1.0, 0.62], [-1.0, 0.62]]
        .map(|[x, y]: [f32; 2]| Vec2::new(x, y) * wide * 0.66);
    let buckle = plate(
        &square,
        0.006 * size,
        0.002 * size,
        |of| seat.at + side * of.x - ahead * of.y + side.cross(-ahead) * (of.z + 0.0070 * size),
        |_, _| Vec3::splat(0.62),
    );
    grown.add(
        mirrored(&buckle),
        Finish::STEEL,
        &Hold::Skin(seat.mirrored().skin),
    );
    grown.add(buckle, Finish::STEEL, &Hold::Skin(seat.skin));
}

/// Draws straps tight over cloth, `thick` clear of it: cloth spans the hollows
/// of the skin a strap was laid on, and so does the strap.
fn taut(seats: &mut [Seat], thick: f32) {
    let last = seats.len() / 5 - 1;
    for seat in seats.iter_mut() {
        seat.at += seat.out * thick;
    }
    for _ in 0..12 {
        for row in 1..last {
            for column in 0..5 {
                let at = row * 5 + column;
                let between = (seats[at - 5].at + seats[at + 5].at) * 0.5;
                let low = (between - seats[at].at).dot(seats[at].out);
                let out = seats[at].out;
                seats[at].at += out * low.max(0.0);
            }
        }
        // It lies flat across.
        for row in seats.chunks_mut(5) {
            let out = row[2].out;
            let high = row.iter().map(|seat| seat.at.dot(out));
            let high = high.fold(f32::MIN, f32::max) - 0.4 * thick;
            for seat in row {
                seat.at += out * (high - seat.at.dot(out)).max(0.0);
            }
        }
    }
}

fn jetpack(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.28);
    let tall = piece.grown(Slider::Length, 1.0, 0.25);
    let bulk = piece.grown(Slider::Width, 1.0, 0.28);
    let apart = piece.grown(Slider::Spread, 0.066, 0.25).max(0.050 * bulk) * size;
    let rack = Rack::new(
        body,
        1.285 + 0.03 * piece.extra.place,
        0.10 * piece.extra.lean,
    );
    let hold = Hold::Joint(UPPER_CHEST);
    let shell = Finish::dull(0.24);
    let steel = Finish {
        roughness: 0.34,
        ..Finish::STEEL
    };
    let dark = Vec3::new(0.13, 0.135, 0.15);
    straps(body, grown, body.scale, Vec3::new(0.16, 0.145, 0.13));

    // The frame against the back.
    let rim = [
        [-0.6, -1.0],
        [0.6, -1.0],
        [1.0, -0.55],
        [1.0, 0.65],
        [0.6, 1.0],
        [-0.6, 1.0],
        [-1.0, 0.65],
        [-1.0, -0.55],
    ];
    let of =
        |wide: f32, high: f32| rim.map(|[x, y]: [f32; 2]| Vec2::new(-x * wide, y * high) * size);
    // Its front faces backward, where `x` runs the other way.
    let lay = |up: f32, off: f32| {
        let rack = &rack;
        move |at: Vec3| rack.place(Vec3::new(at.x, at.y + up * size, at.z + off * size))
    };
    let turn = |mut outline: [Vec2; 8]| {
        outline.reverse();
        outline
    };
    let mount = plate(
        &turn(of(0.078, 0.135 * tall)),
        0.034 * size,
        0.008 * size,
        lay(0.0, 0.010),
        |_, front| dark * if front { 1.2 } else { 1.0 },
    );
    grown.add(mount, Finish::dull(0.5), &hold);

    let off = 0.030 + 0.050 * bulk;
    let radius = 0.050 * bulk * size;
    let (low, high) = (-0.150 * tall * size, 0.150 * tall * size);
    // The tanks: a dome, a coloured band, a waist and a bell below.
    let profile = [
        (low - 0.030 * size, radius * 0.70, dark * 1.6),
        (low - 0.004 * size, radius * 0.52, dark * 1.6),
        (low, radius * 0.60, dark),
        (low + 0.004 * size, radius * 0.92, piece.colour * 0.9),
        (low + 0.030 * size, radius, piece.colour),
        (high * 0.30, radius, piece.colour),
        (high * 0.31, radius * 1.05, piece.tip),
        (high * 0.52, radius * 1.05, piece.tip),
        (high * 0.53, radius, piece.colour),
        (high, radius * 0.96, piece.colour),
        (high + 0.024 * size, radius * 0.74, piece.colour * 1.05),
        (high + 0.038 * size, radius * 0.36, piece.colour * 1.05),
        (high + 0.050 * size, radius * 0.12, piece.tip),
    ];
    let tank = turned(
        rack.place(Vec3::new(apart, 0.0, off * size)),
        rack.up,
        12,
        &profile,
    );
    grown.add(mirrored(&tank), shell, &hold);
    grown.add(tank, shell, &hold);
    let nozzle = rack.place(Vec3::new(apart, low - 0.028 * size, off * size));
    let burn = (piece.grown(Slider::Detail, 0.150, 0.45) * size).min(0.8 * nozzle.y);
    if piece.glow > 0.0 {
        flame(
            piece,
            grown,
            nozzle,
            -rack.up,
            [radius * 0.52, burn],
            &hold,
            true,
        );
    }
    // The housing between them, with vents and a light.
    let hump = plate(
        &turn(of(0.034, 0.098 * tall)),
        0.060 * size * bulk,
        0.012 * size,
        lay(0.018, 0.024 + 0.040 * bulk),
        |_, front| piece.colour * if front { 0.72 } else { 0.55 },
    );
    grown.add(hump, shell, &hold);
    let face = 0.024 + 0.040 * bulk + 0.030 * bulk + 0.0012;
    let bar = |up: f32, wide: f32, high: f32, off: f32, tone: Vec3| {
        sheet([2, 2], |row, column| {
            let at = Vec3::new(
                (0.5 - column as f32) * wide,
                up + (row as f32 - 0.5) * high,
                off,
            ) * size;
            (rack.place(at), tone)
        })
    };
    for vent in 0..4 {
        grown.add(
            bar(
                -0.030 - 0.013 * vent as f32,
                0.034,
                0.0055,
                face,
                dark * 0.5,
            ),
            Finish::dull(0.7),
            &hold,
        );
    }
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    grown.add(bar(0.055, 0.010, 0.042, face, piece.tip), lamp, &hold);
    // Small steering fins on the outsides, and pipes from tank to housing.
    let fin = [
        [0.0, -0.075],
        [0.062, -0.115],
        [0.070, -0.080],
        [0.030, 0.020],
        [0.0, 0.050],
    ]
    .map(|[x, y]: [f32; 2]| Vec2::new(x * bulk, y * tall) * size);
    let blade = plate(
        &fin,
        0.007 * size,
        0.002 * size,
        |at| {
            rack.place(
                Vec3::new(apart + radius * 0.92, 0.0, off * size)
                    + Vec3::new(at.x * 0.90, at.y, at.z + at.x * 0.35),
            )
        },
        |at, _| {
            if at.x > 0.045 * size {
                piece.tip
            } else {
                piece.colour * 0.9
            }
        },
    );
    grown.add(mirrored(&blade), shell, &hold);
    grown.add(blade, shell, &hold);
    for up in [0.085, -0.095] {
        let up = up * tall;
        let path = super::make::through(
            &[
                Vec3::new(apart, up * size, off * size + radius * 0.8),
                Vec3::new(
                    apart * 0.55,
                    (up + 0.012) * size,
                    off * size + radius * 1.10,
                ),
                Vec3::new(0.012 * size, up * 0.75 * size, 0.052 * size * bulk),
            ]
            .map(|at| rack.place(at)),
            3,
        );
        let pipe = horn(
            &path,
            4,
            |_| 0.0058 * size,
            |_, _| 0.0,
            |_, _| Vec3::splat(0.55),
        );
        grown.add(mirrored(&pipe), steel, &hold);
        grown.add(pipe, steel, &hold);
    }
}

fn thrusters(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.28);
    let long = piece.grown(Slider::Length, 1.0, 0.28) * size;
    let bulk = piece.grown(Slider::Width, 1.0, 0.28) * size;
    let splay = piece.moved(Slider::Spread, 0.55, 0.22);
    let tilt = piece.moved(Slider::Lean, 0.42, -0.18);
    let seat = body.on_body(Vec3::new(0.070, 1.350 + 0.03 * piece.extra.place, -0.10));
    let hold = Hold::Joint(UPPER_CHEST);
    let shell = Finish {
        roughness: 0.34,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let out = seat.out;
    // The mount on the blade of the back.
    let mount = turned(
        seat.at - out * 0.022 * size,
        out,
        8,
        &[
            (0.0, 0.040 * size, piece.colour * 0.7),
            (0.032 * size, 0.040 * size, piece.colour),
            (0.042 * size, 0.030 * size, piece.colour * 1.5),
            (0.066 * size, 0.022 * size, piece.colour * 0.6),
        ],
    );
    let mount = cut(&mount);
    grown.add(mirrored(&mount), shell, &hold);
    grown.add(mount, shell, &hold);
    // Three long pods in a fan: up and out, out, down and out.
    let hinge = seat.at + out * 0.046 * size;
    for (which, (raise, share)) in [(0.95f32, 1.0f32), (0.10, 0.80), (-0.85, 0.62)]
        .into_iter()
        .enumerate()
    {
        let turn = raise * splay / 0.55 * 0.9;
        let ahead = (Vec3::X * turn.det_cos() + Vec3::Y * turn.det_sin() + Vec3::NEG_Z * tilt)
            .normalize_or(Vec3::X);
        let side = Vec3::NEG_Z - ahead * Vec3::NEG_Z.dot(ahead);
        let back = side.normalize_or(Vec3::NEG_Z);
        let flat = back.cross(ahead);
        let reach = 0.40 * long * share;
        let wide = 0.036 * bulk * (0.75 + 0.25 * share);
        // Slim, kinked, one edge sharp; lit from the hinge to the nozzle.
        let outline = [
            [-0.40, 0.00],
            [0.40, 0.00],
            [0.95, 0.16],
            [1.0, 0.52],
            [0.55, 0.86],
            [0.10, 1.0],
            [-0.50, 1.0],
            [-0.80, 0.70],
            [-0.70, 0.20],
        ]
        .map(|[x, y]: [f32; 2]| Vec2::new(x * wide, y * reach));
        let place = |of: Vec3| {
            hinge
                + ahead * (of.y + 0.012 * size)
                + flat * of.x
                + back * (of.z - 0.004 * size * which as f32)
        };
        let shade = |at: Vec2, front: bool| {
            piece.colour * (0.85 + 0.35 * at.y / reach) * if front { 1.0 } else { 1.5 }
        };
        let fin = plate(&outline, 0.020 * bulk, 0.007 * bulk, place, shade);
        grown.add(mirrored(&fin), shell, &hold);
        grown.add(fin, shell, &hold);
        for face in [-1.0f32, 1.0] {
            let slit = sheet([4, 2], |row, column| {
                let y = [0.14, 0.40, 0.62, 0.90][row] * reach;
                let x = [0.10, 0.22, 0.10, -0.12][row] * wide
                    + (column as f32 - 0.5) * face * 0.0062 * size;
                (
                    place(Vec3::new(x, y, face * (0.010 * bulk + 0.0014 * size))),
                    piece.tip,
                )
            });
            grown.add(mirrored(&slit), lamp, &hold);
            grown.add(slit, lamp, &hold);
        }
        if piece.glow > 0.0 {
            let burn = piece.grown(Slider::Detail, 0.085, 0.50) * size * share;
            let nozzle = place(Vec3::new(-0.20 * wide, reach * 0.995, 0.0));
            flame(
                piece,
                grown,
                nozzle,
                ahead,
                [0.0095 * bulk, burn],
                &hold,
                true,
            );
        }
    }
}

fn core(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.30);
    let stand = piece.grown(Slider::Width, 1.0, 0.40);
    let up = 1.345 + 0.022 * piece.extra.place;
    let seat = body.on_body(Vec3::new(0.0, up, 0.13));
    let out = Vec3::new(0.0, seat.out.y, seat.out.z).normalize_or(Vec3::Z);
    let hold = Hold::Skin(seat.skin);
    let steel = Finish {
        roughness: 0.26,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let wide = 0.037 * size;
    let lift = 0.0085 * size * stand;
    let dark = piece.colour * 0.30;
    let case = turned(
        seat.at - out * 0.016 * size,
        out,
        20,
        &[
            (0.0, wide * 1.10, dark),
            (0.016 * size + lift * 0.35, wide * 1.08, piece.colour),
            (0.016 * size + lift, wide, piece.colour * 1.2),
            (0.016 * size + lift, wide * 0.84, piece.colour),
            (0.016 * size + lift * 0.30, wide * 0.78, dark),
        ],
    );
    grown.add(case, steel, &hold);
    let floor = seat.at + out * lift * 0.36;
    let mut halo = ring(
        floor,
        out,
        [20, 5],
        |_| wide * 0.60,
        |_| Vec2::new(wide * 0.090, wide * 0.075),
    );
    halo.paint(piece.tip);
    grown.add(halo, lamp, &hold);
    let heart = turned(
        floor - out * 0.001 * size,
        out,
        14,
        &[
            (0.0, wide * 0.32, piece.tip.lerp(Vec3::ONE, 0.5)),
            (wide * 0.08, wide * 0.27, Vec3::ONE),
            (wide * 0.14, wide * 0.12, Vec3::ONE),
        ],
    );
    grown.add(heart, lamp, &hold);
    // Coils bridge the ring.
    let (u, v) = (Vec3::X, out.cross(Vec3::X).normalize_or(Vec3::Y));
    for coil in 0..9 {
        let turn = std::f32::consts::TAU * coil as f32 / 9.0;
        let ahead = u * turn.det_cos() + v * turn.det_sin();
        let side = out.cross(ahead);
        let block = [[-0.055, 0.44], [0.055, 0.44], [0.075, 0.76], [-0.075, 0.76]]
            .map(|[x, y]: [f32; 2]| Vec2::new(x, y) * wide);
        let mesh = plate(
            &block,
            wide * 0.20,
            wide * 0.02,
            |at| floor + side * -at.x + ahead * at.y + out * (at.z + wide * 0.055),
            |_, _| piece.colour * 0.55,
        );
        grown.add(mesh, steel, &hold);
    }
    // Lines of light that run out over the skin.
    let many = (3.0 + piece.extra.detail).round().clamp(0.0, 6.0) as usize;
    for line in 0..many {
        let rise = 0.95 - 0.62 * line as f32;
        let way = Vec2::new(rise.det_cos(), rise.det_sin());
        let far = 0.085 + 0.012 * (line % 2) as f32;
        let bend = Vec2::new(0.050, if rise > 0.2 { 0.040 } else { -0.045 });
        let knots = [
            way * 0.040,
            way * (0.040 + far * 0.45),
            way * (0.040 + far * 0.45) + Vec2::new(bend.x * 0.5, 0.0),
            way * (0.040 + far * 0.45) + bend,
        ];
        let mut places = Vec::new();
        for pair in knots.windows(2) {
            for step in 0..3 {
                let at = pair[0].lerp(pair[1], step as f32 / 3.0);
                places.push(body.on_body(Vec3::new(at.x, up + at.y, 0.12)));
            }
        }
        places.push(body.on_body(Vec3::new(knots[3].x, up + knots[3].y, 0.12)));
        let path: Vec<(Vec3, Vec3)> = places
            .iter()
            .map(|seat| (seat.at + seat.out * 0.0022 * body.scale, seat.out))
            .collect();
        let mesh = band(&path, |_| 0.0042 * size, |_| piece.tip);
        let skins: Vec<VertexSkin> = (0..mesh.vertex_count())
            .map(|at| places[at / 2].skin)
            .collect();
        let others: Vec<VertexSkin> = (0..mesh.vertex_count())
            .map(|at| places[at / 2].mirrored().skin)
            .collect();
        grown.add(mirrored(&mesh), lamp, &Hold::Each(others));
        grown.add(mesh, lamp, &Hold::Each(skins));
        let end = &places[places.len() - 1];
        let dot = turned(
            end.at,
            end.out,
            8,
            &[
                (0.0, 0.0052 * size, piece.tip),
                (0.0032 * size, 0.0040 * size, piece.tip),
            ],
        );
        grown.add(mirrored(&dot), lamp, &Hold::Skin(end.mirrored().skin));
        grown.add(dot, lamp, &Hold::Skin(end.skin));
    }
}

/// Drones or orbs that circle the shoulders.
fn flying(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let orbs = piece.style.name == "orbs";
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.35);
    let many = (3.0 + 0.8 * piece.extra.detail).round().clamp(1.0, 6.0) as usize;
    // Outside the shoulders and the head, above the arms.
    let away = body.scale * piece.grown(Slider::Spread, 0.44, 0.22).max(0.36);
    let up = body.joint(UPPER_CHEST).y + body.scale * (0.31 + 0.07 * piece.extra.place);
    let middle = Vec3::new(0.0, up, 0.0);
    let rate = 0.055 * (1.0 + 0.6 * piece.extra.twist);
    let Some(turning) = body.attach(UPPER_CHEST, middle, Role::Helper) else {
        return;
    };
    grown.moving.push(Moving::turning(turning, Vec3::Y, rate));
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    for which in 0..many {
        let turn = std::f32::consts::TAU * (which as f32 / many as f32 + 0.07);
        let bob = 0.045 * body.scale * (which as f32 * 2.1).det_sin();
        let at = middle + Vec3::new(turn.det_cos() * away, bob, turn.det_sin() * away);
        let outward = Vec3::new(turn.det_cos(), 0.0, turn.det_sin());
        // Rate positive turns `x` toward `-z`.
        let ahead =
            Vec3::new(turn.det_sin(), 0.0, -turn.det_cos()) * if rate < 0.0 { -1.0 } else { 1.0 };
        // Each rocks a little on its own way round.
        let Some(joint) = body.attach(turning, at, Role::Helper) else {
            return;
        };
        grown.moving.push(Moving::swinging(
            joint,
            ahead,
            0.30 + 0.05 * which as f32,
            0.22,
            0.31 * which as f32,
        ));
        let hold = Hold::Joint(joint);
        if orbs {
            let wide = 0.040 * size * (1.0 - 0.12 * (which % 3) as f32);
            let ball = |wide: f32, tone: Vec3| {
                let rows: Vec<(f32, f32, Vec3)> = (0..=6)
                    .map(|row| {
                        let polar = std::f32::consts::PI * row as f32 / 6.0;
                        (-wide * polar.det_cos(), wide * polar.det_sin(), tone)
                    })
                    .collect();
                turned(at, Vec3::Y, 10, &rows)
            };
            grown.add(ball(wide * 0.52, piece.tip), lamp, &hold);
            grown.add_veil(
                ball(wide, piece.colour),
                Finish::dull(0.12).lit(piece.colour, piece.glow * 0.5),
                &hold,
            );
            for (tilt, share) in [(0.6f32, 1.45), (-0.8, 1.70)] {
                let axis = (Vec3::Y + outward * tilt + ahead * tilt * 0.4).normalize_or(Vec3::Y);
                let mut hoop = ring(
                    at,
                    axis,
                    [16, 3],
                    |_| wide * share,
                    |_| Vec2::splat(wide * 0.045),
                );
                hoop.paint(piece.colour.lerp(piece.tip, 0.4));
                grown.add(
                    hoop,
                    Finish::dull(0.3).lit(piece.colour.lerp(piece.tip, 0.4), piece.glow),
                    &hold,
                );
            }
            continue;
        }
        drone(piece, grown, at, [ahead, outward], size, &hold);
    }
}

/// One small drone, looking where it flies.
fn drone(
    piece: &Piece,
    grown: &mut Grown,
    at: Vec3,
    [ahead, outward]: [Vec3; 2],
    size: f32,
    hold: &Hold,
) {
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let shell = Finish::dull(0.22);
    let wide = 0.050 * size;
    let dark = Vec3::new(0.12, 0.125, 0.14);
    let side = ahead.cross(Vec3::Y).normalize_or(outward);
    let place = |of: Vec3| at + side * of.x + ahead * of.y + Vec3::Y * of.z;
    let outline = |turn: f32| {
        let (x, y) = (turn.det_cos(), turn.det_sin());
        Vec2::new(x * wide, y * wide * if y > 0.0 { 1.45 } else { 1.05 })
    };
    let top = dome(
        12,
        outline,
        &[
            (0.92, -0.10 * wide, dark),
            (1.0, 0.06 * wide, piece.colour),
            (0.86, 0.34 * wide, piece.colour),
            (0.50, 0.56 * wide, piece.colour * 1.03),
            (0.0, 0.62 * wide, piece.colour * 1.03),
        ],
        place,
    );
    grown.add(top, shell, hold);
    let belly = dome(
        10,
        |turn| outline(turn) * 0.9,
        &[
            (0.92, 0.08 * wide, dark),
            (0.95, 0.16 * wide, dark),
            (0.60, 0.46 * wide, dark),
            (0.0, 0.52 * wide, dark),
        ],
        |of| place(Vec3::new(-of.x, of.y, -of.z)),
    );
    grown.add(belly, Finish::dull(0.35), hold);
    // The eye, and two lifting rings.
    let eye = place(Vec3::new(0.0, wide * 1.18, 0.10 * wide));
    grown.add(
        turned(
            eye,
            ahead,
            10,
            &[(0.0, wide * 0.42, dark), (wide * 0.22, wide * 0.36, dark)],
        ),
        Finish::GEM,
        hold,
    );
    grown.add(
        turned(
            eye + ahead * wide * 0.20,
            ahead,
            10,
            &[
                (0.0, wide * 0.24, piece.tip),
                (wide * 0.08, wide * 0.18, piece.tip),
            ],
        ),
        lamp,
        hold,
    );
    for hand in [1.0f32, -1.0] {
        let hub = place(Vec3::new(hand * wide * 1.72, -0.10 * wide, 0.08 * wide));
        let mut hoop = ring(
            hub,
            Vec3::Y + side * hand * 0.25,
            [12, 4],
            |_| wide * 0.60,
            |_| Vec2::new(wide * 0.09, wide * 0.15),
        );
        hoop.paint(piece.colour * 0.9);
        grown.add(hoop, shell, hold);
        let disc = turned(
            hub - Vec3::Y * 0.02 * wide,
            Vec3::Y + side * hand * 0.25,
            10,
            &[
                (0.0, wide * 0.50, piece.tip),
                (0.02 * wide, wide * 0.49, piece.tip),
            ],
        );
        grown.add_veil(disc, lamp, hold);
        let arm = horn(
            &[
                place(Vec3::new(hand * wide * 0.7, 0.0, 0.05 * wide)),
                place(Vec3::new(hand * wide * 1.15, -0.06 * wide, 0.07 * wide)),
            ],
            5,
            |_| wide * 0.11,
            |_, _| 0.0,
            |_, _| dark * 1.5,
        );
        grown.add(arm, shell, hold);
    }
}
