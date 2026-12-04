//! Darkening skin by a share of its headroom above the albedo floor (#502).
//!
//! A fixed multiply is wrong by construction on a deep complexion: half of a
//! colour that already sits near the floor a physically based renderer
//! expects of a non-metal takes it under that floor, where it reads as mud
//! rather than shade (the research's section 4, and #503's baseline: the
//! deepest complexion's body has about ten sRGB units of luminance above the
//! tolerant floor). So a shade term here takes a share of what each channel
//! has ABOVE its floor, in linear light, and leaves a colour with a channel
//! already under the floor where it was:
//!
//! ```text
//! out = floor + (base - floor) * max(1 - share * warmth, 0)   where base > floor
//! out = base                                                  where base <= floor
//! ```
//!
//! **Channel by channel, toward one floor.** On the deepest complexion blue
//! sits a hair above the floor and red well above it, so a shade there takes
//! its darkening from red and the tone loses some saturation: the deepest
//! complexion's (48, 38, 31) at the crease lines' strongest share, 0.55, goes
//! to (40, 33, 30), a luminance ratio of 0.80, its saturation from 0.35 to
//! 0.25. That is the price of a line that shows at all. The other way was
//! built and measured first
//! (#502's critic): a floor of the colour's own hue, the colour scaled down
//! until its smallest channel met [`FLOOR`], kept every tone's saturation, and
//! on complexion VI that floor stood at 0.95 of the colour itself, so a line's
//! core moved one or two sRGB units, a luminance ratio of 0.97 against 0.48 on
//! complexion I: no line on the skin the milestone exists for. Bringing the
//! warmth back at the dark end is #503's ramp.
//!
//! **Warm, never grey.** Each channel gives up its own share of the darkening,
//! red the least and blue the most ([`WARMTH`]), so on light and middle tones a
//! shaded skin moves toward a deeper, warmer and slightly more saturated tone,
//! the painter's warm shadow, and on every tone the channels keep their order:
//! red over green over blue stays so.
//!
//! One helper for every shade term: #502's crease lines are its first caller,
//! and #503 brings the skin's other darkening terms onto it and settles the
//! floor and the ramp. **A share past about 0.9 is out of its range**: blue's
//! part reaches its floor at 0.91 while red keeps 15% of its headroom, so a
//! light tone turns maroon: (255, 215, 194) goes to (111, 30, 30) at a full
//! share. The lines stay
//! at [`super::lines::K_LINE`], 0.55; a caller that needs more must bound its
//! share or flatten [`WARMTH`] first.

use glam::Vec3;

/// The albedo floor, in linear light: sRGB 30, Filament's tolerant bound for
/// a non-metal's base colour, which the research's 0.013 rounds.
///
/// Provenance: **looked up** (Filament; the research's section 4). sRGB 30
/// decodes to 0.012983; 0.013 sits a hair above it, so a channel shaded down
/// to the floor still encodes to 30 when the painter truncates it to a byte.
/// #503 decides between this and the strict 50.
pub(crate) const FLOOR: f32 = 0.013;

/// How much of a shade's darkening each channel takes, red, green and blue,
/// as a share of the term's own: red the least and blue the most, which is
/// the warm shift.
///
/// **Ordered.** On skin red stands above green and green above blue, so
/// scaling red least and blue most keeps that order and, wherever blue has
/// headroom of its own, widens the gaps as it darkens: deeper, warmer, a
/// little more saturated, the same hue family. On the deepest complexion the
/// floor holds blue, and the order is all that survives (see the module's
/// docs). Green is the reference at one, so a term's share is very nearly its
/// share of the luminance.
///
/// Provenance: **tuned by render** (#502), the crease lines at the close view
/// on complexions I and VI: at (0.85, 1, 1.1) a line reads as a fold in the
/// skin rather than as a grey pencil stroke.
pub(crate) const WARMTH: Vec3 = Vec3::new(0.85, 1.0, 1.1);

/// `colour`, sRGB, darkened by `share` of each channel's headroom above
/// [`FLOOR`] in linear light, each channel by its own part of it ([`WARMTH`]).
/// A channel at or under the floor keeps its value to the bit: it is at its
/// floor already, and the floor never lifts it. `colour` is read clamped to
/// `0..=1`, which is what the painter writes. See the module's docs.
#[must_use]
pub(crate) fn shade(colour: Vec3, share: f32) -> Vec3 {
    let share = share.clamp(0.0, 1.0);
    let colour = colour.clamp(Vec3::ZERO, Vec3::ONE);
    if share == 0.0 {
        return colour;
    }
    let kept = (Vec3::ONE - share * WARMTH).max(Vec3::ZERO);
    let channel = |value: f32, kept: f32| {
        let linear = decode(value);
        if linear <= FLOOR {
            value
        } else {
            encode(FLOOR + (linear - FLOOR) * kept)
        }
    };
    Vec3::new(
        channel(colour.x, kept.x),
        channel(colour.y, kept.y),
        channel(colour.z, kept.z),
    )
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
    fn the_transfer_functions_invert_each_other_and_meet_the_floor() {
        for step in 0..=255u32 {
            let value = step as f32 / 255.0;
            assert!((encode(decode(value)) - value).abs() < 1e-5, "{step}");
        }
        // sRGB 30 is the tolerant floor; the constant rounds it up a hair.
        let thirty = decode(30.0 / 255.0);
        assert!(thirty < FLOOR && FLOOR - thirty < 1e-4, "{thirty}");
        assert_eq!((encode(FLOOR) * 255.0) as u8, 30);
    }

    #[test]
    fn a_shade_never_takes_a_channel_under_the_floor_nor_lifts_one() {
        let deep = Vec3::new(0.190, 0.154, 0.125);
        for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let out = shade(deep, share);
            for (before, after) in deep.to_array().into_iter().zip(out.to_array()) {
                assert!(after <= before + 1e-6, "{share}: {before} -> {after}");
                assert!(
                    decode(after) >= FLOOR - 1e-6,
                    "{share}: {before} -> {after}"
                );
            }
        }
        // A channel already under the floor is at its floor: kept to the bit,
        // never raised to it, while a channel above it still darkens.
        let under = Vec3::new(0.30, 0.10, 0.05);
        let out = shade(under, 1.0);
        assert_eq!((out.y, out.z), (under.y, under.z), "{out}");
        assert!(out.x < under.x && decode(out.x) >= FLOOR - 1e-6, "{out}");
        // And nothing at all moves at no share.
        assert_eq!(shade(deep, 0.0), deep);
    }

    #[test]
    fn a_shade_keeps_skin_in_order_and_warms_all_but_the_deepest() {
        // Every ramp stop of the complexion, darkened at the crease lines'
        // strongest share: every channel falls and red stays over green over
        // blue; on every stop whose blue has headroom of its own the
        // saturation (range over max) grows, which is the warm shift.
        let saturation = |c: Vec3| (c.max_element() - c.min_element()) / c.max_element();
        let share = crate::texture::lines::K_LINE;
        let stops = [
            Vec3::new(0.96, 0.90, 0.82),
            Vec3::new(0.84, 0.732, 0.571),
            Vec3::new(0.51, 0.362, 0.265),
            Vec3::new(0.19, 0.154, 0.125),
        ];
        for base in stops {
            let out = shade(base, share);
            assert!(out.x < base.x && out.y < base.y && out.z < base.z, "{base}");
            assert!(out.x >= out.y && out.y >= out.z, "{base} -> {out}");
        }
        for base in &stops[..3] {
            let out = shade(*base, share);
            assert!(saturation(out) > saturation(*base), "{base} -> {out}");
        }
    }

    #[test]
    fn a_line_shows_on_the_deepest_complexion() {
        // **The defect it guards** (#502's critic): a floor of the colour's
        // own hue stood at 0.95 of the deepest tone, so a line's core moved it
        // one or two sRGB units, a luminance ratio of 0.97, and no line showed
        // on complexion VI. Channel by channel the same core takes the deepest
        // ramp stop to 0.79 of its luminance (0.48 on the palest stop).
        let luminance = |c: Vec3| {
            Vec3::new(0.2126, 0.7152, 0.0722).dot(Vec3::new(decode(c.x), decode(c.y), decode(c.z)))
        };
        let deep = Vec3::new(0.19, 0.154, 0.125);
        let ratio = luminance(shade(deep, crate::texture::lines::K_LINE)) / luminance(deep);
        assert!(
            ratio < 0.85,
            "the deepest tone keeps {ratio} of its luminance"
        );
    }
}
