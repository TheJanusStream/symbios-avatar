//! Somebody small who comes along: a wisp, a bat, a book that reads itself.
//! They hover beside the shoulder and look where their person looks.

use glam::{Vec2, Vec3};

use super::aura::rune;
use super::make::{horn, mirrored, plate, ramp, sheet, turned};
use super::seat::Body;
use super::{Finish, Grown, Hold, Maker, Piece};
use crate::det::DetMath;
use crate::extras::{Kind, Slider, Style};
use crate::mesh::PolyMesh;
use crate::rig::{Moving, Role};

const SLIDERS: &[(Slider, &str)] = &[
    (Slider::Size, "Size"),
    (Slider::Place, "Height"),
    (Slider::Spread, "Distance"),
    (Slider::Lean, "Further forward"),
    (Slider::Twist, "Liveliness"),
    (Slider::Curve, "Other shoulder"),
];

const fn style(
    name: &'static str,
    label: &'static str,
    [colour, tip]: [[f32; 3]; 2],
    glow: f32,
) -> Style {
    Style {
        name,
        label,
        colour,
        tip,
        glow,
        sliders: SLIDERS,
    }
}

pub(super) const MAKER: Maker = Maker {
    kind: Kind {
        name: "familiar",
        label: "Familiars",
        group: "Body",
        styles: &[
            style("wisp", "Wisp", [[0.30, 0.66, 1.0], [0.90, 1.0, 1.0]], 1.0),
            style("bat", "Bat", [[0.20, 0.14, 0.20], [0.46, 0.24, 0.32]], 0.0),
            style(
                "book",
                "Spell book",
                [[0.34, 0.10, 0.12], [0.55, 0.85, 1.0]],
                0.9,
            ),
        ],
    },
    grow,
};

/// The joint it keeps beside.
const UPPER_CHEST: usize = 7;

fn grow(piece: &Piece, body: &mut Body, grown: &mut Grown) {
    let unit = body.scale;
    let size = unit * piece.grown(Slider::Size, 1.0, 0.28);
    let side = if piece.extra.curve > 0.5 { -1.0 } else { 1.0 };
    let live = (1.0 + 0.30 * piece.extra.twist).max(0.1);
    let chest = body.joint(UPPER_CHEST);
    let at = Vec3::new(
        side * piece.grown(Slider::Spread, 0.36, 0.14).max(0.27) * unit,
        chest.y + (0.34 + 0.06 * piece.extra.place) * unit,
        (0.05 + 0.08 * piece.extra.lean) * unit,
    );
    // It swings on long arms nobody sees: up and down, and to and fro.
    let Some(bob) = body.attach(UPPER_CHEST, at + Vec3::X * 0.6 * unit, Role::Helper) else {
        return;
    };
    let Some(joint) = body.attach(bob, at, Role::Helper) else {
        return;
    };
    let moving = &mut grown.moving;
    moving.push(Moving::swinging(bob, Vec3::Z, 0.33 * live, 0.045, 0.0));
    moving.push(Moving::swinging(bob, Vec3::Y, 0.21 * live, 0.040, 0.3));
    moving.push(Moving::swinging(joint, Vec3::Z, 0.33 * live, 0.10, 0.25));
    let hold = Hold::Joint(joint);
    match piece.style.name {
        "bat" => bat(piece, body, grown, joint, at, size, live),
        "book" => book(piece, body, grown, joint, at, size, live),
        _ => wisp(piece, grown, &hold, at, size),
    }
}

/// A drop of light with a face.
fn wisp(piece: &Piece, grown: &mut Grown, hold: &Hold, at: Vec3, size: f32) {
    let wide = 0.046 * size;
    let glow = Finish::dull(0.4).lit(piece.colour.lerp(piece.tip, 0.55), piece.glow);
    let halo = Finish::dull(0.4).lit(piece.colour, piece.glow * 0.7);
    let path = |lift: f32| -> Vec<Vec3> {
        [
            [0.0, -1.0, 0.0],
            [0.0, -0.80, 0.0],
            [0.0, -0.30, 0.0],
            [0.0, 0.30, -0.02],
            [0.04, 0.95, -0.12],
            [0.16, 1.60, -0.34],
            [0.10, 2.25, -0.66],
            [-0.10, 2.85, -0.80],
        ]
        .map(|[x, y, z]: [f32; 3]| at + Vec3::new(x, y * lift, z) * wide)
        .to_vec()
    };
    let round = [0.10, 0.62, 0.98, 0.96, 0.66, 0.36, 0.15, 0.0];
    let radius = |on: f32| {
        let place = on * 7.0;
        let from = (place as usize).min(6);
        round[from] + (round[from + 1] - round[from]) * (place - from as f32)
    };
    grown.add(
        horn(
            &path(1.0),
            10,
            |on| wide * radius(on),
            |_, _| 0.0,
            |on, _| piece.tip.lerp(piece.colour, ramp(0.25, 0.9, on)),
        ),
        glow,
        hold,
    );
    grown.add_veil(
        horn(
            &path(1.12),
            10,
            |on| wide * 1.42 * radius(on),
            |_, _| 0.0,
            |_, _| piece.colour,
        ),
        halo,
        hold,
    );
    for side in [1.0f32, -1.0] {
        let eye = at + Vec3::new(side * 0.34, 0.08, 1.36) * wide;
        let out = Vec3::new(side * 0.22, 0.0, 1.0).normalize();
        let mut mesh = turned(
            eye,
            out,
            8,
            &[
                (0.0, 0.15 * wide, Vec3::ONE),
                (0.05 * wide, 0.10 * wide, Vec3::ONE),
            ],
        );
        for point in &mut mesh.positions {
            point.y = eye.y + (point.y - eye.y) * 1.8;
        }
        mesh.paint(Vec3::new(0.02, 0.03, 0.07));
        grown.add(mesh, Finish::dull(0.2), hold);
    }
    // Two little hands of light.
    for side in [1.0f32, -1.0] {
        let from = at + Vec3::new(side * 0.95, -0.25, 0.30) * wide;
        let to = Vec3::new(side * 0.85, 0.35, 0.10) * wide;
        grown.add(
            horn(
                &[from, from + to * 0.5, from + to],
                6,
                |on| 0.24 * wide * (1.0 - on * on).max(0.0),
                |_, _| 0.0,
                |on, _| piece.tip.lerp(piece.colour, on),
            ),
            glow,
            hold,
        );
    }
}

fn ball(at: Vec3, reach: Vec3, sides: usize, tone: impl Fn(f32) -> Vec3) -> PolyMesh {
    let rows: Vec<(f32, f32, Vec3)> = (0..=6)
        .map(|row| {
            let polar = std::f32::consts::PI * row as f32 / 6.0;
            (-polar.det_cos(), polar.det_sin(), tone(row as f32 / 6.0))
        })
        .collect();
    let mut mesh = turned(Vec3::ZERO, Vec3::Y, sides, &rows);
    for point in &mut mesh.positions {
        *point = at + *point * reach;
    }
    let normals = mesh
        .positions
        .iter()
        .map(|&point| ((point - at) / (reach * reach)).normalize_or(Vec3::Y))
        .collect();
    mesh.set_normals(normals);
    mesh
}

/// A round bat, mostly ears and eyes.
fn bat(
    piece: &Piece,
    body: &mut Body,
    grown: &mut Grown,
    joint: usize,
    at: Vec3,
    size: f32,
    live: f32,
) {
    let hold = Hold::Joint(joint);
    let wide = 0.043 * size;
    let coat = Finish::FEATHER;
    grown.add(
        ball(at, Vec3::new(1.0, 0.94, 0.90) * wide, 12, |up| {
            piece.colour * (0.80 + 0.45 * up)
        }),
        coat,
        &hold,
    );
    // A paler bib, a nose, and two teeth.
    grown.add(
        ball(
            at + Vec3::new(0.0, -0.36, 0.34) * wide,
            Vec3::splat(0.62 * wide),
            8,
            |_| piece.colour.lerp(Vec3::splat(0.6), 0.35),
        ),
        coat,
        &hold,
    );
    grown.add(
        ball(
            at + Vec3::new(0.0, 0.02, 0.90) * wide,
            Vec3::splat(0.10 * wide),
            6,
            |_| piece.tip * 0.6,
        ),
        Finish::dull(0.3),
        &hold,
    );
    for side in [1.0f32, -1.0] {
        let eye = at + Vec3::new(side * 0.40, 0.22, 0.70) * wide;
        grown.add(
            ball(eye, Vec3::splat(0.26 * wide), 8, |_| {
                Vec3::new(0.95, 0.72, 0.18)
            }),
            Finish::GEM.lit(Vec3::new(0.95, 0.62, 0.10), piece.glow),
            &hold,
        );
        grown.add(
            ball(
                eye + Vec3::new(side * 0.02, 0.0, 0.14) * wide,
                Vec3::new(0.10, 0.17, 0.15) * wide,
                6,
                |_| Vec3::splat(0.02),
            ),
            Finish::GEM,
            &hold,
        );
        let tooth = at + Vec3::new(side * 0.14, -0.14, 0.88) * wide;
        grown.add(
            horn(
                &[
                    tooth,
                    tooth - Vec3::Y * 0.11 * wide,
                    tooth - Vec3::Y * 0.22 * wide,
                ],
                4,
                |on| 0.055 * wide * (1.0 - on),
                |_, _| 0.0,
                |_, _| Vec3::splat(0.95),
            ),
            Finish::dull(0.2),
            &hold,
        );
    }
    let ear = |inside: bool| {
        let (share, front) = if inside { (0.66, 0.10) } else { (1.0, 0.0) };
        let root = at + Vec3::new(0.52, 0.66, 0.05 + front) * wide;
        let ahead = Vec3::new(0.42, 1.0, 0.0).normalize();
        let side = ahead.cross(Vec3::Z);
        let back = |lift: f32| {
            sheet([4, 3], move |row, column| {
                let on = [0.0, 0.40, 0.75, 1.0][row];
                let half = [0.36, 0.42, 0.24, 0.0][row] * share;
                let across = column as f32 - 1.0;
                let deep = lift - 0.16 * (1.0 - across.abs()) * (1.0 - on);
                (
                    root + (ahead * 1.15 * share * on - side * across * half + Vec3::Z * deep)
                        * wide,
                    if inside {
                        piece.tip
                    } else {
                        piece.colour * 0.9
                    },
                )
            })
        };
        if inside {
            vec![back(0.0)]
        } else {
            vec![back(0.0), back(-0.03)]
        }
    };
    for inside in [false, true] {
        for (layer, mesh) in ear(inside).into_iter().enumerate() {
            let mesh = toward(mesh, if layer == 0 { Vec3::Z } else { Vec3::NEG_Z });
            grown.add(swapped(&mesh, at.x), coat, &hold);
            grown.add(mesh, coat, &hold);
        }
    }
    // The wings, each on a joint of its own.
    let tips = [
        [0.0, 0.10],
        [1.05, 0.95],
        [2.30, 0.62],
        [2.75, -0.35],
        [2.05, -0.38],
        [1.62, -0.78],
        [1.10, -0.48],
        [0.55, -0.70],
        [0.0, -0.40],
    ]
    .map(|[x, y]: [f32; 2]| Vec2::new(x, y));
    for side in [1.0f32, -1.0] {
        let root = at + Vec3::new(side * 0.82, 0.16, -0.20) * wide;
        let Some(wing) = body.attach(joint, root, Role::Helper) else {
            return;
        };
        grown.moving.push(Moving::swinging(
            wing,
            Vec3::Z * side,
            2.1 * live,
            0.62,
            0.0,
        ));
        for back in [false, true] {
            let mut mesh = PolyMesh::new();
            let mut colours = Vec::new();
            let hub = Vec2::new(0.62, 0.12);
            let place = |of: Vec2| {
                let bend = 0.10 * of.x * of.x * 0.4;
                root + Vec3::new(side * of.x, of.y, -bend + if back { -0.03 } else { 0.0 }) * wide
            };
            mesh.push_vertex(place(hub));
            colours.push(piece.tip * 0.85);
            for tip in tips {
                mesh.push_vertex(place(tip));
                colours.push(if tip.y < 0.0 { piece.tip } else { piece.colour });
            }
            for step in 0..tips.len() as u32 {
                mesh.push_face([0, 1 + step, 1 + (step + 1) % tips.len() as u32]);
            }
            mesh.set_colours(colours);
            let mesh = toward(mesh, if back { Vec3::NEG_Z } else { Vec3::Z });
            grown.add(mesh, Finish::dull(0.6), &Hold::Joint(wing));
        }
        // Its arm and the fingers in the skin.
        for bone in [&tips[..3], &[tips[1], tips[4]][..], &[tips[1], tips[6]][..]] {
            let path: Vec<Vec3> = if let [from, to] = bone[..] {
                vec![from, from.lerp(to, 0.5), to]
            } else {
                bone.to_vec()
            }
            .into_iter()
            .map(|of| root + Vec3::new(side * of.x, of.y, -0.04 * of.x * of.x - 0.015) * wide)
            .collect();
            grown.add(
                horn(
                    &path,
                    5,
                    |on| 0.075 * wide * (1.0 - 0.7 * on),
                    |_, _| 0.0,
                    |_, _| piece.colour * 1.1,
                ),
                coat,
                &Hold::Joint(wing),
            );
        }
    }
}

/// The same sheet with its faces turned toward `way` on the whole.
fn toward(mut mesh: PolyMesh, way: Vec3) -> PolyMesh {
    let sum: f32 = mesh
        .triangulated()
        .iter()
        .map(|face| {
            let [a, b, c] = face.map(|at| mesh.positions[at as usize]);
            (b - a).cross(c - a).dot(way)
        })
        .sum();
    if sum < 0.0 {
        mesh.faces.iter_mut().for_each(|face| face.reverse());
    }
    mesh
}

/// An open book, its runes risen off the page.
fn book(
    piece: &Piece,
    body: &mut Body,
    grown: &mut Grown,
    joint: usize,
    at: Vec3,
    size: f32,
    live: f32,
) {
    let hold = Hold::Joint(joint);
    let (wide, tall) = (0.075 * size, 0.105 * size);
    // It lies open toward its reader: up, and a little back at them.
    let up = Vec3::new(0.0, 0.52, -0.85).normalize();
    let face = Vec3::new(0.0, 0.85, 0.52).normalize();
    let _ = body;
    let lay = |of: Vec3| at + Vec3::X * of.x + up * of.y + face * of.z;
    for side in [1.0f32, -1.0] {
        // The cover, and the block of leaves, arched as they fall open.
        let arch = |x: f32| 0.26 * wide * (x * 2.6).det_sin().max(0.0) + 0.10 * x * wide;
        let cover = plate(
            &[[0.0, -1.06], [1.10, -1.06], [1.10, 1.06], [0.0, 1.06]]
                .map(|[x, y]: [f32; 2]| Vec2::new(x * wide, y * tall * 0.5)),
            0.006 * size,
            0.001 * size,
            |of| lay(Vec3::new(of.x, of.y, of.z - 0.010 * size + 0.16 * of.x)),
            |_, _| piece.colour,
        );
        let cover = if side > 0.0 {
            cover
        } else {
            swapped(&cover, at.x)
        };
        grown.add(cover, Finish::dull(0.45), &hold);
        let page = |x: f32, y: f32, down: f32| {
            lay(Vec3::new(
                x * wide,
                y * tall * 0.5,
                arch(x) + 0.004 * size - down,
            ))
        };
        let leaves = sheet([6, 2], |row, column| {
            let x = row as f32 / 5.0;
            let ink = if row % 2 == 1 { 0.86 } else { 0.96 };
            (
                page(x, column as f32 * 2.0 - 1.0, 0.0),
                Vec3::new(0.93, 0.88, 0.76) * ink,
            )
        });
        let leaves = toward(leaves, face);
        let mut block = leaves;
        for (y, way) in [(-1.0, up * -1.0), (1.0, up)] {
            let edge = sheet([6, 2], |row, column| {
                let x = row as f32 / 5.0;
                let down = if column == 0 {
                    0.0
                } else {
                    arch(x) - 0.13 * x * wide
                };
                (page(x, y, down.max(0.0)), Vec3::new(0.78, 0.72, 0.60))
            });
            block.append(&toward(edge, way));
        }
        let edge = sheet([2, 2], |row, column| {
            (
                page(1.0, row as f32 * 2.0 - 1.0, column as f32 * 0.012 * size),
                Vec3::new(0.78, 0.72, 0.60),
            )
        });
        block.append(&toward(edge, Vec3::X));
        let block = if side > 0.0 {
            block
        } else {
            swapped(&block, at.x)
        };
        grown.add(block, Finish::dull(0.8), &hold);
        // Corners of brass.
        for y in [-1.0f32, 1.0] {
            let corner = lay(Vec3::new(1.06 * wide, y * tall * 0.5, 0.012 * size));
            let mut brass = turned(
                corner - face * 0.012 * size,
                face,
                6,
                &[
                    (0.0, 0.010 * size, Vec3::new(0.86, 0.64, 0.28)),
                    (0.014 * size, 0.008 * size, Vec3::new(0.92, 0.72, 0.34)),
                ],
            );
            if side < 0.0 {
                brass = swapped(&brass, at.x);
            }
            let brass_like = Finish {
                roughness: 0.3,
                ..Finish::STEEL
            };
            grown.add(brass, brass_like, &hold);
        }
    }
    // Runes over it, turning.
    let middle = lay(Vec3::new(0.0, 0.0, 0.085 * size));
    let Some(turning) = body.attach(joint, middle, Role::Helper) else {
        return;
    };
    grown
        .moving
        .push(Moving::turning(turning, face, 0.10 * live));
    let lamp = Finish::dull(0.3).lit(piece.tip, piece.glow);
    let (u, v) = (Vec3::X, face.cross(Vec3::X).normalize_or(up));
    let light = Piece {
        colour: piece.tip,
        ..Piece { ..*piece }
    };
    for step in 0..6 {
        let turn = std::f32::consts::TAU * step as f32 / 6.0;
        let out = u * turn.det_cos() + v * turn.det_sin();
        let sign = rune(
            &light,
            middle + out * 0.048 * size,
            [out, face],
            0.015 * size,
            step,
        );
        grown.add(sign, lamp, &Hold::Joint(turning));
    }
}

/// A piece's image across an upright plane at `x`.
fn swapped(mesh: &PolyMesh, x: f32) -> PolyMesh {
    let mut image = mirrored(mesh);
    for at in &mut image.positions {
        at.x += 2.0 * x;
    }
    image
}
