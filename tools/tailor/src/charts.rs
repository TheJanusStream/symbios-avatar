//! Unwrapping: the light mesh cut into charts that lie flat without much
//! stretch, and the charts laid out on a sheet.

use std::collections::{BinaryHeap, HashMap};

use glam::{Vec2, Vec3};
use rayon::prelude::*;

use crate::mesh::Mesh;

/// A flat piece of a garment.
#[derive(Clone)]
pub struct Chart {
    pub triangles: Vec<usize>,
    /// The mesh points it uses, and where each lies, in metres.
    pub points: Vec<u32>,
    pub flat: Vec<Vec2>,
    /// The corners of each triangle, as places in `points`.
    pub corners: Vec<[usize; 3]>,
}

/// How far a triangle's normal may turn from its chart's before the chart is
/// cut in two, as a cosine.
const TURN: f32 = 0.35;

/// How much of the box round a chart its cloth must fill, for a chart of any
/// size: arms sewn to a trunk lie well and pack badly.
const FILL: f32 = 0.50;

/// How much a chart may stretch or squeeze the cloth.
const STRETCH: f32 = 1.55;

/// Where the cloth turns over an edge sharper than this, as a cosine, the
/// chart ends: each side is shaded, and painted, on its own. The engine has
/// the same number.
const EDGE: f32 = 0.17;

/// A piece smaller than this is not cut up, in metres.
pub const SMALL: f32 = 0.032;

/// Whether a chart is a button's or the like.
pub fn is_small(mesh: &Mesh, chart: &Chart) -> bool {
    let (low, high) = chart
        .points
        .iter()
        .map(|&k| mesh.points[k as usize])
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), p| {
            (low.min(p), high.max(p))
        });
    (high - low).max_element() < SMALL
}

/// Cuts a mesh into charts.
pub fn cut(mesh: &Mesh) -> Vec<Chart> {
    let count = mesh.triangles.len();
    let face: Vec<Vec3> = (0..count)
        .map(|t| {
            let [a, b, c] = mesh.corners(t);
            (b - a).cross(c - a)
        })
        .collect();
    let unit: Vec<Vec3> = face.iter().map(|n| n.normalize_or(Vec3::Y)).collect();
    let mut sides: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (t, f) in mesh.triangles.iter().enumerate() {
        for i in 0..3 {
            let (a, b) = (f[i], f[(i + 1) % 3]);
            sides.entry((a.min(b), a.max(b))).or_default().push(t);
        }
    }
    let mut beside: Vec<Vec<(usize, f32)>> = vec![Vec::new(); count];
    let mut ordered: Vec<_> = sides.iter().collect();
    ordered.sort_unstable_by_key(|(edge, _)| **edge);
    for (&(a, b), both) in ordered {
        if let [s, t] = both[..] {
            let long = mesh.points[a as usize].distance(mesh.points[b as usize]);
            if unit[s].dot(unit[t]) > EDGE {
                beside[s].push((t, long));
                beside[t].push((s, long));
            }
        }
    }

    // Grown from seeds, a new one wherever the last ones turn too far.
    let (pieces, amount) = mesh.pieces();
    let mut seeds: Vec<usize> = (0..amount)
        .map(|piece| {
            (0..count)
                .filter(|&t| pieces[t] == piece)
                .max_by(|&a, &b| face[a].length().total_cmp(&face[b].length()))
                .unwrap()
        })
        .collect();
    // A button or an eyelet is one chart, whatever that does to its rim.
    let small: Vec<bool> = (0..amount)
        .map(|piece| {
            let (low, high) = (0..count)
                .filter(|&t| pieces[t] == piece)
                .flat_map(|t| mesh.corners(t))
                .fold((Vec3::MAX, Vec3::MIN), |(low, high), p| {
                    (low.min(p), high.max(p))
                });
            (high - low).max_element() < SMALL
        })
        .collect();
    let mut of = vec![usize::MAX; count];
    loop {
        let mut middle: Vec<Vec3> = seeds.iter().map(|&s| unit[s]).collect();
        for _ in 0..8 {
            of = grow(&seeds, &middle, &unit, &beside);
            for (k, m) in middle.iter_mut().enumerate() {
                *m = (0..count)
                    .filter(|&t| of[t] == k)
                    .map(|t| face[t])
                    .sum::<Vec3>()
                    .normalize_or(*m);
            }
            for (k, seed) in seeds.iter_mut().enumerate() {
                *seed = (0..count)
                    .filter(|&t| of[t] == k)
                    .max_by(|&a, &b| unit[a].dot(middle[k]).total_cmp(&unit[b].dot(middle[k])))
                    .unwrap_or(*seed);
            }
        }
        let worst = (0..count)
            .filter(|&t| {
                unit[t].dot(middle[of[t]]) < TURN && !small[pieces[t]] && !seeds.contains(&t)
            })
            .max_by(|&a, &b| face[a].length().total_cmp(&face[b].length()));
        match worst {
            Some(t) if seeds.len() < 90 => seeds.push(t),
            _ => break,
        }
    }

    let mut charts: Vec<Option<Chart>> = (0..seeds.len())
        .map(|k| {
            let own: Vec<usize> = (0..count).filter(|&t| of[t] == k).collect();
            (!own.is_empty()).then_some(own)
        })
        .collect::<Vec<_>>()
        .into_par_iter()
        .map(|own| own.map(|own| flatten(mesh, own.clone()).unwrap_or_else(|| project(mesh, own))))
        .collect();

    // Neighbours sewn together again while the union still lies flat.
    let mut tried: std::collections::HashSet<(usize, usize)> = Default::default();
    loop {
        let mut border: HashMap<(usize, usize), f32> = HashMap::new();
        let mut round = vec![0.0f32; charts.len()];
        for t in 0..count {
            for &(n, long) in &beside[t] {
                if of[n] != of[t] {
                    round[of[t]] += long;
                    if of[t] < of[n] {
                        *border.entry((of[t], of[n])).or_default() += long;
                    }
                }
            }
        }
        let mut pairs: Vec<((usize, usize), f32)> = border
            .into_iter()
            .filter(|(pair, _)| !tried.contains(pair))
            .map(|((a, b), long)| ((a, b), long / round[a].min(round[b]).max(1e-6) + long))
            .collect();
        pairs.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        pairs.truncate(6);
        if pairs.is_empty() {
            break;
        }
        let sewn: Vec<((usize, usize), Option<Chart>)> = pairs
            .par_iter()
            .map(|&(pair, _)| {
                let mut own = charts[pair.0].as_ref().unwrap().triangles.clone();
                own.extend(&charts[pair.1].as_ref().unwrap().triangles);
                (
                    pair,
                    flatten(mesh, own).filter(|chart| lies_well(mesh, chart)),
                )
            })
            .collect();
        let mut done = false;
        for ((a, b), chart) in sewn {
            match chart {
                Some(chart) if !done => {
                    done = true;
                    for &t in &chart.triangles {
                        of[t] = a;
                    }
                    charts[a] = Some(chart);
                    charts[b] = None;
                    tried.retain(|&(x, y)| x != a && y != a && x != b && y != b);
                }
                Some(_) => {}
                None => {
                    tried.insert((a, b));
                }
            }
        }
    }
    let mut charts: Vec<Chart> = charts.into_iter().flatten().collect();
    charts
        .iter_mut()
        .for_each(|chart| part_folds(chart, mesh, &face));
    charts
}

/// Names each triangle's corners, and gives a point two where the chart folds
/// over there: round a hem, by one small step after another, its front and
/// its inside would else share one normal that is wrong for both.
fn part_folds(chart: &mut Chart, mesh: &Mesh, face: &[Vec3]) {
    let mut sums: Vec<Vec3> = vec![Vec3::ZERO; chart.points.len()];
    // The corners each point has, and the largest triangles first, whose way
    // the small ones between them then take.
    let mut of: HashMap<u32, Vec<usize>> = chart
        .points
        .iter()
        .enumerate()
        .map(|(i, &k)| (k, vec![i]))
        .collect();
    let mut order: Vec<usize> = (0..chart.triangles.len()).collect();
    order.sort_by(|&a, &b| {
        let size = |i: usize| face[chart.triangles[i]].length();
        size(b).total_cmp(&size(a))
    });
    chart.corners = vec![[0; 3]; order.len()];
    for i in order {
        let t = chart.triangles[i];
        let unit = face[t].normalize_or_zero();
        chart.corners[i] = mesh.triangles[t].map(|k| {
            let here = of.get_mut(&k).expect("a chart has its triangles' points");
            let along = |&corner: &usize| {
                if sums[corner] == Vec3::ZERO {
                    1.0
                } else {
                    sums[corner].normalize_or_zero().dot(unit)
                }
            };
            let near = here
                .iter()
                .copied()
                .max_by(|a, b| along(a).total_cmp(&along(b)))
                .expect("at least one");
            let corner = if along(&near) > EDGE {
                near
            } else {
                chart.points.push(k);
                chart.flat.push(chart.flat[near]);
                sums.push(Vec3::ZERO);
                here.push(sums.len() - 1);
                sums.len() - 1
            };
            sums[corner] += face[t];
            corner
        });
    }
}

/// How each corner of each chart faces: with every chart that meets it there
/// without an edge between them.
pub fn faces(mesh: &Mesh, charts: &[Chart]) -> Vec<Vec<Vec3>> {
    let mut own: Vec<Vec<Vec3>> = Vec::new();
    let mut at: Vec<Vec<Vec3>> = vec![Vec::new(); mesh.points.len()];
    for chart in charts {
        let mut sums = vec![Vec3::ZERO; chart.points.len()];
        for (&t, own) in chart.triangles.iter().zip(&chart.corners) {
            let [a, b, c] = mesh.corners(t);
            own.iter().for_each(|&k| sums[k] += (b - a).cross(c - a));
        }
        chart
            .points
            .iter()
            .zip(&sums)
            .for_each(|(&k, &sum)| at[k as usize].push(sum));
        own.push(sums);
    }
    charts
        .iter()
        .zip(own)
        .map(|(chart, sums)| {
            chart
                .points
                .iter()
                .zip(sums)
                .map(|(&k, sum)| {
                    let way = sum.normalize_or_zero();
                    let mut all: Vec3 = at[k as usize]
                        .iter()
                        .filter(|n| n.normalize_or_zero().dot(way) > EDGE)
                        .sum();
                    if mesh.points[k as usize].x == 0.0 {
                        all.x = 0.0;
                    }
                    all.normalize_or(mesh.normals[k as usize])
                })
                .collect()
        })
        .collect()
}

fn grow(
    seeds: &[usize],
    middle: &[Vec3],
    unit: &[Vec3],
    beside: &[Vec<(usize, f32)>],
) -> Vec<usize> {
    #[derive(PartialEq)]
    struct Next(f32, usize, usize);
    impl Eq for Next {}
    impl PartialOrd for Next {
        fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for Next {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
        }
    }
    let mut of = vec![usize::MAX; unit.len()];
    let mut heap: BinaryHeap<Next> = seeds
        .iter()
        .enumerate()
        .map(|(k, &s)| Next(0.0, s, k))
        .collect();
    while let Some(Next(cost, t, k)) = heap.pop() {
        if of[t] != usize::MAX {
            continue;
        }
        of[t] = k;
        for &(n, _) in &beside[t] {
            if of[n] == usize::MAX {
                let crease = (1.0 - unit[n].dot(unit[t])).max(0.0) * 0.5;
                heap.push(Next(
                    cost * 0.2 + 1.0 - unit[n].dot(middle[k]) + crease,
                    n,
                    k,
                ));
            }
        }
    }
    for k in &mut of {
        if *k == usize::MAX {
            *k = 0;
        }
    }
    of
}

/// A chart seen straight on: what is left when nothing better works.
fn project(mesh: &Mesh, own: Vec<usize>) -> Chart {
    let n = own
        .iter()
        .map(|&t| {
            let [a, b, c] = mesh.corners(t);
            (b - a).cross(c - a)
        })
        .sum::<Vec3>()
        .normalize_or(Vec3::Y);
    let (a, b) = n.any_orthonormal_pair();
    let (points, _) = local(mesh, &own);
    let flat = points
        .iter()
        .map(|&k| {
            let p = mesh.points[k as usize];
            Vec2::new(p.dot(a), p.dot(b))
        })
        .collect();
    Chart {
        triangles: own,
        points,
        flat,
        corners: Vec::new(),
    }
}

fn local(mesh: &Mesh, own: &[usize]) -> (Vec<u32>, Vec<[usize; 3]>) {
    let mut to: HashMap<u32, usize> = HashMap::new();
    let mut points = Vec::new();
    let faces = own
        .iter()
        .map(|&t| {
            mesh.triangles[t].map(|k| {
                *to.entry(k).or_insert_with(|| {
                    points.push(k);
                    points.len() - 1
                })
            })
        })
        .collect();
    (points, faces)
}

/// Lays a disc of triangles flat, each as nearly as it was as the others
/// allow (Liu and others' local and global steps, from an even net).
fn flatten(mesh: &Mesh, own: Vec<usize>) -> Option<Chart> {
    let (points, faces) = local(mesh, &own);
    let n = points.len();
    // One rim, and nothing but a disc inside it.
    let mut next: HashMap<usize, usize> = HashMap::new();
    let mut half: HashMap<(usize, usize), ()> = HashMap::new();
    for f in &faces {
        for i in 0..3 {
            if half.insert((f[i], f[(i + 1) % 3]), ()).is_some() {
                return None;
            }
        }
    }
    let mut keys: Vec<_> = half.keys().copied().collect();
    keys.sort_unstable();
    let mut edges = 0;
    for (a, b) in keys {
        if half.contains_key(&(b, a)) {
            edges += usize::from(a < b);
        } else {
            edges += 1;
            if next.insert(a, b).is_some() {
                return None;
            }
        }
    }
    if n + faces.len() != edges + 1 {
        return None;
    }
    let start = *next.keys().min()?;
    let mut rim = vec![start];
    while let Some(&to) = next.get(rim.last()?) {
        if to == start || rim.len() > n {
            break;
        }
        rim.push(to);
    }
    if rim.len() != next.len() {
        return None;
    }
    let at = |k: usize| mesh.points[points[k] as usize];

    // The even net: the rim on a circle, every other point amid its fellows.
    let around: f32 = (0..rim.len())
        .map(|i| at(rim[i]).distance(at(rim[(i + 1) % rim.len()])))
        .sum();
    let radius = f64::from(around) / std::f64::consts::TAU;
    let mut fixed = vec![None; n];
    let mut gone = 0.0f32;
    for i in 0..rim.len() {
        let angle = f64::from(gone / around) * std::f64::consts::TAU;
        fixed[rim[i]] = Some([radius * angle.cos(), radius * angle.sin()]);
        gone += at(rim[i]).distance(at(rim[(i + 1) % rim.len()]));
    }
    let mut net = Dense::new(n);
    let mut right = vec![[0.0f64; 2]; n];
    let mut join = |a: usize, b: usize| {
        if fixed[a].is_none() {
            net.add(a, a, 1.0);
            match fixed[b] {
                Some(at) => {
                    let at: [f64; 2] = at;
                    right[a][0] += at[0];
                    right[a][1] += at[1];
                }
                None => net.add(a, b, -1.0),
            }
        }
    };
    let mut keys: Vec<_> = half.keys().copied().collect();
    keys.sort_unstable();
    for (a, b) in keys {
        join(a, b);
        if !half.contains_key(&(b, a)) {
            join(b, a);
        }
    }
    for (a, at) in fixed.iter().enumerate() {
        if let Some(at) = at {
            net.add(a, a, 1.0);
            right[a] = *at;
        }
    }
    net.factor()?;
    let mut flat = net.solve(&right);

    // Each triangle laid flat by itself, and the weights of its sides.
    let shapes: Vec<([[f64; 2]; 3], [f64; 3])> = faces
        .iter()
        .map(|f| {
            let [a, b, c] = f.map(at);
            let (ab, ac) = (b - a, c - a);
            let long = ab.length().max(1e-9);
            let x = ac.dot(ab) / long;
            let y = (ac.length_squared() - x * x).max(1e-12).sqrt();
            let own = [
                [0.0, 0.0],
                [f64::from(long), 0.0],
                [f64::from(x), f64::from(y)],
            ];
            let cot = |i: usize| {
                let (p, q, r) = (own[i], own[(i + 1) % 3], own[(i + 2) % 3]);
                let (u, v) = ([q[0] - p[0], q[1] - p[1]], [r[0] - p[0], r[1] - p[1]]);
                ((u[0] * v[0] + u[1] * v[1]) / (u[0] * v[1] - u[1] * v[0]).abs().max(1e-12))
                    .clamp(0.05, 8.0)
            };
            (own, [cot(2), cot(0), cot(1)])
        })
        .collect();
    let mut system = Dense::new(n);
    for (f, (_, w)) in faces.iter().zip(&shapes) {
        for i in 0..3 {
            let (a, b) = (f[i], f[(i + 1) % 3]);
            system.add(a, a, w[i]);
            system.add(b, b, w[i]);
            system.add(a, b, -w[i]);
            system.add(b, a, -w[i]);
        }
    }
    for i in 0..n {
        system.add(i, i, 1e-9);
    }
    system.factor()?;
    for _ in 0..60 {
        let mut right = vec![[0.0f64; 2]; n];
        for (i, at) in flat.iter().enumerate() {
            right[i] = [at[0] * 1e-9, at[1] * 1e-9];
        }
        for (f, (own, w)) in faces.iter().zip(&shapes) {
            // The turn that best carries the triangle onto where it lies now.
            let (mut c, mut s) = (0.0, 0.0);
            for i in 0..3 {
                let (a, b) = (f[i], f[(i + 1) % 3]);
                let u = [flat[a][0] - flat[b][0], flat[a][1] - flat[b][1]];
                let x = [
                    own[i][0] - own[(i + 1) % 3][0],
                    own[i][1] - own[(i + 1) % 3][1],
                ];
                c += w[i] * (u[0] * x[0] + u[1] * x[1]);
                s += w[i] * (u[1] * x[0] - u[0] * x[1]);
            }
            let r = c.hypot(s).max(1e-18);
            let (c, s) = (c / r, s / r);
            for i in 0..3 {
                let (a, b) = (f[i], f[(i + 1) % 3]);
                let x = [
                    own[i][0] - own[(i + 1) % 3][0],
                    own[i][1] - own[(i + 1) % 3][1],
                ];
                let turned = [c * x[0] - s * x[1], s * x[0] + c * x[1]];
                for k in 0..2 {
                    right[a][k] += w[i] * turned[k];
                    right[b][k] -= w[i] * turned[k];
                }
            }
        }
        flat = system.solve(&right);
    }
    Some(Chart {
        triangles: own,
        points,
        flat: flat
            .iter()
            .map(|p| Vec2::new(p[0] as f32, p[1] as f32))
            .collect(),
        corners: Vec::new(),
    })
}

/// Whether a chart lies flat without folds, much stretch, or crossing itself.
fn lies_well(mesh: &Mesh, chart: &Chart) -> bool {
    let to: HashMap<u32, usize> = chart
        .points
        .iter()
        .enumerate()
        .map(|(i, &k)| (k, i))
        .collect();
    let mut rim: HashMap<(usize, usize), bool> = HashMap::new();
    let mut whole = 0.0;
    let mut bad = 0.0;
    for &t in &chart.triangles {
        let f = mesh.triangles[t].map(|k| to[&k]);
        let [a, b, c] = mesh.corners(t);
        let q = f.map(|k| chart.flat[k]);
        let (ab, ac) = (b - a, c - a);
        let long = ab.length().max(1e-9);
        let (x, y) = (ac.dot(ab) / long, (ab.cross(ac)).length() / long);
        // The map's two stretches, from its matrix on the triangle's own axes.
        let u = (q[1] - q[0]) / long;
        let v = ((q[2] - q[0]) - u * x) / y.max(1e-9);
        let area = long * y * 0.5;
        let (e, d) = (u.length_squared() + v.length_squared(), u.perp_dot(v));
        let root = (e * e * 0.25 - d * d).max(0.0).sqrt();
        let (most, least) = ((e * 0.5 + root).sqrt(), (e * 0.5 - root).max(0.0).sqrt());
        whole += area;
        if d <= 0.0 {
            return false;
        }
        if most > STRETCH || least < 1.0 / STRETCH {
            bad += area;
        }
        for i in 0..3 {
            let (a, b) = (f[i], f[(i + 1) % 3]);
            rim.entry((a.min(b), a.max(b)))
                .and_modify(|once| *once = false)
                .or_insert(true);
        }
    }
    if bad > 0.03 * whole {
        return false;
    }
    if whole > 0.02 {
        let least = (0..12)
            .map(|k| {
                let turn = Vec2::from_angle(k as f32 * std::f32::consts::PI / 24.0);
                let (low, high) =
                    chart
                        .flat
                        .iter()
                        .fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
                            let p = turn.rotate(*p);
                            (low.min(p), high.max(p))
                        });
                (high - low).element_product()
            })
            .fold(f32::MAX, f32::min);
        if whole < FILL * least {
            return false;
        }
    }
    let rim: Vec<(usize, usize)> = rim
        .into_iter()
        .filter(|(_, once)| *once)
        .map(|(e, _)| e)
        .collect();
    let q = |k: usize| chart.flat[k];
    let side = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    for (i, &(a, b)) in rim.iter().enumerate() {
        for &(c, d) in &rim[i + 1..] {
            if a == c || a == d || b == c || b == d {
                continue;
            }
            if side(q(a), q(b), q(c)) * side(q(a), q(b), q(d)) < 0.0
                && side(q(c), q(d), q(a)) * side(q(c), q(d), q(b)) < 0.0
            {
                return false;
            }
        }
    }
    true
}

/// A small symmetric system, solved by Cholesky's factors.
struct Dense {
    n: usize,
    a: Vec<f64>,
}

impl Dense {
    fn new(n: usize) -> Self {
        Self {
            n,
            a: vec![0.0; n * n],
        }
    }
    fn add(&mut self, r: usize, c: usize, x: f64) {
        self.a[r * self.n + c] += x;
    }
    fn factor(&mut self) -> Option<()> {
        let n = self.n;
        for j in 0..n {
            for i in j..n {
                let mut s = self.a[i * n + j];
                let (above, below) = (&self.a[j * n..j * n + j], &self.a[i * n..i * n + j]);
                s -= above.iter().zip(below).map(|(x, y)| x * y).sum::<f64>();
                if i == j {
                    if s <= 1e-14 {
                        return None;
                    }
                    self.a[j * n + j] = s.sqrt();
                } else {
                    self.a[i * n + j] = s / self.a[j * n + j];
                }
            }
        }
        Some(())
    }
    fn solve(&self, right: &[[f64; 2]]) -> Vec<[f64; 2]> {
        let n = self.n;
        let mut x = right.to_vec();
        for i in 0..n {
            for k in 0..2 {
                let s: f64 = (0..i).map(|j| self.a[i * n + j] * x[j][k]).sum();
                x[i][k] = (x[i][k] - s) / self.a[i * n + i];
            }
        }
        for i in (0..n).rev() {
            for k in 0..2 {
                let s: f64 = (i + 1..n).map(|j| self.a[j * n + i] * x[j][k]).sum();
                x[i][k] = (x[i][k] - s) / self.a[i * n + i];
            }
        }
        x
    }
}

/// Texels kept free round every chart.
const GUTTER: i32 = 3;

/// Charts laid out on a sheet of `size` texels: each one's points there.
/// `share` is how many texels a metre of each chart gets against the others.
/// `grain` is the way on each chart that is to run down the sheet, if any.
/// Answers the places and the texels a metre has.
pub fn lay_out(
    mesh: &Mesh,
    charts: &[Chart],
    share: &[f32],
    grain: &[Option<Vec2>],
    size: [usize; 2],
) -> (Vec<Vec<Vec2>>, f32) {
    let sum: f32 = charts
        .iter()
        .zip(share)
        .map(|(chart, share)| {
            chart
                .triangles
                .iter()
                .map(|&t| {
                    let [a, b, c] = mesh.corners(t);
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum::<f32>()
                * share
                * share
        })
        .sum();
    let best = ((size[0] * size[1]) as f32 / sum).sqrt();
    let (mut low, mut high) = (0.0, best * 0.98);
    let mut found = None;
    for _ in 0..9 {
        let middle = if low == 0.0 && found.is_none() {
            high * 0.8
        } else {
            (low + high) * 0.5
        };
        match place(mesh, charts, share, grain, size, middle) {
            Some(at) => {
                found = Some((at, middle));
                low = middle;
            }
            None => high = middle,
        }
    }
    found.expect("the charts fit at some size")
}

fn place(
    mesh: &Mesh,
    charts: &[Chart],
    share: &[f32],
    grain: &[Option<Vec2>],
    [w, h]: [usize; 2],
    scale: f32,
) -> Option<Vec<Vec<Vec2>>> {
    // Every chart in eight turns, as rows of texels it covers with its gutter.
    let shapes: Vec<Vec<(Vec<Vec2>, Vec<Vec<(i32, i32)>>, [i32; 2])>> = charts
        .par_iter()
        .zip(share)
        .zip(grain)
        .map(|((chart, share), grain)| {
            let to: HashMap<u32, usize> = chart
                .points
                .iter()
                .enumerate()
                .map(|(i, &k)| (k, i))
                .collect();
            // Straight along its longest way first.
            let middle = chart.flat.iter().sum::<Vec2>() / chart.flat.len() as f32;
            let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
            for p in &chart.flat {
                let d = *p - middle;
                xx += d.x * d.x;
                xy += d.x * d.y;
                yy += d.y * d.y;
            }
            // Cloth lies along its threads, up or down; leather any way it fits.
            let (first, turns, step) = match grain {
                Some(way) => (
                    std::f32::consts::FRAC_PI_2 - way.to_angle(),
                    2,
                    std::f32::consts::PI,
                ),
                None => (
                    -0.5 * f32::atan2(2.0 * xy, xx - yy),
                    8,
                    std::f32::consts::FRAC_PI_4,
                ),
            };
            (0..turns)
                .map(|k| {
                    let turn = Vec2::from_angle(first + k as f32 * step);
                    let mut at: Vec<Vec2> = chart
                        .flat
                        .iter()
                        .map(|p| turn.rotate(*p - middle) * scale * share)
                        .collect();
                    let low = at.iter().fold(Vec2::MAX, |a, b| a.min(*b));
                    let shift = Vec2::splat(GUTTER as f32) - low;
                    at.iter_mut().for_each(|p| *p += shift);
                    let high = at.iter().fold(Vec2::MIN, |a, b| a.max(*b));
                    let size = [high.x.ceil() as i32 + GUTTER, high.y.ceil() as i32 + GUTTER];
                    let mut mask = vec![false; (size[0] * size[1]) as usize];
                    for &t in &chart.triangles {
                        let q = mesh.triangles[t].map(|k| at[to[&k]]);
                        let g = GUTTER as f32;
                        let (a, b) = (q[0].min(q[1]).min(q[2]) - g, q[0].max(q[1]).max(q[2]) + g);
                        for y in (a.y as i32).max(0)..=(b.y as i32).min(size[1] - 1) {
                            for x in (a.x as i32).max(0)..=(b.x as i32).min(size[0] - 1) {
                                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                                if !mask[(y * size[0] + x) as usize] && apart(p, q) < g {
                                    mask[(y * size[0] + x) as usize] = true;
                                }
                            }
                        }
                    }
                    let rows = (0..size[1])
                        .map(|y| {
                            let row = &mask[(y * size[0]) as usize..((y + 1) * size[0]) as usize];
                            let mut runs = Vec::new();
                            let mut from = None;
                            for (x, on) in row.iter().chain([&false]).enumerate() {
                                match (on, from) {
                                    (true, None) => from = Some(x as i32),
                                    (false, Some(a)) => {
                                        runs.push((a, x as i32));
                                        from = None;
                                    }
                                    _ => {}
                                }
                            }
                            runs
                        })
                        .collect();
                    (at, rows, size)
                })
                .collect()
        })
        .collect();
    let mut order: Vec<usize> = (0..charts.len()).collect();
    let big = |k: usize| shapes[k][0].2[0].max(shapes[k][0].2[1]);
    order.sort_by_key(|&k| std::cmp::Reverse(big(k)));
    let (w, h) = (w as i32, h as i32);
    // For every texel taken: where the run of taken texels it is in ends.
    let mut taken = vec![0i32; (w * h) as usize];
    let mut out = vec![Vec::new(); charts.len()];
    for k in order {
        let mut best: Option<(i32, i32, i32, usize)> = None;
        for (turn, (_, rows, size)) in shapes[k].iter().enumerate() {
            if size[0] > w || size[1] > h {
                continue;
            }
            'find: for y in 0..=h - size[1] {
                if best.is_some_and(|b| y + size[1] >= b.0) {
                    break;
                }
                let mut x = 0;
                while x <= w - size[0] {
                    let mut skip = 0;
                    'rows: for (dy, runs) in rows.iter().enumerate() {
                        let line = ((y + dy as i32) * w) as usize;
                        for &(a, b) in runs {
                            let mut at = x + a;
                            while at < x + b {
                                let end = taken[line + at as usize];
                                if end > 0 {
                                    skip = end - (x + a);
                                    break 'rows;
                                }
                                at += 1;
                            }
                        }
                    }
                    if skip == 0 {
                        best = Some((y + size[1], y, x, turn));
                        break 'find;
                    }
                    x += skip.max(1);
                }
            }
        }
        let (_, y, x, turn) = best?;
        let (at, rows, _) = &shapes[k][turn];
        for (dy, runs) in rows.iter().enumerate() {
            let line = ((y + dy as i32) * w) as usize;
            for &(a, b) in runs {
                for at in x + a..x + b {
                    taken[line + at as usize] = 1;
                }
            }
            let mut end = 0;
            for at in (0..w as usize).rev() {
                if taken[line + at] > 0 {
                    end = if end == 0 { at as i32 + 1 } else { end };
                    taken[line + at] = end;
                } else {
                    end = 0;
                }
            }
        }
        out[k] = at
            .iter()
            .map(|p| *p + Vec2::new(x as f32, y as f32))
            .collect();
    }
    Some(out)
}

/// How far a point lies from a triangle, 0 inside.
pub fn apart(p: Vec2, q: [Vec2; 3]) -> f32 {
    let turn = (q[1] - q[0]).perp_dot(q[2] - q[0]).signum();
    let mut inside = true;
    let mut far = f32::MAX;
    for i in 0..3 {
        let (a, b) = (q[i], q[(i + 1) % 3]);
        let e = b - a;
        inside &= e.perp_dot(p - a) * turn >= 0.0;
        let t = ((p - a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0);
        far = far.min((a + e * t).distance(p));
    }
    if inside { 0.0 } else { far }
}
