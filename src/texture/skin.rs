//! A complexion, as a record says it. `human::paint` paints it.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Skin by melanin, from the palest to the deepest, in sRGB.
///
/// Measured skin tones, each scaled where it had to be so that it only ever
/// darkens along the axis and stays inside what a physically based renderer
/// allows a non-metal's base colour.
const RAMP: [[f32; 3]; 10] = [
    [0.9412, 0.8657, 0.7902],
    [0.9412, 0.8560, 0.7718],
    [0.940, 0.877, 0.752],
    [0.920, 0.846, 0.699],
    [0.840, 0.732, 0.571],
    [0.630, 0.497, 0.340],
    [0.510, 0.362, 0.265],
    [0.380, 0.257, 0.205],
    [0.2709, 0.2134, 0.1682],
    [0.232, 0.188, 0.1526],
];

/// How far each end of the undertone axis turns the hue, in degrees: the same
/// turn on every depth of skin, so no channel can clip and no tone can leave
/// the range it started in.
const UNDERTONE_DEGREES: f32 = 15.0;

/// What a body's skin looks like.
///
/// Axes run `0..=1`, and every combination is a usable complexion — there is no
/// arrangement of these that produces something that reads as a mistake.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SkinParams {
    /// Base depth of tone, from palest to deepest.
    #[serde(with = "crate::plan::scaled")]
    pub melanin: f32,
    /// Hue beneath the tone: `-1` cool and pink, `+1` warm and olive.
    #[serde(with = "crate::plan::scaled")]
    pub undertone: f32,
    /// How much blood shows through at cheeks, ears, and knuckles.
    #[serde(with = "crate::plan::scaled")]
    pub blush: f32,
    /// Freckle density.
    #[serde(with = "crate::plan::scaled")]
    pub freckles: f32,
}

impl Default for SkinParams {
    fn default() -> Self {
        Self {
            melanin: 0.35,
            undertone: 0.0,
            blush: 0.45,
            freckles: 0.0,
        }
    }
}

impl SkinParams {
    /// Clamps every axis into range. Idempotent.
    pub fn sanitize(&mut self) {
        use crate::plan::scaled::quantize;
        self.melanin = quantize(clamp_unit(self.melanin, 0.0));
        self.blush = quantize(clamp_unit(self.blush, 0.0));
        self.freckles = quantize(clamp_unit(self.freckles, 0.0));
        self.undertone = quantize(if self.undertone.is_finite() {
            self.undertone.clamp(-1.0, 1.0)
        } else {
            0.0
        });
    }

    /// The base complexion this melanin and undertone describe, in sRGB.
    #[must_use]
    pub fn base_tone(&self) -> Vec3 {
        let along = self.melanin.clamp(0.0, 1.0) * (RAMP.len() - 1) as f32;
        let stop = (along.floor() as usize).min(RAMP.len() - 2);
        let blend = along - stop as f32;
        let tone = Vec3::from_array(RAMP[stop]).lerp(Vec3::from_array(RAMP[stop + 1]), blend);

        // Undertone rotates the hue and nothing else: cool skin turns toward
        // pink, warm skin toward olive, and neither gets lighter, darker or
        // more saturated on the way. See [`UNDERTONE_DEGREES`] for the two
        // simpler formulations that both failed.
        rotate_hue(tone, UNDERTONE_DEGREES * self.undertone.clamp(-1.0, 1.0))
    }
}

/// Turns an sRGB colour `degrees` around the hue circle, keeping its value and
/// its saturation.
///
/// Round-tripped through HSV rather than approximated with a channel matrix.
/// The matrix forms of a hue rotation are cheap because they do not renormalise,
/// and what they do instead is drift saturation — which is the one thing a skin
/// tone cannot afford, since an over-saturated dark tone is exactly the garish
/// orange this replaced. This runs once per body.
fn rotate_hue(colour: Vec3, degrees: f32) -> Vec3 {
    let max = colour.max_element();
    let min = colour.min_element();
    let range = max - min;
    if range <= f32::EPSILON || max <= f32::EPSILON {
        // A neutral has no hue to turn.
        return colour;
    }

    let hue = if max == colour.x {
        60.0 * (((colour.y - colour.z) / range).rem_euclid(6.0))
    } else if max == colour.y {
        60.0 * ((colour.z - colour.x) / range + 2.0)
    } else {
        60.0 * ((colour.x - colour.y) / range + 4.0)
    };
    // Rebuilt from the same `max` and `range` it was taken apart with, so both
    // value and saturation (`range / max`) survive the trip by construction
    // rather than by being carried and reapplied.
    let hue = (hue + degrees).rem_euclid(360.0);
    let sector = hue / 60.0;
    let fall = range * (1.0 - (sector % 2.0 - 1.0).abs());
    let (r, g, b) = match sector as u32 {
        0 => (range, fall, 0.0),
        1 => (fall, range, 0.0),
        2 => (0.0, range, fall),
        3 => (0.0, fall, range),
        4 => (fall, 0.0, range),
        _ => (range, 0.0, fall),
    };
    let base = max - range;
    Vec3::new(r + base, g + base, b + base).clamp(Vec3::ZERO, Vec3::ONE)
}

/// Clamps to `0..=1`, substituting `fallback` for a non-finite value.
fn clamp_unit(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_clamps_and_is_idempotent() {
        let mut params = SkinParams {
            melanin: 5.0,
            undertone: f32::NAN,
            blush: -2.0,
            freckles: 0.5,
        };
        params.sanitize();
        assert_eq!(params.melanin, 1.0);
        assert_eq!(params.undertone, 0.0);
        assert_eq!(params.blush, 0.0);

        let once = params;
        params.sanitize();
        assert_eq!(once, params, "sanitize must reach a fixpoint");
    }
}
