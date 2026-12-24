//! Triangles: reading a sculpt, asking what a ray meets or what lies nearest,
//! and cutting a mesh down to its left half.

use std::collections::HashMap;

use glam::{DVec3, Vec3};
use rayon::prelude::*;

/// A sculpt, or the body it was made on.
#[derive(Clone, Default)]
pub struct Mesh {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    /// Linear colour and gloss, one per point.
    pub colours: Vec<[f32; 4]>,
    pub triangles: Vec<[u32; 3]>,
}

impl Mesh {
    /// Reads a sculptor's plain dump: counts, points, normals, colours,
    /// triangles, and a hundred plus the gloss in percent for each triangle.
    pub fn open(path: &str) -> Self {
        let bytes = std::fs::read(path).unwrap_or_else(|why| panic!("{path}: {why}"));
        let word = |at: usize| u32::from_le_bytes(bytes[at * 4..at * 4 + 4].try_into().unwrap());
        let (count, faces) = (word(0) as usize, word(1) as usize);
        let vectors = |block: usize| -> Vec<Vec3> {
            (0..count)
                .map(|i| {
                    Vec3::from_array(std::array::from_fn(|k| {
                        f32::from_bits(word(2 + (block * count + i) * 3 + k))
                    }))
                })
                .collect()
        };
        let first = 2 + count * 9;
        let triangles: Vec<[u32; 3]> = (0..faces)
            .map(|i| std::array::from_fn(|k| word(first + i * 3 + k)))
            .collect();
        let mut colours: Vec<[f32; 4]> = vectors(2).iter().map(|c| [c.x, c.y, c.z, 0.0]).collect();
        for (i, triangle) in triangles.iter().enumerate() {
            let gloss = (word(first + faces * 3 + i) as f32 - 100.0) / 100.0;
            for &k in triangle {
                colours[k as usize][3] = gloss;
            }
        }
        Self {
            points: vectors(0),
            normals: vectors(1),
            colours,
            triangles,
        }
    }

    pub fn corners(&self, triangle: usize) -> [Vec3; 3] {
        self.triangles[triangle].map(|k| self.points[k as usize])
    }

    /// Two meshes as one.
    pub fn join(&mut self, other: &Self) {
        let first = self.points.len() as u32;
        self.points.extend(&other.points);
        self.normals.extend(&other.normals);
        self.colours.extend(&other.colours);
        self.triangles
            .extend(other.triangles.iter().map(|t| t.map(|k| k + first)));
    }

    pub fn shade(&mut self) {
        let mut normals = vec![Vec3::ZERO; self.points.len()];
        for t in 0..self.triangles.len() {
            let [a, b, c] = self.corners(t);
            for k in self.triangles[t] {
                normals[k as usize] += (b - a).cross(c - a);
            }
        }
        self.normals = normals.iter().map(|n| n.normalize_or(Vec3::Y)).collect();
    }

    /// Only the triangles asked for, and only the points they use.
    pub fn only(&self, keep: impl Fn(usize) -> bool) -> Self {
        let mut to = vec![u32::MAX; self.points.len()];
        let mut out = Self::default();
        for t in (0..self.triangles.len()).filter(|&t| keep(t)) {
            let triangle = self.triangles[t].map(|k| {
                let k = k as usize;
                if to[k] == u32::MAX {
                    to[k] = out.points.len() as u32;
                    out.points.push(self.points[k]);
                    out.normals.push(self.normals[k]);
                    out.colours.push(self.colours[k]);
                }
                to[k]
            });
            out.triangles.push(triangle);
        }
        out
    }

    /// Triangles over a centimetre long and not an eighth as high: at a hem
    /// they stick out as slivers.
    pub fn needles(&self) -> Vec<usize> {
        (0..self.triangles.len())
            .filter(|&t| {
                let [a, b, c] = self.corners(t);
                let long = a.distance(b).max(b.distance(c)).max(c.distance(a));
                long > 0.010 && (b - a).cross(c - a).length() / long < long / 8.0
            })
            .collect()
    }

    /// Edges with more than two triangles, border loops, the short ones among
    /// them, and points - edges + triangles: what a reduction may trip over.
    pub fn state(&self) -> [i64; 4] {
        let mut sides: HashMap<(u32, u32), u32> = HashMap::new();
        for t in &self.triangles {
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                *sides.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        let mut edge: HashMap<u32, Vec<u32>> = HashMap::new();
        for (&(a, b), _) in sides.iter().filter(|(_, n)| **n == 1) {
            edge.entry(a).or_default().push(b);
            edge.entry(b).or_default().push(a);
        }
        let (mut loops, mut short) = (0, 0);
        let mut met = std::collections::HashSet::new();
        for &start in edge.keys() {
            if !met.insert(start) {
                continue;
            }
            let (mut todo, mut long) = (vec![start], 0.0);
            while let Some(k) = todo.pop() {
                for &n in &edge[&k] {
                    long += 0.5 * self.points[k as usize].distance(self.points[n as usize]);
                    if met.insert(n) {
                        todo.push(n);
                    }
                }
            }
            loops += 1;
            short += i64::from(long < 0.08);
        }
        let odd = sides.values().filter(|n| **n > 2).count() as i64;
        [
            odd,
            loops,
            short,
            self.points.len() as i64 - sides.len() as i64 + self.triangles.len() as i64,
        ]
    }

    /// The same mesh with no edge that more than two triangles meet at: where
    /// two folds of a sculpt touch along a line they are taken apart again,
    /// each fold keeping its own skin.
    pub fn parted(&self) -> Self {
        let mut sides: HashMap<(u32, u32), Vec<u32>> = HashMap::new();
        for (t, f) in self.triangles.iter().enumerate() {
            for i in 0..3 {
                let (a, b) = (f[i], f[(i + 1) % 3]);
                sides
                    .entry((a.min(b), a.max(b)))
                    .or_default()
                    .push(t as u32);
            }
        }
        // Corners that stay one point, joined triangle by triangle.
        let corner = |t: u32, k: u32| {
            t * 3
                + self.triangles[t as usize]
                    .iter()
                    .position(|&n| n == k)
                    .unwrap() as u32
        };
        let mut parent: Vec<u32> = (0..self.triangles.len() as u32 * 3).collect();
        fn root(parent: &mut [u32], mut at: u32) -> u32 {
            while parent[at as usize] != at {
                parent[at as usize] = parent[parent[at as usize] as usize];
                at = parent[at as usize];
            }
            at
        }
        let mut keys: Vec<_> = sides.keys().copied().collect();
        keys.sort_unstable();
        for key in keys {
            let on = &sides[&key];
            let mut pairs = Vec::new();
            if let [one, two] = on[..] {
                pairs.push((one, two));
            } else if on.len() == 4 {
                // Round the edge, the cloth lies between a triangle that runs
                // one way along it and the next that runs the other way.
                let (a, b) = (self.points[key.0 as usize], self.points[key.1 as usize]);
                let way = (b - a).normalize_or(Vec3::Y);
                let (u, v) = way.any_orthonormal_pair();
                let mut round: Vec<(f32, u32, bool)> = on
                    .iter()
                    .map(|&t| {
                        let f = self.triangles[t as usize];
                        let i = f
                            .iter()
                            .position(|&n| n != key.0 && n != key.1)
                            .unwrap_or(0);
                        let off = self.points[f[i] as usize] - a;
                        (off.dot(v).atan2(off.dot(u)), t, f[(i + 1) % 3] == key.0)
                    })
                    .collect();
                round.sort_by(|x, y| x.0.total_cmp(&y.0));
                for i in 0..4 {
                    let (one, two) = (round[i], round[(i + 1) % 4]);
                    if one.2 && !two.2 {
                        pairs.push((one.1, two.1));
                    }
                }
            }
            for (one, two) in pairs {
                for k in [key.0, key.1] {
                    let (x, y) = (
                        root(&mut parent, corner(one, k)),
                        root(&mut parent, corner(two, k)),
                    );
                    parent[x.max(y) as usize] = x.min(y);
                }
            }
        }
        let mut out = Self::default();
        let mut to = vec![u32::MAX; parent.len()];
        for (t, f) in self.triangles.iter().enumerate() {
            out.triangles.push(std::array::from_fn(|i| {
                let r = root(&mut parent, (t * 3 + i) as u32) as usize;
                if to[r] == u32::MAX {
                    to[r] = out.points.len() as u32;
                    out.points.push(self.points[f[i] as usize]);
                    out.normals.push(self.normals[f[i] as usize]);
                    out.colours.push(self.colours[f[i] as usize]);
                }
                to[r]
            }));
        }
        out
    }

    /// Which triangles to keep so that `kept` has no pinholes: patches left
    /// out that are smaller than `small` square metres come back.
    pub fn mended(&self, kept: &[bool], small: f32) -> Vec<bool> {
        let mut out: Vec<bool> = self
            .triangles
            .iter()
            .map(|t| t.iter().any(|&k| kept[k as usize]))
            .collect();
        let away: Vec<usize> = (0..out.len()).filter(|&t| !out[t]).collect();
        let holes = Self {
            triangles: away.iter().map(|&t| self.triangles[t]).collect(),
            ..self.clone()
        };
        let (piece, count) = holes.pieces();
        let mut area = vec![0.0; count];
        for (t, &k) in piece.iter().enumerate() {
            let [a, b, c] = holes.corners(t);
            area[k] += 0.5 * (b - a).cross(c - a).length();
        }
        for (&t, &k) in away.iter().zip(&piece) {
            out[t] = area[k] < small;
        }
        out
    }

    /// The loose pieces: which piece each triangle belongs to, and how many.
    pub fn pieces(&self) -> (Vec<usize>, usize) {
        let mut parent: Vec<u32> = (0..self.points.len() as u32).collect();
        fn root(parent: &mut [u32], mut at: u32) -> u32 {
            while parent[at as usize] != at {
                parent[at as usize] = parent[parent[at as usize] as usize];
                at = parent[at as usize];
            }
            at
        }
        for t in &self.triangles {
            let a = root(&mut parent, t[0]);
            for &k in &t[1..] {
                let b = root(&mut parent, k);
                parent[b as usize] = a;
            }
        }
        let mut names = HashMap::new();
        let of = self
            .triangles
            .iter()
            .map(|t| {
                let r = root(&mut parent, t[0]);
                let next = names.len();
                *names.entry(r).or_insert(next)
            })
            .collect();
        (of, names.len())
    }

    /// What lies on the left of the midline. Points within a hair of it are
    /// laid on it, and triangles across it are cut.
    pub fn left(&self) -> Self {
        const HAIR: f32 = 0.0004;
        let mut mesh = self.clone();
        for p in &mut mesh.points {
            if p.x.abs() < HAIR {
                p.x = 0.0;
            }
        }
        let mut cuts: HashMap<(u32, u32), u32> = HashMap::new();
        let mut out = Vec::new();
        for t in mesh.triangles.clone() {
            let side = t.map(|k| mesh.points[k as usize].x);
            if side.iter().all(|&x| x <= 0.0) {
                continue;
            }
            if side.iter().all(|&x| x >= 0.0) {
                out.push(t);
                continue;
            }
            let mut ring = Vec::with_capacity(4);
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                let (xa, xb) = (side[i], side[(i + 1) % 3]);
                if xa >= 0.0 {
                    ring.push(a);
                }
                if xa * xb < 0.0 {
                    let key = (a.min(b), a.max(b));
                    let at = *cuts.entry(key).or_insert_with(|| {
                        let (a, b) = (key.0 as usize, key.1 as usize);
                        let s = mesh.points[a].x / (mesh.points[a].x - mesh.points[b].x);
                        let mut p = mesh.points[a].lerp(mesh.points[b], s);
                        p.x = 0.0;
                        mesh.points.push(p);
                        mesh.normals.push(
                            mesh.normals[a]
                                .lerp(mesh.normals[b], s)
                                .normalize_or(Vec3::Y),
                        );
                        let (ca, cb) = (mesh.colours[a], mesh.colours[b]);
                        mesh.colours
                            .push(std::array::from_fn(|k| ca[k] + (cb[k] - ca[k]) * s));
                        mesh.points.len() as u32 - 1
                    });
                    ring.push(at);
                }
            }
            for i in 1..ring.len().saturating_sub(1) {
                out.push([ring[0], ring[i], ring[i + 1]]);
            }
        }
        mesh.triangles = out;
        mesh.only(|_| true)
    }
}

/// A tree of boxes over a mesh's triangles.
pub struct Tree<'a> {
    pub mesh: &'a Mesh,
    nodes: Vec<Node>,
    order: Vec<u32>,
}

/// A box; a leaf holds `count` triangles from `first`, another node's two
/// children stand at `first` and the one after it.
#[derive(Clone, Copy)]
struct Node {
    low: Vec3,
    high: Vec3,
    first: u32,
    count: u32,
}

/// Where a ray or a question met the surface: how far, which triangle, and
/// the weights of its corners.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub far: f32,
    pub triangle: usize,
    pub weights: [f32; 3],
}

impl Hit {
    pub fn mix<T>(&self, mesh: &Mesh, of: impl Fn(usize) -> T) -> T
    where
        T: std::ops::Mul<f32, Output = T> + std::ops::Add<Output = T>,
    {
        let [a, b, c] = mesh.triangles[self.triangle].map(|k| of(k as usize));
        a * self.weights[0] + b * self.weights[1] + c * self.weights[2]
    }
}

impl<'a> Tree<'a> {
    pub fn new(mesh: &'a Mesh) -> Self {
        let middles: Vec<Vec3> = (0..mesh.triangles.len())
            .map(|t| mesh.corners(t).iter().sum::<Vec3>() / 3.0)
            .collect();
        let mut order: Vec<u32> = (0..mesh.triangles.len() as u32).collect();
        let all = Node {
            low: Vec3::ZERO,
            high: Vec3::ZERO,
            first: 0,
            count: order.len() as u32,
        };
        let mut nodes = vec![all];
        let mut todo = vec![0usize];
        while let Some(at) = todo.pop() {
            let (first, count) = (nodes[at].first as usize, nodes[at].count as usize);
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            let (mut least, mut most) = (Vec3::MAX, Vec3::MIN);
            for &t in &order[first..first + count] {
                for p in mesh.corners(t as usize) {
                    low = low.min(p);
                    high = high.max(p);
                }
                least = least.min(middles[t as usize]);
                most = most.max(middles[t as usize]);
            }
            nodes[at].low = low;
            nodes[at].high = high;
            if count <= 4 {
                continue;
            }
            let axis = (most - least).max_position();
            order[first..first + count].select_nth_unstable_by(count / 2, |a, b| {
                middles[*a as usize][axis].total_cmp(&middles[*b as usize][axis])
            });
            let child = nodes.len();
            for (first, count) in [(first, count / 2), (first + count / 2, count - count / 2)] {
                nodes.push(Node {
                    low,
                    high,
                    first: first as u32,
                    count: count as u32,
                });
            }
            nodes[at].first = child as u32;
            nodes[at].count = 0;
            todo.extend([child, child + 1]);
        }
        Self { mesh, nodes, order }
    }

    /// Calls `with` for every meeting of a ray nearer than `far`; it answers
    /// how far to go on looking.
    fn along(&self, from: Vec3, way: Vec3, mut far: f32, mut with: impl FnMut(Hit) -> f32) {
        if self.mesh.triangles.is_empty() {
            return;
        }
        let inverse = way.recip();
        let mut todo = vec![0u32];
        while let Some(at) = todo.pop() {
            let node = &self.nodes[at as usize];
            let (a, b) = ((node.low - from) * inverse, (node.high - from) * inverse);
            let enter = a.min(b).max_element().max(0.0);
            let leave = a.max(b).min_element().min(far);
            if enter > leave * 1.00001 + 1e-6 {
                continue;
            }
            if node.count == 0 {
                todo.extend([node.first, node.first + 1]);
                continue;
            }
            for &t in &self.order[node.first as usize..(node.first + node.count) as usize] {
                let [a, b, c] = self.mesh.corners(t as usize);
                let (ab, ac) = (b - a, c - a);
                let p = way.cross(ac);
                let det = ab.dot(p);
                if det.abs() < 1e-14 {
                    continue;
                }
                let s = from - a;
                let u = s.dot(p) / det;
                let q = s.cross(ab);
                let v = way.dot(q) / det;
                let d = ac.dot(q) / det;
                if u < -1e-5 || v < -1e-5 || u + v > 1.00001 || d < 1e-6 || d > far {
                    continue;
                }
                far = far.min(with(Hit {
                    far: d,
                    triangle: t as usize,
                    weights: [1.0 - u - v, u, v],
                }));
            }
        }
    }

    /// Whether anything stands in a ray's way.
    pub fn blocked(&self, from: Vec3, way: Vec3, far: f32) -> bool {
        let mut met = false;
        self.along(from, way, far, |_| {
            met = true;
            -1.0
        });
        met
    }

    /// Everything a ray meets, in no order.
    pub fn all(&self, from: Vec3, way: Vec3, far: f32) -> Vec<Hit> {
        let mut met = Vec::new();
        self.along(from, way, far, |hit| {
            met.push(hit);
            far
        });
        met
    }

    /// The nearest place on the surface among the triangles `with` allows.
    pub fn nearest(&self, to: Vec3, far: f32, with: impl Fn(usize) -> bool) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        let mut within = far * far;
        let gap = |node: &Node| {
            (node.low - to)
                .max(to - node.high)
                .max(Vec3::ZERO)
                .length_squared()
        };
        let mut todo = vec![0u32];
        while let Some(at) = todo.pop() {
            let node = &self.nodes[at as usize];
            if gap(node) > within {
                continue;
            }
            if node.count == 0 {
                let (l, r) = (node.first, node.first + 1);
                if gap(&self.nodes[l as usize]) < gap(&self.nodes[r as usize]) {
                    todo.extend([r, l]);
                } else {
                    todo.extend([l, r]);
                }
                continue;
            }
            for &t in &self.order[node.first as usize..(node.first + node.count) as usize] {
                if !with(t as usize) {
                    continue;
                }
                let weights = closest(to, self.mesh.corners(t as usize));
                let [a, b, c] = self.mesh.corners(t as usize);
                let d = (a * weights[0] + b * weights[1] + c * weights[2] - to).length_squared();
                if d < within {
                    within = d;
                    best = Some(Hit {
                        far: d.sqrt(),
                        triangle: t as usize,
                        weights,
                    });
                }
            }
        }
        best
    }
}

/// The weights of the point of a triangle nearest to `p`.
fn closest(p: Vec3, [a, b, c]: [Vec3; 3]) -> [f32; 3] {
    let (ab, ac, ap) = (b - a, c - a, p - a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return [1.0, 0.0, 0.0];
    }
    let bp = p - b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return [0.0, 1.0, 0.0];
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return [1.0 - t, t, 0.0];
    }
    let cp = p - c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return [0.0, 0.0, 1.0];
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return [1.0 - t, 0.0, t];
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 >= d3 && d5 >= d6 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return [0.0, 1.0 - t, t];
    }
    let sum = 1.0 / (va + vb + vc);
    [1.0 - (vb + vc) * sum, vb * sum, vc * sum]
}

/// An even spread of directions over the half sphere about `up`, thicker
/// toward the middle, turned by `spin`.
pub fn dome(up: Vec3, count: usize, spin: f32) -> impl Iterator<Item = Vec3> {
    let (a, b) = up.any_orthonormal_pair();
    (0..count).map(move |i| {
        let r = ((i as f32 + 0.5) / count as f32).sqrt();
        let t = i as f32 * 2.399_963 + spin;
        a * (r * t.cos()) + b * (r * t.sin()) + up * (1.0 - r * r).sqrt()
    })
}

/// How much of the open air each point sees past `blocks`, from 0 to 1.
pub fn seen(mesh: &Mesh, blocks: &[Tree], rays: usize) -> Vec<f32> {
    mesh.points
        .par_iter()
        .zip(&mesh.normals)
        .enumerate()
        .map(|(i, (&p, &n))| {
            let from = p + n * 0.0008;
            let free = dome(n, rays, i as f32 * 0.7)
                .filter(|&way| !blocks.iter().any(|tree| tree.blocked(from, way, 3.0)))
                .count();
            free as f32 / rays as f32
        })
        .collect()
}

/// Where the surface turns over an edge, from 0 to 1 by point.
pub fn sharp(mesh: &Mesh) -> Vec<f32> {
    let mut mesh = mesh.clone();
    mesh.shade();
    let near = neighbours(mesh.points.len(), &mesh.triangles);
    let turn: Vec<f32> = (0..mesh.points.len())
        .into_par_iter()
        .map(|k| {
            near[k]
                .iter()
                .map(|&n| {
                    let far = mesh.points[k].distance(mesh.points[n as usize]).max(1e-4);
                    mesh.normals[k]
                        .dot(mesh.normals[n as usize])
                        .clamp(-1.0, 1.0)
                        .acos()
                        / far
                })
                .fold(0.0, f32::max)
        })
        .collect();
    // A roll of less than a centimetre, against folds of two and more.
    turn.iter()
        .map(|t| ((t - 90.0) / 90.0).clamp(0.0, 1.0))
        .collect()
}

/// How long a mesh is along its longest axis.
pub fn span(mesh: &Mesh) -> f32 {
    let (low, high) = mesh
        .points
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
            (low.min(p), high.max(p))
        });
    (high - low).max_element()
}

impl Mesh {
    /// The same mesh with its finest relief gone (Taubin's two steps, which
    /// do not shrink it). Borders and the midline stay where they are.
    pub fn calm(&self, rounds: usize) -> Self {
        let near = neighbours(self.points.len(), &self.triangles);
        let mut sides: HashMap<(u32, u32), u32> = HashMap::new();
        for t in &self.triangles {
            for i in 0..3 {
                let (a, b) = (t[i], t[(i + 1) % 3]);
                *sides.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        let mut held = vec![false; self.points.len()];
        for (&(a, b), _) in sides.iter().filter(|(_, n)| **n == 1) {
            held[a as usize] = true;
            held[b as usize] = true;
        }
        let mut mesh = self.clone();
        for round in 0..rounds * 2 {
            let step = if round % 2 == 0 { 0.5 } else { -0.52 };
            mesh.points = mesh
                .points
                .par_iter()
                .enumerate()
                .map(|(k, &p)| {
                    if near[k].is_empty() || (held[k] && p.x != 0.0) {
                        return p;
                    }
                    let mean = near[k]
                        .iter()
                        .map(|&n| mesh.points[n as usize])
                        .sum::<Vec3>()
                        / near[k].len() as f32;
                    let mut to = p + (mean - p) * step;
                    if held[k] {
                        // On the midline the other side pulls as this one does.
                        to.x = 0.0;
                    }
                    to
                })
                .collect();
        }
        mesh
    }
}

/// How many of many views from all around show each point: what a camera
/// finds through a narrow opening, few rays from the point itself would.
pub fn looked_at(mesh: &Mesh, blocks: &[Tree]) -> Vec<u32> {
    const VIEWS: usize = 170;
    const GRID: f32 = 0.006;
    let tree = Tree::new(mesh);
    let (low, high) = mesh
        .points
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), &p| {
            (low.min(p), high.max(p))
        });
    let (middle, reach) = ((low + high) * 0.5, (high - low).length() * 0.5);
    let steps = (2.0 * reach / GRID) as i32;
    let found: Vec<Vec<u32>> = (0..VIEWS)
        .into_par_iter()
        .map(|v| {
            // Spread evenly, but nobody looks up from under the floor.
            let y = -0.45 + 1.4 * (v as f32 + 0.5) / VIEWS as f32;
            let (s, c) = (v as f32 * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            let from = Vec3::new(r * c, y, r * s);
            let (a, b) = from.any_orthonormal_pair();
            let mut met = Vec::new();
            for i in 0..steps * steps {
                let (x, y) = (
                    (i % steps) as f32 * GRID - reach,
                    (i / steps) as f32 * GRID - reach,
                );
                if x * x + y * y > reach * reach {
                    continue;
                }
                let eye = middle + from * (reach + 0.5) + a * x + b * y;
                let first = tree
                    .all(eye, -from, 4.0)
                    .into_iter()
                    .min_by(|p, q| p.far.total_cmp(&q.far));
                if let Some(hit) = first
                    && !blocks
                        .iter()
                        .any(|block| block.blocked(eye, -from, hit.far - 0.0006))
                {
                    met.push(hit.triangle as u32);
                }
            }
            met.sort_unstable();
            met.dedup();
            met
        })
        .collect();
    let mut count = vec![0u32; mesh.points.len()];
    for t in found.into_iter().flatten() {
        for k in mesh.triangles[t as usize] {
            count[k as usize] += 1;
        }
    }
    count
}

/// Every point's neighbours along the edges.
pub fn neighbours(count: usize, triangles: &[[u32; 3]]) -> Vec<Vec<u32>> {
    let mut of = vec![Vec::new(); count];
    for t in triangles {
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            of[a as usize].push(b);
            of[b as usize].push(a);
        }
    }
    for list in &mut of {
        list.sort_unstable();
        list.dedup();
    }
    of
}

pub fn wide(p: Vec3) -> DVec3 {
    p.as_dvec3()
}
