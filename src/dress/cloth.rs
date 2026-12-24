//! A garment's texture as a painter reads it, and the finish of plain cloth.

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;

use super::surface::GarmentTexture;
use crate::det::DetMath;

/// Texels a side of one generated tile.
///
/// A tile at the default four tiles to the metre puts a texel every millimetre
/// of cloth, finer than an atlas carries, so that a finer tile setting or a
/// larger atlas still has detail to sample.
const TILE: u32 = 256;

/// The finish of plain cloth: the roughness a garment with no texture is drawn
/// with.
pub const PLAIN_ROUGHNESS: f32 = 0.92;

/// A texture, generated and ready to sample.
pub(crate) struct Tile {
    /// The generated map, its mip chain appended.
    map: TextureMap,
    /// Where each mip level starts in the map's buffers, in bytes.
    levels: Vec<usize>,
    /// How light the whole tile is, in linear light.
    mean: f32,
    /// Tile repeats per metre of cloth.
    scale: f32,
    /// The pattern's turn, as its cosine and sine.
    turn: (f32, f32),
}

impl Tile {
    /// Generates a garment's tile, or `None` if its surface cannot be drawn.
    pub(crate) fn of(texture: &GarmentTexture) -> Option<Self> {
        let map = texture.surface.generate(TILE)?.ok()?.with_mips();
        let mut levels = Vec::with_capacity(map.mip_level_count as usize);
        let mut offset = 0;
        for level in 0..map.mip_level_count {
            levels.push(offset);
            let size = (map.width >> level).max(1) as usize;
            offset += size * size * 4;
        }
        let radians = texture.rotation.to_radians();
        // The coarsest mip is the whole tile in one texel.
        let last = &map.albedo[offset - 4..offset - 1];
        let mean = Vec3::from_slice(&[last[0], last[1], last[2]].map(|x| linear(x as f32 / 255.0)))
            .dot(LUMA)
            .max(1e-3);
        Some(Self {
            map,
            levels,
            mean,
            scale: texture.scale,
            turn: (radians.cos(), radians.sin()),
        })
    }

    /// The texture at a place on flat cloth, in metres across it and down it,
    /// for a painter with `density` texels to the metre: its colour in linear
    /// light, how the surface leans across and down, and its roughness and
    /// metal.
    pub(crate) fn at(&self, on: Vec2, density: f32) -> (Vec3, Vec2, Vec2) {
        let (c, s) = self.turn;
        let span = self.map.width as f32 * self.scale;
        let (col, row) = ((on.x * c + on.y * s) * span, (on.y * c - on.x * s) * span);
        let mut level = 0;
        while level + 1 < self.levels.len() && span / density >= (2u32 << level) as f32 * 0.75 {
            level += 1;
        }
        let read = |buffer: &[u8]| self.sample(buffer, col, row, level).map(|x| x / 255.0);
        let albedo = read(&self.map.albedo);
        let normal = read(&self.map.normal).map(|x| x * 2.0 - 1.0);
        let finish = read(&self.map.roughness);
        (
            Vec3::new(albedo[0], albedo[1], albedo[2]).map(linear),
            Vec2::new(normal[0] * c - normal[1] * s, normal[0] * s + normal[1] * c),
            Vec2::new(finish[1], finish[2]),
        )
    }

    /// How much lighter or darker the cloth is at a place of that colour than
    /// it is on the whole: what its weave does to a dye that is not its own.
    pub(crate) fn relief(&self, tint: Vec3) -> f32 {
        (tint.dot(LUMA) / self.mean).clamp(0.35, 2.0)
    }

    /// Bilinear, wrapping sample of one of the map's buffers at a tile
    /// position in level-0 texels, from mip level `level`.
    fn sample(&self, buffer: &[u8], col: f32, row: f32, level: usize) -> [f32; 4] {
        let size = (self.map.width >> level).max(1) as i64;
        let scale = 1.0 / (1u32 << level) as f32;
        let (x, y) = (col * scale - 0.5, row * scale - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let base = self.levels[level];
        let at = |dx: i64, dy: i64| {
            let px = (x0 as i64 + dx).rem_euclid(size);
            let py = (y0 as i64 + dy).rem_euclid(size);
            let index = base + ((py * size + px) * 4) as usize;
            let texel = &buffer[index..index + 4];
            [texel[0], texel[1], texel[2], texel[3]].map(f32::from)
        };
        let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
        std::array::from_fn(|channel| {
            let top = a[channel] + (b[channel] - a[channel]) * fx;
            let bottom = c[channel] + (d[channel] - c[channel]) * fx;
            top + (bottom - top) * fy
        })
    }
}

/// How light a colour in linear light looks.
const LUMA: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);

/// One sRGB channel in linear light.
fn linear(x: f32) -> f32 {
    if x <= 0.040_45 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).det_powf(2.4)
    }
}
