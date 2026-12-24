//! Between sRGB, which colours are stored and written in, and the linear light
//! they are mixed in.

use glam::Vec3;

/// An sRGB colour in linear light, read clamped to `0..=1`: [`decode`] per
/// channel.
#[must_use]
pub(crate) fn linear(colour: Vec3) -> Vec3 {
    let colour = colour.clamp(Vec3::ZERO, Vec3::ONE);
    Vec3::new(decode(colour.x), decode(colour.y), decode(colour.z))
}

/// A linear colour back in sRGB: [`encode`] per channel.
#[must_use]
pub(crate) fn srgb(linear: Vec3) -> Vec3 {
    Vec3::new(encode(linear.x), encode(linear.y), encode(linear.z))
}

/// An sRGB channel in linear light: the exact transfer function, with its
/// linear toe under 0.04045, not a 2.2 power, so it agrees with the GPU's
/// decode of the atlas (`project_avatar_colour_space`).
#[must_use]
pub(crate) fn decode(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// A linear channel back in sRGB: [`decode`]'s inverse.
#[must_use]
pub(crate) fn encode(value: f32) -> f32 {
    if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_transfer_functions_invert_each_other() {
        for step in 0..=255 {
            let value = step as f32 / 255.0;
            assert!((encode(decode(value)) - value).abs() < 1e-5, "{value}");
        }
    }
}
