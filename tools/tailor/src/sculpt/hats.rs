//! Hats. Each is made on the line round the head it sits on, from the middle of
//! the forehead level to the back, and keeps its shape on every other head.

use std::f32::consts::PI;
use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, bell, keyed, ss};
use super::cloth::{LINING, MAIN, curve};
use super::form::{Field, Form, Grid, edge, field, join, meet};

/// The region of a band, a cuff, a peak: the second colour's.
const TRIM: usize = 2;

/// Something fixed on: leather, and what shines.
const STRAP: usize = 3;
const METAL: usize = 4;

/// The head as a hatter measures it: places are counted from the middle of the
/// hat line, up and to the front.
#[derive(Clone)]
struct Block {
    middle: Vec3,
    /// Half the line's breadth and half its length.
    a: f32,
    b: f32,
    /// How high the crown of the head rises over it.
    h: f32,
    skin: Arc<Grid>,
}

impl Block {
    fn of(b: &Body) -> Self {
        let head = b.head;
        Self {
            middle: head.middle,
            a: head.half.x,
            b: head.half.y,
            h: head.crown,
            skin: b.soft.clone(),
        }
    }
    /// An empty sculpt in a box about the line: how far aside, down, up, back
    /// and to the front it goes.
    fn form(&self, [side, down, up, back, front]: [f32; 5], cell: f32) -> Form {
        Form::new(
            self.middle - Vec3::new(side, down, back),
            self.middle + Vec3::new(side, up, front),
            cell,
        )
    }
    /// How far a place is outside the line widened by `out` metres, seen from
    /// above.
    fn oval(&self, q: Vec3, out: f32) -> f32 {
        oval(Vec2::new(q.x, q.z), Vec2::new(self.a + out, self.b + out))
    }
    /// The cloth of a soft cap: upright at the line, round over the crown, `out`
    /// metres off the line and `up` off the crown. The larger `full`, the more
    /// it fills its corners. It never goes into the head.
    fn dome(&self, out: f32, up: f32, full: f32) -> Field {
        let own = self.clone();
        let size = Vec3::new(self.a + out, self.h + up, self.b + out);
        field(move |p| {
            let q = p - own.middle;
            let e = q.with_y(q.y.max(0.0)) / size;
            let flat = Vec2::new(e.x, e.z).length();
            let g = (flat.powf(full) + e.y.abs().powf(full))
                .powf(1.0 / full)
                .max(1e-3);
            let steep = (e / size).length().max(1e-3);
            let d = (g - 1.0) * g / steep;
            join(d, own.skin.at(p) - 0.006, 0.010)
        })
    }
}

/// How far a place in a plan is outside an oval.
fn oval(at: Vec2, half: Vec2) -> f32 {
    let g = (at / half).length().max(1e-3);
    (g - 1.0) * g / (at / half / half).length().max(1e-3)
}

/// A shell `thick` inside a field, kept where `keep` is below nought, its inside
/// painted as a lining.
fn shell(f: &mut Form, w: &Field, thick: f32, keep: impl Fn(Vec3) -> f32 + Send + Sync + 'static) {
    let own = w.clone();
    f.add(MAIN, 0.0, move |p| {
        let d = own(p);
        meet(meet(d, -(d + thick), 0.0012), keep(p), 0.0030)
    });
    let own = w.clone();
    f.paint(LINING, move |p| own(p) + thick * 0.6);
}

/// The angle round the head, nought in front, and the same on both sides.
fn around(q: Vec3) -> f32 {
    q.x.abs().atan2(q.z)
}

/// A knitted cap with its edge turned up, a little too long for the head: the
/// top leans back.
pub fn beanie(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.13, 0.07, 0.22, 0.19, 0.15], 0.0020);
    // Its edge: over the brows, and lower behind.
    let rim = |q: Vec3| -0.016 + 0.10 * q.z;
    let dome = on.dome(0.0100, 0.047, 2.15);
    let ribs = |q: Vec3, count: f32| (around(q) * count).cos();
    let wool: Field = field(move |p| {
        let q = p - o;
        // It sinks back on itself.
        let up = (q.y / 0.13).max(0.0);
        let lean = Vec3::new(0.0, 0.006 * up * up, 0.030 * up * up);
        let top = ss(0.165, 0.095, q.y);
        dome(p + lean) - 0.0016 * ribs(q, 26.0) * top
            + 0.0050 * bell((around(q) - 2.3) / 0.6) * bell((q.y - 0.088) / 0.014)
            + 0.0036 * bell((around(q) - 1.2) / 0.5) * bell((q.y - 0.104) / 0.013)
    });
    shell(&mut f, &wool, 0.0045, move |p| rim(p - o) - (p - o).y);
    // The turned-up edge, a thick band whose own edges are round.
    let dome = on.dome(0.0140, 0.075, 2.70);
    f.add(TRIM, 0.0010, move |p| {
        let q = p - o;
        let d = dome(p) - 0.0020 * ribs(q, 26.0);
        let up = q.y - rim(q);
        let swell = 0.0020 * bell((up - 0.024) / 0.014);
        edge(
            (d - swell).max(-0.0085 - d),
            (up - 0.052).max(-0.001 - up),
            0.0052,
        )
    });
    vec![f]
}

/// A cap of six panels with a bent peak.
pub fn cap(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.13, 0.07, 0.17, 0.15, 0.22], 0.0019);
    let rim = |q: Vec3| -0.012 + 0.075 * q.z;
    let dome = on.dome(0.0075, 0.017, 2.5);
    let own = dome.clone();
    let cotton: Field = field(move |p| {
        let q = p - o;
        // The two panels in front stand up.
        own(p) - 0.0050 * bell(around(q) / 0.75) * bell((q.y - 0.060) / 0.030)
    });
    shell(&mut f, &cotton, 0.0050, move |p| rim(p - o) - (p - o).y);
    // The seams run from the button down to the edge.
    f.groove(0.0011, 0.0020, move |p| {
        let q = p - o;
        let far = Vec2::new(q.x, q.z).length();
        let at = around(q) * 3.0 / PI;
        (at - at.round()).abs() * PI / 3.0 * far
    });
    // Sewn twice along the edge.
    f.groove(0.0008, 0.0014, move |p| {
        let q = p - o;
        (q.y - rim(q) - 0.014).abs()
    });
    // The button.
    let top = Vec3::new(0.0, on.h + 0.0185, 0.0);
    f.add(TRIM, 0.0008, move |p| {
        let q = (p - o - top) / Vec3::new(1.0, 0.55, 1.0);
        (q.length() - 0.0085) * 0.6
    })
    .near(o + top, 0.012);
    // The peak: a plate that bends down to both sides and a little ahead.
    let plan = on.clone();
    let front = on.b;
    f.add(TRIM, 0.0012, move |p| {
        let q = p - o;
        let ahead = q.z - front;
        let mid = rim(Vec3::Z * front) + 0.0045
            - 5.2 * q.x * q.x
            - 0.22 * ahead.max(-0.03)
            - 0.9 * ahead.max(0.0).powi(2);
        let steep = (1.0 + (10.4 * q.x).powi(2) + 0.12).sqrt();
        let thick = (q.y - mid).abs() / steep - 0.0024;
        // Seen from above: a broad tongue that comes out from under the edge.
        let round = oval(Vec2::new(q.x, q.z - front + 0.030), Vec2::new(0.081, 0.110));
        let side = round.max(-plan.oval(q, 0.002)).max(0.02 - q.z);
        edge(thick, side, 0.0022)
    });
    vec![f]
}

/// A tall silk hat: narrow at its waist, its brim rolled up at both sides.
pub fn top_hat(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.17, 0.05, 0.20, 0.19, 0.19], 0.0020);
    const TALL: f32 = 0.158;
    // It sits a little higher in front.
    let rim = |q: Vec3| -0.004 + 0.05 * q.z;
    let own = on.clone();
    let silk: Field = field(move |p| {
        let q = p - o;
        let up = q.y - rim(q);
        let out = keyed(
            &[
                (0.0, 0.0050),
                (0.07, 0.0010),
                (0.12, 0.0040),
                (TALL, 0.0110),
            ],
            up,
        );
        let side = own.oval(q, out);
        // The top is a little hollow, its edge round.
        let far = (Vec2::new(q.x / own.a, q.z / own.b)).length().min(1.0);
        edge(side, up - TALL + 0.004 * (1.0 - far * far), 0.0045)
    });
    shell(&mut f, &silk, 0.0040, move |p| rim(p - o) - (p - o).y);
    // The brim, rolled up at the sides and dipped in front and behind.
    let own = on.clone();
    f.add(MAIN, 0.0060, move |p| {
        let q = p - o;
        let out = own.oval(q, 0.0030);
        let side = around(q).sin().abs().powi(3);
        let wide = 0.050;
        let t = (out / wide).max(0.0);
        let mid = rim(q) + (0.030 * side - 0.007 * (1.0 - side)) * t * t + 0.0015;
        let lean = 1.0 + 0.55 * side * t;
        let thick = (q.y - mid).abs() / lean - 0.0022;
        // A bound edge, thicker than the brim.
        let roll = Vec2::new(out - wide, (q.y - mid) / lean).length() - 0.0036;
        edge(thick, (out - wide).max(-0.002 - out), 0.0020).min(roll)
    });
    // The band.
    let own = silk.clone();
    f.add(TRIM, 0.0006, move |p| {
        let up = (p - o).y - rim(p - o);
        let d = own(p);
        edge(
            (d - 0.0022).max(-0.002 - d),
            (up - 0.043).max(0.003 - up),
            0.0014,
        )
    });
    vec![f]
}

/// A smooth unevenness from -1 to 1, its bumps about a metre apart.
fn uneven(p: Vec3) -> f32 {
    let at = |i: i32, j: i32, k: i32| {
        let mut h = (i.wrapping_mul(374_761_393)
            ^ j.wrapping_mul(668_265_263)
            ^ k.wrapping_mul(1_274_126_177)) as u32;
        h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
        h = (h ^ (h >> 16)).wrapping_mul(2_246_822_519);
        ((h ^ (h >> 15)) & 0xffff) as f32 / 32_767.5 - 1.0
    };
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (3.0 - 2.0 * f);
    let [x, y, z] = i.to_array().map(|n| n as i32);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let row = |j: i32, k: i32| mix(at(x, y + j, z + k), at(x + 1, y + j, z + k), f.x);
    mix(
        mix(row(0, 0), row(1, 0), f.y),
        mix(row(0, 1), row(1, 1), f.y),
        f.z,
    )
}

/// A brim: a plate from the line out to `wide(angle)` metres, whose middle runs
/// `high(angle, share of the way out)` over the edge of the crown.
fn brim(
    f: &mut Form,
    on: &Block,
    region: usize,
    thick: f32,
    rim: impl Fn(Vec3) -> f32 + Send + Sync + Copy + 'static,
    wide: impl Fn(f32) -> f32 + Send + Sync + Copy + 'static,
    high: impl Fn(f32, f32) -> f32 + Send + Sync + Copy + 'static,
) {
    let on = on.clone();
    let o = on.middle;
    f.add(region, 0.0060, move |p| {
        let q = p - o;
        let (at, out) = (around(q), on.oval(q, 0.0030));
        let wide = wide(at);
        let t = (out / wide).clamp(0.0, 1.2);
        let mid = rim(q) + high(at, t);
        let slope = (high(at, t + 0.02) - high(at, (t - 0.02).max(0.0))) / (0.04 * wide);
        let steep = (1.0 + slope * slope).sqrt();
        edge(
            (q.y - mid).abs() / steep - thick,
            (out - wide).max(-0.002 - out),
            thick * 0.9,
        )
    });
}

/// A band round a crown, from the edge up to `high`, `proud` off the cloth.
fn band(
    f: &mut Form,
    on: &Block,
    w: &Field,
    region: usize,
    rim: impl Fn(Vec3) -> f32 + Send + Sync + Copy + 'static,
    [low, high]: [f32; 2],
    proud: f32,
) {
    let (o, own) = (on.middle, w.clone());
    f.add(region, 0.0006, move |p| {
        let up = (p - o).y - rim(p - o);
        let d = own(p);
        edge(
            (d - proud).max(-0.002 - d),
            (up - high).max(low - up),
            proud * 0.7,
        )
    });
}

/// A beret: a narrow band, and a wide flat bag of felt that the engine lets
/// fall over one ear.
pub fn beret(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.16, 0.05, 0.18, 0.18, 0.17], 0.0020);
    let rim = |q: Vec3| 0.004 + 0.12 * q.z;
    let (own, high) = (on.clone(), on.h);
    let felt: Field = field(move |p| {
        let q = p - o;
        let up = q.y - rim(q);
        // The bag: widest a little over the band, flat on top.
        let middle = 0.050;
        let half = high + 0.014 - rim(q) - middle;
        let e = (up - middle) / if up > middle { half } else { 0.046 };
        let flat = Vec2::new(q.x / (own.a + 0.036), q.z / (own.b + 0.030)).length();
        let g = (flat.powf(2.5) + e.abs().powf(2.5)).powf(0.4).max(1e-3);
        let n = Vec3::new(
            q.x / (own.a + 0.036).powi(2),
            e / if up > middle { half } else { 0.046 },
            q.z / (own.b + 0.030).powi(2),
        );
        let bag = (g - 1.0) * g / n.length().max(1e-3);
        // Soft folds that run in toward the band.
        let fold = 0.0022 * (around(q) * 7.0 + 0.8 * (around(q) * 3.0).sin()).cos();
        let bag = bag - fold * bell((up - 0.030) / 0.028);
        let neck = edge(own.oval(q, 0.0050), (up - 0.040).abs() - 0.045, 0.002);
        join(join(bag, neck, 0.012), own.skin.at(p) - 0.006, 0.010)
    });
    shell(&mut f, &felt, 0.0045, move |p| rim(p - o) - (p - o).y);
    let own = on.clone();
    f.add(TRIM, 0.0010, move |p| {
        let q = p - o;
        let (d, up) = (own.oval(q, 0.0050), q.y - rim(q));
        edge(
            (d - 0.0016).max(-0.004 - d),
            (up - 0.013).max(-0.001 - up),
            0.0018,
        )
    });
    // The stalk in the middle of it.
    let top = Vec3::new(0.0, on.h + 0.016, 0.0);
    f.add(MAIN, 0.0060, move |p| {
        let q = p - o - top;
        Vec2::new(q.x, q.z)
            .length()
            .max((q.y - 0.008).abs() - 0.010)
            - 0.0032
    })
    .near(o + top, 0.024);
    vec![f]
}

/// A sun hat of plaited straw: a round crown, and a wide brim that waves.
pub fn straw(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.22, 0.06, 0.17, 0.24, 0.24], 0.0021);
    let rim = |q: Vec3| -0.002 + 0.05 * q.z;
    let dome = on.dome(0.0075, 0.018, 2.9);
    shell(&mut f, &dome, 0.0060, move |p| rim(p - o) - (p - o).y);
    let wave = |at: f32, t: f32| {
        let dip = 0.010 * (at * 3.0 + 0.5).cos() * t * t;
        -0.016 * t * t + 0.004 * t + dip
    };
    brim(&mut f, &on, MAIN, 0.0030, rim, |_| 0.105, wave);
    // The plait runs round and round.
    let own = on.clone();
    f.groove(0.0010, 0.0022, move |p| {
        let q = p - o;
        let out = own.oval(q, 0.0030);
        let up = q.y - rim(q);
        let along = if up > 0.012 { -up } else { out };
        let step = along / 0.0105;
        (step - step.round()).abs() * 0.0105
    });
    band(&mut f, &on, &dome, TRIM, rim, [0.004, 0.034], 0.0026);
    vec![f]
}

/// A felt hat with a wide brim, its crown creased along the top and pinched in
/// front.
pub fn felt(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.21, 0.06, 0.20, 0.22, 0.23], 0.0021);
    let rim = |q: Vec3| -0.002 + 0.04 * q.z;
    let own = on.clone();
    let wool: Field = field(move |p| {
        let q = p - o;
        let up = q.y - rim(q);
        let out = keyed(&[(0.0, 0.0050), (0.05, 0.0035), (0.14, -0.0090)], up);
        let side = own.oval(q, out);
        // Higher in front than behind, a trough along the middle, and two
        // hollows where fingers took hold of it.
        let along = (q.z / own.b).clamp(-1.2, 1.2);
        let top = 0.132 + 0.010 * along
            - 0.024 * bell(q.x / 0.026) * ss(-1.05, -0.45, along) * ss(1.25, 0.75, along);
        let pinch = Vec3::new(q.x.abs() - 0.060, up - 0.108, q.z - 0.066);
        let pinch = 0.013 * bell(pinch.length() / 0.034);
        edge(side + pinch, up - top, 0.0110)
    });
    let own = wool.clone();
    let skin = on.skin.clone();
    let wool: Field = field(move |p| join(own(p), skin.at(p) - 0.006, 0.006));
    shell(&mut f, &wool, 0.0045, move |p| rim(p - o) - (p - o).y);
    let roll = |at: f32, t: f32| {
        let side = at.sin().abs().powi(2);
        (0.038 * side - 0.013 * (1.0 - side)) * t.powi(2)
    };
    brim(
        &mut f,
        &on,
        MAIN,
        0.0024,
        rim,
        |at| 0.078 - 0.008 * at.sin().abs(),
        roll,
    );
    band(&mut f, &on, &wool, TRIM, rim, [0.003, 0.027], 0.0022);
    vec![f]
}

/// The hat of somebody who knows more than they say: a broad brim, and a long
/// point that has bent under its years.
pub fn wizard(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.23, 0.08, 0.44, 0.30, 0.25], 0.0024);
    let rim = |q: Vec3| -0.004 + 0.06 * q.z;
    let line: Vec<Vec3> = {
        let through = [
            Vec3::new(0.0, -0.02, 0.0),
            Vec3::new(0.0, 0.10, -0.004),
            Vec3::new(0.0, 0.20, -0.022),
            Vec3::new(0.0, 0.285, -0.062),
            Vec3::new(0.0, 0.335, -0.120),
            Vec3::new(0.0, 0.325, -0.182),
        ];
        (0..=60).map(|i| curve(&through, i as f32 / 60.0)).collect()
    };
    let (own, axis) = (on.clone(), line);
    let wool: Field = field(move |p| {
        let q = p - o;
        // Where along the bent axis, and how far off it.
        let (mut best, mut t) = (f32::MAX, 0.0);
        for (i, w) in axis.windows(2).enumerate() {
            let d = w[1] - w[0];
            let u = ((q - w[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let far = (q - w[0] - d * u).length_squared();
            if far < best {
                (best, t) = (far, (i as f32 + u) / 60.0);
            }
        }
        let round = keyed(
            &[
                (0.0, 1.0),
                (0.18, 0.93),
                (0.42, 0.58),
                (0.70, 0.26),
                (1.0, 0.055),
            ],
            t,
        );
        // The head is longer than broad; higher up the hat is round.
        let half = Vec2::new(own.a + 0.0050, own.b + 0.0050);
        let far = {
            let w = axis[((t * 60.0) as usize).min(59)];
            let off = q - w;
            Vec2::new(off.x, off.with_x(0.0).length())
        };
        let own_half = half.lerp(Vec2::splat(0.5 * (half.x + half.y)), ss(0.1, 0.5, t)) * round;
        let d = oval(far, own_half);
        // It has sunk into folds where it bends.
        let at = around(q);
        let fold = 0.0140
            * round
            * ((t * 27.0) + 1.5 * (at * 1.0).cos() + 1.3 * (t * 9.0).sin()).sin()
            * ss(0.30, 0.52, t)
            * ss(0.92, 0.66, t)
            + 0.0050 * bell((t - 0.33) / 0.035) * bell((at - 2.4) / 0.7);
        (d - fold) * 0.80
    });
    let skin = on.skin.clone();
    let cone = wool.clone();
    let wool: Field = field(move |p| join(cone(p), skin.at(p) - 0.007, 0.012));
    shell(&mut f, &wool, 0.0055, move |p| rim(p - o) - (p - o).y);
    let wave = |at: f32, t: f32| (0.012 * (at * 4.0 + 0.6).cos() - 0.014) * t.powi(2) + 0.006 * t;
    brim(
        &mut f,
        &on,
        MAIN,
        0.0028,
        rim,
        |at| 0.118 + 0.008 * (at * 3.0).cos(),
        wave,
    );
    band(&mut f, &on, &wool, TRIM, rim, [0.004, 0.036], 0.0030);
    // A buckle in front.
    let front = Vec3::new(0.0, 0.026, on.b);
    let own = wool.clone();
    f.add(METAL, 0.0005, move |p| {
        let q = p - o - front;
        let d = own(p);
        let frame = q.x.abs().max(q.y.abs() * 1.05);
        edge(
            (d - 0.0062).max(-d),
            (frame - 0.0235).max(0.0150 - frame).max(-q.z - 0.05),
            0.0018,
        )
    })
    .near(o + front, 0.05);
    vec![f]
}

/// A hat whose brim is folded up on three sides, a corner over the nose.
pub fn tricorne(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.21, 0.06, 0.17, 0.22, 0.25], 0.0021);
    let rim = |q: Vec3| -0.001 + 0.05 * q.z;
    let dome = on.dome(0.0060, 0.012, 2.9);
    shell(&mut f, &dome, 0.0050, move |p| rim(p - o) - (p - o).y);
    // How near an angle is to a corner: 1 there, 0 in the middle of a side.
    let corner = |at: f32| {
        let step = at / (2.0 * PI / 3.0);
        let off = (step - step.round()).abs() * 2.0;
        (1.0 - off).max(0.0)
    };
    let own = on.clone();
    let leaf = move |u: f32, v: f32| {
        // The middle of the sheet is in front.
        let at = (u - 0.5) * 2.0 * PI;
        let near = corner(at.abs());
        let (s, c) = at.sin_cos();
        let foot = Vec3::new(s * (own.a + 0.004), 0.0, c * (own.b + 0.004));
        let foot = foot.with_y(rim(foot) + 0.002);
        let out = Vec3::new(s / own.a, 0.0, c / own.b).normalize();
        // Flat out at a corner, nearly upright along a side.
        let up = 0.24 + 1.18 * (1.0 - ss(0.42, 1.0, near));
        let wide = 0.070 + 0.066 * ss(0.35, 1.0, near);
        // It starts level and then turns up.
        let lift = up * ss(0.0, 0.42, v);
        let run = v * wide;
        let flat = run * (1.0 - v * 0.30) * (0.55 + 0.45 * lift.cos());
        foot + out * (flat * lift.cos().max(0.10) + 0.012 * ss(0.0, 0.2, v))
            + Vec3::Y * (run * lift.sin() * 0.98)
    };
    let plate = leaf.clone();
    f.sheet(MAIN, 0.0050, 0.0024, [14, 180], move |v, u| o + plate(u, v));
    // Braid along its edge.
    f.sheet(TRIM, 0.0008, 0.0036, [2, 180], move |v, u| {
        o + leaf(u, 0.93 + 0.07 * v)
    });
    vec![f]
}

/// A long cloth wound round the head, each turn laid aslant over the last.
pub fn turban(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.16, 0.07, 0.21, 0.19, 0.18], 0.0020);
    // Up over the forehead, down over the tops of the ears.
    let rim = |q: Vec3| {
        let at = around(q);
        0.004 - 0.026 * ss(0.3, 1.6, at) - 0.004 * ss(1.8, 3.0, at)
    };
    let own = on.clone();
    let cloth: Field = field(move |p| {
        let q = p - o;
        let at = around(q);
        let up = q.y - rim(q);
        // It swells over the ears and sits high behind.
        let high = on_top(own.h + 0.052, q, &own);
        let middle = 0.052;
        let half = if up > middle {
            high - rim(q) - middle
        } else {
            0.062
        };
        let e = (up - middle) / half;
        let size = Vec2::new(own.a + 0.034, own.b + 0.030);
        let flat = Vec2::new(q.x / size.x, q.z / size.y).length();
        let g = (flat.powf(2.2) + e.abs().powf(2.2))
            .powf(1.0 / 2.2)
            .max(1e-3);
        let n = Vec3::new(q.x / size.x.powi(2), e / half, q.z / size.y.powi(2));
        let d = (g - 1.0) * g / n.length().max(1e-3);
        // The turns: they climb to the middle of the forehead, and there each
        // crosses the other side's.
        let climb = up - 0.088 * (1.0 - (at / 2.1).min(1.0)).powf(1.15) + 0.030 * ss(1.9, PI, at);
        let step = climb / 0.0240;
        let saw = step - step.floor();
        // Each lies over the one above it: thick at its lower edge.
        let turn = 0.0072 * (saw.powf(0.55) * (1.0 - ss(0.86, 1.0, saw)) - 0.45);
        let own_way = ss(1.02, 0.70, e);
        d - turn * own_way
    });
    shell(&mut f, &cloth, 0.0100, move |p| rim(p - o) - (p - o).y);
    vec![f]
}

/// How high a wound cloth stands over a place: a little lower in the middle.
fn on_top(high: f32, q: Vec3, on: &Block) -> f32 {
    high - 0.004 * bell(Vec2::new(q.x / on.a, q.z / on.b).length() / 0.35)
}

/// A hat for a hard winter: a low crown of cloth in a thick wall of fur, its
/// flaps tied up over the ears.
pub fn fur_hat(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.15, 0.08, 0.17, 0.18, 0.17], 0.0020);
    let rim = |q: Vec3| -0.020 + 0.10 * q.z;
    let dome = on.dome(0.0100, 0.026, 3.2);
    shell(&mut f, &dome, 0.0050, move |p| {
        rim(p - o) - (p - o).y - 0.004
    });
    // A seam across the crown, where the tapes are tied.
    f.groove(0.0016, 0.0026, move |p| {
        (p - o).z.abs().max(0.05 - (p - o).y)
    });
    let own = on.clone();
    f.add(TRIM, 0.0030, move |p| {
        let q = p - o;
        let at = around(q);
        let up = q.y - rim(q);
        let tuft = 0.0052 * uneven(q * Vec3::new(75.0, 42.0, 75.0) + 7.0)
            + 0.0030 * uneven(q * Vec3::new(150.0, 80.0, 150.0) - 3.0);
        // The flap in front stands higher, and so do those at the sides; between
        // them there is a dip.
        let high = 0.070 + 0.020 * bell(at / 0.60) + 0.034 * bell((at - 1.65) / 0.50);
        let d = own.oval(q, 0.0100);
        edge((d - 0.0190).max(-0.006 - d), (up - high).max(-up), 0.0110) - tuft
    });
    vec![f]
}

/// A soft cotton hat with a short brim that slopes down all round.
pub fn bucket(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.17, 0.09, 0.15, 0.19, 0.19], 0.0020);
    let rim = |q: Vec3| 0.004 + 0.05 * q.z;
    let own = on.clone();
    let cotton: Field = field(move |p| {
        let q = p - o;
        let up = q.y - rim(q);
        let out = keyed(&[(0.0, 0.0070), (0.10, -0.0040)], up);
        let far = Vec2::new(q.x / own.a, q.z / own.b).length().min(1.0);
        let top = own.h + 0.026 - rim(q) - 0.010 * far * far;
        let d = edge(own.oval(q, out), up - top, 0.0080);
        join(d, own.skin.at(p) - 0.006, 0.008)
    });
    shell(&mut f, &cotton, 0.0048, move |p| rim(p - o) - (p - o).y);
    // A seam round the top, one round the edge of the crown.
    let own = on.clone();
    let high = on.h + 0.012;
    f.groove(0.0010, 0.0018, move |p| {
        let q = p - o;
        (q.y - high)
            .abs()
            .min((q.y - rim(q) - 0.002).abs() + own.oval(q, 0.0).max(0.0) * 0.4)
    });
    let slope = |at: f32, t: f32| -0.036 * t.powf(1.25) + 0.0035 * (at * 5.0 + 0.8).cos() * t * t;
    brim(&mut f, &on, TRIM, 0.0024, rim, |_| 0.056, slope);
    // Stitched round and round.
    let own = on.clone();
    f.groove(0.0007, 0.0014, move |p| {
        let q = p - o;
        let out = own.oval(q, 0.0);
        let step = out / 0.0100;
        ((step - step.round()).abs() * 0.0100).max(0.010 - out)
    });
    vec![f]
}

/// The wide pointed hat of rice fields and rainy roads.
pub fn sedge(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.26, 0.07, 0.19, 0.27, 0.27], 0.0023);
    let top = on.h + 0.056;
    let own = on.clone();
    // Round from above, so its slope is a little steeper across the head.
    let straw: Field = field(move |p| {
        let q = p - o;
        let far = Vec2::new(q.x, q.z + 0.004).length();
        let low = -0.020;
        let t = (far / 0.235).min(1.1);
        // It hollows a little on its way out.
        let high = top + (low - top) * (t - 0.10 * (t * PI).sin());
        let slope = (top - low) / 0.235;
        let d = (q.y - high) / (1.0 + slope * slope).sqrt();
        let tip = q.length_squared();
        let _ = tip;
        join(d, own.skin.at(p) - 0.007, 0.010)
    });
    shell(&mut f, &straw, 0.0056, move |p| {
        let q = p - o;
        Vec2::new(q.x, q.z + 0.004).length() - 0.232
    });
    // Leaves laid from the point outward, held by rings of cane.
    f.groove(0.0012, 0.0020, move |p| {
        let q = p - o + Vec3::Z * 0.004;
        let far = Vec2::new(q.x, q.z).length();
        let count = if far > 0.12 { 36.0 } else { 18.0 };
        let step = around(q) / PI * count;
        (step - step.round()).abs() / count * PI * far
    });
    for far in [0.075, 0.150, 0.230] {
        let own = straw.clone();
        f.add(TRIM, 0.0010, move |p| {
            let q = p - o + Vec3::Z * 0.004;
            let r = Vec2::new(q.x, q.z).length();
            let r = Vec2::new(r - far, own(p) + 0.0005).length();
            r - if far > 0.2 { 0.0042 } else { 0.0026 }
        });
    }
    vec![f]
}

/// A knight's helmet, open in front in the shape of a T, with a plume.
pub fn helm(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.14, 0.21, 0.18, 0.18, 0.19], 0.0020);
    let own = on.clone();
    let steel: Field = field(move |p| {
        let q = p - o;
        // Round over the crown; below it falls to the jaw, runs out before the
        // face and in to the nape.
        let down = (-q.y).max(0.0);
        let front = keyed(
            &[(0.0, 0.016), (0.07, 0.030), (0.13, 0.026), (0.18, 0.012)],
            down,
        );
        let back = keyed(
            &[(0.0, 0.016), (0.07, 0.008), (0.13, -0.020), (0.18, -0.012)],
            down,
        );
        let side = keyed(
            &[(0.0, 0.017), (0.07, 0.016), (0.13, 0.004), (0.18, 0.008)],
            down,
        );
        let deep = own.b + if q.z > 0.0 { front } else { back };
        let size = Vec3::new(own.a + side, own.h + 0.030, deep);
        let e = q.with_y(q.y.max(0.0)) / size;
        let flat = Vec2::new(e.x, e.z).length();
        let g = (flat.powf(2.2) + e.y.powf(2.2)).powf(1.0 / 2.2).max(1e-3);
        let d = (g - 1.0) * g / (e / size).length().max(1e-3);
        // A ridge from the brow over the crown to the nape.
        let ridge = 0.0055 * bell(q.x / 0.0065) * ss(-0.10, 0.02, q.y);
        d * 0.92 - ridge
    });
    // The opening: a slot for the eyes and one from the nose to the neck.
    let open = move |q: Vec3| {
        let x = q.x.abs();
        let eyes = edge(
            x - 0.066,
            (q.y + 0.044 + 0.10 * (x - 0.03).max(0.0)).abs() - 0.0215,
            0.012,
        );
        let mouth = (x - 0.0200 - 0.10 * (-q.y - 0.09).max(0.0)).max(q.y + 0.040);
        join(eyes, mouth, 0.008).max(-q.z)
    };
    let low =
        |q: Vec3| -0.172 + 0.10 * (q.z.abs() - 0.02).max(0.0) * if q.z > 0.0 { -0.4 } else { 0.5 };
    shell(&mut f, &steel, 0.0050, move |p| {
        let q = p - o;
        (low(q) - q.y).max(-open(q))
    });
    // Its borders are raised and gilt.
    let own = steel.clone();
    f.add(TRIM, 0.0008, move |p| {
        let q = p - o;
        let d = own(p);
        let along = (open(q) - 0.0045).abs().min((q.y - low(q) - 0.006).abs()) - 0.0050;
        edge(
            (d - 0.0024).max(-0.0040 - d),
            along.max(-open(q)).max(low(q) - q.y),
            0.0018,
        )
    });
    // And so is a band round the brow, with its rivets.
    let own = steel.clone();
    f.add(TRIM, 0.0008, move |p| {
        let q = p - o;
        let d = own(p);
        edge(
            (d - 0.0022).max(-0.003 - d),
            (q.y - 0.010).abs() - 0.0065,
            0.0016,
        )
    });
    // The plume: out of a socket behind the top, up, and down the back.
    let mut g = on.form([0.06, 0.12, 0.25, 0.32, 0.06], 0.0024);
    let line: Vec<Vec3> = {
        let through = [
            Vec3::new(0.0, on.h + 0.020, -0.020),
            Vec3::new(0.0, on.h + 0.072, -0.040),
            Vec3::new(0.0, on.h + 0.092, -0.095),
            Vec3::new(0.0, on.h + 0.058, -0.160),
            Vec3::new(0.0, on.h - 0.020, -0.200),
            Vec3::new(0.0, on.h - 0.115, -0.205),
        ];
        (0..=40)
            .map(|i| o + curve(&through, i as f32 / 40.0))
            .collect()
    };
    g.add(STRAP, 0.0, move |p| {
        let (mut best, mut t, mut off) = (f32::MAX, 0.0, Vec3::ZERO);
        for (i, w) in line.windows(2).enumerate() {
            let d = w[1] - w[0];
            let u = ((p - w[0]).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let q = p - w[0] - d * u;
            if q.length_squared() < best {
                (best, t, off) = (q.length_squared(), (i as f32 + u) / 40.0, q);
            }
        }
        let r = keyed(
            &[
                (0.0, 0.0085),
                (0.16, 0.021),
                (0.5, 0.033),
                (0.82, 0.026),
                (1.0, 0.004),
            ],
            t,
        );
        let turn = off
            .x
            .atan2(off.with_x(0.0).length() * (off.z * 0.4 + off.y).signum());
        // Hair that parts into strands toward its end.
        let strand = (0.0015 + 0.0040 * t) * (turn * 6.0 + 2.6 * (t * 7.0).sin()).cos()
            + 0.0014 * (turn * 13.0 - t * 9.0).cos();
        let flat = Vec2::new(off.x * 1.25, off.with_x(0.0).length()).length();
        (flat - r - strand * ss(0.04, 0.2, t)) * 0.62
    });
    vec![f, g]
}

/// A samurai's helmet: a ribbed bowl with gilt horns, and plates laced one under
/// the other round the neck.
pub fn kabuto(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let o = on.middle;
    let mut f = on.form([0.20, 0.17, 0.16, 0.24, 0.20], 0.0021);
    let rim = |q: Vec3| 0.000 + 0.04 * q.z;
    let own = on.dome(0.0130, 0.026, 2.15);
    let bowl: Field = field(move |p| {
        let q = p - o;
        let far = Vec2::new(q.x, q.z).length();
        let step = around(q) / PI * 12.0;
        let rib = (step - step.round()).abs() / 12.0 * PI * far;
        own(p) - 0.0034 * bell(rib / 0.0028) * ss(0.018, 0.040, far)
    });
    shell(&mut f, &bowl, 0.0055, move |p| rim(p - o) - (p - o).y);
    // A gilt rose on top, and a gilt edge.
    let top = Vec3::new(0.0, on.h + 0.027, 0.0);
    f.add(METAL, 0.0010, move |p| {
        let q = p - o - top;
        let far = Vec2::new(q.x, q.z).length();
        edge(
            far - 0.019 + 0.0020 * (around(q) * 8.0).cos(),
            q.y.abs() - 0.0052,
            0.0030,
        )
    })
    .near(o + top, 0.03);
    band(&mut f, &on, &bowl, METAL, rim, [-0.001, 0.009], 0.0030);
    // The peak.
    let own = on.clone();
    f.add(MAIN, 0.0020, move |p| {
        let q = p - o;
        let out = own.oval(q, 0.008);
        let mid = rim(q) - 0.42 * out.max(0.0) - 3.0 * q.x * q.x * 0.3 + 0.002;
        let wide = 0.044 * ss(1.35, 0.60, around(q));
        edge(
            (q.y - mid).abs() * 0.92 - 0.0024,
            (out - wide).max(-0.006 - out),
            0.0022,
        )
    });
    // The neck guard: plates in rows, open in front, each a little wider than
    // the one above it, its lacing in the second colour.
    let own = on.clone();
    let row = 0.0300;
    let guard: Field = field(move |p| {
        let q = p - o;
        let at = around(q);
        let down = rim(q) - q.y;
        let k = (down / row).floor().clamp(0.0, 3.0);
        let within = down / row - k;
        let out = 0.0120 + 0.0125 * k + 0.0085 * within + 0.006 * ss(1.6, 2.6, at);
        let open = 1.12 + 0.05 * k;
        let skin = own.oval(q, out);
        edge(
            skin.abs() - 0.0032,
            (-0.004 - down)
                .max(down - 4.0 * row)
                .max((open - at) * 0.11),
            0.0026,
        ) * 0.85
    });
    let own = guard.clone();
    f.add(MAIN, 0.0010, move |p| own(p));
    f.paint(TRIM, move |p| {
        let q = p - o;
        let at = around(q);
        let down = rim(q) - q.y;
        let within = (down / row).rem_euclid(1.0);
        let step = at / 0.105;
        let cord = (step - step.round()).abs() * 0.105 * 0.11 - 0.0030;
        // Cords in pairs, and one row of them along every lower edge.
        let edge = (within - 0.86).abs() * row - 0.0024;
        cord.min(edge)
            .max(0.004 - down)
            .max(-(guard(p) + 0.004))
            .max(1.10 - at)
    });
    // Its uppermost plate turns back beside the temples.
    let own = on.clone();
    f.sheet(TRIM, 0.0014, 0.0026, [16, 20], move |u, v| {
        let at = 1.16 - 0.10 * u;
        let (s, c) = at.sin_cos();
        let foot = Vec3::new(s * (own.a + 0.016), 0.0, c * (own.b + 0.016));
        let out = Vec3::new(0.95, 0.0, -0.18).normalize();
        let roll = (u * 1.5).sin();
        o + foot + out * (0.040 * u.powf(0.8)) - Vec3::Z * (0.022 * u * u)
            + Vec3::Y * (rim(foot) - 0.004 - 0.034 * v * (1.0 - 0.15 * u) + 0.004 * roll)
    })
    .both();
    // The horns, flat, out of a mount over the peak.
    let mut g = on.form([0.16, 0.02, 0.27, -0.03, 0.22], 0.0019);
    let front = Vec3::new(0.0, 0.026, on.b + 0.013);
    let line: Vec<Vec3> = {
        let through = [
            Vec3::new(0.004, 0.006, 0.0050),
            Vec3::new(0.034, 0.020, 0.0110),
            Vec3::new(0.066, 0.062, 0.0140),
            Vec3::new(0.082, 0.118, 0.0100),
            Vec3::new(0.078, 0.182, 0.0020),
        ];
        (0..=30)
            .map(|i| o + front + curve(&through, i as f32 / 30.0))
            .collect()
    };
    g.add(METAL, 0.0, move |p| {
        let (mut best, mut t) = (f32::MAX, 0.0);
        for (i, w) in line.windows(2).enumerate() {
            let d = (w[1] - w[0]).with_z(0.0);
            let from = (p - w[0]).with_z(0.0);
            let u = (from.dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let far = (from - d * u).length_squared();
            if far < best {
                (best, t) = (far, (i as f32 + u) / 30.0);
            }
        }
        let i = ((t * 30.0) as usize).min(29);
        let z = line[i].z + (line[i + 1].z - line[i].z) * (t * 30.0 - i as f32);
        let wide = keyed(
            &[
                (0.0, 0.0060),
                (0.35, 0.0105),
                (0.75, 0.0125),
                (0.93, 0.0085),
                (1.0, 0.002),
            ],
            t,
        );
        edge((p.z - z).abs() - 0.0020, best.sqrt() - wide, 0.0016)
    })
    .both();
    g.add(METAL, 0.0020, move |p| {
        let q = p - o - front - Vec3::new(0.0, 0.004, 0.006);
        edge(
            Vec2::new(q.x, q.y).length() - 0.0180,
            q.z.abs() - 0.0050,
            0.0030,
        )
    });
    g.groove(0.0012, 0.0022, move |p| {
        let q = p - o - front - Vec3::new(0.0, 0.004, 0.006);
        (Vec2::new(q.x, q.y).length() - 0.0115).abs().max(-q.z)
    });
    vec![f, g]
}

/// A scarf laid over the hair and under the chin, its ends wound once round the
/// neck. It is no hat: it lies on the head as a shirt does on the chest.
pub fn headscarf(b: &Body) -> Vec<Form> {
    let on = Block::of(b);
    let (o, neck) = (on.middle, b.neck());
    let (skin, soft) = (b.skin.clone(), b.soft.clone());
    // The chin: going down before the face, where the skin falls back.
    let front = |y: f32| {
        (0..160)
            .map(|i| 0.19 - i as f32 * 0.001)
            .find(|&z| skin.at(Vec3::new(0.0, y, z)) < 0.0)
            .unwrap_or(-0.05)
    };
    let mut chin = o.y - 0.10;
    while chin > neck.y && front(chin - 0.012) > front(chin) - 0.022 {
        chin -= 0.002;
    }
    let mut f = Form::new(
        Vec3::new(-0.20, neck.y - 0.15, -0.20),
        Vec3::new(0.20, o.y + on.h + 0.05, 0.21),
        0.0021,
    );
    let own = on.clone();
    let cloth: Field = field(move |p| {
        let q = p - o;
        // Close over the crown, fuller where the hair is gathered behind.
        let back = bell((q - Vec3::new(0.0, -0.045, -own.b - 0.004)).length() / 0.062);
        let crown = soft.at(p) - 0.0095 - 0.020 * back;
        // Bridging from the jaw to the shoulders, wound loosely.
        let down = p.y - neck.y;
        let at = around(p - neck.with_y(0.0) - Vec3::Z * 0.012);
        let across = keyed(
            &[(-0.06, 0.104), (0.0, 0.080), (0.06, 0.077), (0.14, 0.080)],
            down,
        );
        let along = keyed(
            &[(-0.06, 0.098), (0.0, 0.086), (0.06, 0.080), (0.14, 0.070)],
            down,
        );
        // Three soft turns that climb from the chest to behind the ears, and
        // die out where the cloth lies on the shoulders.
        let turn = down - 0.055 * (at / PI) + 0.006 * (at * 1.7 + 0.6).sin();
        let fold = 0.0036 * (turn * 118.0).sin() * ss(-0.045, 0.0, down);
        let tube = oval(
            Vec2::new(p.x, p.z - neck.z - 0.012),
            Vec2::new(across, along) + fold,
        );
        let tube = tube.max(p.y - chin - 0.004 - 0.075 * ss(0.3, 1.6, at));
        let d = join(crown, tube, 0.044);
        // On the shoulders it lies on what is worn there.
        let lies = soft.at(p) - 0.0150;
        let d = join(d, lies + 0.08 * ss(0.0, 0.07, down), 0.022);
        d - 0.0024 * bell((q.y + 0.03 - 0.45 * q.z) / 0.010) * ss(0.7, 1.4, around(q))
    });
    // It frames the face, from the hairline round the cheeks and under the chin.
    let high = o.y + 0.016;
    let middle = 0.5 * (high + chin - 0.004);
    let open = move |p: Vec3| {
        let half = Vec2::new(0.0640, high - middle);
        let e = Vec2::new(p.x, p.y - middle) / half;
        let g = (e.x.abs().powf(2.3) + e.y.abs().powf(2.3))
            .powf(1.0 / 2.3)
            .max(1e-3);
        ((g - 1.0) * g / (e / half).length().max(1e-3)).max(o.z - p.z)
    };
    // Round the neck it ends before the shoulder turns with the arm.
    let hem = move |p: Vec3| {
        let q = Vec2::new(p.x, p.z - neck.z - 0.010);
        let wide = 0.112 + 0.034 * ss(1.4, 0.0, around(p - neck.with_y(0.0) - Vec3::Z * 0.010));
        let low = neck.y - 0.056 - p.y - 0.9 * (p.z - neck.z + 0.05).max(0.0);
        (q.length() - wide - 0.4 * (p.y - neck.y).max(0.0)).max(low)
    };
    shell(&mut f, &cloth, 0.0045, move |p| hem(p).max(-open(p)));
    // A folded edge round the face, and one along the hem.
    let own = cloth.clone();
    f.add(MAIN, 0.0010, move |p| {
        let d = own(p);
        edge(
            (d - 0.0018).max(-0.0050 - d),
            (open(p) - 0.004).abs() - 0.0052,
            0.0026,
        )
    });
    let own = cloth.clone();
    f.paint(TRIM, move |p| {
        ((hem(p) + 0.013).abs() - 0.0045).max(own(p).abs() - 0.004)
    });
    vec![f]
}
