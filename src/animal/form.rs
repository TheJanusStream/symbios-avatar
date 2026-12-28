//! What a sculpt is made of: a few round masses run softly into each other,
//! and the distance of any point to the surface they make together.
//!
//! Only the right side is written down. A mass off the middle has its twin on
//! the left, and a point asks both.

use glam::{Quat, Vec3};

use crate::det::DetMath;

/// One section of a [`Shape::Loft`]: its height along the loft, how far its
/// middle lies off the axis (z), its half width, its reach toward +z and -z,
/// and its squareness (2 is an ellipse).
pub(super) type Key = [f32; 6];

/// One mass.
#[derive(Clone, Debug)]
pub(super) enum Shape {
    /// An ellipsoid turned by `turn`.
    Ball { at: Vec3, radii: Vec3, turn: Quat },
    /// A round cone from `a` to `b`, squeezed across by `wide` (1 is round).
    Cone {
        a: Vec3,
        b: Vec3,
        ra: f32,
        rb: f32,
        wide: f32,
    },
    /// Sections strung on a smooth curve along the frame's y axis, closed by a
    /// dome at each end.
    Loft {
        from: Vec3,
        turn: Quat,
        keys: Vec<Key>,
        slopes: Vec<Key>,
    },
}

/// How a mass meets what stands before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Join {
    /// It is added.
    Add,
    /// It is taken away.
    Cut,
}

#[derive(Clone, Debug)]
struct Mass {
    shape: Shape,
    blend: f32,
    join: Join,
    /// It stands on the middle and has no twin.
    middle: bool,
    /// A ball round it, and how short its distance may fall outside that.
    centre: Vec3,
    reach: f32,
    short: f32,
}

/// A form: its masses in the order they are laid.
#[derive(Clone, Debug, Default)]
pub(super) struct Form {
    masses: Vec<Mass>,
}

impl Form {
    /// Lays one more mass, `blend` the width it runs into the others over.
    pub fn lay(&mut self, shape: Shape, blend: f32, join: Join, middle: bool) {
        let (centre, reach) = shape.bound();
        let short = shape.shortfall();
        self.masses.push(Mass {
            shape,
            blend,
            join,
            middle,
            centre,
            reach,
            short,
        });
    }

    pub fn ball(&mut self, at: Vec3, radii: Vec3, turn: Quat, blend: f32) {
        self.lay(Shape::Ball { at, radii, turn }, blend, Join::Add, false);
    }

    pub fn cone(&mut self, a: Vec3, b: Vec3, radii: [f32; 2], wide: f32, blend: f32) {
        let [ra, rb] = radii;
        self.lay(Shape::Cone { a, b, ra, rb, wide }, blend, Join::Add, false);
    }

    pub fn loft(&mut self, from: Vec3, turn: Quat, keys: Vec<Key>, blend: f32) {
        let slopes = slopes(&keys);
        let shape = Shape::Loft {
            from,
            turn,
            keys,
            slopes,
        };
        self.lay(shape, blend, Join::Add, true);
    }

    /// How far `at` lies outside the surface; below nought inside it.
    pub fn distance(&self, at: Vec3) -> f32 {
        let twin = Vec3::new(-at.x, at.y, at.z);
        let mut so_far = f32::MAX;
        for mass in &self.masses {
            for at in [Some(at), (!mass.middle).then_some(twin)]
                .into_iter()
                .flatten()
            {
                let off = (at - mass.centre).length() - mass.reach;
                let least = if off > 0.0 { off * mass.short } else { off };
                match mass.join {
                    Join::Add => {
                        if least > so_far + mass.blend {
                            continue;
                        }
                        let own = mass.shape.distance(at);
                        so_far = if so_far == f32::MAX {
                            own
                        } else {
                            blended(so_far, own, mass.blend)
                        };
                    }
                    Join::Cut => {
                        if least > mass.blend - so_far {
                            continue;
                        }
                        so_far = -blended(-so_far, mass.shape.distance(at), mass.blend);
                    }
                }
            }
        }
        so_far
    }

    /// Which way the surface faces near `at`.
    pub fn normal(&self, at: Vec3, step: f32) -> Vec3 {
        [
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(1.0, 1.0, 1.0),
        ]
        .into_iter()
        .map(|corner| corner * self.distance(at + corner * step))
        .sum::<Vec3>()
        .normalize_or_zero()
    }
}

/// The smaller of two distances, run into each other over `width`.
fn blended(a: f32, b: f32, width: f32) -> f32 {
    if width <= 0.0 {
        return a.min(b);
    }
    let share = (0.5 + 0.5 * (b - a) / width).clamp(0.0, 1.0);
    b + (a - b) * share - width * share * (1.0 - share)
}

impl Shape {
    fn distance(&self, at: Vec3) -> f32 {
        match self {
            Self::Ball {
                at: middle,
                radii,
                turn,
            } => {
                let p = turn.inverse() * (at - *middle);
                let near = (p / *radii).length();
                let steep = (p / (*radii * *radii)).length();
                if steep < 1e-9 {
                    -radii.min_element()
                } else {
                    near * (near - 1.0) / steep
                }
            }
            Self::Cone { a, b, ra, rb, wide } => {
                let across = |p: Vec3| Vec3::new(p.x / wide, p.y, p.z);
                round_cone(across(at), across(*a), across(*b), *ra, *rb) * wide.min(1.0)
            }
            Self::Loft {
                from,
                turn,
                keys,
                slopes,
            } => lofted(turn.inverse() * (at - *from), keys, slopes),
        }
    }

    /// The measured distance is never less than this share of the way to the
    /// ball round the mass: an ellipsoid's falls short, and a mass skipped by a
    /// longer measure leaves a crease where the skipping begins.
    fn shortfall(&self) -> f32 {
        match self {
            Self::Ball { radii, .. } => radii.min_element() / radii.max_element(),
            Self::Cone { wide, .. } => wide.min(1.0 / wide),
            Self::Loft { .. } => 0.35,
        }
    }

    fn bound(&self) -> (Vec3, f32) {
        match self {
            Self::Ball { at, radii, .. } => (*at, radii.max_element()),
            Self::Cone { a, b, ra, rb, wide } => (
                (*a + *b) * 0.5,
                (*a - *b).length() * 0.5 + ra.max(*rb) * wide.max(1.0),
            ),
            Self::Loft {
                from, turn, keys, ..
            } => {
                let middle = |key: &Key| Vec3::new(0.0, key[0], key[1]);
                let centre = (middle(&keys[0]) + middle(&keys[keys.len() - 1])) * 0.5;
                let reach = keys
                    .iter()
                    .map(|key| {
                        let wide = Vec3::new(key[2], 0.0, key[3].max(key[4]));
                        (middle(key) - centre).length() + wide.length() * 1.2
                    })
                    .fold(0.0, f32::max);
                (*from + *turn * centre, reach)
            }
        }
    }
}

/// The distance to a cone with round ends (Quilez).
fn round_cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let ba = b - a;
    let long = ba.length_squared();
    let taper = ra - rb;
    let slant = long - taper * taper;
    if slant <= 0.0 {
        return ((p - a).length() - ra).min((p - b).length() - rb);
    }
    let per = 1.0 / long;
    let pa = p - a;
    let y = pa.dot(ba);
    let z = y - long;
    let x2 = (pa * long - ba * y).length_squared();
    let y2 = y * y * long;
    let z2 = z * z * long;
    let k = taper.signum() * taper * taper * x2;
    if z.signum() * slant * z2 > k {
        return (x2 + z2).sqrt() * per - rb;
    }
    if y.signum() * slant * y2 < k {
        return (x2 + y2).sqrt() * per - ra;
    }
    ((x2 * slant * per).sqrt() + y * taper) * per - ra
}

/// The slope of every value at every key: three-point differences over uneven
/// steps, level at both ends so that the domes go on smoothly.
fn slopes(keys: &[Key]) -> Vec<Key> {
    let last = keys.len() - 1;
    (0..=last)
        .map(|i| {
            if i == 0 || i == last {
                return [0.0; 6];
            }
            let (before, after) = (keys[i][0] - keys[i - 1][0], keys[i + 1][0] - keys[i][0]);
            std::array::from_fn(|c| {
                let rising = (keys[i][c] - keys[i - 1][c]) / before.max(1e-6);
                let on = (keys[i + 1][c] - keys[i][c]) / after.max(1e-6);
                (rising * after + on * before) / (before + after)
            })
        })
        .collect()
}

/// The distance to a loft, in its own frame.
fn lofted(p: Vec3, keys: &[Key], slopes: &[Key]) -> f32 {
    let last = keys.len() - 1;
    let y = p.y.clamp(keys[0][0], keys[last][0]);
    let i = keys[1..last].iter().take_while(|key| key[0] < y).count();
    let step = keys[i + 1][0] - keys[i][0];
    let t = ((y - keys[i][0]) / step).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    let stand = [
        2.0 * t3 - 3.0 * t2 + 1.0,
        (t3 - 2.0 * t2 + t) * step,
        3.0 * t2 - 2.0 * t3,
        (t3 - t2) * step,
    ];
    let run = [
        6.0 * (t - t2) / step,
        3.0 * t2 - 4.0 * t + 1.0,
        3.0 * t2 - 2.0 * t,
    ];
    let value = |c: usize| {
        keys[i][c] * stand[0]
            + slopes[i][c] * stand[1]
            + keys[i + 1][c] * stand[2]
            + slopes[i + 1][c] * stand[3]
    };
    let slope = |c: usize| {
        (keys[i + 1][c] - keys[i][c]) * run[0] + slopes[i][c] * run[1] + slopes[i + 1][c] * run[2]
    };
    let z = p.z - value(1);
    let side = if z > 0.0 { 3 } else { 4 };
    let (rx, rz) = (value(2).max(1e-4), value(side).max(1e-4));
    let square = (keys[i][5] + (keys[i + 1][5] - keys[i][5]) * t).max(1.2);
    let (ax, az) = (p.x.abs() / rx, z.abs() / rz);
    let out = (ax.det_powf(square) + az.det_powf(square)).det_powf(1.0 / square);
    let past = (p.y - y).abs();
    if out < 1e-4 && past <= 0.0 {
        return -rx.min(rz);
    }
    let (gx, gz) = if out < 1e-4 {
        (0.0, 0.0)
    } else {
        (
            (ax / out).det_powf(square - 1.0) / rx,
            (az / out).det_powf(square - 1.0) / rz,
        )
    };
    let steep = (gx * gx + gz * gz).sqrt();
    if past > 0.0 {
        // Past an end the loft closes as a dome as high as the end is thick.
        let dome = value(2).min((value(3) + value(4)) * 0.5);
        let on = past / dome;
        let whole = (out * out + on * on).sqrt();
        return (whole - 1.0) * whole / ((out * steep).powi(2) + (on / dome).powi(2)).sqrt();
    }
    // How fast the wall runs outward with the height, here.
    let lean =
        (gx * slope(2) * ax / out + gz * (slope(1) * z.signum() + slope(side) * az / out)) / steep;
    (out - 1.0) / steep / (1.0 + lean * lean).sqrt()
}
