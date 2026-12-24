//! A figure out of triangles: read from a file, traced through a tree of boxes, and turned into a distance grid.
use crate::sdf::Form;
use glam::{UVec3, Vec2, Vec3};
use rayon::prelude::*;
pub struct Mesh { pub v: Vec<Vec3>, pub n: Vec<Vec3>, pub c: Vec<Vec3>, pub t: Vec<[u32; 3]>, pub uv: Vec<[Vec2; 3]>, pub mat: Vec<u32>, pub tex: Vec<Vec3>, pub size: usize, pub eye: Vec<Vec3>, tree: Vec<Node>, order: Vec<u32> }
struct Node { lo: Vec3, hi: Vec3, a: u32, n: u32 } // n > 0: triangles a..a+n; else children a and a+1
pub struct Hit { pub t: f32, pub p: Vec3, pub n: Vec3, pub col: Vec3, pub mat: u32 }
impl Mesh {
    pub fn load(path: &str) -> Mesh {
        let b = std::fs::read(path).unwrap(); let u = |i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()); let f = |i: usize| f32::from_bits(u(i));
        let (nv, nt, size) = (u(0) as usize, u(1) as usize, u(2) as usize); let mut o = 3; let mut vecs = |k: usize| { let r: Vec<Vec3> = (0..k).map(|i| Vec3::new(f(o + i * 3), f(o + i * 3 + 1), f(o + i * 3 + 2))).collect(); o += k * 3; r };
        let (v, n, c) = (vecs(nv), vecs(nv), vecs(nv)); let mut o = 3 + nv * 9; let t: Vec<[u32; 3]> = (0..nt).map(|i| [u(o + i * 3), u(o + i * 3 + 1), u(o + i * 3 + 2)]).collect(); o += nt * 3;
        let uv = (0..nt).map(|i| std::array::from_fn(|k| Vec2::new(f(o + i * 6 + k * 2), f(o + i * 6 + k * 2 + 1)))).collect(); o += nt * 6; let mat = (0..nt).map(|i| u(o + i)).collect(); o += nt;
        let tex = (0..size * size).map(|i| Vec3::new(f(o + i * 3), f(o + i * 3 + 1), f(o + i * 3 + 2))).collect();
        o += size * size * 3; let eye = (0..512 * 512).map(|i| Vec3::new(f(o + i * 3), f(o + i * 3 + 1), f(o + i * 3 + 2))).collect();
        let mut m = Mesh { v, n, c, t, uv, mat, tex, size, eye, tree: vec![], order: (0..nt as u32).collect() }; m.grow(); m
    }
    fn tri(&self, i: u32) -> [Vec3; 3] { let t = self.t[i as usize]; [self.v[t[0] as usize], self.v[t[1] as usize], self.v[t[2] as usize]] }
    fn grow(&mut self) {
        let mid: Vec<Vec3> = (0..self.t.len() as u32).map(|i| { let q = self.tri(i); (q[0] + q[1] + q[2]) / 3.0 }).collect(); let mut order = std::mem::take(&mut self.order); let mut tree = vec![Node { lo: Vec3::ZERO, hi: Vec3::ZERO, a: 0, n: order.len() as u32 }]; let mut todo = vec![0usize];
        while let Some(k) = todo.pop() {
            let (a, n) = (tree[k].a as usize, tree[k].n as usize); let (mut lo, mut hi, mut cl, mut ch) = (Vec3::MAX, Vec3::MIN, Vec3::MAX, Vec3::MIN);
            for &i in &order[a..a + n] { for p in self.tri(i) { lo = lo.min(p); hi = hi.max(p); } cl = cl.min(mid[i as usize]); ch = ch.max(mid[i as usize]); }
            tree[k].lo = lo; tree[k].hi = hi; if n <= 4 { continue; }
            let e = ch - cl; let ax = if e.x > e.y && e.x > e.z { 0 } else if e.y > e.z { 1 } else { 2 }; order[a..a + n].select_nth_unstable_by(n / 2, |x, y| mid[*x as usize][ax].total_cmp(&mid[*y as usize][ax]));
            let c = tree.len(); tree.push(Node { lo, hi, a: a as u32, n: (n / 2) as u32 }); tree.push(Node { lo, hi, a: (a + n / 2) as u32, n: (n - n / 2) as u32 }); tree[k].a = c as u32; tree[k].n = 0; todo.push(c); todo.push(c + 1);
        }
        self.tree = tree; self.order = order;
    }
    /// The nearest triangle on a ray within `far`: (distance, triangle, weights).
    pub fn ray(&self, o: Vec3, d: Vec3, far: f32, any: bool) -> Option<(f32, u32, Vec2)> {
        let inv = d.recip(); let slab = |n: &Node, best: f32| { let a = (n.lo - o) * inv; let b = (n.hi - o) * inv; let t0 = a.min(b).max_element().max(0.0); let t1 = a.max(b).min_element().min(best); if t0 <= t1 { t0 } else { f32::MAX } };
        let mut best = far; let mut hit = None; let mut st = [0u32; 64]; let mut sp = 1;
        while sp > 0 {
            sp -= 1; let n = &self.tree[st[sp] as usize]; if slab(n, best) == f32::MAX { continue; }
            if n.n == 0 { let (l, r) = (slab(&self.tree[n.a as usize], best), slab(&self.tree[n.a as usize + 1], best)); let (x, y) = if l < r { (n.a + 1, n.a) } else { (n.a, n.a + 1) }; st[sp] = x; st[sp + 1] = y; sp += 2; continue; }
            for &i in &self.order[n.a as usize..(n.a + n.n) as usize] {
                let [a, b, c] = self.tri(i); let (e1, e2) = (b - a, c - a); let p = d.cross(e2); let det = e1.dot(p); if det.abs() < 1e-14 { continue; } let q = 1.0 / det; let s = o - a; let u = s.dot(p) * q; if !(-1e-5..=1.00001).contains(&u) { continue; } let r = s.cross(e1); let w = d.dot(r) * q; if w < -1e-5 || u + w > 1.00001 { continue; }
                let t = e2.dot(r) * q; if t > 1e-6 && t < best { best = t; hit = Some((t, i, Vec2::new(u, w))); if any { return hit; } }
            }
        }
        hit
    }
    pub fn look(&self, o: Vec3, d: Vec3, h: (f32, u32, Vec2)) -> Hit {
        let i = h.1 as usize; let t = self.t[i].map(|k| k as usize); let w = [1.0 - h.2.x - h.2.y, h.2.x, h.2.y]; let mix = |a: &[Vec3]| a[t[0]] * w[0] + a[t[1]] * w[1] + a[t[2]] * w[2]; let n = mix(&self.n).normalize_or_zero();
        let col = if self.mat[i] == 0 || self.mat[i] == 2 { let (tex, side) = if self.mat[i] == 0 { (&self.tex, self.size) } else { (&self.eye, 512) }; let u = self.uv[i]; let q = (u[0] * w[0] + u[1] * w[1] + u[2] * w[2]) * side as f32 - 0.5; let (x, y) = (q.x.max(0.0), q.y.max(0.0)); let (fx, fy) = (x.fract(), y.fract()); let g = |a: usize, b: usize| tex[b.min(side - 1) * side + a.min(side - 1)]; let (x, y) = (x as usize, y as usize); g(x, y).lerp(g(x + 1, y), fx).lerp(g(x, y + 1).lerp(g(x + 1, y + 1), fx), fy) } else { mix(&self.c) };
        Hit { t: h.0, p: o + d * h.0, n, col, mat: self.mat[i] }
    }
    fn near(&self, p: Vec3, far: f32) -> Option<(f32, f32)> {
        let mut best = far * far; let mut sg = 0.0f32; let mut bestdot = -1.0f32; let mut st = [0u32; 64]; let mut sp = 1; let gap = |n: &Node| (n.lo - p).max(p - n.hi).max(Vec3::ZERO).length_squared();
        while sp > 0 {
            sp -= 1; let n = &self.tree[st[sp] as usize]; if gap(n) > best { continue; }
            if n.n == 0 { let (l, r) = (gap(&self.tree[n.a as usize]), gap(&self.tree[n.a as usize + 1])); let (x, y) = if l < r { (n.a + 1, n.a) } else { (n.a, n.a + 1) }; st[sp] = x; st[sp + 1] = y; sp += 2; continue; }
            for &i in &self.order[n.a as usize..(n.a + n.n) as usize] {
                if self.mat[i as usize] != 0 { continue; } let q = self.tri(i); let c = closest(p, q); let e = p - c; let d2 = e.length_squared(); let nn = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or_zero(); let dot = (nn.dot(e) / d2.sqrt().max(1e-9)).abs();
                if d2 < best * 0.9999 || (d2 <= best * 1.0001 && dot > bestdot) { best = best.min(d2); bestdot = dot; sg = if nn.dot(e) < 0.0 { -1.0 } else { 1.0 }; }
            }
        }
        (sg != 0.0).then(|| (best.sqrt(), sg))
    }
    /// The distance to the skin on a grid of `cell` metres, `pad` metres past the body; smoothed `soft` times.
    pub fn grid(&self, cell: f32, pad: f32, soft: usize) -> Grid {
        let lo = self.tree[0].lo - pad; let dims = ((self.tree[0].hi + pad - lo) / cell).ceil().as_uvec3() + 1; let (nx, ny) = (dims.x as usize, dims.y as usize);
        let mut d: Vec<f32> = (0..nx * ny * dims.z as usize).into_par_iter().map(|i| { let p = lo + Vec3::new((i % nx) as f32, (i / nx % ny) as f32, (i / nx / ny) as f32) * cell; self.near(p, pad * 1.8).map_or(f32::NAN, |(d, s)| d * s) }).collect();
        // what lies too far for a sign takes its neighbour's along each row
        for r in d.chunks_mut(nx) { let mut s = 1.0; for v in r { if v.is_nan() { *v = pad * 1.8 * s; } else { s = v.signum(); } } }
        for _ in 0..soft { for st in [1usize, nx, nx * ny] { let o = d.clone(); d.par_iter_mut().enumerate().for_each(|(i, v)| if i >= st && i + st < o.len() { *v = 0.25 * o[i - st] + 0.5 * o[i] + 0.25 * o[i + st]; }); } }
        Grid { lo, cell, dims, d }
    }
}
fn closest(p: Vec3, [a, b, c]: [Vec3; 3]) -> Vec3 {
    let (ab, ac, ap) = (b - a, c - a, p - a); let (d1, d2) = (ab.dot(ap), ac.dot(ap)); if d1 <= 0.0 && d2 <= 0.0 { return a; }
    let bp = p - b; let (d3, d4) = (ab.dot(bp), ac.dot(bp)); if d3 >= 0.0 && d4 <= d3 { return b; } let vc = d1 * d4 - d3 * d2; if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { return a + ab * (d1 / (d1 - d3)); }
    let cp = p - c; let (d5, d6) = (ab.dot(cp), ac.dot(cp)); if d6 >= 0.0 && d5 <= d6 { return c; } let vb = d5 * d2 - d1 * d6; if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { return a + ac * (d2 / (d2 - d6)); }
    let va = d3 * d6 - d5 * d4; if va <= 0.0 && d4 >= d3 && d5 >= d6 { return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6))); } let q = 1.0 / (va + vb + vc); a + ab * (vb * q) + ac * (vc * q)
}
pub struct Grid { pub lo: Vec3, pub cell: f32, pub dims: UVec3, pub d: Vec<f32> }
impl Grid {
    pub fn at(&self, p: Vec3) -> f32 {
        let top = (self.dims - 2).as_vec3() + 0.999; let g = (p - self.lo) / self.cell; let q = g.clamp(Vec3::ZERO, top); let out = (g - q).length() * self.cell; let i = q.floor(); let f = q - i; let (nx, ny) = (self.dims.x as usize, self.dims.y as usize); let b = i.x as usize + nx * (i.y as usize + ny * i.z as usize);
        let v = |k: usize| self.d[b + k]; let l = |a: f32, b: f32, t: f32| a + (b - a) * t; let z = |o: usize| l(l(v(o), v(o + 1), f.x), l(v(o + nx), v(o + nx + 1), f.x), f.y); l(z(0), z(nx * ny), f.z) + out
    }
}
pub struct Scene { pub mesh: Vec<Mesh>, pub form: Option<Form> }
fn march(f: &Form, o: Vec3, d: Vec3, from: f32, to: f32) -> Option<f32> { let mut t = from; for _ in 0..200 { let e = f.d(o + d * t); if e < 0.0002 { return Some(t); } t += e * 0.8; if t > to { return None; } } Some(t) }
impl Scene {
    fn hit(&self, o: Vec3, d: Vec3, from: f32, far: f32) -> Option<Hit> {
        let mut best: Option<Hit> = None; let mut far = far; for m in &self.mesh { if let Some(h) = m.ray(o + d * from, d, far - from, false) { let mut q = m.look(o + d * from, d, h); q.t += from; far = q.t; best = Some(q); } }
        if let Some(f) = &self.form && let Some(t) = march(f, o, d, from, far) { let p = o + d * t; let c = f.eval(p).1; best = Some(Hit { t, p, n: f.normal(p, 0.0006), col: c.truncate(), mat: 100 + (c.w * 100.0) as u32 }); }
        best
    }
    fn free(&self, o: Vec3, d: Vec3, far: f32) -> bool { !self.mesh.iter().any(|m| m.ray(o, d, far, true).is_some()) && self.form.as_ref().is_none_or(|f| { let mut t = 0.004; for _ in 0..40 { let e = f.d(o + d * t); if e < 0.0004 { return false; } t += e.max(0.003); if t > far { return true; } } true }) }
    pub fn shot(&self, s: &crate::render::Shot) -> Vec<[f32; 3]> {
        let (y, e) = (s.yaw.to_radians(), s.elev.to_radians()); let back = Vec3::new(y.sin() * e.cos(), e.sin(), y.cos() * e.cos()); let dist = s.tall * 0.5 / 10f32.to_radians().tan(); let eye = s.at + back * dist; let fw = -back; let rt = fw.cross(Vec3::Y).normalize(); let up = rt.cross(fw);
        let sun = (rt * s.sun.x + Vec3::Y * s.sun.y + back * s.sun.z).normalize(); let (su, sv) = sun.any_orthonormal_pair(); let reach = 1.6f32;
        (0..s.w * s.h).into_par_iter().map(|i| {
            let mut sum = Vec3::ZERO; let mut seed = (i as u32).wrapping_mul(747796405).wrapping_add(2891336453); let mut rnd = || { seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5; (seed >> 8) as f32 / 16777216.0 };
            const AA: usize = 9;
            for a in 0..AA {
                let (px, py) = ((i % s.w) as f32 + ((a % 3) as f32 + rnd()) / 3.0, (i / s.w) as f32 + ((a / 3) as f32 + rnd()) / 3.0); let u = (px - s.w as f32 * 0.5) / s.h as f32 * s.tall; let v = (s.h as f32 * 0.5 - py) / s.h as f32 * s.tall; let d = (s.at + rt * u + up * v - eye).normalize();
                let bg = Vec3::new(0.30, 0.36, 0.42).lerp(Vec3::new(0.52, 0.56, 0.60), py / s.h as f32); let Some(h) = self.hit(eye, d, (dist - reach).max(0.05), dist + reach) else { sum += bg; continue; };
                let n = if h.n.dot(d) > 0.05 { -h.n } else { h.n }; let o = h.p + n * 0.0008; let (tu, tv) = n.any_orthonormal_pair(); let gloss = if h.mat >= 100 { (h.mat - 100) as f32 / 100.0 } else if h.mat == 0 { 0.34 } else { 0.9 };
                let mut ao = 0.0; const K: usize = 3; for _ in 0..K { let (r, f) = (rnd(), rnd() * std::f32::consts::TAU); let q = r.sqrt(); let w = tu * (q * f.cos()) + tv * (q * f.sin()) + n * (1.0 - r).sqrt(); if self.free(o, w, 0.35) { ao += 1.0 / K as f32; } }
                let (r, f) = (rnd().sqrt() * 0.05, rnd() * std::f32::consts::TAU); let sn = (sun + su * (r * f.cos()) + sv * (r * f.sin())).normalize(); let sh = if n.dot(sun) > -0.2 && self.free(o + n * 0.0028, sn, 1.8) { 1.0 } else { 0.0 };
                let nl = n.dot(sun); let skin = h.mat == 0; let wrap = if skin { Vec3::new(0.26, 0.10, 0.06) } else { Vec3::splat(0.03) }; let lit = Vec3::from_array([wrap.x, wrap.y, wrap.z].map(|w| ((nl + w) / (1.0 + w)).max(0.0)));
                let sky = Vec3::new(0.46, 0.55, 0.66) * (0.55 + 0.45 * n.y) + Vec3::new(0.34, 0.29, 0.24) * (0.5 - 0.5 * n.y); let hv = (sun - d).normalize(); let sp = n.dot(hv).max(0.0).powf(8.0 + 120.0 * gloss) * gloss * 1.1 * nl.max(0.0).sqrt(); let rim = (1.0 + n.dot(d)).clamp(0.0, 1.0).powi(4) * 0.16 * (0.4 + 0.6 * n.y.max(0.0));
                let bleed = if skin { Vec3::new(0.06, 0.015, 0.008) * (1.0 - ao) } else { Vec3::ZERO }; sum += h.col * (lit * sh * Vec3::new(1.55, 1.46, 1.32) + sky * ao * 0.95 + bleed) + Vec3::ONE * (sp * sh + rim * ao * (0.3 + gloss));
            }
            let c = sum / AA as f32; let t = |x: f32| (x * (2.51 * x * 0.62 + 0.03) / (x * (2.43 * x * 0.62 + 0.59) + 0.14)).clamp(0.0, 1.0).powf(1.0 / 2.2); [t(c.x), t(c.y), t(c.z)]
        }).collect()
    }
}
/// A body with each point's matrix from the resting to the standing pose.
pub struct Rig { pub rest: Vec<Vec3>, m: Vec<[f32; 12]>, cells: std::collections::HashMap<(i32, i32, i32), Vec<u32>> }
const NEAR: f32 = 0.03;
impl Rig {
    pub fn load(path: &str) -> Rig {
        let b = std::fs::read(path).unwrap(); let u = |i: usize| u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap()); let f = |i: usize| f32::from_bits(u(i)); let n = u(0) as usize;
        let m = (0..n).map(|i| std::array::from_fn(|k| f(1 + i * 12 + k))).collect(); let rest: Vec<Vec3> = (0..n).map(|i| Vec3::new(f(1 + n * 12 + i * 3), f(2 + n * 12 + i * 3), f(3 + n * 12 + i * 3))).collect(); let mut cells = std::collections::HashMap::<_, Vec<u32>>::new();
        for i in 0..n { if u(1 + n * 15 + i) == 1 { let c = (rest[i] / NEAR).floor().as_ivec3(); cells.entry((c.x, c.y, c.z)).or_default().push(i as u32); } }
        Rig { rest, m, cells }
    }
    /// A point of the clothes, carried by the skin round about it.
    pub fn carry(&self, p: Vec3) -> Vec3 {
        let c = (p / NEAR).floor().as_ivec3(); let mut w = 0.0; let mut m = [0.0f32; 12]; let mut best = f32::MAX; let mut r = 1;
        while r < 9 { for x in -r..=r { for y in -r..=r { for z in -r..=r { if let Some(l) = self.cells.get(&(c.x + x, c.y + y, c.z + z)) { for &i in l { best = best.min((self.rest[i as usize] - p).length()); } } } } } if best < r as f32 * NEAR { break; } r += 1; }
        let s = (best * 0.7).max(0.012); let k = (((best + s * 3.0) / NEAR).ceil() as i32).min(9);
        for x in -k..=k { for y in -k..=k { for z in -k..=k { if let Some(l) = self.cells.get(&(c.x + x, c.y + y, c.z + z)) { for &i in l { let d = (self.rest[i as usize] - p).length() - best; let g = (-(d / s).powi(2) * 2.0).exp(); if g > 1e-4 { w += g; for (a, b) in m.iter_mut().zip(self.m[i as usize]) { *a += b * g; } } } } } } }
        if w == 0.0 { return p; } let m = m.map(|v| v / w); Vec3::new(m[0] * p.x + m[1] * p.y + m[2] * p.z + m[3], m[4] * p.x + m[5] * p.y + m[6] * p.z + m[7], m[8] * p.x + m[9] * p.y + m[10] * p.z + m[11])
    }
}
/// The surface of a form as triangles (surface nets on cells of `cell` metres, corners pulled onto the surface).
pub fn skin_of(f: &Form, lo: Vec3, hi: Vec3, cell: f32) -> Mesh {
    let dims = ((hi - lo) / cell).ceil().as_uvec3() + 2; let (nx, ny, nz) = (dims.x as usize, dims.y as usize, dims.z as usize); let at = |i: usize| lo + Vec3::new((i % nx) as f32, (i / nx % ny) as f32, (i / nx / ny) as f32) * cell;
    let d: Vec<f32> = (0..nx * ny * nz).into_par_iter().map(|i| f.d(at(i))).collect(); let mut id = vec![u32::MAX; d.len()]; let mut v = vec![];
    for i in 0..d.len() {
        let (x, y, z) = (i % nx, i / nx % ny, i / nx / ny); if x + 1 >= nx || y + 1 >= ny || z + 1 >= nz { continue; } let c = |k: usize| i + (k & 1) + (k >> 1 & 1) * nx + (k >> 2 & 1) * nx * ny; let mut s = Vec3::ZERO; let mut n = 0.0;
        for (a, b) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] { let (da, db) = (d[c(a)], d[c(b)]); if (da < 0.0) != (db < 0.0) { s += at(c(a)).lerp(at(c(b)), da / (da - db)); n += 1.0; } }
        if n > 0.0 { id[i] = v.len() as u32; v.push(s / n); }
    }
    v.par_iter_mut().for_each(|p| for _ in 0..3 { let e = f.d(*p); if e.abs() < cell * 1.5 { *p -= f.normal(*p, cell * 0.15) * e * 0.9; } });
    let mut t = vec![]; let st = [1usize, nx, nx * ny];
    for i in 0..d.len() { let q = [i % nx, i / nx % ny, i / nx / ny]; for ax in 0..3 { let (b, c) = ((ax + 1) % 3, (ax + 2) % 3); if q[ax] + 1 >= [nx, ny, nz][ax] || q[b] == 0 || q[c] == 0 { continue; } let j = i + st[ax]; if (d[i] < 0.0) == (d[j] < 0.0) { continue; } let k = [i, i - st[b], i - st[b] - st[c], i - st[c]].map(|e| id[e]); if k.contains(&u32::MAX) { continue; } if d[i] < 0.0 { t.push([k[0], k[1], k[2]]); t.push([k[0], k[2], k[3]]); } else { t.push([k[0], k[2], k[1]]); t.push([k[0], k[3], k[2]]); } } }
    let col: Vec<(Vec3, f32)> = v.par_iter().map(|p| { let c = f.eval(*p).1; (c.truncate(), c.w) }).collect(); let mat = t.iter().map(|q: &[u32; 3]| 100 + (col[q[0] as usize].1 * 100.0) as u32).collect(); let n = v.len(); let nt = t.len();
    let mut m = Mesh { v, n: vec![Vec3::ZERO; n], c: col.iter().map(|c| c.0).collect(), t, uv: vec![[Vec2::ZERO; 3]; nt], mat, tex: vec![], size: 0, eye: vec![], tree: vec![], order: (0..nt as u32).collect() }; m.smooth(); m.grow(); m
}
impl Mesh {
    fn smooth(&mut self) { let mut n = vec![Vec3::ZERO; self.v.len()]; for t in &self.t { let [a, b, c] = t.map(|k| self.v[k as usize]); let f = (b - a).cross(c - a); for k in t { n[*k as usize] += f; } } self.n = n.into_iter().map(|v| v.normalize_or_zero()).collect(); }
    /// The same clothes on the standing figure.
    pub fn posed(mut self, r: &Rig) -> Mesh { let v: Vec<Vec3> = self.v.par_iter().map(|p| r.carry(*p)).collect(); self.v = v; self.smooth(); self.order = (0..self.t.len() as u32).collect(); self.grow(); self }
}
impl Mesh {
    /// Plain dump: counts, points, normals, colours, triangles, materials.
    pub fn save(&self, path: &str) {
        let mut b: Vec<u8> = vec![]; for k in [self.v.len(), self.t.len()] { b.extend((k as u32).to_le_bytes()); }
        for s in [&self.v, &self.n, &self.c] { for p in s { for x in p.to_array() { b.extend(x.to_le_bytes()); } } }
        for t in &self.t { for x in t { b.extend(x.to_le_bytes()); } } for m in &self.mat { b.extend(m.to_le_bytes()); } std::fs::write(path, b).unwrap();
    }
}
