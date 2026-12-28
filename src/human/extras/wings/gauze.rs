//! Wings of gauze, an upper and a lower one on each side: a fairy's and a
//! dragonfly's, which light passes through, and a butterfly's and a moth's,
//! dusted with scales.

use glam::{Vec2, Vec3};

use super::{AT_ELBOW, AT_ROOT, Frame, Pair, Shares, Stir, as_open, flat, open};
use crate::det::{DetMath, Rot};
use crate::extras::Slider;
use crate::human::extras::make::{chance, horn, ramp, sheet, through};
use crate::human::extras::seat::Body;
use crate::human::extras::{Finish, Grown, Piece};
use crate::mesh::PolyMesh;

/// The outline of one wing, its hinge at zero and as long as `1` along `x`:
/// up its leading edge, round its margin, and back along its trailing edge.
struct Cut {
    lead: &'static [[f32; 2]],
    margin: &'static [[f32; 2]],
    trail: &'static [[f32; 2]],
}

const FAIRY: [Cut; 2] = [
    Cut {
        lead: &[[0.0, 0.0], [0.24, 0.080], [0.56, 0.155], [0.88, 0.165]],
        margin: &[
            [0.88, 0.165],
            [1.06, 0.12],
            [0.96, -0.01],
            [0.82, -0.14],
            [0.62, -0.225],
        ],
        trail: &[[0.0, 0.0], [0.16, -0.10], [0.36, -0.20], [0.62, -0.225]],
    },
    Cut {
        lead: &[[0.0, 0.0], [0.20, 0.13], [0.46, 0.20], [0.72, 0.16]],
        margin: &[
            [0.72, 0.16],
            [0.90, 0.04],
            [1.0, -0.14],
            [0.80, -0.17],
            [0.58, -0.20],
        ],
        trail: &[[0.0, 0.0], [0.12, -0.09], [0.32, -0.17], [0.58, -0.20]],
    },
];

const DRAGONFLY: [Cut; 2] = [
    Cut {
        lead: &[[0.0, 0.0], [0.30, 0.035], [0.65, 0.045], [0.94, 0.045]],
        margin: &[
            [0.94, 0.045],
            [1.0, 0.005],
            [0.94, -0.055],
            [0.82, -0.09],
            [0.66, -0.112],
        ],
        trail: &[[0.0, 0.0], [0.13, -0.055], [0.38, -0.105], [0.66, -0.112]],
    },
    Cut {
        lead: &[[0.0, 0.0], [0.30, 0.035], [0.65, 0.04], [0.93, 0.025]],
        margin: &[
            [0.93, 0.025],
            [1.0, -0.03],
            [0.90, -0.11],
            [0.72, -0.155],
            [0.50, -0.175],
        ],
        trail: &[[0.0, 0.0], [0.07, -0.11], [0.24, -0.185], [0.50, -0.175]],
    },
];

const BUTTERFLY: [Cut; 2] = [
    Cut {
        lead: &[[0.0, 0.0], [0.28, 0.15], [0.62, 0.25], [0.92, 0.25]],
        margin: &[
            [0.92, 0.25],
            [1.0, 0.14],
            [0.90, -0.02],
            [0.84, -0.18],
            [0.72, -0.34],
        ],
        trail: &[[0.0, 0.0], [0.20, -0.13], [0.46, -0.27], [0.72, -0.34]],
    },
    Cut {
        lead: &[[0.0, 0.0], [0.22, 0.19], [0.52, 0.30], [0.78, 0.27]],
        margin: &[
            [0.78, 0.27],
            [0.97, 0.09],
            [1.0, -0.13],
            [0.82, -0.30],
            [0.55, -0.36],
        ],
        trail: &[[0.0, 0.0], [0.10, -0.15], [0.30, -0.30], [0.55, -0.36]],
    },
];

const MOTH: [Cut; 2] = [
    Cut {
        lead: &[[0.0, 0.0], [0.28, 0.13], [0.62, 0.23], [0.90, 0.20]],
        margin: &[
            [0.90, 0.20],
            [1.0, 0.04],
            [0.86, -0.10],
            [0.78, -0.26],
            [0.66, -0.40],
        ],
        trail: &[[0.0, 0.0], [0.18, -0.16], [0.42, -0.33], [0.66, -0.40]],
    },
    Cut {
        lead: &[[0.0, 0.0], [0.24, 0.22], [0.54, 0.32], [0.82, 0.24]],
        margin: &[
            [0.82, 0.24],
            [0.98, 0.06],
            [0.97, -0.16],
            [0.78, -0.33],
            [0.48, -0.38],
        ],
        trail: &[[0.0, 0.0], [0.08, -0.17], [0.26, -0.33], [0.48, -0.38]],
    },
];

/// One wing laid out in the flat frame.
struct Sail {
    lead: Vec<Vec3>,
    margin: Vec<Vec3>,
    trail: Vec<Vec3>,
    hinge: Vec3,
    turn: f32,
    long: f32,
    broad: f32,
    /// How deep the margin is drawn in between two veins.
    wave: f32,
    /// How many veins reach the margin.
    veins: usize,
    /// Whether light passes through it.
    clear: bool,
}

/// A point on a finely drawn curve.
fn along(curve: &[Vec3], share: f32) -> Vec3 {
    let place = share.clamp(0.0, 1.0) * (curve.len() - 1) as f32;
    let from = (place as usize).min(curve.len() - 2);
    curve[from].lerp(curve[from + 1], place - from as f32)
}

impl Sail {
    fn new(
        cut: &Cut,
        hinge: Vec3,
        turn: f32,
        [long, broad, wave]: [f32; 3],
        veins: usize,
        clear: bool,
    ) -> Self {
        let curve = |points: &[[f32; 2]]| {
            let knots: Vec<Vec3> = points.iter().map(|&at| flat(Vec2::from(at), 0.0)).collect();
            through(&knots, 6)
        };
        Self {
            lead: curve(cut.lead),
            margin: curve(cut.margin),
            trail: curve(cut.trail),
            hinge,
            turn,
            long,
            broad,
            wave,
            veins,
            clear,
        }
    }

    /// Where it lies: `across` it from the leading edge to the trailing one,
    /// and `out` from the hinge to the margin.
    fn at(&self, across: f32, out: f32) -> Vec3 {
        let (apex, corner) = (self.margin[0], self.margin[self.margin.len() - 1]);
        let end = along(&self.margin, across);
        let bow = (along(&self.lead, out) - apex * out) * (1.0 - across) * (1.0 - across)
            + (along(&self.trail, out) - corner * out) * across * across;
        let between = (across * self.veins as f32 * std::f32::consts::PI).det_sin();
        let drawn = 1.0 - self.wave * between * between * ramp(0.55, 1.0, out);
        let at = (end * out + bow) * drawn;
        // It is a little full between its edges, and lifts toward its tip.
        let full = 0.07 * 4.0 * across * (1.0 - across) * out;
        let at = Vec3::new(at.x, at.y * self.broad, full - 0.05 * out * out) * self.long;
        self.hinge + Rot::z(self.turn) * at
    }

    /// A vein through some places, on both faces, or on the back alone where
    /// the wing itself lets it be seen from the front.
    fn vein(&self, places: &[[f32; 2]], [root, tip]: [f32; 2], [low, high]: [Vec3; 2]) -> PolyMesh {
        let points: Vec<Vec3> = places
            .iter()
            .map(|&[across, out]| self.at(across, out))
            .collect();
        let last = points.len() - 1;
        let mut both = PolyMesh::new();
        for &face in if self.clear {
            &[-1.0f32][..]
        } else {
            &[-1.0, 1.0]
        } {
            let mesh = sheet([points.len(), 2], |row, column| {
                let ahead = (points[(row + 1).min(last)] - points[row.saturating_sub(1)])
                    .normalize_or(Vec3::X);
                let side = Vec3::new(-ahead.y, ahead.x, 0.0).normalize_or(Vec3::Y);
                let share = row as f32 / last as f32;
                let half = (root + (tip - root) * share) * self.long * 0.5;
                let across = (column as f32 * 2.0 - 1.0) * face;
                (
                    points[row] + side * across * half + Vec3::Z * face * -0.0016 * self.long,
                    low.lerp(high, share),
                )
            });
            both.append(&mesh);
        }
        both
    }

    /// A round mark lying on both faces, `wide` against the wing's length.
    fn spot(&self, across: f32, out: f32, wide: [f32; 2], lift: f32, colour: Vec3) -> PolyMesh {
        let sides = if wide[0] > 0.03 { 12 } else { 7 };
        let middle = self.at(across, out);
        let ahead = (self.at(across, (out + 0.04).min(1.0)) - self.at(across, out - 0.04))
            .normalize_or(Vec3::X);
        let side = Vec3::new(-ahead.y, ahead.x, 0.0).normalize_or(Vec3::Y);
        let mut mesh = PolyMesh::new();
        for face in [-1.0f32, 1.0] {
            let first = mesh.vertex_count() as u32;
            for step in 0..sides {
                let turn = std::f32::consts::TAU * step as f32 / sides as f32;
                let at = ahead * turn.det_cos() * wide[0] + side * turn.det_sin() * wide[1] * face;
                mesh.push_vertex(middle + (at + Vec3::Z * face * lift) * self.long);
            }
            mesh.push_face((first..first + sides as u32).collect::<Vec<_>>());
        }
        mesh.paint(colour);
        mesh
    }
}

pub(super) fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let open = open(piece, body);
    let name = piece.style.name;
    let clear = matches!(name, "fairy" | "dragonfly");
    let mut frame = Frame::new(piece, body, open);
    // These hinge at the back itself and shut like a book.
    frame.sweep = (as_open(open, [1.30, 0.62, 0.10]) - 0.16 * piece.extra.lean).clamp(-0.2, 1.42);
    frame.cup *= 0.55;
    frame.lean = 0.10;
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.30);
    let (cuts, long, turns, broad) = match name {
        "dragonfly" => (&DRAGONFLY, [0.98, 0.90], [0.42, -0.12], 1.15),
        "butterfly" => (&BUTTERFLY, [0.84, 0.62], [0.72, -0.52], 1.0),
        "morpho" => (&BUTTERFLY, [0.86, 0.68], [0.66, -0.60], 1.12),
        "moth" => (&MOTH, [0.82, 0.62], [0.46, -0.62], 1.05),
        _ => (&FAIRY, [0.96, 0.72], [0.66, -0.50], 1.12),
    };
    let long = long.map(|long| long * piece.grown(Slider::Length, 1.0, 0.25) * size);
    let broad = piece.grown(Slider::Width, broad, 0.28);
    let lower = piece.grown(Slider::Twist, 1.0, 0.25);
    let wave = match name {
        "butterfly" => 0.035,
        "moth" => 0.022,
        _ => 0.012,
    };
    let wave = (wave + if clear { 0.028 } else { 0.045 } * piece.extra.curve).clamp(-0.12, 0.30);
    let rich = piece.extra.detail;
    let veins = ((if name == "dragonfly" { 6.0 } else { 5.0 }) + 0.7 * rich)
        .round()
        .clamp(3.0, 8.0) as usize;
    let fold = as_open(open, [0.45, 0.0, -0.10]);

    let mut pair = Pair::new(frame);
    let hinges = [
        Vec3::new(0.0, 0.012, 0.0) * size,
        Vec3::new(0.0, -0.030, -0.006) * size,
    ];
    for which in [1usize, 0] {
        let under = which == 1;
        let turn = turns[which] + fold * if under { -0.5 } else { 1.0 };
        let shape = [long[which] * if under { lower } else { 1.0 }, broad, wave];
        let sail = Sail::new(&cuts[which], hinges[which], turn, shape, veins, clear);
        let on = if under { AT_ELBOW } else { AT_ROOT };
        // Its far part gives, and follows late.
        let shares = |at: Vec3| -> Shares {
            let far = 0.8 * ramp(0.35, 1.0, at.distance(sail.hinge) / sail.long);
            if under { on } else { [1.0 - far, 0.0, far] }
        };
        let columns = 4 * veins + 1;
        let across = |column: usize| column as f32 / (columns - 1) as f32;
        if clear {
            gauze(piece, &sail, &mut pair, shares, columns);
        } else {
            dusted(piece, &sail, &mut pair, shares, columns, under);
        }
        // A stout rim up the leading edge, thinning round the margin.
        let rim = if clear {
            [0.011, 0.005]
        } else {
            [0.020, 0.008]
        };
        let edge = if clear {
            piece.colour * 0.55
        } else {
            piece.tip
        };
        let glow = if clear {
            Finish::GEM.lit(piece.colour, piece.glow)
        } else {
            Finish::SKIN
        };
        let lead: Vec<[f32; 2]> = (0..=8)
            .map(|step| [0.0, 0.02 + 0.98 * step as f32 / 8.0])
            .collect();
        let round: Vec<[f32; 2]> = (0..columns).map(|column| [across(column), 1.0]).collect();
        pair.flat(
            sail.vein(&lead, rim, [edge, piece.tip]),
            glow,
            false,
            shares,
        );
        pair.flat(
            sail.vein(&round, [rim[1], rim[1] * 0.7], [piece.tip; 2]),
            glow,
            false,
            shares,
        );
    }

    // What they hinge on: a knuckle of the back's own, in fur for a moth.
    let fur = name == "moth";
    let knuckle = [
        frame.at - frame.out * 0.045 * frame.scale,
        frame.at,
        frame.at + frame.out * 0.008 * size - Vec3::Y * 0.010 * size,
    ];
    let dark = if clear {
        piece.colour * 0.85
    } else {
        piece.tip.lerp(piece.colour, 0.25)
    };
    let mesh = horn(
        &through(&knuckle, 3),
        8,
        |along| size * (0.032 - 0.021 * along) * if along >= 1.0 { 0.4 } else { 1.0 },
        |_, turn| 0.35 * turn.det_sin().abs(),
        |along, _| dark * (0.7 + 0.5 * along),
    );
    let whole = vec![AT_ROOT; mesh.vertex_count()];
    pair.placed(mesh, Finish::SKIN, false, whole);
    if fur {
        for at in 0..15 {
            let (a, b) = (chance(at) * 2.0 - 1.0, chance(at + 60) * 2.0 - 1.0);
            let root = frame.at + Vec3::new(a * 0.030, b * 0.050 - 0.004, 0.0) * size;
            let ahead = Vec3::new(a * 0.9, b * 0.6 - 0.5, -0.9);
            let mesh = crate::human::extras::make::scale(
                root - frame.out * 0.012 * size,
                [ahead, Vec3::new(a, 0.6, -0.7)],
                [
                    0.072 * size * (0.8 + 0.4 * chance(at + 9)),
                    0.034 * size,
                    0.004 * size,
                    0.0,
                ],
                [piece.tip * 1.3, piece.colour * (1.15 + 0.2 * b)],
            );
            let whole = vec![AT_ROOT; mesh.vertex_count()];
            pair.placed(mesh, Finish::FEATHER, false, whole);
        }
    }

    let stir = if clear {
        Stir {
            rate: 0.30,
            swings: [0.075, 0.050, 0.030],
            late: true,
            beat: [8.0, 0.30],
        }
    } else {
        Stir {
            rate: 0.21,
            swings: [0.130, 0.070, 0.035],
            late: true,
            beat: [4.2, 0.42],
        }
    };
    let far = Rot::z(turns[0] + fold) * Vec3::X * long[0] * 0.5;
    pair.finish(
        body,
        grown,
        [hinges[1] + Vec3::NEG_Y * 0.004 * size, hinges[0] + far],
        &stir,
    );
}

/// The clear ones: a veil that runs through the colours of a soap film, and a
/// net of fine veins.
fn gauze(
    piece: &Piece,
    sail: &Sail,
    pair: &mut Pair,
    shares: impl Fn(Vec3) -> Shares + Copy,
    columns: usize,
) {
    const OUT: [f32; 6] = [0.03, 0.24, 0.46, 0.68, 0.87, 1.0];
    let across = |column: usize| column as f32 / (columns - 1) as f32;
    let film = |across: f32, out: f32| {
        let base = piece
            .colour
            .lerp(piece.tip, ramp(0.15, 1.0, out * 0.75 + across * 0.25));
        // A film's colours, shifting as it thins.
        let turn = (out * 1.3 + across * 0.7) * std::f32::consts::TAU;
        let shift = Vec3::new(
            turn.det_sin(),
            (turn + 2.1).det_sin(),
            (turn + 4.2).det_sin(),
        ) * 0.11;
        (base + shift).clamp(Vec3::splat(0.02), Vec3::ONE) * (0.86 + 0.14 * ramp(0.0, 0.4, out))
    };
    let mesh = sheet([OUT.len(), columns], |row, column| {
        (
            sail.at(across(column), OUT[row]),
            film(across(column), OUT[row]),
        )
    });
    let shine = Finish::dull(0.12);
    pair.flat(mesh, shine, true, shares);

    let lit = Finish::GEM.lit(piece.colour, piece.glow);
    let ends = [piece.colour * 0.62, piece.tip * 0.95];
    let net = piece.style.name == "dragonfly";
    for vein in 1..sail.veins {
        let at = across(vein * 4);
        let line: Vec<[f32; 2]> = (0..=5)
            .map(|step| [at, 0.03 + 0.97 * step as f32 / 5.0])
            .collect();
        pair.flat(sail.vein(&line, [0.0085, 0.0030], ends), lit, false, shares);
    }
    // Between two of them a finer one forks off, now from this side, now that.
    for fork in 0..sail.veins {
        let at = across(fork * 4 + 2);
        let half = across(2);
        let side = if fork % 2 == 0 && fork > 0 {
            -half
        } else {
            half
        };
        let line = [
            [at + side, 0.40],
            [at + side * 0.35, 0.55],
            [at, 0.72],
            [at, 1.0],
        ];
        pair.flat(sail.vein(&line, [0.0055, 0.0025], ends), lit, false, shares);
    }
    let rings: &[f32] = if net {
        &[0.28, 0.44, 0.60, 0.75, 0.89]
    } else {
        &[0.46, 0.80]
    };
    for (row, &out) in rings.iter().enumerate() {
        let line: Vec<[f32; 2]> = (0..columns)
            .step_by(2)
            .map(|column| {
                let step = if column.is_multiple_of(4) {
                    0.025
                } else {
                    -0.02
                } * if net { 0.55 } else { 1.0 };
                [
                    across(column),
                    (out + step * if row % 2 == 0 { 1.0 } else { -1.0 }).min(0.97),
                ]
            })
            .collect();
        pair.flat(
            sail.vein(&line, [0.0030, 0.0028], [ends[1]; 2]),
            lit,
            false,
            shares,
        );
    }
    if net {
        // The dark cell every dragonfly has by the tip of its leading edge.
        let dark = piece.colour * 0.18;
        pair.flat(
            sail.spot(0.035, 0.90, [0.045, 0.010], 0.0026, dark),
            Finish::SHELL,
            false,
            shares,
        );
    } else {
        for mote in 0..6 {
            let at = [
                0.12 + 0.76 * chance(mote * 3 + 1),
                0.45 + 0.48 * chance(mote * 3 + 2),
            ];
            let wide = 0.005 + 0.006 * chance(mote);
            let star = Finish::GEM.lit(Vec3::ONE, (piece.glow * 2.2).min(1.0));
            pair.flat(
                sail.spot(at[0], at[1], [wide, wide], 0.003, Vec3::ONE),
                star,
                false,
                shares,
            );
        }
    }
}

/// The dusted ones: colour between dark veins, a dark margin with pale spots,
/// and on a moth's bands and eyes.
fn dusted(
    piece: &Piece,
    sail: &Sail,
    pair: &mut Pair,
    shares: impl Fn(Vec3) -> Shares + Copy,
    columns: usize,
    under: bool,
) {
    let across = |column: usize| column as f32 / (columns - 1) as f32;
    let name = piece.style.name;
    let moth = name == "moth";
    let rich = piece.extra.detail;
    let margin = (0.79 - 0.045 * rich).clamp(0.45, 0.93);
    let rows: [f32; 9] = if moth {
        [0.04, 0.24, 0.40, 0.45, 0.56, 0.61, 0.78, 0.84, 1.0]
    } else {
        let edge = margin;
        [
            0.04,
            0.22,
            0.42 * edge / 0.79,
            0.62 * edge / 0.79,
            edge - 0.06,
            edge - 0.025,
            edge,
            0.5 + edge * 0.5,
            1.0,
        ]
    };
    let pale = Vec3::new(0.97, 0.94, 0.88);
    let colour = |row: usize, column: usize| -> Vec3 {
        let (at, out) = (across(column), rows[row]);
        if moth {
            let dust = 1.0 + 0.07 * (chance(row * 31 + column) - 0.5);
            let base = piece.colour.lerp(piece.tip, 0.30 * ramp(0.5, 0.0, out));
            let base = match row {
                2 | 3 => piece.tip * 1.1,
                4 => piece.colour.lerp(pale, 0.45),
                5 => piece.tip,
                6 => piece.colour.lerp(pale, 0.20),
                7 => piece.colour.lerp(piece.tip, 0.55),
                8 => piece.tip.lerp(piece.colour, 0.35),
                _ => base,
            };
            return base * dust;
        }
        // The upper wing's corner is dark further in.
        let corner = if under {
            0.0
        } else {
            0.20 * ramp(0.42, 0.10, at)
        };
        if out > margin - corner - 0.001 {
            return piece.tip;
        }
        let light = ramp(0.05, 0.55, out);
        let vein = if column.is_multiple_of(4) { 0.80 } else { 1.0 };
        let lit = if name == "morpho" {
            piece.colour.lerp(
                Vec3::new(0.35, 0.85, 1.0),
                0.55 * ramp(0.25, 0.65, out) * (0.6 + 0.4 * (at * 9.0).det_sin()),
            )
        } else {
            piece.colour.lerp(
                Vec3::new(1.0, 0.72, 0.22),
                0.40 * ramp(0.45, 0.8, out) * if under { 1.0 } else { 0.7 },
            )
        };
        piece.tip.lerp(lit, 0.35 + 0.65 * light) * vein
    };
    let finish = match name {
        "morpho" => Finish::dull(0.30),
        "moth" => Finish::FEATHER,
        _ => Finish::dull(0.58),
    };
    let mesh = sheet([rows.len(), columns], |row, column| {
        (sail.at(across(column), rows[row]), colour(row, column))
    });
    pair.flat(mesh, finish, false, shares);

    let dark = if moth { piece.tip * 0.8 } else { piece.tip };
    for vein in 1..sail.veins {
        let at = across(vein * 4);
        let line: Vec<[f32; 2]> = (0..=3)
            .map(|step| [at, 0.05 + 0.93 * step as f32 / 3.0])
            .collect();
        let wide = if moth { [0.010, 0.004] } else { [0.014, 0.011] };
        pair.flat(sail.vein(&line, wide, [dark; 2]), finish, false, shares);
    }
    if moth {
        // One great eye on each wing.
        let [at, out] = if under { [0.45, 0.67] } else { [0.36, 0.66] };
        let wide = (if under { 0.120 } else { 0.090 }) * piece.grown(Slider::Detail, 1.0, 0.18);
        for (ring, (share, tone)) in [
            (1.0, piece.tip * 0.55),
            (0.80, Vec3::new(0.88, 0.62, 0.30)),
            (0.58, piece.tip * 0.30),
            (0.22, pale),
        ]
        .into_iter()
        .enumerate()
        {
            let lift = 0.0030 + 0.0012 * ring as f32;
            pair.flat(
                sail.spot(at, out, [wide * share, wide * share * 0.86], lift, tone),
                finish,
                false,
                shares,
            );
        }
        return;
    }
    let middle = 0.5 + margin * 0.5;
    for column in (2..columns).step_by(4) {
        let wide = 0.016 + 0.004 * chance(column);
        pair.flat(
            sail.spot(
                across(column),
                middle + 0.022,
                [wide, wide * 0.8],
                0.003,
                pale,
            ),
            finish,
            false,
            shares,
        );
        let half = across(1);
        if !under && across(column) < 0.45 {
            let inner = margin - 0.10;
            let mark = piece.colour.lerp(pale, 0.7);
            pair.flat(
                sail.spot(
                    across(column) + half * 0.2,
                    inner,
                    [0.030, 0.014],
                    0.003,
                    mark,
                ),
                finish,
                false,
                shares,
            );
        }
    }
}
