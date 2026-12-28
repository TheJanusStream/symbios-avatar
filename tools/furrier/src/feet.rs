//! The feet: a paw, a hoof, a cloven hoof and a bird's talons, each a piece of its own that a
//! leg stands in. Their lengths are in half widths of the foot; the floor is
//! at nought and the knuckle stands over the middle, [`KNUCKLE`] high.

use glam::{Vec2, Vec3};

use crate::{charts, form, mesh, reduce};

/// How high the knuckle stands over the floor on the piece as it is cut.
pub const KNUCKLE: f32 = 1.4;

/// The step lengths of a foot are rounded in.
pub const STEP: f32 = 1.0 / 6000.0;

/// How large a foot's own part of the sheet is, in texels.
const SHEET: [usize; 2] = [128, 192];

pub struct Foot {
    pub points: Vec<Vec3>,
    /// One on a claw or a hoof's horn, nought on hair.
    pub horn: Vec<bool>,
    pub corners: Vec<(u32, Vec2)>,
    pub triangles: Vec<[u32; 3]>,
}

fn ball(p: Vec3, at: [f32; 3], r: [f32; 3]) -> f32 {
    let p = p - Vec3::from(at);
    let r = Vec3::from(r);
    let near = (p / r).length();
    near * (near - 1.0) / (p / (r * r)).length().max(1e-6)
}

fn cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
    let run = b - a;
    let t = ((p - a).dot(run) / run.length_squared()).clamp(0.0, 1.0);
    p.distance(a + run * t) - (ra + (rb - ra) * t)
}

/// The toes of a paw: how far out and how far on each stands.
const TOES: [(f32, f32); 4] = [(-0.74, 0.58), (-0.27, 1.0), (0.27, 1.0), (0.74, 0.58)];

fn claw((dx, dz): (f32, f32)) -> [Vec3; 2] {
    [
        Vec3::new(dx * 1.09, 0.42, dz + 0.72),
        Vec3::new(dx * 1.12, 0.15, dz + 1.04),
    ]
}

fn paw() -> form::Form {
    let mut of = form::Form::new(Vec3::new(-1.5, -0.1, -1.4), Vec3::new(1.5, 2.5, 2.5), 0.036);
    of.add(0, 0.0, |p| {
        ball(p, [0.0, KNUCKLE - 0.08, 0.10], [0.80, 0.80, 0.92])
    });
    of.add(0, 0.35, |p| ball(p, [0.0, 0.32, -0.15], [0.74, 0.38, 0.64]));
    for (dx, dz) in TOES {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let (root, joint, tip) = (
            at(dx * 0.80, KNUCKLE * 0.72, 0.10),
            at(dx, 0.53, dz + 0.11),
            at(dx * 1.06, 0.33, dz + 0.47),
        );
        of.add(0, 0.085, move |p| {
            cone(p, root, joint, 0.33, 0.37).min(cone(p, joint, tip, 0.37, 0.30))
        });
        let [a, b] = claw((dx, dz));
        of.add(0, 0.05, move |p| cone(p, a, b, 0.115, 0.03));
    }
    // It stands on the floor.
    of.cut(0.10, |p| p.y - 0.02);
    of
}

fn hoof(cloven: bool) -> form::Form {
    let mut of = form::Form::new(Vec3::new(-1.5, -0.1, -1.6), Vec3::new(1.5, 2.6, 2.6), 0.036);
    let lean = 0.62 * (KNUCKLE - 0.95);
    of.add(0, 0.0, |p| ball(p, [0.0, KNUCKLE, 0.0], [0.78, 0.86, 0.84]));
    of.add(0, 0.2, move |p| {
        cone(
            p,
            Vec3::new(0.0, KNUCKLE, 0.05),
            Vec3::new(0.0, 1.0, lean),
            0.62,
            0.76,
        )
    });
    of.add(0, 0.05, move |p| {
        let high = 0.98;
        let t = (1.0 - p.y / high).clamp(-0.2, 1.2);
        let z = p.z - (lean + t * 0.42);
        let (rx, rz) = (0.70 + 0.20 * t, 0.88 + 0.22 * t);
        let out = ((p.x / rx).powi(2) + (z / rz).powi(2)).sqrt();
        let wall = ((out - 1.0) * rx * 0.9)
            .max(p.y - high + z * 0.35)
            .max(0.02 - p.y);
        if cloven {
            wall.max(0.10 - p.x.abs() + (p.y / high - 0.9).max(0.0))
        } else {
            wall
        }
    });
    if cloven {
        for side in [-0.42f32, 0.42] {
            of.add(0, 0.06, move |p| {
                ball(p, [side, KNUCKLE + 0.08, -0.80], [0.22, 0.34, 0.22])
            });
        }
    }
    of
}

/// A bird's toes: how far to the side each points, in degrees from straight on,
/// and how long it is.
const TALONS: [(f32, f32); 4] = [(-44.0, 1.30), (0.0, 1.62), (44.0, 1.30), (180.0, 0.98)];

/// The claw of a talon: from the toe's end over its bow down to the point.
fn hook((turn, long): (f32, f32)) -> [Vec3; 3] {
    let way = Vec3::new(turn.to_radians().sin(), 0.0, turn.to_radians().cos());
    let at = |along: f32, y: f32| way * (long + along) + Vec3::Y * y;
    [at(-0.06, 0.36), at(0.30, 0.42), at(0.60, 0.05)]
}

fn talons() -> form::Form {
    let mut of = form::Form::new(Vec3::new(-1.7, -0.1, -1.9), Vec3::new(1.7, 2.5, 2.6), 0.036);
    of.add(0, 0.0, |p| {
        ball(p, [0.0, KNUCKLE - 0.02, 0.0], [0.74, 0.70, 0.74])
    });
    of.add(0, 0.25, |p| {
        cone(
            p,
            Vec3::new(0.0, KNUCKLE - 0.2, 0.0),
            Vec3::new(0.0, 0.62, 0.05),
            0.56,
            0.42,
        )
    });
    for toe in TALONS {
        let (turn, long) = toe;
        let way = Vec3::new(turn.to_radians().sin(), 0.0, turn.to_radians().cos());
        let at = move |share: f32, y: f32| way * (long * share) + Vec3::Y * y;
        let bones = [at(0.05, 0.78), at(0.46, 0.60), at(0.74, 0.34), at(1.0, 0.27)];
        of.add(0, 0.10, move |p| {
            let thick = [0.30, 0.245, 0.22, 0.17];
            (0..3)
                .map(|k| cone(p, bones[k], bones[k + 1], thick[k], thick[k + 1]))
                .fold(f32::MAX, f32::min)
        });
        // The pads under its joints.
        for (share, r) in [(0.42, 0.21), (0.92, 0.18)] {
            let pad = at(share, 0.20);
            of.add(0, 0.08, move |p| ball(p, pad.to_array(), [r, r * 0.95, r]));
        }
        let [a, b, c] = hook(toe);
        of.add(0, 0.03, move |p| {
            cone(p, a, b, 0.145, 0.105).min(cone(p, b, c, 0.105, 0.022))
        });
    }
    of.cut(0.08, |p| p.y - 0.02);
    of
}

fn is_horn(kind: usize, p: Vec3) -> bool {
    if kind == 3 {
        return TALONS.into_iter().any(|toe| {
            let [a, b, c] = hook(toe);
            cone(p, a.lerp(b, 0.25), b, 0.13, 0.12).min(cone(p, b, c, 0.12, 0.04)) < 0.02
        });
    }
    if kind == 0 {
        return TOES.into_iter().any(|toe| {
            let [a, b] = claw(toe);
            cone(p, a, b, 0.13, 0.05) < 0.02
        });
    }
    let lean = 0.62 * (KNUCKLE - 0.95);
    p.y < 0.96 - (p.z - lean) * 0.35 || kind == 2 && p.z < -0.75
}

pub fn cut() -> [Foot; 4] {
    [0, 1, 2, 3].map(|kind| {
        let (of, target) = match kind {
            0 => (paw(), 520),
            1 => (hoof(false), 240),
            2 => (hoof(true), 360),
            _ => (talons(), 620),
        };
        let fine = of.mesh();
        // What stands inside the leg is never seen, and a sole seldom.
        let fine = fine.only(|t| fine.corners(t).iter().any(|p| p.y < KNUCKLE + 0.5));
        let weight: Vec<f32> = fine
            .points
            .iter()
            .map(|p| if p.y < 0.06 { 0.3 } else { 1.0 })
            .collect();
        let care = reduce::Care {
            weight: &weight,
            even: 6.0,
            half: false,
        };
        let net = reduce::reduce(&fine, &care, target);
        let count = net.points.len();
        let flat = mesh::Mesh {
            points: net.points.clone(),
            normals: vec![Vec3::Y; count],
            colours: vec![[0.0; 4]; count],
            triangles: net.triangles.clone(),
        };
        let own = charts::cut(&flat);
        let (laid, _) = charts::lay_out(
            &flat,
            &own,
            &vec![1.0; own.len()],
            &vec![None; own.len()],
            SHEET,
        );
        let (mut corners, mut triangles) = (Vec::new(), Vec::new());
        for (chart, laid) in own.iter().zip(&laid) {
            let first = corners.len() as u32;
            let size = Vec2::new(SHEET[0] as f32, SHEET[1] as f32);
            corners.extend(
                chart
                    .points
                    .iter()
                    .zip(laid)
                    .map(|(&k, &at)| (k, at / size)),
            );
            triangles.extend(chart.corners.iter().map(|t| t.map(|c| first + c as u32)));
        }
        println!(
            "foot {kind}: {} triangles in {} charts",
            triangles.len(),
            own.len()
        );
        Foot {
            horn: net.points.iter().map(|&p| is_horn(kind, p)).collect(),
            points: net.points,
            corners,
            triangles,
        }
    })
}

impl Foot {
    pub fn write(&self, out: &mut Vec<u16>) {
        out.extend([self.points.len(), self.corners.len(), self.triangles.len()].map(|n| n as u16));
        for p in &self.points {
            out.extend(
                p.to_array()
                    .map(|v| ((v / STEP).round() as i16).cast_unsigned()),
            );
        }
        out.extend(self.horn.iter().map(|&horn| u16::from(horn)));
        for (_, at) in &self.corners {
            out.extend(at.to_array().map(|v| (v * 65535.0).round() as u16));
        }
        out.extend(self.corners.iter().map(|corner| corner.0 as u16));
        out.extend(self.triangles.iter().flatten().map(|&k| k as u16));
    }
}
