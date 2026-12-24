//! What stands in a row along the spine, from the neck down to the tail bone.

use glam::Vec3;

use super::make::{blade, chance, crystal, horn, ramp, sheet};
use super::seat::{Body, Seat};
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::{PolyMesh, VertexSkin};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Length, "Height"),
    (Slider::Width, "Thickness"),
    (Slider::Curve, "Swept down"),
    (Slider::Spread, "How far down the back"),
    (Slider::Place, "Tallest part"),
    (Slider::Detail, "How many"),
];

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "spines",
        label: "Spines",
        group: "Back",
        styles: &[
            Style {
                name: "plates",
                label: "Dragon plates",
                colour: [0.13, 0.24, 0.18],
                tip: [0.74, 0.54, 0.26],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "spikes",
                label: "Bone spikes",
                colour: [0.58, 0.44, 0.34],
                tip: [0.92, 0.87, 0.76],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "crystals",
                label: "Crystals",
                colour: [0.32, 0.14, 0.62],
                tip: [0.72, 0.55, 1.0],
                glow: 0.0,
                sliders: SLIDERS,
            },
            Style {
                name: "sail",
                label: "Fin sail",
                colour: [0.10, 0.34, 0.48],
                tip: [0.95, 0.60, 0.24],
                glow: 0.0,
                sliders: SLIDERS,
            },
        ],
    },
    grow,
};

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let name = piece.style.name;
    let size = body.scale * piece.grown(Slider::Size, 1.0, 0.35);
    let high = size * piece.grown(Slider::Length, 0.105, 0.35);
    let thick = piece.grown(Slider::Width, 1.0, 0.30);
    let sweep = piece.moved(Slider::Curve, 0.42, 0.28);
    let plain = match name {
        "sail" => 9.0,
        "crystals" => 8.0,
        _ => 11.0,
    };
    let many = (plain * piece.grown(Slider::Detail, 1.0, 0.18))
        .round()
        .clamp(4.0, 22.0) as usize;
    // Below any collar, down to where a tail would start.
    let top = 1.445;
    let low = (1.03 - 0.10 * piece.extra.spread).clamp(0.99, 1.36);
    let peak = (0.34 - 0.13 * piece.extra.place).clamp(0.0, 1.0);
    let seats: Vec<Seat> = (0..many)
        .map(|at| body.on_spine(top + (low - top) * at as f32 / (many - 1) as f32))
        .collect();
    let gap = (0.445 * body.scale / many as f32) * ((top - low) / 0.445);
    let tall = |share: f32| {
        0.34 + 0.66
            * if share < peak {
                ramp(-0.35, 1.0, share / peak.max(0.01))
            } else {
                ramp(1.55, 0.0, (share - peak) / (1.0 - peak).max(0.01))
            }
    };
    let point = |seat: &Seat| {
        let out = Vec3::new(0.0, seat.out.y * 0.6, seat.out.z).normalize_or(Vec3::NEG_Z);
        (out + Vec3::NEG_Y * sweep).normalize_or(out)
    };
    match name {
        "sail" => sail(piece, grown, &seats, [high * 1.55, thick], tall, point),
        "crystals" => {
            let finish = Finish::GEM.lit(piece.colour.lerp(piece.tip, 0.4), piece.glow);
            for (at, seat) in seats.iter().enumerate() {
                let share = at as f32 / (many - 1) as f32;
                for shard in 0..3 {
                    let own = chance(at * 5 + shard);
                    let aside = [0.0, 1.0, -1.0][shard] * (0.55 + 0.25 * own);
                    let long = high * tall(share) * [1.35, 0.80, 0.70][shard] * (0.8 + 0.4 * own);
                    let ahead = (point(seat) + Vec3::X * aside + Vec3::Y * 0.35 * (own - 0.3))
                        .normalize_or(seat.out);
                    let wide = gap.max(0.016 * size) * [0.31, 0.22, 0.20][shard] * thick;
                    let root = seat.at - ahead * 0.012 * size + Vec3::X * aside * 0.014 * size;
                    let tones = [piece.colour * 0.75, piece.tip * (0.9 + 0.2 * own)];
                    let mesh = crystal(
                        root,
                        ahead,
                        [long + 0.012 * size, wide, 0.62 + 0.15 * own],
                        6,
                        tones,
                    );
                    grown.add(mesh, finish, &Hold::Skin(seat.skin));
                }
            }
        }
        _ => {
            let plates = name == "plates";
            for (at, seat) in seats.iter().enumerate() {
                let share = at as f32 / (many - 1) as f32;
                let long = high * tall(share);
                let ahead = point(seat);
                let mesh = if plates {
                    let wide = (gap * 0.80).max(long * 0.36) * thick.det_powf(0.6);
                    let share_of = wide / long;
                    let widths = [
                        [0.0, share_of * 0.95],
                        [0.26, share_of * 1.0],
                        [0.52, share_of * 0.70],
                        [0.78, share_of * 0.33],
                        [1.0, 0.004],
                    ];
                    let deep = 0.0105 * size * thick;
                    blade(
                        seat.at - ahead * 0.012 * size,
                        ahead,
                        Vec3::Y,
                        long * 1.1,
                        &widths,
                        deep,
                        [piece.colour, piece.tip],
                    )
                } else {
                    let base = 0.0125 * size * thick * (0.7 + 0.3 * tall(share));
                    let path: Vec<Vec3> = (0..=5)
                        .map(|step| {
                            let on = step as f32 / 5.0;
                            let bend = Vec3::NEG_Y * (0.30 + 0.35 * sweep) * on * on * long;
                            seat.at + ahead * (long * on - 0.010 * size) + bend
                        })
                        .collect();
                    horn(
                        &path,
                        7,
                        |on| base * (1.0 - on).det_powf(0.8) * (1.0 + 0.9 * ramp(0.24, 0.0, on)),
                        |on, _| 0.05 * (on * 40.0).det_sin() * ramp(0.7, 0.2, on),
                        |on, _| piece.shade(on * 1.25),
                    )
                };
                grown.add(
                    mesh,
                    Finish::HORN.lit(piece.tip, piece.glow),
                    &Hold::Skin(seat.skin),
                );
            }
        }
    }
}

/// A membrane on a row of rays, its edge drawn in between them.
fn sail(
    piece: &Piece,
    grown: &mut Grown,
    seats: &[Seat],
    [high, thick]: [f32; 2],
    tall: impl Fn(f32) -> f32,
    point: impl Fn(&Seat) -> Vec3,
) {
    const ROWS: usize = 5;
    /// How many columns from one ray to the next.
    const SPAN: usize = 3;
    let last = seats.len() - 1;
    let columns = last * SPAN + 1;
    let ray = |at: usize, on: f32| {
        let long = high * tall(at as f32 / last as f32);
        let ahead = point(&seats[at]);
        seats[at].at + ahead * (long * on - 0.010 * high) + Vec3::NEG_Y * 0.30 * on * on * long
    };
    let mesh = sheet([ROWS, columns], |row, column| {
        let (from, share) = (
            (column / SPAN).min(last - 1),
            (column - (column / SPAN).min(last - 1) * SPAN) as f32 / SPAN as f32,
        );
        let hollow = 4.0 * share * (1.0 - share);
        let on = row as f32 / (ROWS - 1) as f32;
        let end = on * (1.0 - 0.16 * hollow);
        let tone = piece.shade(on * 1.05) * (1.0 - 0.22 * (1.0 - hollow));
        let spot = 1.0 - 0.45 * f32::from(row == 3 && column % SPAN != 0);
        (ray(from, end).lerp(ray(from + 1, end), share), tone * spot)
    });
    let skins: Vec<VertexSkin> = (0..mesh.vertex_count())
        .map(|at| seats[((at % columns) + 1) / SPAN].skin)
        .collect();
    grown.add(
        mesh,
        Finish::dull(0.36).lit(piece.tip, piece.glow),
        &Hold::Each(skins),
    );
    for (at, seat) in seats.iter().enumerate() {
        let path: Vec<Vec3> = (0..=5)
            .map(|step| ray(at, step as f32 / 5.0 * 1.06))
            .collect();
        let base = 0.040 * high * thick * (0.6 + 0.4 * tall(at as f32 / last as f32));
        let mesh: PolyMesh = horn(
            &path,
            5,
            |on| base * (1.0 - 0.85 * on),
            |_, _| 0.0,
            |on, _| piece.shade(on) * 0.62,
        );
        grown.add(mesh, Finish::dull(0.36), &Hold::Skin(seat.skin));
    }
}
