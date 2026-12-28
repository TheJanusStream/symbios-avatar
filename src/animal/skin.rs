//! An animal's whole skin: the hide and what is put on it, as one net on one
//! sheet.

use glam::Vec3;

use super::hide::{Corner, Hide};
use super::parts::{Part, Piece};
use crate::mesh::PolyMesh;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// The hide with everything on it.
#[derive(Clone, Debug, Default)]
pub struct Skin {
    /// Where its points lie.
    pub points: Vec<Vec3>,
    /// Which way it faces at each.
    pub normals: Vec<Vec3>,
    /// What each is a place of, and where on it: see [`Part`]. On the hide x
    /// is how far under the closed skin it lies.
    pub at: Vec<(Part, Vec3)>,
    /// What holds each.
    pub holds: Vec<[Influence; MAX_INFLUENCES]>,
    /// The corners of its triangles.
    pub corners: Vec<Corner>,
    /// The triangles, each three corners.
    pub triangles: Vec<[u32; 3]>,
    /// The coarser ones between the same corners: see [`Hide::coarse`].
    pub coarse: Vec<[u32; 3]>,
}

impl Skin {
    /// The hide with its points at `points`, and the pieces on it.
    pub(super) fn of(points: &[Vec3], pieces: impl IntoIterator<Item = Piece>) -> Self {
        let hide = Hide::get();
        let mut skin = Self {
            points: points.to_vec(),
            normals: Vec::new(),
            at: hide
                .level
                .iter()
                .map(|&level| (Part::Hide, Vec3::new(level, 0.0, 0.0)))
                .collect(),
            holds: hide.holds.clone(),
            corners: hide.corners.clone(),
            triangles: hide.triangles.clone(),
            coarse: hide.coarse.clone(),
        };
        for piece in pieces {
            skin.put_on(piece);
        }
        skin.shade();
        skin
    }

    fn put_on(&mut self, piece: Piece) {
        let (point, corner) = (self.points.len() as u16, self.corners.len() as u32);
        self.points.extend(piece.points);
        self.at
            .extend(piece.at.into_iter().map(|at| (piece.part, at)));
        self.holds.extend(piece.holds);
        self.corners
            .extend(piece.corners.into_iter().map(|own| Corner {
                point: own.point + point,
                ..own
            }));
        for (all, own) in [
            (&mut self.triangles, piece.triangles),
            (&mut self.coarse, piece.coarse),
        ] {
            all.extend(own.into_iter().map(|t| t.map(|own| own + corner)));
        }
    }

    /// The three points of a triangle.
    #[must_use]
    pub fn points_of(&self, triangle: [u32; 3]) -> [usize; 3] {
        triangle.map(|corner| usize::from(self.corners[corner as usize].point))
    }

    /// Finds which way the skin faces at each point again.
    pub(super) fn shade(&mut self) {
        let mut normals = vec![Vec3::ZERO; self.points.len()];
        for &triangle in &self.triangles {
            let t = self.points_of(triangle);
            let [a, b, c] = t.map(|point| self.points[point]);
            let facing = (b - a).cross(c - a);
            for point in t {
                normals[point] += facing;
            }
        }
        self.normals = normals
            .into_iter()
            .map(|facing| facing.normalize_or(Vec3::Y))
            .collect();
    }

    /// Its shape alone, a point a vertex.
    pub(super) fn shape(&self) -> PolyMesh {
        PolyMesh {
            positions: self.points.clone(),
            faces: self
                .triangles
                .iter()
                .map(|&t| self.points_of(t).map(|point| point as u32).to_vec())
                .collect(),
            ..PolyMesh::default()
        }
    }

    /// Itself as it is drawn: a vertex for every corner.
    pub(super) fn drawn(&self) -> PolyMesh {
        let of = |corner: &Corner| usize::from(corner.point);
        let mut mesh = PolyMesh {
            positions: self
                .corners
                .iter()
                .map(|own| self.points[of(own)])
                .collect(),
            faces: self.triangles.iter().map(|t| t.to_vec()).collect(),
            ..PolyMesh::default()
        };
        mesh.set_uvs(self.corners.iter().map(|own| own.uv).collect());
        mesh.set_normals(
            self.corners
                .iter()
                .map(|own| self.normals[of(own)])
                .collect(),
        );
        mesh.set_skin(self.corners.iter().map(|own| self.holds[of(own)]).collect());
        mesh.paint(Vec3::ONE);
        mesh
    }
}
