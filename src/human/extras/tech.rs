//! Worn and built-in machinery: visors, eyepieces, headsets, plates, fins.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::craft::{
    along, chance, creased, curve, ease, egg, facing, hoop, joined, loft, pane, round, sheet,
    turned,
};
use super::make::mirrored;
use super::seat::Body;
use super::skull::{Band, EYES, MIDDLE};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Kind, Slider, Style};
use crate::human::HEAD;
use crate::mesh::PolyMesh;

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
        name: "tech",
        label: "Tech",
        group: "Head",
        styles: &[
            style(
                "visor",
                "Visor",
                [[0.12, 0.13, 0.16], [0.10, 0.85, 1.0]],
                0.70,
                &[
                    (Slider::Size, "Size"),
                    (Slider::Length, "Height"),
                    (Slider::Width, "Thickness of the frame"),
                    (Slider::Curve, "Point over the nose"),
                    (Slider::Spread, "Off the face"),
                    (Slider::Place, "Height on the face"),
                ],
            ),
            style(
                "eyepiece",
                "Eyepiece",
                [[0.42, 0.44, 0.48], [1.0, 0.22, 0.14]],
                0.75,
                &[
                    (Slider::Size, "Size"),
                    (Slider::Length, "Length of the lens"),
                    (Slider::Width, "Thickness"),
                    (Slider::Detail, "More rings"),
                ],
            ),
            style(
                "headset",
                "Headset",
                [[0.90, 0.91, 0.93], [0.15, 0.80, 1.0]],
                0.80,
                &[
                    (Slider::Size, "Size of the cups"),
                    (Slider::Width, "Thickness"),
                    (Slider::Length, "Cat ears on the band"),
                    (Slider::Detail, "Microphone"),
                ],
            ),
            style(
                "plates",
                "Temple plates",
                [[0.55, 0.57, 0.61], [0.20, 0.90, 0.85]],
                0.80,
                &[
                    (Slider::Size, "Size"),
                    (Slider::Width, "Thickness"),
                    (Slider::Place, "Height"),
                    (Slider::Detail, "More lights"),
                ],
            ),
            style(
                "fins",
                "Crest of fins",
                [[0.16, 0.17, 0.22], [1.0, 0.25, 0.60]],
                0.75,
                &[
                    (Slider::Size, "Size"),
                    (Slider::Length, "Height"),
                    (Slider::Width, "Thickness"),
                    (Slider::Curve, "Sweep back"),
                    (Slider::Detail, "More fins"),
                ],
            ),
        ],
    },
    grow,
};

const SHELL: Finish = Finish::dull(0.32);
const METAL: Finish = Finish {
    roughness: 0.30,
    metal: 1.0,
    glow: Vec3::ZERO,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    match piece.style.name {
        "eyepiece" => eyepiece(piece, body, grown),
        "headset" => headset(piece, body, grown),
        "plates" => plates(piece, body, grown),
        "fins" => fins(piece, body, grown),
        _ => visor(piece, body, grown),
    }
}

fn lamp(piece: &Piece) -> Finish {
    Finish::dull(0.25).lit(piece.tip, piece.glow)
}

/// The spot of the head at an angle from the front and a height.
fn spot(body: &Body, turn: f32, height: f32) -> super::seat::Seat {
    let (sin, cos) = sin_cos(turn);
    body.on_ray(Vec3::new(0.0, height, MIDDLE), Vec3::new(sin, 0.0, cos))
}

/// A sheet of tinted light before the eyes in a slim frame, a bright line
/// along its brow, and a pod over each temple that holds it.
fn visor(piece: &Piece, body: &Body, grown: &mut Grown) {
    let head = body.head;
    let hold = Hold::Joint(HEAD);
    let over = 0.004 * piece.extra.place;
    let size = piece.grown(Slider::Size, 1.0, 0.10);
    let off = head * (0.0040 + 0.0030 * piece.extra.spread).max(0.0005);
    let band: Band = body
        .band(EYES + 0.002 + over, EYES + 0.002 + over, off)
        .raised(0.0, size.max(1.0));
    let tall = head * piece.grown(Slider::Length, 0.0205, 0.24) * size;
    let bar = head * piece.grown(Slider::Width, 0.0019, 0.36);
    let reach = 1.40f32;
    let nose = head * (0.0075 + 0.006 * piece.extra.curve);
    // Its lower edge rises over the nose and toward the temples.
    let edge = |turn: f32, v: f32| {
        let side = (turn / reach).abs();
        let slim = 1.0 - 0.62 * ease(0.45, 1.0, side);
        let low = -tall * slim * 0.92 + nose * (1.0 - ease(0.0, 0.26, turn.abs())) * 1.2;
        let high = tall * slim * 0.95 + nose * 0.25 * (1.0 - ease(0.0, 0.9, side));
        let y = low + (high - low) * v;
        let bulge = head * 0.0038 * (1.0 - (v * 2.0 - 1.0) * (v * 2.0 - 1.0));
        band.at(turn, bulge, y)
    };
    let turn = |u: f32| (u * 2.0 - 1.0) * reach;
    let glass = pane(
        [22, 4],
        |u, v| edge(turn(u), 0.02 + 0.96 * v),
        |_, v| piece.tip * (0.30 + 0.50 * v),
    );
    grown.add_veil(
        glass,
        Finish::dull(0.05).lit(piece.tip, piece.glow * 0.16),
        &hold,
    );
    let rail = |v: f32, wide: f32, out: f32| -> Vec<Vec3> {
        (0..=26)
            .map(|step| {
                let turn = turn(step as f32 / 26.0);
                edge(turn, v) + band.out(turn) * out + band.up * wide
            })
            .collect()
    };
    let frame = |path: &[Vec3], thick: Vec2| {
        loft(
            path,
            Vec3::Y,
            5,
            |at, turn| {
                let (sin, cos) = sin_cos(turn);
                Vec2::new(cos * thick.x, sin * thick.y) * (1.0 + 0.5 * (at * 2.0 - 1.0).abs())
            },
            |_, turn| piece.colour * (0.85 + 0.4 * turn.det_cos().max(0.0)),
        )
    };
    let mut parts = vec![
        frame(&rail(1.0, 0.0, 0.0), Vec2::new(bar * 1.7, bar * 1.1)),
        frame(&rail(0.0, 0.0, 0.0), Vec2::new(bar * 0.8, bar * 0.8)),
    ];
    let line = rail(1.0, 0.0, bar * 1.0);
    let bright = loft(
        &line[3..24],
        Vec3::Y,
        4,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            Vec2::new(cos * bar * 0.55, sin * bar * 0.55) * (1.0 - (at * 2.0 - 1.0).abs() * 0.6)
        },
        |_, _| piece.tip,
    );
    // The pods: a slim shell from the glass's end back to over the ear.
    let mut lights = vec![bright];
    let pod: Vec<Vec3> = (0..=7)
        .map(|step| {
            let at = step as f32 / 7.0;
            band.at(reach - 0.10 + 0.62 * at, head * 0.0030, head * 0.004 * at)
        })
        .collect();
    let shell = loft(
        &pod,
        Vec3::Y,
        8,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let body = (at * PI * 0.88 + 0.22).det_sin().max(0.12);
            let flat = |x: f32| x.signum() * x.abs().det_powf(0.65);
            Vec2::new(flat(cos) * tall * 0.44, flat(sin) * head * 0.0072) * body
        },
        |_, turn| piece.colour * (1.05 + 0.30 * turn.det_cos()),
    );
    let light = egg(
        band.at(reach + 0.24, head * 0.0100, head * 0.002),
        facing(band.out(reach + 0.24), Vec3::Y),
        Vec3::new(tall * 0.36, head * 0.0016, head * 0.0024),
        [4, 8],
        |_| piece.tip,
    );
    parts.extend([mirrored(&shell), shell]);
    lights.extend([mirrored(&light), light]);
    grown.add(joined(parts), SHELL, &hold);
    grown.add(joined(lights), lamp(piece), &hold);
}

/// A machine's eye over the left one: a lens in turned rings, held by an arm
/// from a plate behind the temple.
fn eyepiece(piece: &Piece, body: &Body, grown: &mut Grown) {
    let head = body.head;
    let size = head * piece.grown(Slider::Size, 1.0, 0.24);
    let long = size * piece.grown(Slider::Length, 1.0, 0.40);
    let thick = piece.grown(Slider::Width, 1.0, 0.24);
    let hold = Hold::Joint(HEAD);
    // Before the eye, looking where it looks, clear of brow and cheek.
    let eye = body.on_head(Vec3::new(0.0325, EYES - 0.001, 0.118));
    let brow = body.on_head(Vec3::new(0.030, EYES + 0.020, 0.120));
    let cheek = body.on_head(Vec3::new(0.036, EYES - 0.022, 0.110));
    let near = brow.at.z.max(cheek.at.z).max(eye.at.z);
    let way = Vec3::new(0.16, 0.0, 1.0).normalize_or(Vec3::Z);
    let base = Vec3::new(eye.at.x, eye.at.y, near - 0.004 * head);
    let stand = facing(way, Vec3::Y);
    let wide = 0.0205 * size;
    let rings = (2.0 + piece.extra.detail).round().clamp(0.0, 5.0) as usize;
    let mut profile = vec![
        Vec2::new(wide * 1.10, -0.0060 * size),
        Vec2::new(wide * 1.12, 0.0040 * size),
    ];
    let mut tones = vec![0.55, 0.95];
    let mut out = 0.0040 * size;
    for ring in 0..rings {
        let own = wide * (1.02 - 0.085 * ring as f32);
        out += 0.0008 * long;
        profile.push(Vec2::new(own * 0.93, out));
        profile.push(Vec2::new(own * 0.93, out + 0.0012 * long));
        out += 0.0012 * long;
        profile.push(Vec2::new(own, out + 0.0006 * long));
        profile.push(Vec2::new(own, out + 0.0044 * long));
        out += 0.0044 * long;
        tones.extend([0.35, 0.35, 0.9, 1.0]);
    }
    let last = wide * (0.96 - 0.085 * rings as f32);
    profile.extend([
        Vec2::new(last, out + 0.0010 * size),
        Vec2::new(last * 0.84, out + 0.0012 * size),
        Vec2::new(last * 0.78, out - 0.0030 * size),
        Vec2::new(0.0, out - 0.0030 * size),
    ]);
    tones.extend([1.1, 0.8, 0.25, 0.2]);
    let barrel = turned(base, stand, &profile, 22, |station, _| {
        piece.colour * tones[station]
    });
    let glass = egg(
        base + way * (out - 0.0032 * size),
        stand,
        Vec3::new(last * 0.77, 0.0032 * size, last * 0.77),
        [6, 14],
        |at| piece.tip * (0.25 + 0.75 * ease(0.5, 1.0, at.y)),
    );
    // The arm: from the barrel round the temple to a plate over the ear.
    let side = [0.62f32, 0.98, 1.30].map(|turn| {
        let seat = spot(body, turn, EYES + 0.004 + 0.010 * (turn - 0.6));
        seat.at + seat.out * 0.0065 * head
    });
    let from = base + stand * Vec3::new(-wide * 1.05, 0.0, 0.0);
    let from = if (from.x - base.x) > 0.0 {
        from
    } else {
        base + (base - from)
    };
    let path = curve(&[from, side[0].lerp(from, 0.35), side[1], side[2]], 12);
    let arm = loft(
        &path,
        Vec3::Y,
        6,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            Vec2::new(cos * 0.0062, sin * 0.0026) * head * thick * (1.0 + 0.35 * at)
        },
        |_, turn| piece.colour * (0.8 + 0.3 * turn.det_cos()),
    );
    let hinge = spot(body, 1.36, EYES + 0.012);
    let disc = [
        (1.15, -0.6),
        (1.15, 0.30),
        (1.0, 0.45),
        (0.62, 0.46),
        (0.58, 0.32),
        (0.0, 0.32),
    ];
    let disc = disc.map(|(r, y)| Vec2::new(r * 0.0165, y * 0.0125) * head * thick.min(1.6));
    let plate = turned(
        hinge.at,
        facing(hinge.out, Vec3::Y),
        &disc,
        18,
        |station, _| piece.colour * [0.6, 0.95, 1.05, 0.7, 0.4, 0.45][station],
    );
    let light = hoop(
        hinge.at + hinge.out * disc[3].y,
        facing(hinge.out, Vec3::Y),
        18,
        |turn| {
            let (sin, cos) = sin_cos(turn);
            Vec3::new(sin, 0.0, cos) * disc[3].x * 1.22
        },
        |_| round(Vec2::splat(0.0009 * head), 4),
        |_, _| piece.tip,
    );
    let solid = [barrel, arm, plate].map(|part| creased(&part, 0.55));
    grown.add(joined(solid), METAL, &hold);
    grown.add(joined([glass, light]), lamp(piece), &hold);
}

/// Cups over both ears, a padded band over the crown, a microphone.
fn headset(piece: &Piece, body: &Body, grown: &mut Grown) {
    let head = body.head;
    let size = head * piece.grown(Slider::Size, 1.0, 0.20);
    let thick = piece.grown(Slider::Width, 1.0, 0.26);
    let hold = Hold::Joint(HEAD);
    // An ear is under each cup, whatever its size.
    let shaped = body.shaped;
    let template = crate::human::template::Template::get();
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for (point, place) in template.places.iter().enumerate() {
        if place.ear > 0.5 && place.at.x > 0.0 {
            low = low.min(shaped.points[point]);
            high = high.max(shaped.points[point]);
        }
    }
    let skull = spot(body, 1.60, 0.270);
    let middle = (low + high) * 0.5;
    let wide = (0.0335 * size).max((high.y - low.y) * 0.36);
    let deep = (0.021 * size).max((high.x - skull.at.x).min(0.05 * head) * 0.92);
    let base = Vec3::new(skull.at.x - 0.003 * head, middle.y, middle.z);
    let way = Vec3::new(1.0, 0.08, -0.05).normalize_or(Vec3::X);
    let stand = facing(way, Vec3::Y);
    let cup = |stations: &[(f32, f32, f32)], sides: usize| {
        let profile: Vec<Vec2> = stations
            .iter()
            .map(|&(r, y, _)| Vec2::new(r * wide, y * deep))
            .collect();
        // Taller than broad, as an ear is.
        let mut mesh = turned(
            Vec3::ZERO,
            glam::Quat::IDENTITY,
            &profile,
            sides,
            |station, _| Vec3::splat(stations[station].2),
        );
        for at in &mut mesh.positions {
            *at = base + stand * (*at * Vec3::new(0.90, 1.0, 1.12));
        }
        mesh
    };
    let mut pad = cup(
        &[
            (0.70, 0.0, 0.5),
            (0.98, 0.04, 0.8),
            (1.06, 0.22, 1.0),
            (0.98, 0.42, 0.7),
            (0.80, 0.46, 0.5),
        ],
        18,
    );
    pad.set_colours(
        pad.colours
            .iter()
            .map(|tone| *tone * Vec3::new(0.13, 0.13, 0.15))
            .collect(),
    );
    let mut shell = cup(
        &[
            (0.92, 0.42, 0.7),
            (1.02, 0.50, 0.95),
            (1.02, 0.78, 1.0),
            (0.90, 1.04, 1.0),
            (0.66, 1.16, 0.95),
            (0.58, 1.08, 0.5),
            (0.0, 1.08, 0.4),
        ],
        18,
    );
    shell.set_colours(
        shell
            .colours
            .iter()
            .map(|tone| *tone * piece.colour)
            .collect(),
    );
    let shell = creased(&shell, 0.7);
    let light = hoop(
        base + way * deep * 1.12,
        stand,
        20,
        |turn| {
            let (sin, cos) = sin_cos(turn);
            Vec3::new(sin * 0.90, 0.0, cos * 1.12) * wide * 0.70
        },
        |_| round(Vec2::splat(0.0014 * size), 5),
        |_, _| piece.tip,
    );
    // The band: over the skull from cup to cup.
    let from = Vec3::new(0.0, 0.315, MIDDLE);
    let over = |turn: f32| {
        let (sin, cos) = sin_cos(turn);
        let seat = body.on_ray(from, Vec3::new(sin, cos, 0.0));
        Vec3::new(seat.at.x, seat.at.y, base.z * 0.65 + seat.at.z * 0.35)
            + Vec3::new(sin, cos, 0.0) * 0.0066 * head
    };
    let top = base + way * deep * 0.62 + Vec3::Y * wide * 1.0;
    let half: Vec<Vec3> = [0.0, 0.42, 0.84, 1.20]
        .map(over)
        .into_iter()
        .chain([top])
        .collect();
    let line = curve(
        &half
            .iter()
            .rev()
            .chain(
                half[1..]
                    .iter()
                    .map(|at| at * Vec3::new(-1.0, 1.0, 1.0))
                    .collect::<Vec<_>>()
                    .iter(),
            )
            .copied()
            .collect::<Vec<_>>(),
        22,
    );
    let bar = loft(
        &line,
        Vec3::Z,
        6,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let pad = 1.0 - ease(0.10, 0.34, (at - 0.5).abs());
            Vec2::new(cos * (0.0070 + 0.0050 * pad), sin * (0.0032 + 0.0014 * pad)) * head * thick
        },
        |at, turn| {
            let inner = turn > PI + 0.2 && turn < TAU - 0.2;
            let pad = (at - 0.5).abs() < 0.30;
            if inner && pad {
                Vec3::new(0.12, 0.12, 0.14)
            } else {
                piece.colour * 0.94
            }
        },
    );
    let mut solid = vec![mirrored(&shell), shell, bar];
    let soft = joined([mirrored(&pad), pad]);
    let mut lights = vec![mirrored(&light), light];
    // Cat ears on the band, for those who ask.
    if piece.extra.length > 0.0 {
        let tall = head * 0.030 * piece.extra.length.det_powf(0.55);
        let at = over(0.46);
        let up = Vec3::new(0.34, 1.0, 0.0).normalize_or(Vec3::Y);
        let place = |u: f32, v: f32, swell: f32| {
            let half = (1.0 - v).max(0.02) * tall * 0.56 * swell;
            at - up * 0.004 * head
                + up * v * tall * swell.clamp(0.72, 1.0)
                + up.cross(Vec3::Z) * (0.5 - u) * -2.0 * half
        };
        let ear = sheet(
            [4, 3],
            |u, v| place(u, v, 1.0),
            |_, v| head * 0.0068 * (1.0 - 0.5 * v),
            |_, _, _| piece.colour,
        );
        let glow = sheet(
            [4, 3],
            |u, v| place(u, 0.16 + v * 0.72, 0.72),
            |_, v| head * 0.0086 * (1.0 - 0.5 * v),
            |_, _, _| piece.tip,
        );
        solid.extend([mirrored(&ear), ear]);
        lights.extend([mirrored(&glow), glow]);
    }
    if piece.extra.detail > -1.5 {
        // Down from the left cup and round to the corner of the mouth.
        let share = (0.55 + 0.15 * piece.extra.detail).clamp(0.3, 1.0);
        let mouth = body.on_head(Vec3::new(0.030, 0.226, 0.118));
        let cheek = body.on_head(Vec3::new(0.060, 0.234, 0.075));
        let start = base + way * deep * 0.70 - Vec3::Y * wide * 0.75 + Vec3::Z * wide * 0.35;
        let whole = curve(
            &[
                start,
                cheek.at + cheek.out * 0.018 * head,
                mouth.at + mouth.out * 0.016 * head,
            ],
            12,
        );
        let path: Vec<Vec3> = (0..=8)
            .map(|step| along(&whole, share.max(0.45) * step as f32 / 8.0))
            .collect();
        solid.push(super::craft::wire(
            &path,
            0.0017 * head * thick,
            5,
            Vec3::splat(0.16),
        ));
        let end = along(&path, 1.0);
        solid.push(egg(
            end,
            facing(super::craft::heading(&path, 1.0), Vec3::Y),
            Vec3::new(0.0048, 0.0085, 0.0048) * head,
            [5, 8],
            |_| Vec3::splat(0.12),
        ));
        lights.push(egg(
            start,
            stand,
            Vec3::splat(0.0036 * head),
            [4, 7],
            |_| piece.tip,
        ));
    }
    grown.add(joined(solid), Finish::dull(0.24), &hold);
    grown.add(soft, Finish::dull(0.72), &hold);
    grown.add(joined(lights), lamp(piece), &hold);
}

/// Plates let into the sides of the skull, with seams and small lights.
fn plates(piece: &Piece, body: &Body, grown: &mut Grown) {
    let size = piece.grown(Slider::Size, 1.0, 0.20);
    let head = body.head;
    let thick = head * piece.grown(Slider::Width, 0.0034, 0.36);
    let middle = 0.336 + 0.007 * piece.extra.place;
    let hold = Hold::Joint(HEAD);
    // Each: its middle as angle and height off `middle`, half its width and
    // height, and how it slants.
    const EACH: [([f32; 2], [f32; 2], f32); 4] = [
        ([1.12, 0.000], [0.215, 0.0155], 0.010),
        ([1.61, 0.0035], [0.235, 0.0190], 0.004),
        ([1.30, 0.0330], [0.300, 0.0125], 0.012),
        ([0.985, -0.0275], [0.120, 0.0085], 0.012),
    ];
    let place = |turn: f32, y: f32, off: f32| {
        let seat = spot(
            body,
            (1.36 + (turn - 1.36) * size).clamp(0.55, 2.3),
            middle + y * size,
        );
        seat.at + seat.out * off
    };
    let mut parts = Vec::new();
    let mut lights = Vec::new();
    for (which, ([turn, y], [half, tall], slant)) in EACH.into_iter().enumerate() {
        let at = |u: f32, v: f32| {
            let (x, h) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            // Corners cut off, leaning with the brow.
            let cut = 1.0 - 0.22 * ease(0.55, 1.0, h.abs());
            (turn - x * half * cut, y + h * tall - x * slant)
        };
        let edge = |u: f32, v: f32| (u * 2.0 - 1.0).abs().max((v * 2.0 - 1.0).abs());
        parts.push(sheet(
            [6, 4],
            |u, v| {
                let (turn, y) = at(u, v);
                place(
                    turn,
                    y,
                    if edge(u, v) > 0.99 {
                        thick * 0.12
                    } else {
                        thick * 0.78
                    },
                )
            },
            |_, _| thick * 0.5,
            |u, v, _| {
                let own = 0.86 + 0.20 * chance(which + 4);
                piece.colour
                    * own
                    * if edge(u, v) > 0.99 {
                        0.55
                    } else {
                        0.92 + 0.14 * v
                    }
            },
        ));
        // A bright seam along the first ones' lower edges.
        if which < 2 {
            let path: Vec<Vec3> = (0..=5)
                .map(|step| {
                    let (turn, y) = at(0.14 + 0.72 * step as f32 / 5.0, 0.26);
                    place(turn, y, thick * 1.16)
                })
                .collect();
            lights.push(super::craft::wire(&path, 0.0011 * head, 4, piece.tip));
        }
    }
    let count = (3.0 + piece.extra.detail).round().clamp(0.0, 6.0) as usize;
    for which in 0..count {
        let (turn, y) = (1.14 + 0.085 * which as f32, 0.0335 - 0.0024 * which as f32);
        let seat = spot(
            body,
            (1.36 + (turn - 1.36) * size).clamp(0.55, 2.3),
            middle + y * size,
        );
        let at = seat.at + seat.out * thick * 1.02;
        lights.push(egg(
            at,
            facing(seat.out, Vec3::Y),
            Vec3::new(0.0024, 0.0011, 0.0024) * head * size,
            [4, 7],
            |_| piece.tip,
        ));
    }
    let solid = creased(&joined(parts), 0.42);
    let lights = joined(lights);
    grown.add_pair(&solid, METAL, &hold);
    grown.add_pair(&lights, lamp(piece), &hold);
}

/// Blades in a row from the brow to the nape, bright along their edges.
fn fins(piece: &Piece, body: &Body, grown: &mut Grown) {
    let head = body.head;
    let size = piece.grown(Slider::Size, 1.0, 0.30);
    let tall = head * size * piece.grown(Slider::Length, 0.070, 0.38);
    let thick = head * size * piece.grown(Slider::Width, 0.0042, 0.32);
    let count = (7.0 + 1.4 * piece.extra.detail).round().clamp(3.0, 11.0) as usize;
    let sweep = 0.62 + 0.24 * piece.extra.curve;
    let from = Vec3::new(0.0, 0.3182, MIDDLE);
    let seat = |turn: f32| {
        let (sin, cos) = sin_cos(turn);
        body.on_ray(from, Vec3::new(0.0, sin, cos))
    };
    let (mut blades, mut edges) = (Vec::new(), Vec::new());
    let span = 2.55 / count as f32;
    for which in 0..count {
        let at = (which as f32 + 0.5) / count as f32;
        let turn = 0.52 + 2.55 * at;
        let high = tall * (0.42 + 0.58 * (PI * (at * 0.86 + 0.10)).det_sin());
        let (front, back) = (seat(turn - span * 0.46), seat(turn + span * 0.58));
        let base = |u: f32| {
            front.at.lerp(back.at, u)
                + front.out.lerp(back.out, u) * 0.002 * head * (4.0 * u * (1.0 - u) - 0.6)
        };
        let out = front.out.lerp(back.out, 0.5).normalize_or(Vec3::Y);
        let behind = (back.at - front.at).normalize_or(Vec3::NEG_Z);
        let place = |u: f32, v: f32| {
            let slim = 1.0 - 0.72 * v;
            base(0.10 * v + u * slim) + out * high * v + behind * high * sweep * v * v
        };
        blades.push(sheet(
            [3, 4],
            place,
            |u, v| {
                let lens = 1.0 - (u * 2.0 - 1.0).abs() * 0.7;
                thick * 2.0 * lens * (1.0 - 0.62 * v)
            },
            |u, v, _| piece.colour * (0.80 + 0.35 * v + 0.15 * u),
        ));
        let rim: Vec<Vec3> = (0..=5)
            .map(|step| place(0.0, 0.10 + 0.90 * step as f32 / 5.0) - behind * 0.0008 * head)
            .collect();
        edges.push(loft(
            &rim,
            Vec3::X,
            4,
            |at, turn| {
                let (sin, cos) = sin_cos(turn);
                Vec2::new(cos, sin) * thick * (0.52 - 0.22 * at)
            },
            |_, _| piece.tip,
        ));
    }
    let hold = Hold::Joint(HEAD);
    grown.add(joined(blades), SHELL, &hold);
    let edges: PolyMesh = joined(edges);
    grown.add(edges, lamp(piece), &hold);
}
