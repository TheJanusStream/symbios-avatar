//! Shoes, on the left foot; the right one is its image. They stand on soles
//! below the bare foot's floor, and the engine lifts whoever wears them.

use std::f32::consts::TAU;
use std::sync::Arc;

use glam::{Vec2, Vec3};

use super::body::{Body, Wrap, bell, keyed, ss};
use super::form::{Field, Form, Grid, edge, field, join, meet};

/// A shoe's own frame: from the ankle to the toes, outward, and up.
#[derive(Clone, Copy)]
pub(super) struct Foot {
    pub(super) ankle: Vec3,
    pub(super) fore: Vec3,
    pub(super) out: Vec3,
}

impl Foot {
    pub(super) fn new(b: &Body) -> Self {
        let (a, t) = (b.ankle(), b.toe());
        let fore = Vec3::new(t.x - a.x, 0.0, t.z - a.z).normalize();
        Self {
            ankle: Vec3::new(a.x, 0.0, a.z),
            fore,
            out: Vec3::new(fore.z, 0.0, -fore.x),
        }
    }
    pub(super) fn to(&self, p: Vec3) -> (f32, f32, f32) {
        let q = Vec3::new(p.x.abs(), p.y, p.z) - self.ankle;
        (q.dot(self.fore), q.dot(self.out), p.y)
    }
}

/// The distance to a closed outline on the floor, held on a millimetre grid.
#[derive(Clone)]
pub(super) struct Plan {
    low: Vec2,
    size: [usize; 2],
    d: Arc<Vec<f32>>,
}

impl Plan {
    pub(super) fn new(k: &[[f32; 2]]) -> Self {
        let n = k.len();
        let at = |i: usize| Vec2::from(k[i % n]);
        let mut line = Vec::new();
        for i in 0..n {
            let (a, b, c, d) = (at(i + n - 1), at(i), at(i + 1), at(i + 2));
            for s in 0..10 {
                let t = s as f32 / 10.0;
                let (t2, t3) = (t * t, t * t * t);
                line.push(
                    b + ((c - a) * t
                        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
                        + (b * 3.0 - a - c * 3.0 + d) * t3)
                        * 0.5,
                );
            }
        }
        let low = line.iter().fold(Vec2::MAX, |a, b| a.min(*b)) - 0.04;
        let high = line.iter().fold(Vec2::MIN, |a, b| a.max(*b)) + 0.04;
        let size = ((high - low) * 1000.0).to_array().map(|x| x as usize + 1);
        let d = (0..size[0] * size[1])
            .map(|i| {
                let q = low + Vec2::new((i % size[0]) as f32, (i / size[0]) as f32) * 0.001;
                let (mut best, mut inside) = (f32::MAX, false);
                for j in 0..line.len() {
                    let (a, b) = (line[j], line[(j + 1) % line.len()]);
                    let (e, v) = (b - a, q - a);
                    best = best.min(
                        (v - e * (v.dot(e) / e.length_squared()).clamp(0.0, 1.0)).length_squared(),
                    );
                    if (a.y > q.y) != (b.y > q.y) && q.x < e.x * (q.y - a.y) / e.y + a.x {
                        inside = !inside;
                    }
                }
                if inside { -best.sqrt() } else { best.sqrt() }
            })
            .collect();
        Self {
            low,
            size,
            d: Arc::new(d),
        }
    }
    /// Without the ridge down the middle, for what swells over the outline.
    pub(super) fn soft(&self) -> Self {
        let mut d = (*self.d).clone();
        let [n, m] = self.size;
        for _ in 0..70 {
            for step in [1, n] {
                let old = d.clone();
                for i in step..n * m - step {
                    d[i] = 0.25 * old[i - step] + 0.5 * old[i] + 0.25 * old[i + step];
                }
            }
        }
        Self {
            d: Arc::new(d),
            ..self.clone()
        }
    }
    pub(super) fn at(&self, s: f32, u: f32) -> f32 {
        let g = (Vec2::new(s, u) - self.low) * 1000.0;
        let q = g.clamp(
            Vec2::ZERO,
            Vec2::new(self.size[0] as f32, self.size[1] as f32) - 1.001,
        );
        let (i, f) = (q.floor(), q - q.floor());
        let first = i.y as usize * self.size[0] + i.x as usize;
        let line = |k: usize| self.d[first + k] + (self.d[first + k + 1] - self.d[first + k]) * f.x;
        line(0) + (line(self.size[0]) - line(0)) * f.y + (g - q).length() * 0.001
    }
}

pub(super) type Keys = Vec<(f32, f32)>;

/// The upper drawn over a last: an outline, the heights it starts and ends at
/// over the length, and how square its shoulders are.
pub(super) struct Last {
    pub(super) plan: Plan,
    pub(super) base: Keys,
    pub(super) top: Keys,
    pub(super) square: Keys,
    pub(super) wide: f32,
    pub(super) lean: f32,
}

impl Last {
    fn raw(&self, s: f32, u: f32, y: f32) -> f32 {
        let base = keyed(&self.base, s) - 0.004;
        let high = keyed(&self.top, s) - base;
        let e = keyed(&self.square, s);
        let v = ((y - base) / high).max(0.0);
        let a = (1.0 + (self.plan.at(s, u) + self.lean * (y - base).max(0.0)) / self.wide).max(0.0);
        (a.powf(e) + v.powf(e)).powf(1.0 / e) - 1.0
    }
    pub(super) fn at(&self, s: f32, u: f32, y: f32) -> f32 {
        const H: f32 = 0.0015;
        let slope = Vec3::new(
            self.raw(s + H, u, y) - self.raw(s - H, u, y),
            self.raw(s, u + H, y) - self.raw(s, u - H, y),
            self.raw(s, u, y + H) - self.raw(s, u, y - H),
        ) / (2.0 * H);
        self.raw(s, u, y) / slope.length().max(8.0)
    }
}

/// The shaft of a boot as a tube over the calf: the skin there, eased and
/// evened out.
pub(super) fn shaft(
    b: &Body,
    top: f32,
    ease: impl Fn(f32) -> f32 + Send + Sync + 'static,
) -> Field {
    let bare = Wrap::of(&b.skin, 0.06, top + 0.05, true)
        .drop(0.13)
        .smooth(6);
    field(move |p| bare.at(Vec3::new(p.x.abs(), p.y, p.z)) - ease(p.y))
}

/// The box round a pair of shoes as high as `top`.
pub(super) fn room(lift: f32, top: f32, cell: f32) -> Form {
    Form::new(
        Vec3::new(-0.21, -lift - 0.008, -0.14),
        Vec3::new(0.21, top + 0.02, 0.27),
        cell,
    )
}

pub(super) const HIDE: usize = 0;
pub(super) const DARK: usize = 1;
pub(super) const SOLE: usize = 2;
pub(super) const METAL: usize = 3;

/// A sole that follows the seat, and a heel if there is one.
pub(super) fn sole(
    f: &mut Form,
    foot: Foot,
    plan: &Plan,
    seat: Keys,
    lift: f32,
    thick: f32,
    heel: bool,
) {
    let (own, line) = (plan.clone(), seat.clone());
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let high = keyed(&line, s) + 0.0015;
        let low = (high - thick).max(-lift + 0.012 * ss(0.145, 0.225, s).powi(2));
        edge(own.at(s, u) - 0.0040, (y - high).max(low - y), 0.0020)
    });
    if heel {
        let own = plan.clone();
        f.add(SOLE, 0.0, move |p| {
            let (s, u, y) = foot.to(p);
            let high = keyed(&seat, s) - 0.004;
            let t = (high - y).max(0.0);
            edge(
                own.at(s, u) - 0.0032 + 0.08 * t,
                (y - high).max(-lift - y).max(s - 0.006 + 0.10 * t),
                0.0018,
            )
        });
    }
}

/// A buckle: a frame and its pin at `a` along the strap and `v` across it.
pub(super) fn buckle(a: f32, v: f32, half: Vec2) -> f32 {
    let hole = half - 0.0043;
    let ring = edge(a.abs() - half.x, v.abs() - half.y, 0.003).max(-edge(
        a.abs() - hole.x,
        v.abs() - hole.y,
        0.002,
    ));
    ring.min((a.abs() - half.x + 0.001).max(v.abs() - 0.0015))
}

/// Tall riding boots: a stiff shaft to below the knee with a turned top, a
/// strap over the instep and one below the knee, a low heel.
pub fn tall_boots(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.028;
    let foot = Foot::new(b);
    let top = b.knee().y - 0.060;
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.062, 0.003], [-0.050, 0.026], [-0.020, 0.040], [0.020, 0.0440], [0.060, 0.0545], [0.100, 0.0645], [0.135, 0.0645], [0.168, 0.0540],
        [0.196, 0.0300], [0.215, 0.0090], [0.222, -0.0110], [0.214, -0.0290], [0.192, -0.0410], [0.160, -0.0465], [0.125, -0.0455], [0.088, -0.0410],
        [0.050, -0.0370], [0.010, -0.0360], [-0.025, -0.0310], [-0.050, -0.0170],
    ]);
    let seat: Keys = vec![
        (-0.060, 0.001),
        (0.0, -0.001),
        (0.035, -0.008),
        (0.070, -0.0165),
        (0.145, -0.018),
        (0.215, -0.012),
    ];
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: seat.clone(),
        top: vec![(-0.056, 0.095), (0.010, 0.112), (0.038, 0.112), (0.060, 0.0960), (0.082, 0.0790), (0.108, 0.0650), (0.140, 0.0530), (0.172, 0.0440), (0.222, 0.0330)],
        square: vec![(0.0, 3.2), (0.06, 2.6), (0.12, 2.7), (0.20, 2.6)],
        wide: 0.038,
        lean: 0.09,
    };
    let tube = shaft(b, top, |y| {
        0.0100 + 0.004 * ss(0.20, 0.34, y) + 0.006 * bell((y - 0.10) / 0.05)
    });
    let skin = b.skin.clone();
    let low = seat.clone();
    // The top edge dips behind the knee.
    let line = move |p: Vec3| p.y - top - 0.16 * (p.z - 0.005);
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        let d = join(last.at(s, u, y), meet(tube(p), 0.050 - y, 0.02), 0.032);
        let d = join(d, skin.at(q) - 0.0050, 0.014).max(keyed(&low, s) - 0.002 - y);
        // Creases over the instep and round the ankle.
        let bend = bell(u / 0.042) * ss(-0.02, 0.03, s);
        let slump = |at: f32, tilt: f32, high: f32| high * bell((y - at - tilt * s) / 0.0095);
        let arch = y + 0.25 * u.abs();
        d + bend * (0.0030 * bell((arch - 0.104) / 0.0085) - 0.0024 * bell((arch - 0.122) / 0.0085))
            - slump(0.150, 0.35, 0.0024)
            + slump(0.170, 0.30, 0.0022)
            - slump(0.192, -0.25, 0.0020)
    });
    let mut f = room(LIFT, top + 0.02, 0.0018);
    let own = upper.clone();
    f.add(HIDE, 0.0, move |p| edge(own(p), line(p), 0.0028));
    // Hollow above, so that one looks into the shaft.
    let own = upper.clone();
    f.cut(0.002, move |p| (own(p) + 0.0050).max(top - 0.050 - p.y));
    let own = upper.clone();
    f.paint(DARK, move |p| (own(p) + 0.0025).max(top - 0.080 - p.y));
    // The turned top, a stay down the back, seams at the inside and the toe.
    let own = upper.clone();
    f.add(DARK, 0.0008, move |p| {
        let turned = (line(p) - 0.0015).max(-0.062 - line(p) + 0.010 * bell(p.z / 0.03));
        edge((own(p) - 0.0034).max(-0.004 - own(p)), turned, 0.0026)
    });
    let own = upper.clone();
    f.add(DARK, 0.0, move |p| {
        let (s, u, _) = foot.to(p);
        edge(
            (own(p) - 0.0016).max(-0.004 - own(p)),
            ((u - 0.002).abs() - 0.0100)
                .max(s + 0.015)
                .max(line(p) + 0.066),
            0.0012,
        )
    });
    let own = upper.clone();
    f.groove(0.0016, 0.0022, move |p| {
        let (s, u, y) = foot.to(p);
        (own(p).abs() - 0.002)
            .max((s + 0.012).abs())
            .max(u)
            .max(0.120 - y)
            .max(line(p) + 0.066)
    });
    let own = upper.clone();
    f.groove(0.0016, 0.0020, move |p| {
        let (s, u, _) = foot.to(p);
        (own(p).abs() - 0.002).max((s - 0.128 + 7.0 * (u - 0.006).powi(2)).abs())
    });
    // The straps, and their buckles on the outside.
    for (at, tilt, wide) in [(0.118f32, 0.10f32, 0.0095f32), (top - 0.092, 0.05, 0.0090)] {
        let band = move |p: Vec3| {
            let (s, _, y) = foot.to(p);
            y - at - tilt * (s - 0.01)
        };
        let own = upper.clone();
        f.add(DARK, 0.0010, move |p| {
            edge(
                (own(p) - 0.0040).max(-0.003 - own(p)),
                band(p).abs() - wide,
                0.0018,
            )
        });
        let own = upper.clone();
        f.add(METAL, 0.0, move |p| {
            let (s, u, _) = foot.to(p);
            edge(
                (own(p) - 0.0078).max(0.0015 - own(p)),
                buckle(s - 0.004, band(p), Vec2::new(0.0120, 0.0140)).max(-u),
                0.0012,
            )
        });
    }
    sole(&mut f, foot, &plan, seat, LIFT, 0.0095, true);
    vec![f]
}

/// Sandals: a leather sole, straps over the toes and the instep, one round
/// the ankle and one up the front.
pub fn sandals(b: &Body) -> Vec<Form> {
    const LIFT: f32 = 0.016;
    let foot = Foot::new(b);
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.056, 0.002], [-0.045, 0.023], [-0.018, 0.034], [0.020, 0.0370], [0.060, 0.0450], [0.095, 0.0530], [0.122, 0.0530], [0.149, 0.0440],
        [0.172, 0.0290], [0.186, 0.0090], [0.191, -0.0110], [0.185, -0.0270], [0.168, -0.0370], [0.144, -0.0410], [0.115, -0.0385], [0.080, -0.0335],
        [0.045, -0.0290], [0.010, -0.0290], [-0.022, -0.0250], [-0.045, -0.0140],
    ]);
    let grid: Arc<Grid> = Arc::new(b.skin.softer(3));
    let skin: Field = field(move |p| grid.at(Vec3::new(p.x.abs(), p.y, p.z)));
    let mut f = room(LIFT, 0.17, 0.0016);
    // The sole, its footbed darker, with a stitched edge.
    let own = plan.clone();
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let low = -LIFT + 0.010 * ss(0.140, 0.205, s).powi(2);
        edge(
            own.at(s, u) + 0.0005,
            (y - 0.0010 - 0.004 * ss(0.150, 0.205, s)).max(low - y),
            0.0022,
        )
    });
    let own = plan.clone();
    f.paint(DARK, move |p| {
        let (s, u, y) = foot.to(p);
        (own.at(s, u) + 0.0050).max(-0.003 - y)
    });
    f.groove(0.0014, 0.0016, move |p| {
        let (s, u, y) = foot.to(p);
        (y + 0.0070).abs().max(plan.at(s, u).abs() - 0.012)
    });
    // Straps lie on the skin; each is a slab between two planes.
    let strap = |f: &mut Form, wide: f32, at: fn(f32, f32, f32) -> f32| {
        let skin = skin.clone();
        f.add(HIDE, 0.0008, move |p| {
            let (s, u, y) = foot.to(p);
            edge(
                (skin(p) - 0.0052).max(-0.003 - skin(p)),
                at(s, u, y).abs() - wide,
                0.0018,
            )
            .max(-0.006 - y)
        });
    };
    strap(&mut f, 0.0110, |s, u, _| s - 0.118 + 0.30 * u + 3.0 * u * u);
    strap(&mut f, 0.0090, |s, u, y| {
        s - 0.072 + 0.12 * (y - 0.05) + 0.25 * u
    });
    strap(&mut f, 0.0080, |s, _, y| y - 0.098 + 0.10 * s);
    strap(&mut f, 0.0075, |s, _, y| y - 0.040 - 0.95 * (s + 0.040));
    // One up the front, from the toes to the ankle.
    let own = skin.clone();
    f.add(HIDE, 0.0010, move |p| {
        let (s, u, y) = foot.to(p);
        let run = ((u - 0.004).abs() - 0.0055)
            .max(0.030 - s)
            .max(s - 0.150)
            .max(y - 0.106)
            .max(0.012 - y);
        edge((own(p) - 0.0062).max(-0.003 - own(p)), run, 0.0018)
    });
    f.add(METAL, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let ring = buckle(s + 0.004, y - 0.098 + 0.10 * s, Vec2::new(0.0100, 0.0120));
        edge(
            (skin(p) - 0.0086).max(0.001 - skin(p)),
            ring.max(-u),
            0.0012,
        )
    });
    vec![f]
}

/// Boots of a suit from another century: hard shells over a soft sock, a
/// bright line round the sole, a cuff up the calf.
pub fn tech_boots(b: &Body) -> Vec<Form> {
    const LINE: usize = 3;
    const LIFT: f32 = 0.036;
    let foot = Foot::new(b);
    let top = 0.255;
    #[rustfmt::skip]
    let plan = Plan::new(&[
        [-0.070, 0.002], [-0.057, 0.030], [-0.022, 0.0440], [0.022, 0.0490], [0.062, 0.0570], [0.102, 0.0640], [0.140, 0.0620], [0.174, 0.0510],
        [0.202, 0.0320], [0.220, 0.0100], [0.226, -0.0120], [0.218, -0.0320], [0.196, -0.0450], [0.164, -0.0510], [0.126, -0.0500], [0.088, -0.0455],
        [0.050, -0.0420], [0.010, -0.0410], [-0.026, -0.0360], [-0.057, -0.0200],
    ]);
    #[rustfmt::skip]
    let last = Last {
        plan: plan.soft(),
        base: vec![(-0.06, -0.004), (0.2, 0.0)],
        top: vec![(-0.06, 0.110), (0.022, 0.118), (0.050, 0.108), (0.070, 0.0935), (0.092, 0.0790), (0.118, 0.0665), (0.150, 0.0560), (0.182, 0.0480), (0.226, 0.0380)],
        square: vec![(0.0, 4.0), (0.06, 2.8), (0.12, 2.6), (0.20, 3.0)],
        wide: 0.042,
        lean: 0.09,
    };
    let tube = shaft(b, top, |y| 0.0135 + 0.003 * ss(0.12, 0.25, y));
    let skin = b.skin.clone();
    let line = move |p: Vec3| p.y - top - 0.22 * (p.z - 0.01);
    let upper: Field = field(move |p| {
        let (s, u, y) = foot.to(p);
        let q = Vec3::new(p.x.abs(), p.y, p.z);
        let d = join(last.at(s, u, y), meet(tube(p), 0.050 - y, 0.02), 0.030);
        join(d, skin.at(q) - 0.0060, 0.014).max(-0.005 - y)
    });
    // The hard shells: over the toes, round the heel, up the shin.
    let shells = move |p: Vec3| -> f32 {
        let (s, u, y) = foot.to(p);
        let toe = 0.130 - 2.5 * u * u - s;
        let heel = (s + 0.004 + 0.55 * (y - 0.045)).max(y - 0.130 - 0.5 * s);
        let shin = (u.abs() - 0.034 - 0.02 * bell((y - 0.20) / 0.05))
            .max(0.118 + 0.10 * (s - 0.05) + 0.4 * u.abs() - y)
            .max(0.004 - s);
        toe.min(heel).min(shin)
    };
    let mut f = room(LIFT, top + 0.03, 0.0017);
    let own = upper.clone();
    f.add(DARK, 0.0, move |p| {
        // The sock between them is ribbed.
        let (s, _, y) = foot.to(p);
        let rib = 0.0010 * ((y + 0.35 * s) / 0.0115 * TAU).cos() * ss(0.0, 0.006, shells(p));
        edge(own(p) - rib, line(p), 0.0030)
    });
    let own = upper.clone();
    f.cut(0.002, move |p| (own(p) + 0.0050).max(top - 0.040 - p.y));
    let own = upper.clone();
    f.add(HIDE, 0.0004, move |p| {
        edge(
            (own(p) - 0.0052).max(-0.003 - own(p)),
            shells(p).max(line(p) + 0.004),
            0.0030,
        )
    });
    let own = upper.clone();
    f.add(HIDE, 0.0004, move |p| {
        edge(
            (own(p) - 0.0060).max(-0.003 - own(p)),
            (line(p) - 0.0030).max(-0.026 - line(p)),
            0.0030,
        )
    });
    // Bright inlays on the shin and at the heel.
    let own = upper.clone();
    f.add(LINE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let shin = (u.abs() - 0.0035)
            .max(0.150 - y)
            .max(y - 0.215)
            .max(0.02 - s);
        let heel = (y - 0.070 - 0.10 * s).abs().max(s + 0.030) - 0.0030;
        edge((own(p) - 0.0066).max(-own(p)), shin.min(heel), 0.0014)
    });
    // A deep sole in two layers with the line between them, cut into lugs.
    let rise = |s: f32| 0.016 * ss(0.140, 0.226, s).powi(2);
    let own = plan.clone();
    f.add(SOLE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        let low = -LIFT + rise(s) + 0.006 * bell((s - 0.040) / 0.026);
        let turn = (s / 0.026).rem_euclid(1.0);
        let lug = 0.0030 * ss(-0.012, -0.018, y) * ss(0.25, 0.45, turn) * ss(1.0, 0.8, turn);
        edge(
            own.at(s, u) - 0.0075 - lug,
            (y - 0.010 - 0.5 * rise(s)).max(low - y),
            0.0030,
        )
    });
    f.add(LINE, 0.0, move |p| {
        let (s, u, y) = foot.to(p);
        edge(
            plan.at(s, u) - 0.0105,
            (y + 0.004 - 0.6 * rise(s)).abs() - 0.0026,
            0.0016,
        )
    });
    vec![f]
}
