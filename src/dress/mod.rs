//! Clothing: what a record says an outfit is.
//!
//! An outfit names a garment for each place on the body, each with a colour, a
//! length where it has one and optionally a texture ([`params`]). A length is
//! continuous: a sleeve runs any share of the way from the shoulder to the
//! wrist and a trouser leg from high on the thigh to the ankle. A texture is
//! one of `symbios-texture`'s tileable surfaces ([`surface`]). What is worn is
//! laid on the body and painted by `human::wear`.

pub mod cloth;
pub mod params;
pub(crate) mod roll;
pub mod surface;

pub use params::{
    CALF, FIT_RANGE, FOREARM, GarmentParams, HANDS, HEADS, NECKS, NONE, OVER_RANGE, OVERS,
    OutfitParams, SHOES, SHORT_SLEEVE, SHORTS, SLEEVE_RANGE, TOPS, TROUSER_RANGE, TROUSERS,
    is_everyday,
};
pub use surface::{GarmentTexture, SurfaceConfig};

/// A colour, from a hue around the wheel and a lightness.
///
/// Dyed cloth, not paint: the ramp never reaches full saturation, because a
/// fully saturated garment reads as plastic next to skin that never is.
#[must_use]
pub fn dye(hue: f32, shade: f32) -> [f32; 3] {
    let turn = hue.clamp(0.0, 1.0) * std::f32::consts::TAU;
    let level = 0.18 + 0.62 * shade.clamp(0.0, 1.0);
    let spread = 0.26 * (1.0 - (level - 0.45).abs());
    let wheel = |offset: f32| level + spread * (turn + offset).cos();
    [
        wheel(0.0).clamp(0.0, 1.0),
        wheel(2.094).clamp(0.0, 1.0),
        wheel(4.189).clamp(0.0, 1.0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dye_stays_in_range_and_never_reaches_full_saturation() {
        for step in 0..12 {
            let hue = step as f32 / 12.0;
            for shade in [0.0, 0.35, 0.7, 1.0] {
                let colour = dye(hue, shade);
                assert!(
                    colour.iter().all(|c| (0.0..=1.0).contains(c)),
                    "dye({hue}, {shade}) gave {colour:?}"
                );
                let wide = colour.iter().fold(0.0f32, |a, b| a.max(*b))
                    - colour.iter().fold(f32::MAX, |a, b| a.min(*b));
                assert!(wide < 0.75, "dye({hue}, {shade}) was {wide} saturated");
            }
        }
    }

    #[test]
    fn dye_moves_with_both_of_its_axes() {
        assert_ne!(dye(0.0, 0.5), dye(0.4, 0.5));
        let dark = dye(0.3, 0.05);
        let light = dye(0.3, 0.95);
        let sum = |c: [f32; 3]| c[0] + c[1] + c[2];
        assert!(sum(light) > sum(dark) * 1.5);
    }
}
