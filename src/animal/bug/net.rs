//! The net its skin is: points, what holds them, and the triangles between them
//! with their places on the painted sheet. Woven on the left, `x` above nought, and
//! mirrored at the end: both sides wear the same paint.

use glam::{Vec2, Vec3};

use crate::mesh::PolyMesh;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

/// What holds a point.
pub(super) type Held = [Influence; MAX_INFLUENCES];

/// Which piece of it a place is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    /// The hind part.
    Hind,
    /// The middle, which the legs stand on.
    Chest,
    /// The head.
    Head,
    /// The hard cases over its wings, or the wings that lie over its back.
    Cases,
    /// A pair of legs, the first nought; how far along counts its four pieces.
    Leg(u8),
    /// The limb before the legs.
    Arm,
    /// The feelers.
    Feeler,
    /// The jaws.
    Jaw,
    /// The horns.
    Horn,
    /// The tail over the back.
    Tail,
    /// The upper side of the fore wings and of the hind ones: across from the
    /// leading edge to the trailing one, and how far out.
    Upper(u8),
    /// Their under side.
    Lower(u8),
}

/// One point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Point {
    pub at: Vec3,
    pub hold: Held,
    pub piece: Piece,
    /// Which way hair lies there: toward the tail and down the legs.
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

/// Held by some joints in shares that sum to one.
pub(super) fn shared(by: &[(usize, f32)]) -> Held {
    let mut hold = Held::default();
    let mut all: Vec<(usize, f32)> = by.iter().copied().filter(|own| own.1 > 1e-4).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let sum: f32 = all.iter().map(|own| own.1).sum();
    for (slot, (joint, share)) in hold.iter_mut().zip(all) {
        *slot = Influence {
            joint: joint as u16,
            weight: share / sum,
        };
    }
    hold
}

/// A rectangle of the sheet: its first corner and its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Chart(pub [f32; 4]);

/// How far in from its edge a chart is used.
pub(super) const EDGE: f32 = 0.0025;

impl Chart {
    /// The place `u` across it and `v` down it, a little in from its edge.
    pub fn at(&self, u: f32, v: f32) -> Vec2 {
        let [x, y, wide, high] = self.0;
        Vec2::new(
            x + EDGE + (wide - 2.0 * EDGE) * u,
            y + EDGE + (high - 2.0 * EDGE) * v,
        )
    }

    /// Where on it a place of the sheet is.
    pub fn on(&self, at: Vec2) -> Vec2 {
        let [x, y, wide, high] = self.0;
        Vec2::new(
            (at.x - x - EDGE) / (wide - 2.0 * EDGE),
            (at.y - y - EDGE) / (high - 2.0 * EDGE),
        )
    }

    /// A spot of it, for what is too small to have a chart of its own.
    pub fn spot(&self, u: f32, v: f32) -> Self {
        let at = self.at(u, v);
        Self([at.x - EDGE * 1.4, at.y - EDGE * 1.4, EDGE * 2.8, EDGE * 2.8])
    }

    /// One of `of` parts across it.
    pub fn part(&self, k: usize, of: usize) -> Self {
        let [x, y, wide, high] = self.0;
        let own = wide / of as f32;
        Self([x + own * k as f32, y, own, high])
    }
}

/// How something is swept: a ring of points at each of its places.
pub(super) struct Sweep<'a> {
    pub piece: Piece,
    pub chart: Chart,
    /// The places along it.
    pub places: &'a [f32],
    /// Whether hair on it lies back to where it begins.
    pub back: bool,
    /// How many points a ring has.
    pub sides: usize,
    /// Whether the ring goes from the top to the bottom on the left alone.
    pub half: bool,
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

    fn place(&self, corner: u32) -> Vec3 {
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

    /// The quads between two rows of as many corners, `a` before `b`: they face to
    /// where a row, turned with the clock, looks.
    pub fn strip(&mut self, a: &[u32], b: &[u32]) {
        for i in 1..a.len() {
            self.quad([a[i], a[i - 1], b[i - 1], b[i]]);
        }
    }

    /// Weaves what is swept, `at` its place along it and round it, in half turns
    /// from the top where it is `half` and in whole ones where it is not.
    pub fn sweep(
        &mut self,
        own: &Sweep<'_>,
        at: impl Fn(f32, f32) -> Vec3,
        hold: impl Fn(f32) -> Held,
    ) {
        let last = own.places.len() - 1;
        let mut before: Vec<u32> = Vec::new();
        for (row, &t) in own.places.iter().enumerate() {
            let held = hold(t);
            let mut ring = Vec::with_capacity(own.sides + 1);
            let pole = row == 0 || row == last;
            let mut first = 0;
            for side in 0..=own.sides {
                let round = side as f32 / own.sides as f32;
                let closes = side == own.sides && !own.half;
                let point = if side > 0 && (pole || closes) {
                    first
                } else {
                    let round = if pole { 0.0 } else { round };
                    let way = at((t + 0.03).min(1.0), round) - at((t - 0.03).max(0.0), round);
                    self.point(Point {
                        at: at(t, round),
                        hold: held,
                        piece: own.piece,
                        lie: if own.back { -way } else { way }.normalize_or_zero(),
                    })
                };
                if side == 0 {
                    first = point;
                }
                ring.push(self.corner(point, own.chart.at(t, round)));
            }
            if row > 0 {
                self.strip(&before, &ring);
            }
            before = ring;
        }
    }

    /// Finds which way the skin faces at each point.
    pub fn shade(&mut self) {
        let mut normals = vec![Vec3::ZERO; self.points.len()];
        for t in &self.triangles {
            let t = t.map(|corner| usize::from(self.corners[corner as usize].0));
            let own = t.map(|point| self.points[point].at);
            let facing = (own[1] - own[0]).cross(own[2] - own[0]).normalize_or_zero();
            // By the angle a triangle has at a point and not by its size.
            for (k, point) in t.into_iter().enumerate() {
                let (p, q, r) = (own[k], own[(k + 1) % 3], own[(k + 2) % 3]);
                let width = (q - p)
                    .normalize_or_zero()
                    .cross((r - p).normalize_or_zero())
                    .length();
                normals[point] += facing * width;
            }
        }
        self.normals = normals
            .into_iter()
            .map(|facing| facing.normalize_or(Vec3::Y))
            .collect();
    }

    /// Adds the other side, `pairs` the joint across from each.
    pub fn mirror(&mut self, pairs: &[u16]) {
        let twins: Vec<u16> = (0..self.points.len())
            .map(|k| {
                let own = self.points[k];
                if own.at.x == 0.0 {
                    return k as u16;
                }
                self.points.push(Point {
                    at: Vec3::new(-own.at.x, own.at.y, own.at.z),
                    lie: Vec3::new(-own.lie.x, own.lie.y, own.lie.z),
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
