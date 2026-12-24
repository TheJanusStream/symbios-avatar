//! Shapes every maker needs.

use glam::{Vec2, Vec3};

use crate::det::DetMath;
use crate::human::template::MIRROR;
use crate::mesh::PolyMesh;
use crate::prim;

/// A horn along a line: round, `radius` thick at each share of its length,
/// closed to a point if it runs out to nothing.
///
/// `relief` says how much further the skin stands at a share of the length and
/// an angle round it, as a share of the radius: flutes, rings, knots. `shade`
/// colours it, by the same two.
#[must_use]
pub(crate) fn horn(
    path: &[Vec3],
    sides: usize,
    radius: impl Fn(f32) -> f32,
    relief: impl Fn(f32, f32) -> f32,
    shade: impl Fn(f32, f32) -> Vec3,
) -> PolyMesh {
    let last = (path.len() - 1) as f32;
    let round = |side: usize| std::f32::consts::TAU * side as f32 / sides as f32;
    let outlines: Vec<Vec<Vec2>> = (0..path.len())
        .map(|at| {
            let along = at as f32 / last;
            (0..sides)
                .map(|side| {
                    let turn = round(side);
                    let reach = radius(along).max(1.0e-5) * (1.0 + relief(along, turn));
                    Vec2::new(turn.det_cos(), turn.det_sin()) * reach
                })
                .collect()
        })
        .collect();
    let across = (path[1] - path[0]).any_orthonormal_vector();
    let mut mesh = prim::sweep_outline(path, &outlines, across);
    // The sweep lays its rings first, in order, and its two caps after them.
    let ringed = path.len() * sides;
    let colours = (0..mesh.vertex_count())
        .map(|at| {
            if at < ringed {
                shade((at / sides) as f32 / last, round(at % sides))
            } else {
                shade(if at == ringed { 0.0 } else { 1.0 }, 0.0)
            }
        })
        .collect();
    mesh.set_colours(colours);
    mesh
}

/// A closed ring round `middle`, lying across `axis`: `radius` wide and
/// `thick` through, both by the angle round it.
#[must_use]
pub(crate) fn ring(
    middle: Vec3,
    axis: Vec3,
    [around, sides]: [usize; 2],
    radius: impl Fn(f32) -> f32,
    thick: impl Fn(f32) -> Vec2,
) -> PolyMesh {
    let axis = axis.normalize_or(Vec3::Y);
    let (u, v) = axis.any_orthonormal_pair();
    let mut mesh = PolyMesh::new();
    for step in 0..around {
        let turn = std::f32::consts::TAU * step as f32 / around as f32;
        let out = u * turn.det_cos() + v * turn.det_sin();
        let (reach, thick) = (radius(turn), thick(turn));
        for side in 0..sides {
            let round = std::f32::consts::TAU * side as f32 / sides as f32;
            mesh.push_vertex(
                middle
                    + out * (reach + thick.x * round.det_cos())
                    + axis * (thick.y * round.det_sin()),
            );
        }
    }
    let at = |step: usize, side: usize| ((step % around) * sides + side % sides) as u32;
    for step in 0..around {
        for side in 0..sides {
            mesh.push_face([
                at(step, side),
                at(step + 1, side),
                at(step + 1, side + 1),
                at(step, side + 1),
            ]);
        }
    }
    mesh
}

/// A piece's image on the other side, its faces turned to look out again.
#[must_use]
pub(crate) fn mirrored(mesh: &PolyMesh) -> PolyMesh {
    let mut image = mesh.clone();
    for at in &mut image.positions {
        *at *= MIRROR;
    }
    for normal in &mut image.normals {
        *normal *= MIRROR;
    }
    for face in &mut image.faces {
        face.reverse();
    }
    image
}

// ---- Shapes the back and body pieces share (wings, tails, plates, machines).

/// A number from `0` to `1` that is always the same for the same `of`: a
/// feather's own shade, a scale's own size.
#[must_use]
pub(crate) fn chance(of: usize) -> f32 {
    let mut mixed = (of as u32).wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    mixed ^= mixed >> 15;
    mixed = mixed.wrapping_mul(0x85EB_CA6B);
    mixed ^= mixed >> 13;
    mixed = mixed.wrapping_mul(0xC2B2_AE35);
    mixed ^= mixed >> 16;
    (mixed & 0xffff) as f32 / 65_535.0
}

/// `0` at `from`, `1` at `to`, and smooth between; either may be the greater.
#[must_use]
pub(crate) fn ramp(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// A smooth curve through `knots`, `steps` points to each stretch.
#[must_use]
pub(crate) fn through(knots: &[Vec3], steps: usize) -> Vec<Vec3> {
    let last = knots.len() - 1;
    let mut path = vec![knots[0]];
    for at in 0..last {
        let [a, b, c, d] = [
            if at > 0 {
                knots[at - 1]
            } else {
                knots[0] * 2.0 - knots[1]
            },
            knots[at],
            knots[at + 1],
            if at + 1 < last {
                knots[at + 2]
            } else {
                knots[last] * 2.0 - knots[last - 1]
            },
        ];
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            path.push(
                (b * 2.0
                    + (c - a) * t
                    + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
                    + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
                    * 0.5,
            );
        }
    }
    path
}

/// An open sheet of `rows` by `columns` points with their colours, facing the
/// side its rows turn counter-clockwise toward its columns. Points of a row
/// that fall together are welded, so a sheet may end in a point.
#[must_use]
pub(crate) fn sheet(
    [rows, columns]: [usize; 2],
    point: impl Fn(usize, usize) -> (Vec3, Vec3),
) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::with_capacity(rows * columns);
    let mut index = vec![0u32; rows * columns];
    for row in 0..rows {
        for column in 0..columns {
            let (at, colour) = point(row, column);
            let known = (0..column)
                .map(|other| index[row * columns + other])
                .find(|&other| mesh.positions[other as usize].distance_squared(at) < 1.0e-12);
            index[row * columns + column] = known.unwrap_or_else(|| {
                colours.push(colour);
                mesh.push_vertex(at)
            });
        }
    }
    for row in 1..rows {
        for column in 1..columns {
            let of = |row: usize, column: usize| index[row * columns + column];
            let mut face = vec![
                of(row - 1, column - 1),
                of(row - 1, column),
                of(row, column),
                of(row, column - 1),
            ];
            face.dedup();
            if face.first() == face.last() {
                face.pop();
            }
            if face.len() >= 3 {
                mesh.push_face(face);
            }
        }
    }
    mesh.set_colours(colours);
    mesh
}

/// The same faces, each with corners of its own, so that light breaks at
/// every edge: a cut stone, a plate of steel.
#[must_use]
pub(crate) fn cut(mesh: &PolyMesh) -> PolyMesh {
    let mut hard = PolyMesh::new();
    let mut colours = Vec::new();
    for face in &mesh.faces {
        let first = hard.vertex_count() as u32;
        for &corner in face {
            hard.push_vertex(mesh.positions[corner as usize]);
            colours.push(
                mesh.colours
                    .get(corner as usize)
                    .copied()
                    .unwrap_or(Vec3::ONE),
            );
        }
        hard.push_face((first..first + face.len() as u32).collect::<Vec<_>>());
    }
    hard.set_colours(colours);
    hard
}

/// A plate: `outline` counter-clockwise seen from its front, `deep` through,
/// its front edge drawn in by `bevel`. `place` carries it from its own flat
/// frame, front toward `+z`, to where it belongs.
#[must_use]
pub(crate) fn plate(
    outline: &[Vec2],
    deep: f32,
    bevel: f32,
    place: impl Fn(Vec3) -> Vec3,
    shade: impl Fn(Vec2, bool) -> Vec3,
) -> PolyMesh {
    let count = outline.len();
    let middle = outline.iter().copied().sum::<Vec2>() / count as f32;
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for front in [false, true] {
        for &at in outline {
            let inward = if front {
                (middle - at).normalize_or(Vec2::ZERO) * bevel
            } else {
                Vec2::ZERO
            };
            let at = at + inward;
            mesh.push_vertex(place(at.extend(if front {
                deep * 0.5
            } else {
                -deep * 0.5
            })));
            colours.push(shade(at, front));
        }
    }
    let of = |front: usize, at: usize| (front * count + at % count) as u32;
    for at in 0..count {
        mesh.push_face([of(0, at), of(0, at + 1), of(1, at + 1), of(1, at)]);
    }
    mesh.push_face((0..count).map(|at| of(1, at)).collect::<Vec<_>>());
    mesh.push_face((0..count).rev().map(|at| of(0, at)).collect::<Vec<_>>());
    mesh.set_colours(colours);
    cut(&mesh)
}

/// What is turned on a lathe: `profile` gives how far along `axis` from `at`
/// and how wide, from the back end to the front, and a colour for each.
#[must_use]
pub(crate) fn turned(at: Vec3, axis: Vec3, sides: usize, profile: &[(f32, f32, Vec3)]) -> PolyMesh {
    let axis = axis.normalize_or(Vec3::Y);
    let (u, v) = axis.any_orthonormal_pair();
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for &(along, wide, colour) in profile {
        for side in 0..sides {
            let turn = std::f32::consts::TAU * side as f32 / sides as f32;
            mesh.push_vertex(
                at + axis * along + (u * turn.det_cos() + v * turn.det_sin()) * wide.max(1.0e-5),
            );
            colours.push(colour);
        }
    }
    let of = |ring: usize, side: usize| (ring * sides + side % sides) as u32;
    for ring in 1..profile.len() {
        for side in 0..sides {
            // An end that runs out to nothing is a point, not a tiny disc.
            if profile[ring].1 <= 0.0 {
                mesh.push_face([of(ring - 1, side), of(ring - 1, side + 1), of(ring, side)]);
            } else if profile[ring - 1].1 <= 0.0 {
                mesh.push_face([of(ring - 1, side), of(ring, side + 1), of(ring, side)]);
            } else {
                mesh.push_face([
                    of(ring - 1, side),
                    of(ring - 1, side + 1),
                    of(ring, side + 1),
                    of(ring, side),
                ]);
            }
        }
    }
    let last = profile.len() - 1;
    if profile[0].1 > 0.0 {
        mesh.push_face((0..sides).rev().map(|side| of(0, side)).collect::<Vec<_>>());
    }
    if profile[last].1 > 0.0 {
        mesh.push_face((0..sides).map(|side| of(last, side)).collect::<Vec<_>>());
    }
    mesh.set_colours(colours);
    mesh
}

/// A crystal standing on `root` toward `ahead`: `sides` flat faces, widest at
/// `shoulder` of its length, cut to a point.
#[must_use]
pub(crate) fn crystal(
    root: Vec3,
    ahead: Vec3,
    [length, thick, shoulder]: [f32; 3],
    sides: usize,
    [low, high]: [Vec3; 2],
) -> PolyMesh {
    let ends = [
        (0.0, thick * 0.72, low),
        (length * shoulder, thick, low.lerp(high, 0.55)),
        (length, 0.0, high),
    ];
    cut(&turned(root, ahead, sides, &ends))
}

/// A scale, or a small feather: rooted at `root`, pointing `ahead`, lying on
/// a surface that faces `out`; `long` and `wide`, its middle raised by `keel`
/// and its tip lifted off by `lift`, all in metres.
#[must_use]
pub(crate) fn scale(
    root: Vec3,
    [ahead, out]: [Vec3; 2],
    [long, wide, keel, lift]: [f32; 4],
    [low, high]: [Vec3; 2],
) -> PolyMesh {
    let ahead = ahead.normalize_or(Vec3::Y);
    let out = (out - ahead * out.dot(ahead)).normalize_or(ahead.any_orthonormal_vector());
    let side = out.cross(ahead);
    // From left to right, seen from outside with its tip up.
    sheet([3, 3], |row, column| {
        let along = [0.0, 0.60, 1.0][row];
        let half = [0.36, 0.5, 0.0][row] * wide;
        let across = column as f32 - 1.0;
        let raised = if column == 1 {
            keel * [0.4, 1.0, 0.0][row]
        } else {
            0.0
        };
        let shade = low.lerp(high, along) * (1.0 - 0.10 * (1.0 - across.abs()));
        (
            root + ahead * long * along - side * half * across + out * (raised + lift * along),
            shade,
        )
    })
}

/// A bone from one place to another: knuckled at both ends, `thick` through its
/// ends.
#[must_use]
pub(crate) fn bone(
    from: Vec3,
    to: Vec3,
    thick: f32,
    sides: usize,
    [shaft, ends]: [Vec3; 2],
) -> PolyMesh {
    let long = from.distance(to);
    let knuckle = (thick * 1.1 / long.max(1.0e-4)).min(0.2);
    let profile = [
        (0.0, 0.55, ends),
        (knuckle * 0.5, 1.0, ends),
        (knuckle * 1.6, 0.56, shaft),
        (1.0 - knuckle * 1.6, 0.52, shaft),
        (1.0 - knuckle * 0.5, 0.94, ends),
        (1.0, 0.5, ends),
    ]
    .map(|(along, wide, colour)| (along * long, wide * thick, colour));
    turned(from, to - from, sides, &profile)
}

/// A flat blade with a keel on either face: a devil's spade, a spear's head.
/// `widths` are its half breadths at shares of its length.
#[must_use]
pub(crate) fn blade(
    root: Vec3,
    ahead: Vec3,
    across: Vec3,
    long: f32,
    widths: &[[f32; 2]],
    thick: f32,
    [low, high]: [Vec3; 2],
) -> PolyMesh {
    let path: Vec<Vec3> = widths
        .iter()
        .map(|&[along, _]| root + ahead * along * long)
        .collect();
    let outlines: Vec<Vec<Vec2>> = widths
        .iter()
        .map(|&[along, wide]| {
            let deep = thick * (1.0 - along).max(0.02) * if along == 0.0 { 0.7 } else { 1.0 };
            [
                [wide * long, 0.0],
                [0.0, deep],
                [-wide * long, 0.0],
                [0.0, -deep],
            ]
            .map(Vec2::from)
            .to_vec()
        })
        .collect();
    let mut mesh = prim::sweep_outline(&path, &outlines, across);
    let count = widths.len();
    let colours = (0..mesh.vertex_count())
        .map(|at| {
            let tone = low.lerp(high, widths[(at / 4).min(count - 1)][0]);
            if at % 2 == 1 {
                tone * 1.25
            } else {
                tone * 0.85
            }
        })
        .collect();
    mesh.set_colours(colours);
    cut(&mesh)
}

/// A dome standing on its own flat frame, `z` up: `outline` is its edge by the
/// angle round it, and `rings` give, from the edge in, the share of the way out
/// from the middle, the height and the colour of each. `place` carries it to
/// where it belongs, and may bend it round a limb.
#[must_use]
pub(crate) fn dome(
    sides: usize,
    outline: impl Fn(f32) -> Vec2,
    rings: &[(f32, f32, Vec3)],
    place: impl Fn(Vec3) -> Vec3,
) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for &(share, high, colour) in rings {
        for side in 0..sides {
            let turn = std::f32::consts::TAU * side as f32 / sides as f32;
            mesh.push_vertex(place((outline(turn) * share.max(1.0e-3)).extend(high)));
            colours.push(colour);
        }
    }
    let of = |ring: usize, side: usize| (ring * sides + side % sides) as u32;
    for (ring, &(share, ..)) in rings.iter().enumerate().skip(1) {
        for side in 0..sides {
            if share > 0.0 {
                mesh.push_face([
                    of(ring - 1, side),
                    of(ring - 1, side + 1),
                    of(ring, side + 1),
                    of(ring, side),
                ]);
            } else {
                mesh.push_face([of(ring - 1, side), of(ring - 1, side + 1), of(ring, side)]);
            }
        }
    }
    if rings[rings.len() - 1].0 > 0.0 {
        mesh.push_face(
            (0..sides)
                .map(|side| of(rings.len() - 1, side))
                .collect::<Vec<_>>(),
        );
    }
    mesh.set_colours(colours);
    mesh
}

/// A band of light or cloth through places on a surface, `wide` across, its
/// face along each place's own way out.
#[must_use]
pub(crate) fn band(
    places: &[(Vec3, Vec3)],
    wide: impl Fn(f32) -> f32,
    shade: impl Fn(f32) -> Vec3,
) -> PolyMesh {
    let last = places.len() - 1;
    sheet([places.len(), 2], |row, column| {
        let (at, out) = places[row];
        let ahead = places[(row + 1).min(last)].0 - places[row.saturating_sub(1)].0;
        let side = ahead.cross(out).normalize_or(Vec3::X);
        let share = row as f32 / last as f32;
        (
            at - side * (0.5 - column as f32) * wide(share),
            shade(share),
        )
    })
}

/// Lays what hangs lower than `high` down onto the floor instead of through
/// it: the lower it would go, the flatter it lies.
pub(crate) fn settle(points: &mut [Vec3], high: f32) {
    let least = 0.12 * high;
    for at in points {
        if at.y < high {
            at.y = least + (high - least) * ((at.y - high) / (high - least)).det_exp();
        }
    }
}
