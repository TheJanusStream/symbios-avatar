//! The figure a garment is sculpted on, as a tailor measures it: the distance
//! to its skin, cloth hanging from its trunk, its arm as a line with a reach
//! all round, and cloth drawn round its legs.

use std::f32::consts::TAU;
use std::sync::Arc;

use glam::{Vec2, Vec3};
use rayon::prelude::*;

use super::form::{Field, Form, Grid, field};
use crate::bind::{Figure, Head};
use crate::mesh::Mesh;

/// From 0 at `a` to 1 at `b`, eased.
pub fn ss(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A bump of width one.
pub fn bell(x: f32) -> f32 {
    (-x * x).exp()
}

/// A value along keyed places in rising order, eased between them.
pub fn keyed(keys: &[(f32, f32)], x: f32) -> f32 {
    if x <= keys[0].0 {
        return keys[0].1;
    }
    for w in keys.windows(2) {
        if x < w[1].0 {
            return w[0].1 + (w[1].1 - w[0].1) * ss(w[0].0, w[1].0, x);
        }
    }
    keys[keys.len() - 1].1
}

/// Keys whose places are counted from `by`.
pub fn from(keys: &[(f32, f32)], by: f32) -> Vec<(f32, f32)> {
    keys.iter().map(|(at, value)| (at + by, *value)).collect()
}

pub struct Body {
    pub man: bool,
    /// The skin, and the skin without its small hollows.
    pub skin: Arc<Grid>,
    pub soft: Arc<Grid>,
    pub arm: Arc<Arm>,
    joints: Vec<Vec3>,
    /// What a hat is made to.
    pub head: Head,
    /// The left arm from the middle of its lower half on, to measure the hand
    /// by when somebody asks.
    hand: Mesh,
}

impl Body {
    pub fn of(figure: &Figure, man: bool) -> Self {
        let skin = Arc::new(Grid::of(&figure.skin, 0.005, 0.10, 0));
        let soft = Arc::new(skin.softer(6));
        let arm = Arc::new(Arm::new(&skin, &figure.joints));
        Self {
            man,
            skin,
            soft,
            arm,
            joints: figure.joints.clone(),
            head: figure.head,
            hand: {
                let from = figure.joints[34] * 0.55 + figure.joints[29] * 0.45;
                let way = (figure.joints[34] - figure.joints[29]).normalize();
                let skin = &figure.skin;
                skin.only(|t| {
                    skin.corners(t)
                        .iter()
                        .all(|p| (*p - from).dot(way) > 0.0 && p.x > 0.3)
                })
            },
        }
    }
    /// The distance to the skin of the left hand, finely enough for fingers.
    pub fn hand(&self) -> Arc<Grid> {
        Arc::new(Grid::of(&self.hand, 0.0018, 0.05, 0))
    }
    /// A joint of the figure's rig.
    pub fn joint(&self, k: usize) -> Vec3 {
        self.joints[k]
    }
    pub fn neck(&self) -> Vec3 {
        self.joints[10]
    }
    pub fn shoulder(&self) -> Vec3 {
        self.joints[17]
    }
    /// The height every measure of a garment is counted from.
    pub fn hip(&self) -> f32 {
        self.joints[0].y
    }
    pub fn crotch(&self) -> f32 {
        self.joints[3].y - 0.13
    }
    pub fn knee(&self) -> Vec3 {
        self.joints[6]
    }
    pub fn ankle(&self) -> Vec3 {
        self.joints[9]
    }
    pub fn toe(&self) -> Vec3 {
        self.joints[31]
    }

    /// Nothing worn on the trunk goes above this: below nought under the chin.
    pub fn chin(&self) -> impl Fn(Vec3) -> f32 + Send + Sync + Copy + 'static {
        let y = self.neck().y;
        move |p| (p.y + 0.9 * p.z.max(0.0) - y - 0.10) * 0.74
    }

    /// The skin below the chin and up to the wrists.
    pub fn flesh(&self, soft: bool) -> Field {
        let grid = if soft {
            self.soft.clone()
        } else {
            self.skin.clone()
        };
        let chin = self.chin();
        let out = self.joints[34].x - 0.03;
        field(move |p| {
            let x = p.x.abs();
            grid.at(p).max(chin(p)).max(x - out)
        })
    }

    /// The trunk as hanging cloth sees it: every level the hull of the body
    /// there, no narrower than the level above allows. `lean` is how far, in
    /// metres a metre, the cloth may draw in on its way down: at the front,
    /// the sides, the back. `hull` is how much of the hollows it bridges.
    pub fn drape(&self, armhole: f32, lean: [f32; 3], hull: f32, low: f32) -> Arc<Grid> {
        const N: usize = 96;
        const C: f32 = 0.005;
        const NX: usize = 124;
        const NZ: usize = 84;
        let (neck, arm) = (self.neck(), self.shoulder());
        let top = neck.y + 0.11;
        let levels = ((top - low) / C) as usize;
        let way: Vec<(f32, f32)> = (0..N)
            .map(|i| (i as f32 / N as f32 * TAU).sin_cos())
            .collect();
        let chin = self.chin();
        let skin = self.skin.clone();
        let trunk = move |p: Vec3| p.x.abs() - armhole - (arm.y - 0.13 - p.y).max(0.0) * 0.6;
        let only = |p: Vec3| skin.at(p).max(trunk(p)).max(chin(p));
        let at = |q: usize, y: f32| {
            Vec3::new(
                ((q % NX) as f32 - NX as f32 * 0.5) * C,
                y,
                ((q / NX) as f32 - NZ as f32 * 0.5) * C,
            )
        };
        let mut reach: Vec<[f32; N]> = (0..levels)
            .into_par_iter()
            .map(|r| {
                let y = low + r as f32 * C;
                let mut out = [-1.0f32; N];
                let d: Vec<f32> = (0..NX * NZ).map(|q| only(at(q, y))).collect();
                for q in (0..NX * (NZ - 1)).filter(|q| q % NX + 1 < NX) {
                    for s in [1, NX] {
                        if (d[q] < 0.0) != (d[q + s] < 0.0) {
                            let p = at(q, y).lerp(at(q + s, y), d[q] / (d[q] - d[q + s]));
                            for (v, u) in out.iter_mut().zip(&way) {
                                *v = v.max(p.x * u.0 + p.z * u.1);
                            }
                        }
                    }
                }
                out
            })
            .collect();
        for r in (0..levels - 1).rev() {
            for i in 0..N {
                let (s, c) = way[i];
                let l = lean[1] * s * s + if c > 0.0 { lean[0] } else { lean[2] } * c * c;
                reach[r][i] = reach[r][i].max(reach[r + 1][i] - l * C);
            }
        }
        for n in 0..40 {
            let old = reach.clone();
            let to = if n < 6 {
                levels - 1
            } else {
                ((arm.y - 0.12 - low) / C) as usize
            };
            for r in 1..to {
                for i in 0..N {
                    if old[r + 1][i] > -0.9 {
                        reach[r][i] = 0.25 * old[r - 1][i] + 0.5 * old[r][i] + 0.25 * old[r + 1][i];
                    }
                }
            }
        }
        let grid = self.skin.clone();
        let mut form = Form::new(
            Vec3::new(-0.36, low - 0.03, -0.26),
            Vec3::new(0.36, top + 0.03, 0.30),
            0.006,
        );
        form.add(0, 0.0, move |p| {
            let y = ((p.y - low) / C).clamp(0.0, levels as f32 - 1.001);
            let (r, f) = (y as usize, y.fract());
            let mut d = f32::MIN;
            for i in 0..N {
                d = d.max(
                    p.x * way[i].0 + p.z * way[i].1
                        - reach[r][i]
                        - (reach[r + 1][i] - reach[r][i]) * f,
                );
            }
            let own = grid.at(p).max(trunk(p));
            (own + (d - own) * hull).max(low - p.y).max(chin(p))
        });
        Arc::new(Grid::of(&form.mesh(), 0.005, 0.10, 3))
    }
}

/// The arm as a line with a reach all round. A place on it is how far down
/// from the shoulder, in metres, and an angle: 0 outside, 90 in front, 180
/// inside, -90 behind.
pub struct Arm {
    line: Vec<Vec3>,
    down: Vec<f32>,
    reach: Vec<[f32; 24]>,
    /// Where the elbow and the wrist lie on it.
    pub elbow: f32,
    pub wrist: f32,
}

/// Where a place lies about the arm.
#[derive(Clone, Copy)]
pub struct Along {
    pub down: f32,
    pub off: f32,
    pub angle: f32,
    /// How far out the skin is there.
    pub reach: f32,
}

impl Arm {
    fn new(skin: &Grid, joints: &[Vec3]) -> Self {
        const N: usize = 44;
        let (a, e, h) = (joints[17], joints[29], joints[34]);
        let end = h + (h - e).normalize() * 0.03;
        let mut line: Vec<Vec3> = (0..=N)
            .map(|i| {
                let t = i as f32 / N as f32 * 2.0;
                if t < 1.0 {
                    a.lerp(e, t)
                } else {
                    e.lerp(end, t - 1.0)
                }
            })
            .collect();
        for _ in 0..12 {
            let old = line.clone();
            for i in 1..N {
                line[i] = old[i] * 0.5 + (old[i - 1] + old[i + 1]) * 0.25;
            }
        }
        let mut down = vec![0.0];
        for w in line.windows(2) {
            down.push(down[down.len() - 1] + w[0].distance(w[1]));
        }
        let mut arm = Self {
            line,
            down,
            reach: Vec::new(),
            elbow: a.distance(e),
            wrist: a.distance(e) + e.distance(h),
        };
        let mut reach: Vec<[f32; 24]> = (0..=N)
            .map(|i| {
                let (_, out, front) = arm.frame(i);
                std::array::from_fn(|k| {
                    let (s, c) = (k as f32 / 24.0 * TAU).sin_cos();
                    let way = out * c + front * s;
                    let mut t = 0.012;
                    while t < 0.11 && skin.at(arm.line[i] + way * t) < 0.0 {
                        t += 0.0005;
                    }
                    t
                })
            })
            .collect();
        for _ in 0..5 {
            let old = reach.clone();
            for i in 0..=N {
                for k in 0..24 {
                    let beside = old[i.max(1) - 1][k]
                        + old[(i + 1).min(N)][k]
                        + old[i][(k + 1) % 24]
                        + old[i][(k + 23) % 24];
                    reach[i][k] = 0.4 * old[i][k] + 0.15 * beside;
                }
            }
        }
        arm.reach = reach;
        arm
    }

    /// Down the arm, out of it, and to the front of it.
    fn frame(&self, i: usize) -> (Vec3, Vec3, Vec3) {
        let n = self.line.len() - 1;
        let down = (self.line[(i + 1).min(n)] - self.line[i.max(1) - 1]).normalize();
        let out = (Vec3::Y - down * down.y).normalize();
        (down, out, -down.cross(out))
    }

    pub fn find(&self, p: Vec3) -> Along {
        let p = Vec3::new(p.x.abs(), p.y, p.z);
        let last = self.line.len() - 2;
        let mut best = (f32::MAX, 0, 0.0);
        for i in 0..=last {
            let (a, d) = (self.line[i], self.line[i + 1] - self.line[i]);
            let t = ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0);
            let far = (p - a - d * t).length_squared();
            if far < best.0 {
                best = (far, i, t);
            }
        }
        let (far, i, f) = best;
        let (down, out, front) = self.frame(if f > 0.5 { i + 1 } else { i });
        let q = p - self.line[i].lerp(self.line[i + 1], f);
        let angle = q.dot(front).atan2(q.dot(out));
        let past = if (i == last && f >= 1.0) || (i == 0 && f <= 0.0) {
            q.dot(down)
        } else {
            0.0
        };
        let x = angle.rem_euclid(TAU) / TAU * 24.0;
        let (k, g) = (x as usize % 24, x.fract());
        let reach =
            |i: usize| self.reach[i][k] + (self.reach[i][(k + 1) % 24] - self.reach[i][k]) * g;
        Along {
            down: self.down[i] + (self.down[i + 1] - self.down[i]) * f + past,
            off: if i == 0 {
                far.sqrt()
            } else {
                (far - past * past).max(0.0).sqrt()
            },
            angle,
            reach: reach(i) + (reach(i + 1) - reach(i)) * f,
        }
    }

    /// How far down the arm, or -1 where the place is not the arm's.
    pub fn along(&self, p: Vec3) -> f32 {
        let at = self.find(p);
        if at.off - at.reach < 0.10 {
            at.down
        } else {
            -1.0
        }
    }

    /// A place on the line, and the way out of it at an angle in degrees.
    pub fn spot(&self, down: f32, angle: f32) -> (Vec3, Vec3) {
        let i = self
            .down
            .iter()
            .take_while(|s| **s < down)
            .count()
            .clamp(1, self.down.len() - 1);
        let f = ((down - self.down[i - 1]) / (self.down[i] - self.down[i - 1])).clamp(0.0, 1.0);
        let (_, out, front) = self.frame(i);
        let (s, c) = angle.to_radians().sin_cos();
        (self.line[i - 1].lerp(self.line[i], f), out * c + front * s)
    }
}

/// How many ways round a leg cloth is measured in.
const N: usize = 64;

/// Cloth drawn round a leg or both hips: at every height the tightest outline
/// without a hollow, held as its reach in 64 ways. The first way is outward
/// on the left leg, a quarter on is the front.
#[derive(Clone)]
pub struct Wrap {
    low: f32,
    step: f32,
    rows: Vec<[f32; N]>,
    way: [Vec2; N],
}

impl Wrap {
    pub fn of(skin: &Grid, low: f32, high: f32, leg: bool) -> Self {
        const STEP: f32 = 0.010;
        let way: [Vec2; N] = std::array::from_fn(|i| Vec2::from_angle(i as f32 / N as f32 * TAU));
        let rows = (0..((high - low) / STEP).ceil() as usize + 1)
            .into_par_iter()
            .map(|k| {
                let y = low + k as f32 * STEP;
                let mut row = [-1.0f32; N];
                for i in 0..135 {
                    let x = -0.27 + i as f32 * 0.004;
                    if leg && x < 0.002 {
                        continue;
                    }
                    for j in 0..110 {
                        let z = -0.20 + j as f32 * 0.004;
                        let d = skin
                            .at(Vec3::new(x, y, z))
                            .min(skin.at(Vec3::new(-x, y, z)));
                        if d < 0.0 {
                            for (own, way) in row.iter_mut().zip(&way) {
                                *own = own.max(way.dot(Vec2::new(x, z)) - d);
                            }
                        }
                    }
                }
                row
            })
            .collect();
        Self {
            low,
            step: STEP,
            rows,
            way,
        }
    }
    fn y(&self, k: usize) -> f32 {
        self.low + k as f32 * self.step
    }
    /// So much looser, by height and way.
    pub fn ease(mut self, by: impl Fn(f32, Vec2) -> f32) -> Self {
        for k in 0..self.rows.len() {
            for i in 0..N {
                self.rows[k][i] += by(self.y(k), self.way[i]);
            }
        }
        self
    }
    /// Over a tube of ellipses too: keys of height, middle and half width
    /// across and along.
    pub fn tube(mut self, keys: &[[f32; 5]]) -> Self {
        for k in 0..self.rows.len() {
            let y = self.y(k);
            if y > keys[keys.len() - 1][0] {
                break;
            }
            let [x, z, a, b]: [f32; 4] = std::array::from_fn(|j| {
                keyed(
                    &keys.iter().map(|q| (q[0], q[j + 1])).collect::<Vec<_>>(),
                    y,
                )
            });
            for i in 0..N {
                let w = self.way[i];
                self.rows[k][i] = self.rows[k][i].max(w.x * x + w.y * z + (w.x * a).hypot(w.y * b));
            }
        }
        self
    }
    /// Below `y` the outline there goes on down, so that the foot does not count.
    pub fn drop(mut self, y: f32) -> Self {
        let k = ((y - self.low) / self.step).round() as usize;
        for i in 0..k {
            self.rows[i] = self.rows[k];
        }
        self
    }
    /// Never closer than `least` to what `other` wraps.
    pub fn over(mut self, other: &Self, least: f32) -> Self {
        for (own, other) in self.rows.iter_mut().zip(&other.rows) {
            for i in 0..N {
                own[i] = own[i].max(other[i] + least);
            }
        }
        self
    }
    /// Widens a leg toward what the hips wrap, wholly from `full` up and not at
    /// all below `none`: one half of that is then what the leg grows out of,
    /// and nobody sees where the one cloth ends and the other begins.
    pub fn meets(mut self, hips: &Self, none: f32, full: f32) -> Self {
        let last = hips.rows.len() - 1;
        for k in 0..self.rows.len() {
            let y = self.y(k);
            let t = ss(none, full, y);
            let row =
                &hips.rows[(((y - hips.low) / hips.step).round().max(0.0) as usize).min(last)];
            for i in 0..N {
                let w = self.way[i];
                // Toward the other leg the half ends at the midline.
                let half = if w.x >= 0.0 {
                    row[i]
                } else {
                    w.y.abs() * row[if w.y > 0.0 { N / 4 } else { 3 * N / 4 }]
                };
                self.rows[k][i] += (half - self.rows[k][i]) * t;
            }
        }
        self
    }
    /// On the inside of the leg as `other`: a chord from the crotch down
    /// would run through the other leg.
    pub fn inside(mut self, other: &Self) -> Self {
        for k in 0..self.rows.len() {
            for i in 0..N {
                let t = ss(-0.35, 0.90, -self.way[i].x);
                self.rows[k][i] += (other.rows[k][i] - self.rows[k][i]) * t;
            }
        }
        self
    }
    /// Cloth spans from one swelling to the next, up to `reach` metres apart.
    pub fn span(mut self, reach: f32) -> Self {
        let old = self.rows.clone();
        let (m, n) = ((reach / self.step) as usize, old.len());
        for i in 0..N {
            for k in 0..n {
                for a in k.saturating_sub(m)..k {
                    for b in k + 1..(a + m + 1).min(n) {
                        let line =
                            old[a][i] + (old[b][i] - old[a][i]) * (k - a) as f32 / (b - a) as f32;
                        self.rows[k][i] = self.rows[k][i].max(line);
                    }
                }
            }
        }
        self
    }
    pub fn smooth(mut self, times: usize) -> Self {
        for _ in 0..times {
            let old = self.rows.clone();
            for k in 1..old.len() - 1 {
                for i in 0..N {
                    let round = |k: usize| {
                        0.25 * old[k][(i + N - 1) % N]
                            + 0.5 * old[k][i]
                            + 0.25 * old[k][(i + 1) % N]
                    };
                    self.rows[k][i] = 0.25 * round(k - 1) + 0.5 * round(k) + 0.25 * round(k + 1);
                }
            }
        }
        self
    }
    pub fn at(&self, p: Vec3) -> f32 {
        let t = ((p.y - self.low) / self.step).clamp(0.0, self.rows.len() as f32 - 1.001);
        let (k, t) = (t as usize, t.fract());
        let (a, b) = (&self.rows[k], &self.rows[k + 1]);
        let q = Vec2::new(p.x, p.z);
        let own: [f32; N] = std::array::from_fn(|i| self.way[i].dot(q) - a[i] - (b[i] - a[i]) * t);
        let i = (0..N).fold(0, |best, i| if own[i] > own[best] { i } else { best });
        let (l, r) = (own[(i + N - 1) % N], own[(i + 1) % N]);
        let curve = 2.0 * own[i] - l - r;
        if curve > 1e-7 {
            own[i] + (l - r).powi(2) / (8.0 * curve)
        } else {
            own[i]
        }
    }
}
