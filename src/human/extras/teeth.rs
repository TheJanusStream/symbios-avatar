//! Teeth that show: over the lips with the mouth shut, and in it when it opens.
//! What hangs from above is the skull's, what stands from below the jaw's.

use glam::{Vec2, Vec3};

use super::craft::{chance, curve, ease, joined, loft};
use super::seat::{Body, Seat};
use super::{Finish, Grown, Hold, Maker, Piece, make};
use crate::det::{DetMath, sin_cos};
use crate::extras::{Kind, Slider, Style};
use crate::human::template::Template;
use crate::human::{HEAD, JAW};
use crate::mesh::PolyMesh;

const fn sliders(rich: &'static str) -> [(Slider, &'static str); 6] {
    [
        (Slider::Size, "Size"),
        (Slider::Length, "Length"),
        (Slider::Width, "Thickness"),
        (Slider::Curve, "Curve"),
        (Slider::Spread, "Apart"),
        (Slider::Detail, rich),
    ]
}

const FANGS: &[(Slider, &str)] = &sliders("More fangs");
const TUSKS: &[(Slider, &str)] = &sliders("More tusks");
const ROW: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Length"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Curve"),
    (Slider::Detail, "More teeth"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    colour: [f32; 3],
    tip: [f32; 3],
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
        name: "teeth",
        label: "Teeth",
        group: "Face",
        styles: &[
            style(
                "fangs",
                "Vampire fangs",
                [0.93, 0.88, 0.77],
                [0.99, 0.98, 0.94],
                FANGS,
            ),
            style(
                "tusks",
                "Orc tusks",
                [0.70, 0.56, 0.36],
                [0.94, 0.88, 0.74],
                TUSKS,
            ),
            style(
                "boar",
                "Boar tusks",
                [0.66, 0.52, 0.33],
                [0.93, 0.87, 0.74],
                TUSKS,
            ),
            style(
                "needles",
                "Needle teeth",
                [0.80, 0.76, 0.64],
                [0.96, 0.95, 0.88],
                ROW,
            ),
            style(
                "sharp",
                "Sharp row",
                [0.86, 0.83, 0.74],
                [0.97, 0.96, 0.92],
                ROW,
            ),
        ],
    },
    grow,
};

/// The height at which the lips of the reference head meet.
const SEAM: f32 = 0.2318;

/// A tooth out of one jaw.
struct Tooth {
    /// How far off the midline of the reference head it stands.
    x: f32,
    long: f32,
    thick: f32,
    /// Upward out of the lower jaw, or downward out of the skull.
    up: bool,
    /// How far its tip goes outward and forward for its length.
    lean: Vec2,
}

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let more = piece.extra.detail.round().clamp(-3.0, 3.0);
    let apart = 0.0016 * piece.extra.spread;
    let mut teeth = Vec::new();
    match piece.style.name {
        "tusks" => {
            for which in 0..(1.0 + (more * 0.5).max(0.0)).round() as usize {
                let share = 1.0 - 0.42 * which as f32;
                teeth.push(Tooth {
                    x: 0.0180 + apart - 0.0085 * which as f32,
                    long: 0.024 * share,
                    thick: 0.0046 * share.max(0.6),
                    up: true,
                    lean: Vec2::new(0.16, 0.10),
                });
            }
        }
        "boar" => {
            for which in 0..(1.0 + (more * 0.5).max(0.0)).round() as usize {
                let share = 1.0 - 0.48 * which as f32;
                teeth.push(Tooth {
                    x: 0.0212 + apart - 0.0080 * which as f32,
                    long: 0.050 * share,
                    thick: 0.0060 * share.max(0.55),
                    up: true,
                    lean: Vec2::new(0.62, 0.42),
                });
            }
        }
        "needles" => {
            let count = (6.0 + more).clamp(3.0, 9.0) as usize;
            for which in 0..count {
                for up in [false, true] {
                    let step = 0.0232 / count as f32;
                    let share = 0.70 + 0.55 * chance(which * 2 + usize::from(up) + 5);
                    teeth.push(Tooth {
                        x: step * (which as f32 + if up { 0.92 } else { 0.42 }),
                        long: 0.0098 * share,
                        thick: 0.0015 + 0.0003 * share,
                        up,
                        lean: Vec2::new(0.04, 0.10),
                    });
                }
            }
        }
        "sharp" => return row(piece, body, grown),
        _ => {
            teeth.push(Tooth {
                x: 0.0128 + apart,
                long: 0.0135,
                thick: 0.0029,
                up: false,
                lean: Vec2::new(-0.02, 0.02),
            });
            for which in 0..more.max(0.0) as usize {
                teeth.push(Tooth {
                    x: 0.0128 + apart + [-0.0048, 0.0044, -0.0090][which],
                    long: [0.0066, 0.0072, 0.0050][which],
                    thick: [0.0020, 0.0022, 0.0018][which],
                    up: false,
                    lean: Vec2::ZERO,
                });
            }
        }
    }
    if piece.style.name == "needles" {
        // Needles are too thin for the lips to hide where they come out, so
        // each goes with the lip it grows behind, however wide the jaw opens.
        for tooth in &teeth {
            let (mesh, lip) = over_lip(piece, body, tooth);
            let other = make::mirrored(&mesh);
            grown.add(other, enamel(piece), &Hold::Skin(lip.mirrored().skin));
            grown.add(mesh, enamel(piece), &Hold::Skin(lip.skin));
        }
        return;
    }
    for (up, joint) in [(false, HEAD), (true, JAW)] {
        let half = joined(
            teeth
                .iter()
                .filter(|tooth| tooth.up == up)
                .map(|tooth| over_lip(piece, body, tooth).0),
        );
        if !half.is_empty() {
            grown.add_pair(&half, enamel(piece), &Hold::Joint(joint));
        }
    }
}

fn enamel(piece: &Piece) -> Finish {
    Finish::dull(0.18).lit(piece.tip, piece.glow)
}

/// A tooth that comes out between the lips and lies over the other one, and
/// the spot of its own lip it comes from under.
fn over_lip(piece: &Piece, body: &Body, tooth: &Tooth) -> (PolyMesh, Seat) {
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.30);
    let long = size * tooth.long * piece.grown(Slider::Length, 1.0, 0.36);
    let thick = size * tooth.thick * piece.grown(Slider::Width, 1.0, 0.28);
    let sign = if tooth.up { 1.0 } else { -1.0 };
    let way = Vec3::new(tooth.x * 14.0, 0.0, 1.0).normalize_or(Vec3::Z);
    let spot = |y: f32| body.on_ray(Vec3::new(tooth.x, y, 0.128) - way * 0.05, way);
    let fine = tooth.thick < 0.0019;
    let own = spot(SEAM - sign * 0.0035);
    let seam = spot(SEAM + sign * if fine { 0.0002 } else { 0.0012 });
    let lip = spot(SEAM + sign * 0.0052);
    let out = Vec3::new(way.x, 0.0, way.z);
    let down = Vec3::Y * sign;
    // Rooted in the gum behind its own lip, out through the parting, over the
    // other lip's fullest part, then on along it.
    let forth = tooth.lean.y + piece.extra.curve * tooth.lean.y.max(0.12);
    let ahead = Vec3::new(tooth.lean.x, sign, forth);
    let knots = [
        own.at - out * (0.0032 * body.head + thick * 1.5) - down * thick * 0.5,
        seam.at - out * thick * if fine { -0.35 } else { 0.95 },
        lip.at + out * thick * 0.62,
        lip.at + out * thick * 0.60 + ahead * long * 0.45,
        lip.at + out * thick * 0.25 + (ahead + down * 0.12) * long * 0.92,
    ];
    let steps = if tooth.long > 0.02 {
        11
    } else if fine {
        6
    } else {
        8
    };
    let sides = if tooth.thick > 0.002 { 7 } else { 4 };
    let mesh = loft(
        &curve(&knots, steps),
        Vec3::X,
        sides,
        |at, turn| {
            let (sin, cos) = sin_cos(turn);
            let body = (1.0 - ease(0.30, 1.0, at) * 0.35) * (1.0 - at).max(0.0).det_powf(0.42);
            // A little flatter from the front than through.
            Vec2::new(cos, sin * 0.92) * thick * body.min(0.92)
        },
        |at, turn| {
            let line = 0.94 + 0.10 * chance((turn * 3.0) as usize + 2);
            let gum = Vec3::new(0.62, 0.30, 0.26);
            gum.lerp(
                piece.shade(ease(0.25, 0.95, at)) * line,
                ease(0.02, 0.15, at),
            )
        },
    );
    (mesh, own)
}

/// A whole row of pointed teeth in both jaws, over the person's own.
fn row(piece: &Piece, body: &Body, grown: &mut Grown) {
    let size = body.head * piece.grown(Slider::Size, 1.0, 0.22);
    let long = size * 0.0098 * piece.grown(Slider::Length, 1.0, 0.30);
    let count = (8.0 + piece.extra.detail.round()).clamp(4.0, 11.0) as usize;
    let template = Template::get();
    for (up, joint) in [(false, HEAD), (true, JAW)] {
        let sign = if up { 1.0 } else { -1.0 };
        let edge = if up { 0.2300 } else { 0.2330 };
        // Along the arch of the reference mouth, carried by the teeth there.
        let place = |turn: f32| {
            let (sin, cos) = sin_cos(turn);
            let at = Vec3::new(0.0300 * sin, edge, 0.0800 + 0.0462 * cos);
            let (mut moved, mut held) = (Vec3::ZERO, 0.0);
            for (point, place) in template.places.iter().enumerate() {
                if place.inside && (template.skin[point][0].joint as usize == JAW) == up {
                    let near = 1.0 / (place.at.distance_squared(at) + 1.0e-5);
                    let near = near * near;
                    moved += (body.shaped.points[point] - place.at) * near;
                    held += near;
                }
            }
            at + moved / f32::max(held, 1.0e-6)
        };
        let step = 1.42 / count as f32;
        let teeth = (0..count).map(|which| {
            let turn = step * (which as f32 + if up { 1.0 } else { 0.5 });
            let root = place(turn);
            let (sin, cos) = sin_cos(turn);
            let out = Vec3::new(sin, 0.0, cos);
            let side = (place(turn + step * 0.5) - place(turn - step * 0.5)) * 0.5;
            let own = long * (0.86 + 0.34 * chance(which + 7)) * (1.0 - 0.30 * turn / 1.42);
            let wide = side.length() * 1.10 * piece.grown(Slider::Width, 1.0, 0.20);
            let lean = out * (0.10 + 0.14 * piece.extra.curve) * own;
            let base = root - Vec3::Y * sign * own * 0.45 + out * 0.0010 * size;
            let path = curve(
                &[
                    base,
                    base + Vec3::Y * sign * own * 0.55 + lean * 0.7,
                    base + Vec3::Y * sign * own * 1.35 + lean,
                ],
                4,
            );
            loft(
                &path,
                side.normalize_or(Vec3::X),
                4,
                |at, turn| {
                    let (sin, cos) = sin_cos(turn);
                    let body = (1.0 - at).max(0.0).det_powf(0.80);
                    Vec2::new(cos * wide, sin * wide * 0.55) * body
                },
                |at, _| piece.shade(ease(0.1, 0.9, at)),
            )
        });
        let half = joined(teeth);
        grown.add_pair(&half, enamel(piece), &Hold::Joint(joint));
    }
}
