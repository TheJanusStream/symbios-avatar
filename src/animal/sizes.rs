//! The painted sheet's smaller sizes.
//!
//! Painted hair is as fine as the sheet's texels, and without them it sparkles
//! from a few metres on. Colours are averaged in linear light. In the alpha,
//! how far the locks reach, what an average takes from the difference between
//! them is given back: a picture of tall and short locks would become one of
//! middling ones, which no upper layer of the standing fur keeps, and an animal
//! would go bald with distance.

use symbios_texture::generator::TextureMap;

use crate::det::DetMath;

/// How many sizes there are, the full one among them. At the last a texel is
/// as wide as 32 were, which is as far as paint may run from one part of the
/// sheet into its neighbour's.
pub(super) const SIZES: u32 = 6;

/// How many steps of linear light are told apart on the way back to sRGB.
const STEPS: u16 = 4095;

type Texel = [f32; 4];

/// A sheet of one size, with its smaller ones behind it.
pub(super) fn with_sizes(mut map: TextureMap) -> TextureMap {
    let size = (map.width as usize, map.height as usize);
    let light: [f32; 256] = std::array::from_fn(|byte| {
        let value = byte as f32 / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).det_powf(2.4)
        }
    });
    let back: Vec<u8> = (0..=STEPS)
        .map(|step| {
            let value = f32::from(step) / f32::from(STEPS);
            let value = if value <= 0.003_130_8 {
                value * 12.92
            } else {
                1.055 * value.det_powf(1.0 / 2.4) - 0.055
            };
            byte(value)
        })
        .collect();
    let encoded = |value: f32| back[(value * f32::from(STEPS) + 0.5) as usize];

    let coloured = |[r, g, b, a]: [u8; 4]| {
        let [r, g, b] = [r, g, b].map(|value| light[usize::from(value)]);
        [r, g, b, f32::from(a) / 255.0]
    };
    let (_, locks) = spread(map.albedo.as_chunks::<4>().0.iter().map(|texel| texel[3]));
    let count = smaller(&mut map.albedo, size, coloured, |level, out| {
        let (middle, wide) = spread(level.iter().map(|texel| byte(texel[3])));
        let more = if wide > 1e-4 { locks / wide } else { 1.0 };
        out.extend(level.iter().flat_map(|&[r, g, b, a]| {
            let lock = byte(middle + (a - middle) * more);
            [encoded(r), encoded(g), encoded(b), lock]
        }));
    });
    let plain = |texel: [u8; 4]| texel.map(|value| f32::from(value) / 255.0);
    for picture in [&mut map.normal, &mut map.roughness]
        .into_iter()
        .chain(&mut map.emissive)
    {
        smaller(picture, size, plain, |level, out| {
            out.extend(level.iter().flat_map(|texel| texel.map(byte)));
        });
    }
    map.mip_level_count = count;
    map
}

/// A share of one as a byte. The cast cuts off what is beyond either end, and a
/// half more rounds as `round` does, which a browser has no instruction for.
fn byte(value: f32) -> u8 {
    (value * 255.0 + 0.5) as u8
}

/// The middle of some values and how far they spread about it, as shares of
/// one.
fn spread(values: impl Iterator<Item = u8>) -> (f32, f32) {
    let mut counts = [0u32; 256];
    values.for_each(|value| counts[usize::from(value)] += 1);
    let sum = |of: &dyn Fn(f64) -> f64| -> f64 {
        let each = counts.iter().enumerate();
        each.map(|(value, &count)| of(value as f64 / 255.0) * f64::from(count))
            .sum()
    };
    let count = sum(&|_| 1.0).max(1.0);
    let middle = sum(&|value| value) / count;
    let square = sum(&|value| (value - middle) * (value - middle)) / count;
    (middle as f32, square.sqrt() as f32)
}

/// Puts the smaller sizes of a picture behind it and says how many it has then:
/// `read` takes a texel apart and `write` puts a whole size of them together.
fn smaller(
    picture: &mut Vec<u8>,
    (mut width, mut height): (usize, usize),
    read: impl Fn([u8; 4]) -> Texel,
    write: impl Fn(&[Texel], &mut Vec<u8>),
) -> u32 {
    let mut level: Vec<Texel> = Vec::new();
    picture.reserve_exact(picture.len() / 3 + 4);
    for size in 1..SIZES {
        if width == 1 && height == 1 {
            return size;
        }
        // The largest is never taken apart as a whole, which would be sixteen
        // megabytes of numbers for a sheet of 1024.
        level = if size == 1 {
            halved(picture.as_chunks().0, (width, height), &read)
        } else {
            halved(&level, (width, height), |texel| texel)
        };
        (width, height) = ((width / 2).max(1), (height / 2).max(1));
        write(&level, picture);
    }
    SIZES
}

/// The next smaller size of a picture: each texel the middle of four.
fn halved<T: Copy>(
    level: &[T],
    (width, height): (usize, usize),
    read: impl Fn(T) -> Texel,
) -> Vec<Texel> {
    let (across, down) = ((width / 2).max(1), (height / 2).max(1));
    let mut out = Vec::with_capacity(across * down);
    for y in 0..down {
        let [over, under] =
            [2 * y, (2 * y + 1).min(height - 1)].map(|row| &level[row * width..][..width]);
        for x in 0..across {
            // A picture one texel wide has no pairs: the texel is its own.
            let (left, right) = (2 * x, (2 * x + 1).min(width - 1));
            let [a, b, c, d] = [over[left], over[right], under[left], under[right]].map(&read);
            out.push(std::array::from_fn(|k| (a[k] + b[k] + c[k] + d[k]) * 0.25));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sheet of `side` texels whose colours and locks are `of` their place.
    fn sheet(width: u32, height: u32, of: impl Fn(u32, u32) -> [u8; 4]) -> TextureMap {
        let texels: Vec<u8> = (0..width * height)
            .flat_map(|at| of(at % width, at / width))
            .collect();
        TextureMap {
            albedo: texels.clone(),
            normal: texels.clone(),
            roughness: texels,
            emissive: None,
            width,
            height,
            mip_level_count: 1,
        }
    }

    fn sizes_of(picture: &[u8], (width, height): (u32, u32), count: u32) -> Vec<&[[u8; 4]]> {
        let mut rest = picture.as_chunks::<4>().0;
        let levels = (0..count)
            .map(|level| {
                let own = (width >> level).max(1) * (height >> level).max(1);
                rest.split_off(..own as usize).expect("a whole size")
            })
            .collect();
        assert!(rest.is_empty(), "{} texels too many", rest.len());
        levels
    }

    #[test]
    fn a_smaller_size_is_as_light_and_its_locks_as_uneven() {
        // Black and white hair by hair, and locks of every height.
        let map = with_sizes(sheet(64, 64, |x, y| {
            let on = (x * 7 + y * 13) % 5 < 2;
            let own = if on { 255 } else { 0 };
            [
                own,
                own,
                own,
                80 + ((x * 37 + y * 91) ^ (x * y * 5)) as u8 % 101,
            ]
        }));
        assert_eq!(map.mip_level_count, SIZES);
        let locks = |level: &[[u8; 4]]| spread(level.iter().map(|texel| texel[3]));
        let levels = sizes_of(&map.albedo, (64, 64), SIZES);
        let (middle, wide) = locks(levels[0]);
        for level in &levels[1..4] {
            let light = level
                .iter()
                .map(|texel| ((f32::from(texel[0]) / 255.0 + 0.055) / 1.055).powf(2.4))
                .sum::<f32>()
                / level.len() as f32;
            assert!((light - 0.4).abs() < 0.02, "{light} of 0.4 light");
            let (own, spreads) = locks(level);
            assert!((own - middle).abs() < 0.03, "{own} for {middle}");
            assert!((spreads - wide).abs() < 0.05, "{spreads} for {wide}");
        }
        // What is no colour is averaged as it stands.
        let normal = sizes_of(&map.normal, (64, 64), SIZES);
        assert!(
            normal[1]
                .iter()
                .all(|texel| texel[0] % 64 < 2 || texel[0] % 64 > 62)
        );
    }

    #[test]
    fn a_painted_wolf_keeps_its_locks_as_far_apart_in_every_size() {
        let own = &super::super::species::GREY_WOLF;
        let config = crate::avatar::AvatarConfig {
            atlas: 128,
            ..crate::avatar::AvatarConfig::default()
        };
        let wolf = super::super::build(own, &own.coats[0], &config).expect("a wolf");
        let levels = sizes_of(&wolf.skin.albedo, (128, 128), wolf.skin.mip_level_count);
        assert_eq!(levels.len(), SIZES as usize);
        let wide = |level: &[[u8; 4]]| spread(level.iter().map(|texel| texel[3])).1;
        for level in &levels[1..5] {
            assert!(wide(level) > wide(levels[0]) * 0.85);
        }
    }

    #[test]
    fn a_sheet_that_is_no_square_or_tiny_has_whole_sizes() {
        for (width, height, count) in [(1, 1, 1), (2, 1, 2), (3, 5, 3), (16, 2, 5), (128, 128, 6)] {
            let map = with_sizes(sheet(width, height, |x, y| [x as u8, y as u8, 9, 77]));
            assert_eq!(map.mip_level_count, count, "{width} by {height}");
            for picture in [&map.albedo, &map.normal, &map.roughness] {
                sizes_of(picture, (width, height), count);
            }
        }
    }
}
