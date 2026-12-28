//! The net a bird's skin is: points, what holds them, and the triangles between
//! them with their places on the painted sheet.
//!
//! Everything is woven on the left side, `x` above nought, and mirrored at the
//! end. Both sides wear the same paint.

use glam::{Vec2, Vec3};

use crate::mesh::PolyMesh;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// What holds a point.
pub(super) type Held = [Influence; MAX_INFLUENCES];

/// What a point is a place of; what its three numbers say is said beside each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// The skin from rump to beak: how far along (nought the rump, one the end
    /// of the trunk, two the back of the skull, three the beak), how far round
    /// from the back in half turns, and how far in from the skin a lid lies.
    Body,
    /// A leg: how far down (nought where it leaves the body, one the ankle, two
    /// the foot), how far round it in turns from its outer side on, nought.
    Leg,
    /// A toe: how far along it (one where the claw begins, two its point), how far
    /// round it, and which toe.
    Toe,
    /// The skin between the toes: along, across.
    Web,
    /// The upper half of the beak: along it, how far round from its ridge, and one
    /// on its inside.
    Beak,
    /// The lower half.
    Chin,
    /// A penguin's wing: along it, across it, and one on its inner side.
    Paddle,
    /// A comb or a wattle: along it, up it or down it, and which of the two.
    Flesh,
    /// A feather: along it, across it from the leading edge at minus one to the
    /// other at one, and which of the sheet's feathers it is.
    Quill,
}

/// One point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Point {
    pub at: Vec3,
    pub hold: Held,
    pub part: Part,
    pub on: Vec3,
    /// The way what grows there lies.
    pub lie: Vec3,
}

/// The net so far.
#[derive(Clone, Debug, Default)]
pub(super) struct Net {
    pub points: Vec<Point>,
    pub corners: Vec<(u16, Vec2)>,
    pub triangles: Vec<[u32; 3]>,
    pub normals: Vec<Vec3>,
}

/// Held by one joint.
pub(super) fn by_one(joint: usize) -> Held {
    shared(&[(joint, 1.0)])
}

/// Held by up to four joints in shares, which are made to sum to one.
pub(super) fn shared(by: &[(usize, f32)]) -> Held {
    let mut hold = Held::default();
    let mut all: Vec<(usize, f32)> = Vec::with_capacity(by.len());
    for &(joint, share) in by.iter().filter(|own| own.1 > 1e-4) {
        match all.iter_mut().find(|own| own.0 == joint) {
            Some(own) => own.1 += share,
            None => all.push((joint, share)),
        }
    }
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    all.truncate(MAX_INFLUENCES);
    let sum: f32 = all.iter().map(|own| own.1).sum();
    for (slot, (joint, share)) in hold.iter_mut().zip(all) {
        *slot = Influence {
            joint: joint as u16,
            weight: share / sum,
        };
    }
    hold
}

/// `a` and `b` mixed.
pub(super) fn mixed(a: &Held, b: &Held, share: f32) -> Held {
    let of = |hold: &Held, by: f32| hold.map(|own| (usize::from(own.joint), own.weight * by));
    shared(&[of(a, 1.0 - share), of(b, share)].concat())
}

impl Net {
    pub fn point(&mut self, point: Point) -> u16 {
        self.points.push(point);
        self.points.len() as u16 - 1
    }

    pub fn corner(&mut self, point: u16, uv: Vec2) -> u32 {
        self.corners.push((point, uv));
        self.corners.len() as u32 - 1
    }

    pub fn place(&self, corner: u32) -> Vec3 {
        self.points[usize::from(self.corners[corner as usize].0)].at
    }

    /// A triangle, unless two of its corners are one point.
    pub fn triangle(&mut self, t: [u32; 3]) {
        let of = t.map(|corner| self.corners[corner as usize].0);
        if of[0] != of[1] && of[1] != of[2] && of[2] != of[0] {
            self.triangles.push(t);
        }
    }

    /// Four corners the way the clock does not go, cut along the shorter way.
    pub fn quad(&mut self, [a, b, c, d]: [u32; 4]) {
        let [pa, pb, pc, pd] = [a, b, c, d].map(|corner| self.place(corner));
        if pa.distance_squared(pc) <= pb.distance_squared(pd) {
            self.triangle([a, b, c]);
            self.triangle([a, c, d]);
        } else {
            self.triangle([b, c, d]);
            self.triangle([b, d, a]);
        }
    }

    /// The quads between two rows of as many corners, the second further out.
    pub fn strip(&mut self, a: &[u32], b: &[u32]) {
        for i in 1..a.len() {
            self.quad([a[i - 1], a[i], b[i], b[i - 1]]);
        }
    }

    /// Finds which way the skin faces at each point.
    pub fn shade(&mut self) {
        let mut normals = vec![Vec3::ZERO; self.points.len()];
        for t in &self.triangles {
            let t = t.map(|corner| usize::from(self.corners[corner as usize].0));
            let [a, b, c] = t.map(|point| self.points[point].at);
            let facing = (b - a).cross(c - a);
            // By the angle a triangle has at a point and not by its size: rows lie
            // close at a lid and wide beside it.
            for (k, point) in t.into_iter().enumerate() {
                let own = [a, b, c];
                let (p, q, r) = (own[k], own[(k + 1) % 3], own[(k + 2) % 3]);
                let width = (q - p)
                    .normalize_or_zero()
                    .cross((r - p).normalize_or_zero())
                    .length();
                normals[point] += facing.normalize_or_zero() * width;
            }
        }
        self.normals = normals
            .into_iter()
            .map(|facing| facing.normalize_or(Vec3::Y))
            .collect();
    }

    /// Adds the other side, `pairs` the joint across from each.
    pub fn mirror(&mut self, pairs: &[u16]) {
        let across = |at: Vec3| Vec3::new(-at.x, at.y, at.z);
        let twins: Vec<u16> = (0..self.points.len())
            .map(|k| {
                let own = self.points[k];
                if own.at.x == 0.0 {
                    return k as u16;
                }
                self.points.push(Point {
                    at: across(own.at),
                    lie: across(own.lie),
                    hold: own.hold.map(|by| Influence {
                        joint: pairs[usize::from(by.joint)],
                        ..by
                    }),
                    ..own
                });
                self.points.len() as u16 - 1
            })
            .collect();
        let count = self.corners.len();
        let same: Vec<u32> = (0..count)
            .map(|k| {
                let (point, uv) = self.corners[k];
                let twin = twins[usize::from(point)];
                if twin == point {
                    k as u32
                } else {
                    self.corner(twin, uv)
                }
            })
            .collect();
        for k in 0..self.triangles.len() {
            let [a, b, c] = self.triangles[k].map(|corner| same[corner as usize]);
            self.triangles.push([a, c, b]);
        }
    }

    /// Puts what is made of `parts` on the left side there once more, `off` from
    /// where it is, held by the second of `joints` where it was by the first.
    pub fn again(&mut self, parts: &[Part], off: Vec3, joints: &[(u16, u16)]) {
        let mut new: Vec<Option<u32>> = vec![None; self.corners.len()];
        let mut points: Vec<Option<u16>> = vec![None; self.points.len()];
        for k in 0..self.triangles.len() {
            let t = self.triangles[k];
            let ours = t.iter().all(|&corner| {
                let own = &self.points[usize::from(self.corners[corner as usize].0)];
                parts.contains(&own.part) && own.at.x > 0.0
            });
            if !ours {
                continue;
            }
            let t = t.map(|corner| {
                let corner = corner as usize;
                if let Some(there) = new[corner] {
                    return there;
                }
                let (point, uv) = self.corners[corner];
                let at = usize::from(point);
                let twin = points[at].unwrap_or_else(|| {
                    let mut own = self.points[at];
                    own.at += off;
                    for by in &mut own.hold {
                        if let Some(to) = joints.iter().find(|own| own.0 == by.joint) {
                            by.joint = to.1;
                        }
                    }
                    self.normals.push(self.normals[at]);
                    self.point(own)
                });
                points[at] = Some(twin);
                let there = self.corner(twin, uv);
                new[corner] = Some(there);
                there
            });
            self.triangles.push(t);
        }
    }

    /// The mesh as it is drawn, `tall` metres to one.
    pub fn drawn(&self, tall: f32) -> PolyMesh {
        let of = |own: &(u16, Vec2)| usize::from(own.0);
        let mut mesh = PolyMesh {
            positions: self
                .corners
                .iter()
                .map(|own| self.points[of(own)].at * tall)
                .collect(),
            faces: self.triangles.iter().map(|t| t.to_vec()).collect(),
            ..PolyMesh::default()
        };
        mesh.set_uvs(self.corners.iter().map(|own| own.1).collect());
        mesh.set_normals(
            self.corners
                .iter()
                .map(|own| self.normals[of(own)])
                .collect(),
        );
        mesh.set_skin(
            self.corners
                .iter()
                .map(|own| self.points[of(own)].hold)
                .collect(),
        );
        mesh.paint(Vec3::ONE);
        mesh
    }

    /// Its shape alone, a point a vertex.
    pub fn shape(&self, tall: f32) -> PolyMesh {
        PolyMesh {
            positions: self.points.iter().map(|own| own.at * tall).collect(),
            faces: self
                .triangles
                .iter()
                .map(|t| {
                    t.map(|corner| u32::from(self.corners[corner as usize].0))
                        .to_vec()
                })
                .collect(),
            ..PolyMesh::default()
        }
    }
}

/// A rectangle of the sheet: its first corner and its size.
#[derive(Clone, Copy, Debug)]
pub(super) struct Chart(pub [f32; 4]);

impl Chart {
    /// The place `u` across it and `v` down it, a little in from its edge.
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        const EDGE: f32 = 0.003;
        let [x, y, wide, high] = self.0;
        Vec2::new(
            x + EDGE + (wide - 2.0 * EDGE) * u,
            y + EDGE + (high - 2.0 * EDGE) * v,
        )
    }
}

/// Where the parts lie on the sheet.
pub(super) const BODY: Chart = Chart([0.0, 0.0, 0.5, 0.75]);
pub(super) const LEG: Chart = Chart([0.0, 0.75, 0.25, 0.25]);
pub(super) const TOES: Chart = Chart([0.25, 0.75, 0.125, 0.125]);
pub(super) const WEB: Chart = Chart([0.25, 0.875, 0.125, 0.0625]);
pub(super) const FLESH: Chart = Chart([0.25, 0.9375, 0.125, 0.0625]);
pub(super) const BEAK: Chart = Chart([0.375, 0.75, 0.125, 0.25]);
