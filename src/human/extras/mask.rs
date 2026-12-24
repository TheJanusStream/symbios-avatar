//! Masks: half ones for a ball, a fox's, a plague doctor's beak, a respirator.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::craft::{
    bell, creased, curve, ease, egg, facing, hoop, joined, loft, round, sheet, turned,
};
use super::make::mirrored;
use super::seat::Body;
use super::skull::{EYES, MIDDLE};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::human::template::FIRST_LID;
use crate::mesh::PolyMesh;

const HALF: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Height of the wings"),
    (Slider::Width, "Size of the eye holes"),
    (Slider::Curve, "Slant of the eyes"),
    (Slider::Spread, "Off the face"),
];
const FACE: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length of the snout"),
    (Slider::Width, "Size of the eye holes"),
    (Slider::Curve, "Slant of the eyes"),
    (Slider::Spread, "Off the face"),
    (Slider::Detail, "Ears"),
];
const BEAK: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length of the beak"),
    (Slider::Width, "Breadth of the beak"),
    (Slider::Curve, "Hook"),
    (Slider::Spread, "Off the face"),
];
const BREATH: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length of the filters"),
    (Slider::Width, "Breadth of the filters"),
    (Slider::Spread, "Filters apart"),
];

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
        name: "mask",
        label: "Mask",
        group: "Face",
        styles: &[
            style(
                "half",
                "Half mask",
                [[0.12, 0.09, 0.16], [0.95, 0.76, 0.40]],
                0.0,
                HALF,
            ),
            style(
                "fox",
                "Fox mask",
                [[0.94, 0.92, 0.87], [0.74, 0.12, 0.10]],
                0.0,
                FACE,
            ),
            style(
                "plague",
                "Plague doctor",
                [[0.20, 0.15, 0.12], [0.62, 0.48, 0.28]],
                0.0,
                BEAK,
            ),
            style(
                "respirator",
                "Respirator",
                [[0.17, 0.18, 0.20], [0.80, 0.42, 0.10]],
                0.0,
                BREATH,
            ),
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    match piece.style.name {
        "respirator" => respirator(piece, body, grown),
        _ => faced(piece, body, grown),
    }
}

/// The skin of the face at an angle from the front and a height.
fn skin(body: &Body, turn: f32, height: f32) -> super::seat::Seat {
    let (sin, cos) = sin_cos(turn);
    body.on_ray(Vec3::new(0.0, height, MIDDLE), Vec3::new(sin, 0.0, cos))
}

/// The outline of the left half of a mask about its eye, as angles from the
/// front and heights over the eyes, from the middle of the brow outward and
/// round to under the nose; the last leg runs up the midline.
const BALL: [[f32; 2]; 12] = [
    [0.00, 0.034],
    [0.16, 0.037],
    [0.40, 0.040],
    [0.68, 0.046],
    [0.98, 0.046],
    [1.02, 0.028],
    [0.94, 0.004],
    [0.76, -0.018],
    [0.50, -0.028],
    [0.28, -0.024],
    [0.15, -0.030],
    [0.00, -0.030],
];
const VIXEN: [[f32; 2]; 12] = [
    [0.00, 0.066],
    [0.22, 0.070],
    [0.48, 0.068],
    [0.74, 0.056],
    [0.96, 0.036],
    [1.04, 0.006],
    [0.94, -0.022],
    [0.74, -0.042],
    [0.50, -0.056],
    [0.32, -0.054],
    [0.16, -0.053],
    [0.00, -0.054],
];
const WHOLE: [[f32; 2]; 12] = [
    [0.00, 0.072],
    [0.22, 0.073],
    [0.48, 0.068],
    [0.74, 0.056],
    [0.94, 0.036],
    [1.00, 0.006],
    [0.92, -0.026],
    [0.74, -0.052],
    [0.50, -0.071],
    [0.30, -0.078],
    [0.14, -0.080],
    [0.00, -0.080],
];

/// A mask over the eyes and more: each half is laid round its eye hole in
/// rings, out to its own outline and to the midline, where the halves meet.
fn faced(piece: &Piece, body: &Body, grown: &mut Grown) {
    const AROUND: usize = 30;
    const RINGS: usize = 6;
    let extra = piece.extra;
    let name = piece.style.name;
    let head = body.head;
    let size = piece.grown(Slider::Size, 1.0, 0.09);
    let off = head * (0.0042 + 0.0022 * extra.spread).max(0.0012);
    let holes = if name == "plague" {
        1.0
    } else {
        piece.grown(Slider::Width, 1.0, 0.13)
    };
    let slant = if name == "plague" {
        0.0
    } else {
        0.26 + 0.15 * extra.curve
    };
    let long = piece.grown(Slider::Length, 1.0, 0.36);
    let outline: Vec<Vec3> = match name {
        "half" => BALL,
        "fox" => VIXEN,
        _ => WHOLE,
    }
    .iter()
    .map(|&[turn, y]| {
        let wing = if name == "half" && y > 0.02 {
            ease(0.35, 0.95, turn) * 0.018 * (long * 1.4 - 1.0)
        } else {
            0.0
        };
        Vec3::new(turn * size.min(1.35), y * size + wing.max(-0.02), 0.0)
    })
    .collect();
    let eye = Vec2::new(if name == "plague" { 0.355 } else { 0.3182 }, -0.001);
    let rim = curve(&outline, 44);
    // The outline as seen from the eye: the point of it each way.
    let edge = |way: f32| -> Vec2 {
        let (sin, cos) = sin_cos(way);
        let ray = Vec2::new(cos, sin);
        let mut best: Option<f32> = None;
        let scale = 0.105;
        let spot = |at: Vec3| Vec2::new((at.x - eye.x) * scale, at.y - eye.y);
        for pair in rim
            .windows(2)
            .map(|pair| [pair[0], pair[1]])
            .chain([[rim[rim.len() - 1], rim[0]]])
        {
            let (a, b) = (spot(pair[0]), spot(pair[1]));
            let along = b - a;
            let det = ray.perp_dot(along);
            if det.abs() < 1.0e-9 {
                continue;
            }
            let far = a.perp_dot(along) / det;
            let share = a.perp_dot(ray) / det;
            if far > 0.0 && (-0.001..=1.001).contains(&share) {
                best = Some(best.map_or(far, |known| known.max(far)));
            }
        }
        let reach = best.unwrap_or(0.03);
        Vec2::new(eye.x + ray.x * reach / scale, eye.y + ray.y * reach)
    };
    let hole = |way: f32| -> Vec2 {
        let (sin, cos) = sin_cos(way);
        let (x, y) = if name == "plague" {
            (cos * 0.0110, sin * 0.0110)
        } else {
            // An almond, sharper at its outer end.
            (cos * 0.0185, sin * sin.abs().det_powf(0.25) * 0.0088)
        };
        let (s, c) = sin_cos(slant);
        let (x, y) = (x * c - y * s, x * s + y * c);
        Vec2::new(eye.x + x * holes / 0.105, eye.y + y * holes)
    };
    let snout = |turn: f32, y: f32| -> Vec3 {
        // What the mask stands off the face to make a face of its own.
        match name {
            "fox" => {
                let ridge = bell(turn / 0.20);
                let nose = bell((y + 0.040) / 0.024);
                let muzzle = ridge * nose * 0.026 * long;
                Vec3::new(0.0, -0.10 * muzzle, muzzle)
                    + Vec3::Z * 0.004 * bell(turn / 0.5) * ease(-0.08, 0.0, y)
            }
            _ => Vec3::ZERO,
        }
    };
    let mut edges: Vec<Vec2> = (0..AROUND)
        .map(|step| edge(TAU * step as f32 / AROUND as f32))
        .collect();
    // The two corners on the midline are hit exactly, or the halves would part.
    for corner in [outline[0], outline[outline.len() - 1]] {
        let at = Vec2::new(0.0, corner.y);
        let off = |from: &Vec2| Vec2::new((from.x - at.x) * 0.105, from.y - at.y).length();
        let near = (0..AROUND)
            .min_by(|&a, &b| off(&edges[a]).total_cmp(&off(&edges[b])))
            .unwrap_or(0);
        edges[near] = at;
    }
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    let mut flat = Vec::new();
    for ring in 0..=RINGS {
        let share = (ring as f32 / RINGS as f32).det_powf(1.25);
        for (step, &edge) in edges.iter().enumerate() {
            let way = TAU * step as f32 / AROUND as f32;
            let at = hole(way).lerp(edge, share);
            let turn = at.x.max(0.0);
            flat.push((Vec2::new(turn, at.y), ring));
            let seat = skin(body, turn, EYES + at.y);
            // Room for brows that are drawn together under it.
            let knit = 0.0042 * bell((at.y - 0.019) / 0.011) * bell((turn - 0.22) / 0.30);
            let raised = if ring == 0 || ring == RINGS {
                1.35
            } else {
                1.0
            };
            let point =
                seat.at + seat.out * (off * raised + knit * head) + snout(turn, at.y) * head;
            mesh.push_vertex(if turn < 1.0e-3 {
                point * Vec3::new(0.0, 1.0, 1.0)
            } else {
                point
            });
            colours.push(paint(piece, turn, at.y, ring as f32 / RINGS as f32));
        }
    }
    // Round an eye the skin falls into folds: the hole's own edge is evened
    // along itself, its corners' places kept.
    for _ in 0..7 {
        let old: Vec<Vec3> = mesh.positions[..AROUND].to_vec();
        for step in 0..AROUND {
            let beside = (old[(step + 1) % AROUND] + old[(step + AROUND - 1) % AROUND]) * 0.5;
            let own = &mut mesh.positions[step];
            own.z = own.z.max(beside.z - 0.0006 * head);
            own.x += (beside.x - own.x) * 0.40;
            own.y += (beside.y - own.y) * 0.40;
        }
    }
    // The skin under a mask is lumpy; a mask is not. Even it out, its rims and
    // its midline kept.
    for _ in 0..2 {
        let old = mesh.positions.clone();
        for ring in 1..RINGS {
            for step in 0..AROUND {
                let of = |ring: usize, step: usize| old[ring * AROUND + step % AROUND];
                let here = of(ring, step);
                let mean = (of(ring - 1, step)
                    + of(ring + 1, step)
                    + of(ring, step + 1)
                    + of(ring, step + AROUND - 1))
                    * 0.25;
                let to = here.lerp(mean, 0.5);
                // Only ever away from the face.
                mesh.positions[ring * AROUND + step] = Vec3::new(to.x, to.y, to.z.max(here.z));
            }
        }
    }
    // Nor may an eye or its lids look through beside a small hole.
    let globe = body.shaped.joints[FIRST_LID];
    let clear = body.shaped.globe + off + 0.0022 * head;
    for at in &mut mesh.positions {
        let away = *at - globe;
        if away.z > 0.0 && away.length() < clear {
            // Straight forward, so that the holes keep their shape.
            at.z = globe.z + (clear * clear - away.x * away.x - away.y * away.y).sqrt();
        }
    }
    let outer = mesh.vertex_count() as u32;
    // The rims turn in toward the face.
    for ring in [0, RINGS] {
        for step in 0..AROUND {
            let (at, _) = flat[ring * AROUND + step];
            let point = mesh.positions[ring * AROUND + step];
            let seat = skin(body, at.x, EYES + at.y);
            let back = point - seat.out * off * 1.25;
            mesh.push_vertex(if at.x < 1.0e-3 {
                back * Vec3::new(0.0, 1.0, 1.0)
            } else {
                back
            });
            colours.push(piece.colour * 0.45);
        }
    }
    let of = |ring: usize, step: usize| (ring * AROUND + step % AROUND) as u32;
    let middle = |face: &[u32]| {
        face.iter()
            .all(|&at| flat.get(at as usize).is_some_and(|(at, _)| at.x < 1.0e-3))
    };
    for step in 0..AROUND {
        for ring in 0..RINGS {
            mesh.push_face([
                of(ring, step),
                of(ring + 1, step),
                of(ring + 1, step + 1),
                of(ring, step + 1),
            ]);
        }
        let (a, b) = (step as u32, ((step + 1) % AROUND) as u32);
        mesh.push_face([of(0, step), of(0, step + 1), outer + b, outer + a]);
        let rim = [of(RINGS, step + 1), of(RINGS, step)];
        if !middle(&rim) {
            let back = outer + AROUND as u32;
            mesh.push_face([rim[0], rim[1], back + a, back + b]);
        }
    }
    mesh.set_colours(colours);
    let normals = mesh.vertex_normals();
    // The halves are one surface where they meet.
    let normals = normals
        .iter()
        .zip(&mesh.positions)
        .map(|(normal, at)| {
            if at.x.abs() < 1.0e-6 {
                (*normal * Vec3::new(0.0, 1.0, 1.0)).normalize_or(Vec3::Z)
            } else {
                *normal
            }
        })
        .collect();
    mesh.set_normals(normals);
    let hold = Hold::Joint(HEAD);
    let coat = match name {
        "half" => Finish::dull(0.38),
        "fox" => Finish::dull(0.26),
        _ => Finish::dull(0.52),
    };
    grown.add_pair(&mesh, coat.lit(piece.tip, piece.glow), &hold);
    let gold = Finish {
        roughness: 0.28,
        ..Finish::STEEL
    };
    let seam = |ring: usize, thick: f32, from: usize, to: usize| -> PolyMesh {
        let path: Vec<Vec3> = (from..=to)
            .map(|step| mesh.positions[ring * AROUND + step % AROUND])
            .collect();
        super::craft::wire(&path, thick * head, 4, piece.tip)
    };
    match name {
        "half" => {
            // A gold cord round the eyes and along the edge.
            let open: Vec<usize> = (0..AROUND)
                .filter(|&step| flat[RINGS * AROUND + step].0.x > 0.004)
                .collect();
            let start = open
                .iter()
                .copied()
                .find(|&step| !open.contains(&((step + AROUND - 1) % AROUND)))
                .unwrap_or(0);
            let cords = joined([
                seam(0, 0.0012, 0, AROUND),
                seam(
                    RINGS,
                    0.0016,
                    start + AROUND - 1,
                    start + AROUND + open.len(),
                ),
            ]);
            grown.add_pair(&cords, gold, &hold);
        }
        "fox" => fox(piece, body, grown, off),
        _ => plague(piece, body, grown, off, long, eye),
    }
    strap(
        piece,
        body,
        grown,
        off,
        [
            // From under the edge of a small mask as of a large one.
            0.93 * size.min(1.35),
            if name == "half" { 0.010 } else { 0.022 },
        ],
    );
}

/// What a mask is painted with, by the place on the face and how far it is
/// from the eye hole to the edge.
fn paint(piece: &Piece, turn: f32, y: f32, share: f32) -> Vec3 {
    let worn = 0.92 + 0.10 * share;
    match piece.style.name {
        "half" => {
            // A sheen of the second colour that fans out from the eyes.
            let fan = bell((share - 0.52) / 0.20) * ease(0.30, 0.80, turn);
            (piece.colour * worn).lerp(piece.tip, 0.55 * fan)
        }
        "fox" => {
            // Red at the lids and the cheeks, over the brow and on the nose.
            let lid = bell(share / 0.17);
            let brow = bell((turn - 0.18) / 0.07) * bell((y - 0.052) / 0.016);
            let cheek = bell((y + 0.022 + (turn - 0.62) * 0.030) / 0.0055) * ease(0.44, 0.60, turn);
            let nose = bell(turn / 0.055) * bell((y + 0.043) / 0.010);
            let red = lid.max(brow).max(cheek).max(nose).min(1.0);
            (piece.colour * worn).lerp(piece.tip, red)
        }
        _ => piece.colour * (0.78 + 0.35 * bell(share - 0.4)) * worn,
    }
}

/// The band that holds a mask, from its edge round the back of the head.
fn strap(piece: &Piece, body: &Body, grown: &mut Grown, off: f32, [from, over]: [f32; 2]) {
    let head = body.head;
    let path: Vec<Vec3> = (0..=16)
        .map(|step| {
            let turn = from + (PI - from) * 2.0 * step as f32 / 16.0;
            let seat = skin(
                body,
                turn,
                EYES + over + 0.006 * (1.0 - (step as f32 / 8.0 - 1.0).abs()),
            );
            seat.at + seat.out * (off * 0.7).max(0.0028 * head)
        })
        .collect();
    let dark = piece.colour.lerp(piece.tip, 0.5) * 0.42;
    let band = loft(
        &path,
        Vec3::Y,
        4,
        |_, turn| {
            let (sin, cos) = sin_cos(turn);
            Vec2::new(cos * 0.0050, sin * 0.0013) * head
        },
        |_, _| dark,
    );
    grown.add(band, Finish::dull(0.70), &Hold::Joint(HEAD));
}

/// A fox's ears, whiskers' dots and a dark nose.
fn fox(piece: &Piece, body: &Body, grown: &mut Grown, off: f32) {
    let head = body.head;
    let hold = Hold::Joint(HEAD);
    let tall = head * 0.050 * piece.grown(Slider::Detail, 1.0, 0.30);
    let seat = skin(body, 0.50, EYES + 0.062);
    let up = Vec3::new(0.34, 1.0, -0.10).normalize_or(Vec3::Y);
    let stand = facing(up, Vec3::new(0.40, 0.0, 1.0));
    let base = seat.at + seat.out * off * 0.1 - up * 0.007 * head;
    let place = |u: f32, v: f32| {
        let x = u * 2.0 - 1.0;
        let half = (1.0 - v).max(0.0).det_powf(0.85) * 0.40 * tall + 0.0006;
        base + stand * Vec3::new(x * half, v * tall, -0.40 * half * (1.0 - x * x))
    };
    let ear = sheet(
        [4, 5],
        place,
        |_, v| head * (0.0036 - 0.0016 * v),
        |u, v, face| {
            let inner = 1.0 - ease(0.45, 0.80, (u * 2.0 - 1.0).abs().max(v * 0.9));
            if face {
                piece.colour.lerp(piece.tip, inner)
            } else {
                piece.colour * 0.9
            }
        },
    );
    grown.add_pair(&ear, Finish::dull(0.26), &hold);
}

/// The beak and the round glasses of a plague doctor, and the stitches.
fn plague(piece: &Piece, body: &Body, grown: &mut Grown, off: f32, long: f32, eye: Vec2) {
    let head = body.head;
    let size = piece.grown(Slider::Size, 1.0, 0.09);
    let hold = Hold::Joint(HEAD);
    let nose = skin(body, 0.0, EYES - 0.034);
    let bridge = skin(body, 0.0, EYES + 0.004);
    let wide = head * size * piece.grown(Slider::Width, 0.0270, 0.20);
    let reach = head * 0.150 * long;
    let hook = 0.62 + 0.42 * piece.extra.curve;
    let from = Vec3::new(
        0.0,
        (nose.at.y + bridge.at.y) * 0.5 - 0.010 * head,
        bridge.at.z - 0.016 * head,
    );
    let line: Vec<Vec3> = (0..=14)
        .map(|step| {
            let at = step as f32 / 14.0;
            from + Vec3::new(
                0.0,
                -reach * hook * at * at * 0.62 - 0.05 * reach * at,
                reach * (at - 0.10 * hook * at * at),
            )
        })
        .collect();
    let beak = loft(
        &line,
        Vec3::X,
        12,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let slim = (1.0 - at).max(0.0).det_powf(0.62) * (1.0 - 0.10 * at);
            // Higher than broad, with a keel above.
            let keel = 1.0 + 0.16 * bell((turn - 1.5 * PI) / 0.45);
            Vec2::new(cos, sin * 1.32 * keel) * wide * slim
        },
        |at, turn| {
            let grain = 0.90 + 0.16 * bell((turn - 1.5 * PI) / 0.5);
            piece.colour * grain * (1.02 - 0.35 * ease(0.72, 1.0, at))
        },
    );
    let leather = Finish::dull(0.50);
    grown.add(beak, leather, &hold);
    // Bands of brass round it, rivets down its sides.
    let brass = Finish {
        roughness: 0.34,
        ..Finish::STEEL
    };
    let mut metal = Vec::new();
    for at in [0.30f32, 0.93] {
        let slim = (1.0 - at).det_powf(0.62) * (1.0 - 0.10 * at);
        let middle = super::craft::along(&line, at);
        let stand = facing(super::craft::heading(&line, at), Vec3::Y);
        metal.push(hoop(
            middle,
            stand,
            16,
            |turn| {
                let (sin, cos) = sin_cos(turn);
                Vec3::new(sin, 0.0, cos * 1.36) * wide * slim * 1.03
            },
            |_| round(Vec2::new(0.0012, 0.0030) * head, 4),
            |_, _| piece.tip,
        ));
    }
    let mut glasses = Vec::new();
    let lens = skin(body, eye.x, EYES + eye.y);
    let brow = skin(body, eye.x, EYES + eye.y + 0.015);
    let way = (lens.out + Vec3::Z).normalize_or(Vec3::Z);
    let middle =
        lens.at + way * ((brow.at - lens.at).dot(way).max(0.0) + off * 0.9 + 0.0045 * head);
    let stand = facing(way, Vec3::Y);
    let ring = 0.0185 * head;
    let profile = [
        (1.08, -0.45),
        (1.14, 0.10),
        (1.02, 0.34),
        (0.84, 0.32),
        (0.82, 0.10),
    ];
    let profile = profile.map(|(r, y)| Vec2::new(r, y) * ring);
    let rim = turned(middle, stand, &profile, 20, |station, _| {
        piece.tip * [0.6, 1.0, 1.1, 0.9, 0.5][station]
    });
    let rim = creased(&rim, 0.6);
    metal.extend([mirrored(&rim), rim]);
    let glass = egg(
        middle + way * ring * 0.10,
        stand,
        Vec3::new(0.84, 0.16, 0.84) * ring,
        [6, 14],
        |_| Vec3::new(0.05, 0.055, 0.05),
    );
    glasses.extend([mirrored(&glass), glass]);
    grown.add(joined(metal), brass, &hold);
    grown.add(
        joined(glasses),
        Finish::dull(0.05).lit(piece.tip, piece.glow),
        &hold,
    );
}

/// A rubber cup over nose and mouth with a filter on each cheek and a valve.
fn respirator(piece: &Piece, body: &Body, grown: &mut Grown) {
    let head = body.head;
    let size = piece.grown(Slider::Size, 1.0, 0.10);
    let hold = Hold::Joint(HEAD);
    // From the bridge of the nose to under the chin, cheek to cheek.
    let place = |turn: f32, share: f32, off: f32| {
        // `share` runs from the middle out to the rim.
        let (sin, cos) = sin_cos(turn);
        let at = Vec2::new(sin * (0.50 - 0.20 * cos), cos * 0.040) * share * size;
        let seat = skin(body, at.x, 0.2420 + at.y);
        seat.at + seat.out * off * head
    };
    let front = skin(body, 0.0, 0.2684)
        .at
        .z
        .max(skin(body, 0.0, 0.232).at.z);
    let middle = Vec3::new(0.0, skin(body, 0.0, 0.2375).at.y, front + 0.016 * head);
    const AROUND: usize = 28;
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    // Rim on the skin, a soft lip, then the cup rising to the valve.
    for ring in 0..6 {
        for step in 0..AROUND {
            let turn = TAU * step as f32 / AROUND as f32;
            let point = match ring {
                0 => place(turn, 1.0, 0.0002),
                1 => place(turn, 0.985, 0.0062),
                2 => place(turn, 0.90, 0.0074),
                _ => {
                    let share = [0.0, 0.0, 0.0, 0.40, 0.75, 1.0][ring];
                    let (sin, cos) = sin_cos(turn);
                    let to = middle + Vec3::new(sin * 0.0185, cos * 0.0185, 0.0) * head * size;
                    let from = place(turn, 0.88, 0.0080);
                    from.lerp(to, share) + Vec3::Z * 0.010 * head * (PI * share).det_sin()
                }
            };
            mesh.push_vertex(point);
            colours.push(piece.colour * [0.6, 0.85, 0.7, 1.05, 1.15, 1.1][ring]);
        }
    }
    for ring in 0..5 {
        for step in 0..AROUND {
            let of = |ring: usize, step: usize| (ring * AROUND + step % AROUND) as u32;
            mesh.push_face([
                of(ring, step + 1),
                of(ring, step),
                of(ring + 1, step),
                of(ring + 1, step + 1),
            ]);
        }
    }
    mesh.set_colours(colours);
    grown.add(creased(&mesh, 0.75), Finish::dull(0.50), &hold);
    // The valve in the middle.
    let front = facing(Vec3::new(0.0, -0.12, 1.0), Vec3::Y);
    let cap = [
        (1.0, -0.5),
        (1.12, 0.05),
        (1.12, 0.28),
        (0.96, 0.40),
        (0.62, 0.40),
        (0.55, 0.28),
        (0.0, 0.28),
    ];
    let cap = cap.map(|(r, y)| Vec2::new(r, y) * 0.0185 * head * size);
    let valve = turned(middle, front, &cap, 20, |station, round| {
        let slot = if station >= 4 && (round * 10.0 / TAU).fract() > 0.5 {
            0.55
        } else {
            1.0
        };
        piece.colour * [0.8, 1.2, 1.35, 1.3, 1.0, 0.5, 0.5][station] * slot
    });
    let mut hard = vec![creased(&valve, 0.6)];
    // A filter on either side, facing out and forward.
    let spread = 0.020 + 0.0045 * piece.extra.spread;
    let wide = head * size * piece.grown(Slider::Width, 0.0235, 0.22);
    let long = head * size * piece.grown(Slider::Length, 0.0240, 0.42);
    let way = Vec3::new(0.80, -0.16, 0.74).normalize_or(Vec3::X);
    let from = middle + Vec3::new(spread, -0.010, -0.013) * head * size;
    let can = [
        (0.58, -0.25),
        (0.58, 0.18),
        (0.98, 0.26),
        (1.04, 0.36),
        (1.04, 0.86),
        (0.96, 0.98),
        (0.80, 1.0),
        (0.76, 0.93),
        (0.0, 0.93),
    ];
    let can = can.map(|(r, y)| Vec2::new(r * wide, y * long));
    let filter = turned(from, facing(way, Vec3::Y), &can, 20, |station, round| {
        let rib = if (2..5).contains(&station) {
            0.0
        } else {
            0.22 * (round * 8.0).det_sin()
        };
        match station {
            3 | 4 => piece.tip * 0.95,
            7 | 8 => piece.colour * (0.75 + rib),
            _ => piece.colour * (1.15 + rib * 0.3),
        }
    });
    let filter = creased(&filter, 0.6);
    hard.extend([mirrored(&filter), filter]);
    grown.add(
        joined(hard),
        Finish::dull(0.36).lit(piece.tip, piece.glow),
        &hold,
    );
    // Two straps: over the ears and under them.
    let mut straps = Vec::new();
    for (low, high) in [(0.252f32, 0.336f32), (0.216, 0.222)] {
        let path: Vec<Vec3> = (0..=24)
            .map(|step| {
                let at = step as f32 / 24.0;
                let turn = 0.42 + (TAU - 0.84) * at;
                let rise = ease(0.0, 0.34, 0.5 - (at - 0.5).abs());
                let seat = skin(body, turn, low + (high - low) * rise);
                seat.at + seat.out * 0.0042 * head
            })
            .collect();
        straps.push(loft(
            &path,
            Vec3::Y,
            4,
            |_, turn| {
                let (sin, cos) = sin_cos(turn);
                Vec2::new(cos * 0.0062, sin * 0.0013) * head
            },
            |_, _| piece.colour * 0.75,
        ));
    }
    grown.add(joined(straps), Finish::dull(0.72), &hold);
}
