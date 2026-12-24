//! Horns, in pairs on the brow and the crown, and a unicorn's single one.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use super::craft::{
    along, bell, bowed, chance, crystal, curve, ease, faceted, glint, heading, loft, swung,
};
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
        (Slider::Length, "Length"),
        (Slider::Width, "Thickness"),
        (Slider::Curve, "Curl"),
        (Slider::Twist, "Twist"),
        (Slider::Spread, "Apart"),
        (Slider::Lean, "Lean forward"),
        (Slider::Place, "Place"),
        (Slider::Detail, rich),
    ]
}

const RIDGED: &[(Slider, &str)] = &sliders("Ridges");
const MANY: &[(Slider, &str)] = &sliders("More pairs");

const SINGLE: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Bend"),
    (Slider::Twist, "Winding"),
    (Slider::Lean, "Lean forward"),
    (Slider::Place, "Height"),
];

const fn style(name: &'static str, label: &'static str, colour: [f32; 3], tip: [f32; 3]) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow: 0.0,
        sliders: RIDGED,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "horns",
        label: "Horns",
        group: "Head",
        styles: &[
            style("devil", "Devil", [0.13, 0.07, 0.07], [0.62, 0.10, 0.06]),
            style("ram", "Ram", [0.50, 0.39, 0.27], [0.79, 0.69, 0.52]),
            style("goat", "Goat", [0.30, 0.24, 0.20], [0.55, 0.47, 0.38]),
            style("bull", "Bull", [0.83, 0.76, 0.63], [0.12, 0.09, 0.08]),
            Style {
                sliders: MANY,
                ..style("dragon", "Dragon", [0.17, 0.18, 0.20], [0.76, 0.66, 0.47])
            },
            style("spiral", "Spiral", [0.33, 0.22, 0.15], [0.82, 0.73, 0.58]),
            style("oni", "Oni", [0.70, 0.22, 0.13], [0.95, 0.88, 0.72]),
            style("stubs", "Stubs", [0.43, 0.30, 0.21], [0.73, 0.61, 0.46]),
        ],
    },
    grow,
};

pub(super) const UNICORN: Maker = Maker {
    kind: Kind {
        name: "unicorn",
        label: "Unicorn horn",
        group: "Head",
        styles: &[
            Style {
                sliders: SINGLE,
                ..style("pearl", "Pearl", [0.86, 0.68, 0.46], [0.98, 0.96, 0.93])
            },
            Style {
                sliders: SINGLE,
                glow: 0.22,
                ..style("crystal", "Crystal", [0.55, 0.42, 0.86], [0.80, 0.93, 1.0])
            },
        ],
    },
    grow: unicorn,
};

/// How one style of horn is drawn on the left side of the reference head.
struct Design {
    /// Where it grows, and what a step of `Place` adds to that.
    root: Vec3,
    shift: Vec3,
    /// The way its line goes from the root, in metres.
    knots: &'static [Vec3],
    /// Its thickness at the root, and how much of that it is wide and deep.
    thick: f32,
    flat: Vec2,
    /// How soon it thins: below 1 it stays thick for long.
    taper: f32,
    /// How many sides it is drawn with.
    sides: usize,
    /// Its rings, and how far they stand out.
    rings: f32,
    deep: f32,
    /// Which axis `Curl` turns it further about.
    curl: Vec3,
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

const DEVIL: Design = Design {
    root: v(0.036, 0.374, 0.084),
    shift: v(0.0, 0.010, -0.014),
    knots: &[
        v(0.0, 0.0, 0.0),
        v(0.018, 0.026, 0.012),
        v(0.031, 0.060, 0.012),
        v(0.029, 0.096, -0.002),
        v(0.013, 0.124, -0.012),
    ],
    thick: 0.0148,
    flat: Vec2::new(1.0, 0.92),
    taper: 0.74,
    sides: 8,
    rings: 6.0,
    deep: 0.055,
    curl: v(0.15, 0.0, 1.0),
};

const GOAT: Design = Design {
    root: v(0.026, 0.390, 0.062),
    shift: v(0.0, 0.006, -0.014),
    knots: &[
        v(0.0, 0.0, 0.0),
        v(0.012, 0.045, 0.004),
        v(0.030, 0.092, -0.018),
        v(0.051, 0.122, -0.064),
        v(0.073, 0.121, -0.115),
        v(0.094, 0.092, -0.152),
    ],
    thick: 0.0165,
    flat: Vec2::new(0.74, 1.12),
    taper: 0.66,
    sides: 8,
    rings: 10.0,
    deep: 0.10,
    curl: v(-1.0, 0.0, -0.3),
};

const BULL: Design = Design {
    root: v(0.056, 0.374, 0.030),
    shift: v(0.0, 0.004, 0.014),
    knots: &[
        v(0.0, 0.0, 0.0),
        v(0.042, 0.006, 0.006),
        v(0.082, 0.020, 0.022),
        v(0.106, 0.058, 0.040),
        v(0.104, 0.106, 0.048),
    ],
    thick: 0.0205,
    flat: Vec2::new(1.0, 1.0),
    taper: 0.60,
    sides: 8,
    rings: 4.0,
    deep: 0.035,
    curl: v(0.0, 0.0, 1.0),
};

const DRAGON: Design = Design {
    root: v(0.044, 0.378, 0.062),
    shift: v(0.0, 0.004, -0.012),
    knots: &[
        v(0.0, 0.0, 0.0),
        v(0.019, 0.030, -0.018),
        v(0.036, 0.047, -0.062),
        v(0.049, 0.054, -0.112),
        v(0.056, 0.074, -0.158),
        v(0.053, 0.110, -0.190),
    ],
    thick: 0.0175,
    flat: Vec2::new(0.92, 1.08),
    taper: 0.70,
    sides: 8,
    rings: 7.0,
    deep: 0.07,
    curl: v(1.0, 0.0, 0.0),
};

const ONI: Design = Design {
    root: v(0.029, 0.358, 0.100),
    shift: v(0.0, 0.009, -0.007),
    knots: &[
        v(0.0, 0.0, 0.0),
        v(0.006, 0.020, 0.016),
        v(0.010, 0.046, 0.024),
        v(0.010, 0.076, 0.020),
    ],
    thick: 0.0148,
    flat: Vec2::new(1.0, 1.0),
    taper: 0.86,
    sides: 8,
    rings: 3.0,
    deep: 0.08,
    curl: v(-1.0, 0.0, 0.4),
};

const STUBS: Design = Design {
    root: v(0.034, 0.374, 0.086),
    shift: v(0.0, 0.009, -0.012),
    knots: &[
        v(0.0, 0.0, 0.0),
        v(0.004, 0.011, 0.004),
        v(0.007, 0.022, 0.004),
        v(0.009, 0.032, 0.000),
    ],
    thick: 0.0122,
    flat: Vec2::new(1.0, 1.0),
    taper: 0.42,
    sides: 8,
    rings: 3.0,
    deep: 0.06,
    curl: v(-1.0, 0.0, 0.0),
};

/// Where the outlines of a ringed horn lie along it, each with how much it is
/// a ring's crest: rings take the length up to `until`, each rising slowly from
/// its groove and falling off sharply, and the rest runs out smoothly.
fn stations(rings: usize, until: f32, plain: usize) -> Vec<(f32, f32)> {
    let mut all = Vec::with_capacity(rings * 2 + plain + 1);
    for ring in 0..rings {
        let groove = ring as f32 / rings as f32 * until;
        let fade = 1.0 - ease(0.55, 1.15, groove / until);
        all.push((groove, 0.5 - 0.5 * fade));
        all.push((groove + 0.70 * until / rings as f32, 0.5 + 0.5 * fade));
    }
    let from = if rings > 0 { until } else { 0.0 };
    for step in 0..=plain {
        all.push((from + (1.0 - from) * step as f32 / plain as f32, 0.5));
    }
    all
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let design = match piece.style.name {
        "ram" => return ram(piece, body, grown),
        "spiral" => return spiral(piece, body, grown),
        "goat" => GOAT,
        "bull" => BULL,
        "dragon" => DRAGON,
        "oni" => ONI,
        "stubs" => STUBS,
        _ => DEVIL,
    };
    let more = piece.extra.detail;
    let ridges = if piece.style.name == "dragon" {
        0.0
    } else {
        more
    };
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.40);
    let long = size * piece.grown(Slider::Length, 1.0, 0.40);
    let shift = design.shift * piece.extra.place;
    let apart = piece.moved(Slider::Spread, 0.0, 0.0085);
    let place = Vec3::new(
        (design.root.x + apart).max(0.004),
        design.root.y,
        design.root.z,
    ) + shift;
    let knots: Vec<Vec3> = design.knots.iter().map(|&knot| knot * long).collect();
    one(piece, body, grown, &design, (place, &knots), size, ridges);
    if piece.style.name == "dragon" {
        // Smaller ones behind and below, each pair shorter than the last.
        const BEHIND: [(Vec3, f32); 5] = [
            (Vec3::new(0.064, 0.352, 0.030), 0.52),
            (Vec3::new(0.071, 0.330, -0.004), 0.38),
            (Vec3::new(0.020, 0.398, 0.050), 0.34),
            (Vec3::new(0.069, 0.306, -0.026), 0.28),
            (Vec3::new(0.018, 0.402, 0.012), 0.24),
        ];
        let pairs = (2.0 + 1.2 * more).round().clamp(0.0, 5.0) as usize;
        for &(root, share) in &BEHIND[..pairs] {
            let knots: Vec<Vec3> = knots.iter().map(|&knot| knot * share).collect();
            let design = Design {
                sides: 6,
                rings: 3.0,
                deep: 0.05,
                ..DRAGON
            };
            one(
                piece,
                body,
                grown,
                &design,
                (root + shift, &knots),
                size * share * 1.12,
                0.0,
            );
        }
    }
}

/// One pair of horns.
fn one(
    piece: &Piece,
    body: &Body,
    grown: &mut Grown,
    design: &Design,
    (place, knots): (Vec3, &[Vec3]),
    size: f32,
    ridges: f32,
) {
    let seat = body.on_head(place);
    let rings = (design.rings * (1.0 + 0.30 * ridges))
        .round()
        .clamp(0.0, 14.0);
    let line = curve(knots, 40);
    let line = bowed(
        &line,
        design.curl,
        0.55 * piece.extra.curve,
        0.6 * piece.extra.twist,
    );
    let line = bowed(&line, Vec3::X, 0.30 * piece.extra.lean, 0.0);
    let thick = size * piece.grown(Slider::Width, design.thick, 0.32);
    let thick = stout(body, &line, thick);
    let path = rooted(&line, (seat.at, seat.out), thick);
    swell(body, grown, seat.at, seat.out, thick);
    pair(
        piece,
        grown,
        &ridged(piece, &path, thick, design, [rings, ridges]),
    );
}

/// How thick a horn may be: never fatter than its length bears, nor so broad
/// that its foot no longer sits on the round of the head.
pub(super) fn stout(body: &Body, line: &[Vec3], thick: f32) -> f32 {
    let run: f32 = line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    thick.min(run * 0.40).min(0.030 * body.head)
}

/// A line set in the skin: its first part leans in along the way the skin
/// faces, so the whole rim of the root is under it, the deeper the more the
/// line slants.
pub(super) fn rooted(line: &[Vec3], (at, out): (Vec3, Vec3), thick: f32) -> Vec<Vec3> {
    let slant = heading(line, 0.0).cross(out).length();
    let sink = thick * (0.60 + 0.80 * slant);
    let mut run = 0.0;
    line.iter()
        .enumerate()
        .map(|(step, &off)| {
            run += if step > 0 {
                off.distance(line[step - 1])
            } else {
                0.0
            };
            at + off - out * sink * (1.0 - ease(0.0, 3.2, run / thick))
        })
        .collect()
}

/// The skin that rises round a pair of roots.
fn swell(body: &Body, grown: &mut Grown, at: Vec3, out: Vec3, thick: f32) {
    let flip = Vec3::new(-1.0, 1.0, 1.0);
    body.swell(grown, at, out, thick * 2.6, thick * 0.34);
    body.swell(grown, at * flip, out * flip, thick * 2.6, thick * 0.34);
}

/// A horn and its image.
fn pair(piece: &Piece, grown: &mut Grown, mesh: &PolyMesh) {
    let finish = Finish::dull(0.38).lit(piece.tip, piece.glow);
    grown.add(mirrored(mesh), finish, &Hold::Joint(HEAD));
    grown.add(mesh.clone(), finish, &Hold::Joint(HEAD));
}

/// A horn with rings round it that fade toward the tip: dark in the grooves,
/// worn pale on their edges, streaked along its length.
fn ridged(
    piece: &Piece,
    path: &[Vec3],
    thick: f32,
    design: &Design,
    [rings, ridges]: [f32; 2],
) -> PolyMesh {
    let deep = design.deep * (1.0 + 0.45 * ridges).max(0.0);
    let stations = stations(rings as usize, 0.66, 7);
    let points: Vec<Vec3> = stations.iter().map(|&(at, _)| along(path, at)).collect();
    let last = (stations.len() - 1) as f32;
    let station = |share: f32| stations[(share * last).round() as usize];
    loft(
        &points,
        Vec3::X,
        design.sides,
        |share, turn| {
            let (at, crest) = station(share);
            let (sin, cos) = sin_cos(turn);
            let body = (1.0 - at).max(0.0).det_powf(design.taper);
            let foot = 0.34 * bell(at * 11.0);
            let stand = 1.0 + foot + deep * (crest * 2.0 - 1.0);
            Vec2::new(cos * design.flat.x, sin * design.flat.y) * thick * body * stand
        },
        |share, turn| {
            let (at, crest) = station(share);
            let own = piece.shade(ease(0.12, 0.98, at) * 1.05);
            let streak = 0.90 + 0.20 * chance((turn * 5.0) as usize + 3);
            let foot = 1.0 - 0.45 * bell(at * 14.0);
            own * streak * foot * (1.0 + (crest * 2.0 - 1.0) * (deep * 4.0).min(0.45))
        },
    )
}

/// A ram's: a tapering coil beside the ear, going back, down and forward again.
fn ram(piece: &Piece, body: &Body, grown: &mut Grown) {
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.32);
    let long = piece.grown(Slider::Length, 1.0, 0.16);
    let root = Vec3::new(
        (0.050 + 0.006 * piece.extra.spread).max(0.01),
        0.372 + 0.004 * piece.extra.place,
        0.048 + 0.012 * piece.extra.place,
    );
    let seat = body.on_head(root);
    let side = body.on_head(Vec3::new(0.078, 0.325, 0.02)).at.x + 0.004 * body.head;
    let turns = (1.18 + 0.30 * piece.extra.curve).max(0.55);
    let rings = (15.0 + 3.0 * piece.extra.detail).clamp(4.0, 22.0).round() as usize;
    let stations = stations(rings, 0.90, 3);
    let reach = 0.0545 * size * long;
    let thick = (size * piece.grown(Slider::Width, 0.0215, 0.26)).min(reach * 0.46);
    let away = piece.grown(Slider::Twist, 0.050, 0.45) * size + 0.010 * piece.extra.spread;
    // From over the brow backward, down and round to the front.
    let turned = |at: f32| {
        let (sin, cos) = sin_cos(1.02 + at * turns * TAU);
        let wide = reach * (1.0 - 0.58 * at / (1.0 + 0.12 * piece.extra.curve));
        Vec3::new(0.0, sin * wide, cos * wide)
    };
    let from = turned(0.0);
    let lean = 0.22 * piece.extra.lean;
    let path: Vec<Vec3> = stations
        .iter()
        .map(|&(at, _)| {
            let off = swung(turned(at) - from, Vec3::X, lean);
            let clear = ease(0.0, 0.24, at);
            let x = (seat.at.x - thick * 0.9) * (1.0 - clear)
                + (side + thick * 0.55).max(seat.at.x) * clear
                + away * at.det_powf(1.35);
            Vec3::new(
                x,
                seat.at.y - thick * 0.6 * (1.0 - clear) + off.y,
                seat.at.z + off.z,
            )
        })
        .collect();
    swell(body, grown, seat.at, seat.out, thick);
    let deep = 0.085 * (1.0 + 0.3 * piece.extra.detail).max(0.0);
    let last = (stations.len() - 1) as f32;
    let station = |share: f32| stations[(share * last).round() as usize];
    let mesh = loft(
        &path,
        Vec3::X,
        9,
        |share, turn| {
            let (at, crest) = station(share);
            let (sin, cos) = sin_cos(turn);
            let body = (1.0 - at * 0.995).det_powf(0.62) * (1.0 + 0.16 * bell(at * 16.0));
            // Two soft edges run along it, as on a real one.
            let edge = 1.0 + 0.06 * (4.0 * turn + 0.8).det_cos();
            let stand = 1.0 + deep * (crest * 2.0 - 1.0);
            Vec2::new(cos * 0.90, sin * 1.12) * thick * body * stand * edge
        },
        |share, turn| {
            let (at, crest) = station(share);
            let streak = 0.92 + 0.16 * chance((turn * 5.0) as usize);
            let foot = 1.0 - 0.40 * bell(at * 14.0);
            piece.shade(0.25 + 0.75 * at) * streak * foot * (0.62 + 0.54 * crest)
        },
    );
    pair(piece, grown, &mesh);
}

/// A kudu's: a long open corkscrew with a keel that runs round it.
fn spiral(piece: &Piece, body: &Body, grown: &mut Grown) {
    const STEPS: usize = 26;
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.38);
    let long = size * piece.grown(Slider::Length, 0.215, 0.34);
    let seat = body.on_head(Vec3::new(
        piece.moved(Slider::Spread, 0.034, 0.008).max(0.006),
        0.386 + 0.006 * piece.extra.place,
        0.066 - 0.014 * piece.extra.place,
    ));
    let turns = 1.75 + 0.55 * piece.extra.twist;
    let wide = size * (0.0185 + 0.007 * piece.extra.curve).max(0.0);
    let way = Vec3::new(0.46, 0.92, -0.26 + 0.25 * piece.extra.lean).normalize_or(Vec3::Y);
    let u = way.cross(Vec3::Z).normalize_or(Vec3::X);
    let w = way.cross(Vec3::X).normalize_or(Vec3::Z);
    let line: Vec<Vec3> = (0..=STEPS)
        .map(|step| {
            let at = step as f32 / STEPS as f32;
            let (sin, cos) = sin_cos(at * turns * TAU);
            let open = wide * ease(0.0, 0.25, at) * (1.0 - 0.55 * at);
            way * long * at + (u * sin + w * (cos - 1.0)) * open
        })
        .collect();
    let thick = size * piece.grown(Slider::Width, 0.0165, 0.30);
    let thick = stout(body, &line, thick.min(long * 0.22));
    let path = rooted(&line, (seat.at, seat.out), thick);
    swell(body, grown, seat.at, seat.out, thick);
    let ridges = (1.0 + 0.4 * piece.extra.detail).max(0.0);
    // The keel winds with the coil.
    let keel = |at: f32, turn: f32| {
        bell(((turn - at * turns * TAU).rem_euclid(TAU) - std::f32::consts::PI) / 0.75)
    };
    let mesh = loft(
        &path,
        Vec3::X,
        9,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let body = (1.0 - at).max(0.0).det_powf(0.66) * (1.0 + 0.32 * bell(at * 11.0));
            Vec2::new(cos, sin) * thick * body * (1.0 + 0.24 * ridges * keel(at, turn))
        },
        |at, turn| {
            let rough = 0.94 + 0.12 * chance((at * STEPS as f32) as usize * 3 + 1);
            let foot = 1.0 - 0.3 * bell(at / 0.05);
            piece.shade(ease(0.05, 1.0, at)) * (0.86 + 0.34 * keel(at, turn)) * rough * foot
        },
    );
    pair(piece, grown, &mesh);
}

/// A unicorn's: three strands wound into one, from the middle of the brow.
fn unicorn(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    const STEPS: usize = 28;
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.38);
    let long = size * piece.grown(Slider::Length, 0.195, 0.36);
    let thick = size * piece.grown(Slider::Width, 0.0150, 0.30);
    let thick = thick.min(long * 0.22).min(0.030 * body.head);
    // Down only as far as the brows leave room.
    let up = 0.011 * piece.extra.place.max(piece.extra.place * 0.4);
    let seat = body.on_head(Vec3::new(0.0, 0.357 + up, 0.112));
    let lean = piece.extra.lean;
    let way = Vec3::new(0.0, 0.80 - 0.18 * lean, 0.62 + 0.22 * lean).normalize_or(Vec3::Y);
    let line: Vec<Vec3> = (0..=STEPS)
        .map(|step| way * long * step as f32 / STEPS as f32)
        .collect();
    let line = bowed(&line, Vec3::X, -0.45 * piece.extra.curve, 0.0);
    let path = rooted(&line, (seat.at, seat.out), thick);
    let turns = 2.1 + 0.9 * piece.extra.twist;
    body.swell(grown, seat.at, seat.out, thick * 2.6, thick * 0.36);
    // Nine points round it, three to a strand, that wind along with it.
    let groove = |turn: f32| ((turn * 9.0 / TAU).round() as usize).is_multiple_of(3);
    let mesh = loft(
        &path,
        Vec3::X,
        9,
        |at, turn| {
            let (sin, cos) = sin_cos(turn + at * turns * TAU);
            let body = (1.0 - at).max(0.0).det_powf(0.80) * (1.0 + 0.32 * bell(at / 0.045));
            Vec2::new(cos, sin) * thick * body * if groove(turn) { 0.80 } else { 1.03 }
        },
        |at, turn| {
            if groove(turn) {
                piece.shade(at * 0.6) * 0.72
            } else {
                piece.shade(0.55 + at)
            }
        },
    );
    let hold = Hold::Joint(HEAD);
    if piece.style.name != "crystal" {
        grown.add(mesh, Finish::dull(0.24).lit(piece.tip, piece.glow), &hold);
        return;
    }
    let shine = Finish::GEM.lit(piece.colour, piece.glow);
    grown.add(
        faceted(&mesh, |face, _, own| glint(own, face, 0.30)),
        shine,
        &hold,
    );
    // Small ones that broke through beside it.
    const LITTLE: [(f32, f32, f32); 4] = [
        (0.021, 0.352, 0.26),
        (-0.018, 0.362, 0.32),
        (-0.026, 0.348, 0.17),
        (0.011, 0.372, 0.20),
    ];
    for (which, (x, y, share)) in LITTLE.into_iter().enumerate() {
        let spot = body.on_head(Vec3::new(x, y + up, 0.11));
        let lean = (spot.out + way * 0.6).normalize_or(way);
        let measure = [long * share * 0.8, thick * 0.46];
        let little = crystal(spot.at, lean, measure, [piece.colour, piece.tip], which);
        grown.add(little, shine, &hold);
    }
}
