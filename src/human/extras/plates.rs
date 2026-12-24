//! What grows or sits on shoulders, elbows, forearms and knees: spikes,
//! crystals, bone, armour, and the joints of a machine.

use glam::{Vec2, Vec3};

use super::make::{band, chance, crystal, cut, dome, horn, mirrored, plate, ramp, sheet, turned};
use super::seat::{Body, Seat, Sleeve};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::human::template::mirrored_joint;
use crate::mesh::PolyMesh;

const GROWN: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curve"),
    (Slider::Spread, "Spread apart"),
    (Slider::Lean, "Lean forward"),
    (Slider::Detail, "How many"),
];

const WORN: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Bulk"),
    (Slider::Lean, "Turned forward"),
    (Slider::Detail, "Lit lines"),
];

pub(super) const SHOULDERS: Maker = Maker {
    kind: Kind {
        name: "shoulders",
        label: "Shoulders",
        group: "Body",
        styles: &[
            Style {
                name: "spikes",
                label: "Spikes",
                colour: [0.50, 0.36, 0.28],
                tip: [0.88, 0.82, 0.70],
                glow: 0.0,
                sliders: GROWN,
            },
            Style {
                name: "crystals",
                label: "Crystals",
                colour: [0.10, 0.34, 0.58],
                tip: [0.62, 0.92, 1.0],
                glow: 0.0,
                sliders: GROWN,
            },
            Style {
                name: "bone",
                label: "Bone plates",
                colour: [0.80, 0.74, 0.62],
                tip: [0.46, 0.36, 0.27],
                glow: 0.0,
                sliders: GROWN,
            },
            Style {
                name: "pauldrons",
                label: "Lit armour",
                colour: [0.46, 0.49, 0.54],
                tip: [0.25, 0.85, 1.0],
                glow: 0.9,
                sliders: WORN,
            },
        ],
    },
    grow: shoulders,
};

pub(super) const LIMBS: Maker = Maker {
    kind: Kind {
        name: "limbs",
        label: "Arms and legs",
        group: "Body",
        styles: &[
            Style {
                name: "bracers",
                label: "Lit bracers",
                colour: [0.17, 0.18, 0.21],
                tip: [0.25, 0.85, 1.0],
                glow: 0.9,
                sliders: WORN,
            },
            Style {
                name: "elbows",
                label: "Machine elbows",
                colour: [0.56, 0.58, 0.62],
                tip: [1.0, 0.55, 0.18],
                glow: 0.9,
                sliders: WORN,
            },
            Style {
                name: "knees",
                label: "Machine knees",
                colour: [0.56, 0.58, 0.62],
                tip: [1.0, 0.55, 0.18],
                glow: 0.9,
                sliders: WORN,
            },
            Style {
                name: "spurs",
                label: "Elbow spurs",
                colour: [0.50, 0.36, 0.28],
                tip: [0.88, 0.82, 0.70],
                glow: 0.0,
                sliders: GROWN,
            },
        ],
    },
    grow: limbs,
};

/// Adds a piece of the left side and its image on the right.
fn both(grown: &mut Grown, mesh: PolyMesh, finish: Finish, seat: &Seat) {
    grown.add(mirrored(&mesh), finish, &Hold::Skin(seat.mirrored().skin));
    grown.add(mesh, finish, &Hold::Skin(seat.skin));
}

/// The same, held by one joint.
fn pair(grown: &mut Grown, mesh: PolyMesh, finish: Finish, joint: usize) {
    grown.add(mirrored(&mesh), finish, &Hold::Joint(mirrored_joint(joint)));
    grown.add(mesh, finish, &Hold::Joint(joint));
}

fn shoulders(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.32);
    match piece.style.name {
        "pauldrons" => pauldrons(piece, body, grown, size),
        "bone" => bone(piece, body, grown, size),
        name => cluster(piece, body, grown, size, name == "crystals"),
    }
}

/// Spikes or crystals in a drift over the top of the shoulder, the largest in
/// the middle.
fn cluster(piece: &Piece, body: &mut Body, grown: &mut Grown, size: f32, stone: bool) {
    let many = (if stone { 9.0 } else { 8.0 } * piece.grown(Slider::Detail, 1.0, 0.22))
        .round()
        .clamp(2.0, 18.0) as usize;
    let long = size * piece.grown(Slider::Length, if stone { 0.120 } else { 0.105 }, 0.35);
    let thick = size * piece.grown(Slider::Width, if stone { 0.0165 } else { 0.0155 }, 0.30);
    let spread = piece.grown(Slider::Spread, 1.0, 0.25);
    let lean = 0.30 * piece.extra.lean;
    let bend = piece.moved(Slider::Curve, 0.55, 0.45);
    for at in 0..many {
        // Around the crest in a spiral: near ones large, far ones small.
        let on = (at as f32 / many as f32).sqrt();
        let turn = at as f32 * 2.399_963;
        let off = Vec2::new(turn.det_cos() * 0.052, turn.det_sin() * 0.034) * on * spread;
        // The crest runs down from the collarbone's end over the arm.
        let place = Vec3::new(
            0.196 + off.x,
            1.462 - (off.x * 0.62).max(-0.01),
            -0.012 + off.y,
        );
        let seat = body.on_body(place);
        let own = chance(at + 3);
        let share = (1.0 - 0.62 * on) * (0.85 + 0.30 * own);
        let away = Vec3::new(off.x * 9.0, 0.0, off.y * 11.0);
        let ahead = (seat.out + away * 0.55 + Vec3::new(0.22, 0.30, lean)).normalize_or(seat.out);
        let sink = 0.012 * size;
        let root = seat.at - ahead * sink;
        if stone {
            let tones = [piece.colour * 0.7, piece.tip * (0.85 + 0.25 * own)];
            let mesh = crystal(
                root,
                ahead,
                [
                    long * share + sink,
                    thick * (0.55 + 0.5 * share),
                    0.60 + 0.18 * own,
                ],
                6,
                tones,
            );
            both(
                grown,
                mesh,
                Finish::GEM.lit(piece.colour.lerp(piece.tip, 0.4), piece.glow),
                &seat,
            );
        } else {
            let whole = long * share + sink;
            let path: Vec<Vec3> = (0..=5)
                .map(|step| {
                    let on = step as f32 / 5.0;
                    root + ahead * whole * on
                        + (Vec3::Y * 0.8 - Vec3::X * 0.35) * bend * whole * 0.55 * on * on
                })
                .collect();
            let base = thick * (0.45 + 0.55 * share);
            let mesh = horn(
                &path,
                5,
                |on| base * (1.0 - on).det_powf(0.85) * (1.0 + 0.9 * ramp(0.28, 0.0, on)),
                |on, _| 0.05 * (on * 44.0).det_sin() * ramp(0.75, 0.2, on),
                |on, _| piece.shade(on * 1.3 - 0.1),
            );
            both(grown, mesh, Finish::HORN.lit(piece.tip, piece.glow), &seat);
        }
    }
}

/// Lames of bone laid over one another down the shoulder, each with a ridge
/// and a worn edge.
fn bone(piece: &Piece, body: &mut Body, grown: &mut Grown, size: f32) {
    let many = (4.0 + 0.8 * piece.extra.detail).round().clamp(1.0, 7.0) as usize;
    let long = size * piece.grown(Slider::Length, 0.060, 0.30);
    let wide = size * piece.grown(Slider::Spread, 0.074, 0.25);
    let deep = size * piece.grown(Slider::Width, 0.016, 0.40);
    let horned = 0.35 + 0.25 * piece.extra.curve;
    for at in (0..many).rev() {
        let on = at as f32 / many.max(2) as f32;
        let place = Vec3::new(0.150, 1.462, -0.010).lerp(Vec3::new(0.262, 1.372, -0.012), on);
        let seat = body.on_body(place);
        let next = body.on_body(place + Vec3::new(0.030, -0.026, 0.0));
        let ahead = (next.at - seat.at).normalize_or(Vec3::X);
        let out = (seat.out - ahead * seat.out.dot(ahead)).normalize_or(Vec3::Y);
        let side = ahead.cross(out);
        let turn = 0.12 * piece.extra.lean;
        let (ahead, side) = (
            ahead * turn.det_cos() + side * turn.det_sin(),
            side * turn.det_cos() - ahead * turn.det_sin(),
        );
        let share = 1.0 - 0.30 * (on - 0.25).abs() * 1.4;
        let round = wide * 1.05;
        let lift = 0.004 * size + deep * 0.35 * (many - at) as f32 / many as f32;
        let spot = |of: Vec3| {
            // Wrapped round the arm from front to back.
            let bend = (of.x / round).clamp(-1.5, 1.5);
            seat.at
                + side * round * bend.det_sin()
                + out * (round * (bend.det_cos() - 1.0) + of.z + lift)
                + ahead * of.y
        };
        let mesh = sheet([6, 9], |row, column| {
            let across = (column as f32 - 4.0) / 4.0;
            let on = [-0.55, -0.20, 0.25, 0.62, 0.84, 0.80][row];
            // The free edge comes to a blunt point on the ridge.
            let point = 1.0 + horned * (1.0 - across.abs()).det_powf(1.6) - 0.18 * across * across;
            let narrow = 1.0 - 0.10 * (row as f32 - 2.0).abs();
            let high = deep
                * (0.35 + 0.65 * (1.0 - across.abs()).det_powf(0.8))
                * [0.2, 0.8, 1.0, 0.85, 0.45, -0.5][row];
            let tone = piece.colour.lerp(
                piece.tip,
                [0.75, 0.35, 0.05, 0.0, 0.30, 0.8][row] + 0.12 * chance(at * 60 + row * 9 + column),
            );
            (
                spot(Vec3::new(
                    across * wide * share * narrow,
                    on * long * if row > 2 { point } else { 1.0 },
                    high,
                )),
                tone,
            )
        });
        both(grown, mesh, Finish::BONE, &seat);
    }
}

/// Armour of two shells and a crest over the shoulder, lit along its edge.
fn pauldrons(piece: &Piece, body: &mut Body, grown: &mut Grown, size: f32) {
    let steel = Finish {
        roughness: 0.32,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let long = piece.grown(Slider::Length, 1.0, 0.25);
    let bulk = piece.grown(Slider::Width, 1.0, 0.30);
    let dark = piece.colour * 0.38;
    for (layer, (place, [wide, tall], high)) in [
        (Vec3::new(0.246, 1.392, -0.012), [0.066, 0.058], 0.017),
        (Vec3::new(0.205, 1.455, -0.012), [0.078, 0.070], 0.024),
    ]
    .into_iter()
    .enumerate()
    {
        let seat = body.on_body(place);
        let down = body.on_body(place + Vec3::new(0.040, -0.036, 0.0));
        let ahead = (down.at - seat.at).normalize_or(Vec3::X);
        let out = (seat.out + Vec3::new(0.15, 0.2, 0.0)).normalize_or(Vec3::Y);
        let out = (out - ahead * out.dot(ahead)).normalize_or(Vec3::Y);
        let side = ahead.cross(out);
        let turn = 0.14 * piece.extra.lean;
        let (ahead, side) = (
            ahead * turn.det_cos() + side * turn.det_sin(),
            side * turn.det_cos() - ahead * turn.det_sin(),
        );
        let (wide, tall, high) = (wide * size, tall * size * long, high * size * bulk);
        let round = 0.080 * size;
        let spot = |of: Vec3| {
            let (a, b) = (of.x / round, of.y / (round * 1.7));
            let (a, b) = (a.clamp(-1.7, 1.7), b.clamp(-1.4, 1.4));
            seat.at
                + side * round * a.det_sin()
                + ahead * round * 1.7 * b.det_sin()
                + out
                    * (round * (a.det_cos() - 1.0)
                        + round * 1.7 * (b.det_cos() - 1.0)
                        + of.z
                        + 0.006 * size)
        };
        // Eight straight edges, the one toward the arm longer.
        let outline = |turn: f32| {
            let (x, y) = (turn.det_cos(), turn.det_sin());
            let square = (x.abs().det_powf(4.0) + y.abs().det_powf(4.0)).det_powf(-0.25);
            Vec2::new(x * wide * (1.0 - 0.10 * y), y * tall) * square
        };
        let rings = [
            (0.96, -0.55 * high, dark),
            (1.0, 0.10 * high, piece.colour * 0.9),
            (0.93, 0.36 * high, piece.colour * 1.1),
            (0.82, 0.30 * high, dark),
            (0.75, 0.30 * high, dark),
            (0.72, 0.52 * high, piece.colour * 1.1),
            (0.40, 0.88 * high, piece.colour),
            (0.0, 1.0 * high, piece.colour),
        ];
        let mesh = dome(16, outline, &rings, spot);
        both(grown, cut(&mesh), steel, &seat);
        // The groove between rim and shell is lit.
        let lines = piece.extra.detail > -1.5;
        if lines {
            let glow = 0.0014 * size;
            let ring = dome_ring(
                16,
                outline,
                [0.80, 0.768],
                0.30 * high + glow,
                spot,
                piece.tip,
            );
            both(grown, ring, lamp, &seat);
        }
        if layer == 1 && piece.extra.detail > -0.5 {
            // A bar of light over the crown.
            let bars = (1.0 + piece.extra.detail).round().clamp(1.0, 4.0) as usize;
            for bar in 0..bars {
                let x = (bar as f32 - (bars - 1) as f32 * 0.5) * 0.016 * size;
                let mesh = sheet([5, 2], |row, column| {
                    let y = (row as f32 / 4.0 - 0.42) * tall * 0.95;
                    let wide = (column as f32 - 0.5) * 0.0052 * size;
                    let height = high
                        * (1.0
                            - 0.75 * (y / tall) * (y / tall)
                            - 0.4 * (x / wide.abs().max(0.05 * size)).abs().min(0.2))
                        + 0.0022 * size;
                    (spot(Vec3::new(x + wide, y, height)), piece.tip)
                });
                both(grown, mesh, lamp, &seat);
            }
        }
    }
}

/// A flat ring following an outline.
fn dome_ring(
    sides: usize,
    outline: impl Fn(f32) -> Vec2,
    [outer, inner]: [f32; 2],
    high: f32,
    place: impl Fn(Vec3) -> Vec3,
    tone: Vec3,
) -> PolyMesh {
    let mut mesh = sheet([sides + 1, 2], |row, column| {
        let turn = std::f32::consts::TAU * (row % sides) as f32 / sides as f32;
        let share = if column == 0 { inner } else { outer };
        (place((outline(turn) * share).extend(high)), tone)
    });
    for face in &mut mesh.faces {
        face.reverse();
    }
    mesh
}

fn limbs(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.25);
    match piece.style.name {
        "bracers" => bracers(piece, body, grown, size),
        "spurs" => spurs(piece, body, grown, size),
        "elbows" => hinge(piece, body, grown, size, false),
        _ => hinge(piece, body, grown, size, true),
    }
}

/// The left arm's shoulder, elbow and wrist, and the left leg's hip, knee and
/// ankle.
const ARM: [usize; 3] = [17, 29, 34];
const LEG: [usize; 3] = [3, 6, 9];

/// A hard sleeve on the forearm with lit lines.
fn bracers(piece: &Piece, body: &mut Body, grown: &mut Grown, size: f32) {
    let [_, elbow, wrist] = ARM.map(|joint| body.joint(joint));
    let skin = body.held(&[ARM[1], ARM[2]]);
    let sleeve = Sleeve::fit(&skin, elbow, wrist, Vec3::Y, 0.016 * body.scale);
    let bulk = piece.grown(Slider::Width, 1.0, 0.40);
    let long = piece.grown(Slider::Length, 1.0, 0.18);
    let (from, to) = ((0.92 - 0.58 * long).clamp(0.10, 0.80), 0.93);
    let twist = 0.05 * piece.extra.lean;
    let shell = Finish {
        roughness: 0.36,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    const SIDES: usize = 16;
    // Its section: inside the skin, up over a rolled rim, a waist, a second
    // rim at the hand.
    let rows: [(f32, f32, f32); 10] = [
        (0.0, -0.006, 0.5),
        (0.0, 0.0065, 1.3),
        (0.06, 0.0080, 1.5),
        (0.12, 0.0050, 0.9),
        (0.40, 0.0044, 1.0),
        (0.72, 0.0040, 1.0),
        (0.84, 0.0044, 0.9),
        (0.88, 0.0072, 1.5),
        (1.0, 0.0062, 1.3),
        (1.0, -0.006, 0.5),
    ];
    let raised = |round: f32, along: f32| {
        // A raised plate down its back.
        let near = (round.rem_euclid(1.0) - 0.5).abs() * 2.0;
        0.0055 * ramp(0.60, 0.74, near) * ramp(0.10, 0.18, along) * ramp(0.88, 0.80, along)
    };
    let at = |along: f32, round: f32, lift: f32| {
        let lift = (lift * bulk + raised(round, along) * bulk) * size;
        sleeve.at(from + (to - from) * along, round + twist, lift)
    };
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for (along, lift, tone) in rows {
        for step in 0..SIDES {
            let round = step as f32 / SIDES as f32;
            mesh.push_vertex(at(along, round, lift));
            colours.push(piece.colour * tone);
        }
    }
    for row in 1..rows.len() {
        for step in 0..SIDES {
            let of = |row: usize, step: usize| (row * SIDES + step % SIDES) as u32;
            mesh.push_face([
                of(row - 1, step),
                of(row - 1, step + 1),
                of(row, step + 1),
                of(row, step),
            ]);
        }
    }
    mesh.set_colours(colours);
    pair(grown, cut(&mesh), shell, ARM[1]);

    let mut lines: Vec<(Vec<(Vec3, Vec3)>, f32)> = Vec::new();
    let spot = |along: f32, round: f32| (at(along, round, 0.0062), sleeve.out(round + twist));
    let many = (2.0 + piece.extra.detail).round().clamp(0.0, 5.0) as usize;
    for line in 0..many {
        // Lines run down the plate and turn off it to the sides.
        let off = (line as f32 - (many - 1) as f32 * 0.5) * 0.075;
        let kink = off.signum() * 0.055;
        let mut path = vec![spot(0.18, off)];
        path.extend([0.34, 0.48].map(|along| spot(along, off)));
        path.extend([0.56, 0.66, 0.78].map(|along| spot(along, off + kink)));
        lines.push((path, 0.0034));
    }
    for along in [0.155, 0.835] {
        lines.push((
            (0..=16)
                .map(|step| spot(along, step as f32 / 16.0))
                .collect(),
            0.0026,
        ));
    }
    for (path, wide) in lines {
        let mesh = band(&path, |_| wide * size, |_| piece.tip);
        pair(grown, mesh, lamp, ARM[1]);
    }
    // A small round light over the wrist.
    let (at, out) = spot(0.60, 0.0);
    let lens = turned(
        at - out * 0.002 * size,
        out,
        12,
        &[
            (0.0, 0.0125 * size, piece.colour * 1.6),
            (0.0050 * size, 0.0115 * size, piece.colour * 1.6),
            (0.0050 * size, 0.0085 * size, piece.colour),
        ],
    );
    pair(grown, lens, shell, ARM[1]);
    let light = turned(
        at + out * 0.0026 * size,
        out,
        10,
        &[
            (0.0, 0.0080 * size, piece.tip),
            (0.0024 * size, 0.0060 * size, piece.tip),
        ],
    );
    pair(grown, light, lamp, ARM[1]);
}

/// Spurs of horn out of the elbows, swept up the arm.
fn spurs(piece: &Piece, body: &mut Body, grown: &mut Grown, size: f32) {
    let [shoulder, elbow, wrist] = ARM.map(|joint| body.joint(joint));
    let along = (wrist - elbow).normalize_or(Vec3::X);
    let many = (3.0 + 0.8 * piece.extra.detail).round().clamp(1.0, 6.0) as usize;
    let long = size * piece.grown(Slider::Length, 0.125, 0.35);
    let thick = size * piece.grown(Slider::Width, 0.0170, 0.30);
    let gap = 0.052 * piece.grown(Slider::Spread, 1.0, 0.30);
    let place = Vec3::new(0.392, 1.222, -0.075);
    let run = Vec3::new(0.760, -0.640, 0.10).normalize();
    for at in 0..many {
        let seat = body.on_body(place + run * gap * at as f32);
        let share = 1.0 - 0.26 * at as f32;
        let whole = long * share.max(0.25);
        let away = (seat.out * 0.75 - along * 0.75 + Vec3::Y * 0.12 * piece.extra.lean)
            .normalize_or(seat.out);
        let bend = (shoulder - elbow).normalize_or(Vec3::Y) * (0.25 + 0.30 * piece.extra.curve);
        let path: Vec<Vec3> = (0..=6)
            .map(|step| {
                let on = step as f32 / 6.0;
                seat.at + away * (whole * on - 0.010 * size) + bend * whole * on * on
            })
            .collect();
        let base = thick * (0.45 + 0.55 * share.max(0.2));
        let mesh = horn(
            &path,
            7,
            |on| base * (1.0 - on).det_powf(0.85) * (1.0 + 0.9 * ramp(0.26, 0.0, on)),
            |on, _| 0.05 * (on * 44.0).det_sin() * ramp(0.75, 0.2, on),
            |on, _| piece.shade(on * 1.3 - 0.1),
        );
        pair(grown, mesh, Finish::HORN.lit(piece.tip, piece.glow), ARM[1]);
    }
}

/// A machine's joint over the elbow or the knee: a cap, a drum on either side
/// and a cuff above and below.
fn hinge(piece: &Piece, body: &mut Body, grown: &mut Grown, size: f32, leg: bool) {
    let chain = if leg { LEG } else { ARM };
    let [upper, middle, lower] = chain.map(|joint| body.joint(joint));
    let steel = Finish {
        roughness: 0.30,
        ..Finish::STEEL
    };
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let dark = piece.colour * 0.36;
    let long = piece.grown(Slider::Length, 1.0, 0.25);
    let bulk = piece.grown(Slider::Width, 1.0, 0.30);
    let front = if leg { Vec3::Z } else { Vec3::NEG_Z };
    let grow = if leg { 1.35 } else { 1.0 };

    // How far the skin stands out from the hinge, any way from it.
    let skin = body.held(&[chain[0], chain[1]]);
    let thick = body.thickest(&[chain[0], chain[1]]);
    let near: Vec<Vec3> = skin
        .iter()
        .map(|at| *at - middle)
        .filter(|at| at.length() < 0.080 * grow * body.scale + thick)
        .collect();
    let reach = |way: Vec3| -> f32 {
        let close = near
            .iter()
            .filter(|at| (**at - way * at.dot(way)).length() < 0.026 * grow * body.scale);
        close
            .map(|at| at.dot(way))
            .fold(0.02 * body.scale, f32::max)
    };

    // The cuffs, each on its own bone.
    for (from, to, joint, hands) in [
        (middle, upper, chain[0], [chain[0]; 2]),
        (middle, lower, chain[1], [chain[1]; 2]),
    ] {
        let skin = body.held(&hands);
        let axis = (to - from).normalize_or(Vec3::Y);
        let at = 0.052 * grow * size.max(body.scale * 0.6);
        let sleeve = Sleeve::fit(
            &skin,
            from + axis * at,
            from + axis * (at + 0.050 * grow * long * size),
            front,
            if leg { 0.026 } else { 0.016 } * body.scale,
        );
        const SIDES: usize = 12;
        let rows = [
            (0.0, -0.004, 0.6),
            (0.0, 0.0075, 1.05),
            (0.40, 0.0080, 1.0),
            (0.45, 0.0050, 0.38),
            (0.62, 0.0050, 0.38),
            (0.67, 0.0078, 1.0),
            (1.0, 0.0065, 1.05),
            (1.0, -0.004, 0.6),
        ];
        let mut mesh = PolyMesh::new();
        let mut colours = Vec::new();
        for (along, lift, tone) in rows {
            for step in 0..SIDES {
                mesh.push_vertex(sleeve.at(
                    along,
                    step as f32 / SIDES as f32,
                    lift * grow * size * bulk,
                ));
                colours.push(piece.colour * tone);
            }
        }
        for row in 1..rows.len() {
            for step in 0..SIDES {
                let of = |row: usize, step: usize| (row * SIDES + step % SIDES) as u32;
                mesh.push_face([
                    of(row - 1, step),
                    of(row - 1, step + 1),
                    of(row, step + 1),
                    of(row, step),
                ]);
            }
        }
        mesh.set_colours(colours);
        pair(grown, cut(&mesh), steel, joint);
        if piece.extra.detail > -1.5 {
            let ring: Vec<(Vec3, Vec3)> = (0..=SIDES)
                .map(|step| {
                    let round = step as f32 / SIDES as f32;
                    (
                        sleeve.at(0.535, round, 0.0062 * grow * size * bulk),
                        sleeve.out(round),
                    )
                })
                .collect();
            pair(
                grown,
                band(&ring, |_| 0.0036 * size, |_| piece.tip),
                lamp,
                joint,
            );
        }
        // The arms that tie the cuff to the drums on either side of it.
        for turn in [0.25, 0.75] {
            let end = sleeve.at(0.5, turn, 0.0085 * grow * size * bulk);
            let out = sleeve.out(turn);
            let reach = reach(out);
            let start = middle + out * (reach + 0.006 * size);
            let run = end - start;
            let far = run.length();
            let ahead = run.normalize_or(axis);
            let face = (out - ahead * out.dot(ahead)).normalize_or(out);
            let across = ahead.cross(face);
            let (thin, thick) = (0.0070 * grow * size, 0.0115 * grow * size);
            let bar = [
                [-thick, 0.0],
                [thick, 0.0],
                [thin, far * 0.55],
                [thin, far],
                [-thin, far],
                [-thin, far * 0.55],
            ];
            let mesh = plate(
                &bar.map(Vec2::from),
                0.0065 * size,
                0.0016 * size,
                |of| start + across * of.x + ahead * of.y + face * of.z,
                |_, front| piece.colour * if front { 0.72 } else { 0.40 },
            );
            pair(grown, mesh, steel, joint);
        }
    }

    // The drums on the hinge itself.
    let axis = (lower - upper)
        .normalize_or(Vec3::NEG_Y)
        .cross(front)
        .normalize_or(Vec3::X);
    let wide = 0.026 * grow * size;
    for side in [1.0f32, -1.0] {
        let place = middle + axis * side * reach(axis * side);
        let deep = 0.013 * grow * size * bulk;
        let drum = turned(
            place - axis * side * 0.012 * size,
            axis * side,
            10,
            &[
                (0.0, wide, dark),
                (deep * 0.8 + 0.012 * size, wide, piece.colour),
                (deep + 0.012 * size, wide * 0.84, piece.colour * 1.1),
                (deep + 0.012 * size, wide * 0.60, dark),
                (deep * 0.7 + 0.012 * size, wide * 0.55, dark),
            ],
        );
        pair(grown, cut(&drum), steel, chain[1]);
        let light = turned(
            place + axis * side * deep * 0.70,
            axis * side,
            8,
            &[
                (0.0, wide * 0.50, piece.tip),
                (deep * 0.22, wide * 0.36, piece.tip),
            ],
        );
        pair(grown, light, lamp, chain[1]);
    }

    // The cap over the point of it.
    let down = (lower - middle).normalize_or(Vec3::NEG_Y);
    let out = (front - down * front.dot(down)).normalize_or(front);
    let side = down.cross(out);
    let (wide, tall) = (0.034 * grow * size, 0.044 * grow * size * long);
    let round = 0.042 * grow * size;
    let high = 0.0095 * grow * size * bulk;
    let peak = middle + out * reach(out);
    let spot = |of: Vec3| {
        let (a, b) = (
            (of.x / round).clamp(-1.5, 1.5),
            (of.y / (round * 1.5)).clamp(-1.5, 1.5),
        );
        peak + side * round * a.det_sin()
            + down * round * 1.5 * b.det_sin()
            + out
                * (round * (a.det_cos() - 1.0)
                    + 1.5 * round * (b.det_cos() - 1.0)
                    + of.z
                    + 0.006 * size)
    };
    // A shield: square at the shoulders, drawn in toward the shin.
    let outline = |turn: f32| {
        let (x, y) = (turn.det_cos(), turn.det_sin());
        let square = (x.abs().det_powf(3.0) + y.abs().det_powf(3.0)).det_powf(-1.0 / 3.0);
        Vec2::new(x * wide * (1.0 - 0.26 * y), y * tall) * square
    };
    let cap = dome(
        12,
        outline,
        &[
            (0.94, -0.8 * high, dark),
            (1.0, 0.15 * high, piece.colour * 0.55),
            (0.86, 0.55 * high, piece.colour * 0.55),
            (0.80, 0.95 * high, piece.colour * 1.1),
            (0.42, 1.45 * high, piece.colour),
            (0.0, 1.55 * high, piece.colour * 1.1),
        ],
        spot,
    );
    let cap = cut(&cap);
    if piece.extra.detail > -0.5 {
        let ring = dome_ring(
            12,
            outline,
            [0.955, 0.905],
            0.44 * high + 0.0012 * size,
            spot,
            piece.tip,
        );
        pair(grown, ring, lamp, chain[1]);
    }
    pair(grown, cap, steel, chain[1]);
}
