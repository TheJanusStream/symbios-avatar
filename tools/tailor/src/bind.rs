//! Hanging a garment on the body: each of its points held by a few points of
//! the skin, so that whatever moves the skin moves the cloth.

use glam::Vec3;
use rayon::prelude::*;
use symbios_avatar::{Avatar, AvatarConfig, AvatarRecord};

use crate::mesh::{Mesh, Tree, dome};

/// How many points of the skin hold one of the cloth.
pub const HELD: usize = 8;

/// A person of the engine, bare.
pub struct Figure {
    pub skin: Mesh,
    pub hold: Vec<[(u16, f32); 4]>,
    pub joints: Vec<Vec3>,
    pub height: f32,
}

impl Figure {
    /// `axes` are paths of the record's wire form, and values.
    pub fn of(axes: &[(&str, f64)]) -> Self {
        let mut wire = serde_like(axes);
        wire.sanitize();
        let config = AvatarConfig {
            atlas: 16,
            dressed: false,
            ..Default::default()
        };
        let avatar = Avatar::build_with(&wire, &config).expect("a person builds");
        let body = &avatar.parts.body;
        let mut skin = Mesh {
            points: body.positions.clone(),
            triangles: body.faces.iter().map(|f| [f[0], f[1], f[2]]).collect(),
            colours: vec![[0.0; 4]; body.positions.len()],
            normals: Vec::new(),
        };
        skin.shade();
        Self {
            hold: avatar
                .parts
                .weights
                .vertices
                .iter()
                .map(|held| held.map(|i| (i.joint, i.weight)))
                .collect(),
            joints: avatar.rig.joints.iter().map(|j| j.position).collect(),
            height: skin.points.iter().map(|p| p.y).fold(0.0, f32::max),
            skin,
        }
    }
}

fn serde_like(axes: &[(&str, f64)]) -> AvatarRecord {
    let mut record = AvatarRecord::default();
    let c = &mut record.composites;
    for &(axis, to) in axes {
        let v = to as f32;
        match axis {
            "femininity" => c.femininity = v,
            "mass" => c.mass = v,
            "fat" => c.body_fat = v,
            "age" => c.age = to as _,
            _ => {}
        }
    }
    if let symbios_avatar::Archetype::Humanoid(h) = &mut record.archetype {
        for &(axis, to) in axes {
            let v = to as f32;
            match axis {
                "height" => h.height = v,
                "shoulders" => h.shoulder_width = v,
                "hips" => h.hip_width = v,
                "limbs" => h.limb_length = v,
                "neck" => h.neck_length = v,
                "ends" => h.extremity_size = v,
                "chest" => h.chest_volume = v,
                "projection" => h.chest_projection = v,
                _ => {}
            }
        }
    }
    record
}

/// Bodies the binding is made to follow: how every point of each differs from
/// the garment's own body, both as tall as that one.
pub fn others(base: &Figure, femininity: f64) -> Vec<Vec<Vec3>> {
    let mut asked: Vec<Vec<(&str, f64)>> =
        vec![vec![("femininity", -femininity)], vec![("femininity", 0.0)]];
    for (axis, low, high) in [
        ("mass", -1.5, 2.0),
        ("fat", 0.08, 0.45),
        ("shoulders", -2.0, 2.0),
        ("hips", -2.0, 2.0),
        ("limbs", -2.0, 2.0),
        ("neck", -1.5, 1.5),
        ("ends", -2.0, 2.0),
        ("chest", -1.5, 2.0),
        ("projection", -1.0, 2.0),
        ("age", 30.0, 75.0),
    ] {
        for to in [low, high] {
            asked.push(vec![("femininity", femininity), (axis, to)]);
        }
    }
    asked
        .par_iter()
        .map(|axes| {
            let other = Figure::of(axes);
            let scale = base.height / other.height;
            other
                .skin
                .points
                .iter()
                .zip(&base.skin.points)
                .map(|(o, b)| *o * scale - *b)
                .collect()
        })
        .collect()
}

/// How many points of the skin hold all the cloth there is.
pub const ANCHORS: usize = 1024;

/// Those points: spread evenly over the left half and a little beyond, closer
/// together on the feet, where shoes are small.
pub fn anchors(body: &Figure) -> Vec<u16> {
    let points = &body.skin.points;
    let neck = body.joints[15].y;
    let own: Vec<usize> = (0..points.len())
        .filter(|&i| {
            points[i].x > -0.13 && points[i].y < neck && points[i].x < body.joints[34].x + 0.03
        })
        .collect();
    let size = |i: usize| if points[i].y < 0.12 { 1.9 } else { 1.0 };
    let mut far = vec![f32::MAX; own.len()];
    let mut picked = Vec::with_capacity(ANCHORS);
    let mut next = 0;
    while picked.len() < ANCHORS {
        picked.push(own[next] as u16);
        let from = points[own[next]];
        for (far, &i) in far.iter_mut().zip(&own) {
            *far = far.min(points[i].distance(from) * size(i));
        }
        next = (0..own.len())
            .max_by(|&a, &b| far[a].total_cmp(&far[b]))
            .unwrap();
    }
    picked.sort_unstable();
    picked
}

/// One cloth point's hold: which anchors, and their shares.
#[derive(Clone, Debug)]
pub struct Hold {
    pub to: Vec<u16>,
    pub share: Vec<f32>,
    pub offset: Vec3,
}

/// How a garment is to hang.
pub struct Way {
    /// How wide a patch of skin holds a point that lies close to it, in metres.
    pub soft: f32,
    /// How often the hold is evened out along the cloth.
    pub even: usize,
    /// Whether what lies below the hips hangs free of the legs: a skirt.
    pub free: bool,
    /// How much of a hold the arms have on it: all of it for sleeves, next to
    /// none for a cloak.
    pub arms: f32,
}

pub fn hold(
    cloth: &Mesh,
    body: &Figure,
    others: &[Vec<Vec3>],
    way: &Way,
    anchors: &[u16],
) -> Vec<Hold> {
    let count = body.skin.points.len();
    let near = crate::mesh::neighbours(cloth.points.len(), &cloth.triangles);
    let mut area = vec![0.0f32; count];
    for t in 0..body.skin.triangles.len() {
        let [a, b, c] = body.skin.corners(t);
        for k in body.skin.triangles[t] {
            area[k as usize] += (b - a).cross(c - a).length();
        }
    }
    // Faces of the eyes, the mouth and the like are not what cloth hangs on.
    let of_head: Vec<bool> = body
        .skin
        .points
        .iter()
        .map(|p| p.y > body.joints[15].y)
        .collect();
    // What the arms hold counts for less where they are not to pull.
    let weight: Vec<f32> = body
        .hold
        .iter()
        .map(|hold| {
            let arm: f32 = hold
                .iter()
                .filter(|(j, _)| matches!(j, 16 | 17 | 28 | 29 | 33..77))
                .map(|(_, w)| w)
                .sum();
            1.0 - (1.0 - way.arms) * arm
        })
        .collect();
    let skin = Tree::new(&body.skin);
    let mut shares: Vec<Vec<f32>> = cloth
        .points
        .par_iter()
        .zip(&cloth.normals)
        .map(|(&p, &n)| {
            let far: Vec<f32> = body.skin.points.iter().map(|q| q.distance(p)).collect();
            let nearest = |fits: &dyn Fn(usize) -> bool| {
                (0..count)
                    .filter(|&i| !of_head[i] && weight[i] > 0.3 && fits(i))
                    .min_by(|&a, &b| far[a].total_cmp(&far[b]))
            };
            let closest = nearest(&|_| true).unwrap();
            // Under an arm the nearest skin may be the arm's though the cloth
            // is the trunk's: cloth belongs to the skin that faces as it does,
            // the inside of it the other way about.
            let depth = |way: Vec3| {
                skin.all(p, way, 0.15)
                    .iter()
                    .map(|hit| hit.far)
                    .min_by(f32::total_cmp)
                    .unwrap_or(1.0)
            };
            let (inward, outward) = (depth(-n), depth(n));
            let aim = if inward < outward { n } else { -n };
            let own = (inward.min(outward) < 0.9)
                .then(|| nearest(&|i| body.skin.normals[i].dot(aim) > 0.3))
                .flatten()
                .filter(|&i| far[i] < far[closest] + 0.05);
            let (least, out) = own.map_or((far[closest], body.skin.normals[closest]), |i| {
                (far[i], aim)
            });
            let wide = (least * 0.7).max(way.soft);
            // Below the hips a skirt is held by both thighs, more and more.
            let hips = body.joints[3].y + 0.03;
            let loose = way.free && p.y < hips;
            let wide = if loose {
                wide.max((hips - p.y) * 0.45).min(0.13)
            } else {
                wide
            };
            let mut row: Vec<f32> = (0..count)
                .map(|i| {
                    let d = (far[i] - least) / wide;
                    if of_head[i] || d > 2.2 {
                        return 0.0;
                    }
                    let faces = if loose {
                        1.0
                    } else {
                        smooth(-0.3, 0.4, out.dot(body.skin.normals[i]))
                    };
                    area[i] * weight[i] * (-2.0 * d * d).exp() * faces
                })
                .collect();
            let sum: f32 = row.iter().sum();
            row.iter_mut().for_each(|x| *x /= sum);
            row
        })
        .collect();
    // Above the hips a long coat is a jacket: more rounds would sew its
    // sides to the arms.
    let waist = body.joints[3].y + 0.12;
    for round in 0..way.even {
        shares = (0..shares.len())
            .into_par_iter()
            .map(|v| {
                let mut row = shares[v].clone();
                if near[v].is_empty() || (round > 2 && cloth.points[v].y > waist) {
                    return row;
                }
                row.iter_mut().for_each(|x| *x *= 0.5);
                let k = 0.5 / near[v].len() as f32;
                for &n in &near[v] {
                    for (x, y) in row.iter_mut().zip(&shares[n as usize]) {
                        *x += y * k;
                    }
                }
                row
            })
            .collect();
    }
    // The inside of the cloth goes wherever its outside goes: each would
    // come through the other if they were held a little differently.
    let tree = Tree::new(cloth);
    let backed: Vec<Option<Vec<f32>>> = (0..shares.len())
        .into_par_iter()
        .map(|v| {
            let (p, n) = (cloth.points[v], cloth.normals[v]);
            let hit = tree
                .all(p - n * 0.0005, -n, 0.014)
                .into_iter()
                .filter(|hit| !cloth.triangles[hit.triangle].contains(&(v as u32)))
                .find(|hit| {
                    let [a, b, c] = cloth.corners(hit.triangle);
                    (b - a).cross(c - a).normalize_or_zero().dot(n) < -0.5
                })?;
            // Which of the two is the inside: the one that faces the skin.
            let depth = |way: Vec3| {
                skin.all(p, way, 0.15)
                    .iter()
                    .map(|hit| hit.far)
                    .min_by(f32::total_cmp)
                    .unwrap_or(1.0)
            };
            (depth(n) < depth(-n)).then(|| {
                let own = cloth.triangles[hit.triangle].map(|k| &shares[k as usize]);
                (0..count)
                    .map(|i| (0..3).map(|k| own[k][i] * hit.weights[k]).sum())
                    .collect()
            })
        })
        .collect();
    for (row, backed) in shares.iter_mut().zip(backed) {
        if let Some(backed) = backed {
            *row = backed;
        }
    }
    cloth
        .points
        .par_iter()
        .zip(&shares)
        .map(|(&p, row)| few(p, row, body, others, anchors))
        .collect()
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The few anchors that do what the many points would: spread over the patch,
/// and weighted so that they move and turn the cloth as the whole patch does.
fn few(p: Vec3, row: &[f32], body: &Figure, others: &[Vec<Vec3>], anchors: &[u16]) -> Hold {
    let points = &body.skin.points;
    let own: Vec<usize> = (0..row.len()).filter(|&i| row[i] > 1e-4).collect();
    // How much of the patch lies about each anchor.
    let mut about = vec![0.0f32; anchors.len()];
    for &i in &own {
        for (sum, &a) in about.iter_mut().zip(anchors) {
            let d = points[i].distance(points[usize::from(a)]) / 0.022;
            if d < 3.0 {
                *sum += row[i] * (-d * d).exp();
            }
        }
    }
    let most = about.iter().fold(0.0f32, |a, b| a.max(*b));
    let near: Vec<usize> = (0..anchors.len())
        .filter(|&k| about[k] > most * 0.004)
        .collect();
    let at = |k: usize| points[usize::from(anchors[k])];
    let best = near
        .iter()
        .copied()
        .max_by(|&a, &b| about[a].total_cmp(&about[b]))
        .unwrap();
    let mut chosen = vec![best];
    let mut gap: Vec<f32> = near.iter().map(|&k| at(k).distance(at(best))).collect();
    while chosen.len() < HELD.min(near.len()) {
        let k = (0..near.len())
            .filter(|&k| !chosen.contains(&near[k]))
            .max_by(|&a, &b| {
                let worth = |k: usize| gap[k] * about[near[k]].sqrt();
                worth(a).total_cmp(&worth(b))
            })
            .unwrap();
        chosen.push(near[k]);
        for (g, &i) in gap.iter_mut().zip(&near) {
            *g = g.min(at(i).distance(at(near[k])));
        }
    }
    let many = chosen.len();
    // Fewer than there is room for: the first again, whose share is nought.
    let picked: [usize; HELD] =
        std::array::from_fn(|k| usize::from(anchors[chosen[if k < many { k } else { 0 }]]));
    let mut first = [0.0f64; HELD];
    for &i in &own {
        let k = (0..many)
            .min_by(|&a, &b| {
                points[picked[a]]
                    .distance(points[i])
                    .total_cmp(&points[picked[b]].distance(points[i]))
            })
            .unwrap();
        first[k] += f64::from(row[i]);
    }
    let sum: f64 = first.iter().sum();
    first.iter_mut().for_each(|x| *x /= sum);

    // Rows of what must agree: moves of every other body, where the patch
    // lies, its joints, and that the shares add up to one.
    let mut a = [[0.0f64; HELD]; HELD];
    let mut b = [0.0f64; HELD];
    let mut agree = |values: [f64; HELD], goal: f64, weight: f64| {
        for i in 0..HELD {
            for j in 0..HELD {
                a[i][j] += weight * values[i] * values[j];
            }
            b[i] += weight * values[i] * goal;
        }
    };
    for moved in others {
        for axis in 0..3 {
            let goal: f64 = own
                .iter()
                .map(|&i| f64::from(row[i] * moved[i][axis]))
                .sum();
            agree(
                std::array::from_fn(|k| f64::from(moved[picked[k]][axis])),
                goal,
                1.0,
            );
        }
    }
    for axis in 0..3 {
        let goal: f64 = own
            .iter()
            .map(|&i| f64::from(row[i] * (points[i] - p)[axis]))
            .sum();
        agree(
            std::array::from_fn(|k| f64::from((points[picked[k]] - p)[axis])),
            goal,
            0.05,
        );
    }
    let holds = |i: usize, joint: u16| -> f64 {
        body.hold[i]
            .iter()
            .filter(|(j, _)| *j == joint)
            .map(|(_, w)| f64::from(*w))
            .sum()
    };
    let mut joints: Vec<u16> = picked
        .iter()
        .flat_map(|&i| body.hold[i].map(|(j, _)| j))
        .collect();
    joints.sort_unstable();
    joints.dedup();
    for joint in joints {
        let goal: f64 = own
            .iter()
            .map(|&i| f64::from(row[i]) * holds(i, joint))
            .sum();
        agree(std::array::from_fn(|k| holds(picked[k], joint)), goal, 2e-2);
    }
    agree([1.0; HELD], 1.0, 100.0);
    for k in 0..HELD {
        a[k][k] += if k < many { 2e-4 } else { 1e6 };
        b[k] += 2e-4 * first[k];
    }
    let mut share: Vec<f32> = solve(a, b).iter().take(many).map(|x| *x as f32).collect();
    let sum: f32 = share.iter().sum();
    share.iter_mut().for_each(|x| *x /= sum);
    let held: Vec3 = (0..many).map(|k| points[picked[k]] * share[k]).sum();
    Hold {
        to: chosen.iter().map(|&k| k as u16).collect(),
        share,
        offset: p - held,
    }
}

fn solve(mut a: [[f64; HELD]; HELD], mut b: [f64; HELD]) -> [f64; HELD] {
    for i in 0..HELD {
        let pivot = (i..HELD)
            .max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs()))
            .unwrap();
        a.swap(i, pivot);
        b.swap(i, pivot);
        for r in i + 1..HELD {
            let k = a[r][i] / a[i][i];
            for c in i..HELD {
                a[r][c] -= k * a[i][c];
            }
            b[r] -= k * b[i];
        }
    }
    let mut x = [0.0; HELD];
    for i in (0..HELD).rev() {
        x[i] = (b[i] - (i + 1..HELD).map(|c| a[i][c] * x[c]).sum::<f64>()) / a[i][i];
    }
    x
}

/// The points of the skin nobody sees while a garment is worn, less a margin
/// along every opening.
pub fn covered(body: &Figure, garment: &crate::mesh::Tree, margin: f32) -> Vec<bool> {
    const RAYS: usize = 240;
    let skin = &body.skin;
    let shown: Vec<f32> = skin
        .points
        .par_iter()
        .zip(&skin.normals)
        .enumerate()
        .map(|(i, (&p, &n))| {
            // From a little inside, so that cloth lying on the skin still counts.
            dome(n, RAYS, i as f32)
                .filter(|way| way.dot(n) > 0.12)
                .filter(|&way| !garment.blocked(p - n * 0.006, way, 0.45))
                // Up into a flaring hem few ever look.
                .map(|way| if way.y < -0.5 { 0.2 } else { 1.0 })
                .sum::<f32>()
                / RAYS as f32
        })
        .collect();
    // A few stray rays out of a long sleeve bare no one; an opening does.
    let open: Vec<Vec3> = skin
        .points
        .iter()
        .zip(&shown)
        .filter(|(_, s)| **s > 0.16)
        .map(|(p, _)| *p)
        .collect();
    skin.points
        .par_iter()
        .zip(&shown)
        .map(|(p, &shown)| {
            shown <= 0.035
                && !open
                    .iter()
                    .any(|q| q.distance_squared(*p) < margin * margin)
        })
        .collect()
}
