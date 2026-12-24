//! Shapes the pieces of a head are made of: smooth lines, turned solids, thin
//! sheets, blades, crystals, cut stones and hoops, and the shading of hard edges.

use std::f32::consts::{PI, TAU};

use glam::{Mat3, Quat, Vec2, Vec3};

use crate::det::{DetMath, Rot, sin_cos};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::prim;
use crate::rig::Influence;

/// Eases from 0 at `from` to 1 at `to`.
#[must_use]
pub(crate) fn ease(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A bell round 0 that has died away by 2.
#[must_use]
pub(crate) fn bell(off: f32) -> f32 {
    (-off * off).det_exp()
}

/// An even draw from 0 to 1 for the `at`th thing of a piece.
#[must_use]
pub(crate) fn chance(at: usize) -> f32 {
    let mut mixed = (at as u32).wrapping_mul(0x9E37_79B9) ^ 0x5BD1_E995;
    mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x2C1B_3C6D);
    mixed = (mixed ^ (mixed >> 12)).wrapping_mul(0x297A_2D39);
    ((mixed ^ (mixed >> 15)) >> 8) as f32 / (1u32 << 24) as f32
}

/// The turn that carries `+Y` to `up` and `+Z` as near to `front` as it goes.
#[must_use]
pub(crate) fn facing(up: Vec3, front: Vec3) -> Quat {
    let up = up.normalize_or(Vec3::Y);
    let side = up.cross(front).normalize_or(up.any_orthonormal_vector());
    Quat::from_mat3(&Mat3::from_cols(side, up, side.cross(up)))
}

/// A smooth line through `knots`, in `steps` steps even in its parameter.
#[must_use]
pub(crate) fn curve(knots: &[Vec3], steps: usize) -> Vec<Vec3> {
    let last = knots.len() - 1;
    let knot = |at: isize| {
        if at < 0 {
            knots[0] * 2.0 - knots[1]
        } else if at as usize > last {
            knots[last] * 2.0 - knots[last - 1]
        } else {
            knots[at as usize]
        }
    };
    (0..=steps)
        .map(|step| {
            let along = step as f32 / steps as f32 * last as f32;
            let from = (along as usize).min(last - 1);
            let t = along - from as f32;
            let [a, b, c, d] = [-1, 0, 1, 2].map(|off| knot(from as isize + off));
            (b * 2.0
                + (c - a) * t
                + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t
                + (b * 3.0 - a - c * 3.0 + d) * t * t * t)
                * 0.5
        })
        .collect()
}

/// A line bent further: each step turned by its share of `bend` radians about
/// `axis`, and round the way the line starts by its share of `twist`.
#[must_use]
pub(crate) fn bowed(path: &[Vec3], axis: Vec3, bend: f32, twist: f32) -> Vec<Vec3> {
    let start = (path[1] - path[0]).normalize_or(Vec3::Y);
    let steps = (path.len() - 1) as f32;
    let mut at = path[0];
    let mut out = vec![at];
    for (index, pair) in path.windows(2).enumerate() {
        let share = (index as f32 + 0.5) / steps;
        let step = swung(pair[1] - pair[0], axis, bend * share);
        at += swung(step, start, twist * share);
        out.push(at);
    }
    out
}

/// The point a share of the way along a line of even steps.
#[must_use]
pub(crate) fn along(path: &[Vec3], share: f32) -> Vec3 {
    let at = share.clamp(0.0, 1.0) * (path.len() - 1) as f32;
    let from = (at as usize).min(path.len() - 2);
    path[from].lerp(path[from + 1], at - from as f32)
}

/// Which way a line runs there.
#[must_use]
pub(crate) fn heading(path: &[Vec3], share: f32) -> Vec3 {
    let at = share.clamp(0.0, 1.0) * (path.len() - 1) as f32;
    let from = (at as usize).min(path.len() - 2);
    (path[from + 1] - path[from]).normalize_or(Vec3::Y)
}

/// A solid along a line whose outline may be anything round: `reach` says how
/// far the skin stands off the line at a share of the length and an angle
/// round it, as a place across (toward `across`) and up.
#[must_use]
pub(crate) fn loft(
    path: &[Vec3],
    across: Vec3,
    sides: usize,
    reach: impl Fn(f32, f32) -> Vec2,
    shade: impl Fn(f32, f32) -> Vec3,
) -> PolyMesh {
    let last = (path.len() - 1) as f32;
    let round = |side: usize| TAU * side as f32 / sides as f32;
    let outlines: Vec<Vec<Vec2>> = (0..path.len())
        .map(|at| {
            (0..sides)
                .map(|side| reach(at as f32 / last, round(side)))
                .collect()
        })
        .collect();
    let mut mesh = prim::sweep_outline(path, &outlines, across);
    let ringed = path.len() * sides;
    let colours = (0..mesh.vertex_count())
        .map(|at| {
            let at = at.min(ringed - 1);
            shade((at / sides) as f32 / last, round(at % sides))
        })
        .collect();
    mesh.set_colours(colours);
    mesh
}

/// A thin blade along a line: a feather, a leaf, a tooth's edge. `half` is how
/// wide it is to either side and `thick` how thick, at a share of the length;
/// `shade` colours it by that share and by how far off the middle, `-1` to `1`.
#[must_use]
pub(crate) fn blade(
    path: &[Vec3],
    across: Vec3,
    half: impl Fn(f32) -> f32,
    thick: impl Fn(f32) -> f32,
    shade: impl Fn(f32, f32) -> Vec3,
) -> PolyMesh {
    let solid = loft(
        path,
        across,
        4,
        |along, turn| {
            let (sin, cos) = sin_cos(turn);
            Vec2::new(
                cos * half(along).max(1.0e-5),
                sin * thick(along).max(1.0e-5),
            )
        },
        |along, turn| shade(along, turn.det_cos()),
    );
    // Its two sides are shaded apart, or its sharp edges would shine as if
    // they were round.
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for ring in 0..path.len() {
        for side in [0, 1, 2, 2, 3, 0] {
            mesh.push_vertex(solid.positions[ring * 4 + side]);
            colours.push(solid.colours[ring * 4 + side]);
        }
    }
    for ring in 0..path.len() - 1 {
        for side in [0, 1, 3, 4] {
            let at = (ring * 6 + side) as u32;
            mesh.push_face([at, at + 1, at + 7, at + 6]);
        }
    }
    mesh.set_colours(colours);
    mesh
}

/// A solid turned on a lathe: `profile` lists its radius and its height, from
/// the bottom up, along `turn * Y` from `base`. An end with a radius is closed
/// flat. `shade` colours it by the station and the angle.
#[must_use]
pub(crate) fn turned(
    base: Vec3,
    turn: Quat,
    profile: &[Vec2],
    sides: usize,
    shade: impl Fn(usize, f32) -> Vec3,
) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    let mut rings: Vec<Vec<u32>> = Vec::new();
    for (station, at) in profile.iter().enumerate() {
        let single = at.x <= 1.0e-6;
        let ring = (0..if single { 1 } else { sides })
            .map(|side| {
                let round = TAU * side as f32 / sides as f32;
                let (sin, cos) = sin_cos(round);
                let radius = if single { 0.0 } else { at.x };
                colours.push(shade(station, round));
                mesh.push_vertex(base + turn * Vec3::new(sin * radius, at.y, cos * radius))
            })
            .collect::<Vec<_>>();
        rings.push(ring);
    }
    for pair in rings.windows(2) {
        for side in 0..sides {
            let next = (side + 1) % sides;
            match (pair[0].len(), pair[1].len()) {
                (1, 1) => {}
                (1, _) => mesh.push_face([pair[0][0], pair[1][next], pair[1][side]]),
                (_, 1) => mesh.push_face([pair[0][side], pair[0][next], pair[1][0]]),
                _ => mesh.push_face([pair[0][side], pair[0][next], pair[1][next], pair[1][side]]),
            }
        }
    }
    if rings[0].len() > 1 {
        let ring: Vec<u32> = rings[0].iter().rev().copied().collect();
        mesh.push_face(ring);
    }
    if let Some(ring) = rings.last().filter(|ring| ring.len() > 1) {
        mesh.push_face(ring.clone());
    }
    mesh.set_colours(colours);
    mesh
}

/// An egg: `radii` across, up and through, turned by `turn`.
#[must_use]
pub(crate) fn egg(
    middle: Vec3,
    turn: Quat,
    radii: Vec3,
    [rings, sides]: [usize; 2],
    shade: impl Fn(Vec3) -> Vec3,
) -> PolyMesh {
    let profile: Vec<Vec2> = (0..=rings)
        .map(|ring| {
            let (sin, cos) = sin_cos(PI * ring as f32 / rings as f32);
            Vec2::new(if ring == 0 || ring == rings { 0.0 } else { sin }, -cos)
        })
        .collect();
    let mut mesh = turned(Vec3::ZERO, Quat::IDENTITY, &profile, sides, |_, _| {
        Vec3::ONE
    });
    mesh.set_colours(mesh.positions.iter().map(|&at| shade(at)).collect());
    for at in &mut mesh.positions {
        *at = middle + turn * (*at * radii);
    }
    mesh
}

/// A thin sheet with a face, a back and a rounded rim, `u` and `v` from 0 to 1:
/// an ear, a mask, a palm of antler. Its face looks along `du x dv`. `shade`
/// colours it by the place and by whether that is its face.
#[must_use]
pub(crate) fn sheet(
    [cols, rows]: [usize; 2],
    at: impl Fn(f32, f32) -> Vec3,
    thick: impl Fn(f32, f32) -> f32,
    shade: impl Fn(f32, f32, bool) -> Vec3,
) -> PolyMesh {
    let share = |col: usize, row: usize| (col as f32 / cols as f32, row as f32 / rows as f32);
    let wide = cols + 1;
    let points: Vec<Vec3> = (0..=rows)
        .flat_map(|row| (0..=cols).map(move |col| (col, row)))
        .map(|(col, row)| {
            let (u, v) = share(col, row);
            at(u, v)
        })
        .collect();
    // Which way each place faces: the sum of the cells that touch it.
    let mut out = vec![Vec3::ZERO; points.len()];
    for row in 0..rows {
        for col in 0..cols {
            let cell = [
                row * wide + col,
                row * wide + col + 1,
                (row + 1) * wide + col + 1,
                (row + 1) * wide + col,
            ];
            let [a, b, c, d] = cell.map(|at| points[at]);
            let area = (c - a).cross(d - b);
            for at in cell {
                out[at] += area;
            }
        }
    }
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::with_capacity(points.len() * 2);
    for side in [0.5, -0.5] {
        for (index, &point) in points.iter().enumerate() {
            let (u, v) = share(index % wide, index / wide);
            mesh.push_vertex(point + out[index].normalize_or_zero() * thick(u, v) * side);
            colours.push(shade(u, v, side > 0.0));
        }
    }
    let back = points.len() as u32;
    let of = |col: usize, row: usize| (row * wide + col) as u32;
    for row in 0..rows {
        for col in 0..cols {
            let cell = [
                of(col, row),
                of(col + 1, row),
                of(col + 1, row + 1),
                of(col, row + 1),
            ];
            mesh.push_face(cell);
            let [a, b, c, d] = cell.map(|at| at + back);
            mesh.push_face([d, c, b, a]);
        }
    }
    let mut rim: Vec<u32> = (0..cols).map(|col| of(col, 0)).collect();
    rim.extend((0..rows).map(|row| of(cols, row)));
    rim.extend((1..=cols).rev().map(|col| of(col, rows)));
    rim.extend((1..=rows).rev().map(|row| of(0, row)));
    let mut normals: Vec<Vec3> = [1.0, -1.0]
        .into_iter()
        .flat_map(|side| out.iter().map(move |way| way.normalize_or(Vec3::Y) * side))
        .collect();
    // The rim faces outward by itself: it has points of its own.
    let first = mesh.vertex_count() as u32;
    let count = rim.len();
    for (index, &here) in rim.iter().enumerate() {
        let spot = |index: usize| points[rim[index % count] as usize];
        let ahead = spot(index + 1) - spot(index + count - 1);
        let face = normals[here as usize];
        let away = ahead.cross(face).normalize_or(face);
        for at in [here, here + back] {
            let place = mesh.positions[at as usize];
            mesh.push_vertex(place);
            colours.push(colours[at as usize]);
            normals.push(away);
        }
        let (own, next) = (
            first + index as u32 * 2,
            first + ((index + 1) % count) as u32 * 2,
        );
        mesh.push_face([next, own, own + 1, next + 1]);
    }
    mesh.set_colours(colours);
    mesh.set_normals(normals);
    mesh
}

/// One bare surface, seen from its face alone: a pane of tinted glass.
#[must_use]
pub(crate) fn pane(
    [cols, rows]: [usize; 2],
    at: impl Fn(f32, f32) -> Vec3,
    shade: impl Fn(f32, f32) -> Vec3,
) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    for row in 0..=rows {
        for col in 0..=cols {
            let (u, v) = (col as f32 / cols as f32, row as f32 / rows as f32);
            mesh.push_vertex(at(u, v));
            colours.push(shade(u, v));
        }
    }
    for row in 0..rows {
        for col in 0..cols {
            let from = (row * (cols + 1) + col) as u32;
            let over = from + cols as u32 + 1;
            mesh.push_face([from, from + 1, over + 1, over]);
        }
    }
    mesh.set_colours(colours);
    mesh
}

/// A closed hoop round `middle` in the plane of `turn`'s X and Z: `reach` is
/// where its line runs at each angle, out along X and Z and up, and `section`
/// the outline it carries, as places out and up, the right way round for
/// `loft`. The angle runs from the front (`+Z`) toward `+X`.
#[must_use]
pub(crate) fn hoop(
    middle: Vec3,
    turn: Quat,
    around: usize,
    reach: impl Fn(f32) -> Vec3,
    section: impl Fn(f32) -> Vec<Vec2>,
    shade: impl Fn(f32, usize) -> Vec3,
) -> PolyMesh {
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    let mut sides = 0;
    for step in 0..around {
        let round = TAU * step as f32 / around as f32;
        let (sin, cos) = sin_cos(round);
        let at = reach(round);
        let outline = section(round);
        sides = outline.len();
        for (side, off) in outline.iter().enumerate() {
            let out = Vec3::new(sin, 0.0, cos) * off.x + Vec3::Y * off.y;
            mesh.push_vertex(middle + turn * (at + out));
            colours.push(shade(round, side));
        }
    }
    let of = |step: usize, side: usize| ((step % around) * sides + side % sides) as u32;
    for step in 0..around {
        for side in 0..sides {
            mesh.push_face([
                of(step, side),
                of(step + 1, side),
                of(step + 1, side + 1),
                of(step, side + 1),
            ]);
        }
    }
    mesh.set_colours(colours);
    mesh
}

/// A round section, as `hoop` and `loft` take it.
#[must_use]
pub(crate) fn round(radii: Vec2, sides: usize) -> Vec<Vec2> {
    (0..sides)
        .map(|side| {
            let (sin, cos) = sin_cos(TAU * side as f32 / sides as f32);
            Vec2::new(cos, sin) * radii
        })
        .collect()
}

/// The same solid with every face flat and `tint` applied to each face's
/// colours by its index and the way it faces: what makes a stone look cut.
#[must_use]
pub(crate) fn faceted(mesh: &PolyMesh, tint: impl Fn(usize, Vec3, Vec3) -> Vec3) -> PolyMesh {
    let mut cut = PolyMesh::new();
    let (mut colours, mut normals) = (Vec::new(), Vec::new());
    for (index, face) in mesh.faces.iter().enumerate() {
        let anchor = mesh.positions[face[0] as usize];
        let area: Vec3 = face
            .windows(2)
            .skip(1)
            .map(|pair| {
                (mesh.positions[pair[0] as usize] - anchor)
                    .cross(mesh.positions[pair[1] as usize] - anchor)
            })
            .sum();
        let Some(out) = area.try_normalize() else {
            continue;
        };
        let corners: Vec<u32> = face
            .iter()
            .map(|&at| {
                let own = mesh.colours.get(at as usize).copied().unwrap_or(Vec3::ONE);
                colours.push(tint(index, out, own));
                normals.push(out);
                cut.push_vertex(mesh.positions[at as usize])
            })
            .collect();
        cut.push_face(corners);
    }
    cut.set_colours(colours);
    cut.set_normals(normals);
    cut
}

/// The same solid with its edges sharp where two faces meet at more than
/// `most` radians, and smooth elsewhere: worked metal, moulded plastic.
#[must_use]
pub(crate) fn creased(mesh: &PolyMesh, most: f32) -> PolyMesh {
    let limit = most.det_cos();
    let planes: Vec<Vec3> = mesh
        .faces
        .iter()
        .map(|face| {
            let anchor = mesh.positions[face[0] as usize];
            face.windows(2)
                .skip(1)
                .map(|pair| {
                    (mesh.positions[pair[0] as usize] - anchor)
                        .cross(mesh.positions[pair[1] as usize] - anchor)
                })
                .sum::<Vec3>()
        })
        .collect();
    let mut touching = vec![Vec::new(); mesh.vertex_count()];
    for (index, face) in mesh.faces.iter().enumerate() {
        for &at in face {
            touching[at as usize].push(index);
        }
    }
    let mut out = PolyMesh::new();
    let (mut colours, mut normals): (Vec<Vec3>, Vec<Vec3>) = (Vec::new(), Vec::new());
    let mut made: Vec<Vec<u32>> = vec![Vec::new(); mesh.vertex_count()];
    for (index, face) in mesh.faces.iter().enumerate() {
        let Some(plane) = planes[index].try_normalize() else {
            continue;
        };
        let corners: Vec<u32> = face
            .iter()
            .map(|&at| {
                let own = at as usize;
                let normal = touching[own]
                    .iter()
                    .map(|&other| planes[other].normalize_or_zero())
                    .filter(|other| other.dot(plane) >= limit)
                    .sum::<Vec3>()
                    .normalize_or(plane);
                let known = made[own]
                    .iter()
                    .copied()
                    .find(|&point| normals[point as usize].dot(normal) > 0.9995);
                known.unwrap_or_else(|| {
                    normals.push(normal);
                    colours.push(mesh.colours.get(own).copied().unwrap_or(Vec3::ONE));
                    let point = out.push_vertex(mesh.positions[own]);
                    made[own].push(point);
                    point
                })
            })
            .collect();
        out.push_face(corners);
    }
    out.set_colours(colours);
    out.set_normals(normals);
    out
}

/// A grown crystal standing in the skin at `root`: six flat sides under a
/// point that is off the middle, clear at the tip, some faces brighter than
/// others as if light went through. `which` makes each its own.
#[must_use]
pub(crate) fn crystal(
    root: Vec3,
    way: Vec3,
    [length, radius]: [f32; 2],
    [low, high]: [Vec3; 2],
    which: usize,
) -> PolyMesh {
    const SIDES: usize = 6;
    let stand = facing(
        way,
        Vec3::new(chance(which * 7) - 0.5, 0.2, chance(which * 7 + 1) - 0.5),
    );
    let mut mesh = PolyMesh::new();
    let mut colours = Vec::new();
    let shoulder = 0.66 + 0.14 * chance(which * 7 + 2);
    for (height, wide, tone) in [
        (-0.10, 0.72, 0.0),
        (0.12, 0.96, 0.18),
        (shoulder, 1.0, 0.72),
    ] {
        for side in 0..SIDES {
            let (sin, cos) = sin_cos(TAU * side as f32 / SIDES as f32);
            let uneven = 1.0 + 0.30 * (chance(which * 7 + 11 + side) - 0.5);
            let drop = if tone > 0.5 {
                0.16 * (chance(which * 7 + 23 + side) - 0.5)
            } else {
                0.0
            };
            let at = Vec3::new(
                sin * wide * uneven * radius,
                (height + drop) * length,
                cos * wide * uneven * radius,
            );
            mesh.push_vertex(root + stand * at);
            colours.push(low.lerp(high, tone));
        }
    }
    let off = Vec3::new(
        chance(which * 7 + 3) - 0.5,
        0.0,
        chance(which * 7 + 4) - 0.5,
    ) * radius
        * 0.9;
    let tip = mesh.push_vertex(root + stand * (off + Vec3::Y * length));
    colours.push(high);
    for ring in 0..2 {
        for side in 0..SIDES {
            let next = (side + 1) % SIDES;
            let of = |ring: usize, side: usize| (ring * SIDES + side) as u32;
            mesh.push_face([
                of(ring, side),
                of(ring, next),
                of(ring + 1, next),
                of(ring + 1, side),
            ]);
        }
    }
    for side in 0..SIDES {
        let next = (side + 1) % SIDES;
        mesh.push_face([(2 * SIDES + side) as u32, (2 * SIDES + next) as u32, tip]);
    }
    mesh.push_face((0..SIDES as u32).rev().collect::<Vec<_>>());
    mesh.set_colours(colours);
    faceted(&mesh, |face, _, own| {
        glint(own, face * 3 + which * 31, 0.42)
    })
}

/// A colour as one face of a clear stone shows it: lighter or darker by chance.
#[must_use]
pub(crate) fn glint(own: Vec3, which: usize, spread: f32) -> Vec3 {
    let lift = (chance(which) - 0.42) * 2.0 * spread;
    if lift > 0.0 {
        own.lerp(Vec3::ONE, lift)
    } else {
        own * (1.0 + lift)
    }
}

/// A cut stone lying on `turn * XZ` at `middle`, its table toward `turn * Y`:
/// `radii` across and along, `deep` proud of its girdle. Its underside is
/// closed a little below the girdle, to sit in a setting.
#[must_use]
pub(crate) fn stone(
    middle: Vec3,
    turn: Quat,
    radii: Vec2,
    deep: f32,
    colour: Vec3,
    which: usize,
) -> PolyMesh {
    const CUT: usize = 8;
    let mut mesh = PolyMesh::new();
    for (wide, height, half) in [
        (0.86, -0.35, 0.0),
        (1.0, 0.0, 0.0),
        (0.84, 0.58, 0.5),
        (0.52, 1.0, 0.0),
    ] {
        for side in 0..CUT {
            let (sin, cos) = sin_cos(TAU * (side as f32 + half) / CUT as f32);
            mesh.push_vertex(
                middle
                    + turn * Vec3::new(sin * radii.x * wide, height * deep, cos * radii.y * wide),
            );
        }
    }
    let of = |ring: usize, side: usize| (ring * CUT + side % CUT) as u32;
    mesh.push_face((0..CUT).rev().map(|side| of(0, side)).collect::<Vec<_>>());
    for side in 0..CUT {
        mesh.push_face([of(0, side), of(0, side + 1), of(1, side + 1), of(1, side)]);
        mesh.push_face([of(1, side), of(1, side + 1), of(2, side)]);
        mesh.push_face([of(1, side + 1), of(2, side + 1), of(2, side)]);
        mesh.push_face([of(2, side), of(3, side + 1), of(3, side)]);
        mesh.push_face([of(2, side), of(2, side + 1), of(3, side + 1)]);
    }
    mesh.push_face((0..CUT).map(|side| of(3, side)).collect::<Vec<_>>());
    mesh.paint(colour);
    faceted(&mesh, |face, _, own| glint(own, face + which * 47, 0.5))
}

/// Several pieces as one mesh.
#[must_use]
pub(crate) fn joined(pieces: impl IntoIterator<Item = PolyMesh>) -> PolyMesh {
    let mut whole = PolyMesh::new();
    for mut piece in pieces {
        if piece.normals.len() != piece.vertex_count() {
            piece.set_normals(piece.vertex_normals());
        }
        whole.append(&piece);
    }
    whole
}

/// A round bar bent along a line, `radius` thick throughout, with rounded
/// ends: wire, straps' piping, stems.
#[must_use]
pub(crate) fn wire(path: &[Vec3], radius: f32, sides: usize, colour: Vec3) -> PolyMesh {
    loft(
        path,
        (path[1] - path[0]).any_orthonormal_vector(),
        sides,
        |_, turn| {
            let (sin, cos) = sin_cos(turn);
            Vec2::new(cos, sin) * radius
        },
        |_, _| colour,
    )
}

/// Turns `way` about `axis`.
#[must_use]
pub(crate) fn swung(way: Vec3, axis: Vec3, by: f32) -> Vec3 {
    Rot::axis_angle(axis.normalize_or(Vec3::Y), by) * way
}

/// How each point of a mesh is carried between two joints: `share` of it by
/// the second.
#[must_use]
pub(crate) fn between(
    mesh: &PolyMesh,
    joints: [usize; 2],
    share: impl Fn(Vec3) -> f32,
) -> Vec<VertexSkin> {
    mesh.positions
        .iter()
        .map(|&at| {
            let held = share(at).clamp(0.0, 1.0);
            let mut skin = VertexSkin::default();
            skin[0] = Influence {
                joint: joints[0] as u16,
                weight: 1.0 - held,
            };
            skin[1] = Influence {
                joint: joints[1] as u16,
                weight: held,
            };
            skin
        })
        .collect()
}
