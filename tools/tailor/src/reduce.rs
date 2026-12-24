//! From half a million triangles to a thousand: edges are drawn together one
//! after the other, the one that changes the shape least first (Garland and
//! Heckbert's quadrics), with a little weight on even triangles, because a
//! garment has to bend and to fit other bodies.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use glam::{DMat3, DVec3, Vec3};

use crate::mesh::{Mesh, wide};

/// The summed squared distance to a set of planes.
#[derive(Clone, Copy, Default)]
struct Quadric {
    a: [f64; 6],
    b: DVec3,
    c: f64,
}

impl Quadric {
    fn plane(n: DVec3, through: DVec3, weight: f64) -> Self {
        let d = -n.dot(through);
        Self {
            a: [
                n.x * n.x,
                n.x * n.y,
                n.x * n.z,
                n.y * n.y,
                n.y * n.z,
                n.z * n.z,
            ]
            .map(|x| x * weight),
            b: n * d * weight,
            c: d * d * weight,
        }
    }
    fn add(&mut self, o: &Self) {
        for (x, y) in self.a.iter_mut().zip(&o.a) {
            *x += y;
        }
        self.b += o.b;
        self.c += o.c;
    }
    fn matrix(&self) -> DMat3 {
        let [xx, xy, xz, yy, yz, zz] = self.a;
        DMat3::from_cols(
            DVec3::new(xx, xy, xz),
            DVec3::new(xy, yy, yz),
            DVec3::new(xz, yz, zz),
        )
    }
    fn at(&self, p: DVec3) -> f64 {
        (p.dot(self.matrix() * p) + 2.0 * self.b.dot(p) + self.c).max(0.0)
    }
}

struct Pull {
    cost: f64,
    ends: [u32; 2],
    to: DVec3,
    age: [u32; 2],
}
impl PartialEq for Pull {
    fn eq(&self, o: &Self) -> bool {
        self.cost == o.cost
    }
}
impl Eq for Pull {}
impl PartialOrd for Pull {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Pull {
    fn cmp(&self, o: &Self) -> Ordering {
        o.cost.total_cmp(&self.cost)
    }
}

/// What the reduction minds besides the shape.
pub struct Care<'a> {
    /// How much each point's shape matters.
    pub weight: &'a [f32],
    /// How many millimetres of error a decimetre of edge is worth.
    pub even: f64,
    /// Points at `x = 0` stay there: the half is mirrored later.
    pub half: bool,
}

/// Reduces a mesh to about `target` triangles.
pub fn reduce(mesh: &Mesh, care: &Care, target: usize) -> Mesh {
    let mut p: Vec<DVec3> = mesh.points.iter().map(|&p| wide(p)).collect();
    let mut faces: Vec<[u32; 3]> = mesh.triangles.clone();
    let mut alive = vec![true; faces.len()];
    let mut of: Vec<Vec<u32>> = vec![Vec::new(); p.len()];
    let mut quadrics = vec![Quadric::default(); p.len()];
    let mut area = vec![0.0f64; p.len()];
    let mut edges: HashMap<(u32, u32), [i64; 2]> = HashMap::new();
    let normal = |p: &[DVec3], f: [u32; 3]| {
        let [a, b, c] = f.map(|k| p[k as usize]);
        (b - a).cross(c - a)
    };
    for (t, &f) in faces.iter().enumerate() {
        let n = normal(&p, f);
        let size = n.length() * 0.5;
        for k in f {
            of[k as usize].push(t as u32);
            let w = f64::from(care.weight[k as usize]);
            area[k as usize] += size * w / 3.0;
            if size > 0.0 {
                quadrics[k as usize].add(&Quadric::plane(
                    n / (2.0 * size),
                    p[f[0] as usize],
                    size * w / 3.0,
                ));
            }
        }
        for i in 0..3 {
            let (a, b) = (f[i], f[(i + 1) % 3]);
            let slot = edges.entry((a.min(b), a.max(b))).or_insert([-1, -1]);
            slot[usize::from(slot[0] >= 0)] = t as i64;
        }
    }
    // Borders are held by planes through them. Where two colours meet is the
    // sheet's to show.
    for (&(a, b), &[one, two]) in &edges {
        let border = two < 0;
        if !border {
            continue;
        }
        let (pa, pb) = (p[a as usize], p[b as usize]);
        if care.half && pa.x == 0.0 && pb.x == 0.0 {
            // The midline's outline is the garment's: the other half is not
            // here to hold it.
            let side = (pb - pa).cross(DVec3::X).normalize_or_zero();
            let hold = Quadric::plane(side, pa, (pb - pa).length_squared() * 4.0);
            quadrics[a as usize].add(&hold);
            quadrics[b as usize].add(&hold);
            continue;
        }
        let n = normal(&p, faces[one as usize]).normalize_or_zero();
        let side = (pb - pa).cross(n).normalize_or_zero();
        let w = f64::from(care.weight[a as usize].min(care.weight[b as usize]));
        let hold = Quadric::plane(side, pa, (pb - pa).length_squared() * w * 2.0);
        quadrics[a as usize].add(&hold);
        quadrics[b as usize].add(&hold);
    }
    let mut age = vec![0u32; p.len()];
    let mut colours = mesh.colours.clone();
    let cost =
        |p: &[DVec3], quadrics: &[Quadric], area: &[f64], age: &[u32], a: u32, b: u32| -> Pull {
            let (pa, pb) = (p[a as usize], p[b as usize]);
            let mut q = quadrics[a as usize];
            q.add(&quadrics[b as usize]);
            let middle = (pa + pb) * 0.5;
            // Toward the middle where the planes leave a choice.
            let size = area[a as usize] + area[b as usize];
            let mut m = q.matrix();
            let mut v = -q.b;
            let soft = size * 1e-3;
            m += DMat3::from_diagonal(DVec3::splat(soft));
            v += middle * soft;
            let held = care.half && (pa.x == 0.0 || pb.x == 0.0);
            if held {
                m += DMat3::from_diagonal(DVec3::X * size * 1e6);
            }
            let mut to = if m.determinant().abs() > 1e-30 {
                m.inverse() * v
            } else {
                middle
            };
            if !to.is_finite() || to.distance(middle) > 2.0 * pa.distance(pb) {
                to = [pa, pb, middle]
                    .into_iter()
                    .min_by(|x, y| q.at(*x).total_cmp(&q.at(*y)))
                    .unwrap();
            }
            if held {
                to.x = 0.0;
            } else if care.half {
                to.x = to.x.max(0.0);
            }
            let even = (care.even * 0.01).powi(2) * pa.distance_squared(pb) * size;
            Pull {
                cost: q.at(to) + even,
                ends: [a, b],
                to,
                age: [age[a as usize], age[b as usize]],
            }
        };
    let mut heap: BinaryHeap<Pull> = edges
        .keys()
        .map(|&(a, b)| cost(&p, &quadrics, &area, &age, a, b))
        .collect();
    let mut left = faces.len();
    while left > target {
        let Some(pull) = heap.pop() else { break };
        let [a, b] = pull.ends;
        if pull.age != [age[a as usize], age[b as usize]] {
            continue;
        }
        let ring = |k: u32, faces: &[[u32; 3]], alive: &[bool]| {
            let mut out: Vec<u32> = of[k as usize]
                .iter()
                .filter(|&&t| alive[t as usize])
                .flat_map(|&t| faces[t as usize])
                .filter(|&n| n != k)
                .collect();
            out.sort_unstable();
            out.dedup();
            out
        };
        let (ra, rb) = (ring(a, &faces, &alive), ring(b, &faces, &alive));
        let shared: Vec<u32> = ra
            .iter()
            .copied()
            .filter(|n| rb.binary_search(n).is_ok())
            .collect();
        let between: Vec<u32> = of[a as usize]
            .iter()
            .copied()
            .filter(|&t| alive[t as usize] && faces[t as usize].contains(&b))
            .collect();
        // Two sheets must not be pinched together, nor the midline folded in.
        if between.is_empty() {
            continue;
        }
        if shared.len() != between.len() {
            // A hair's breadth of a tunnel or a neck, which would hold its
            // triangles for ever: cut it through and close both ends.
            let third = shared.iter().copied().find(|&n| {
                !between.iter().any(|&t| faces[t as usize].contains(&n))
                    && p[a as usize].distance(p[b as usize])
                        + p[b as usize].distance(p[n as usize])
                        + p[n as usize].distance(p[a as usize])
                        < TUNNEL
            });
            let Some(c) = third else { continue };
            let Some(sides) = halves(&faces, &alive, &of, [a, b, c]) else {
                continue;
            };
            let mut twin = [0u32; 3];
            for (i, k) in [a, b, c].into_iter().enumerate() {
                twin[i] = p.len() as u32;
                p.push(p[k as usize]);
                quadrics.push(quadrics[k as usize]);
                area.push(area[k as usize]);
                colours.push(colours[k as usize]);
                age.push(0);
                for &t in &sides[i] {
                    for n in &mut faces[t as usize] {
                        if *n == k {
                            *n = twin[i];
                        }
                    }
                }
                of[k as usize].retain(|t| !sides[i].contains(t));
                of.push(sides[i].clone());
            }
            for cap in [[a, b, c], [twin[0], twin[2], twin[1]]] {
                for k in cap {
                    of[k as usize].push(faces.len() as u32);
                }
                faces.push(cap);
                alive.push(true);
                left += 1;
            }
            for k in [a, b, c].into_iter().chain(twin) {
                age[k as usize] += 1;
            }
            for k in [a, b, c].into_iter().chain(twin) {
                of[k as usize].retain(|&t| alive[t as usize]);
                let mut near = ring_of(k, &of, &faces);
                near.sort_unstable();
                near.dedup();
                for n in near {
                    heap.push(cost(&p, &quadrics, &area, &age, k, n));
                }
            }
            continue;
        }
        let open = |k: u32, ring: &[u32]| {
            ring.len()
                != of[k as usize]
                    .iter()
                    .filter(|&&t| alive[t as usize])
                    .count()
        };
        if between.len() == 2 && open(a, &ra) && open(b, &rb) {
            continue;
        }
        let turned = [a, b].iter().any(|&k| {
            of[k as usize]
                .iter()
                .filter(|&&t| alive[t as usize] && !between.contains(&t))
                .any(|&t| {
                    let f = faces[t as usize];
                    let old = normal(&p, f);
                    let q = f.map(|n| {
                        if n == a || n == b {
                            pull.to
                        } else {
                            p[n as usize]
                        }
                    });
                    let new = (q[1] - q[0]).cross(q[2] - q[0]);
                    let long = (0..3)
                        .map(|i| q[i].distance_squared(q[(i + 1) % 3]))
                        .fold(0.0, f64::max);
                    let was = (0..3)
                        .map(|i| p[f[i] as usize].distance_squared(p[f[(i + 1) % 3] as usize]))
                        .fold(0.0, f64::max);
                    let thin = new.length() / long.max(1e-18);
                    new.dot(old) < 0.2 * new.length() * old.length()
                        || (thin < 0.12 && thin < old.length() / was.max(1e-18))
                })
        });
        if turned {
            continue;
        }
        p[a as usize] = pull.to;
        let (q, s) = (quadrics[b as usize], area[b as usize]);
        quadrics[a as usize].add(&q);
        area[a as usize] += s;
        for t in between {
            alive[t as usize] = false;
            left -= 1;
        }
        let moved = std::mem::take(&mut of[b as usize]);
        for t in moved {
            if alive[t as usize] {
                for k in &mut faces[t as usize] {
                    if *k == b {
                        *k = a;
                    }
                }
                of[a as usize].push(t);
            }
        }
        of[a as usize].retain(|&t| alive[t as usize]);
        age[b as usize] = u32::MAX;
        age[a as usize] += 1;
        let mut near = ring_of(a, &of, &faces);
        near.sort_unstable();
        near.dedup();
        for n in near {
            heap.push(cost(&p, &quadrics, &area, &age, a, n));
        }
    }
    let mut out = Mesh {
        points: p.iter().map(|p| p.as_vec3()).collect(),
        normals: vec![Vec3::Y; p.len()],
        colours,
        triangles: faces
            .iter()
            .zip(&alive)
            .filter(|(_, a)| **a)
            .map(|(f, _)| *f)
            .collect(),
    };
    out = out.only(|_| true);
    out.shade();
    out
}

fn ring_of(k: u32, of: &[Vec<u32>], faces: &[[u32; 3]]) -> Vec<u32> {
    of[k as usize]
        .iter()
        .flat_map(|&t| faces[t as usize])
        .filter(|&n| n != k)
        .collect()
}

/// How long the way round a tunnel or a neck may be that is cut through.
const TUNNEL: f64 = 0.012;

/// Which triangles at each of three points lie on the left of the ring they
/// make on the surface; none if it is not a ring with two sides.
fn halves(
    faces: &[[u32; 3]],
    alive: &[bool],
    of: &[Vec<u32>],
    ring: [u32; 3],
) -> Option<[Vec<u32>; 3]> {
    let with = |a: u32, b: u32| -> Option<u32> {
        // The triangle that runs from a to b.
        let mut on = of[a as usize].iter().copied().filter(|&t| {
            let f = faces[t as usize];
            alive[t as usize] && (0..3).any(|i| f[i] == a && f[(i + 1) % 3] == b)
        });
        let one = on.next()?;
        on.next().is_none().then_some(one)
    };
    let mut out: [Vec<u32>; 3] = Default::default();
    for i in 0..3 {
        let (k, next, last) = (ring[i], ring[(i + 1) % 3], ring[(i + 2) % 3]);
        with(next, k)?;
        with(k, last)?;
        // From the left of the way out, round to the left of the way in.
        let mut at = with(k, next)?;
        let end = with(last, k)?;
        loop {
            out[i].push(at);
            if at == end {
                break;
            }
            let f = faces[at as usize];
            let j = f.iter().position(|&n| n == k)?;
            at = with(k, f[(j + 2) % 3])?;
            if out[i].len() > 200 {
                return None;
            }
        }
    }
    Some(out)
}
