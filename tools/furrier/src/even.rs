//! Triangles as even as they can be made: long edges are split, short ones
//! drawn together, odd ones turned, and the points spread out over the sculpt
//! they lie on (Botsch and Kobbelt). A hide has to be stretched over a mouse
//! and a horse and to bend at every step, and even triangles do that best.
//!
//! Some of the edges are **lines**: the edges of the lids and the line between
//! the lips, where the net is cut open afterwards. They are split and drawn
//! together along themselves only, never turned, and their points slide on
//! their curve and nowhere else.

use std::collections::{HashMap, HashSet};

use glam::Vec3;
use rayon::prelude::*;

/// What a point of the net lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum On {
    Skin,
    /// The edge of the upper lid, and of the lower.
    Upper,
    Lower,
    /// The line between the lips.
    Lips,
    /// Where such a line ends, or two meet: it stays.
    End,
}

pub struct Net {
    pub points: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    /// What each point lies on.
    pub on: Vec<On>,
    /// The edges that lie on a line.
    pub lines: HashSet<Edge>,
}

/// What the points lie on.
pub trait Ground: Sync {
    fn grain(&self, at: Vec3) -> f32;
    /// The nearest place on it.
    fn onto(&self, at: Vec3) -> Vec3;
    /// The nearest place on a line.
    fn onto_line(&self, line: On, at: Vec3) -> Vec3;
}

pub type Edge = (u32, u32);
pub fn edge(a: u32, b: u32) -> Edge {
    (a.min(b), a.max(b))
}

impl Net {
    fn sides(&self) -> HashMap<Edge, Vec<u32>> {
        let mut sides: HashMap<Edge, Vec<u32>> = HashMap::with_capacity(self.triangles.len() * 2);
        for (t, f) in self.triangles.iter().enumerate() {
            for i in 0..3 {
                sides
                    .entry(edge(f[i], f[(i + 1) % 3]))
                    .or_default()
                    .push(t as u32);
            }
        }
        sides
    }

    /// The triangles at each edge.
    pub fn beside(&self) -> HashMap<Edge, Vec<u32>> {
        self.sides()
    }

    /// The points round each point.
    pub fn around(&self) -> Vec<Vec<usize>> {
        let mut around = vec![Vec::new(); self.points.len()];
        let mut edges: Vec<Edge> = self.sides().into_keys().collect();
        edges.sort_unstable();
        for (a, b) in edges {
            around[a as usize].push(b as usize);
            around[b as usize].push(a as usize);
        }
        around
    }

    /// Whether each point lies on a rim. A point of the midline is one.
    pub fn rims(&self) -> Vec<bool> {
        let mut rim = vec![false; self.points.len()];
        for ((a, b), of) in self.sides() {
            if of.len() == 1 {
                rim[a as usize] = true;
                rim[b as usize] = true;
            }
        }
        rim
    }

    fn face(&self, t: [u32; 3]) -> Vec3 {
        let [a, b, c] = t.map(|k| self.points[k as usize]);
        (b - a).cross(c - a)
    }

    /// Runs `rounds` of it.
    pub fn even(&mut self, ground: &impl Ground, rounds: usize) {
        for round in 0..rounds {
            self.split(ground);
            self.draw_together(ground);
            self.turn();
            self.spread(ground);
            if round % 4 == 3 || round + 1 == rounds {
                println!("  {round}: {} triangles", self.triangles.len());
            }
        }
    }

    fn split(&mut self, ground: &impl Ground) {
        let mut sides: Vec<(Edge, Vec<u32>)> = self.sides().into_iter().collect();
        sides.sort_by_key(|&(edge, _)| edge);
        let grain: Vec<f32> = self.points.par_iter().map(|&p| ground.grain(p)).collect();
        let mut long: Vec<(f32, Edge, Vec<u32>)> = sides
            .into_iter()
            .filter_map(|(e, of)| {
                let (a, b) = (e.0 as usize, e.1 as usize);
                let own = self.points[a].distance(self.points[b]);
                let want = grain[a].min(grain[b]);
                (own > want * 1.38).then_some((own / want, e, of))
            })
            .collect();
        long.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut touched = vec![false; self.triangles.len()];
        for (_, (a, b), of) in long {
            if of.iter().any(|&t| touched[t as usize]) {
                continue;
            }
            let mut middle = (self.points[a as usize] + self.points[b as usize]) * 0.5;
            let new = self.points.len() as u32;
            let mut on = On::Skin;
            if self.lines.remove(&edge(a, b)) {
                self.lines.extend([edge(a, new), edge(b, new)]);
                let ends = [a, b].map(|k| self.on[k as usize]);
                on = if ends[0] == On::End { ends[1] } else { ends[0] };
                middle = ground.onto_line(on, middle);
            }
            self.points.push(middle);
            self.on.push(on);
            for t in of {
                touched[t as usize] = true;
                let f = self.triangles[t as usize];
                let i = (0..3)
                    .find(|&i| edge(f[i], f[(i + 1) % 3]) == (a, b))
                    .unwrap();
                let (p, q, r) = (f[i], f[(i + 1) % 3], f[(i + 2) % 3]);
                self.triangles[t as usize] = [p, new, r];
                self.triangles.push([new, q, r]);
            }
        }
    }

    fn draw_together(&mut self, ground: &impl Ground) {
        let rim = self.rims();
        let sides = self.sides();
        let mut of: Vec<Vec<u32>> = vec![Vec::new(); self.points.len()];
        for (t, f) in self.triangles.iter().enumerate() {
            for &k in f {
                of[k as usize].push(t as u32);
            }
        }
        let grain: Vec<f32> = self.points.par_iter().map(|&p| ground.grain(p)).collect();
        let mut short: Vec<(f32, Edge, bool)> = sides
            .iter()
            .filter_map(|(&(a, b), of)| {
                let own = self.points[a as usize].distance(self.points[b as usize]);
                let want = grain[a as usize].min(grain[b as usize]);
                (own < want * 0.76).then_some((own / want, (a, b), of.len() == 1))
            })
            .collect();
        short.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        let mut touched = vec![false; self.points.len()];
        let mut gone = vec![false; self.triangles.len()];
        for (_, (a, b), on_rim) in short {
            let (ia, ib) = (a as usize, b as usize);
            if touched[ia] || touched[ib] {
                continue;
            }
            let on = [self.on[ia], self.on[ib]];
            let in_line = self.lines.contains(&edge(a, b));
            let bound = [ia, ib].map(|k| rim[k] || self.on[k] != On::Skin);
            if bound == [true, true] && !on_rim && !in_line || on == [On::End, On::End] {
                continue;
            }
            let round = |k: usize| -> Vec<u32> {
                let mut out: Vec<u32> = of[k]
                    .iter()
                    .flat_map(|&t| self.triangles[t as usize])
                    .filter(|&o| o as usize != k)
                    .collect();
                out.sort_unstable();
                out.dedup();
                out
            };
            let (ra, rb) = (round(ia), round(ib));
            let shared = ra.iter().filter(|k| rb.contains(k)).count();
            if shared != if on_rim { 1 } else { 2 } || ra.len() + rb.len() > 15 {
                continue;
            }
            if ra.iter().chain(&rb).any(|&k| touched[k as usize]) {
                continue;
            }
            let to = match (on, bound) {
                ([On::End, _], _) | (_, [true, false]) => self.points[ia],
                ([_, On::End], _) | (_, [false, true]) => self.points[ib],
                _ => {
                    let middle = (self.points[ia] + self.points[ib]) * 0.5;
                    if in_line {
                        ground.onto_line(on[0], middle)
                    } else {
                        middle
                    }
                }
            };
            // Nothing may turn over by it.
            let holds = [ia, ib].into_iter().all(|k| {
                of[k].iter().all(|&t| {
                    let f = self.triangles[t as usize];
                    if f.contains(&a) && f.contains(&b) {
                        return true;
                    }
                    let before = self.face(f);
                    let [p, q, r] = f.map(|o| {
                        if o as usize == k {
                            to
                        } else {
                            self.points[o as usize]
                        }
                    });
                    let after = (q - p).cross(r - p);
                    before.dot(after) > 0.35 * before.length() * after.length()
                })
            });
            if !holds {
                continue;
            }
            self.points[ia] = to;
            if on[1] != On::Skin && on[0] != On::End {
                self.on[ia] = on[1];
            }
            if on[1] != On::Skin {
                self.lines.remove(&edge(a, b));
                for &k in &rb {
                    if self.lines.remove(&edge(b, k)) {
                        self.lines.insert(edge(a, k));
                    }
                }
            }
            for &t in &of[ib] {
                let f = &mut self.triangles[t as usize];
                if f.contains(&a) {
                    gone[t as usize] = true;
                } else {
                    for k in f.iter_mut() {
                        if *k == b {
                            *k = a;
                        }
                    }
                }
            }
            for k in ra.into_iter().chain(rb) {
                touched[k as usize] = true;
            }
            touched[ia] = true;
            touched[ib] = true;
        }
        let mut keep = gone.iter().map(|gone| !gone);
        self.triangles.retain(|_| keep.next().unwrap());
        self.tidy();
    }

    /// Turns an edge where that makes the least angle of its two triangles
    /// larger, the surface staying as it is.
    fn turn(&mut self) {
        for _ in 0..2 {
            let mut sides: Vec<(Edge, Vec<u32>)> = self.sides().into_iter().collect();
            sides.sort_by_key(|&(edge, _)| edge);
            let mut known: std::collections::HashSet<Edge> =
                sides.iter().map(|&(edge, _)| edge).collect();
            let mut touched = vec![false; self.triangles.len()];
            for ((a, b), of) in sides {
                let [s, t] = of[..] else { continue };
                let (s, t) = (s as usize, t as usize);
                if touched[s] || touched[t] || self.lines.contains(&(a, b)) {
                    continue;
                }
                let far = |f: [u32; 3]| f.into_iter().find(|&k| k != a && k != b).unwrap();
                let (c, d) = (far(self.triangles[s]), far(self.triangles[t]));
                if c == d || known.contains(&edge(c, d)) {
                    continue;
                }
                let f = self.triangles[s];
                let i = f.iter().position(|&k| k == c).unwrap();
                let (p, q) = (f[(i + 1) % 3], f[(i + 2) % 3]);
                let new = [[c, p, d], [c, d, q]];
                let (n0, n1) = (self.face(self.triangles[s]), self.face(self.triangles[t]));
                let (m0, m1) = (self.face(new[0]), self.face(new[1]));
                let was = n0.normalize_or_zero() + n1.normalize_or_zero();
                let flat = n0.normalize_or_zero().dot(n1.normalize_or_zero());
                if m0.dot(was) <= 0.0 || m1.dot(was) <= 0.0 {
                    continue;
                }
                let after = m0.normalize_or_zero().dot(m1.normalize_or_zero());
                if after < flat - 0.03 || flat < 0.5 {
                    continue;
                }
                let before = self
                    .least(self.triangles[s])
                    .min(self.least(self.triangles[t]));
                if self.least(new[0]).min(self.least(new[1])) > before + 0.02 {
                    self.triangles[s] = new[0];
                    self.triangles[t] = new[1];
                    touched[s] = true;
                    touched[t] = true;
                    known.remove(&(a, b));
                    known.insert(edge(c, d));
                }
            }
        }
    }

    /// The least angle of a triangle, in radians.
    pub fn least(&self, f: [u32; 3]) -> f32 {
        let p = f.map(|k| self.points[k as usize]);
        (0..3)
            .map(|i| (p[(i + 1) % 3] - p[i]).angle_between(p[(i + 2) % 3] - p[i]))
            .fold(9.0, f32::min)
    }

    fn spread(&mut self, ground: &impl Ground) {
        let rim = self.rims();
        for _ in 0..2 {
            let mut sum = vec![(Vec3::ZERO, 0.0f32, Vec3::ZERO); self.points.len()];
            let mut along = vec![(Vec3::ZERO, 0.0f32); self.points.len()];
            let grain: Vec<f32> = self.points.par_iter().map(|&p| ground.grain(p)).collect();
            for &f in &self.triangles {
                let n = self.face(f);
                let middle = f.iter().map(|&k| self.points[k as usize]).sum::<Vec3>() / 3.0;
                let want = f.iter().map(|&k| grain[k as usize]).sum::<f32>() / 3.0;
                let w = n.length() / (want * want);
                for k in f {
                    let slot = &mut sum[k as usize];
                    slot.0 += middle * w;
                    slot.1 += w;
                    slot.2 += n;
                }
            }
            for ((a, b), of) in self.sides() {
                if of.len() == 1 {
                    for (k, o) in [(a, b), (b, a)] {
                        along[k as usize].0 += self.points[o as usize];
                        along[k as usize].1 += 1.0;
                    }
                }
            }
            for &(a, b) in &self.lines {
                for (k, o) in [(a, b), (b, a)] {
                    along[k as usize].0 += self.points[o as usize];
                    along[k as usize].1 += 1.0;
                }
            }
            let (points, on) = (&self.points, &self.on);
            self.points = (0..points.len())
                .into_par_iter()
                .map(|k| {
                    let at = points[k];
                    let (middle, w, n) = sum[k];
                    if on[k] == On::End {
                        return at;
                    }
                    if on[k] != On::Skin {
                        let (sum, count) = along[k];
                        return ground.onto_line(on[k], at.lerp(sum / count, 0.5));
                    }
                    if rim[k] {
                        // The midline's points move along it; an inner rim stays.
                        let (sum, count) = along[k];
                        if at.x != 0.0 || count != 2.0 {
                            return at;
                        }
                        let mut to = ground.onto(at.lerp(sum / count, 0.4));
                        to.x = 0.0;
                        return to;
                    }
                    if w <= 0.0 {
                        return at;
                    }
                    let n = n.normalize_or_zero();
                    let step = middle / w - at;
                    let mut to = ground.onto(at + (step - n * step.dot(n)) * 0.6);
                    to.x = to.x.max(1e-5);
                    to
                })
                .collect();
        }
    }

    /// Drops the points nothing uses.
    pub fn tidy(&mut self) {
        let mut to = vec![u32::MAX; self.points.len()];
        let mut points = Vec::new();
        let mut on = Vec::new();
        for f in &mut self.triangles {
            for k in f {
                if to[*k as usize] == u32::MAX {
                    to[*k as usize] = points.len() as u32;
                    points.push(self.points[*k as usize]);
                    on.push(self.on[*k as usize]);
                }
                *k = to[*k as usize];
            }
        }
        self.points = points;
        self.on = on;
        self.lines = self
            .lines
            .iter()
            .map(|&(a, b)| edge(to[a as usize], to[b as usize]))
            .collect();
    }
}
