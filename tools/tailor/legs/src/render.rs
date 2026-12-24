//! Draws a form by marching rays through it: one sun, a sky, a warm bounce, soft shadow and occlusion.
use crate::sdf::Form;
use glam::{Vec2, Vec3};
use rayon::prelude::*;
pub struct Shot { pub at: Vec3, pub tall: f32, pub yaw: f32, pub elev: f32, pub w: usize, pub h: usize, pub sun: Vec3 }
fn march(f: &Form, o: Vec3, d: Vec3, from: f32, to: f32) -> Option<f32> {
    let mut t = from; for _ in 0..160 { let e = f.d(o + d * t); if e < 0.0002 { return Some(t); } t += e * 0.85; if t > to { return None; } } Some(t)
}
pub fn shot(f: &Form, s: &Shot) -> Vec<[f32; 3]> {
    let (y, e) = (s.yaw.to_radians(), s.elev.to_radians()); let back = Vec3::new(y.sin() * e.cos(), e.sin(), y.cos() * e.cos());
    let fov = 20f32.to_radians(); let dist = s.tall * 0.5 / (fov * 0.5).tan(); let eye = s.at + back * dist; let fw = -back; let rt = fw.cross(Vec3::Y).normalize(); let up = rt.cross(fw);
    let sun = (rt * s.sun.x + Vec3::Y * s.sun.y + back * s.sun.z).normalize();
    (0..s.w * s.h).into_par_iter().map(|i| {
        let mut sum = Vec3::ZERO;
        for a in 0..4 {
            let j = [Vec2::new(0.125, 0.375), Vec2::new(0.625, 0.125), Vec2::new(0.875, 0.625), Vec2::new(0.375, 0.875)][a];
            let (px, py) = ((i % s.w) as f32 + j.x, (i / s.w) as f32 + j.y);
            let u = (px - s.w as f32 * 0.5) / s.h as f32 * s.tall; let v = (s.h as f32 * 0.5 - py) / s.h as f32 * s.tall;
            let d = (s.at + rt * u + up * v - eye).normalize(); let r = s.tall.max(1.0) * 1.2;
            let bg = Vec3::new(0.30, 0.36, 0.42).lerp(Vec3::new(0.52, 0.56, 0.60), py / s.h as f32);
            let Some(t) = march(f, eye, d, dist - r, dist + r) else { sum += bg; continue; };
            let p = eye + d * t; let n = f.normal(p, 0.0006); let c = f.eval(p).1; let base = Vec3::new(c.x, c.y, c.z); let gloss = c.w;
            let mut ao = 0.0; for k in 1..6 { let h = 0.006 * k as f32 * k as f32 * 0.6; ao += (h - f.d(p + n * h)).max(0.0) / h * 0.5f32.powi(k); } let ao = (1.0 - 1.1 * ao).clamp(0.0, 1.0);
            let mut sh = 1.0f32; let mut q = 0.012; for _ in 0..40 { let e = f.d(p + n * 0.003 + sun * q); sh = sh.min(0.5 + 11.0 * e / q); if sh <= 0.0 { break; } q += e.clamp(0.004, 0.08); if q > 1.2 { break; } } let sh = sh.clamp(0.0, 1.0); let sh = sh * sh * (3.0 - 2.0 * sh);
            let nl = n.dot(sun); let wrap = Vec3::new(0.22, 0.09, 0.05); let lit = Vec3::from_array([wrap.x, wrap.y, wrap.z].map(|w| ((nl + w) / (1.0 + w)).max(0.0)));
            let sky = Vec3::new(0.46, 0.55, 0.66) * (0.55 + 0.45 * n.y) + Vec3::new(0.34, 0.29, 0.24) * (0.5 - 0.5 * n.y);
            let hv = (sun - d).normalize(); let sp = n.dot(hv).max(0.0).powf(8.0 + 120.0 * gloss) * gloss * 1.3 * nl.max(0.0).sqrt();
            let rim = (1.0 + n.dot(d)).clamp(0.0, 1.0).powi(4) * 0.18 * (0.4 + 0.6 * n.y.max(0.0));
            let col = base * (lit * sh * Vec3::new(1.55, 1.46, 1.32) + sky * ao * 0.95) + Vec3::ONE * (sp * sh + rim * ao * (0.3 + gloss)); sum += col;
        }
        let c = sum / 4.0; let t = |x: f32| (x * (2.51 * x * 0.62 + 0.03) / (x * (2.43 * x * 0.62 + 0.59) + 0.14)).clamp(0.0, 1.0).powf(1.0 / 2.2); [t(c.x), t(c.y), t(c.z)]
    }).collect()
}
pub fn sheet(path: &str, cols: usize, w: usize, h: usize, tiles: &[Vec<[f32; 3]>]) {
    let rows = tiles.len().div_ceil(cols); let g = 4; let (tw, th) = (cols * w + (cols - 1) * g, rows * h + (rows - 1) * g); let mut o = vec![24u8; tw * th * 3];
    for (i, t) in tiles.iter().enumerate() { let (x0, y0) = ((i % cols) * (w + g), (i / cols) * (h + g)); for y in 0..h { for x in 0..w { for c in 0..3 { o[((y0 + y) * tw + x0 + x) * 3 + c] = (t[y * w + x][c] * 255.0 + 0.5) as u8; } } } }
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), tw as u32, th as u32); e.set_color(png::ColorType::Rgb); e.set_depth(png::BitDepth::Eight); e.write_header().unwrap().write_image_data(&o).unwrap();
}
