//! Polygon mesh container shared by the cage builder and the subdivider.
//!
//! Faces are arbitrary convex polygons wound counter-clockwise when viewed from
//! outside the surface, so a swept quad tube and a triangulated hull patch can
//! live in one mesh. [`PolyMesh::manifold_report`] is the workhorse diagnostic:
//! a correct body cage is a closed, consistently wound 2-manifold, and every
//! stage of the pipeline is checked against that.
//!
//! ## Vertex attributes
//!
//! Positions are not enough to draw with. A mesh may carry four further
//! **channels** — texture coordinates, normals, skin influences, and colours —
//! each of which is either *absent* (empty) or exactly as long as `positions`.
//! Nothing is forced to carry them: a control cage has no use for UVs, and the
//! joint hulls it is built from would have nothing sensible to put there.
//!
//! Every operation that changes the vertex list keeps that invariant. In
//! particular [`PolyMesh::append`] pads whichever side is missing a channel the
//! other has, so merging a UV-mapped part into an un-mapped one cannot silently
//! shift every coordinate after the join — which is the failure mode parallel
//! arrays are famous for.
//!
//! ## Seams
//!
//! A tube's texture coordinates wrap: the last column of faces runs from `u`
//! near one back round to zero. Splitting the vertices that straddle it is the
//! only fix, and it costs the mesh its closed-manifold property — so it is not
//! done at build time. Authoring meshes stay closed and shareable;
//! [`PolyMesh::split_uv_seams`] makes the render-ready copy.

use glam::{Mat4, Vec2, Vec3};
use std::collections::HashMap;
use std::fmt::Write as _;

use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// The two ends of an edge, in the order that makes both its faces agree.
///
/// A shared edge is visited once from each side, in opposite directions. Keying
/// on the ordered pair is what lets the second visit find the midpoint the first
/// one made, instead of building a duplicate and tearing the surface along it.
fn edge_key(a: u32, b: u32) -> (u32, u32) {
    if a < b { (a, b) } else { (b, a) }
}

/// Where [`PolyMesh::refine_curved_graded`] splits one side of a face it
/// takes as a quad, by place in the face's own ring.
#[derive(Clone, Copy)]
enum QuadSplit {
    /// At the extra corner in this place.
    At(usize),
    /// At a new midpoint of the edge that starts in this place.
    Edge(usize),
}

/// A face as [`PolyMesh::refine_curved_graded`] reads it: the places of its
/// four corners in its ring, in ring order, and where each side from one
/// corner to the next is split.
struct QuadPlan {
    corners: [usize; 4],
    splits: [QuadSplit; 4],
}

/// How tight a fold [`PolyMesh::crease`] calls fully creased, in metres.
///
/// A curvature radius, not a gain, and that is what makes the measure independent
/// of how finely anything is tessellated. The discrete estimate below recovers a
/// mean curvature in reciprocal metres; multiplying by a length turns it into a
/// number, and the length says which folds count. Measured against cylindrical
/// arcs of known radius, a fold of radius `r` reads `CREASE_FOLD / 4r`: at
/// `0.035` anything tighter than 9 mm shades fully, the fillet where a jaw meets
/// a neck reads about `0.3`, and a curve on the scale of a waist stays near zero.
///
/// Tessellation independence is not academic here. The body is subdivided and
/// the attached parts are not, so a measure that scaled with edge length would
/// read the same physical fold differently on either side of a wrist — and put a
/// shading seam exactly where a hand meets an arm. It holds for surfaces that
/// curve smoothly, which is what a subdivided body is; a hard fold is a curvature
/// singularity and reads sharper the more finely it is cut, which is correct but
/// means nothing here reads a hard edge as a cavity by accident.
const CREASE_FOLD: f32 = 0.035;

/// How much of the tangent-plane correction a curved refinement takes, and it
/// is the fraction that turns a chord back into an arc.
///
/// [`PolyMesh::refine_curved`] places a new vertex by projecting the plain
/// midpoint onto the tangent plane of each corner it comes from and averaging;
/// taken whole that overshoots, because a tangent plane leaves the surface
/// faster than the surface does. The fraction that lands exactly on a circle
/// falls out of the arithmetic and does not have to be tuned.
///
/// For an edge whose two corners sit at ±φ on a circle of radius `r`, the
/// midpoint is at `r·cos φ` and the averaged correction is `r·cos φ·sin²φ`, so
/// the fraction that restores `r` is `(1 − cos φ) / (cos φ·sin²φ)`. For a quad
/// centroid on a sphere the same sum gives `1 / (cos²φ·(1 + cos²φ))`. Both are
/// one half as the facets get small, and both are within three percent of it at
/// the 22.5° facets the head arrives with:
///
/// ```text
///   facet     edge rule   centroid rule
///   22.5°       0.515         0.530
///   11.25°      0.504         0.507
///    5.6°       0.501         0.502
/// ```
///
/// So one half, for both, and a surface refined twice is within a part in a
/// thousand of round. Overshoot is the failure mode that matters — a lift past
/// the arc puts a bulge in the middle of every facet, which is the faceting
/// back again with its phase inverted — and one half is under the exact figure
/// at every scale rather than over it.
const ROUND: f32 = 0.5;

/// A vertex's bone influences, strongest first — one entry of [`PolyMesh::skin`].
pub type VertexSkin = [Influence; MAX_INFLUENCES];

/// A polygon soup with shared vertices.
///
/// See the [module documentation](self#vertex-attributes) for the rule every
/// attribute channel obeys.
/// Under `serde-avatar` this type's `Serialize`/`Deserialize` are written by
/// hand in [`crate::mesh_serde`], not derived: a derived impl sends every
/// scalar of every channel tagged individually, which is most of a payload.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PolyMesh {
    /// Vertex positions, indexed by the entries of [`PolyMesh::faces`].
    pub positions: Vec<Vec3>,
    /// Face loops, each a counter-clockwise ring of indices into `positions`.
    pub faces: Vec<Vec<u32>>,
    /// Texture coordinate per vertex, or empty when the mesh carries none.
    pub uvs: Vec<Vec2>,
    /// Explicit normal per vertex, or empty to derive them from the surface.
    ///
    /// Worth carrying only where the derived ones would be wrong: after a seam
    /// split, neighbouring copies of one vertex are no longer joined, so
    /// [`PolyMesh::vertex_normals`] would crease the surface along every seam.
    pub normals: Vec<Vec3>,
    /// Bone influences per vertex, or empty when the mesh is not skinned.
    pub skin: Vec<VertexSkin>,
    /// **sRGB** colour per vertex, or empty when the mesh is untinted.
    ///
    /// This is what lets parts of one material merge into a single draw and
    /// still differ: every lock of hair is its own shade, and drawn as one solid
    /// in one colour a head of hair reads as a helmet.
    ///
    /// **sRGB, not linear.** It is the same space
    /// everything else on a body is authored in — [`crate::texture::skin`] says
    /// so for the melanin ramp, [`crate::hair::style::melanin`] is picked by
    /// eye, [`crate::dress::dye`] mixes by eye, and `examples/render` decodes
    /// with `to_linear` before it lights anything. A renderer that hands these
    /// to a linear channel unchanged draws them two to four times too bright in
    /// the midtones: a mid-blue iris becomes a pale bead, and dark hair milk
    /// chocolate.
    pub colours: Vec<Vec3>,
}

impl PolyMesh {
    /// An empty mesh.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of vertices.
    #[must_use]
    pub fn vertex_count(&self) -> usize {
        self.positions.len()
    }

    /// Number of faces.
    #[must_use]
    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    /// Appends a vertex and returns its index.
    ///
    /// Any channel the mesh already carries grows with it, so the invariant
    /// holds however a mesh is built up.
    pub fn push_vertex(&mut self, position: Vec3) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(position);
        self.pad_channels();
        index
    }

    /// Appends a vertex carrying a texture coordinate, and returns its index.
    ///
    /// Starts the UV channel if the mesh had none, back-filling the vertices
    /// already present.
    pub fn push_uv_vertex(&mut self, position: Vec3, uv: Vec2) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(position);
        self.uvs.resize(index as usize, Vec2::ZERO);
        self.uvs.push(uv);
        self.pad_channels();
        index
    }

    /// Appends a face loop.
    pub fn push_face(&mut self, face: impl Into<Vec<u32>>) {
        self.faces.push(face.into());
    }

    /// Grows every non-empty channel to one entry per vertex.
    fn pad_channels(&mut self) {
        let vertices = self.positions.len();
        if !self.uvs.is_empty() {
            self.uvs.resize(vertices, Vec2::ZERO);
        }
        if !self.normals.is_empty() {
            self.normals.resize(vertices, Vec3::Y);
        }
        if !self.skin.is_empty() {
            self.skin.resize(vertices, VertexSkin::default());
        }
        if !self.colours.is_empty() {
            self.colours.resize(vertices, Vec3::ONE);
        }
    }

    /// Whether every channel present has one entry per vertex.
    ///
    /// The invariant the whole module rests on, asserted in tests rather than
    /// checked on every call.
    #[must_use]
    pub fn channels_are_consistent(&self) -> bool {
        let vertices = self.positions.len();
        let fits = |len: usize| len == 0 || len == vertices;
        fits(self.uvs.len())
            && fits(self.normals.len())
            && fits(self.skin.len())
            && fits(self.colours.len())
    }

    /// Attaches texture coordinates.
    ///
    /// # Panics
    ///
    /// Panics if `uvs` is neither empty nor one per vertex. A mismatch is a
    /// generator bug, not bad input: nothing downstream could do anything
    /// sensible with a half-mapped mesh.
    #[track_caller]
    pub fn set_uvs(&mut self, uvs: Vec<Vec2>) {
        assert!(
            uvs.is_empty() || uvs.len() == self.positions.len(),
            "{} uvs for {} vertices",
            uvs.len(),
            self.positions.len()
        );
        self.uvs = uvs;
    }

    /// Attaches explicit normals.
    ///
    /// # Panics
    ///
    /// Panics if `normals` is neither empty nor one per vertex.
    #[track_caller]
    pub fn set_normals(&mut self, normals: Vec<Vec3>) {
        assert!(
            normals.is_empty() || normals.len() == self.positions.len(),
            "{} normals for {} vertices",
            normals.len(),
            self.positions.len()
        );
        self.normals = normals;
    }

    /// Attaches bone influences.
    ///
    /// # Panics
    ///
    /// Panics if `skin` is neither empty nor one per vertex.
    #[track_caller]
    pub fn set_skin(&mut self, skin: Vec<VertexSkin>) {
        assert!(
            skin.is_empty() || skin.len() == self.positions.len(),
            "{} skin entries for {} vertices",
            skin.len(),
            self.positions.len()
        );
        self.skin = skin;
    }

    /// Binds every vertex rigidly to one joint.
    ///
    /// How an attached part joins the body's skinned mesh: a hand does not
    /// deform, it rides the wrist, and saying so is all the skinning it needs.
    pub fn bind_rigidly(&mut self, joint: u16) {
        let mut influences = VertexSkin::default();
        influences[0] = Influence { joint, weight: 1.0 };
        self.skin = vec![influences; self.positions.len()];
    }

    /// Whether it has no vertices at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    /// Paints every vertex one colour.
    pub fn paint(&mut self, colour: Vec3) {
        self.colours = vec![colour; self.positions.len()];
    }

    /// Attaches a colour per vertex.
    ///
    /// # Panics
    ///
    /// Panics if `colours` is neither empty nor one per vertex.
    #[track_caller]
    pub fn set_colours(&mut self, colours: Vec<Vec3>) {
        assert!(
            colours.is_empty() || colours.len() == self.positions.len(),
            "{} colours for {} vertices",
            colours.len(),
            self.positions.len()
        );
        self.colours = colours;
    }

    /// The mesh's normals: the explicit ones if it carries any, else derived.
    #[must_use]
    pub fn shading_normals(&self) -> Vec<Vec3> {
        if self.normals.is_empty() {
            self.vertex_normals()
        } else {
            self.normals.clone()
        }
    }

    /// A copy of this mesh with every vertex transformed.
    ///
    /// A mirroring transform reverses each face's winding to match, so a
    /// left-handed copy of a right-handed part still faces outward. Normals go
    /// through the inverse transpose, which handles the mirror as well as any
    /// non-uniform scale; texture coordinates, influences and colours are
    /// properties of the vertex rather than of where it sits, and ride along
    /// unchanged.
    #[must_use]
    pub fn transformed(&self, transform: Mat4) -> PolyMesh {
        let mirrored = transform.determinant() < 0.0;
        let reorient = transform.inverse().transpose();
        PolyMesh {
            positions: self
                .positions
                .iter()
                .map(|&point| transform.transform_point3(point))
                .collect(),
            faces: self
                .faces
                .iter()
                .map(|face| {
                    if mirrored {
                        face.iter().rev().copied().collect()
                    } else {
                        face.clone()
                    }
                })
                .collect(),
            normals: self
                .normals
                .iter()
                .map(|&normal| reorient.transform_vector3(normal).normalize_or(normal))
                .collect(),
            uvs: self.uvs.clone(),
            skin: self.skin.clone(),
            colours: self.colours.clone(),
        }
    }

    /// Drops every vertex no face uses, renumbering the faces.
    ///
    /// A cut — the wrist weld removing the arm's stub surface (#297) — leaves
    /// its faces' corners behind, and an orphaned vertex still costs its
    /// position, texture coordinate, normal and four influences in every
    /// buffer downstream. Channels that are present are filtered in step; ones
    /// that are empty stay empty.
    pub fn compact(&mut self) {
        let mut used = vec![false; self.positions.len()];
        for face in &self.faces {
            for &corner in face {
                used[corner as usize] = true;
            }
        }
        if used.iter().all(|&u| u) {
            return;
        }
        let mut renumbered = vec![0u32; self.positions.len()];
        let mut kept = 0u32;
        for (vertex, &used) in used.iter().enumerate() {
            renumbered[vertex] = kept;
            kept += u32::from(used);
        }
        fn keep<T>(attribute: &mut Vec<T>, used: &[bool]) {
            let mut index = 0;
            attribute.retain(|_| {
                let keep = used[index];
                index += 1;
                keep
            });
        }
        keep(&mut self.positions, &used);
        if !self.uvs.is_empty() {
            keep(&mut self.uvs, &used);
        }
        if !self.normals.is_empty() {
            keep(&mut self.normals, &used);
        }
        if !self.skin.is_empty() {
            keep(&mut self.skin, &used);
        }
        if !self.colours.is_empty() {
            keep(&mut self.colours, &used);
        }
        for face in &mut self.faces {
            for corner in face {
                *corner = renumbered[*corner as usize];
            }
        }
    }

    /// Appends another mesh, re-indexing its faces.
    ///
    /// Channels are unioned: one the other mesh carries and this one does not is
    /// started here with defaults for the vertices already present, and one this
    /// mesh carries and the other does not is padded out over the new vertices.
    /// The alternative — dropping the channel, or letting the arrays fall out of
    /// step — turns a merge into silently wrong texturing.
    pub fn append(&mut self, other: &PolyMesh) {
        let base = self.positions.len() as u32;
        let joined = self.positions.len() + other.positions.len();
        self.positions.extend_from_slice(&other.positions);
        self.faces.extend(
            other
                .faces
                .iter()
                .map(|face| face.iter().map(|index| index + base).collect::<Vec<u32>>()),
        );

        merge_channel(&mut self.uvs, &other.uvs, base as usize, joined, Vec2::ZERO);
        merge_channel(
            &mut self.normals,
            &other.normals,
            base as usize,
            joined,
            Vec3::Y,
        );
        merge_channel(
            &mut self.skin,
            &other.skin,
            base as usize,
            joined,
            VertexSkin::default(),
        );
        merge_channel(
            &mut self.colours,
            &other.colours,
            base as usize,
            joined,
            Vec3::ONE,
        );
    }

    /// A copy whose texture coordinates no longer wrap across a seam.
    ///
    /// A face straddling the wrap has its corners bunched at both ends of `u`
    /// with nothing in between; the low ones are duplicated with `u` lifted by a
    /// whole turn, which makes the face continuous again. The same trick the
    /// body's unwrap uses, applied to parts that were built as closed solids.
    ///
    /// Emptiness in the middle is what identifies the wrap, and it is the reason
    /// this looks for a *gap* rather than a wide span. A tube's end cap also
    /// spans the whole of `u` — its corners sit at every angle around the ring
    /// at once — but they are spread evenly, because it is a pole and not a
    /// seam. Lifting half of one only moves the smear. Caps are therefore left
    /// as they are: see the note on end caps in [`crate::prim`].
    ///
    /// The result is **not** a closed manifold — a seam is a cut — so this is
    /// the last step before drawing, never part of authoring. A mesh carrying no
    /// UVs is returned unchanged.
    #[must_use]
    pub fn split_uv_seams(&self) -> PolyMesh {
        if self.uvs.is_empty() {
            return self.clone();
        }
        let mut out = self.clone();
        out.faces.clear();
        // One duplicate per original vertex at most: every straddling face lifts
        // the same corners by the same whole turn.
        let mut lifted: HashMap<u32, u32> = HashMap::new();

        for face in &self.faces {
            let Some(below) = wrap_threshold(face, &self.uvs) else {
                out.faces.push(face.clone());
                continue;
            };
            let mapped: Vec<u32> = face
                .iter()
                .map(|&corner| {
                    if self.uvs[corner as usize].x > below {
                        return corner;
                    }
                    *lifted.entry(corner).or_insert_with(|| {
                        let at = out.positions.len() as u32;
                        out.positions.push(self.positions[corner as usize]);
                        out.uvs
                            .push(self.uvs[corner as usize] + Vec2::new(1.0, 0.0));
                        if !out.normals.is_empty() {
                            out.normals.push(self.normals[corner as usize]);
                        }
                        if !out.skin.is_empty() {
                            out.skin.push(self.skin[corner as usize]);
                        }
                        if !out.colours.is_empty() {
                            out.colours.push(self.colours[corner as usize]);
                        }
                        at
                    })
                })
                .collect();
            out.faces.push(mapped);
        }

        out
    }

    /// A copy with every texture coordinate mapped into `rect`.
    ///
    /// How a part takes its place in the shared atlas: it is generated in its own
    /// unit square and moved into the region reserved for it, so the generator
    /// never has to know what else is being packed alongside.
    #[must_use]
    pub fn uvs_within(&self, min: Vec2, size: Vec2) -> PolyMesh {
        let mut out = self.clone();
        for uv in &mut out.uvs {
            *uv = min + *uv * size;
        }
        out
    }

    /// Fraction of faces that are quads, in `0.0..=1.0` (`1.0` for an empty mesh).
    ///
    /// Catmull-Clark drives this to `1.0` after a single level, so it doubles as
    /// a check that the subdivider ran.
    #[must_use]
    pub fn quad_fraction(&self) -> f32 {
        if self.faces.is_empty() {
            return 1.0;
        }
        let quads = self.faces.iter().filter(|f| f.len() == 4).count();
        quads as f32 / self.faces.len() as f32
    }

    /// Centroid of face `index`, or the origin if the face is empty.
    #[must_use]
    pub fn face_centroid(&self, index: usize) -> Vec3 {
        let face = &self.faces[index];
        if face.is_empty() {
            return Vec3::ZERO;
        }
        let sum: Vec3 = face.iter().map(|&i| self.positions[i as usize]).sum();
        sum / face.len() as f32
    }

    /// Axis-aligned bounds as `(min, max)`, or `(ZERO, ZERO)` when empty.
    #[must_use]
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut iter = self.positions.iter().copied();
        let Some(first) = iter.next() else {
            return (Vec3::ZERO, Vec3::ZERO);
        };
        iter.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    /// Smooth per-vertex normals: each face's plane, weighted by the angle the
    /// face subtends at the vertex (#116, in the body below).
    ///
    /// The plane is the face's whole area vector, so it does not depend on how
    /// the face is fanned for drawing ([`fan`]).
    #[must_use]
    pub fn vertex_normals(&self) -> Vec<Vec3> {
        let mut normals = vec![Vec3::ZERO; self.positions.len()];
        for face in &self.faces {
            if face.len() < 3 {
                continue;
            }
            let anchor = self.positions[face[0] as usize];
            // The un-normalised cross product is twice the triangle's area, so
            // summing them gives the face's plane and its area together.
            let weighted: Vec3 = (1..face.len() - 1)
                .map(|corner| {
                    let a = self.positions[face[corner] as usize] - anchor;
                    let b = self.positions[face[corner + 1] as usize] - anchor;
                    a.cross(b)
                })
                .sum();
            let Some(plane) = weighted.try_normalize() else {
                continue;
            };
            // **Weighted by the ANGLE the face subtends at each corner, not by
            // its area** (#116). Area weighting is the cheaper thing and it is
            // wrong in exactly one place, which happens to be the place that
            // matters: at a crease, the larger face on one side outvotes the
            // smaller one on the other, and the average tips until it points
            // ALONG the crease and so into the material. Measured on the
            // eight-point cage, twelve vertices of 8,974 were buried inside
            // their own body at every distance — ten in the crotch notch and
            // two under the nose, both concave saddles.
            //
            // It is not a shading complaint. `Garment::cut` offsets its shells
            // along these normals, so a garment vertex at the crotch was pushed
            // INSIDE the skin, which is the whole premise of the dress module
            // failing exactly where the cloth is. #117 counted 24 to 40 tangled
            // corners per body from the same crease.
            //
            // Angle weighting is the standard remedy and costs a dot product
            // and an acos per corner. It is also invariant to how a quad
            // happens to be split, which area weighting is not.
            let corners = face.len();
            for (corner, &index) in face.iter().enumerate() {
                let here = self.positions[index as usize];
                let before = self.positions[face[(corner + corners - 1) % corners] as usize];
                let after = self.positions[face[(corner + 1) % corners] as usize];
                let angle = match (
                    (before - here).try_normalize(),
                    (after - here).try_normalize(),
                ) {
                    (Some(back), Some(forth)) => back.dot(forth).clamp(-1.0, 1.0).acos(),
                    // A degenerate corner subtends nothing and votes for
                    // nothing, rather than voting for whatever the last
                    // normalisation left in the register.
                    _ => 0.0,
                };
                normals[index as usize] += plane * angle;
            }
        }
        for normal in &mut normals {
            *normal = normal.normalize_or(Vec3::Y);
        }
        normals
    }

    /// Splits the selected faces into four, leaving the rest of the mesh alone.
    ///
    /// Resolution where it is needed and nowhere else. A face has to be carried
    /// by the surface it is part of, and the head arrives from the cage as a
    /// four-sided tube: subdivided twice it is 189 faces with a **mean edge of
    /// 24 mm**, while a brow ridge is 10 mm tall and a nose one quad wide. There
    /// is nothing there to shape. Subdividing the whole body again would
    /// buy that at four times the triangles everywhere, most of them on a shin.
    ///
    /// **Linear, not smooth.** New vertices are plain midpoints and centroids
    /// and no existing vertex moves, so this adds places to put detail without
    /// changing the shape. That separation is the point: refining and reshaping
    /// in one step makes it impossible to tell which of them moved a silhouette.
    ///
    /// **And what the separation costs is a whole class of defect.** A
    /// midpoint on a chord is still on the chord, so this cannot round anything:
    /// on a surface that is already a polygon it hands every facet three more
    /// vertices sharing one normal and compresses all of the curvature into the
    /// coarse rows, which shades FLATTER the more of it you buy. Reach for
    /// [`PolyMesh::refine_curved`] wherever the surface being split is meant to
    /// be round, and for this one where a shape has to be held exactly.
    ///
    /// **No T-junctions.** An unselected face that borders a selected one takes
    /// the new edge midpoints into its own corner list and becomes an n-gon,
    /// rather than being left with a vertex hanging in the middle of one of its
    /// edges — which is a crack the moment anything shades or deforms it.
    ///
    /// Positions only, like [`crate::subdiv::catmull_clark`], because like it
    /// this belongs to the rest mesh before anything is bound or unwrapped: a
    /// vertex that does not exist yet cannot have been given a weight or a
    /// texel. `selected` is indexed by face; a shorter slice refines nothing
    /// past its end.
    ///
    /// Use [`PolyMesh::refine_curved`] where the surface being split is meant
    /// to be round; the paragraph on linearity above is what that one exists
    /// to undo.
    #[must_use]
    pub fn refine(&self, selected: &[bool]) -> PolyMesh {
        self.refined(selected, 0.0, None, None)
    }

    /// The same split, with the new vertices placed on the surface's own
    /// curvature instead of on the chord.
    ///
    /// **A linear split adds sampling and no shape, and on a surface that is
    /// already a polygon that makes the faceting worse rather than better.**
    /// The head arrives from the cage as a sixteen-sided tube. Every
    /// midpoint [`PolyMesh::refine`] adds sits ON one of those sixteen chords,
    /// and `face::skull`'s shaping is an anisotropic scaling of the section it
    /// is handed — so the chord maps to a chord and stays flat. Measured round
    /// the built head with `examples/chinprofile --ring`, a section turned 0.0°
    /// through four consecutive samples and then 19 to 23° in one, at every
    /// multiple of 22.5°: eight refinement passes bought the lower face no
    /// curvature at all, only more vertices sharing each facet's single normal.
    /// That is exactly what the eye reported as flat planes meeting at a hard
    /// edge from the zygomatic down to the jaw, and it got worse with each pass
    /// because a coarse polygon at least varies its normal every corner.
    ///
    /// So a new vertex is lifted onto the tangent planes of the corners it
    /// comes from — the surface's own normals are what say how it curves — and
    /// no existing vertex moves, so the split still interpolates and the mesh
    /// still cannot crack.
    ///
    /// `ROUND` is derived rather than tuned: half the tangent-plane
    /// correction reproduces a circular arc, on both the edge midpoints and the
    /// face centroids. See its own docstring for the arithmetic.
    #[must_use]
    pub fn refine_curved(&self, selected: &[bool]) -> PolyMesh {
        self.refined(selected, ROUND, None, None)
    }

    /// The curved split in ONE direction: each selected quad is cut in two
    /// across `axis`, halving it along `axis` and leaving its extent across
    /// `axis` as it was (#189).
    ///
    /// **Because a quad split one per corner keeps its aspect, and the head's
    /// are not square.** [`PolyMesh::refine_curved`] quarters a face, so a cell
    /// that arrives 2:1 leaves 2:1 however many passes follow, and a band that
    /// needs only the long direction halved pays for both. Measured on the
    /// default body, `face::skull`'s second nose-base pass took the mouth band
    /// from 1.43 mm across and 4.51 down to 0.71 by 2.25 for 5,042 triangles,
    /// when the lip terms that wanted it are narrow in HEIGHT. This halves the
    /// long direction alone, for one new quad a face where a quartering costs
    /// three: 1.42 by 2.25 there for 1,778.
    ///
    /// **Which way is "along" is asked of each quad, not of the mesh**: of its
    /// two pairs of opposite edges, the pair that runs closer to `axis` is the
    /// one cut, at the same lifted midpoints the curved split puts there, and a
    /// new edge joins the two. On a tube swept up a bone that is the bone's
    /// direction, so neighbouring quads agree about it.
    ///
    /// **No T-junctions, by the same rule as the quartering split, and two
    /// directional splits side by side never make one.** Two halved quads
    /// beside each other share the edge they both cut, so they share its
    /// midpoint; one above the other share an edge neither cuts. Any face that
    /// DOES find a new midpoint on one of its uncut edges - an unselected
    /// neighbour, or one half of a quad that disagrees with the quad beside it
    /// about which way is along - takes it into its corner list and becomes an
    /// n-gon, exactly as the quartering split's band edges do. A selected face
    /// that is not a quad, which an earlier pass may have left at a band edge,
    /// has no pair of opposite edges to choose between and is quartered.
    ///
    /// An `axis` with no direction (zero, or not finite) has no "along" to
    /// ask of any quad, and the split is [`PolyMesh::refine_curved`]'s: every
    /// selected face quartered.
    #[must_use]
    pub fn refine_curved_along(&self, selected: &[bool], axis: Vec3) -> PolyMesh {
        self.refined(selected, ROUND, axis.try_normalize(), None)
    }

    /// [`PolyMesh::refine_curved_along`]'s one-way split with plain midpoints:
    /// each selected quad halved along `axis`, every new vertex on the chord it
    /// cuts, so the surface is exactly what it was with more rows on it.
    ///
    /// For a pass that shapes the rows itself once they exist (#515,
    /// `face::skull::shape_chin_pad`): a lifted midpoint would move the shape
    /// that pass measures before it moves anything.
    #[must_use]
    pub fn refine_along(&self, selected: &[bool], axis: Vec3) -> PolyMesh {
        self.refined(selected, 0.0, axis.try_normalize(), None)
    }

    /// [`PolyMesh::refine_along`]'s split at a height of the caller's choosing
    /// instead of halfway: each selected quad is cut across `axis` where the
    /// plane `axis · p = at` crosses the two edges it cuts, so the new row lies
    /// on that plane, and every new vertex is on the chord it cuts, so the
    /// surface is exactly what it was.
    ///
    /// For a pass that needs a row of vertices at a height it has measured
    /// (#515, `face::skull::shape_chin_pad` puts one through the chin's
    /// anchor): the turn of a polygon profile can only be at one of its
    /// vertices, so a turn wanted at a height needs a row there.
    ///
    /// An edge the plane does not cross is cut at its midpoint, and a selected
    /// face that is not a quad is left whole: neither has a row on the plane to
    /// give. An `axis` with no direction cuts nothing.
    #[must_use]
    pub fn cut_along(&self, selected: &[bool], axis: Vec3, at: f32) -> PolyMesh {
        let Some(axis) = axis.try_normalize() else {
            return self.clone();
        };
        let quads: Vec<bool> = self
            .faces
            .iter()
            .enumerate()
            .map(|(face, corners)| {
                selected.get(face).copied().unwrap_or(false) && corners.len() == 4
            })
            .collect();
        self.refined(&quads, 0.0, Some(axis), Some(at))
    }

    /// The faces of `selected` that [`PolyMesh::refine_along`] can halve
    /// along `axis` without giving a face that already has more than four
    /// corners another one: quads alone, and of those only the ones whose
    /// neighbours across the two edges the halving cuts have four corners or
    /// fewer.
    ///
    /// For a pass that halves the rows of a region a second time (#531,
    /// `face::skull::shape_chin_pad`). A face that is not a quad cannot be
    /// halved, only quartered, so a selection that leaves it out feeds it the
    /// midpoint of every halved face beside it. One narrow face of the
    /// default chin, 1.2 mm across with three extra corners on its sides
    /// already, took two more and fanned from its corner into a 1.3 degree
    /// sliver, which shaded as a notch where the pass bends the surface. Its
    /// neighbours are left whole instead, and the midpoints beside them go to
    /// quads, as their first extra corner.
    #[must_use]
    pub fn halvable_along(&self, selected: &[bool], axis: Vec3) -> Vec<bool> {
        let Some(axis) = axis.try_normalize() else {
            return vec![false; self.faces.len()];
        };
        let mut faces_at: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (index, face) in self.faces.iter().enumerate() {
            for (corner, &a) in face.iter().enumerate() {
                let b = face[(corner + 1) % face.len()];
                faces_at.entry(edge_key(a, b)).or_default().push(index);
            }
        }
        self.faces
            .iter()
            .enumerate()
            .map(|(index, face)| {
                if !selected.get(index).copied().unwrap_or(false) || face.len() != 4 {
                    return false;
                }
                let start = self.cut_start(face, axis);
                [start, start + 2].into_iter().all(|corner| {
                    let edge = edge_key(face[corner], face[(corner + 1) % 4]);
                    faces_at.get(&edge).is_none_or(|beside| {
                        beside.iter().all(|&other| self.faces[other].len() <= 4)
                    })
                })
            })
            .collect()
    }

    /// [`PolyMesh::refine_curved`]'s quartering, for a selection whose faces a
    /// finer neighbour has already given extra corners (#517).
    ///
    /// **Every face with more than four corners in this mesh is a quad that a
    /// neighbour's split fed midpoints**: [`crate::subdiv::catmull_clark`]
    /// makes quads alone, and a split makes more corners only by handing a
    /// midpoint to the face across an edge it cut. Quartered about its
    /// centroid, as [`PolyMesh::refine_curved`] quarters it, such a face makes
    /// one quad per corner, and the quads along the side that holds the extra
    /// corners are slivers. Under the jaw, where the flank's face passes end
    /// two splits finer than the neck below them, the neck's own pass shaded
    /// them as a comb of streaks down the side of the neck.
    ///
    /// So here a face is split as the quad it is. Its four corners are the
    /// four where its outline turns most, and the corners between them lie
    /// along its sides. Each side is split at the extra corner nearest its
    /// middle when one is within a fifth of the side's length of it, which is
    /// exactly where a neighbour split once or more put one, and otherwise at
    /// a new midpoint of the edge across its middle. The four quarters meet at
    /// a point lifted from the four corners' mean. Each quarter keeps the extra
    /// corners of its two outer half-sides, so a face beside one split finer
    /// meets it corner for corner, and the next pass that takes it finds its
    /// sides already split where it would split them.
    ///
    /// A quad with no extra corners is quartered exactly as
    /// [`PolyMesh::refine_curved`] quarters it. A face whose outline does not
    /// read as four corners with nearly straight runs between them is
    /// quartered about its centroid, as before.
    #[must_use]
    pub fn refine_curved_graded(&self, selected: &[bool]) -> PolyMesh {
        self.graded(selected, &[], None)
    }

    /// [`PolyMesh::refine_curved_graded`]'s split, halving instead of
    /// quartering each selected quad that runs long along `axis` and that
    /// `halve` holds (#525).
    ///
    /// **A quartering keeps a cell's aspect, so a band whose cells arrive tall
    /// pays for a width it does not need**: [`PolyMesh::refine_curved_along`]'s
    /// argument, for the graded split. A selected face is halved when it is a
    /// quad with no extra corner, `halve` holds it, and its two sides that run
    /// closer to `axis` are more than √2 times as long as its other two. A cell
    /// `a` times as long as it is wide comes out `a / 2` times as long, which
    /// is squarer than it went in only for `a` past √2. It is cut across its
    /// middle, at the midpoints of those two sides, lifted as the quartering
    /// lifts them.
    ///
    /// **A face with extra corners is quartered whatever `halve` says.** A
    /// finer neighbour fed it those corners, and halved it keeps them on its
    /// uncut sides, in two faces that fan into slivers: halving such faces
    /// faceted the jaw's angle under the ear on the default body. Quartered,
    /// it spreads them over four faces, as the graded split does. Every face
    /// that is not halved is split exactly as that split splits it.
    #[must_use]
    pub(crate) fn refine_curved_graded_along(
        &self,
        selected: &[bool],
        halve: &[bool],
        axis: Vec3,
    ) -> PolyMesh {
        self.graded(selected, halve, axis.try_normalize())
    }

    /// Both graded splits: `halve` and `axis` are
    /// [`PolyMesh::refine_curved_graded_along`]'s, and with no `axis` every
    /// selected face is quartered.
    fn graded(&self, selected: &[bool], halve: &[bool], axis: Option<Vec3>) -> PolyMesh {
        let chosen = |face: usize| selected.get(face).copied().unwrap_or(false);
        if !(0..self.faces.len()).any(chosen) {
            return self.clone();
        }
        let normals = self.vertex_normals();
        let lifted = |at: Vec3, corners: &[u32]| {
            let pull: Vec3 = corners
                .iter()
                .map(|&corner| {
                    let normal = normals[corner as usize];
                    -(at - self.positions[corner as usize]).dot(normal) * normal
                })
                .sum();
            at + pull * (ROUND / corners.len() as f32)
        };
        let plans: Vec<Option<QuadPlan>> = self
            .faces
            .iter()
            .enumerate()
            .map(|(index, face)| {
                if chosen(index) {
                    self.quad_plan(face)
                } else {
                    None
                }
            })
            .collect();
        // Which pair of sides each halved quad cuts: `Some(0)` the sides that
        // start at its corners 0 and 2, `Some(1)` at 1 and 3, and `None`
        // quarters the face. Asked once, so the walk that makes the midpoints
        // and the walk that builds the faces agree.
        let halves: Vec<Option<usize>> = self
            .faces
            .iter()
            .enumerate()
            .map(|(index, face)| {
                let axis = axis?;
                if !chosen(index) || face.len() != 4 || !halve.get(index).copied().unwrap_or(false)
                {
                    return None;
                }
                let side = |at: usize| {
                    self.positions[face[(at + 1) % 4] as usize] - self.positions[face[at] as usize]
                };
                let pair = self.cut_start(face, axis);
                let along = side(pair).length() + side(pair + 2).length();
                let across = side(pair + 1).length() + side((pair + 3) % 4).length();
                (along > std::f32::consts::SQRT_2 * across).then_some(pair)
            })
            .collect();

        // **The edges the selection shares with a face it leaves alone, whose
        // midpoints stay on the chord**, which is the shoulder band's argument
        // in `face::neck` (#302). A lifted midpoint there stands out of the
        // unsplit neighbour's plane, and the neighbour takes it as a corner of
        // an n-gon that the renderer fans into tilted triangles; a midpoint on
        // the chord is on the neighbour's edge already. It was written against
        // a row of dark teeth across the nape, where the back of the head split
        // once meets the neck split twice, and the teeth turned out to be the
        // carve's own ledge (#517, `face::neck`'s `NAPE_HOLD`). It stays for
        // the argument: a border is the one place a lift cannot be matched.
        let mut border: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
        for (index, face) in self.faces.iter().enumerate() {
            if chosen(index) {
                continue;
            }
            for at in 0..face.len() {
                border.insert(edge_key(face[at], face[(at + 1) % face.len()]));
            }
        }

        let mut refined = PolyMesh::new();
        refined.positions.clone_from(&self.positions);
        // The midpoints this split makes: on the edge across each side's
        // middle that has no extra corner there, and on every edge of a face
        // quartered about its centroid. Shared with the face across the edge.
        let mut midpoints: HashMap<(u32, u32), u32> = HashMap::new();
        for (index, face) in self.faces.iter().enumerate() {
            if !chosen(index) || face.len() < 3 {
                continue;
            }
            let edges: Vec<usize> = match (&plans[index], halves[index]) {
                (_, Some(pair)) => vec![pair, pair + 2],
                (Some(plan), None) => plan
                    .splits
                    .iter()
                    .filter_map(|split| match split {
                        QuadSplit::Edge(at) => Some(*at),
                        QuadSplit::At(_) => None,
                    })
                    .collect(),
                (None, None) => (0..face.len()).collect(),
            };
            for at in edges {
                let (a, b) = (face[at], face[(at + 1) % face.len()]);
                if let std::collections::hash_map::Entry::Vacant(slot) =
                    midpoints.entry(edge_key(a, b))
                {
                    let middle = (self.positions[a as usize] + self.positions[b as usize]) * 0.5;
                    let middle = if border.contains(&edge_key(a, b)) {
                        middle
                    } else {
                        lifted(middle, &[a, b])
                    };
                    slot.insert(refined.push_vertex(middle));
                }
            }
        }
        let absorbed = |ring: &[u32]| -> Vec<u32> {
            let mut corners = Vec::with_capacity(ring.len() + 4);
            for corner in 0..ring.len() {
                let next = (corner + 1) % ring.len();
                corners.push(ring[corner]);
                if let Some(&between) = midpoints.get(&edge_key(ring[corner], ring[next])) {
                    corners.push(between);
                }
            }
            corners
        };
        // The run of `ring` from place `from` round to place `to`, both ends
        // included.
        let arc = |ring: &[u32], from: usize, to: usize| -> Vec<u32> {
            let mut outline = Vec::new();
            let mut at = from;
            loop {
                outline.push(ring[at]);
                if at == to {
                    break;
                }
                at = (at + 1) % ring.len();
            }
            outline
        };

        for (index, face) in self.faces.iter().enumerate() {
            if face.len() < 3 {
                continue;
            }
            if !chosen(index) {
                refined.push_face(absorbed(face));
                continue;
            }
            if let Some(pair) = halves[index] {
                let ring = absorbed(face);
                let middle = |at: usize| midpoints[&edge_key(face[at], face[(at + 1) % 4])];
                let place = |vertex: u32| ring.iter().position(|&at| at == vertex);
                let (Some(first), Some(second)) = (place(middle(pair)), place(middle(pair + 2)))
                else {
                    continue;
                };
                refined.push_face(arc(&ring, first, second));
                refined.push_face(arc(&ring, second, first));
                continue;
            }
            match &plans[index] {
                Some(plan) => {
                    let corners = plan.corners.map(|at| face[at]);
                    let splits = plan.splits.map(|split| match split {
                        QuadSplit::At(at) => face[at],
                        QuadSplit::Edge(at) => {
                            midpoints[&edge_key(face[at], face[(at + 1) % face.len()])]
                        }
                    });
                    let mean = corners
                        .iter()
                        .map(|&corner| self.positions[corner as usize])
                        .sum::<Vec3>()
                        / 4.0;
                    let centre = refined.push_vertex(lifted(mean, &corners));
                    let ring = absorbed(face);
                    let place = |vertex: u32| ring.iter().position(|&at| at == vertex);
                    let places = splits.map(place);
                    let Some(places) = places.into_iter().collect::<Option<Vec<usize>>>() else {
                        continue;
                    };
                    for quarter in 0..4 {
                        let (from, to) = (places[(quarter + 3) % 4], places[quarter]);
                        let mut outline = arc(&ring, from, to);
                        outline.push(centre);
                        refined.push_face(outline);
                    }
                }
                None => {
                    let centre = refined.push_vertex(lifted(self.face_centroid(index), face));
                    for corner in 0..face.len() {
                        let previous = (corner + face.len() - 1) % face.len();
                        let next = (corner + 1) % face.len();
                        let ahead = midpoints[&edge_key(face[corner], face[next])];
                        let behind = midpoints[&edge_key(face[previous], face[corner])];
                        refined.push_face([behind, face[corner], ahead, centre]);
                    }
                }
            }
        }
        refined
    }

    /// The four corners [`PolyMesh::refine_curved_graded`] reads in a face, as
    /// places in its outline, or `None` where it reads none. Every other place
    /// in the outline of a face of more than four corners is a vertex that
    /// hangs on one of its sides.
    pub(crate) fn quad_corners(&self, face: &[u32]) -> Option<[usize; 4]> {
        self.quad_plan(face).map(|plan| plan.corners)
    }

    /// How [`PolyMesh::refine_curved_graded`] splits one face as a quad: its
    /// four corners and where each of its sides is split, or `None` when its
    /// outline does not read as four corners with straight runs between.
    ///
    /// A corner is where the outline turns: about a right angle on a quad,
    /// and a few degrees at an extra corner a neighbour's midpoint made, which
    /// was lifted off a chord by at most the curvature across one edge. The
    /// four that turn most are the corners when the least of them turns more
    /// than twice as far as the most any other does.
    fn quad_plan(&self, face: &[u32]) -> Option<QuadPlan> {
        let count = face.len();
        if count < 4 {
            return None;
        }
        if count == 4 {
            return Some(QuadPlan {
                corners: [0, 1, 2, 3],
                splits: [0, 1, 2, 3].map(QuadSplit::Edge),
            });
        }
        let point = |at: usize| self.positions[face[at % count] as usize];
        let turn: Vec<f32> = (0..count)
            .map(|at| {
                let inward = (point(at) - point(at + count - 1)).normalize_or_zero();
                let outward = (point(at + 1) - point(at)).normalize_or_zero();
                inward.dot(outward).clamp(-1.0, 1.0).acos()
            })
            .collect();
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by(|&a, &b| turn[b].total_cmp(&turn[a]));
        if turn[order[3]] < 2.0 * turn[order[4]] {
            return None;
        }
        let mut corners = [order[0], order[1], order[2], order[3]];
        corners.sort_unstable();
        let splits = [0, 1, 2, 3].map(|side| {
            let (from, to) = (corners[side], corners[(side + 1) % 4]);
            let steps = (to + count - from) % count;
            let mut run = vec![0.0f32];
            for step in 0..steps {
                let length = (point(from + step + 1) - point(from + step)).length();
                run.push(run[step] + length);
            }
            let half = run[steps] * 0.5;
            let nearest =
                (1..steps).min_by(|&a, &b| (run[a] - half).abs().total_cmp(&(run[b] - half).abs()));
            match nearest {
                Some(step) if (run[step] - half).abs() <= 0.2 * run[steps] => {
                    QuadSplit::At((from + step) % count)
                }
                _ => {
                    let step = (0..steps).find(|&step| run[step + 1] >= half).unwrap_or(0);
                    QuadSplit::Edge((from + step) % count)
                }
            }
        });
        Some(QuadPlan { corners, splits })
    }

    /// Which pair of opposite edges a quad's halving along the unit `axis`
    /// cuts: `0` for edges 0-1 and 2-3, `1` for 1-2 and 3-0, whichever pair
    /// runs closer to `axis`.
    fn cut_start(&self, face: &[u32], axis: Vec3) -> usize {
        let runs = |from: usize| {
            let a = self.positions[face[from] as usize];
            let b = self.positions[face[(from + 1) % 4] as usize];
            (b - a).normalize_or_zero().dot(axis).abs()
        };
        if runs(0) + runs(2) >= runs(1) + runs(3) {
            0
        } else {
            1
        }
    }

    /// All of the above: `round` is how much of the tangent-plane correction
    /// each new vertex takes, and zero is a plain midpoint; `along`, when
    /// given, halves each selected quad along that unit direction instead of
    /// quartering it; `plane`, given with `along`, puts each cut where the
    /// plane `along · p = plane` crosses the edge instead of at its midpoint.
    fn refined(
        &self,
        selected: &[bool],
        round: f32,
        along: Option<Vec3>,
        plane: Option<f32>,
    ) -> PolyMesh {
        self.refined_carrying(selected, round, along, plane, None).0
    }

    /// [`PolyMesh::refine_curved`], carrying a value on each vertex through
    /// the split (#544): handed one per vertex in `carried`, it hands back the
    /// refined mesh and one per vertex of it. A vertex the split keeps keeps
    /// its value, and one it adds takes the mean of the corners it is made
    /// from, the two ends of the edge it splits or every corner of the face it
    /// centres: the value interpolated linearly onto the new vertex, before
    /// the lift that bends the new vertex itself onto the surface.
    ///
    /// The mesh is exactly the one [`PolyMesh::refine_curved`] makes from the
    /// same faces.
    pub(crate) fn refine_curved_carrying(
        &self,
        selected: &[bool],
        carried: &[Vec3],
    ) -> (PolyMesh, Vec<Vec3>) {
        self.refined_carrying(selected, ROUND, None, None, Some(carried))
    }

    /// [`PolyMesh::refine_curved_along`], carrying a value on each vertex
    /// through the split as [`PolyMesh::refine_curved_carrying`] does.
    pub(crate) fn refine_curved_along_carrying(
        &self,
        selected: &[bool],
        axis: Vec3,
        carried: &[Vec3],
    ) -> (PolyMesh, Vec<Vec3>) {
        self.refined_carrying(selected, ROUND, axis.try_normalize(), None, Some(carried))
    }

    /// [`PolyMesh::refined`], and the carried values, one per vertex of the
    /// mesh it hands back, when `carried` holds one per vertex of this one.
    /// Empty when `carried` is `None`.
    fn refined_carrying(
        &self,
        selected: &[bool],
        round: f32,
        along: Option<Vec3>,
        plane: Option<f32>,
        carried: Option<&[Vec3]>,
    ) -> (PolyMesh, Vec<Vec3>) {
        debug_assert!(carried.is_none_or(|carried| carried.len() == self.positions.len()));
        let mut carry = carried.map(<[Vec3]>::to_vec).unwrap_or_default();
        let chosen = |face: usize| selected.get(face).copied().unwrap_or(false);
        if !(0..self.faces.len()).any(chosen) {
            return (self.clone(), carry);
        }
        // Which edge a halved quad's cut starts on: `Some(0)` cuts edges 0-1
        // and 2-3, `Some(1)` cuts 1-2 and 3-0, and `None` quarters the face.
        // Asked by both walks below, so the edges the first puts a midpoint on
        // are the edges the second builds the halves from.
        let halved = |index: usize| -> Option<usize> {
            let axis = along?;
            let face = &self.faces[index];
            if face.len() != 4 {
                return None;
            }
            Some(self.cut_start(face, axis))
        };
        // Measured on the mesh that arrives, once: the corners a new vertex is
        // lifted from are all original ones, and none of them moves.
        let normals = if round == 0.0 {
            Vec::new()
        } else {
            self.vertex_normals()
        };
        let lifted = |at: Vec3, corners: &[u32]| {
            if normals.is_empty() {
                return at;
            }
            let pull: Vec3 = corners
                .iter()
                .map(|&corner| {
                    let normal = normals[corner as usize];
                    -(at - self.positions[corner as usize]).dot(normal) * normal
                })
                .sum();
            at + pull * (round / corners.len() as f32)
        };

        let mut refined = PolyMesh::new();
        refined.positions.clone_from(&self.positions);

        // One midpoint per edge of a selected face, shared with whatever is on
        // the other side of it. Keyed on the ordered pair so the two faces
        // meeting at an edge find the same vertex.
        let mut midpoints: HashMap<(u32, u32), u32> = HashMap::new();
        for (index, face) in self.faces.iter().enumerate() {
            if !chosen(index) || face.len() < 3 {
                continue;
            }
            let start = halved(index);
            for corner in 0..face.len() {
                // A halved quad cuts two opposite edges and leaves the other
                // two whole.
                if start.is_some_and(|start| corner % 2 != start) {
                    continue;
                }
                let next = (corner + 1) % face.len();
                let (a, b) = (face[corner], face[next]);
                if let std::collections::hash_map::Entry::Vacant(slot) =
                    midpoints.entry(edge_key(a, b))
                {
                    let (from, to) = (self.positions[a as usize], self.positions[b as usize]);
                    // Where the plane crosses the edge, if one was asked for
                    // and it does: a parallel edge gives no finite `t`, and
                    // that fails both comparisons.
                    let crossing = along.zip(plane).and_then(|(axis, level)| {
                        let t = (level - axis.dot(from)) / axis.dot(to - from);
                        (t > 0.0 && t < 1.0).then_some(t)
                    });
                    let at = match crossing {
                        Some(t) => from + (to - from) * t,
                        None => (from + to) * 0.5,
                    };
                    if let Some(carried) = carried {
                        let (from, to) = (carried[a as usize], carried[b as usize]);
                        carry.push(match crossing {
                            Some(t) => from + (to - from) * t,
                            None => (from + to) * 0.5,
                        });
                    }
                    slot.insert(refined.push_vertex(lifted(at, &[a, b])));
                }
            }
        }

        // A ring of corners with any midpoint on one of its sides taken in.
        // Keyed on pairs of ORIGINAL vertices, so a side that runs to a vertex
        // this split added never matches and is left alone.
        let absorbed = |ring: &[u32]| -> Vec<u32> {
            let mut corners = Vec::with_capacity(ring.len() + 2);
            for corner in 0..ring.len() {
                let next = (corner + 1) % ring.len();
                corners.push(ring[corner]);
                if let Some(&between) = midpoints.get(&edge_key(ring[corner], ring[next])) {
                    corners.push(between);
                }
            }
            corners
        };

        for (index, face) in self.faces.iter().enumerate() {
            if face.len() < 3 {
                continue;
            }
            if let (true, Some(start)) = (chosen(index), halved(index)) {
                // Turned so the cut edges are 0-1 and 2-3. Each half keeps the
                // face's winding and one of its whole edges - 1-2 or 3-0 - which
                // a neighbour may have split.
                let [a, b, c, d] = [0, 1, 2, 3].map(|step| face[(start + step) % 4]);
                let near = midpoints[&edge_key(a, b)];
                let far = midpoints[&edge_key(c, d)];
                refined.push_face(absorbed(&[a, near, far, d]));
                refined.push_face(absorbed(&[near, b, c, far]));
            } else if chosen(index) {
                if let Some(carried) = carried {
                    let sum: Vec3 = face.iter().map(|&corner| carried[corner as usize]).sum();
                    carry.push(sum / face.len() as f32);
                }
                let centre = refined.push_vertex(lifted(self.face_centroid(index), face));
                for corner in 0..face.len() {
                    let previous = (corner + face.len() - 1) % face.len();
                    let next = (corner + 1) % face.len();
                    let ahead = midpoints[&edge_key(face[corner], face[next])];
                    let behind = midpoints[&edge_key(face[previous], face[corner])];
                    refined.push_face([behind, face[corner], ahead, centre]);
                }
            } else {
                // Absorb any midpoint a neighbour put on one of our edges.
                refined.push_face(absorbed(face));
            }
        }

        debug_assert!(carried.is_none() || carry.len() == refined.positions.len());
        (refined, carry)
    }

    /// How deeply each vertex sits in a cavity: `0` on flat or convex surface,
    /// rising toward `1` in a fold.
    ///
    /// Measured from the surface itself rather than from the skeleton, which is
    /// the whole point. Comparing a normal against the direction away from the
    /// nearest bone only works where the surface was swept around that bone; an
    /// attached part — a hand, a nose, an ear — sits *past* the end of the
    /// nearest bone, so the direction away from it is the limb's own axis while
    /// the part's normals point every other way. That reads as a deep crease
    /// over the whole part, and cavity shading darkens every hand, foot and
    /// facial feature by up to 35%.
    ///
    /// The measure here is the discrete mean curvature: where the neighbours of
    /// a vertex sit relative to its tangent plane. Neighbours *above* the plane,
    /// along the normal, mean the surface folds back on itself — an armpit, a
    /// crotch, the cleft between two fingers. Neighbours below it mean a convex
    /// bulge, which is what a fingertip and a nose are. The offset scales with
    /// the square of the edge length, so dividing by it recovers a curvature in
    /// reciprocal metres, and a reference fold size turns it back into a number:
    /// a fold of radius `r` reads `0.035 / 4r`, so anything tighter than 9 mm
    /// shades fully and a curve on the scale of a waist stays near zero.
    #[must_use]
    pub fn crease(&self) -> Vec<f32> {
        let normals = self.vertex_normals();
        let mut sum = vec![Vec3::ZERO; self.positions.len()];
        let mut span = vec![0.0f32; self.positions.len()];
        let mut count = vec![0u32; self.positions.len()];

        for face in &self.faces {
            for corner in 0..face.len() {
                let here = face[corner] as usize;
                let next = face[(corner + 1) % face.len()] as usize;
                let edge = self.positions[next] - self.positions[here];
                // Both ends, so one walk over the faces covers every edge from
                // both directions and no vertex is left with an empty ring.
                sum[here] += edge;
                span[here] += edge.length();
                count[here] += 1;
                sum[next] -= edge;
                span[next] += edge.length();
                count[next] += 1;
            }
        }

        let raw: Vec<f32> = (0..self.positions.len())
            .map(|index| {
                if count[index] == 0 {
                    return 0.0;
                }
                let neighbours = count[index] as f32;
                let offset = sum[index] / neighbours;
                let length = span[index] / neighbours;
                if length <= 1e-9 {
                    return 0.0;
                }
                // Twice the mean curvature, near enough: the offset of a
                // neighbour ring from the tangent plane goes as curvature times
                // the square of its radius.
                let curvature = offset.dot(normals[index]) / (length * length);
                curvature * CREASE_FOLD
            })
            .collect();

        // **Smoothed once against the one-ring, because a second derivative
        // estimated per vertex is mostly noise** (#92). Measured on a default
        // body, the mean vertex on the NECK sat 0.0797 away from the mean of its
        // own neighbours against a mean crease of 0.1144 — seventy percent of
        // the signal was the difference between a vertex and the ones touching
        // it. Interpolated into the atlas that draws as a row of dark chevrons,
        // one per quad, across the throat: an even sawtooth that reads as damage
        // rather than as shading, and it is what made the head-to-body
        // transition look mangled in front view.
        //
        // Smoothed BEFORE the clamp, so a vertex that reads spuriously concave
        // can be pulled back by convex neighbours rather than being floored at
        // zero first and averaged after. Half its own value and half the ring's:
        // enough to halve the noise, little enough that a real fold — where the
        // whole ring is creased together — barely moves, which is why the arc
        // and cube cases below are unaffected.
        let mut ring = vec![0.0f32; self.positions.len()];
        let mut ring_count = vec![0u32; self.positions.len()];
        for face in &self.faces {
            for corner in 0..face.len() {
                let here = face[corner] as usize;
                let next = face[(corner + 1) % face.len()] as usize;
                ring[here] += raw[next];
                ring_count[here] += 1;
                ring[next] += raw[here];
                ring_count[next] += 1;
            }
        }

        (0..self.positions.len())
            .map(|index| {
                let smoothed = if ring_count[index] == 0 {
                    raw[index]
                } else {
                    0.5 * raw[index] + 0.5 * ring[index] / ring_count[index] as f32
                };
                smoothed.clamp(0.0, 1.0)
            })
            .collect()
    }

    /// Fan-triangulates every face, for renderers that only take triangles.
    ///
    /// Each face is fanned from the corner [`fan_hub`] picks, and the texture
    /// bake rasterises the same triangles ([`fan`]), so a texel is baked on the
    /// triangle that draws it.
    #[must_use]
    pub fn triangulated(&self) -> Vec<[u32; 3]> {
        let mut tris = Vec::new();
        for face in &self.faces {
            tris.extend(fan(&self.positions, face));
        }
        tris
    }

    /// Whether `point` lies inside this mesh.
    ///
    /// Exact for a closed, consistently wound manifold — which every authoring
    /// mesh in this crate is, and which [`PolyMesh::is_closed_manifold`] checks.
    /// A ray is cast along `+X` and its crossings counted: an odd number means
    /// the point started inside.
    ///
    /// This is the primitive the between-part checks are written against. The
    /// obvious alternatives are both wrong in the places it matters: nearest
    /// vertex plus its normal mis-reports any point sitting in a concave region
    /// — a mouth between a nose and a chin is exactly that — and comparing
    /// against a profile of the body reports a well-fitted part as buried,
    /// because a part that hugs a curved surface is behind its own midline.
    ///
    /// Rays that graze an edge are the classic failure. This one is nudged off
    /// the axes by an irrational-ish slope, so a shared edge is never hit twice.
    #[must_use]
    pub fn contains(&self, point: Vec3) -> bool {
        let direction = containment_ray();
        let mut crossings = 0usize;
        // Fanned in place rather than through `triangulated`, which allocates:
        // this is called once per vertex of every attached part, over every seed
        // of a sweep, and a body carries a few thousand faces.
        for face in &self.faces {
            // Most of them cannot be hit at all. Bound where the ray can be by
            // the time it reaches this face's slab of `x`, and skip the face if
            // that window misses its extent. Conservative in both directions, so
            // no crossing is ever lost.
            let (lo, hi) = face_bounds(&self.positions, face);
            let Some(slab) = ray_slab(point, direction, lo, hi) else {
                continue;
            };
            if ray_misses(point, direction, lo, hi, slab, 1)
                || ray_misses(point, direction, lo, hi, slab, 2)
            {
                continue;
            }
            crossings += self.ray_crossings(point, direction, face);
        }
        crossings % 2 == 1
    }

    /// How many of `face`'s fanned triangles the ray from `point` along
    /// `direction` crosses: [`Self::contains`]'s count for one face.
    #[inline]
    fn ray_crossings(&self, point: Vec3, direction: Vec3, face: &[u32]) -> usize {
        let anchor = self.positions[face[0] as usize];
        let mut crossings = 0usize;
        for corner in 1..face.len().saturating_sub(1) {
            let b = self.positions[face[corner] as usize];
            let c = self.positions[face[corner + 1] as usize];
            if ray_hits_triangle(point, direction, anchor, b, c) {
                crossings += 1;
            }
        }
        crossings
    }

    /// Every face's axis-aligned bounds, in face order, for [`Self::column`].
    #[must_use]
    pub(crate) fn face_extents(&self) -> Vec<(Vec3, Vec3)> {
        self.faces
            .iter()
            .map(|face| face_bounds(&self.positions, face))
            .collect()
    }

    /// [`Self::contains`] for a run of points that share their `x` and `y`
    /// and differ only in `z`: a bisection along a line, which is what
    /// `face::skull` asks of the midline a few hundred times a build (#89).
    ///
    /// **The same answer as [`Self::contains`], to the bit, and built so it
    /// cannot be anything else.** A face's slab and its `y` test read only
    /// the point's `x` and `y`, so they are taken once here, against every
    /// face, through the very functions `contains` calls; [`Column::contains`]
    /// then takes the `z` test and the triangles over the faces that passed,
    /// through the same functions again. A face this drops is one `contains`
    /// drops at the same test, and every face it keeps is counted as
    /// `contains` counts it.
    ///
    /// `extents` is [`Self::face_extents`] of this mesh, taken once and handed
    /// to every column cut from it.
    #[must_use]
    pub(crate) fn column<'a>(&'a self, extents: &[(Vec3, Vec3)], x: f32, y: f32) -> Column<'a> {
        debug_assert_eq!(extents.len(), self.faces.len(), "extents of another mesh");
        let direction = containment_ray();
        // The slab reads only `x` and the test below only `y`.
        let point = Vec3::new(x, y, 0.0);
        let faces = extents
            .iter()
            .enumerate()
            .filter_map(|(face, &(lo, hi))| {
                let slab = ray_slab(point, direction, lo, hi)?;
                (!ray_misses(point, direction, lo, hi, slab, 1)).then_some(ColumnFace {
                    face: face as u32,
                    slab,
                    z: (lo.z, hi.z),
                })
            })
            .collect();
        Column {
            mesh: self,
            x,
            y,
            direction,
            faces,
        }
    }

    /// Audits topology and winding.
    #[must_use]
    pub fn manifold_report(&self) -> ManifoldReport {
        let mut report = ManifoldReport::default();
        // Directed edge -> use count. A closed, consistently wound manifold uses
        // every directed edge exactly once, and its reverse exactly once.
        let mut directed: HashMap<(u32, u32), usize> = HashMap::new();

        for face in &self.faces {
            let degenerate = face.len() < 3
                || face
                    .iter()
                    .enumerate()
                    .any(|(i, a)| face[i + 1..].iter().any(|b| a == b));
            if degenerate {
                report.degenerate_faces += 1;
                continue;
            }
            if face.iter().any(|&i| i as usize >= self.positions.len()) {
                report.out_of_range += 1;
                continue;
            }
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                *directed.entry((a, b)).or_default() += 1;
            }
        }

        for (&(a, b), &count) in &directed {
            if count > 1 {
                report.inconsistent_edges += 1;
            }
            let opposite = directed.get(&(b, a)).copied().unwrap_or(0);
            if opposite == 0 {
                report.boundary_edges += 1;
            } else if count + opposite > 2 {
                report.nonmanifold_edges += 1;
            }
        }

        report
    }

    /// Whether the mesh is a closed, consistently wound 2-manifold.
    #[must_use]
    pub fn is_closed_manifold(&self) -> bool {
        self.manifold_report().is_clean()
    }

    /// Serialises to Wavefront OBJ, keeping n-gons intact.
    ///
    /// Dependency-free debug affordance: dump a cage, open it in any DCC tool,
    /// and read the edge flow directly. Texture coordinates and normals are
    /// written when the mesh carries them, so a chart can be looked at in the
    /// same way rather than taken on trust.
    #[must_use]
    pub fn to_obj(&self) -> String {
        let mut out = String::new();
        out.push_str("# symbios-avatar mesh dump\n");
        for p in &self.positions {
            let _ = writeln!(out, "v {} {} {}", p.x, p.y, p.z);
        }
        for uv in &self.uvs {
            let _ = writeln!(out, "vt {} {}", uv.x, uv.y);
        }
        for normal in &self.normals {
            let _ = writeln!(out, "vn {} {} {}", normal.x, normal.y, normal.z);
        }
        let mapped = !self.uvs.is_empty();
        let shaded = !self.normals.is_empty();
        for face in &self.faces {
            out.push('f');
            for &i in face {
                let at = i + 1;
                let _ = match (mapped, shaded) {
                    (false, false) => write!(out, " {at}"),
                    (true, false) => write!(out, " {at}/{at}"),
                    (false, true) => write!(out, " {at}//{at}"),
                    (true, true) => write!(out, " {at}/{at}/{at}"),
                };
            }
            out.push('\n');
        }
        out
    }
}

/// [`PolyMesh::contains`] along one line parallel to `z`: see
/// [`PolyMesh::column`].
pub(crate) struct Column<'a> {
    mesh: &'a PolyMesh,
    x: f32,
    y: f32,
    direction: Vec3,
    /// The faces whose slab and `y` test pass, in face order.
    faces: Vec<ColumnFace>,
}

/// One face a [`Column`] kept: which face, the ray's slab through it, and its
/// extent in `z` for the one test left to take.
struct ColumnFace {
    face: u32,
    slab: (f32, f32),
    z: (f32, f32),
}

impl Column<'_> {
    /// Whether the point at `z` on this column lies inside the mesh:
    /// [`PolyMesh::contains`] of `(x, y, z)`, to the bit.
    #[must_use]
    pub(crate) fn contains(&self, z: f32) -> bool {
        let point = Vec3::new(self.x, self.y, z);
        let mut crossings = 0usize;
        for kept in &self.faces {
            // `ray_misses` reads only the asked axis of the bounds.
            let lo = Vec3::new(0.0, 0.0, kept.z.0);
            let hi = Vec3::new(0.0, 0.0, kept.z.1);
            if ray_misses(point, self.direction, lo, hi, kept.slab, 2) {
                continue;
            }
            let face = &self.mesh.faces[kept.face as usize];
            crossings += self.mesh.ray_crossings(point, self.direction, face);
        }
        crossings % 2 == 1
    }
}

/// The corner `face` is fanned from: for a face of five corners or more, the
/// one whose fan's worst triangle is the best; for a quad, the first unless
/// its fan folds and the other diagonal's folds less; for a triangle, the
/// first.
///
/// **A refined face picks up its neighbours' midpoints on its uncut sides**
/// (#499): `[a, near, far, d, m]`, with `m` on the edge from `d` back to `a`.
/// Fanned from `a`, that face draws `(a, d, m)`, three corners on one line: a
/// needle on a flat sheet, a sliver once the midpoints are lifted, and in the
/// lit render a streak. Counted on the default record when this was written:
/// 510 faces of five corners or more, whose fans from the first corner held
/// 240 triangles thinner than 0.02 (twice the area over the longest edge
/// squared) and turned a triangle against its own face in 105 of them; fanned
/// from the corner this picks, none.
///
/// A fan is scored by its worst triangle: its area along the face's own normal
/// over its longest edge squared. Measured along the normal rather than as a
/// length, a triangle turned against its face scores below any that is merely
/// thin, so a fan that folds is never picked while one that does not exists.
///
/// **A quad keeps its first corner unless that corner's fan folds** (#537).
/// Catmull-Clark's own quads are convex and nearly planar, the diagonal makes
/// no difference a render can see on them, and none of them folds, so they are
/// drawn as they always were. But a refined TRIANGLE picks up a neighbour's
/// midpoint as well, and is then a quad with three corners on one line.
/// Fanned across the diagonal that joins the ends of that side, it draws the
/// needle the paragraphs above describe, and once the skull's mapping lifts the
/// midpoint off its chord the needle can turn against the face: back-face
/// culled, it lets the background show through the body. Counted on the rest
/// skin of 26 people when this was written (the default record; mass 1 and
/// mass 2 with their lean, fat, masculine and feminine corners; a small head on
/// mass 1; seeds 0 to 15), 37 to 80 quads a body folded fanned from their first
/// corner, up to 0.72 mm² turned in one quad, and fanned across the other
/// diagonal none of them did. A rolled beast's skin folded 2 to 58 quads, all
/// but 0 to 8 of them one way only.
#[must_use]
pub fn fan_hub(positions: &[Vec3], face: &[u32]) -> usize {
    let corners = face.len();
    if corners < 4 {
        return 0;
    }
    let at = |corner: usize| positions[face[corner % corners] as usize];
    let anchor = at(0);
    let area: Vec3 = (1..corners - 1)
        .map(|corner| (at(corner) - anchor).cross(at(corner + 1) - anchor))
        .sum();
    let Some(facing) = area.try_normalize() else {
        return 0;
    };
    let worst = |hub: usize| {
        (1..corners - 1)
            .map(|step| fan_quality(at(hub), at(hub + step), at(hub + step + 1), facing))
            .fold(f32::INFINITY, f32::min)
    };
    if corners == 4 {
        let first = worst(0);
        return if first < 0.0 && worst(1) > first {
            1
        } else {
            0
        };
    }
    let mut best = (0, f32::NEG_INFINITY);
    for hub in 0..corners {
        let worst = worst(hub);
        if worst > best.1 {
            best = (hub, worst);
        }
    }
    best.0
}

/// `face`'s triangles, fanned from the corner [`fan_hub`] picks: what
/// [`PolyMesh::triangulated`] draws and the texture bake rasterises.
pub fn fan<'a>(positions: &[Vec3], face: &'a [u32]) -> impl Iterator<Item = [u32; 3]> + 'a {
    let corners = face.len();
    let hub = fan_hub(positions, face);
    (1..corners.saturating_sub(1)).map(move |step| {
        [
            face[hub],
            face[(hub + step) % corners],
            face[(hub + step + 1) % corners],
        ]
    })
}

/// One fanned triangle's score for [`fan_hub`]: twice its area along `facing`,
/// over its longest edge squared. Negative when the triangle is turned against
/// `facing`, zero when it is degenerate.
fn fan_quality(a: Vec3, b: Vec3, c: Vec3, facing: Vec3) -> f32 {
    let longest = (b - a)
        .length_squared()
        .max((c - b).length_squared())
        .max((a - c).length_squared());
    if longest <= f32::EPSILON * f32::EPSILON {
        return 0.0;
    }
    (b - a).cross(c - a).dot(facing) / longest
}

/// The ray [`PolyMesh::contains`] casts, nudged off the axes by an
/// irrational-ish slope so a shared edge is never hit twice.
#[inline]
fn containment_ray() -> Vec3 {
    Vec3::new(1.0, 0.017_321, 0.010_101).normalize()
}

/// The span of the ray's parameter over a face's slab of `x`, or `None` where
/// the face lies wholly behind the ray's start: [`PolyMesh::contains`]'s
/// first rejection. Reads only `x` of the point and of the bounds.
#[inline]
fn ray_slab(point: Vec3, direction: Vec3, lo: Vec3, hi: Vec3) -> Option<(f32, f32)> {
    if hi.x <= point.x {
        return None;
    }
    let near = ((lo.x - point.x) / direction.x).max(0.0);
    let far = (hi.x - point.x) / direction.x;
    Some((near, far))
}

/// Whether the ray, over the slab `(near, far)`, misses a face's extent on
/// `axis`: [`PolyMesh::contains`]'s second and third rejections. Reads only
/// `axis` of the point and of the bounds.
#[inline]
fn ray_misses(
    point: Vec3,
    direction: Vec3,
    lo: Vec3,
    hi: Vec3,
    (near, far): (f32, f32),
    axis: usize,
) -> bool {
    let from = point[axis] + direction[axis] * near;
    let to = point[axis] + direction[axis] * far;
    from.min(to) > hi[axis] || from.max(to) < lo[axis]
}

/// Axis-aligned bounds of one face.
fn face_bounds(positions: &[Vec3], face: &[u32]) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for &corner in face {
        let point = positions[corner as usize];
        lo = lo.min(point);
        hi = hi.max(point);
    }
    (lo, hi)
}

/// Whether a ray from `origin` along `direction` crosses the triangle.
///
/// Moller-Trumbore, front and back faces alike: a crossing count does not care
/// which way a face points, only how many it passed through.
fn ray_hits_triangle(origin: Vec3, direction: Vec3, a: Vec3, b: Vec3, c: Vec3) -> bool {
    let edge1 = b - a;
    let edge2 = c - a;
    let across = direction.cross(edge2);
    let determinant = edge1.dot(across);
    if determinant.abs() < 1e-12 {
        return false;
    }
    let inverse = 1.0 / determinant;
    let to_origin = origin - a;
    let u = to_origin.dot(across) * inverse;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let along = to_origin.cross(edge1);
    let v = direction.dot(along) * inverse;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    edge2.dot(along) * inverse > 1e-9
}

/// The `u` below which a face's corners belong to the far side of the wrap.
///
/// `None` when the face does not straddle a seam. A wrapping face leaves half
/// the chart empty between its two clusters of corners, so the widest gap
/// between neighbouring `u` values identifies both that it wraps and where the
/// cut falls. A face merely spanning a lot of `u` — a tube's end cap, whose
/// corners are spread evenly all the way round — has no such gap.
fn wrap_threshold(face: &[u32], uvs: &[Vec2]) -> Option<f32> {
    let mut spread: Vec<f32> = face.iter().map(|&c| uvs[c as usize].x).collect();
    spread.sort_by(f32::total_cmp);
    spread.dedup();
    spread
        .windows(2)
        .map(|pair| (pair[1] - pair[0], pair[0]))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(gap, _)| *gap > 0.5)
        .map(|(_, below)| below)
}

/// Joins one attribute channel onto another during [`PolyMesh::append`].
///
/// `base` is how many vertices the receiving mesh had and `joined` how many it
/// has now. Whichever side lacks the channel is filled with `absent`, so the
/// channel is present on the result exactly when either input carried it.
fn merge_channel<T: Clone>(into: &mut Vec<T>, from: &[T], base: usize, joined: usize, absent: T) {
    if into.is_empty() && from.is_empty() {
        return;
    }
    into.resize(base, absent.clone());
    into.extend_from_slice(from);
    into.resize(joined, absent);
}

/// Result of auditing a [`PolyMesh`]'s topology and winding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ManifoldReport {
    /// Directed edges whose reverse is missing — the surface has a hole here.
    pub boundary_edges: usize,
    /// Undirected edges shared by more than two faces.
    pub nonmanifold_edges: usize,
    /// Directed edges emitted more than once — two faces wound the same way.
    pub inconsistent_edges: usize,
    /// Faces with fewer than three corners or a repeated corner.
    pub degenerate_faces: usize,
    /// Faces referencing a vertex index past the end of `positions`.
    pub out_of_range: usize,
}

impl ManifoldReport {
    /// Whether every audited property is defect-free.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.boundary_edges == 0
            && self.nonmanifold_edges == 0
            && self.inconsistent_edges == 0
            && self.degenerate_faces == 0
            && self.out_of_range == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Unit cube, faces wound counter-clockwise seen from outside.
    fn cube() -> PolyMesh {
        let mut mesh = PolyMesh::new();
        for corner in [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(0.0, 1.0, 1.0),
        ] {
            mesh.push_vertex(corner);
        }
        for face in [
            [0u32, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ] {
            mesh.push_face(face);
        }
        mesh
    }

    #[test]
    fn cube_is_a_closed_manifold() {
        let mesh = cube();
        assert!(mesh.is_closed_manifold(), "{:?}", mesh.manifold_report());
        assert_eq!(mesh.quad_fraction(), 1.0);
        assert_eq!(mesh.triangulated().len(), 12);
    }

    /// Twice each fanned triangle's area along `+Z`, for faces drawn in the
    /// plane `z = 0` and wound counter-clockwise seen from above.
    fn fanned_areas(positions: &[Vec3], face: &[u32]) -> Vec<f32> {
        fan(positions, face)
            .map(|[a, b, c]| {
                let [a, b, c] = [a, b, c].map(|corner| positions[corner as usize]);
                (b - a).cross(c - a).z
            })
            .collect()
    }

    #[test]
    fn a_face_with_a_midpoint_on_an_uncut_side_is_not_fanned_into_a_needle() {
        // #499: a refined face's neighbour takes the midpoint `m` of its side
        // from `d` back to `a`, and fanned from `a` it draws `(a, d, m)`, three
        // corners on the line `x = 0`.
        let positions = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.5, 0.0),
        ];
        let face = [0u32, 1, 2, 3, 4];
        let from_first: Vec<f32> = (1..4)
            .map(|step| {
                let [a, b, c] = [0, step, step + 1].map(|corner| positions[corner]);
                (b - a).cross(c - a).z
            })
            .collect();
        assert!(
            from_first.iter().any(|&area| area.abs() < 1e-6),
            "the fan from the first corner should hold the needle: {from_first:?}"
        );
        let areas = fanned_areas(&positions, &face);
        assert_eq!(areas.len(), 3, "a pentagon fans into three triangles");
        assert!(
            areas.iter().all(|&area| area >= 0.49),
            "every triangle should be at least a quarter of the square: {areas:?}"
        );
        assert!(
            (areas.iter().sum::<f32>() - 2.0).abs() < 1e-5,
            "the fan should cover the face once"
        );
    }

    #[test]
    fn a_concave_face_is_fanned_from_a_corner_whose_fan_does_not_fold() {
        // A notch cut down into a square's top: from its first corner the fan
        // crosses the notch and turns its middle triangle over; from the notch's
        // own corner, every triangle faces up.
        let positions = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(2.0, 2.0, 0.0),
            Vec3::new(1.0, 0.5, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
        ];
        let face = [0u32, 1, 2, 3, 4];
        assert_eq!(fan_hub(&positions, &face), 3);
        let areas = fanned_areas(&positions, &face);
        assert!(
            areas.iter().all(|&area| area > 0.0),
            "no triangle should face down: {areas:?}"
        );
        assert!(
            (areas.iter().sum::<f32>() - 5.0).abs() < 1e-5,
            "the fan should cover the face once"
        );
    }

    #[test]
    fn a_quad_whose_first_fan_folds_is_fanned_across_its_other_diagonal() {
        // #537: a refined triangle with its neighbour's midpoint on its bottom
        // side, lifted off its chord into the face. Fanned from the first
        // corner, the needle (0, 1, 2) turns against the face, and a renderer
        // that culls back faces shows the background through it; fanned from
        // the midpoint, both triangles face up.
        let positions = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.1, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(1.0, 2.0, 0.0),
        ];
        let face = [0u32, 1, 2, 3];
        assert_eq!(fan_hub(&positions, &face), 1);
        let areas = fanned_areas(&positions, &face);
        assert!(
            areas.iter().all(|&area| area > 0.0),
            "no triangle should face down: {areas:?}"
        );
        assert!(
            (areas.iter().sum::<f32>() - 3.8).abs() < 1e-5,
            "the fan should cover the face once: {areas:?}"
        );
    }

    #[test]
    fn a_quad_keeps_its_first_diagonal() {
        let mesh = cube();
        let tris = mesh.triangulated();
        assert_eq!(&tris[..2], &[[0, 3, 2], [0, 2, 1]]);
        assert_eq!(fan_hub(&mesh.positions, &[0, 3, 2, 1]), 0);
    }

    #[test]
    fn a_column_answers_what_contains_answers() {
        // The column is `contains` with its per-point work split in two (#89),
        // and it is only worth having if the split changes nothing. Over a
        // grid that puts points inside, outside, and exactly on the cube's
        // faces, edges and corners - the planes 0 and 1 are grid lines, so
        // rays start on a face and graze an edge - and the same over the
        // rounded cube two subdivisions make of it.
        let steps = |n: usize| (0..=n).map(move |at| -0.25 + 1.5 * at as f32 / n as f32);
        for (label, mesh) in [
            ("cube", cube()),
            ("rounded", crate::catmull_clark(&cube(), 2)),
        ] {
            let extents = mesh.face_extents();
            let mut inside = 0usize;
            for x in steps(12) {
                for y in steps(12) {
                    let column = mesh.column(&extents, x, y);
                    for z in steps(24) {
                        let point = Vec3::new(x, y, z);
                        let held = mesh.contains(point);
                        assert_eq!(column.contains(z), held, "{label} at {point}");
                        inside += usize::from(held);
                    }
                }
            }
            assert!(inside > 100, "{label}: only {inside} points inside");
        }
    }

    #[test]
    fn open_box_reports_boundary_edges() {
        let mut mesh = cube();
        mesh.faces.pop();
        let report = mesh.manifold_report();
        assert_eq!(report.boundary_edges, 4);
        assert!(!report.is_clean());
    }

    #[test]
    fn flipped_face_reports_inconsistent_winding() {
        let mut mesh = cube();
        mesh.faces[0].reverse();
        let report = mesh.manifold_report();
        assert!(report.inconsistent_edges > 0);
    }

    #[test]
    fn bounds_and_centroid_are_reported() {
        let mesh = cube();
        let (lo, hi) = mesh.bounds();
        assert_eq!(lo, Vec3::ZERO);
        assert_eq!(hi, Vec3::ONE);
        assert_eq!(mesh.face_centroid(0), Vec3::new(0.5, 0.5, 0.0));
    }

    #[test]
    fn obj_round_trips_counts() {
        let obj = cube().to_obj();
        assert_eq!(obj.lines().filter(|l| l.starts_with("v ")).count(), 8);
        assert_eq!(obj.lines().filter(|l| l.starts_with('f')).count(), 6);
    }

    /// A strip bent around a cylinder of `radius`, `cells` quads along the arc.
    ///
    /// `concave` winds it so its normals point at the axis — the inside of the
    /// curve, which is what a cavity is — rather than away from it. Curvature is
    /// then known in advance, which is what makes it worth testing against.
    fn arc(cells: usize, radius: f32, concave: bool) -> PolyMesh {
        let mut mesh = PolyMesh::new();
        let sweep = std::f32::consts::FRAC_PI_2;
        let width = radius * sweep / cells as f32;
        for i in 0..=cells {
            let angle = sweep * i as f32 / cells as f32;
            let point = Vec3::new(0.0, radius * angle.cos(), radius * angle.sin());
            mesh.push_vertex(point);
            mesh.push_vertex(point + Vec3::X * width);
        }
        for segment in 0..cells {
            let base = (segment * 2) as u32;
            if concave {
                mesh.push_face([base, base + 1, base + 3, base + 2]);
            } else {
                mesh.push_face([base, base + 2, base + 3, base + 1]);
            }
        }
        mesh
    }

    fn peak_crease(mesh: &PolyMesh) -> f32 {
        mesh.crease().iter().copied().fold(0.0f32, f32::max)
    }

    #[test]
    fn refining_adds_vertices_without_moving_any() {
        // The whole reason refinement is linear: it buys places to put detail
        // and changes nothing about the shape, so anything that moves after it
        // moved because it was reshaped and not because it was refined.
        let cube = cube();
        let before = cube.positions.clone();
        let refined = cube.refine(&vec![true; cube.face_count()]);

        assert_eq!(
            &refined.positions[..before.len()],
            &before[..],
            "refinement moved a vertex that already existed"
        );
        // Each quad becomes four, and every new vertex is a midpoint or centre.
        assert_eq!(refined.face_count(), cube.face_count() * 4);
        assert!(refined.is_closed_manifold(), "refinement tore the surface");

        let (lo, hi) = refined.bounds();
        let (was_lo, was_hi) = cube.bounds();
        assert!(
            lo.abs_diff_eq(was_lo, 1e-6) && hi.abs_diff_eq(was_hi, 1e-6),
            "refinement changed the silhouette: {lo:?}..{hi:?} against {was_lo:?}..{was_hi:?}"
        );
    }

    #[test]
    fn a_curved_refinement_puts_its_new_vertices_on_the_curve() {
        // The whole of #158 in one measurement. A plain split leaves every new
        // vertex on the chord, so the surface keeps exactly the curvature the
        // coarse mesh had and each facet gains three vertices that share one
        // normal — which is what made the head read as flat planes meeting at
        // an edge, and made it read WORSE the more it was refined.
        //
        // Measured against a quarter-circle strip of known radius, as the mean
        // radial error of the vertices the split adds:
        //
        // ```text
        //   cells   facet     plain     curved
        //     4     22.5°    0.0136     0.0037
        //     6     15.0°    0.0062     0.0011
        //     8     11.25°   0.0035     0.0005
        // ```
        //
        // Four cells is the head's own facet, and the curved split takes it
        // inside what six plain ones reach. The gap widens as the facets
        // shrink, which is the interpolating scheme converging on the arc while
        // the linear one converges on the polygon it was handed.
        for (cells, ceiling) in [(4usize, 0.0040f32), (6, 0.0012), (8, 0.0006)] {
            let strip = arc(cells, 0.5, false);
            let all = vec![true; strip.face_count()];
            let error = |refined: &PolyMesh| {
                let added = &refined.positions[strip.positions.len()..];
                added
                    .iter()
                    .map(|p| p.y.hypot(p.z) / 0.5 - 1.0)
                    .sum::<f32>()
                    / added.len() as f32
            };
            let plain = error(&strip.refine(&all)).abs();
            let curved = strip.refine_curved(&all);
            assert!(
                error(&curved).abs() < ceiling,
                "{cells} cells: the curved split sits {:.4} off the arc, against {ceiling}",
                error(&curved).abs()
            );
            assert!(
                error(&curved).abs() * 3.0 < plain,
                "{cells} cells: the curved split is no better than the plain one"
            );
            // **Never past the arc**, which is the failure mode `ROUND` is
            // chosen under: a lift that overshoots puts a bulge in the middle
            // of every facet, and that is the faceting back with its phase
            // inverted. Every added vertex is inside the circle or on it.
            let over = curved.positions[strip.positions.len()..]
                .iter()
                .map(|p| p.y.hypot(p.z) / 0.5 - 1.0)
                .fold(f32::MIN, f32::max);
            assert!(
                over <= 1e-6,
                "{cells} cells: a new vertex stands {over:.5} past the arc"
            );
            // And it still interpolates: the coarse mesh's own vertices are
            // where they were, which is what keeps a partly-refined mesh from
            // cracking along the boundary.
            assert_eq!(
                &curved.positions[..strip.positions.len()],
                &strip.positions[..],
                "the curved split moved a vertex that already existed"
            );
        }
    }

    #[test]
    fn refining_part_of_a_mesh_leaves_no_hanging_vertices() {
        // A vertex sitting in the middle of a neighbour's edge is a crack: the
        // two sides interpolate differently and daylight shows between them the
        // moment anything shades or deforms the surface. The neighbour has to
        // take the new midpoint into its own corner list instead.
        let cube = cube();
        let mut selected = vec![false; cube.face_count()];
        selected[0] = true;
        let refined = cube.refine(&selected);

        assert!(
            refined.is_closed_manifold(),
            "a partly refined mesh is not watertight: {:?}",
            refined.manifold_report()
        );
        // The four faces around the refined one each took one midpoint, so each
        // is now a pentagon; the face opposite is untouched.
        let pentagons = refined.faces.iter().filter(|face| face.len() == 5).count();
        assert_eq!(pentagons, 4, "the neighbours did not absorb the midpoints");
        assert_eq!(
            refined.faces.iter().filter(|face| face.len() == 4).count(),
            4 + 1,
            "expected the four new quads and the one untouched face"
        );
    }

    /// A flat sheet of `columns` by `rows` quads in the XY plane, each one
    /// `width` across and `height` tall - the head's tall cells, flat so that
    /// the curved split's lift is zero and every new vertex is a plain midpoint.
    fn sheet(columns: usize, rows: usize, width: f32, height: f32) -> PolyMesh {
        let mut mesh = PolyMesh::new();
        for row in 0..=rows {
            for column in 0..=columns {
                mesh.push_vertex(Vec3::new(column as f32 * width, row as f32 * height, 0.0));
            }
        }
        let at = |column: usize, row: usize| (row * (columns + 1) + column) as u32;
        for row in 0..rows {
            for column in 0..columns {
                mesh.push_face([
                    at(column, row),
                    at(column + 1, row),
                    at(column + 1, row + 1),
                    at(column, row + 1),
                ]);
            }
        }
        mesh
    }

    #[test]
    fn a_directional_split_halves_a_cell_along_its_axis_alone() {
        // #189. The head's quads are 2:1 to 3.5:1 tall and a quartering keeps
        // that; this halves the tall direction and leaves the width, for one
        // new quad a face rather than three.
        let flat = sheet(3, 2, 1.0, 2.0);
        let all = vec![true; flat.face_count()];
        for (axis, width, height) in [(Vec3::Y, 1.0f32, 1.0f32), (Vec3::X, 0.5, 2.0)] {
            let halved = flat.refine_curved_along(&all, axis);
            assert_eq!(halved.face_count(), flat.face_count() * 2);
            assert_eq!(
                &halved.positions[..flat.positions.len()],
                &flat.positions[..],
                "the directional split moved a vertex that already existed"
            );
            for face in &halved.faces {
                assert_eq!(
                    face.len(),
                    4,
                    "a fully selected sheet came out with an n-gon"
                );
                let span = |of: fn(Vec3) -> f32| {
                    let values = face.iter().map(|&v| of(halved.positions[v as usize]));
                    values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
                };
                assert!(
                    (span(|p| p.x) - width).abs() < 1e-6 && (span(|p| p.y) - height).abs() < 1e-6,
                    "split along {axis:?}: a cell {} by {}, against {width} by {height}",
                    span(|p| p.x),
                    span(|p| p.y)
                );
            }
        }
    }

    #[test]
    fn a_directional_split_leaves_no_hanging_vertices() {
        // One face of a sheet, halved down: its left and right neighbours share
        // a cut edge and take its midpoint as pentagons; the faces above and
        // below share an edge nobody cut and stay quads.
        let flat = sheet(3, 3, 1.0, 2.0);
        let mut selected = vec![false; flat.face_count()];
        selected[4] = true; // the middle one
        let halved = flat.refine_curved_along(&selected, Vec3::Y);
        let count = |corners: usize| halved.faces.iter().filter(|f| f.len() == corners).count();
        assert_eq!(count(5), 2, "only the two side neighbours take a midpoint");
        assert_eq!(
            count(4),
            2 + 6,
            "the two halves and the six untouched faces"
        );

        // And on a closed surface, under every selection: the cube's sides are
        // halved down, its top and bottom have no edge nearer the axis than
        // another and are halved whichever way the tie falls, and a face that
        // disagrees with its neighbour about it takes the midpoint in.
        let cube = cube();
        for mask in 1u32..(1 << cube.face_count()) {
            let selected: Vec<bool> = (0..cube.face_count())
                .map(|face| mask & (1 << face) != 0)
                .collect();
            let halved = cube.refine_curved_along(&selected, Vec3::Y);
            assert!(
                halved.is_closed_manifold(),
                "selection {mask:06b} is not watertight: {:?}",
                halved.manifold_report()
            );
        }
    }

    #[test]
    fn a_graded_split_takes_a_fed_quad_as_the_quad_it_is() {
        // #517. The middle cell of a flat sheet, split once, feeds a midpoint
        // to each of its four neighbours, which arrive as pentagons. Split
        // again, each is cut at the corner it was fed and at the middles of its
        // other three sides, into four squares: no new vertex where it already
        // has one, and no narrow face fanned out of the corner it took.
        let flat = sheet(3, 3, 1.0, 1.0);
        let mut middle = vec![false; flat.face_count()];
        middle[4] = true;
        let fed = flat.refine(&middle);
        let pentagons: Vec<bool> = fed.faces.iter().map(|face| face.len() == 5).collect();
        assert_eq!(pentagons.iter().filter(|&&five| five).count(), 4);

        let graded = fed.refine_curved_graded(&pentagons);
        assert_eq!(
            &graded.positions[..fed.positions.len()],
            &fed.positions[..],
            "the graded split moved a vertex that already existed"
        );
        assert_eq!(
            graded.positions.len(),
            fed.positions.len() + 4 * 4,
            "three midpoints and a centre a pentagon, none at the corner it was fed"
        );
        let area =
            |face: &Vec<u32>| fanned_areas(&graded.positions, face).iter().sum::<f32>() / 2.0;
        let squares = graded
            .faces
            .iter()
            .filter(|face| face.len() == 4 && (area(face) - 0.25).abs() < 1e-6)
            .count();
        assert_eq!(
            squares,
            4 * 4 + 4,
            "every quarter a square, with the middle cell's four"
        );
        let covered: f32 = graded.faces.iter().map(area).sum();
        assert!(
            (covered - 9.0).abs() < 1e-5,
            "the split should cover the sheet once: {covered}"
        );
    }

    #[test]
    fn a_graded_split_keeps_its_border_midpoints_on_the_chord() {
        // #302's argument, in the graded split: where the selection meets a
        // face it leaves alone, a lifted midpoint would stand out of that
        // face's plane, and the face takes it as a corner. Inside the selection
        // the midpoints are lifted onto the curve as the curved split lifts
        // them, and the surface stays watertight across the border.
        let rounded = crate::catmull_clark(&cube(), 2);
        let selected: Vec<bool> = (0..rounded.face_count())
            .map(|face| rounded.face_centroid(face).z > 0.5)
            .collect();
        let graded = rounded.refine_curved_graded(&selected);
        assert!(
            graded.is_closed_manifold(),
            "a partly graded mesh is not watertight: {:?}",
            graded.manifold_report()
        );

        let mut beside: HashMap<u32, Vec<u32>> = HashMap::new();
        for face in &graded.faces {
            for corner in 0..face.len() {
                let (a, b) = (face[corner], face[(corner + 1) % face.len()]);
                beside.entry(a).or_default().push(b);
                beside.entry(b).or_default().push(a);
            }
        }
        let mut sides: HashMap<(u32, u32), Vec<bool>> = HashMap::new();
        for (index, face) in rounded.faces.iter().enumerate() {
            for corner in 0..face.len() {
                let edge = edge_key(face[corner], face[(corner + 1) % face.len()]);
                sides.entry(edge).or_default().push(selected[index]);
            }
        }
        let old = rounded.positions.len();
        let (mut border, mut lifted) = (0, 0);
        for (&(a, b), split) in &sides {
            if !split.contains(&true) {
                continue;
            }
            let middle = beside[&a]
                .iter()
                .copied()
                .find(|&new| new as usize >= old && beside[&b].contains(&new))
                .expect("every edge of the selection is split");
            let chord = (rounded.positions[a as usize] + rounded.positions[b as usize]) * 0.5;
            let off = graded.positions[middle as usize].distance(chord);
            if split.contains(&false) {
                assert!(off < 1e-6, "a border midpoint stands {off} off its chord");
                border += 1;
            } else if off > 1e-4 {
                lifted += 1;
            }
        }
        assert!(
            border > 0 && lifted > 0,
            "{border} border midpoints, {lifted} lifted ones"
        );
    }

    #[test]
    fn a_graded_split_halves_a_long_quad_and_quarters_the_rest() {
        // #525. Down a sheet of cells three times as tall as they are wide,
        // the halving keeps each cell's width and halves its height: one new
        // quad a face where a quartering makes three.
        let tall = sheet(3, 2, 1.0, 3.0);
        let all = vec![true; tall.face_count()];
        let halved = tall.refine_curved_graded_along(&all, &all, Vec3::Y);
        assert_eq!(halved.face_count(), tall.face_count() * 2);
        assert_eq!(
            &halved.positions[..tall.positions.len()],
            &tall.positions[..],
            "the halving moved a vertex that already existed"
        );
        for face in &halved.faces {
            let span = |of: fn(Vec3) -> f32| {
                let values = face.iter().map(|&v| of(halved.positions[v as usize]));
                values.clone().fold(f32::MIN, f32::max) - values.fold(f32::MAX, f32::min)
            };
            assert!(
                face.len() == 4
                    && (span(|p| p.x) - 1.0).abs() < 1e-6
                    && (span(|p| p.y) - 1.5).abs() < 1e-6,
                "a halved cell of {} corners, {} by {}",
                face.len(),
                span(|p| p.x),
                span(|p| p.y)
            );
        }

        // Quartered instead: a cell under √2 to one, which a halving would
        // leave further from square than it found it; a cell `halve` leaves
        // out; and a quad that a finer neighbour fed a corner, whose halves
        // would keep that corner on a side and fan from it.
        let squat = sheet(3, 2, 1.0, 1.3);
        let squat_all = vec![true; squat.face_count()];
        let quartered = squat.refine_curved_graded_along(&squat_all, &squat_all, Vec3::Y);
        assert_eq!(quartered.face_count(), squat.face_count() * 4);
        let none = vec![false; tall.face_count()];
        let quartered = tall.refine_curved_graded_along(&all, &none, Vec3::Y);
        assert_eq!(quartered.face_count(), tall.face_count() * 4);
        let mut middle = vec![false; tall.face_count()];
        middle[1] = true;
        let fed = tall.refine(&middle);
        let pentagons: Vec<bool> = fed.faces.iter().map(|face| face.len() == 5).collect();
        let count = pentagons.iter().filter(|&&five| five).count();
        assert_eq!(
            count, 3,
            "the bottom middle cell feeds its three neighbours"
        );
        let every = vec![true; fed.face_count()];
        let graded = fed.refine_curved_graded_along(&pentagons, &every, Vec3::Y);
        assert_eq!(graded.face_count(), fed.face_count() + count * 3);

        // And watertight under every selection of a closed surface whose
        // sides are long and whose ends are square.
        let mut tower = cube();
        for point in &mut tower.positions {
            point.y *= 3.0;
        }
        let any = vec![true; tower.face_count()];
        for mask in 1u32..(1 << tower.face_count()) {
            let selected: Vec<bool> = (0..tower.face_count())
                .map(|face| mask & (1 << face) != 0)
                .collect();
            let graded = tower.refine_curved_graded_along(&selected, &any, Vec3::Y);
            assert!(
                graded.is_closed_manifold(),
                "selection {mask:06b} is not watertight: {:?}",
                graded.manifold_report()
            );
        }
    }

    #[test]
    fn refining_nothing_changes_nothing() {
        let cube = cube();
        let refined = cube.refine(&vec![false; cube.face_count()]);
        assert_eq!(refined.positions, cube.positions);
        assert_eq!(refined.faces, cube.faces);
    }

    #[test]
    fn a_carried_value_rides_through_the_split_and_leaves_it_alone() {
        // #544. The face's refinement carries each vertex's offset to a
        // reference surface through its splits, so the carrying splits must
        // make exactly the mesh the plain ones make, and hand back one value
        // per vertex of it, interpolated as the vertex itself was placed. On a
        // flat sheet the lift is zero and every new vertex is a plain midpoint
        // or centre, so a value linear in position comes out as that function
        // of every vertex's position. Part of the sheet each pass, quartered
        // and halved in turn, so the later passes split the n-gons a band's
        // edge leaves.
        let flat = sheet(4, 3, 1.0, 2.0);
        let value = |at: Vec3| Vec3::new(2.0 * at.x - at.y, 0.5 * at.y + 3.0, at.x + at.y);
        let (mut plain, mut mesh) = (flat.clone(), flat.clone());
        let mut carried: Vec<Vec3> = flat.positions.iter().map(|&at| value(at)).collect();
        for pass in 0..4 {
            let selected: Vec<bool> = (0..mesh.face_count())
                .map(|face| (face + pass) % 3 != 0)
                .collect();
            let (next, carry) = if pass % 2 == 0 {
                plain = plain.refine_curved(&selected);
                mesh.refine_curved_carrying(&selected, &carried)
            } else {
                plain = plain.refine_curved_along(&selected, Vec3::Y);
                mesh.refine_curved_along_carrying(&selected, Vec3::Y, &carried)
            };
            (mesh, carried) = (next, carry);
            assert_eq!(
                mesh.positions, plain.positions,
                "pass {pass} moved a vertex"
            );
            assert_eq!(mesh.faces, plain.faces, "pass {pass} changed the faces");
            assert_eq!(carried.len(), mesh.vertex_count(), "pass {pass}");
            for (index, (&at, &got)) in mesh.positions.iter().zip(&carried).enumerate() {
                assert!(
                    got.abs_diff_eq(value(at), 1e-5),
                    "pass {pass}: vertex {index} at {at:?} carried {got:?}, against {:?}",
                    value(at)
                );
            }
        }
    }

    #[test]
    fn one_stray_vertex_cannot_light_a_crease() {
        // #92. The measure is a second derivative, so a single vertex sitting a
        // little off its neighbours reads as a fold as loudly as a real fold
        // does. On a body that drew an even row of dark chevrons across the
        // throat, one per quad — seventy percent of the neck's crease signal was
        // the difference between a vertex and the ring touching it.
        //
        // Compared against a REAL fold rather than against an absolute number,
        // because the smoothing has to leave real folds alone to be worth
        // having: a genuine cavity is creased across its whole ring and survives
        // averaging, a lone spike is not and does not.
        let fold = peak_crease(&arc(8, 0.035, true));

        let mut poked = arc(8, 0.035, false);
        let stray = poked.positions.len() / 2;
        let normals = poked.vertex_normals();
        // Inward along its own normal by a fraction of the arc's own radius.
        poked.positions[stray] += normals[stray] * 0.004;
        let spike = peak_crease(&poked);

        assert!(
            spike < fold * 0.5,
            "one displaced vertex reads {spike:.3} against a real fold's {fold:.3};              a lone spike must not shade like a cavity"
        );
    }

    #[test]
    fn a_convex_solid_has_no_creases() {
        // Every vertex of a cube is a convex corner, and cavity shading must not
        // touch any of it. This is the shape of every attached part — a hand, a
        // nose, an ear is a convex solid — and reading them as creased darkened
        // all of them (#63).
        for value in cube().crease() {
            assert_eq!(value, 0.0, "a cube corner is convex, not a cavity");
        }
    }

    #[test]
    fn a_cavity_creases_and_the_same_curve_seen_from_outside_does_not() {
        // The one thing the measure has to get right: which side of the surface
        // the material is on. A ridge and a groove have identical geometry and
        // opposite normals, and only one of them is a place light cannot reach.
        let inside = peak_crease(&arc(8, 0.035, true));
        assert!(
            inside > 0.2,
            "the inside of a 35 mm curve should read as a cavity: {inside:.3}"
        );
        assert_eq!(
            peak_crease(&arc(8, 0.035, false)),
            0.0,
            "the outside of the same curve is a ridge, not a cavity"
        );
    }

    #[test]
    fn crease_reads_curvature_rather_than_how_finely_a_shape_is_cut() {
        // The body is subdivided and the attached parts are not. A measure that
        // scaled with edge length would read the same physical fold differently
        // on either side of a wrist and put a shading seam exactly there.
        let coarse = peak_crease(&arc(4, 0.035, true));
        let fine = peak_crease(&arc(32, 0.035, true));
        assert!(
            (coarse - fine).abs() < 0.01,
            "an eightfold change in tessellation moved the same curve from \
             {coarse:.3} to {fine:.3}"
        );

        // And it does track the curvature itself: halving the radius doubles it.
        let tight = peak_crease(&arc(8, 0.020, true));
        let broad = peak_crease(&arc(8, 0.040, true));
        assert!(
            (tight / broad - 2.0).abs() < 0.1,
            "halving the radius should double the crease: {tight:.3} against {broad:.3}"
        );
    }
}
