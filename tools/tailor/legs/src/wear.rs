//! Clothes: sculpted on the resting body in metres, bound to it, drawn on the standing figure.
//! The lower half: `sneakers`, `jeans` for him, `boots`, `slims`, `skirt` for her. Each returns one form that carries
//! its own meshing box and cell (`Form::fit`), which `dressed` honours. `SNEAKER_LIFT` and `BOOT_LIFT`: how far the
//! figure has to be raised for the sole to stand on y = 0.
use crate::{mesh::{Grid, Mesh, Rig, Scene, skin_of}, render::{Shot, sheet}, sdf::{Form, Op, Shape, smin}};
use glam::{Vec2, Vec3, Vec4};
use std::{f32::consts::{PI, TAU}, sync::Arc};
/// One person to dress: the resting body's distance field (exact and softened) and the joints by name, in metres.
pub struct Body { pub skin: Arc<Grid>, pub soft: Arc<Grid>, pub j: std::collections::HashMap<String, Vec3>, pub sex: u8, pub tall: f32 }
pub struct Person { pub body: Body, pub rig: Rig, pub posed: Mesh, pub rest: Mesh }
/// The workshop's two resting bodies, `woman-rest.bin` and so on, by the variable `BODIES`.
fn body_file(name: &str) -> String { format!("{}/{name}", std::env::var("BODIES").expect("BODIES names the folder of the two bodies")) }
pub fn person(name: &str) -> Person {
    let rest = Mesh::load(&body_file(&format!("{name}-rest.bin"))); let posed = Mesh::load(&body_file(&format!("{name}.bin"))); let skin = Arc::new(rest.grid(0.005, 0.10, 0)); let soft = Arc::new(rest.grid(0.005, 0.10, 10));
    let j = std::fs::read_to_string(body_file(&format!("{name}.joints.txt"))).unwrap().lines().map(|l| { let f: Vec<&str> = l.split(' ').collect(); (f[0].to_string(), Vec3::new(f[1].parse().unwrap(), f[2].parse().unwrap(), f[3].parse().unwrap())) }).collect();
    Person { body: Body { skin, soft, j, sex: (name == "man") as u8, tall: if name == "man" { 1.80 } else { 1.70 } }, rig: Rig::load(&format!("{}/{name}-e.mats", std::env::var("SCULPTS").expect("SCULPTS names the folder of the sculpts"))), posed, rest }
}
impl Body {
    /// The body as a shape, `grow` metres thicker than the skin; `soft` bridges the hollows as cloth does.
    pub fn shell(&self, f: &mut Form, grow: f32, soft: bool, k: f32, col: Vec4) { f.push(Shape::Field { g: if soft { self.soft.clone() } else { self.skin.clone() }, grow }, k, Op::Add, col).mid(); }
    pub fn at(&self, name: &str) -> Vec3 { self.j[name] }
}

// ---- small tools --------------------------------------------------------------------------------------------------
/// The smaller and the larger of two distances, rounded over `k`.
fn mn(a: f32, b: f32, k: f32) -> f32 { smin(a, b, k).0 }
fn mx(a: f32, b: f32, k: f32) -> f32 { -smin(-a, -b, k).0 }
fn step(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn bell(x: f32) -> f32 { (-x * x).exp() }
/// Where a slab of two crossing distances is rounded by `r` at its edge.
fn edge(a: f32, b: f32, r: f32) -> f32 { let (a, b) = (a + r, b + r); a.max(0.0).hypot(b.max(0.0)) + a.max(b).min(0.0) - r }
/// Remembers the last point asked for on each thread: the many overlays of a garment ask for the same one in turn.
fn memo(f: impl Fn(Vec3) -> f32 + Send + Sync + 'static) -> impl Fn(Vec3) -> f32 + Send + Sync + 'static {
    use std::{cell::Cell, sync::atomic::{AtomicUsize, Ordering}}; static NEXT: AtomicUsize = AtomicUsize::new(1); thread_local! { static LAST: [Cell<(usize, Vec3, f32)>; 8] = const { [const { Cell::new((0, Vec3::ZERO, 0.0)) }; 8] }; }
    let id = NEXT.fetch_add(1, Ordering::Relaxed); move |p| { let (i, q, d) = LAST.with(|l| l[id % 8].get()); if i == id && q == p { return d; } let d = f(p); LAST.with(|l| l[id % 8].set((id, p, d))); d }
}
/// A smooth curve through (x, y) points in rising x; level past its ends.
#[derive(Clone)]
struct Curve(Vec<[f32; 2]>);
impl Curve {
    fn new(k: &[[f32; 2]]) -> Curve { Curve(k.to_vec()) }
    fn at(&self, x: f32) -> f32 {
        let k = &self.0; let n = k.len(); if x <= k[0][0] { return k[0][1]; } if x >= k[n - 1][0] { return k[n - 1][1]; }
        let i = k.windows(2).position(|w| x < w[1][0]).unwrap(); let dif = |a: usize, b: usize| (k[b][1] - k[a][1]) / (k[b][0] - k[a][0]);
        // slopes that never overshoot
        let sl = |i: usize| if i == 0 { dif(0, 1) } else if i == n - 1 { dif(n - 2, n - 1) } else { let (a, b) = (dif(i - 1, i), dif(i, i + 1)); if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) } };
        let h = k[i + 1][0] - k[i][0]; let t = (x - k[i][0]) / h; let (t2, t3) = (t * t, t * t * t);
        k[i][1] * (2.0 * t3 - 3.0 * t2 + 1.0) + sl(i) * h * (t3 - 2.0 * t2 + t) + k[i + 1][1] * (3.0 * t2 - 2.0 * t3) + sl(i + 1) * h * (t3 - t2)
    }
}
/// The signed distance to a closed outline through (s, u) points, baked on a millimetre grid.
#[derive(Clone)]
struct Plan { lo: Vec2, n: usize, m: usize, d: Arc<Vec<f32>> }
impl Plan {
    fn new(k: &[[f32; 2]]) -> Plan {
        let n = k.len(); let at = |i: usize| Vec2::from(k[i % n]); let mut p = vec![];
        for i in 0..n { let (a, b, c, d) = (at(i + n - 1), at(i), at(i + 1), at(i + 2)); for s in 0..10 { let t = s as f32 / 10.0; p.push(b + ((c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t) * 0.5); } }
        let lo = p.iter().fold(Vec2::MAX, |a, b| a.min(*b)) - 0.04; let hi = p.iter().fold(Vec2::MIN, |a, b| a.max(*b)) + 0.04; let (w, h) = (((hi.x - lo.x) * 1000.0) as usize + 1, ((hi.y - lo.y) * 1000.0) as usize + 1);
        let d = (0..w * h).map(|i| {
            let q = lo + Vec2::new((i % w) as f32, (i / w) as f32) * 0.001; let mut best = f32::MAX; let mut inside = false;
            for j in 0..p.len() { let (a, b) = (p[j], p[(j + 1) % p.len()]); let e = b - a; let v = q - a; best = best.min((v - e * (v.dot(e) / e.length_squared()).clamp(0.0, 1.0)).length_squared()); if (a.y > q.y) != (b.y > q.y) && q.x < e.x * (q.y - a.y) / e.y + a.x { inside = !inside; } }
            if inside { -best.sqrt() } else { best.sqrt() }
        }).collect();
        Plan { lo, n: w, m: h, d: Arc::new(d) }
    }
    /// Without the ridge down the middle, for shapes that swell over the outline.
    fn soft(&self) -> Plan { let mut d = (*self.d).clone(); let (n, m) = (self.n, self.m); for _ in 0..70 { for st in [1, n] { let o = d.clone(); for i in st..n * m - st { d[i] = 0.25 * o[i - st] + 0.5 * o[i] + 0.25 * o[i + st]; } } } Plan { d: Arc::new(d), ..self.clone() } }
    fn at(&self, s: f32, u: f32) -> f32 {
        let g = (Vec2::new(s, u) - self.lo) * 1000.0; let q = g.clamp(Vec2::ZERO, Vec2::new(self.n as f32 - 1.001, self.m as f32 - 1.001)); let i = (q.x as usize, q.y as usize); let f = q.fract(); let v = |a: usize, b: usize| self.d[(i.1 + b) * self.n + i.0 + a];
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(v(0, 0), v(1, 0), f.x), l(v(0, 1), v(1, 1), f.x), f.y) + (g - q).length() * 0.001
    }
}

// ---- shoes --------------------------------------------------------------------------------------------------------
/// A shoe's own frame: `s` runs from the ankle to the toes, `u` outward, `y` up; one side only, the other is its mirror.
#[derive(Clone, Copy)]
struct Foot { o: Vec3, e: Vec3, r: Vec3 }
impl Foot {
    fn new(b: &Body) -> Foot { let (a, t) = (b.at("left_foot"), b.at("left_toe_base")); let e = Vec3::new(t.x - a.x, 0.0, t.z - a.z).normalize(); Foot { o: Vec3::new(a.x, 0.0, a.z), e, r: Vec3::new(e.z, 0.0, -e.x) } }
    fn to(&self, p: Vec3) -> (f32, f32, f32) { let q = Vec3::new(p.x.abs(), p.y, p.z) - self.o; (q.dot(self.e), q.dot(self.r), p.y) }
    fn of(&self, s: f32, u: f32, y: f32) -> Vec3 { self.o + self.e * s + self.r * u + Vec3::Y * y }
}
/// The upper drawn over a last: an outline, the height of its ridge over the length, and how square its shoulders are.
#[derive(Clone)]
struct Last { plan: Plan, base: Curve, top: Curve, square: Curve, wide: f32, lean: f32 }
impl Last {
    fn raw(&self, s: f32, u: f32, y: f32) -> f32 {
        let b = self.base.at(s) - 0.004; let h = self.top.at(s) - b; let e = self.square.at(s); let v = ((y - b) / h).max(0.0);
        let a = (1.0 + (self.plan.at(s, u) + self.lean * (y - b).max(0.0)) / self.wide).max(0.0); (a.powf(e) + v.powf(e)).powf(1.0 / e) - 1.0
    }
    fn d(&self, s: f32, u: f32, y: f32) -> f32 {
        let h = 0.0015; let g = |a: f32, b: f32| (a - b) / (2.0 * h); let f = self.raw(s, u, y);
        let l = Vec3::new(g(self.raw(s + h, u, y), self.raw(s - h, u, y)), g(self.raw(s, u + h, y), self.raw(s, u - h, y)), g(self.raw(s, u, y + h), self.raw(s, u, y - h))).length(); f / l.max(8.0)
    }
}
pub const SNEAKER_LIFT: f32 = 0.024;
/// His low sneakers.
pub fn sneakers(b: &Body) -> Form {
    let ft = Foot::new(b); let mut f = Form::default(); let lift = SNEAKER_LIFT; let far = ft.of(0.08, 0.0, 0.03); let r = far.length() + 0.3; let mid = Vec3::new(0.0, 0.03, 0.03); let _ = far;
    let (white, trim, gum, blue, lace) = (Vec4::new(0.62, 0.595, 0.545, 0.14), Vec4::new(0.50, 0.460, 0.395, 0.08), Vec4::new(0.30, 0.160, 0.074, 0.18), Vec4::new(0.105, 0.145, 0.20, 0.10), Vec4::new(0.80, 0.785, 0.74, 0.06));
    let plan = Plan::new(&[[-0.063, 0.002], [-0.049, 0.026], [-0.020, 0.039], [0.020, 0.0435], [0.060, 0.052], [0.100, 0.0595], [0.135, 0.0585], [0.165, 0.050], [0.190, 0.035], [0.208, 0.014], [0.215, -0.010], [0.209, -0.031], [0.192, -0.043], [0.165, -0.0485], [0.130, -0.048], [0.090, -0.0445], [0.050, -0.041], [0.010, -0.039], [-0.025, -0.034], [-0.050, -0.020]]);
    let last = Last { plan: plan.soft(), base: Curve::new(&[[-0.06, -0.004], [0.2, 0.0]]), top: Curve::new(&[[-0.06, 0.108], [0.020, 0.112], [0.045, 0.100], [0.060, 0.089], [0.080, 0.0755], [0.100, 0.0655], [0.130, 0.0555], [0.160, 0.0485], [0.190, 0.043], [0.215, 0.038]]), square: Curve::new(&[[0.0, 5.0], [0.06, 2.7], [0.12, 2.35], [0.20, 2.5]]), wide: 0.046, lean: 0.07 };
    let collar = Curve::new(&[[-0.066, 0.086], [-0.045, 0.076], [-0.015, 0.062], [0.012, 0.066], [0.035, 0.086], [0.050, 0.104]]);
    let skin = b.skin.clone(); let (l2, c2) = (last.clone(), collar.clone());
    // the upper with its padded collar
    let upper = Arc::new(memo(move |p: Vec3| { let (s, u, y) = ft.to(p); let c = c2.at(s); let q = Vec3::new(p.x.abs(), p.y, p.z); let d = mn(l2.d(s, u, y), skin.at(q) - 0.0050, 0.012).max(-0.004 - y); let d = d - 0.0035 * bell((y - c + 0.009) / 0.008); mx(d, (y - c) * 0.85, 0.009) }));
    let up = upper.clone(); f.fun(move |p| up(p), mid, r, 0.0, white);
    // overlays: toe cap, heel counter, the eyelet stay round the tongue; each stands 1.6 mm proud
    let (up, _pl) = (upper.clone(), plan.clone()); f.fun(move |p| { let (s, u, _) = ft.to(p); let d = up(p); edge(d - 0.0018, 0.158 - 0.9 * (u + 0.004).powi(2) * 9.0 - s, 0.0012) }, mid, r, 0.0, trim);
    let up = upper.clone(); f.fun(move |p| { let (s, _, y) = ft.to(p); edge(up(p) - 0.0018, s + 0.018 + (y - 0.02) * 0.45, 0.0012) }, mid, r, 0.0, blue);
    let up = upper.clone(); f.fun(move |p| { let (s, u, y) = ft.to(p); let u = u + 0.003; let w = 0.036 + 0.10 * (0.09 - s).max(0.0); let out = (u.abs() - w).max(s - 0.112 + 6.0 * u * u).max(0.034 - s + 0.35 * (y - 0.09)); let inn = -((u.abs() - 0.0165).max(s - 0.097 + 14.0 * u * u)); edge(up(p) - 0.0022, out.max(inn), 0.0014) }, mid, r, 0.0, trim);
    let up = upper.clone(); f.fun(move |p| { let (s, u, y) = ft.to(p); up(p).abs().max((s - 0.052 + 0.55 * (y - 0.05) - 5.0 * (y - 0.03).powi(2)).abs()).max(0.030 - u.abs()).max(y - 0.075) }, mid, r, 0.0, white).groove(0.0014, 0.0016);
    // the tongue: out of the opening and up the front of the ankle
    let (up, skin) = (upper.clone(), b.skin.clone()); f.fun(move |p| { let (s, u, y) = ft.to(p); let u = u + 0.003; let q = Vec3::new(p.x.abs(), p.y, p.z); let d = (skin.at(q) - 0.013).min(up(p) - 0.001); edge(d, (u.abs() - 0.021 - 0.05 * (y - 0.06).max(0.0)).max(0.016 - s).max(y - 0.116 + 14.0 * u * u).max(s - 0.10), 0.0035) }, mid, r, 0.003, white);
    // laces: plain bars over the opening
    for i in 0..5 { let s = 0.091 - 0.0125 * i as f32; let pts: Vec<[f32; 4]> = (0..9).map(|k| { let t = k as f32 / 4.0 - 1.0; let u = -0.003 + t * (0.0245 + 0.0008 * i as f32); let s = s + 0.0015 * t; let y = (0..240).map(|n| 0.150 - n as f32 * 0.0005).find(|y| upper(ft.of(s, u, *y)) < 0.0).unwrap_or(0.05); let q = ft.of(s, u, y + 0.0034 + 0.0016 * (1.0 - t * t) - 0.0042 * t.powi(8)); [q.x, q.y, q.z, 0.0034] }).collect(); f.path(&pts, 0.0006, lace); }
    // the sole: it rises a little at the toe and the heel, and carries a line all round
    let low = Curve::new(&[[-0.068, -lift + 0.006], [-0.050, -lift + 0.0015], [-0.030, -lift], [0.125, -lift], [0.170, -lift + 0.0035], [0.222, -lift + 0.013]]); let high = Curve::new(&[[-0.068, 0.013], [-0.030, 0.006], [0.050, 0.003], [0.120, 0.004], [0.175, 0.012], [0.222, 0.022]]);
    let (pl, lo2, hi2) = (plan.clone(), low.clone(), high.clone()); f.fun(move |p| { let (s, u, y) = ft.to(p); let (lo, hi) = (lo2.at(s), hi2.at(s)); let t = (y - lo) / (hi - lo); let d = pl.at(s, u) - 0.0052 + 0.0018 * (t * 2.0 - 1.0).powi(2); edge(d, (y - hi).max(lo - y), 0.0032) }, mid, r, 0.0015, gum);
    let (pl, lo2) = (plan.clone(), low.clone()); f.fun(move |p| { let (s, u, y) = ft.to(p); (pl.at(s, u) - 0.0052).abs().max((y - lo2.at(s) - 0.0095).abs()) }, mid, r, 0.0, gum).groove(0.0016, 0.0016);
    f.fit = Some((Vec3::new(-0.29, -lift - 0.008, -0.135), Vec3::new(0.29, 0.128, 0.185), 0.0016)); f
}
pub const BOOT_LIFT: f32 = 0.030;
/// Her ankle boots: a low block heel, a welt, a strap.
pub fn boots(b: &Body) -> Form {
    let ft = Foot::new(b); let mut f = Form::default(); let lift = BOOT_LIFT; let r = 0.55; let mid = Vec3::new(0.0, 0.03, 0.03);
    let (tan, dark, sole, metal) = (Vec4::new(0.165, 0.062, 0.025, 0.34), Vec4::new(0.095, 0.034, 0.015, 0.36), Vec4::new(0.060, 0.034, 0.022, 0.25), Vec4::new(0.50, 0.37, 0.18, 0.70));
    let plan = Plan::new(&[[-0.056, 0.005], [-0.044, 0.025], [-0.018, 0.0365], [0.020, 0.0410], [0.055, 0.0480], [0.090, 0.0565], [0.120, 0.0570], [0.150, 0.0485], [0.178, 0.0305], [0.200, 0.009], [0.211, -0.0095], [0.204, -0.0255], [0.182, -0.0370], [0.150, -0.0410], [0.120, -0.0400], [0.085, -0.0355], [0.050, -0.0305], [0.015, -0.030], [-0.020, -0.0255], [-0.043, -0.011]]);
    // the line on which the upper meets the sole: down to the ball, up to the heel
    let seat = Curve::new(&[[-0.060, 0.001], [0.000, -0.002], [0.030, -0.009], [0.065, -0.0185], [0.140, -0.020], [0.205, -0.015]]);
    let last = Last { plan: plan.soft(), base: seat.clone(), top: Curve::new(&[[-0.056, 0.080], [0.010, 0.098], [0.035, 0.100], [0.055, 0.0875], [0.075, 0.0735], [0.100, 0.0605], [0.130, 0.0490], [0.160, 0.0405], [0.211, 0.0310]]), square: Curve::new(&[[0.0, 3.2], [0.06, 2.6], [0.12, 2.9], [0.20, 2.7]]), wide: 0.034, lean: 0.10 };
    let (skin, l2, st2) = (b.skin.clone(), last.clone(), seat.clone()); let c = Vec3::new(0.0, 0.0, 0.0) + Vec3::new(b.at("left_foot").x - 0.001, 0.0, b.at("left_foot").z - 0.001); let top = 0.155;
    let upper = Arc::new(memo(move |p: Vec3| {
        let (s, u, y) = ft.to(p); let q = Vec3::new(p.x.abs(), p.y, p.z); let g = 0.0025 * step(0.09, top, y); let (rx, rz) = (0.0365 + g, 0.0460 + g); let (x, z) = ((q.x - c.x) / rx, (q.z - c.z) / rz); let l = x.hypot(z).max(1e-4); let tube = (l - 1.0) * l / (x / rx).hypot(z / rz).max(1e-3);
        let d = mn(l2.d(s, u, y), mx(tube, 0.045 - y, 0.02), 0.030); let d = mn(d, skin.at(q) - 0.0045, 0.014).max(st2.at(s) - 0.002 - y);
        // two soft creases where the foot bends
        let w = bell(u / 0.034) * step(0.0, 0.03, s); let d = d + w * (0.0030 * bell((y - 0.092 + 0.25 * u.abs()) / 0.0075) - 0.0022 * bell((y - 0.106 + 0.25 * u.abs()) / 0.0075) + 0.0022 * bell((y - 0.119 + 0.3 * u.abs()) / 0.007));
        edge(d, y - top - 0.10 * (c.z - q.z), 0.0028)
    }));
    let up = upper.clone(); f.fun(move |p| up(p), mid, r, 0.0, tan);
    // the back stay, a toe seam, the rolled top
    let up = upper.clone(); f.fun(move |p| { let (s, u, _) = ft.to(p); edge(up(p) - 0.0014, ((u - 0.003).abs() - 0.0095).max(s + 0.02), 0.0012) }, mid, r, 0.0, dark);
    let up = upper.clone(); f.fun(move |p| { let (s, u, y) = ft.to(p); up(p).abs().max((s - 0.118 + 7.0 * (u - 0.006).powi(2)).abs()).max(-y - 0.03) }, mid, r, 0.0, tan).groove(0.0016, 0.0018);
    let up = upper.clone(); f.fun(move |p| { let y = p.y - 0.10 * (c.z - p.z); edge(up(p) - 0.0018, (y - top - 0.0008).max(top - 0.011 - y), 0.0022) }, mid, r, 0.0, dark);
    // the strap round the ankle with a buckle on the outside
    let band = move |p: Vec3| { let (s, _, y) = ft.to(p); y - 0.083 - 0.22 * (s + 0.01) }; let up = upper.clone(); f.fun(move |p| edge(up(p) - 0.0034, band(p).abs() - 0.0085, 0.0018), mid, r, 0.0015, dark);
    let up = upper.clone(); f.fun(move |p| { let (s, u, _) = ft.to(p); let (a, v) = (s - 0.006, band(p)); let ring = (a.abs() - 0.0105).max(v.abs() - 0.0125); let hole = (a.abs() - 0.0065).max(v.abs() - 0.0085); let bar = (a.abs() - 0.0014).max(v.abs() - 0.0100); edge((up(p) - 0.0066).max(-(up(p) - 0.0015)), ring.max(-hole).min(bar).max(-u), 0.0012) }, mid, r, 0.0, metal);
    // the sole and the heel
    let (pl, st) = (plan.clone(), seat.clone()); f.fun(move |p| { let (s, u, y) = ft.to(p); let hi = st.at(s) + 0.0015; let lo = hi - 0.0085; let lo = lo.max(-lift + 0.012 * step(0.14, 0.215, s).powi(2)); edge(pl.at(s, u) - 0.0036, (y - hi).max(lo - y), 0.0018) }, mid, r, 0.0, sole);
    let (pl, st) = (plan.clone(), seat.clone()); f.fun(move |p| { let (s, u, y) = ft.to(p); let hi = st.at(s) - 0.004; let t = (hi - y).max(0.0); edge(pl.at(s, u) - 0.0030 + 0.10 * t, (y - hi).max(-lift - y).max(s - 0.004 + 0.12 * t), 0.0018) }, mid, r, 0.0, sole);
    f.fit = Some((Vec3::new(-0.27, -lift - 0.008, -0.125), Vec3::new(0.27, 0.172, 0.170), 0.0016)); f
}

// ---- trousers -----------------------------------------------------------------------------------------------------
const N: usize = 64;
type Row = [f32; N];
/// Cloth drawn round a limb: at every height the tightest outline without a hollow, held as its reach in 64 directions.
/// Direction 0 is +x (outward on her left leg), a quarter turn is +z (front).
#[derive(Clone)]
struct Wrap { y0: f32, dy: f32, rows: Vec<Row>, dir: [Vec2; N] }
impl Wrap {
    fn new(g: &Grid, y0: f32, y1: f32, leg: bool) -> Wrap {
        let dy = 0.010; let dir: [Vec2; N] = std::array::from_fn(|i| Vec2::from_angle(i as f32 / N as f32 * TAU)); let n = ((y1 - y0) / dy).ceil() as usize + 1; let x0 = if leg { 0.002 } else { -0.27 };
        let rows = (0..n).map(|k| { let y = y0 + k as f32 * dy; let mut r = [-1.0f32; N]; let mut x = x0; while x < 0.27 { let mut z = -0.20; while z < 0.24 { let d = g.at(Vec3::new(x, y, z)).min(g.at(Vec3::new(-x, y, z))); if d < 0.0 { for i in 0..N { r[i] = r[i].max(dir[i].dot(Vec2::new(x, z)) - d); } } z += 0.004; } x += 0.004; } r }).collect();
        Wrap { y0, dy, rows, dir }
    }
    fn y(&self, k: usize) -> f32 { self.y0 + k as f32 * self.dy }
    fn ease(mut self, f: impl Fn(f32, Vec2) -> f32) -> Wrap { for k in 0..self.rows.len() { for i in 0..N { self.rows[k][i] += f(self.y(k), self.dir[i]); } } self }
    /// Over a tube of ellipses too: keys [y, centre x, centre z, half width, half depth].
    fn tube(mut self, k: &[[f32; 5]]) -> Wrap {
        let c: [Curve; 4] = std::array::from_fn(|j| Curve::new(&k.iter().map(|q| [q[0], q[j + 1]]).collect::<Vec<_>>()));
        for n in 0..self.rows.len() { let y = self.y(n); if y > k[k.len() - 1][0] { break; } let v: [f32; 4] = std::array::from_fn(|j| c[j].at(y)); for i in 0..N { let d = self.dir[i]; self.rows[n][i] = self.rows[n][i].max(d.x * v[0] + d.y * v[1] + (d.x * v[2]).hypot(d.y * v[3])); } } self
    }
    /// Below `y` the outline there goes on downward, so that the foot does not count.
    fn drop(mut self, y: f32) -> Wrap { let k = ((y - self.y0) / self.dy).round() as usize; for i in 0..k { self.rows[i] = self.rows[k]; } self }
    /// This cloth above, `o` below, passing from one to the other between `y0` and `y1`.
    fn below(mut self, o: &Wrap, y0: f32, y1: f32) -> Wrap { for k in 0..self.rows.len() { let t = step(y0, y1, self.y(k)); for i in 0..N { self.rows[k][i] = o.rows[k][i] + (self.rows[k][i] - o.rows[k][i]) * t; } } self }
    /// On the inside of the leg as `o`: a chord from the crotch down would run through the other leg.
    fn inside(mut self, o: &Wrap) -> Wrap { for k in 0..self.rows.len() { for i in 0..N { let t = step(-0.35, 0.90, -self.dir[i].x); self.rows[k][i] += (o.rows[k][i] - self.rows[k][i]) * t; } } self }
    /// Never closer than `least` to what `o` wraps.
    fn over(mut self, o: &Wrap, least: f32) -> Wrap { for (a, b) in self.rows.iter_mut().zip(&o.rows) { for i in 0..N { a[i] = a[i].max(b[i] + least); } } self }
    /// Cloth spans from one swelling to the next, up to `reach` metres apart.
    fn span(mut self, reach: f32) -> Wrap {
        let o = self.rows.clone(); let m = (reach / self.dy) as usize; let n = o.len();
        for i in 0..N { for k in 0..n { let mut best = o[k][i]; for a in k.saturating_sub(m)..k { for b in k + 1..(a + m + 1).min(n) { best = best.max(o[a][i] + (o[b][i] - o[a][i]) * (k - a) as f32 / (b - a) as f32); } } self.rows[k][i] = best; } } self
    }
    fn smooth(mut self, times: usize) -> Wrap {
        for _ in 0..times { let o = self.rows.clone(); let n = o.len(); for k in 0..n { for i in 0..N { let v = |k: usize| 0.25 * o[k][(i + N - 1) % N] + 0.5 * o[k][i] + 0.25 * o[k][(i + 1) % N]; self.rows[k][i] = if k == 0 || k == n - 1 { o[k][i] } else { 0.25 * v(k - 1) + 0.5 * v(k) + 0.25 * v(k + 1) }; } } } self
    }
    fn d(&self, p: Vec3) -> f32 {
        let t = ((p.y - self.y0) / self.dy).clamp(0.0, self.rows.len() as f32 - 1.001); let k = t as usize; let t = t.fract(); let (a, b) = (&self.rows[k], &self.rows[k + 1]); let q = Vec2::new(p.x, p.z);
        let g: Row = std::array::from_fn(|i| self.dir[i].x * q.x + self.dir[i].y * q.y - a[i] - (b[i] - a[i]) * t); let mut i = 0; for j in 1..N { if g[j] > g[i] { i = j; } }
        let (l, r) = (g[(i + N - 1) % N], g[(i + 1) % N]); let c = 2.0 * g[i] - l - r; if c > 1e-7 { g[i] + (l - r).powi(2) / (8.0 * c) } else { g[i] }
    }
}
/// A soft fold on a leg: from (turn, height) to (turn, height), turns in degrees (0 outside, 90 front, 180 inside, -90
/// back), how high it stands, how broad, and on which leg (1 her or his left, -1 right, 0 both).
type Fold = [f32; 7];
/// Near its top edge a garment stands no farther off the skin than `gap`.
fn snug(d: f32, body: &Grid, p: Vec3, top: f32, gap: f32) -> f32 { if p.y < top - 0.20 { return d; } mx(d, body.at(p) - gap - 0.05 * step(top - 0.025, top - 0.20, p.y), 0.006) }
/// A pair of trousers as a distance; `d` is its cloth, asked for through `Cut`.
struct Pants { hip: Wrap, leg: Wrap, crotch: Vec2, ridge: Vec<Fold>, top: f32, cx: Curve, cz: Curve, hem: [f32; 4], cuff: Option<[f32; 5]>, body: Arc<Grid>, snug: f32 } // cuff: centre x and z, half width and depth, and the height above which it lets go
impl Pants {
    fn turn(&self, p: Vec3) -> f32 { (p.z - self.cz.at(p.y)).atan2(p.x.abs() - self.cx.at(p.y)) }
    /// How far the folds lift the cloth here.
    fn folds(&self, p: Vec3) -> f32 {
        let a = self.turn(p); let r = 0.072; let mut h = 0.0;
        for f in &self.ridge {
            if f[6] * p.x < 0.0 || p.y > f[1].max(f[3]) + 0.09 || p.y < f[1].min(f[3]) - 0.09 { continue; }
            let (a0, a1) = (f[0].to_radians(), f[2].to_radians()); let m = (a0 + a1) * 0.5; let a = m + (a - m + PI).rem_euclid(TAU) - PI; let (o, e) = (Vec2::new(a0 * r, f[1]), Vec2::new((a1 - a0) * r, f[3] - f[1])); let v = Vec2::new(a * r, p.y) - o;
            let t = (v.dot(e) / e.length_squared()).clamp(0.0, 1.0); let d = v - e * t; let q = d.length() / f[5] * if d.y < 0.0 { 1.25 } else { 0.9 }; h += f[4] * (bell(q) - 0.45 * bell((q - 1.7) / 0.9)) * { let w = 4.0 * t * (1.0 - t); 0.12 + 0.88 * w * w * (3.0 - 2.0 * w) };
        }
        h
    }
    /// The height of the hem here: higher in front, where it rests on the shoe.
    fn hem_at(&self, z: f32) -> f32 { let [z0, y0, z1, y1] = self.hem; y0 + (y1 - y0) * step(z0, z1, z) }
    fn skin(&self, p: Vec3) -> f32 {
        let q = Vec3::new(p.x.abs(), p.y, p.z); let arch = self.crotch.y + 3.0 * (p.z - self.crotch.x).powi(2);
        let over = step(-0.022, 0.026, p.y - arch); if over >= 1.0 { return self.hip.d(p); } // the legs come together in the standing pose by about 68 mm a metre below the hip: a slit is kept for that
        let mut leg = mx(self.leg.d(q), 0.068 * (self.crotch.y + 0.155 - p.y) + 0.0035 - q.x - 0.05 * step(self.crotch.y - 0.012, self.crotch.y + 0.030, p.y), 0.004);
        if let Some([x, z, rx, rz, y]) = self.cuff && p.y < y + 0.08 { let g = 0.38 * (p.y - y).max(0.0); let (rx, rz) = (rx + g, rz + g); let e = Vec2::new((q.x - x) / rx, (q.z - z) / rz); let l = e.length().max(1e-4); leg = mx(leg, (l - 1.0) * l / (e.x / rx).hypot(e.y / rz).max(1e-3), 0.008); }
        if over <= 0.0 { leg } else { leg + (self.hip.d(p) - leg) * over }
    }
    fn shape(&self, p: Vec3) -> f32 { let d = snug(self.skin(p), &self.body, p, self.top, self.snug); if d > 0.03 || d < -0.03 { d } else { d - self.folds(p) } }
}
/// A pair of trousers ready to be laid out: `d` remembers its last answer.
struct Cut { p: Arc<Pants>, m: Box<dyn Fn(Vec3) -> f32 + Send + Sync> }
impl std::ops::Deref for Cut { type Target = Pants; fn deref(&self) -> &Pants { &self.p } }
impl Cut { fn new(p: Pants) -> Arc<Cut> { let p = Arc::new(p); let q = p.clone(); Arc::new(Cut { p, m: Box::new(memo(move |v| q.shape(v))) }) } fn d(&self, v: Vec3) -> f32 { (self.m)(v) } }
fn whole(p: &Arc<Cut>, f: &mut Form, col: Vec4, thick: f32) -> (Vec3, f32) {
    let c = Vec3::new(0.0, 0.5, 0.0); let q = p.clone();
    f.fun(move |v| { let d = q.d(v); let h = q.hem_at(v.z); let d = d - thick * step(h + 0.031, h + 0.028, v.y); edge(d, (v.y - q.top).max((h - v.y) * 0.95), 0.0025) }, c, 2.0, 0.0, col); (c, 2.0)
}
/// The cut of his jeans: the belt lies on it as well.
const JEANS_TOP: f32 = 1.026;
fn jeans_cut(b: &Body) -> Arc<Cut> {
    let top = JEANS_TOP;
    let hip = Wrap::new(&b.soft, 0.74, 1.08, false).ease(|y, _| 0.0050 + 0.005 * step(1.00, 0.90, y)).span(0.08).smooth(4);
    let bare = Wrap::new(&b.skin, 0.0, 0.93, true).drop(0.14); let eased = bare.clone().ease(|y, d| 0.009 - 0.004 * (-d.x).max(0.0) * step(0.62, 0.74, y)).tube(&[[0.0, 0.178, -0.049, 0.061, 0.074], [0.15, 0.175, -0.050, 0.061, 0.071], [0.30, 0.164, -0.044, 0.065, 0.073], [0.50, 0.136, -0.004, 0.073, 0.078], [0.66, 0.120, 0.010, 0.080, 0.092]]); let leg = eased.clone().span(0.30).inside(&eased).smooth(14).over(&bare, 0.006).smooth(2);
    let p = Cut::new(Pants { hip, leg, crotch: Vec2::new(0.010, 0.776), top, cx: Curve::new(&[[0.0, 0.178], [0.30, 0.164], [0.50, 0.136], [0.93, 0.095]]), cz: Curve::new(&[[0.0, -0.040], [0.30, -0.044], [0.50, -0.004], [0.93, 0.010]]), hem: [-0.10, 0.024, 0.015, 0.082], cuff: None, body: b.skin.clone(), snug: 0.0068, ridge: vec![
        // the break over the shoe
        [10.0, 0.150, 150.0, 0.108, 0.0085, 0.014, 1.0], [30.0, 0.118, 172.0, 0.158, 0.0080, 0.014, -1.0], [40.0, 0.196, 170.0, 0.176, 0.0060, 0.015, 1.0], [5.0, 0.172, 128.0, 0.206, 0.0060, 0.015, -1.0], [-150.0, 0.120, -40.0, 0.092, 0.0050, 0.016, 1.0], [-140.0, 0.090, -30.0, 0.122, 0.0050, 0.016, -1.0], [-20.0, 0.262, 70.0, 0.228, 0.0040, 0.018, 1.0], [110.0, 0.236, 190.0, 0.268, 0.0040, 0.018, -1.0],
        // the hollow of the knee, and a pull beside the kneecap
        [-165.0, 0.505, -60.0, 0.470, 0.0055, 0.016, 1.0], [-130.0, 0.462, -20.0, 0.500, 0.0055, 0.016, -1.0], [-140.0, 0.432, -30.0, 0.452, 0.0040, 0.016, 1.0], [-165.0, 0.440, -70.0, 0.420, 0.0040, 0.016, -1.0], [20.0, 0.560, 75.0, 0.528, 0.0030, 0.018, 0.0], [100.0, 0.436, 165.0, 0.462, 0.0030, 0.018, 0.0],
        // what the crotch and the seat pull along
        [138.0, 0.800, 62.0, 0.866, 0.0018, 0.012, 0.0], [148.0, 0.752, 60.0, 0.800, 0.0026, 0.013, 1.0], [148.0, 0.744, 72.0, 0.784, 0.0026, 0.013, -1.0], [165.0, 0.705, 95.0, 0.672, 0.0024, 0.016, 0.0], [-150.0, 0.748, -70.0, 0.786, 0.0034, 0.015, 0.0], [-160.0, 0.712, -90.0, 0.700, 0.0024, 0.015, 0.0] ] });
    p
}
/// His straight jeans; `belt` goes with them.
pub fn jeans(b: &Body) -> Form {
    let (cloth, seam) = (Vec4::new(0.044, 0.064, 0.094, 0.06), Vec4::new(0.028, 0.040, 0.060, 0.05)); let mut f = Form::default(); let top = JEANS_TOP; let p = jeans_cut(b);
    let (c, r) = whole(&p, &mut f, cloth, 0.0022);
    // side seam, seat seam and fly
    let q = p.clone(); f.fun(move |v| { let a = q.turn(v); (if v.x.abs() < 0.05 { 1.0 } else { a.abs() * 0.07 }).max(v.y - 0.985) }, c, r, 0.0, cloth).groove(0.0018, 0.0031);
    let q = p.clone(); f.fun(move |v| v.x.abs().max(q.crotch.y - v.y).max(v.y - 0.99), c, r, 0.0, cloth).groove(0.0022, 0.0031);
    f.fun(|v| { let e = Vec2::new(v.x - 0.034 * (1.0 - step(0.905, 0.862, v.y)), 0.0); e.x.abs().max(0.866 - v.y).max(v.y - 0.99).max(-v.z) }, c, r, 0.0, cloth).groove(0.0016, 0.0031);
    // front pockets: the cloth steps down behind a curved edge; back pockets and yoke stand proud
    let q = p.clone(); f.fun(move |v| { let e = Vec2::new((v.x.abs() - 0.172) / 0.078, (v.y - 0.995) / 0.088).length(); (0.003 - (e - 1.0) * 0.080).max(-v.z).max((q.d(v) + 0.0035).min(0.0).abs()) .max(q.turn(v) * -0.07 + 0.004) }, c, r, 0.0, seam).groove(0.0, 0.001);
    let q = p.clone(); f.fun(move |v| { let e = Vec2::new((v.x.abs() - 0.172) / 0.078, (v.y - 0.995) / 0.088).length(); let lip = (e - 1.0) * 0.082; edge(q.d(v) - 0.0022, (lip - 0.012).max(-lip).max(-v.z).max(v.y - 0.992).max(0.012 - q.turn(v) * 0.07), 0.0016) }, c, r, 0.0025, cloth);
    let q = p.clone(); f.fun(move |v| { let (x, y) = (v.x.abs() - 0.083 - 0.10 * (v.y - 0.88), v.y - 0.888); let e = (x.abs() - 0.056 - 0.06 * y).max(y - 0.052).max(-y - 0.060 + 0.35 * x.abs()); edge(q.d(v) - 0.0024, e.max(v.z), 0.0016) }, c, r, 0.002, cloth);
    let q = p.clone(); f.fun(move |v| { let e = (v.y - 0.953 - 0.16 * (v.x.abs() - 0.08)).abs(); e.max(v.z).max(q.turn(v) * 0.07) }, c, r, 0.0, cloth).groove(0.0018, 0.0031);
    // hem stitch
    let q = p.clone(); f.fun(move |v| (v.y - q.hem_at(v.z) - 0.030).abs(), c, r, 0.0, cloth).groove(0.0014, 0.0031);
    // waistband
    let q = p.clone(); f.fun(move |v| edge(q.d(v) - 0.0022, (v.y - top - 0.0005).max(top - 0.041 - v.y), 0.0020), c, r, 0.002, cloth);
    // the hem is hollow round the shoe
    let q = p.clone(); f.fun(move |v| { let h = q.hem_at(v.z); mx(q.d(v) + 0.0042, v.y - h - 0.028, 0.006) }, c, r, 0.002, seam).cut();
    f.fit = Some((Vec3::new(-0.262, 0.010, -0.165), Vec3::new(0.262, top + 0.012, 0.185), 0.0023)); f
}
/// The belt of the jeans with its loops and buckle, on finer cells.
pub fn belt(b: &Body) -> Form {
    let (cloth, hide, metal) = (Vec4::new(0.044, 0.064, 0.094, 0.06), Vec4::new(0.070, 0.034, 0.020, 0.32), Vec4::new(0.20, 0.195, 0.185, 0.70)); let mut f = Form::default(); let top = JEANS_TOP; let p = jeans_cut(b); let (c, r) = (Vec3::new(0.0, 0.5, 0.0), 2.0);
    let q = p.clone(); f.fun(move |v| edge((q.d(v) - 0.0052).max(-0.002 - q.d(v)), (v.y - top + 0.020).abs() - 0.0155, 0.0022), c, r, 0.0, hide);
    let q = p.clone(); f.fun(move |v| { let a = v.z.atan2(v.x.abs()).to_degrees(); let e = [58.0f32, -8.0, -58.0].iter().map(|k| ((a - k).to_radians() * 0.15).abs()).fold(f32::MAX, f32::min); edge((q.d(v) - 0.0078).max(-0.002 - q.d(v)), (e - 0.0055).max((v.y - top + 0.019).abs() - 0.0215), 0.0018) }, c, r, 0.0, cloth);
    let q = p.clone(); f.fun(move |v| { let (x, y) = (v.x.abs(), (v.y - top + 0.020).abs()); let o = edge(x - 0.0235, y - 0.0185, 0.005); let i = edge(x - 0.0170, y - 0.0120, 0.003); let pin = (y - 0.0018).max(v.x - 0.020).max(-v.x - 0.016); edge((q.d(v) - 0.0095).max(0.003 - q.d(v)), o.max(-i).min(pin).max(-v.z), 0.0014) }, c, r, 0.0, metal);
    f.fit = Some((Vec3::new(-0.205, top - 0.050, -0.145), Vec3::new(0.205, top + 0.008, 0.175), 0.0015)); f
}
/// Her slim, high-waisted trousers; they tuck into the boots.
pub fn slims(b: &Body) -> Form {
    let (cloth, seam, metal) = (Vec4::new(0.056, 0.048, 0.044, 0.07), Vec4::new(0.080, 0.068, 0.062, 0.06), Vec4::new(0.50, 0.37, 0.18, 0.70)); let mut f = Form::default(); let top = 1.052;
    let hip = Wrap::new(&b.soft, 0.70, 1.10, false).ease(|y, _| 0.0065 + 0.001 * step(1.00, 0.90, y)).span(0.08).smooth(4);
    let bare = Wrap::new(&b.skin, 0.07, 0.89, true).drop(0.14); let eased = bare.clone().ease(|y, d| 0.0065 - 0.0020 * (-d.x).max(0.0) * step(0.62, 0.74, y) - 0.0010 * step(0.26, 0.16, y)); let leg = eased.clone().span(0.34).below(&eased, 0.20, 0.36).inside(&eased).smooth(14).over(&bare, 0.0045).smooth(2);
    let p = Cut::new(Pants { hip, leg, crotch: Vec2::new(0.008, 0.758), top, cx: Curve::new(&[[0.0, 0.170], [0.30, 0.152], [0.50, 0.119], [0.89, 0.090]]), cz: Curve::new(&[[0.0, -0.052], [0.30, -0.048], [0.50, -0.002], [0.89, 0.006]]), hem: [-0.10, 0.10, 0.0, 0.10], cuff: Some([b.at("left_foot").x - 0.001, b.at("left_foot").z - 0.002, 0.0325, 0.0415, 0.150]), body: b.skin.clone(), snug: 0.0095, ridge: vec![
        [20.0, 0.205, 160.0, 0.176, 0.0045, 0.012, 1.0], [15.0, 0.178, 155.0, 0.206, 0.0045, 0.012, -1.0], [-160.0, 0.196, -30.0, 0.180, 0.0035, 0.012, 0.0], [40.0, 0.232, 170.0, 0.246, 0.0030, 0.014, 1.0], [10.0, 0.250, 130.0, 0.232, 0.0030, 0.014, -1.0],
        [-165.0, 0.475, -60.0, 0.448, 0.0040, 0.013, 1.0], [-130.0, 0.444, -20.0, 0.474, 0.0040, 0.013, -1.0], [138.0, 0.776, 66.0, 0.840, 0.0010, 0.011, 0.0], [150.0, 0.732, 75.0, 0.772, 0.0018, 0.011, 1.0], [150.0, 0.724, 82.0, 0.756, 0.0018, 0.011, -1.0], [-150.0, 0.728, -75.0, 0.760, 0.0018, 0.013, 0.0] ] });
    let (c, r) = whole(&p, &mut f, cloth, 0.0);
    let q = p.clone(); f.fun(move |v| { let a = q.turn(v); (if v.x.abs() < 0.05 { 1.0 } else { a.abs() * 0.07 }).max(v.y - 1.01) }, c, r, 0.0, cloth).groove(0.0016, 0.0031);
    let q = p.clone(); f.fun(move |v| v.x.abs().max(q.crotch.y - v.y).max(v.y - 1.01), c, r, 0.0, cloth).groove(0.0020, 0.0031);
    f.fun(|v| { let x = v.x - 0.030 * (1.0 - step(0.890, 0.850, v.y)); x.abs().max(0.854 - v.y).max(v.y - 1.01).max(-v.z) }, c, r, 0.0, cloth).groove(0.0014, 0.0031);
    // slanted pocket welts, a pleat below the band on either side, the waistband with its button
    f.fun(|v| (v.x.abs() - 0.122 - 0.38 * (0.995 - v.y)).abs().max(0.892 - v.y).max(v.y - 1.01).max(-v.z), c, r, 0.0, cloth).groove(0.0026, 0.0034);
    f.fun(|v| (v.x.abs() - 0.070 - 0.02 * (1.0 - v.y)).abs().max(0.90 - v.y).max(v.y - 1.01).max(-v.z), c, r, 0.0, cloth).groove(0.0024, 0.0040);
    let q = p.clone(); f.fun(move |v| edge(q.d(v) - 0.0026, (v.y - top - 0.0005).max(top - 0.046 - v.y), 0.0020), c, r, 0.002, cloth);
    f.fun(move |v| (v.x - 0.016).abs().max(-v.z).max(top - 0.046 - v.y), c, r, 0.0, cloth).groove(0.0016, 0.0031);
    let _ = (seam, metal);
    f.fit = Some((Vec3::new(-0.250, 0.090, -0.155), Vec3::new(0.250, top + 0.012, 0.175), 0.0023)); f
}

/// The brass button on the band of her trousers or her skirt, on finer cells.
pub fn button(b: &Body) -> Form {
    let brass = Vec4::new(0.40, 0.29, 0.135, 0.70); let mut f = Form::default(); let (x, y) = (0.001, 1.052 - 0.023); let z = (0..400).map(|i| 0.25 - i as f32 * 0.0005).find(|z| b.skin.at(Vec3::new(x, y, *z)) < 0.0122).unwrap_or(0.14);
    f.ell([x, y, z], [0.0098, 0.0098, 0.0036], 0.0, brass).mid(); f.fun(move |p| ((p.x - x).hypot(p.y - y) - 0.0068).abs(), Vec3::new(x, y, z), 0.05, 0.0, brass).groove(0.0009, 0.0012);
    f.fit = Some((Vec3::new(x - 0.014, y - 0.014, z - 0.010), Vec3::new(x + 0.014, y + 0.014, z + 0.010), 0.0008)); f
}
/// Her knee-length skirt, instead of the trousers: a fitted yoke and soft flutes that open toward the hem.
pub fn skirt(b: &Body) -> Form {
    let (cloth, seam, metal) = (Vec4::new(0.078, 0.066, 0.060, 0.07), Vec4::new(0.040, 0.034, 0.031, 0.05), Vec4::new(0.50, 0.37, 0.18, 0.70)); let mut f = Form::default(); let (top, hem) = (1.052, 0.445); let (c, r) = (Vec3::new(0.0, 0.7, 0.0), 2.0);
    let bare = Wrap::new(&b.skin, 0.42, 1.10, false); let w = bare.clone().ease(|y, _| 0.0050 + 0.006 * step(1.00, 0.88, y)).tube(&[[0.42, 0.0, 0.006, 0.248, 0.168], [0.60, 0.0, 0.006, 0.226, 0.148], [0.76, 0.0, 0.006, 0.200, 0.120]]).span(0.45).smooth(10).over(&bare, 0.0045).smooth(2); let w = Arc::new(w); let near = b.skin.clone();
    let q = w.clone(); let main = Arc::new(memo(move |p: Vec3| {
        let a = p.z.atan2(p.x); let t = step(0.93, hem, p.y); let wave = (a * 9.0 + 0.7 * (a * 2.0 + 0.6).sin() + 0.4 * (a * 5.0).cos()).sin(); let big = 0.75 + 0.25 * (a * 3.0 + 1.1).sin(); snug(q.d(p), &near, p, top, 0.0095) - 0.0165 * t * big * (wave - 0.25 * wave * wave)
    }));
    let line = move |p: Vec3| hem + 0.004 * (p.z.atan2(p.x) * 3.0).sin();
    let m = main.clone(); f.fun(move |p| { let h = line(p); edge((m(p) - 0.0013 * step(h + 0.027, h + 0.024, p.y)) * 0.9, (p.y - top).max(h - p.y), 0.0025) }, c, r, 0.0, cloth);
    let m = main.clone(); f.fun(move |p| m(p).abs().max((p.y - line(p) - 0.026).abs()), c, r, 0.0, cloth).groove(0.0014, 0.0031);
    f.fun(|p| ((p.z.atan2(p.x.abs())).abs() * 0.15).max(0.80 - p.y).max(p.y - 1.01), c, r, 0.0, cloth).groove(0.0016, 0.0031);
    let q = main.clone(); f.fun(move |v| edge(q(v) - 0.0026, (v.y - top - 0.0005).max(top - 0.046 - v.y), 0.0020), c, r, 0.002, cloth);
    let _ = metal;
    let m = main.clone(); f.fun(move |p| mx((m(p) + 0.0085) * 0.9, p.y - 0.66, 0.02), c, r, 0.002, seam).cut();
    f.fit = Some((Vec3::new(-0.285, hem - 0.02, -0.205), Vec3::new(0.285, top + 0.012, 0.215), 0.0026)); f
}

fn mesh_of(f: &Form) -> Vec<Vec3> { let (lo, hi, cell) = f.fit.unwrap(); skin_of(f, lo, hi, cell).v }
/// The forms as meshes on the standing figure; a form with a `fit` is meshed in its own box, on its own cells.
pub fn dressed(p: &Person, wear: &[Form]) -> Vec<Mesh> {
    let (lo, hi) = p.rest.v.iter().fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    wear.iter().map(|f| { let (lo, hi, cell) = f.fit.unwrap_or((lo - 0.05, hi + 0.05, 0.0045)); skin_of(f, lo, hi, cell).posed(&p.rig) }).collect()
}
/// `wear OUT.png [legs|shoes|side of ...]`: the figures from the waist down, or the shoes close up.
pub fn draw(out: &str, a: &[String]) {
    let what = a.first().map_or("legs", String::as_str); let who = a.get(1).map_or("both", String::as_str); let sun = Vec3::new(-0.55, 0.75, 0.75); let mut t = vec![]; let (mut w, mut h, mut cols) = (330, 760, 8);
    for n in ["woman", "man"] {
        if who != "both" && who != n { continue; } let p = person(n); let man = n == "man"; let lift = if man { SNEAKER_LIFT } else { BOOT_LIFT };
        let forms = if man { vec![sneakers(&p.body), jeans(&p.body), belt(&p.body)] } else { vec![boots(&p.body), if a.iter().any(|x| x == "skirt") { skirt(&p.body) } else { slims(&p.body) }, button(&p.body)] }; let forms = if what == "bareshoes" { forms[..1].to_vec() } else { forms };
        let mut mesh = dressed(&p, &forms); mesh.push(Mesh::load(&body_file(&format!("{n}.bin"))));
        let mut fl = Form::default(); fl.cbox([0.0, -lift - 0.02, 0.0], [1.4, 0.02, 1.4], 0.004, [0.0; 3], 0.0, Vec4::new(0.40, 0.42, 0.44, 0.05)).mid(); mesh.push(skin_of(&fl, Vec3::new(-1.45, -lift - 0.06, -1.45), Vec3::new(1.45, -lift + 0.03, 1.45), 0.02));
        let s = Scene { mesh, form: None }; let mut add = |at: Vec3, tall: f32, yaw: f32, elev: f32, w: usize, h: usize| t.push(s.shot(&Shot { at, tall, yaw, elev, w, h, sun }));
        if what == "check" { // how far the skin lies inside (mm; more than 0 shows), and how far the waist stands off it
            for (k, f) in forms.iter().enumerate() { let (lo, hi, _) = f.fit.unwrap(); let (y0, y1) = if k == 0 { (-1.0, 0.06) } else { (0.17, hi.y - 0.02) }; let mut worst = (-1.0f32, Vec3::ZERO); for v in &p.rest.v { if v.y > y0 && v.y < y1 && v.x.abs() < hi.x && v.y > lo.y { let d = f.d(*v); if d > worst.0 { worst = (d, *v); } } }
                let far = mesh_of(f).iter().filter(|v| v.y > hi.y - 0.030).map(|v| p.body.skin.at(*v)).fold(0.0, f32::max); println!("{n} form {k}: skin at {:.1} mm at {}, top edge up to {:.1} mm off, lowest {:.1} mm", worst.0 * 1000.0, worst.1, far * 1000.0, mesh_of(f).iter().map(|v| v.y).fold(1.0, f32::min) * 1000.0); }
            let m = dressed(&p, &forms); println!("{n} standing: sole from {:.1} mm", m[0].v.iter().map(|v| v.y).fold(1.0, f32::min) * 1000.0);
            for y in [0.74, 0.72, 0.70, 0.66, 0.60, 0.50] { let g = m[1].v.iter().filter(|v| (v.y - y).abs() < 0.004).map(|v| v.x.abs()).fold(1.0, f32::min); print!(" gap at {y}: {:.1} mm", g * 2000.0); } println!();
            continue;
        }
        match what {
            "shoes" | "bareshoes" => { (w, h, cols) = (520, 420, if who == "both" { 5 } else { 3 }); let c = Vec3::new(0.0, 0.055, 0.03); add(c, 0.32, 0.0, 12.0, w, h); add(c + Vec3::X * 0.13, 0.27, 38.0, 14.0, w, h); add(c + Vec3::X * 0.13, 0.27, 90.0, 4.0, w, h); add(c, 0.36, 0.0, 62.0, w, h); add(c, 0.32, 205.0, 10.0, w, h); if who != "both" { add(c - Vec3::X * 0.13, 0.27, -90.0, 6.0, w, h); } }
            "waist" => { (w, h, cols) = (560, 520, 4); let c = Vec3::new(0.0, if man { 0.90 } else { 0.91 }, 0.0); for yaw in [0.0, 40.0, 90.0, 180.0] { add(c, 0.46, yaw, 4.0, w, h); } }
            _ => { (w, h) = (330, 660); if who != "both" { cols = 4; (w, h) = (480, 960); } for yaw in [0.0, 35.0, 90.0, 180.0] { add(Vec3::new(0.0, 0.53, 0.02), 1.22, yaw, 4.0, w, h); } }
        }
    }
    if t.is_empty() { return; } sheet(out, cols, w, h, &t);
}
/// bake DIR: every piece, standing, as a plain dump.
pub fn bake(dir: &str) {
    for n in ["woman", "man"] { let p = person(n); let b = &p.body; let man = n == "man";
        let all: Vec<(&str, Form)> = if man { vec![("sneakers", sneakers(b)), ("jeans", jeans(b)), ("belt", belt(b))] } else { vec![("boots", boots(b)), ("slims", slims(b)), ("button", button(b)), ("skirt", skirt(b))] };
        for (name, f) in all { let m = dressed(&p, &[f]).remove(0); eprintln!("{n} {name}: {} triangles", m.t.len()); m.save(&format!("{dir}/{n}-{name}.raw")); } }
}
