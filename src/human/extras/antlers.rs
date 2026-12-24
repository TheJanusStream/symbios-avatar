//! Antlers: branching beams, a moose's palms, and boughs of a wood that grows
//! out of a head.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::craft::{
    along, bell, blade, bowed, chance, curve, ease, egg, facing, heading, joined, loft, sheet,
    swung,
};
use super::horns::{rooted, stout};
use super::make::mirrored;
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;

const fn sliders(rich: &'static str) -> [(Slider, &'static str); 9] {
    [
        (Slider::Size, "Size"),
        (Slider::Length, "Length of tines"),
        (Slider::Width, "Thickness"),
        (Slider::Curve, "Curve inward"),
        (Slider::Twist, "Twist"),
        (Slider::Spread, "Spread"),
        (Slider::Lean, "Lean forward"),
        (Slider::Place, "Place"),
        (Slider::Detail, rich),
    ]
}

const TINES: &[(Slider, &str)] = &sliders("More tines");
const LEAVES: &[(Slider, &str)] = &sliders("More leaves");
const BLOSSOMS: &[(Slider, &str)] = &sliders("More blossoms");

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    sliders: &'static [(Slider, &'static str)],
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.0,
        sliders,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "antlers",
        label: "Antlers",
        group: "Head",
        styles: &[
            style(
                "stag",
                "Stag",
                [[0.33, 0.23, 0.15], [0.84, 0.76, 0.62]],
                TINES,
            ),
            style(
                "buck",
                "Young buck",
                [[0.42, 0.29, 0.19], [0.80, 0.70, 0.55]],
                TINES,
            ),
            style(
                "moose",
                "Moose",
                [[0.38, 0.27, 0.18], [0.80, 0.69, 0.52]],
                TINES,
            ),
            style(
                "blossom",
                "Blossoming boughs",
                [[0.29, 0.20, 0.16], [0.97, 0.72, 0.79]],
                BLOSSOMS,
            ),
            style(
                "leaves",
                "Leafy boughs",
                [[0.31, 0.22, 0.14], [0.42, 0.58, 0.20]],
                LEAVES,
            ),
        ],
    },
    grow,
};

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A side branch: where along its beam it leaves, which way, how long.
struct Tine {
    from: f32,
    way: Vec3,
    long: f32,
}

const fn tine(from: f32, x: f32, y: f32, z: f32, long: f32) -> Tine {
    Tine {
        from,
        way: v(x, y, z),
        long,
    }
}

const STAG: &[Vec3] = &[
    v(0.0, 0.0, 0.0),
    v(0.026, 0.040, -0.022),
    v(0.068, 0.090, -0.050),
    v(0.110, 0.150, -0.058),
    v(0.130, 0.216, -0.040),
    v(0.120, 0.276, -0.008),
];
/// Side branches are given up from the last.
const STAG_TINES: &[Tine] = &[
    tine(0.07, 0.10, 0.45, 0.95, 0.105),
    tine(0.44, 0.05, 0.60, 0.85, 0.100),
    tine(0.84, 0.75, 0.75, -0.25, 0.080),
    tine(0.66, -0.30, 0.85, 0.65, 0.090),
    tine(0.22, 0.25, 0.60, 0.80, 0.060),
    tine(0.92, -0.45, 0.80, 0.50, 0.046),
    tine(0.75, 0.95, 0.45, -0.10, 0.045),
    tine(0.34, 0.95, 0.30, -0.30, 0.040),
];

const BUCK: &[Vec3] = &[
    v(0.0, 0.0, 0.0),
    v(0.018, 0.036, -0.010),
    v(0.040, 0.078, -0.016),
    v(0.050, 0.122, -0.006),
    v(0.046, 0.160, 0.012),
];
const BUCK_TINES: &[Tine] = &[
    tine(0.42, 0.10, 0.65, 0.75, 0.052),
    tine(0.70, 0.70, 0.75, -0.35, 0.040),
    tine(0.14, 0.05, 0.60, 0.80, 0.030),
    tine(0.84, -0.40, 0.90, 0.30, 0.030),
];

const BOUGH: &[Vec3] = &[
    v(0.0, 0.0, 0.0),
    v(0.022, 0.044, -0.014),
    v(0.064, 0.080, -0.022),
    v(0.090, 0.128, -0.044),
    v(0.136, 0.164, -0.040),
    v(0.158, 0.216, -0.056),
];
const BOUGH_TINES: &[Tine] = &[
    tine(0.30, -0.25, 0.85, 0.55, 0.095),
    tine(0.50, 0.85, 0.30, 0.45, 0.080),
    tine(0.68, -0.40, 0.95, -0.10, 0.092),
    tine(0.16, 0.90, 0.35, 0.10, 0.052),
    tine(0.84, 0.80, 0.20, 0.40, 0.055),
];

/// A beam that bends as the sliders ask, from its seat.
struct Beam {
    path: Vec<Vec3>,
    thick: f32,
    size: f32,
}

fn beam(
    piece: &Piece,
    body: &Body,
    grown: &mut Grown,
    knots: &[Vec3],
    thick: f32,
    steps: usize,
) -> Beam {
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.36);
    let apart = 1.0 + 0.26 * piece.extra.spread;
    let seat = body.on_head(Vec3::new(
        (0.037 + 0.004 * piece.extra.spread).max(0.012),
        0.386 + 0.006 * piece.extra.place,
        0.060 - 0.013 * piece.extra.place,
    ));
    let line: Vec<Vec3> = curve(knots, steps)
        .iter()
        .map(|&at| Vec3::new(at.x * apart, at.y, at.z) * size)
        .collect();
    // A moose's palm lies low: it has less room to turn in than a beam.
    let turn = if piece.style.name == "moose" {
        0.16
    } else {
        0.42
    };
    let line = bowed(
        &line,
        Vec3::Z,
        turn * piece.extra.curve,
        turn * 1.2 * piece.extra.twist,
    );
    let line = bowed(&line, Vec3::X, 0.35 * piece.extra.lean, 0.0);
    let thick = stout(body, &line, size * piece.grown(Slider::Width, thick, 0.32));
    let flip = Vec3::new(-1.0, 1.0, 1.0);
    body.swell(grown, seat.at, seat.out, thick * 3.0, thick * 0.4);
    body.swell(
        grown,
        seat.at * flip,
        seat.out * flip,
        thick * 3.0,
        thick * 0.4,
    );
    Beam {
        path: rooted(&line, (seat.at, seat.out), thick),
        thick,
        size,
    }
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    match piece.style.name {
        "moose" => moose(piece, body, grown),
        "blossom" | "leaves" => bough(piece, body, grown),
        "buck" => deer(piece, body, grown, (BUCK, BUCK_TINES, 2, 0.0098)),
        _ => deer(piece, body, grown, (STAG, STAG_TINES, 5, 0.0138)),
    }
}

/// Bone that carried velvet: beaded and dark low down, worn pale at the ends.
fn bone(piece: &Piece, at: f32, turn: f32, seed: usize) -> Vec3 {
    let grain = chance((turn * 4.0) as usize + (at * 23.0) as usize * 7 + seed);
    piece.shade(ease(0.45, 1.0, at)) * (0.82 + 0.34 * grain * (1.0 - 0.6 * at))
}

fn deer(
    piece: &Piece,
    body: &Body,
    grown: &mut Grown,
    (knots, tines, count, thick): (&[Vec3], &[Tine], usize, f32),
) {
    let beam = beam(piece, body, grown, knots, thick, 13);
    let mut parts = vec![loft(
        &beam.path,
        Vec3::X,
        7,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            // The burr: a knobbly ring just over the skin.
            let knob = 0.7 + 0.6 * chance((turn * 9.0) as usize);
            let burr = 0.55 * bell((at - 0.075) / 0.028) * knob;
            let bead = chance((turn * 7.0) as usize + (at * 40.0) as usize * 5) - 0.5;
            let stand = 1.0 + burr + 0.16 * bead * (1.0 - at);
            Vec2::new(cos, sin) * beam.thick * (1.0 - 0.96 * at).det_powf(0.62) * stand
        },
        |at, turn| bone(piece, at, turn, 0) * (1.0 + 0.25 * bell((at - 0.075) / 0.04)),
    )];
    let count = (count as f32 + piece.extra.detail)
        .round()
        .clamp(0.0, tines.len() as f32);
    let long = beam.size * piece.grown(Slider::Length, 1.0, 0.38);
    for (which, tine) in tines[..count as usize].iter().enumerate() {
        let from = along(&beam.path, tine.from);
        let up = heading(&beam.path, tine.from);
        let own = beam.thick * (1.0 - 0.96 * tine.from).det_powf(0.62) * 0.80;
        parts.push(prong(
            piece,
            from,
            tine.way,
            up,
            [long * tine.long, own],
            which,
            6,
        ));
    }
    let bony = Finish::dull(0.50).lit(piece.tip, piece.glow);
    pair(grown, &joined(parts), bony);
}

/// A tine: out of the beam's middle, then bending up toward the way the beam
/// goes.
fn prong(
    piece: &Piece,
    from: Vec3,
    way: Vec3,
    up: Vec3,
    [long, thick]: [f32; 2],
    which: usize,
    steps: usize,
) -> PolyMesh {
    let way = way.normalize_or(Vec3::Y);
    let bend = (up + Vec3::Y).normalize_or(Vec3::Y);
    let knots = [
        from,
        from + way * long * 0.36,
        from + way * long * 0.68 + bend * long * 0.09,
        from + way * long * 0.90 + bend * long * 0.30,
    ];
    loft(
        &curve(&knots, steps),
        way.any_orthonormal_vector(),
        if steps > 4 { 6 } else { 5 },
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            // It widens into the beam; on a thin palm its foot tapers instead.
            let foot = if steps > 4 {
                0.92 + 0.40 * bell(at / 0.16)
            } else {
                0.92 - 0.62 * bell(at / 0.12)
            };
            let body = (1.0 - at).max(0.0).det_powf(0.58) * foot;
            Vec2::new(cos, sin) * thick * body
        },
        |at, turn| bone(piece, 0.35 + 0.65 * at, turn, which + 9),
    )
}

fn pair(grown: &mut Grown, mesh: &PolyMesh, finish: Finish) {
    grown.add(mirrored(mesh), finish, &Hold::Joint(HEAD));
    grown.add(mesh.clone(), finish, &Hold::Joint(HEAD));
}

/// A moose's: a short beam that opens into a broad cupped palm with points
/// along its rim.
fn moose(piece: &Piece, body: &Body, grown: &mut Grown) {
    const STEM: &[Vec3] = &[
        v(0.0, 0.0, 0.0),
        v(0.034, 0.016, -0.004),
        v(0.072, 0.026, -0.004),
        v(0.108, 0.050, -0.008),
    ];
    let beam = beam(piece, body, grown, STEM, 0.0135, 7);
    let stem = loft(
        &beam.path,
        Vec3::X,
        7,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let burr = 0.5 * bell((at - 0.13) / 0.05);
            // It flattens into the palm it ends in.
            let flat = Vec2::new(cos * (1.0 - 0.45 * at), sin * (1.0 + 0.35 * at));
            flat * beam.thick * (1.0 - 0.34 * at + burr) * (1.0 - 0.7 * ease(0.86, 1.0, at))
        },
        |at, turn| bone(piece, at * 0.4, turn, 0),
    );
    let hub = beam.path[6];
    // The palm opens round the stem's end: out and up, its hollow upward.
    let up = swung(
        Vec3::new(-0.50, 0.85, 0.14),
        Vec3::Z,
        0.24 * piece.extra.curve,
    );
    let up = up.normalize_or(Vec3::Y);
    let out = heading(&beam.path, 1.0)
        .reject_from(up)
        .normalize_or(Vec3::X);
    let place = |turn: f32, at: f32| {
        let (sin, cos) = sin_cos(turn);
        // Broadest behind, where the oldest points are.
        let broad = 0.076 + 0.046 * bell((turn + 0.75) / 0.95) - 0.012 * bell((turn - 0.35) / 0.22);
        let reach = beam.size * broad * at;
        let lift = beam.size * (0.042 * at * at + 0.010 * at * turn.abs());
        hub + (out * cos - Vec3::Z * sin) * reach + up * lift
    };
    let flat = beam.thick.min(beam.size * 0.017);
    let palm = sheet(
        [9, 4],
        |u, at| place((u - 0.42) * 3.6, at),
        |_, at| flat * (1.0 - 0.60 * at),
        |u, at, face| {
            let vein = chance((u * 9.0).round() as usize * 5 + 1);
            let own = piece.shade(0.75 * ease(0.55, 1.0, at));
            own * (0.82 + 0.34 * vein) * if face { 1.05 } else { 0.85 }
        },
    );
    let points = (6.0 + piece.extra.detail).round().clamp(2.0, 9.0);
    let long = beam.size * piece.grown(Slider::Length, 0.088, 0.36);
    let points = (0..points as usize).map(|which| {
        let turn = ((which as f32 + 0.5) / points - 0.42) * 3.5;
        let from = place(turn, 0.70);
        let way = (place(turn, 1.0) - from).normalize_or(up);
        let own = long * (0.80 + 0.40 * chance(which + 17));
        prong(piece, from, way, up, [own, beam.thick * 0.50], which, 4)
    });
    // Two more reach forward over the brow.
    const BROW: [(f32, Vec3, f32); 2] = [
        (0.62, v(0.05, 0.42, 0.95), 0.070),
        (0.80, v(0.50, 0.40, 0.85), 0.056),
    ];
    let brow = BROW
        .into_iter()
        .enumerate()
        .map(|(which, (from, way, own))| {
            let from = along(&beam.path, from);
            let measure = [beam.size * own + long * 0.2, beam.thick * 0.52];
            prong(piece, from, way, Vec3::Y, measure, which, 5)
        });
    let whole = joined([stem, palm].into_iter().chain(points).chain(brow));
    pair(grown, &whole, Finish::dull(0.52).lit(piece.tip, piece.glow));
}

/// Twigs with blossoms or leaves: crooked wood that grew where antlers would.
fn bough(piece: &Piece, body: &Body, grown: &mut Grown) {
    let beam = beam(piece, body, grown, BOUGH, 0.0098, 10);
    let leafy = piece.style.name == "leaves";
    let twig = |path: &[Vec3], thick: f32, sides: usize, seed: usize| {
        loft(
            path,
            Vec3::X,
            sides,
            |at, turn| {
                let (sin, cos) = sin_cos(turn);
                let knot = 0.16 * (chance((at * 11.0) as usize * 3 + seed) - 0.4);
                let body = (1.0 - 0.80 * at) * (1.0 + knot) + 0.4 * bell(at / 0.07);
                Vec2::new(cos, sin) * thick * body
            },
            |at, turn| {
                let grain = 0.74 + 0.44 * chance((turn * 4.0) as usize * 3 + seed);
                piece.colour.lerp(piece.colour * 1.7 + 0.05, at * 0.5) * grain
            },
        )
    };
    let mut wood = vec![twig(&beam.path, beam.thick, 6, 0)];
    let long = beam.size * piece.grown(Slider::Length, 1.0, 0.38);
    // Where something may sprout: the end of each twig first.
    let mut buds = vec![(along(&beam.path, 1.0), heading(&beam.path, 1.0))];
    let mut later = Vec::new();
    let mut sprout = |path: &[Vec3], at: f32, turn: f32| {
        let ahead = heading(path, at);
        let off = swung(ahead.any_orthonormal_vector(), ahead, turn);
        later.push((along(path, at), (ahead * 0.5 + off).normalize_or(Vec3::Y)));
    };
    for (which, tine) in BOUGH_TINES.iter().enumerate() {
        let from = along(&beam.path, tine.from);
        let way = tine.way.normalize_or(Vec3::Y);
        let side = way.any_orthonormal_vector();
        let reach = long * tine.long;
        let knots = [
            from,
            from + (way * 0.36 + side * 0.07) * reach,
            from + (way * 0.68 - side * 0.05 + Vec3::Y * 0.04) * reach,
            from + (way + Vec3::Y * 0.14) * reach,
        ];
        let path = curve(&knots, 6);
        let thick = beam.thick * (0.70 - 0.35 * tine.from);
        wood.push(twig(&path, thick, 4, which * 17 + 5));
        buds.push((path[6], heading(&path, 1.0)));
        sprout(&path, 0.66, 1.1 + which as f32);
        sprout(&path, 0.40, 3.6 + which as f32);
    }
    for at in [0.88, 0.58, 0.40] {
        sprout(&beam.path, at, at * 31.0);
    }
    buds.extend(later);
    pair(grown, &joined(wood), Finish::dull(0.78));
    let (count, more, dull) = if leafy {
        (15.0, 4.0, 0.42)
    } else {
        (9.0, 3.0, 0.62)
    };
    let count = (count + more * piece.extra.detail).round().max(0.0) as usize;
    let count = count.min(buds.len());
    let sprouts = buds[..count].iter().enumerate().map(|(which, &(at, way))| {
        if leafy {
            leaf(
                piece,
                at,
                way,
                beam.size * (0.040 + 0.016 * chance(which + 60)),
                which,
            )
        } else {
            blossom(
                piece,
                at,
                way,
                beam.size * (0.0170 + 0.006 * chance(which + 40)),
                which,
            )
        }
    });
    let sprouts = joined(sprouts);
    if !sprouts.is_empty() {
        pair(
            grown,
            &sprouts,
            Finish::dull(dull).lit(piece.tip, piece.glow),
        );
    }
}

/// A pointed leaf with a pale rib, drooping a little.
pub(super) fn leaf(piece: &Piece, at: Vec3, way: Vec3, long: f32, which: usize) -> PolyMesh {
    let droop = Vec3::NEG_Y * long * (0.10 + 0.25 * chance(which + 5));
    let knots = [
        at,
        at + way * long * 0.5 - droop * 0.3,
        at + way * long + droop,
    ];
    let across = swung(way.any_orthonormal_vector(), way, chance(which + 80) * TAU);
    let own = piece.tip * (0.78 + 0.45 * chance(which + 21));
    blade(
        &curve(&knots, 4),
        across,
        |at| long * 0.27 * (at * PI * 0.96 + 0.10).det_sin().max(0.02),
        |_| long * 0.022,
        |at, off| own.lerp(piece.tip * 1.25 + 0.08, 0.6 * (1.0 - off.abs())) * (1.0 - 0.18 * at),
    )
}

/// Five round petals about a golden middle.
pub(super) fn blossom(piece: &Piece, at: Vec3, way: Vec3, wide: f32, which: usize) -> PolyMesh {
    let up = (way + Vec3::Z * 0.45).normalize_or(Vec3::Y);
    let stand = facing(up, Vec3::new(chance(which) - 0.5, 0.3, 1.0));
    let heart = piece.tip * Vec3::new(0.86, 0.45, 0.55);
    let petals = (0..5).map(|petal| {
        let turn = (petal as f32 + 0.3 * chance(which * 5 + petal)) / 5.0;
        let (sin, cos) = sin_cos(TAU * turn);
        let (out, side) = (Vec3::new(sin, 0.0, cos), Vec3::new(cos, 0.0, -sin));
        let path = [
            at,
            at + stand * (out * 0.62 + Vec3::Y * 0.22) * wide,
            at + stand * (out * 1.12 + Vec3::Y * 0.30) * wide,
        ];
        blade(
            &path,
            stand * side,
            |along| wide * [0.12, 0.56, 0.34][(along * 2.0).round() as usize],
            |_| wide * 0.045,
            |along, _| heart.lerp(piece.tip * 0.75 + 0.25, ease(0.0, 0.6, along)),
        )
    });
    let heart = at + stand * Vec3::Y * wide * 0.16;
    let middle = egg(heart, stand, Vec3::splat(wide * 0.20), [2, 5], |_| {
        Vec3::new(0.95, 0.74, 0.28)
    });
    joined(petals.chain([middle]))
}
