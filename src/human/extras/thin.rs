//! The ceiling: however much a record piles on, a person draws no more than
//! [`CEILING`] triangles.
//!
//! Below it nothing is touched. Above it the pieces, and only they, give up
//! what is too many: edges are drawn together one by one, the one that changes
//! the shape least first, so flat steel goes long before the hook of a claw,
//! and a feather is a feather to the last. Should even that not do, the
//! smallest of what a piece has many of go - scales, locks - and never a piece
//! altogether.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use glam::{DVec3, Vec3};

use crate::avatar::{AvatarMesh, MeshKind};
use crate::mesh::PolyMesh;

/// The most triangles a person may draw with everything on.
pub(crate) const CEILING: usize = 25_450;

/// The least triangles a separate bit of a piece keeps: a closed one is a
/// solid still, an open one still has its two halves.
const LEAST: [usize; 2] = [4, 2];

/// Squared distances to planes, summed: the upper half of a symmetric 4 by 4.
#[derive(Clone, Copy, Default)]
struct Planes([f64; 10]);

impl Planes {
    fn add(&mut self, normal: DVec3, at: DVec3, weight: f64) {
        let d = -normal.dot(at);
        let [a, b, c] = normal.to_array();
        let own = [
            a * a,
            a * b,
            a * c,
            a * d,
            b * b,
            b * c,
            b * d,
            c * c,
            c * d,
            d * d,
        ];
        for (sum, own) in self.0.iter_mut().zip(own) {
            *sum += own * weight;
        }
    }

    fn join(&mut self, other: &Self) {
        for (sum, own) in self.0.iter_mut().zip(other.0) {
            *sum += own;
        }
    }

    fn at(&self, p: DVec3) -> f64 {
        let q = &self.0;
        let [x, y, z] = p.to_array();
        q[0] * x * x
            + q[4] * y * y
            + q[7] * z * z
            + q[9]
            + 2.0 * (q[1] * x * y + q[2] * x * z + q[5] * y * z)
            + 2.0 * (q[3] * x + q[6] * y + q[8] * z)
    }
}

/// All pieces as one surface: corners that lie together and are carried alike
/// are one point of it.
struct Surface {
    /// The point of every vertex.
    point: Vec<usize>,
    at: Vec<DVec3>,
    planes: Vec<Planes>,
    /// The triangles round every point; some may be gone.
    round: Vec<Vec<usize>>,
    /// Each triangle by its points and by its vertices.
    faces: Vec<[usize; 3]>,
    corners: Vec<[usize; 3]>,
    gone: Vec<bool>,
    /// How often a point changed: an older bid for it is void.
    turn: Vec<u32>,
    /// The separate bit every point belongs to, and how many triangles that
    /// has and must keep.
    bit: Vec<usize>,
    left: Vec<usize>,
    least: Vec<usize>,
}

/// A bid to draw one point into another: what it costs, the two, and how often
/// either had changed when it was made.
type Bid = Reverse<(u64, usize, usize, u32, u32)>;

impl Surface {
    fn of(meshes: &[&PolyMesh]) -> Self {
        let mut known = BTreeMap::new();
        let (mut point, mut at) = (Vec::new(), Vec::new());
        let mut corners = Vec::new();
        for (which, mesh) in meshes.iter().enumerate() {
            let first = point.len();
            for vertex in 0..mesh.vertex_count() {
                let p = mesh.positions[vertex];
                let held = mesh.skin[vertex].map(|own| (own.joint, own.weight.to_bits()));
                let key = (which, p.to_array().map(f32::to_bits), held);
                let own = *known.entry(key).or_insert_with(|| {
                    at.push(p.as_dvec3());
                    at.len() - 1
                });
                point.push(own);
            }
            corners.extend(
                mesh.triangulated()
                    .into_iter()
                    .map(|face| face.map(|corner| first + corner as usize)),
            );
        }
        let count = at.len();
        let mut surface = Self {
            faces: corners
                .iter()
                .map(|corners: &[usize; 3]| corners.map(|vertex| point[vertex]))
                .collect(),
            gone: vec![false; corners.len()],
            point,
            at,
            planes: vec![Planes::default(); count],
            round: vec![Vec::new(); count],
            corners,
            turn: vec![0; count],
            bit: (0..count).collect(),
            left: vec![0; count],
            least: vec![LEAST[0]; count],
        };
        surface.join();
        surface
    }

    /// Finds the separate bits, and what every point costs to move.
    fn join(&mut self) {
        fn root(of: &mut [usize], mut at: usize) -> usize {
            while of[at] != at {
                of[at] = of[of[at]];
                at = of[at];
            }
            at
        }
        let mut edges: BTreeMap<(usize, usize), (usize, usize)> = BTreeMap::new();
        for (which, &[a, b, c]) in self.faces.iter().enumerate() {
            for own in [a, b, c] {
                self.round[own].push(which);
            }
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let (one, other) = (root(&mut self.bit, from), root(&mut self.bit, to));
                self.bit[one.max(other)] = one.min(other);
                edges
                    .entry((from.min(to), from.max(to)))
                    .or_insert((0, which))
                    .0 += 1;
            }
        }
        for at in 0..self.bit.len() {
            self.bit[at] = root(&mut self.bit, at);
        }
        for which in 0..self.faces.len() {
            let face = self.faces[which];
            self.left[self.bit[face[0]]] += 1;
            let normal = self.normal(face);
            let area = normal.length();
            if area > 0.0 {
                for own in face {
                    self.planes[own].add(normal / area, self.at[own], area);
                }
            }
        }
        // An open edge is a wall: a feather keeps its outline.
        for (&(from, to), &(count, which)) in &edges {
            if count != 1 {
                continue;
            }
            self.least[self.bit[from]] = LEAST[1];
            let along = self.at[to] - self.at[from];
            let wall = along
                .cross(self.normal(self.faces[which]))
                .normalize_or_zero();
            for own in [from, to] {
                self.planes[own].add(wall, self.at[own], along.length_squared());
            }
        }
    }

    fn normal(&self, [a, b, c]: [usize; 3]) -> DVec3 {
        (self.at[b] - self.at[a]).cross(self.at[c] - self.at[a])
    }

    /// The points an edge joins to one.
    fn near(&self, at: usize) -> Vec<usize> {
        let mut near: Vec<usize> = self.round[at]
            .iter()
            .filter(|&&which| !self.gone[which])
            .flat_map(|&which| self.faces[which])
            .filter(|&other| other != at)
            .collect();
        near.sort_unstable();
        near.dedup();
        near
    }

    /// Bids for every edge of a point that leads to one past `after`.
    fn bids(&self, from: usize, after: Option<usize>, bids: &mut BinaryHeap<Bid>) {
        for to in self.near(from) {
            if after.is_some_and(|after| to <= after) {
                continue;
            }
            let mut planes = self.planes[from];
            planes.join(&self.planes[to]);
            // Between two that change nothing the shorter goes first.
            let far = self.at[from].distance_squared(self.at[to]);
            for (one, other) in [(from, to), (to, from)] {
                let cost = planes.at(self.at[other]).max(0.0) + 1.0e-6 * far * far;
                bids.push(Reverse((
                    cost.to_bits(),
                    one,
                    other,
                    self.turn[one],
                    self.turn[other],
                )));
            }
        }
    }

    /// Draws `from` into `to` if the surface stays whole, and says how many
    /// triangles went.
    fn draw(&mut self, from: usize, to: usize) -> usize {
        let shared: Vec<usize> = self.round[from]
            .iter()
            .copied()
            .filter(|&which| !self.gone[which] && self.faces[which].contains(&to))
            .collect();
        let bit = self.bit[from];
        if shared.is_empty() || self.left[bit] < self.least[bit] + shared.len() {
            return 0;
        }
        let (near, other) = (self.near(from), self.near(to));
        let common = near.iter().filter(|at| other.binary_search(at).is_ok());
        if common.count() != shared.len() {
            return 0;
        }
        // Nothing may turn over or shrink to a splinter.
        for &which in &self.round[from] {
            if self.gone[which] || shared.contains(&which) {
                continue;
            }
            let was = self.normal(self.faces[which]);
            let now = self.normal(self.faces[which].map(|at| if at == from { to } else { at }));
            if now.dot(was) <= 0.25 * now.length() * was.length() {
                return 0;
            }
        }
        for &which in &shared {
            self.gone[which] = true;
        }
        self.left[bit] -= shared.len();
        for which in std::mem::take(&mut self.round[from]) {
            if !self.gone[which] {
                self.faces[which] = self.faces[which].map(|at| if at == from { to } else { at });
                self.round[to].push(which);
            }
        }
        let planes = self.planes[from];
        self.planes[to].join(&planes);
        self.turn[from] += 1;
        self.turn[to] += 1;
        shared.len()
    }
}

/// Takes `over` triangles out of a person's pieces. `starts` says at which
/// vertex of the solid and of the veiled mesh each piece begins.
pub(crate) fn thin(meshes: &mut [AvatarMesh], starts: &[[usize; 2]], mut over: usize) {
    let mut drawn: Vec<(usize, &mut PolyMesh)> = meshes
        .iter_mut()
        .filter_map(|mesh| match mesh.kind {
            MeshKind::Extra => Some((0, &mut mesh.mesh)),
            MeshKind::Veil => Some((1, &mut mesh.mesh)),
            _ => None,
        })
        .collect();
    let all: Vec<&PolyMesh> = drawn.iter().map(|(_, mesh)| &**mesh).collect();
    let mut surface = Surface::of(&all);
    let mut bids = BinaryHeap::new();
    // Every point starts with its own corners; who else joined it later.
    let mut into: Vec<usize> = (0..surface.at.len()).collect();
    for at in 0..surface.at.len() {
        surface.bids(at, Some(at), &mut bids);
    }
    while over > 0 {
        let Some(Reverse((_, from, to, one, other))) = bids.pop() else {
            break;
        };
        if surface.turn[from] != one || surface.turn[to] != other || into[from] != from {
            continue;
        }
        let went = surface.draw(from, to);
        if went > 0 {
            into[from] = to;
            over = over.saturating_sub(went);
            surface.bids(to, None, &mut bids);
        }
    }
    if over > 0 {
        let owner = |vertex: usize| -> usize {
            let (mut first, mut own) = (0, 0);
            for (which, mesh) in &drawn {
                let next = first + mesh.vertex_count();
                if vertex < next {
                    own = starts
                        .iter()
                        .rposition(|start| start[*which] <= vertex - first)
                        .unwrap_or(0);
                    break;
                }
                first = next;
            }
            own
        };
        drop_least(&mut surface, owner, over);
    }

    let whole = |mut at: usize| {
        while into[at] != at {
            at = into[at];
        }
        at
    };
    let mut first = 0;
    for (_, mesh) in &mut drawn {
        let count = mesh.vertex_count();
        **mesh = rebuilt(mesh, &surface, first, &whole);
        first += count;
    }
}

/// Lets the smallest separate bits go, first of those a piece has many of;
/// each piece keeps the largest it has.
fn drop_least(surface: &mut Surface, owner: impl Fn(usize) -> usize, mut over: usize) {
    let mut bits: BTreeMap<usize, (f64, usize, Vec<usize>)> = BTreeMap::new();
    for which in 0..surface.faces.len() {
        if !surface.gone[which] {
            let face = surface.faces[which];
            let area = surface.normal(face).length();
            let own = bits
                .entry(surface.bit[face[0]])
                .or_insert_with(|| (0.0, owner(surface.corners[which][0]), Vec::new()));
            own.0 += area;
            own.2.push(which);
        }
    }
    let mut bits: Vec<(f64, usize, Vec<usize>)> = bits.into_values().collect();
    bits.sort_by(|a, b| a.0.total_cmp(&b.0));
    for keep in [0.4, 0.0] {
        let mut many: BTreeMap<usize, usize> = BTreeMap::new();
        for (_, own, faces) in &bits {
            *many.entry(*own).or_default() += usize::from(!faces.is_empty());
        }
        let least: BTreeMap<usize, usize> = many
            .iter()
            .map(|(&own, &count)| (own, ((count as f32 * keep) as usize).max(1)))
            .collect();
        for (_, own, faces) in &mut bits {
            if over == 0 {
                return;
            }
            let left = many.entry(*own).or_default();
            if faces.is_empty() || *left <= least[own] {
                continue;
            }
            *left -= 1;
            over = over.saturating_sub(faces.len());
            for which in std::mem::take(faces) {
                surface.gone[which] = true;
            }
        }
    }
}

/// What is left of one mesh, whose vertices begin at `first` of the surface.
fn rebuilt(
    mesh: &PolyMesh,
    surface: &Surface,
    first: usize,
    whole: &impl Fn(usize) -> usize,
) -> PolyMesh {
    let count = mesh.vertex_count();
    let own = &surface.point[first..first + count];
    // The first vertex of every point, and how many it had.
    let mut stands: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for (vertex, &point) in own.iter().enumerate() {
        stands.entry(point).or_insert((vertex, 0)).1 += 1;
    }
    let mut named: Vec<Option<u32>> = vec![None; count];
    let mut made = PolyMesh::new();
    let mut turned: Vec<(usize, Vec3)> = Vec::new();
    let mut from: Vec<usize> = Vec::new();
    for (which, corners) in surface.corners.iter().enumerate() {
        if surface.gone[which] || !(first..first + count).contains(&corners[0]) {
            continue;
        }
        let normal = surface.normal(surface.faces[which]).as_vec3();
        let face = corners.map(|corner| {
            let vertex = corner - first;
            let name = *named[vertex].get_or_insert_with(|| {
                let point = whole(own[vertex]);
                let (stand, _) = stands[&point];
                made.positions.push(mesh.positions[stand]);
                made.skin.push(mesh.skin[stand]);
                made.uvs.push(mesh.uvs[vertex]);
                made.colours.push(mesh.colours[vertex]);
                made.normals.push(mesh.normals[vertex]);
                turned.push((point, Vec3::ZERO));
                from.push(vertex);
                made.positions.len() as u32 - 1
            });
            turned[name as usize].1 += normal;
            name
        });
        made.faces.push(face.to_vec());
    }
    // Where the surface changed it is lit anew: smooth where it was smooth,
    // broken where each face had corners of its own.
    for at in 0..turned.len() {
        let (point, mut normal) = turned[at];
        if surface.turn[point] == 0 {
            continue;
        }
        if stands[&own[from[at]]].1 == 1 {
            normal = surface.round[point]
                .iter()
                .filter(|&&which| !surface.gone[which])
                .map(|&which| surface.normal(surface.faces[which]).as_vec3())
                .sum();
        }
        made.normals[at] = normal.normalize_or(made.normals[at]);
    }
    made
}
