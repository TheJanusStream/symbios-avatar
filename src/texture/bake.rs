//! Rasterising a body into texture space.
//!
//! Painting a body procedurally needs the inverse of rendering: for each texel
//! of the atlas, *where on the body is this?* Rasterising the unwrapped charts
//! answers that once, producing a geometry buffer of position, normal, and zone
//! per texel. Every painter after that is a pure function of one texel's sample,
//! which is what makes procedural skin tractable — freckles on a cheek become
//! plain arithmetic on a position rather than a search through geometry.
//!
//! A triangle fills the texels it covers and the ones just outside it, so a
//! thin triangle still lands on every row it crosses; each texel says where
//! the nearest point of the nearest triangle is on the body (#472), whatever
//! order the triangles are drawn in.
//!
//! Charts do not tile the atlas, so texels between them start empty. They are
//! **dilated** outward afterwards, because a bilinear tap or a mip level near a
//! chart edge otherwise pulls in background and draws a dark seam around every
//! body part.

use glam::{Vec2, Vec3};

use crate::mesh::{PolyMesh, fan};
use crate::plan::Zone;
use crate::uv::UvUnwrap;

/// What the body looks like at one texel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texel {
    /// Position on the body, in body space.
    pub position: Vec3,
    /// Smooth surface normal there.
    pub normal: Vec3,
    /// How deeply the surface folds back on itself here, `0` on open skin and
    /// rising to `1` in a cavity. Carried from the geometry rather than derived
    /// by the painter, because the mesh is the only thing that knows: see
    /// [`PolyMesh::crease`].
    pub crease: f32,
    /// Whether this texel is inside the mouth: `0` on skin, near `0.5` on
    /// the teeth, `1` in the cavity. Carried per vertex by a beast's jaw and
    /// tongue, because nothing derivable from position can tell the inside of
    /// a closed mouth from the lip a millimetre outside it.
    pub mouth: f32,
    /// Which part of the body it belongs to.
    pub zone: Zone,
}

/// The body, rasterised into texture space.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtlasGeometry {
    /// Atlas width in texels.
    pub width: u32,
    /// Atlas height in texels.
    pub height: u32,
    /// One entry per texel, row-major from the bottom-left. `None` where no
    /// chart covers the texel even after dilation.
    pub texels: Vec<Option<Texel>>,
}

/// How far, in texels, chart edges are grown outward.
///
/// Enough to survive a few mip levels; more than this and neighbouring charts
/// start growing into each other's gutters.
const DILATION: u32 = 8;

/// Rasterises a body **and its attached parts** into one geometry buffer.
///
/// Each part is a mesh already carrying body-space positions and atlas
/// coordinates — that is, one whose reserved region from
/// [`crate::uv::unwrap_with`] has already been applied. Baking them into the
/// same buffer is what lets one painter cover the whole avatar: an ear is
/// painted by the same arithmetic as the head beside it, because by the time
/// the painter runs there is no difference between them.
///
/// Each part brings its own mouth channel: one scalar a vertex, or empty for
/// none. A beast's jaw and tongue are the parts that carry one (#368), because
/// they are the inside of its mouth and a painter cannot tell them from the
/// head they are sunk into by position.
///
/// Dilation happens once, at the end, over everything. Doing it per part would
/// let one part's grown edge overwrite a neighbour's genuine texels.
#[must_use]
pub fn bake(
    mesh: &PolyMesh,
    uv: &UvUnwrap,
    parts: &[(&PolyMesh, Zone, &[f32])],
    size: u32,
) -> AtlasGeometry {
    if size == 0 || (uv.faces.is_empty() && parts.is_empty()) {
        return AtlasGeometry::default();
    }
    let mut geometry = draw(mesh, uv, parts, size);
    dilate(&mut geometry, DILATION);
    geometry
}

/// [`bake`] before its gutters are dilated: every texel a triangle covers or
/// touches, and nothing else.
fn draw(
    mesh: &PolyMesh,
    uv: &UvUnwrap,
    parts: &[(&PolyMesh, Zone, &[f32])],
    size: u32,
) -> AtlasGeometry {
    let mut geometry = AtlasGeometry {
        width: size,
        height: size,
        texels: vec![None; (size * size) as usize],
    };
    // How far outside the triangle that filled it each texel lies (#472): see
    // `rasterize`. One byte a texel, 1 MB at 1024 texels, dropped before the
    // gutters are dilated, which clone every texel at 36 bytes each.
    let mut ranks = vec![u8::MAX; (size * size) as usize];
    triangles(mesh, uv, parts, |zone, corners| {
        rasterize(&mut geometry, &mut ranks, zone, corners);
    });
    geometry
}

/// Hands every triangle of the body's charts, and then of each attached part,
/// to `visit` with the zone its texels take, in the order the bake draws them,
/// fanned as the renderer fans them ([`fan`]) and carrying everything
/// [`rasterize`] reads at its corners.
fn triangles(
    mesh: &PolyMesh,
    uv: &UvUnwrap,
    parts: &[(&PolyMesh, Zone, &[f32])],
    mut visit: impl FnMut(Zone, &Corners),
) {
    if !uv.faces.is_empty() {
        let normals = uv.gather(&mesh.vertex_normals());
        let positions = uv.gather(&mesh.positions);
        // Measured on the body before it was split at its seams, so a crease
        // that runs across a chart boundary is the same depth on both sides.
        let creases = uv.gather(&mesh.crease());
        for (index, face) in uv.faces.iter().enumerate() {
            let zone = uv.charts[uv.chart_of_face[index] as usize].zone;
            // The triangles the renderer draws (`PolyMesh::triangulated`), so a
            // texel is baked on the triangle that will show it.
            for triangle in fan(&positions, face) {
                visit(
                    zone,
                    &Corners {
                        uvs: triangle.map(|v| uv.uvs[v as usize]),
                        positions: triangle.map(|v| positions[v as usize]),
                        normals: triangle.map(|v| normals[v as usize]),
                        creases: triangle.map(|v| creases[v as usize]),
                        mouths: [0.0; 3],
                    },
                );
            }
        }
    }

    for &(part, zone, mouth) in parts {
        part_triangles(part, mouth, |corners| visit(zone, corners));
    }
}

/// Hands every triangle of one attached part to `visit`, using the
/// coordinates it carries and its mouth channel, if it has one.
fn part_triangles(part: &PolyMesh, mouth: &[f32], mut visit: impl FnMut(&Corners)) {
    let normals = part.shading_normals();
    if part.uvs.len() != part.positions.len() || normals.len() != part.positions.len() {
        return;
    }
    let creases = part.crease();
    let mouths = |vertex: u32| {
        if mouth.len() == part.positions.len() {
            mouth[vertex as usize]
        } else {
            0.0
        }
    };
    for face in &part.faces {
        for triangle in fan(&part.positions, face) {
            visit(&Corners {
                uvs: triangle.map(|v| part.uvs[v as usize]),
                positions: triangle.map(|v| part.positions[v as usize]),
                normals: triangle.map(|v| normals[v as usize]),
                creases: triangle.map(|v| creases[v as usize]),
                mouths: triangle.map(mouths),
            });
        }
    }
}

/// How far outside a triangle, in texels, a texel centre may sit and still be
/// filled by it: measured to the nearest point of the triangle itself.
///
/// **Conservative on purpose** (#309). A triangle owns every texel it
/// touches, not only those whose centres it contains: a chart with a
/// singularity — the arm chart's cylindrical projection at the armpit, where
/// a face lying across the arm's axis flattens to a sliver a texel tall with
/// a needle at the vertex on the axis — produced faces that covered no texel
/// centre at all, and the render sampled the empty gutter under them as
/// black. Dilation does not reach a needle's tip twenty texels out. Half the
/// texel diagonal is the smallest margin that guarantees a sliver of any
/// thickness still lands on the row it crosses; shared edges were already
/// double-written by the hairline tolerance this replaces, and the overdraw
/// into a neighbour's texels is the same width the gutter dilation grows
/// anyway.
///
/// **To the triangle, not to its edges' lines** (#472). Until then a texel
/// was in reach when it lay within the margin of all three lines its edges
/// lie on, which beyond a needle's sharp corner reaches many texels past the
/// corner itself - 360 to 780 texels a body were filled by a triangle
/// nothing of which lay within a texel of them. A texel any triangle crosses still
/// has its centre within half a diagonal of it, so #309's slivers land as
/// they did.
const COVER: f32 = 0.71;

/// How finely [`rasterize`] ranks how far outside its triangle a texel it
/// fills lies, in steps over [`COVER`]: a rank a texel, `0` inside a
/// triangle and `1` to `255` out to [`COVER`], so one byte holds it. Two
/// triangles a texel lies within one step (about three thousandths of a
/// texel) of are as near as each other, and the later drawn wins.
const RANK_STEPS: f32 = 254.0;

/// One triangle's corners, everything the rasteriser carries across it.
struct Corners {
    uvs: [Vec2; 3],
    positions: [Vec3; 3],
    normals: [Vec3; 3],
    creases: [f32; 3],
    mouths: [f32; 3],
}

/// Fills every texel a triangle covers or touches: see [`COVER`].
///
/// **A texel outside the triangle takes the triangle's nearest point** (#472):
/// what the body is at the point of the edge or the corner nearest its
/// centre. It used to take the weights of its centre clamped at zero and
/// renormalised, which is a point on the near edge seen from the far corner:
/// beside a needle - a triangle a fraction of a texel thick, whose far corner
/// lies almost on that edge - it is that corner's point whichever end of the
/// needle the texel lies at, and a needle can be a quarter of a metre long on
/// the body.
///
/// **And only where no nearer triangle has filled it**: `ranks` holds, a
/// texel, how far outside the triangle that filled it the texel lies - see
/// [`RANK_STEPS`] - and a triangle fills a texel only as near or nearer. So a
/// texel inside one triangle is never painted over by another that only
/// reaches it with its rim, and of two rims the nearer paints it, whichever
/// was drawn first; before, the last drawn did, and where two charts or two
/// folds of one chart lie within a texel of each other in the atlas it could
/// be skin from anywhere else on the body.
fn rasterize(geometry: &mut AtlasGeometry, ranks: &mut [u8], zone: Zone, corners: &Corners) {
    let Corners {
        uvs,
        positions,
        normals,
        creases,
        mouths,
    } = corners;
    let scale = Vec2::new(geometry.width as f32, geometry.height as f32);
    let pixels = uvs.map(|uv| uv * scale);

    let area = edge(pixels[0], pixels[1], pixels[2]);
    if area.abs() < 1e-9 {
        return;
    }

    let lo = pixels[0].min(pixels[1]).min(pixels[2]) - Vec2::splat(COVER);
    let hi = pixels[0].max(pixels[1]).max(pixels[2]) + Vec2::splat(COVER);
    let x0 = lo.x.floor().max(0.0) as u32;
    let y0 = lo.y.floor().max(0.0) as u32;
    let x1 = (hi.x.ceil() as i64).clamp(0, i64::from(geometry.width)) as u32;
    let y1 = (hi.y.ceil() as i64).clamp(0, i64::from(geometry.height)) as u32;
    // Each edge function over its edge's length is a signed distance in
    // texels, which is what the cover margin is measured in.
    let lengths = [
        pixels[1].distance(pixels[2]).max(f32::EPSILON),
        pixels[2].distance(pixels[0]).max(f32::EPSILON),
        pixels[0].distance(pixels[1]).max(f32::EPSILON),
    ];
    let inward = area.signum();

    for y in y0..y1 {
        for x in x0..x1 {
            let point = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let raw = Vec3::new(
                edge(pixels[1], pixels[2], point),
                edge(pixels[2], pixels[0], point),
                edge(pixels[0], pixels[1], point),
            );
            let distances = Vec3::new(
                raw.x * inward / lengths[0],
                raw.y * inward / lengths[1],
                raw.z * inward / lengths[2],
            );
            // Further than the margin outside any edge's line is further
            // from the triangle, so out of reach whatever it is nearest.
            if distances.min_element() < -COVER {
                continue;
            }
            let at = (y * geometry.width + x) as usize;
            let (rank, weights) = if distances.min_element() >= 0.0 {
                let weights = (raw / area).max(Vec3::ZERO);
                let total = weights.element_sum();
                if total <= 0.0 {
                    continue;
                }
                (0, weights / total)
            } else {
                let (distance, weights) = nearest_on_edges(&pixels, point);
                if distance > COVER {
                    continue;
                }
                (1 + (distance / COVER * RANK_STEPS) as u8, weights)
            };
            if geometry.texels[at].is_some() && rank > ranks[at] {
                continue;
            }
            ranks[at] = rank;

            let normal = (normals[0] * weights.x + normals[1] * weights.y + normals[2] * weights.z)
                .normalize_or(Vec3::Y);
            geometry.texels[at] = Some(Texel {
                position: positions[0] * weights.x
                    + positions[1] * weights.y
                    + positions[2] * weights.z,
                normal,
                crease: creases[0] * weights.x + creases[1] * weights.y + creases[2] * weights.z,
                mouth: mouths[0] * weights.x + mouths[1] * weights.y + mouths[2] * weights.z,
                zone,
            });
        }
    }
}

/// The point of the triangle `pixels`' edges nearest `point`, all in texels:
/// how far it lies from `point`, and its barycentric weights - which, for a
/// `point` outside the triangle, is its nearest point of the triangle.
///
/// Each edge's own projection, from its own corner, so a needle's long edges
/// are read as well as any other's: no product of two of its edge functions,
/// which beside a needle cancel to its rounding.
fn nearest_on_edges(pixels: &[Vec2; 3], point: Vec2) -> (f32, Vec3) {
    let mut best = (f32::INFINITY, Vec3::ZERO);
    for (from, to) in [(0, 1), (1, 2), (2, 0)] {
        let along = pixels[to] - pixels[from];
        let off = point - pixels[from];
        let t = (off.dot(along) / along.length_squared().max(f32::MIN_POSITIVE)).clamp(0.0, 1.0);
        let distance = (off - along * t).length();
        if distance < best.0 {
            let mut weights = Vec3::ZERO;
            weights[from] = 1.0 - t;
            weights[to] = t;
            best = (distance, weights);
        }
    }
    best
}

/// Twice the signed area of the triangle `a, b, c`.
fn edge(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Grows filled texels outward into the gutters.
fn dilate(geometry: &mut AtlasGeometry, passes: u32) {
    let (width, height) = (geometry.width as i64, geometry.height as i64);

    for _ in 0..passes {
        let previous = geometry.texels.clone();
        let mut grew = false;

        for y in 0..height {
            for x in 0..width {
                let here = (y * width + x) as usize;
                if previous[here].is_some() {
                    continue;
                }
                // Take the first filled neighbour rather than blending: this is
                // padding for filtering, and an averaged value between two body
                // parts belongs to neither.
                let found = [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)]
                    .into_iter()
                    .find_map(|(dx, dy)| {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx < 0 || ny < 0 || nx >= width || ny >= height {
                            return None;
                        }
                        let there = (ny * width + nx) as usize;
                        previous[there]
                    });
                if let Some(texel) = found {
                    geometry.texels[here] = Some(texel);
                    grew = true;
                }
            }
        }

        if !grew {
            break;
        }
    }
}

#[cfg(test)]
#[path = "stray_tests.rs"]
mod stray_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cage::CageConfig;
    use crate::plan::{BodyPlan, QuadrupedParams};
    use crate::rig::{Rig, SkinConfig, skin};
    use crate::uv::{UvConfig, unwrap};
    use crate::{BODY_SUBDIVISIONS, build_body};

    /// A beast's body, unwrapped and baked at this size.
    fn baked(size: u32) -> (PolyMesh, UvUnwrap, AtlasGeometry) {
        let skeleton = QuadrupedParams::default().skeleton(&crate::Composites::default());
        let mesh =
            build_body(&skeleton, &CageConfig::default(), BODY_SUBDIVISIONS).expect("builds");
        let rig = Rig::from_skeleton(&skeleton).expect("rigs");
        let zones = skin::bind(&mesh, &rig, &SkinConfig::default()).zone_map(&mesh, &rig);
        let uv = unwrap(&mesh, &rig, &zones, &UvConfig::default());
        let geometry = bake(&mesh, &uv, &[], size);
        (mesh, uv, geometry)
    }

    /// The share of the atlas the body covers.
    fn coverage(geometry: &AtlasGeometry) -> f32 {
        geometry.texels.iter().flatten().count() as f32 / geometry.texels.len() as f32
    }

    #[test]
    fn the_body_covers_most_of_the_atlas() {
        let (_, _, geometry) = baked(256);
        assert_eq!(geometry.width, 256);
        // Coverage tracks how tightly the charts packed — around 60-80% — since
        // the body fills its charts and the charts fill the atlas.
        assert!(
            coverage(&geometry) > 0.5,
            "only {:.0}% of the atlas has a body under it",
            coverage(&geometry) * 100.0
        );
    }

    #[test]
    fn every_sample_lands_on_the_body() {
        let (mesh, _, geometry) = baked(128);
        let (lo, hi) = mesh.bounds();
        let slack = (hi - lo) * 0.05;

        for texel in geometry.texels.iter().flatten() {
            assert!(
                texel.position.cmpge(lo - slack).all() && texel.position.cmple(hi + slack).all(),
                "sample at {:?} is off the body",
                texel.position
            );
            assert!(
                (texel.normal.length() - 1.0).abs() < 1e-3,
                "normal is not unit length"
            );
        }
    }

    #[test]
    fn zones_survive_into_texture_space() {
        let (_, uv, geometry) = baked(256);
        let charted: Vec<Zone> = uv.charts.iter().map(|chart| chart.zone).collect();

        for zone in &charted {
            assert!(
                geometry
                    .texels
                    .iter()
                    .flatten()
                    .any(|texel| texel.zone == *zone),
                "{zone:?} has a chart but no texels"
            );
        }
    }

    #[test]
    fn dilation_fills_the_gutters() {
        let (mesh, uv, grown) = baked(128);
        let bare = coverage(&draw(&mesh, &uv, &[], 128));
        assert!(
            coverage(&grown) > bare,
            "dilation must grow coverage past {bare:.3}"
        );
    }

    #[test]
    fn baking_is_deterministic() {
        let (_, _, first) = baked(64);
        let (_, _, second) = baked(64);
        assert_eq!(first, second);
    }

    #[test]
    fn a_zero_sized_atlas_bakes_to_nothing() {
        let (mesh, uv, _) = baked(32);
        assert_eq!(bake(&mesh, &uv, &[], 0), AtlasGeometry::default());
    }
}
