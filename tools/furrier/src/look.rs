//! A plain picture of a net of triangles, to judge it by.

use glam::Vec3;
use rayon::prelude::*;

pub struct View {
    /// From where, as degrees round and over; what is in the middle; how much
    /// height is seen.
    pub yaw: f32,
    pub elev: f32,
    pub middle: Vec3,
    pub tall: f32,
}

pub fn draw(
    points: &[Vec3],
    triangles: &[[u32; 3]],
    colour: &(dyn Fn(usize, [f32; 3]) -> Vec3 + Sync),
    view: &View,
    [w, h]: [usize; 2],
    wire: bool,
) -> Vec<Vec3> {
    let (sy, cy) = view.yaw.to_radians().sin_cos();
    let (se, ce) = view.elev.to_radians().sin_cos();
    let back = Vec3::new(sy * ce, se, cy * ce);
    let right = Vec3::Y.cross(back).normalize();
    let up = back.cross(right);
    let scale = h as f32 / view.tall;
    let at: Vec<Vec3> = points
        .iter()
        .map(|&p| {
            let p = p - view.middle;
            Vec3::new(
                w as f32 * 0.5 + p.dot(right) * scale,
                h as f32 * 0.5 - p.dot(up) * scale,
                p.dot(back),
            )
        })
        .collect();
    let mut normals = vec![Vec3::ZERO; points.len()];
    for t in triangles {
        let [a, b, c] = t.map(|k| points[k as usize]);
        let n = (b - a).cross(c - a);
        for &k in t {
            normals[k as usize] += n;
        }
    }
    let normals: Vec<Vec3> = normals.into_iter().map(Vec3::normalize_or_zero).collect();
    let mut order: Vec<Vec<u32>> = vec![Vec::new(); h];
    for (t, f) in triangles.iter().enumerate() {
        let y = f.map(|k| at[k as usize].y);
        let low = y.iter().copied().fold(f32::MAX, f32::min).floor().max(0.0) as usize;
        let high = y
            .iter()
            .copied()
            .fold(f32::MIN, f32::max)
            .ceil()
            .min(h as f32 - 1.0);
        if high >= 0.0 {
            for row in order.iter_mut().take(high as usize + 1).skip(low) {
                row.push(t as u32);
            }
        }
    }
    let light = (right * -0.5 + up * 0.7 + back * 0.6).normalize();
    order
        .par_iter()
        .enumerate()
        .flat_map_iter(|(y, row)| {
            let mut out = vec![(f32::MIN, Vec3::new(0.62, 0.68, 0.74)); w];
            for &t in row {
                let f = triangles[t as usize];
                let [a, b, c] = f.map(|k| at[k as usize]);
                let whole = (b - a).truncate().perp_dot((c - a).truncate());
                if whole.abs() < 1e-9 {
                    continue;
                }
                let low = a.x.min(b.x).min(c.x).floor().max(0.0) as usize;
                let high = a.x.max(b.x).max(c.x).ceil().clamp(0.0, w as f32) as usize;
                for (x, slot) in out.iter_mut().enumerate().take(high).skip(low) {
                    let p = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let v = (p - a.truncate()).perp_dot((c - a).truncate()) / whole;
                    let u = (b - a).truncate().perp_dot(p - a.truncate()) / whole;
                    let s = 1.0 - u - v;
                    if s < 0.0 || u < 0.0 || v < 0.0 {
                        continue;
                    }
                    let deep = a.z * s + b.z * v + c.z * u;
                    if deep <= slot.0 {
                        continue;
                    }
                    let n = (normals[f[0] as usize] * s
                        + normals[f[1] as usize] * v
                        + normals[f[2] as usize] * u)
                        .normalize_or_zero();
                    let mut own = colour(t as usize, [s, v, u]);
                    // What is seen from inside is a hole or a turned triangle.
                    if whole > 0.0 {
                        own = Vec3::new(0.8, 0.1, 0.5);
                    }
                    let lit = 0.25 + 0.75 * n.dot(light).max(0.0);
                    let mut own = own * lit;
                    if wire {
                        let edge = [
                            s / ((b - c).truncate().length() / whole.abs()),
                            v / ((c - a).truncate().length() / whole.abs()),
                            u / ((a - b).truncate().length() / whole.abs()),
                        ]
                        .into_iter()
                        .fold(9.0f32, f32::min);
                        own *= 0.45 + 0.55 * (edge / 1.0).clamp(0.0, 1.0);
                    }
                    *slot = (deep, own);
                }
            }
            out.into_iter().map(|slot| slot.1)
        })
        .collect()
}

/// Lays tiles side by side, `columns` to a row, and writes them.
pub fn save(path: &str, tiles: &[Vec<Vec3>], [w, h]: [usize; 2], columns: usize) {
    let rows = tiles.len().div_ceil(columns);
    let mut bytes = vec![0u8; w * columns * h * rows * 3];
    for (i, tile) in tiles.iter().enumerate() {
        let (left, top) = (i % columns * w, i / columns * h);
        for y in 0..h {
            for x in 0..w {
                let c = tile[y * w + x].powf(1.0 / 2.2).clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
                let to = ((top + y) * w * columns + left + x) * 3;
                bytes[to..to + 3].copy_from_slice(&[c.x as u8, c.y as u8, c.z as u8]);
            }
        }
    }
    let file = std::fs::File::create(path).unwrap();
    let mut out = png::Encoder::new(
        std::io::BufWriter::new(file),
        (w * columns) as u32,
        (h * rows) as u32,
    );
    out.set_color(png::ColorType::Rgb);
    out.write_header()
        .unwrap()
        .write_image_data(&bytes)
        .unwrap();
}
