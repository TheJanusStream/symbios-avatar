//! One card of long fur, from its root to its triangles.
//!
//! A clump is a spine and a width: one flat card, two triangles a segment,
//! single-sided, for a double-sided material. A zone of [`super::fur`] says
//! where a clump goes, what curve it follows and how wide it is ([`Shape`]);
//! this samples the curve by how much it bends, sets the card's face the way
//! the skin faces, and fades its two colours along it as vertex colour. The
//! outline is not the geometry's: the card's texture coordinates run across one
//! lane of the strand mask and root to tip down it, and the mask's alpha cuts
//! the frayed lock out of the rectangle ([`crate::hair::mask`]).

use glam::{Vec2, Vec3};
use rand::Rng;
use rand_pcg::Pcg64Mcg;

use super::mask::{self, StrandMask};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::skin::SkinWeights;

/// How far off the surface a clump's root starts, in metres.
///
/// A card is a polyline of chords, so it may sag a flatness tolerance below the
/// curve it stands for; lifted less than that it dips under the skin between
/// its stations.
pub(super) const LIFT: f32 = 0.0015;

/// The fewest stations any clump gets, however short it is: two is a straight
/// line with no bend at all.
const LEAST: usize = 3;

/// The most any one clump gets, however long it is. A backstop, so that a
/// curve with a kink in it cannot subdivide without end.
const MOST: usize = 96;

/// How far each edge's normal is tilted outward about the spine, in radians.
///
/// The angle the side of a cylinder makes with its top: at zero the card is lit
/// flat, at a right angle its edges face straight sideways. Fifty degrees reads
/// as a rounded lock without the edges going dark.
const BEVEL: f32 = 0.87;

/// One clump's footing on the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Root {
    /// Where it sits, on the surface and not above it.
    pub at: Vec3,
    /// Which way the surface faces there, unit length: the corners' own shading
    /// normals interpolated, since a face's own would send every clump on it
    /// the same way.
    pub out: Vec3,
    /// What the zone's mask said where it landed, `0` to `1`: a clump at a
    /// zone's edge is shorter and thinner than one in its middle.
    pub weight: f32,
    /// Which joints hold the skin this root grew out of, and how strongly:
    /// taken whole from the nearest corner of the face it landed on.
    pub skin: VertexSkin,
}

/// What a zone has to be able to say about one clump.
pub(super) trait Shape {
    /// How long this clump is, in metres. Zero grows nothing.
    fn length(&self, root: &Root) -> f32;

    /// A point on this clump's spine, `0` at the root and `1` at the tip.
    ///
    /// Asked at whatever fractions the curve's own bending earns, so it is a
    /// function of the fraction rather than a list of points.
    fn at(&self, root: &Root, along: f32) -> Vec3;

    /// Half the clump's width at its root and at its tip, in metres.
    fn width(&self, root: &Root) -> (f32, f32);

    /// Half its width a share of the way along it: by default its two ends run
    /// into each other.
    fn width_at(&self, root: &Root, along: f32) -> f32 {
        let (base, tip) = self.width(root);
        base + (tip - base) * along.clamp(0.0, 1.0)
    }

    /// Which way the clump's wide axis lies.
    ///
    /// Need not be perpendicular to the spine, since the loft squares it against
    /// the path's own direction at every station; it must not be parallel to it.
    fn across(&self, root: &Root) -> Vec3;

    /// Which way the wide axis lies a share of the way along it: by default one
    /// axis for the whole clump, which is enough for one that goes one way.
    fn across_at(&self, root: &Root, along: f32) -> Vec3 {
        let _ = along;
        self.across(root)
    }

    /// How much of its colour this clump keeps a share of the way along it, as
    /// a factor.
    fn shade_at(&self, root: &Root, along: f32) -> f32 {
        let _ = (root, along);
        1.0
    }

    /// Whether the card keeps the way round its root faced, all along it, however
    /// far its face swings from its root's.
    ///
    /// Off by default, which turns each station to face the way the skin does; a
    /// card whose width is already continuous and whose face goes past a right
    /// angle, as a mane's does when it rises off a crest and falls back (#389),
    /// would be turned over at every such swing, each a bow-tie.
    fn keeps_its_way_round(&self) -> bool {
        false
    }

    /// How far a clump's drawn spine may stray from its curve, in metres: its
    /// zone's say, by its body's size (#369).
    fn flatness(&self) -> f32;
}

/// Sweeps one clump and appends it to `into`, gradient and all, every vertex
/// bound as its root is: fur rides the neck, the tail or the leg it grows on
/// (#369).
///
/// Returns how many stations it spent.
pub(super) fn loft(
    into: &mut PolyMesh,
    root: &Root,
    shape: &dyn Shape,
    roots_colour: Vec3,
    tips_colour: Vec3,
) -> usize {
    let length = shape.length(root);
    if length <= f32::EPSILON {
        return 0;
    }
    let (fractions, path) = sample(root, shape);
    if path.windows(2).all(|step| step[0] == step[1]) {
        return 0;
    }
    let first = into.positions.len() as u32;
    // One lane of the strand mask for the whole card, picked by a hash of its
    // root (#340): cards side by side end in different locks.
    let (lane_from, lane_to) = StrandMask::lane_span(mask::lane_of(root.at));
    let mut last_side: Option<Vec3> = None;
    for (station, (at, along)) in path.iter().zip(&fractions).enumerate() {
        let tangent = if station + 1 < path.len() {
            path[station + 1] - *at
        } else {
            *at - path[station - 1]
        }
        .normalize_or(root.out);
        // The width is handed in, not derived, and squared against the local
        // tangent at every station: a frame derived from a near-vertical path
        // snaps to a world axis and turns the card edge-on.
        let named = shape.across_at(root, *along).normalize_or(Vec3::ZERO);
        let squared = named - tangent * named.dot(tangent);
        let mut side = squared.normalize_or(
            root.out
                .cross(tangent)
                .normalize_or(tangent.cross(Vec3::Y).normalize_or(Vec3::X)),
        );
        let half = shape.width_at(root, *along).max(0.0);
        let mut out = side.cross(tangent).normalize_or(root.out);
        // An axis has two directions, so the card is turned to face the way the
        // skin does (#206), its width with it so that its winding still agrees
        // with its normal. Once, at the root, for a card whose face is meant to
        // swing past its root's on the way: after that it is only kept the way
        // round the last station's width lay.
        let flipped = match last_side {
            Some(last) if shape.keeps_its_way_round() => side.dot(last) < 0.0,
            _ => out.dot(root.out) < 0.0,
        };
        if flipped {
            out = -out;
            side = -side;
        }
        last_side = Some(side);
        // By how far along the curve the station is, not by its index: stations
        // stand where a clump bends.
        let shade = (shade(roots_colour, tips_colour, *along) * shape.shade_at(root, *along))
            .clamp(Vec3::ZERO, Vec3::ONE);
        for edge in [-1.0f32, 1.0] {
            into.positions.push(*at + side * (half * edge));
            // Rounded across the card though the card is flat (#316): shaded as
            // the half-cylinder a lock is.
            into.normals
                .push((out * BEVEL.cos() + side * (BEVEL.sin() * edge)).normalize_or(out));
            into.uvs.push(Vec2::new(
                lane_from + (lane_to - lane_from) * (edge + 1.0) * 0.5,
                along.clamp(0.0, 1.0),
            ));
            into.colours.push(shade);
            into.skin.push(root.skin);
        }
    }
    // One quad a segment, which the mesh counts as the two triangles it is.
    let stations = (into.positions.len() - first as usize) / 2;
    for segment in 0..stations.saturating_sub(1) {
        let step = first + segment as u32 * 2;
        into.faces.push(vec![step, step + 1, step + 3, step + 2]);
    }
    stations
}

/// Samples a clump's spine only as finely as its own curvature needs, and
/// answers the fractions with the points.
///
/// Bisects where the drawn line strays furthest from the curve, until it is
/// within the shape's flatness of it everywhere: a straight clump keeps the
/// stations it started with.
fn sample(root: &Root, shape: &dyn Shape) -> (Vec<f32>, Vec<Vec3>) {
    let flatness = shape.flatness();
    let mut fractions: Vec<f32> = (0..LEAST)
        .map(|station| station as f32 / (LEAST - 1) as f32)
        .collect();
    let mut points: Vec<Vec3> = fractions.iter().map(|at| shape.at(root, *at)).collect();
    while points.len() < MOST {
        // The gap whose midpoint is furthest off the chord that spans it.
        let mut worst = (0.0f32, 0usize);
        for gap in 0..points.len() - 1 {
            let middle = (fractions[gap] + fractions[gap + 1]) * 0.5;
            let strays = shape
                .at(root, middle)
                .distance(points[gap].lerp(points[gap + 1], 0.5));
            if strays > worst.0 {
                worst = (strays, gap);
            }
        }
        if worst.0 <= flatness {
            break;
        }
        let gap = worst.1;
        let middle = (fractions[gap] + fractions[gap + 1]) * 0.5;
        fractions.insert(gap + 1, middle);
        points.insert(gap + 1, shape.at(root, middle));
    }
    (fractions, points)
}

/// The colour a share of the way from root to tip, blended in the space the
/// colours are stored in, which is sRGB.
fn shade(roots: Vec3, tips: Vec3, along: f32) -> Vec3 {
    roots.lerp(tips, along.clamp(0.0, 1.0))
}

/// A point inside one face, the surface normal there and the binding of the
/// corner it landed nearest.
///
/// Fanned from the first corner and drawn over the fan by area, so a face that
/// subdivision left as a long thin quad is sampled evenly rather than favouring
/// whichever triangle came first.
pub(super) fn inside(
    mesh: &PolyMesh,
    normals: &[Vec3],
    weights: &SkinWeights,
    face: usize,
    stream: &mut Pcg64Mcg,
) -> (Vec3, Vec3, VertexSkin) {
    let corners = &mesh.faces[face];
    let fan = corners.len() - 2;
    let areas: Vec<f32> = (0..fan)
        .map(|step| triangle_area(mesh, corners, step))
        .collect();
    let total: f32 = areas.iter().sum();
    let mut want = stream.random_range(0.0..1.0) * total.max(f32::EPSILON);
    let mut pick = 0;
    for (step, area) in areas.iter().enumerate() {
        if want <= *area {
            pick = step;
            break;
        }
        want -= area;
        pick = step;
    }
    let (one, two, three) = (
        corners[0] as usize,
        corners[pick + 1] as usize,
        corners[pick + 2] as usize,
    );
    // Uniform barycentric coordinates over a triangle: the square root is what
    // stops the sample bunching toward the first corner.
    let a: f32 = stream.random_range(0.0..1.0);
    let b: f32 = stream.random_range(0.0..1.0);
    let a = a.sqrt();
    let (u, v, w) = (1.0 - a, a * (1.0 - b), a * b);
    let at = mesh.positions[one] * u + mesh.positions[two] * v + mesh.positions[three] * w;
    let out = (normals[one] * u + normals[two] * v + normals[three] * w).normalize_or(Vec3::Y);
    // Taken whole rather than blended: two influence lists are sorted by
    // strength and index different joints, so they do not average entry by
    // entry.
    let nearest = if u >= v && u >= w {
        one
    } else if v >= w {
        two
    } else {
        three
    };
    (at, out, weights.vertices[nearest])
}

/// One triangle of a face's fan, by area.
fn triangle_area(mesh: &PolyMesh, corners: &[u32], step: usize) -> f32 {
    let one = mesh.positions[corners[step + 1] as usize] - mesh.positions[corners[0] as usize];
    let two = mesh.positions[corners[step + 2] as usize] - mesh.positions[corners[0] as usize];
    one.cross(two).length() * 0.5
}

/// A whole face's area.
pub(super) fn area_of(mesh: &PolyMesh, face: usize) -> f32 {
    let corners = &mesh.faces[face];
    (0..corners.len() - 2)
        .map(|step| triangle_area(mesh, corners, step))
        .sum()
}

/// How far outside a triangle, in barycentric shares, a ray may pass and still
/// count as meeting it.
///
/// A body's midline vertices sit a few nanometres off the plane x = 0, so a ray
/// cast in that plane passes through a sliver between the triangles either side,
/// and tested strictly the last bit of a `sin` decided whether it met one: a
/// different answer on two builds of the same libm. A share of 1e-5 is under
/// 40 nanometres across a 3.6 mm face.
const EDGE_SLACK: f32 = 1e-5;

/// Möller-Trumbore: how far along a unit ray it meets a triangle, if it does -
/// including a ray along one of its edges, within [`EDGE_SLACK`].
pub(super) fn moller(origin: Vec3, ray: Vec3, triangle: [Vec3; 3]) -> Option<f32> {
    moller_within(origin, ray, triangle, EDGE_SLACK)
}

/// [`moller`] with the slack given, so a test can ask what the strict test did.
fn moller_within(origin: Vec3, ray: Vec3, [a, b, c]: [Vec3; 3], slack: f32) -> Option<f32> {
    let (one, two) = (b - a, c - a);
    let p = ray.cross(two);
    let det = one.dot(p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inverse = 1.0 / det;
    let t = origin - a;
    let u = t.dot(p) * inverse;
    if !(-slack..=1.0 + slack).contains(&u) {
        return None;
    }
    let q = t.cross(one);
    let v = ray.dot(q) * inverse;
    if v < -slack || u + v > 1.0 + slack {
        return None;
    }
    let distance = two.dot(q) * inverse;
    (distance > 0.0).then_some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(v: [u32; 3]) -> Vec3 {
        Vec3::new(
            f32::from_bits(v[0]),
            f32::from_bits(v[1]),
            f32::from_bits(v[2]),
        )
    }

    #[test]
    fn a_ray_fanned_along_the_midline_does_not_fall_through_it() {
        // Two rays one glibc sent between a body's triangles, captured bit for
        // bit, each with the triangle it came nearest to meeting. Strictly, each misses; with the slack, each
        // meets it. Pure arithmetic on stored bits, so the same on every libm.
        let centre = bits([0x0, 0xbdb2_9466, 0x3d56_09f4]);
        let cases = [
            (
                bits([0x0, 0x3f67_6491, 0x3edb_0748]),
                [
                    bits([0xbafb_6c0c, 0x3adc_3c00, 0x3dc1_7004]),
                    bits([0x313b_ea84, 0x3adf_b400, 0x3dc1_ec99]),
                    bits([0x2efc_b260, 0x3b8b_f100, 0x3dbf_72bc]),
                ],
            ),
            (
                bits([0x1, 0x3e8a_6a80, 0x3f76_77b1]),
                [
                    bits([0x3a0c_ef46, 0xbd9b_c440, 0x3dbc_105e]),
                    bits([0xae9d_32c0, 0xbd9b_b140, 0x3dbc_1001]),
                    bits([0xb086_5d3e, 0xbda0_1a10, 0x3dbd_872a]),
                ],
            ),
        ];
        for (at, (ray, triangle)) in cases.into_iter().enumerate() {
            // Liveness: the strict test really drops this ray.
            assert!(
                moller_within(centre, ray, triangle, 0.0).is_none(),
                "case {at}: the strict test meets this ray, so it is no longer the crack"
            );
            assert!(
                moller(centre, ray, triangle).is_some(),
                "case {at}: a ray along the midline fell between the body's triangles"
            );
        }
    }
}
