//! Soft-blended primitives: a form is a list of them, and its surface is where the blended distance is nought.
use glam::{Quat, Vec3, Vec4};
#[derive(Clone, Copy, PartialEq)]
pub enum Op { Add, Cut, Groove, Paint }
#[derive(Clone)]
pub enum Shape {
    Ell { c: Vec3, r: Vec3, q: Quat },
    Cone { a: Vec3, b: Vec3, ra: f32, rb: f32, wide: Vec3 }, // wide: a unit axis scaled by its length (1 = round)
    Path { p: Vec<Vec4> },                                   // round cones strung together
    Box { c: Vec3, h: Vec3, r: f32, q: Quat },
    Lid { c: Vec3, r: f32, t: f32, q: Quat, wide: f32, up: f32, down: f32, peak: f32, tilt: f32, low: f32 },
    Field { g: std::sync::Arc<crate::mesh::Grid>, grow: f32 }, // a mesh, thickened
    Fun { f: std::sync::Arc<dyn Fn(Vec3) -> f32 + Send + Sync>, c: Vec3, r: f32 }, // any distance of one's own, within a ball
    Loft { o: Vec3, q: Quat, keys: Vec<Key>, slope: Vec<Key> }, // sections strung on a smooth curve, its ends domes
}
/// One section of a loft, in the loft's own frame: [height, centre x, centre z, reach +x, reach -x, reach +z, reach -z,
/// squareness (2 = ellipse, more = squarer)]. Each quarter of a section is its own quarter of an ellipse.
pub type Key = [f32; 8];
#[derive(Clone)]
pub struct Prim { pub s: Shape, pub k: f32, pub op: Op, pub col: Vec4, pub mid: bool, pub amt: f32, bc: Vec3, br: f32, lo: f32 }
#[derive(Clone, Default)]
pub struct Form { pub prims: Vec<Prim>, pub parts: Vec<Form>, pub join: f32, pub ball: Option<(Vec3, f32)>, pub fit: Option<(Vec3, Vec3, f32)> } // fit: the corners and the cell to mesh it with
/// The slope of every value at every key (three-point differences over uneven steps).
fn slopes(k: &[Key]) -> Vec<Key> {
    let n = k.len(); let dif = |a: usize, b: usize, c: usize| (k[b][c] - k[a][c]) / (k[b][0] - k[a][0]).max(1e-6);
    (0..n).map(|i| std::array::from_fn(|c| {
        if i == 0 || i == n - 1 { return 0.0; } // upright there, so that the domes go on smoothly
        let (h0, h1) = (k[i][0] - k[i - 1][0], k[i + 1][0] - k[i][0]); (dif(i - 1, i, c) * h1 + dif(i, i + 1, c) * h0) / (h0 + h1)
    })).collect()
}
fn loft(v: Vec3, k: &[Key], m: &[Key]) -> f32 {
    let n = k.len(); let y = v.y.clamp(k[0][0], k[n - 1][0]); let i = k[1..n - 1].iter().take_while(|q| q[0] < y).count();
    let h = k[i + 1][0] - k[i][0]; let t = ((y - k[i][0]) / h).clamp(0.0, 1.0); let (t2, t3) = (t * t, t * t * t);
    let (a0, b0, a1, b1) = (2.0 * t3 - 3.0 * t2 + 1.0, (t3 - 2.0 * t2 + t) * h, 3.0 * t2 - 2.0 * t3, (t3 - t2) * h);
    let (c0, e0, e1) = (6.0 * (t - t2) / h, 3.0 * t2 - 4.0 * t + 1.0, 3.0 * t2 - 2.0 * t);
    let at = |c: usize| k[i][c] * a0 + m[i][c] * b0 + k[i + 1][c] * a1 + m[i + 1][c] * b1;
    let sl = |c: usize| (k[i + 1][c] - k[i][c]) * c0 + m[i][c] * e0 + m[i + 1][c] * e1;
    let (x, z) = (v.x - at(1), v.z - at(2)); let (cx, cz) = (if x > 0.0 { 3 } else { 4 }, if z > 0.0 { 5 } else { 6 });
    let (rx, rz) = (at(cx).max(1e-4), at(cz).max(1e-4)); let e = (k[i][7] + (k[i + 1][7] - k[i][7]) * t).max(1.2);
    let (ax, az) = (x.abs() / rx, z.abs() / rz); let g = (ax.powf(e) + az.powf(e)).powf(1.0 / e);
    let over = (v.y - y).abs(); if g < 1e-4 && over <= 0.0 { return -rx.min(rz); }
    let (gx, gz) = if g < 1e-4 { (0.0, 0.0) } else { ((ax / g).powf(e - 1.0) / rx, (az / g).powf(e - 1.0) / rz) }; let gl = (gx * gx + gz * gz).sqrt();
    if over > 0.0 { // past an end the loft closes as a dome, as high as the end is thick
        let dome = ((at(3) + at(4)) * 0.5).min((at(5) + at(6)) * 0.5); let o = over / dome; let gg = (g * g + o * o).sqrt();
        return (gg - 1.0) * gg / ((g * gl).powi(2) + (o / dome).powi(2)).sqrt();
    }
    // how fast the wall runs outward with the height, here
    let lean = (gx * (sl(1) * x.signum() + sl(cx) * ax / g) + gz * (sl(2) * z.signum() + sl(cz) * az / g)) / gl;
    (g - 1.0) / gl / (1.0 + lean * lean).sqrt()
}
fn ell(p: Vec3, r: Vec3) -> f32 {
    let k0 = (p / r).length(); let k1 = (p / (r * r)).length();
    if k1 < 1e-9 { return -r.min_element(); }
    k0 * (k0 - 1.0) / k1
}
fn cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let ba = b - a; let l2 = ba.length_squared(); let rr = ra - rb; let a2 = l2 - rr * rr;
    if a2 <= 0.0 { return ((p - a).length() - ra).min((p - b).length() - rb); }
    let il2 = 1.0 / l2; let pa = p - a; let y = pa.dot(ba); let z = y - l2;
    let x2 = (pa * l2 - ba * y).length_squared(); let y2 = y * y * l2; let z2 = z * z * l2;
    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k { return (x2 + z2).sqrt() * il2 - rb; }
    if y.signum() * a2 * y2 < k { return (x2 + y2).sqrt() * il2 - ra; }
    ((x2 * a2 * il2).sqrt() + y * rr) * il2 - ra
}
impl Shape {
    pub fn d(&self, p: Vec3) -> f32 {
        match self {
            Shape::Ell { c, r, q } => ell(q.inverse() * (p - *c), *r),
            Shape::Cone { a, b, ra, rb, wide } => {
                let w = wide.length(); if (w - 1.0).abs() < 1e-4 { return cone(p, *a, *b, *ra, *rb); }
                let u = *wide / w; let sq = |v: Vec3| v + u * (v.dot(u) * (1.0 / w - 1.0));
                cone(sq(p), sq(*a), sq(*b), *ra, *rb) * w.min(1.0)
            }
            Shape::Path { p: q } => q.windows(2).map(|w| cone(p, w[0].truncate(), w[1].truncate(), w[0].w, w[1].w)).fold(f32::MAX, f32::min),
            Shape::Box { c, h, r, q } => { let v = (q.inverse() * (p - *c)).abs() - *h + *r; v.max(Vec3::ZERO).length() + v.max_element().min(0.0) - r }
            Shape::Lid { c, r, t, q, wide, up, down, peak, tilt, low } => {
                // a shell round the globe with an almond opening: u across, v up, as shares of the radius
                let v = q.inverse() * (p - *c); let l = v.length().max(1e-6);
                let shell = (l - (r + t * 0.5)).abs() - t * 0.5;
                if v.z < 0.0 { return shell.max(-v.z * 0.2); }
                let (x, y) = (v.x / l, v.y / l); let s = (x / wide).clamp(-1.4, 1.4); let y = y - tilt * s;
                let arch = |at: f32, h: f32| { let e = if s > at { (s - at) / (1.0 - at) } else { (at - s) / (1.0 + at) }; h * (1.0 - e.abs().min(1.6).powf(2.2)) };
                let open = (arch(*peak, *up) - y).min(y + arch(*low, *down)).min((1.0 - s.abs()) * wide * 0.9) * r;
                shell.max(open)
            }
            Shape::Field { g, grow } => g.at(p) - grow,
            Shape::Fun { f, .. } => f(p),
            Shape::Loft { o, q, keys, slope } => loft(q.inverse() * (p - *o), keys, slope),
        }
    }
    /// The measured distance is never less than this share of the way to the bounding ball (an ellipsoid's falls short):
    /// a primitive may only be skipped by that measure, or a crease shows where the skipping begins.
    fn least(&self) -> f32 {
        match self { Shape::Ell { r, .. } => r.min_element() / r.max_element(), Shape::Cone { wide, .. } => { let w = wide.length(); w.min(1.0 / w) } Shape::Loft { .. } => 0.35, _ => 1.0 }
    }
    fn bound(&self) -> (Vec3, f32) {
        match self {
            Shape::Ell { c, r, .. } => (*c, r.max_element()),
            Shape::Cone { a, b, ra, rb, wide } => ((*a + *b) * 0.5, (*a - *b).length() * 0.5 + ra.max(*rb) * wide.length().max(1.0)),
            Shape::Path { p } => { let c = p.iter().map(|q| q.truncate()).sum::<Vec3>() / p.len() as f32; (c, p.iter().map(|q| (q.truncate() - c).length() + q.w).fold(0.0, f32::max)) }
            Shape::Box { c, h, .. } => (*c, h.length()),
            Shape::Lid { c, r, t, .. } => (*c, r + t),
            Shape::Fun { c, r, .. } => (*c, *r),
            Shape::Field { g, .. } => { let h = g.dims.as_vec3() * g.cell * 0.5; (g.lo + h, h.length() * 4.0) }
            Shape::Loft { o, q, keys, .. } => {
                let mid = |k: &Key| Vec3::new(k[1], k[0], k[2]); let c = (mid(&keys[0]) + mid(&keys[keys.len() - 1])) * 0.5;
                (*o + *q * c, keys.iter().map(|k| (mid(k) - c).length() + k[3].max(k[4]).hypot(k[5].max(k[6])) * 1.2).fold(0.0, f32::max))
            }
        }
    }
}
pub fn smin(a: f32, b: f32, k: f32) -> (f32, f32) {
    if k <= 0.0 { return if a < b { (a, 1.0) } else { (b, 0.0) }; }
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0); (b + (a - b) * h - k * h * (1.0 - h), h)
}
impl Form {
    pub fn push(&mut self, s: Shape, k: f32, op: Op, col: Vec4) -> &mut Prim {
        let (bc, br) = s.bound(); let lo = s.least(); self.prims.push(Prim { s, k, op, col, mid: false, amt: 1.0, bc, br, lo }); self.prims.last_mut().unwrap()
    }
    pub fn ell(&mut self, c: [f32; 3], r: [f32; 3], k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Ell { c: c.into(), r: r.into(), q: Quat::IDENTITY }, k, Op::Add, col) }
    pub fn ellq(&mut self, c: [f32; 3], r: [f32; 3], deg: [f32; 3], k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Ell { c: c.into(), r: r.into(), q: rot(deg) }, k, Op::Add, col) }
    pub fn cone(&mut self, a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Cone { a: a.into(), b: b.into(), ra, rb, wide: Vec3::X }, k, Op::Add, col) }
    pub fn path(&mut self, p: &[[f32; 4]], k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Path { p: p.iter().map(|q| Vec4::from(*q)).collect() }, k, Op::Add, col) }
    pub fn cbox(&mut self, c: [f32; 3], h: [f32; 3], r: f32, deg: [f32; 3], k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Box { c: c.into(), h: h.into(), r, q: rot(deg) }, k, Op::Add, col) }
    pub fn fun(&mut self, f: impl Fn(Vec3) -> f32 + Send + Sync + 'static, c: Vec3, r: f32, k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Fun { f: std::sync::Arc::new(f), c, r }, k, Op::Add, col).mid() }
    /// Sections strung along the y axis of a frame: `o` its origin, `q` its turn; keys in rising height.
    pub fn loft(&mut self, o: Vec3, q: Quat, keys: &[Key], k: f32, col: Vec4) -> &mut Prim { self.push(Shape::Loft { o, q, keys: keys.to_vec(), slope: slopes(keys) }, k, Op::Add, col) }
    /// Skipped wherever it is farther away than what stands before it (only for speed).
    pub fn bounded(mut self, c: Vec3, r: f32) -> Form { self.ball = Some((c, r)); self }
    pub fn eval(&self, p: Vec3) -> (f32, Vec4) {
        let mut d = f32::MAX; let mut c = Vec4::new(0.8, 0.8, 0.8, 0.3); let m = Vec3::new(-p.x, p.y, p.z);
        for q in &self.prims {
            // a groove and a tint are laid once, by the nearer of their two sides
            let twin = if q.mid || q.op == Op::Add || q.op == Op::Cut { p } else if (p - q.bc).length_squared() <= (m - q.bc).length_squared() { p } else { m };
            let once = q.op == Op::Groove || q.op == Op::Paint;
            for (i, at) in [p, m].into_iter().enumerate() {
                if i == 1 && (q.mid || once) { break; } let at = if once { twin } else { at };
                let near = (at - q.bc).length() - q.br; let near = if near > 0.0 { near * q.lo } else { near };
                match q.op {
                    Op::Add => { if near > d + q.k { continue; } let e = q.s.d(at); if d == f32::MAX { d = e; c = q.col; continue; } let (n, h) = smin(d, e, q.k); c = q.col.lerp(c, h); d = n; }
                    Op::Cut => { if near > q.k - d { continue; } let e = q.s.d(at); let (n, h) = smin(-d, e, q.k); if q.col.x >= 0.0 { c = q.col.lerp(c, h); } d = -n; }
                    Op::Groove => { if near > q.k * 3.0 { continue; } let e = q.s.d(at).max(0.0) / q.k; d += q.amt * (-e * e).exp(); }
                    Op::Paint => { if near > q.k { continue; } let e = q.s.d(at); let h = (0.5 - e / q.k.max(1e-5)).clamp(0.0, 1.0); let h = h * h * (3.0 - 2.0 * h) * q.amt; c = c.lerp(q.col, h); }
                }
            }
        }
        for f in &self.parts { if let Some((c, r)) = f.ball { if (p - c).length().min((m - c).length()) - r > d + self.join { continue; } } let (e, ec) = f.eval(p); let (n, h) = smin(d, e, self.join); c = ec.lerp(c, h); d = n; }
        (d, c)
    }
    pub fn d(&self, p: Vec3) -> f32 { self.eval(p).0 }
    pub fn normal(&self, p: Vec3, e: f32) -> Vec3 {
        let k = [Vec3::new(1., -1., -1.), Vec3::new(-1., -1., 1.), Vec3::new(-1., 1., -1.), Vec3::new(1., 1., 1.)];
        k.iter().map(|v| *v * self.d(p + *v * e)).sum::<Vec3>().normalize_or_zero()
    }
    /// The whole form scaled by `s` and moved by `t`.
    pub fn placed(&self, s: f32, t: Vec3) -> Form {
        let mut f = self.clone(); f.join *= s; f.ball = self.ball.map(|(c, r)| (c * s + t, r * s)); f.parts = self.parts.iter().map(|p| p.placed(s, t)).collect();
        for q in &mut f.prims {
            let m = |v: &mut Vec3| *v = *v * s + t;
            match &mut q.s {
                Shape::Ell { c, r, .. } => { m(c); *r *= s; } Shape::Cone { a, b, ra, rb, .. } => { m(a); m(b); *ra *= s; *rb *= s; }
                Shape::Path { p } => for v in p { *v = (v.truncate() * s + t).extend(v.w * s); }, Shape::Box { c, h, r, .. } => { m(c); *h *= s; *r *= s; }
                Shape::Lid { c, r, t: h, .. } => { m(c); *r *= s; *h *= s; }
                Shape::Field { .. } | Shape::Fun { .. } => panic!("a field stays in metres"),
                Shape::Loft { o, keys, slope, .. } => { m(o); for k in keys.iter_mut() { for v in &mut k[..7] { *v *= s; } } *slope = slopes(keys); }
            }
            q.k *= s; if q.op == Op::Groove { q.amt *= s; } let (bc, br) = q.s.bound(); q.bc = bc; q.br = br;
        }
        f
    }
}
pub fn rot(d: [f32; 3]) -> Quat { Quat::from_euler(glam::EulerRot::YXZ, d[1].to_radians(), d[0].to_radians(), d[2].to_radians()) }
impl Prim {
    pub fn mid(&mut self) -> &mut Self { self.mid = true; self }
    pub fn cut(&mut self) -> &mut Self { self.op = Op::Cut; self.col.x = -1.0; self }
    pub fn groove(&mut self, depth: f32, width: f32) -> &mut Self { self.op = Op::Groove; self.amt = depth; self.k = width; self }
    pub fn paint(&mut self, amt: f32) -> &mut Self { self.op = Op::Paint; self.amt = amt; self }
    pub fn wide(&mut self, w: [f32; 3]) -> &mut Self { if let Shape::Cone { wide, .. } = &mut self.s { *wide = w.into(); } let (c, r) = self.s.bound(); self.bc = c; self.br = r; self.lo = self.s.least(); self }
}
