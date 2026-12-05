//! One tone model for every term that shades or tints the skin (#502, #503).
//!
//! **Between a floor and a ceiling.** A physically based renderer expects a
//! non-metal's base colour inside sRGB 30 to 240 (Filament's tolerant range,
//! the research's section 4): under the floor a texel reads as mud rather
//! than shade, over the ceiling as a light source. The melanin ramp's deepest
//! stop sat a hair above that floor in blue, (48, 39, 32), until #508 lifted
//! it to the strict floor's luminance, and before this module its palest stop
//! sat over the ceiling in red, with every lift clamped at 255 (#503's
//! baseline: red at 255 on 82% of complexion I's head skin, no variation
//! left). So no term here moves a channel by a fixed share
//! of itself: every one moves it within the room the floor and the ceiling
//! leave it.
//!
//! **[`darken`] is a shade-indexed ramp.** Each colour has a dark end
//! (`dark_end`), built in sRGB HSV: its hue turned [`TURN`] toward red but
//! never past [`RED_LIMIT`], so nothing turns toward magenta, which reads as
//! a bruise; its saturation [`RICHER`] higher; its value [`DEPTH`] lower. A
//! shade goes from the colour toward that end by its share: the hue and the
//! saturation in step with the share, the value in linear light, so the
//! share is a share of the light and the warmth grows with the darkness.
//! That is the painter's warm shadow: a crease goes deeper and redder, and
//! never greyer than a plain shadow of the same luminance (the colour scaled
//! in linear light) by CIE76 chroma, nor than the colour by saturation. On the
//! palest stop a line's core at [`super::lines::K_LINE`] keeps 0.485 of the
//! luminance, its hue turns from 30 degrees to 19, its saturation rises from
//! 0.160 to 0.196, and its chroma is 11.6 where a plain shadow's is 9.7.
//! #503's builder mixed each channel in linear light instead, where the
//! brighter colour carries most of the light: the same core kept the colour's
//! hue within two degrees and the chroma of a plain shadow, warm in name
//! only.
//!
//! **For skin's hues.** The painter only darkens hues from red to yellow
//! (about 3 to 55 degrees, the ramp and its undertones), and the claims here
//! are made and tested there. Any colour keeps the floor and lifts no channel,
//! but a hue far from skin's (green, blue) can turn the long way round toward
//! red or lose a little saturation.
//!
//! **The floor bounds an end, not each channel.** Where an end's smallest
//! channel would fall under the floor, the end gives up depth or richness
//! ([`Yield`]), and its saturation never goes under the colour's own. A dark
//! end gives up depth: on the deepest tones it keeps the colour's value and
//! differs from it by hue, which is how the issue asks those tones' creases
//! to read. #502 shaded each channel toward one floor instead, red the least
//! and blue the most, and on the deepest stop blue sat at that floor already,
//! so the darkening came from red alone: at the lines' full share, 0.55,
//! (48, 39, 32) went to (40, 34, 30), its saturation from 0.34 to 0.25, the
//! grey "muddy" #503's done-when names. Here that stop went to (48, 35, 30),
//! saturation 0.34 to 0.36, a colour difference of 2.9. The deepest stop
//! since #508, (59.2, 47.9, 38.9) in sRGB units, goes to (58.3, 40.4, 34.0),
//! which the painter writes as (58, 40, 33): saturation 0.34 to 0.42 and
//! CIE76 chroma 8.4 to 10.5, a colour difference of 4.7.
//!
//! **The deep end.** On the ramp as #503 left it, the floor left complexion
//! VI's line a little over one L* unit of darkness (16.6 to 15.3) and the
//! rest as a turn toward red, a colour difference of 2.9 at a neutral
//! undertone and 1.2 at undertone -1, where a cool hue has already turned
//! toward the red limit: under the 2.3 a viewer notices side by side. #508
//! (the owner's call) lifted the deepest stop, hue and saturation kept,
//! until its luminance reached the strict floor, sRGB 50: the floor then
//! leaves a line's dark end room to grow richer, and the line takes 2.6 L*
//! units (20.8 to 18.2) and turns a* from 3.4 to 7.4, a colour difference of
//! 4.7 at a neutral undertone, 3.2 at -1 and 3.9 at +1, with its core at
//! least 1.06 times as chromatic as the colour at every undertone. The
//! research expects deep skin's creases to read by roughness as much as by
//! colour (#504).
//!
//! **[`pigment`] is the painter's own lerp, bounded.** A freckle mixes in
//! sRGB toward the colour times a pigment's keep, as it did before #503, so
//! on every tone where that end stays over the floor it paints as before.
//! Where it would fall under, the floor bounds the end as it bounds a dark
//! end, but the end gives up richness first: a freckle is denser melanin,
//! darker before it is redder. The lerp ran blue to sRGB 16 on complexion
//! VI; a per-channel share of the headroom (#503's builder) held the floor
//! but greyed the spot, saturation 0.34 to 0.25. Under the floor's bound a
//! full freckle on VI is the faintest on the ramp, a colour difference of
//! 4.6 (1.5 before #508 lifted the deep end), as freckles are on the deepest
//! skin.
//!
//! **[`shift_linear`] is signed, per channel.** A negative share darkens a
//! channel by that share of its headroom over [`FLOOR`]. A positive one lifts
//! it as the multiply it replaces did, by the share of the channel itself,
//! wherever the ceiling is far, and eases into [`CEILING`] as it nears it,
//! never reaching it: the lift `d = share * x` is taken as `d * h / (d + h)`,
//! with `h` the headroom under the ceiling, which is close to `d` while `d`
//! is small against `h` and close to `h` while `h` is small against `d`. A
//! lift by a share of the headroom alone took complexion VI's red, then 48,
//! to 87 at the mottle's full share, where the multiply moved it by 2; one
//! bounded by the smaller of the two (#503's builder) gave the default
//! complexion's blush almost no red, because every channel over sRGB 176 has
//! less headroom than itself. Nothing passes 240, and light skin keeps its
//! variation instead of clamping. The mottle and the blood use it.
//!
//! **Shares are clamped**: [`darken`]'s and [`pigment`]'s to `0..=1`,
//! [`shift_linear`]'s to `-1..=1`, and a share that is not a number moves
//! nothing. Each reads its colour clamped to `0..=1`, which is what the
//! painter writes, and each is deterministic: arithmetic and at most three
//! powers a call, nothing hashed.

use glam::Vec3;

/// The albedo floor, in linear light: sRGB 30, Filament's tolerant bound for
/// a non-metal's base colour, which the research's 0.013 rounds.
///
/// Provenance: **looked up** (Filament; the research's section 4). sRGB 30
/// decodes to 0.012983; 0.013 sits a hair above it, so a channel shaded down
/// to the floor still encodes to 30 when the painter truncates it to a byte.
/// The tolerant floor rather than the strict 50 because the melanin ramp's
/// deepest stop sits under 50 in green and blue: #508 lifted it until its
/// luminance, not its smallest channel, reached the strict floor.
pub(crate) const FLOOR: f32 = 0.013;

/// The albedo ceiling, in linear light: sRGB 240, Filament's upper bound for
/// a non-metal's base colour, the same in its strict and tolerant ranges.
///
/// Provenance: **looked up** for 240 (Filament; the research's section 4),
/// **derived** for the figure: 240 / 255 through [`decode`] is 0.8713671, and
/// this rounds it down by about a millionth, so the ceiling encodes to a hair
/// under 240, 239.9999 in sRGB units, which the painter's truncation writes as
/// 239 and never as 241. A lift eases toward it and never reaches it
/// ([`shift_linear`]).
pub(crate) const CEILING: f32 = 0.871_366;

/// [`FLOOR`] in sRGB, [`encode`]d: 0.1177410, 30.02 in sRGB units, which the
/// painter's truncation writes as 30. A constant because the shade terms
/// compare against it once or twice a channel and [`encode`] is a power.
///
/// Provenance: **derived**; `the_transfer_functions_invert_each_other_and_meet_the_bounds`
/// holds it to [`encode`]`(FLOOR)`.
pub(crate) const FLOOR_SRGB: f32 = 0.117_741_04;

/// How far a dark end's hue turns toward red, in degrees.
///
/// Provenance: **measured** against a target (#503), from 12: on complexion
/// VI as it then was, where the floor left the dark end the colour's own
/// value, the turn was all that drew a line, and at 12 the deepest stop's
/// line core differed from it by a CIE76 colour difference of 1.8, under the
/// 2.3 a viewer notices side by side; at 20 it was 2.9, and on the deepest
/// stop #508 lifted it is 4.7. Checked in the CPU close renders;
/// the lit matrix judges it. A shade turns its hue in step with its share,
/// so the palest stop's line core turns from 30 degrees to 19.
pub(crate) const TURN: f32 = 20.0;

/// The reddest hue a dark end turns to, in degrees: a few degrees short of
/// pure red, never past it toward magenta, which reads as a bruise.
///
/// Provenance: **chosen** (#503's scope). The melanin ramp's hues run from
/// about 18 degrees in the deep middle to 40 at the pale end, and its
/// coolest undertone turns them by 15, to 3 at the least: a hue already
/// under the limit keeps it.
pub(crate) const RED_LIMIT: f32 = 6.0;

/// How much more saturated a dark end is than its colour, as a share of the
/// colour's saturation.
///
/// **Set by chroma.** The smallest round figure that keeps every shade of the
/// ramp, at every undertone and every share, at least as chromatic by CIE76
/// chroma as a plain shadow of the same luminance (the colour scaled in
/// linear light): a hue turned toward red at an unchanged saturation is a
/// little greyer than that, so the turn alone made a warm shade a grey one.
/// At 0.15 the default complexion's line core had chroma 16.2 against a plain
/// shadow's 16.6 (#503's critic); at 0.4 it is 18.6, against #502's 22.0.
/// Before #508 lifted the deep end, complexion VI at a warm undertone fell
/// short of a plain shadow by up to 0.3, the floor capping its saturation;
/// since, no shade does.
///
/// **The floor trades it for depth.** A dark end gives up depth where the
/// floor bounds it ([`Yield::Depth`]), so on the deep middle of the ramp a
/// richer end has its value held up sooner: the line core of melanin 0.7
/// keeps 0.57 of its luminance, against 0.52 at 0.15. A core keeps 0.485 of
/// the palest stop's luminance, dips to 0.43 on the middle of the ramp
/// (melanin 0.5), and climbs from there to 0.805 at the deepest (0.89 before
/// #508 lifted the deep end).
///
/// Provenance: **measured** against that target (#503), from 0.15: at 0.3
/// the warm undertones of melanin 0 to 0.4 still fell under a plain shadow,
/// at 0.35 those of melanin 0.2 to 0.35.
pub(crate) const RICHER: f32 = 0.4;

/// How much darker a dark end is than its colour, as a share of the colour's
/// sRGB value, wherever the floor leaves it room.
///
/// Provenance: **measured** against a target (#503): that a line at
/// [`super::lines::K_LINE`] reads on complexion I about as strongly as under
/// #502, whose core kept 0.48 of the palest stop's luminance. At 0.7 it kept
/// 0.448; at 0.579, 0.485. Set after [`RICHER`], which takes a little
/// luminance with its saturation. Checked in the CPU close renders; the lit
/// matrix judges it.
pub(crate) const DEPTH: f32 = 0.579;

/// What an end gives up first where the floor bounds it: see `bounded`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Yield {
    /// Depth: the end's value rises until its smallest channel sits on the
    /// floor, and only where not even the colour's own value holds that does
    /// its saturation come down instead. [`darken`]'s dark end: on the
    /// deepest tones, which have no room to go darker, a shade turns warmer.
    Depth,
    /// Richness: the end's saturation comes down until its smallest channel
    /// sits on the floor, and only where not even the colour's own saturation
    /// holds that does its value rise. [`pigment`]'s end: a freckle is denser
    /// melanin, darker before it is redder. Under [`Yield::Depth`] a full
    /// freckle on melanin 0.7, (120, 84, 63), painted (108, 61, 38), an
    /// orange blotch, where the lerp it replaces painted (86, 50, 32); here it
    /// paints (86, 54, 38).
    Richness,
}

/// `colour`, sRGB, darkened by `share` toward its dark end: the
/// shade-indexed ramp of the module's docs, its hue and saturation in step
/// with the share and its value in linear light. Lifts no channel; a channel
/// at or under the floor ([`FLOOR_SRGB`]) keeps its value to the bit, and no
/// other channel goes under it. Share zero returns the clamped colour to the
/// bit. Made for skin's hues (the module's docs).
#[must_use]
pub(crate) fn darken(colour: Vec3, share: f32) -> Vec3 {
    let colour = colour.clamp(Vec3::ZERO, Vec3::ONE);
    // Also what a share that is not a number does.
    if share.is_nan() || share <= 0.0 {
        return colour;
    }
    let share = share.min(1.0);
    let (hue, saturation, value) = hsv(colour);
    if value <= f32::EPSILON {
        return colour;
    }
    let hue = signed(hue);
    let (dark_hue, rich, deep) = dark_end(hue, saturation, value);
    let value = if deep < value {
        let linear = decode(value);
        // Never above the colour, which the round trip could pass by an ulp.
        encode(linear + (decode(deep) - linear) * share).min(value)
    } else {
        value
    };
    kept(
        colour,
        from_hsv(
            hue + (dark_hue - hue) * share,
            saturation + (rich - saturation) * share,
            value,
        ),
    )
}

/// `colour`, sRGB, darkened by `share` toward a pigment that keeps `keep` of
/// each sRGB channel: a lerp in sRGB toward `colour * keep`, the painter's
/// own, with the floor bounding that end ([`Yield::Richness`]). Lifts no
/// channel; a channel at or under the floor ([`FLOOR_SRGB`]) keeps its value
/// to the bit, and no other channel goes under it. Made for skin's hues and
/// a keep that takes blue the most and red the least. See the module's docs.
#[must_use]
pub(crate) fn pigment(colour: Vec3, keep: Vec3, share: f32) -> Vec3 {
    let colour = colour.clamp(Vec3::ZERO, Vec3::ONE);
    if share.is_nan() || share <= 0.0 {
        return colour;
    }
    let share = share.min(1.0);
    let (_, saturation, value) = hsv(colour);
    if value <= f32::EPSILON {
        return colour;
    }
    let target = colour * keep.clamp(Vec3::ZERO, Vec3::ONE);
    // The painter's end itself wherever the floor leaves it, to the bit.
    let end = if target.min_element() >= FLOOR_SRGB {
        target.min(colour)
    } else {
        let (hue, rich, deep) = hsv(target);
        let (hue, rich, deep) = bounded(
            saturation,
            value,
            (signed(hue), rich, deep),
            Yield::Richness,
        );
        kept(colour, from_hsv(hue, rich, deep))
    };
    // Not glam's lerp, `colour * (1 - share) + end * share`, which can move a
    // channel the end keeps by an ulp either way, and one at sRGB 30 under
    // it: this is exact where the end keeps a channel, and never above the
    // colour, since the end never is.
    colour + (end - colour) * share
}

/// A colour in linear light moved channel by channel by `shares`, each
/// clamped to `-1..=1`, and returned in linear light: a negative share
/// darkens by that share of the channel's headroom over [`FLOOR`], a
/// positive one lifts by the share of the channel itself, eased under
/// [`CEILING`] so it never reaches it (the module's docs). A channel at or
/// under the floor is never darkened, one at or over the ceiling never
/// lifted, and one no share moves, or a share that is not a number, comes
/// back as it went in, to the bit. Read clamped to `0..=1`. In linear light
/// so a painter that applies several shifts in turn decodes and encodes once
/// (each round trip is three powers a texel).
#[must_use]
pub(crate) fn shift_linear(linear: Vec3, shares: Vec3) -> Vec3 {
    let linear = linear.clamp(Vec3::ZERO, Vec3::ONE);
    // glam's clamp takes a share that is not a number to -1, a full
    // darkening: zero it first.
    let shares =
        Vec3::select(shares.is_nan_mask(), Vec3::ZERO, shares).clamp(Vec3::splat(-1.0), Vec3::ONE);
    let channel = |value: f32, share: f32| moved(value, share).unwrap_or(value);
    Vec3::new(
        channel(linear.x, shares.x),
        channel(linear.y, shares.y),
        channel(linear.z, shares.z),
    )
}

/// A linear channel moved by a share in `-1..=1`, or `None` where the share
/// does not move it: zero, not a number, a lift at or over the ceiling, a
/// darkening at or under the floor. A lift is the share of the channel,
/// eased under the ceiling (the module's docs).
fn moved(linear: f32, share: f32) -> Option<f32> {
    if share > 0.0 && linear < CEILING {
        let (lift, room) = (share * linear, CEILING - linear);
        Some(linear + lift * room / (lift + room))
    } else if share < 0.0 && linear > FLOOR {
        Some(linear + share * (linear - FLOOR))
    } else {
        None
    }
}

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

/// The dark end [`darken`] goes toward, as a hue in degrees ([`signed`]), a
/// saturation and a value, for a colour of this hue, saturation and value:
/// the hue turned toward red, the saturation richer and the value deeper,
/// the floor bounding it ([`Yield::Depth`]). See the module's docs.
fn dark_end(hue: f32, saturation: f32, value: f32) -> (f32, f32, f32) {
    let turned = if hue < RED_LIMIT {
        hue
    } else {
        (hue - TURN).max(RED_LIMIT)
    };
    bounded(
        saturation,
        value,
        (turned, saturation * (1.0 + RICHER), value * (1.0 - DEPTH)),
        Yield::Depth,
    )
}

/// An end, hue, saturation and value, for a colour of `saturation` and
/// `value`, bounded so its smallest channel stays on the floor: its
/// saturation never under the colour's, its value never over it. Where the
/// end's smallest channel would fall under the floor it gives up what
/// `first` names, then the other; where even the colour's own value and
/// saturation leave a channel under the floor, the end keeps them and
/// differs by hue alone, and [`kept`] holds that channel.
fn bounded(saturation: f32, value: f32, end: (f32, f32, f32), first: Yield) -> (f32, f32, f32) {
    let floor = FLOOR_SRGB;
    let (hue, rich, deep) = end;
    // `min` then `max` rather than `clamp`, which panics on a bound that is
    // not a number.
    let mut rich = rich.min(1.0).max(saturation);
    let mut deep = deep.min(value).max(0.0);
    if deep * (1.0 - rich) >= floor {
        return (hue, rich, deep);
    }
    match first {
        Yield::Depth => {
            // The value that holds the smallest channel at the floor...
            deep = if rich < 1.0 {
                floor / (1.0 - rich)
            } else {
                f32::INFINITY
            };
            // ...and where not even the colour's own value holds it, the
            // colour's value with the saturation capped instead.
            if deep > value {
                deep = value;
                rich = rich.min(1.0 - floor / value).max(saturation);
            }
        }
        Yield::Richness => {
            // The saturation that holds the smallest channel at the floor...
            rich = if deep > 0.0 {
                (1.0 - floor / deep).max(saturation)
            } else {
                saturation
            };
            // ...and where not even the colour's own holds it, the value
            // that does, never over the colour's.
            if deep * (1.0 - rich) < floor {
                deep = if rich < 1.0 {
                    (floor / (1.0 - rich)).min(value)
                } else {
                    value
                };
            }
        }
    }
    (hue, rich, deep)
}

/// `moved` held to `colour` channel by channel: never above it, and a
/// channel at or under the floor kept to the bit. One over the floor never
/// goes under it: where the colour's smallest channel is under the floor
/// already, a turned hue can take the middle one there.
fn kept(colour: Vec3, moved: Vec3) -> Vec3 {
    let keep = |value: f32, moved: f32| {
        if value <= FLOOR_SRGB {
            value
        } else {
            moved.min(value).max(FLOOR_SRGB)
        }
    };
    Vec3::new(
        keep(colour.x, moved.x),
        keep(colour.y, moved.y),
        keep(colour.z, moved.z),
    )
}

/// A hue at or past 300 degrees read as negative: already past red, toward
/// magenta, so under [`RED_LIMIT`], kept rather than turned, and mixed
/// toward another hue the short way round.
fn signed(hue: f32) -> f32 {
    if hue >= 300.0 { hue - 360.0 } else { hue }
}

/// Hue in degrees `0..360`, saturation and value of an sRGB colour.
fn hsv(colour: Vec3) -> (f32, f32, f32) {
    let max = colour.max_element();
    let range = max - colour.min_element();
    if range <= f32::EPSILON || max <= f32::EPSILON {
        return (0.0, 0.0, max);
    }
    let hue = if max == colour.x {
        60.0 * ((colour.y - colour.z) / range).rem_euclid(6.0)
    } else if max == colour.y {
        60.0 * ((colour.z - colour.x) / range + 2.0)
    } else {
        60.0 * ((colour.x - colour.y) / range + 4.0)
    };
    (hue, range / max, max)
}

/// [`hsv`]'s inverse, for any hue in degrees. The largest channel is the
/// value to the bit, so a shade that keeps the value keeps that channel.
fn from_hsv(hue: f32, saturation: f32, value: f32) -> Vec3 {
    let range = value * saturation;
    let sector = hue.rem_euclid(360.0) / 60.0;
    let low = value - range;
    let middle = low + range * (1.0 - (sector % 2.0 - 1.0).abs());
    match sector as u32 {
        0 => Vec3::new(value, middle, low),
        1 => Vec3::new(middle, value, low),
        2 => Vec3::new(low, value, middle),
        3 => Vec3::new(low, middle, value),
        4 => Vec3::new(middle, low, value),
        _ => Vec3::new(value, low, middle),
    }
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
    use crate::texture::skin::RAMP;

    /// Rec. 709 luminance of an sRGB colour, in linear light.
    fn luminance(colour: Vec3) -> f32 {
        Vec3::new(0.2126, 0.7152, 0.0722).dot(colour.to_array().map(decode).into())
    }

    /// CIE L*a*b* of an sRGB colour, D65 white.
    fn lab(colour: Vec3) -> Vec3 {
        let [r, g, b] = colour.to_array().map(decode);
        let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
        let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175 * b;
        let z = (0.019_333_9 * r + 0.119_192 * g + 0.950_304_1 * b) / 1.088_83;
        let f = |t: f32| {
            let edge = 6.0f32 / 29.0;
            if t > edge.powi(3) {
                t.cbrt()
            } else {
                t / (3.0 * edge * edge) + 4.0 / 29.0
            }
        };
        let (fx, fy, fz) = (f(x), f(y), f(z));
        Vec3::new(116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
    }

    /// Skin-like colours: every hue of the ramp and its undertones and some,
    /// from near-neutral to saturated, from the deepest tone to the ceiling.
    fn skins() -> impl Iterator<Item = Vec3> {
        let stops = RAMP.into_iter().map(Vec3::from_array);
        let grid = (0..=10).flat_map(|h| {
            (1..=6).flat_map(move |s| {
                (0..=8).map(move |v| {
                    let hue = 4.0 * h as f32 + 6.0;
                    from_hsv(hue, 0.1 * s as f32, 0.15 + 0.1 * v as f32)
                })
            })
        });
        stops.chain(grid)
    }

    const SHARES: [f32; 6] = [0.0, 0.1, 0.25, 0.55, 0.8, 1.0];

    /// The base tones the painter starts from: melanin 0 to 1 in twentieths,
    /// each at five undertones from the coolest to the warmest.
    fn complexions() -> impl Iterator<Item = (f32, f32, Vec3)> {
        (0..=20).flat_map(|step| {
            [-1.0f32, -0.5, 0.0, 0.5, 1.0].map(move |undertone| {
                let melanin = step as f32 / 20.0;
                let tone = crate::texture::skin::SkinParams {
                    melanin,
                    undertone,
                    ..Default::default()
                }
                .base_tone();
                (melanin, undertone, tone)
            })
        })
    }

    /// CIE76 chroma of an sRGB colour.
    fn chroma(colour: Vec3) -> f32 {
        let lab = lab(colour);
        lab.y.hypot(lab.z)
    }

    /// `colour` scaled in linear light to `shade`'s luminance: the shadow
    /// that keeps the colour's chromaticity.
    fn plain_shadow(colour: Vec3, shade: Vec3) -> Vec3 {
        srgb(linear(colour) * (luminance(shade) / luminance(colour)))
    }

    #[test]
    fn the_transfer_functions_invert_each_other_and_meet_the_bounds() {
        for step in 0..=255u32 {
            let value = step as f32 / 255.0;
            assert!((encode(decode(value)) - value).abs() < 1e-5, "{step}");
        }
        // sRGB 30 is the tolerant floor; the constant rounds it up a hair.
        let thirty = decode(30.0 / 255.0);
        assert!(thirty < FLOOR && FLOOR - thirty < 1e-4, "{thirty}");
        assert_eq!((encode(FLOOR) * 255.0) as u8, 30);
        // The floor in sRGB is the floor encoded, and truncates to 30.
        assert!(
            (FLOOR_SRGB - encode(FLOOR)).abs() < 2e-7,
            "{}",
            encode(FLOOR)
        );
        assert_eq!((FLOOR_SRGB * 255.0) as u8, 30);
        assert!(decode(FLOOR_SRGB) >= FLOOR - 1e-7);
        // sRGB 240 is the ceiling; the constant rounds it down a hair, so it
        // never truncates to 241.
        let forty = decode(240.0 / 255.0);
        assert!(CEILING <= forty && forty - CEILING < 2e-6, "{forty}");
        assert!(encode(CEILING) * 255.0 <= 240.0);
        assert!(encode(CEILING) * 255.0 > 239.99);
    }

    #[test]
    fn darken_never_lifts_a_channel_nor_takes_one_under_the_floor() {
        for colour in skins().chain([
            Vec3::new(0.30, 0.10, 0.05),
            Vec3::new(0.30, 0.20, 0.05),
            Vec3::ZERO,
            Vec3::ONE,
        ]) {
            for share in SHARES {
                let out = darken(colour, share);
                for (before, after) in colour.to_array().into_iter().zip(out.to_array()) {
                    assert!(after <= before, "{colour} at {share}: {before} -> {after}");
                    assert!(
                        decode(after) >= decode(before).min(FLOOR) - 1e-6,
                        "{colour} at {share}: {before} -> {after}"
                    );
                }
            }
        }
        // A channel already under the floor is kept to the bit, never raised
        // to it, while one above it still darkens: here blue sits under the
        // floor, so the dark end keeps the colour's value and turns its hue,
        // and green falls toward the floor but not under it.
        let under = Vec3::new(0.30, 0.20, 0.05);
        let out = darken(under, 1.0);
        assert_eq!((out.x, out.z), (under.x, under.z), "{out}");
        assert!(out.y < under.y && decode(out.y) >= FLOOR - 1e-6, "{out}");
    }

    #[test]
    fn a_dark_end_turns_toward_red_and_never_past_the_limit() {
        // **Never toward magenta**: a skin hue turns toward red, by at most
        // the turn, and stops at the limit; one already under the limit, or
        // past red, keeps its hue. The shade itself turns between the two.
        for colour in skins() {
            let (hue, saturation, value) = hsv(colour);
            let (dark, ..) = dark_end(signed(hue), saturation, value);
            assert!(dark <= hue + 1e-3, "{colour}: {hue} -> {dark}");
            assert!(dark >= RED_LIMIT - 1e-3, "{colour}: {hue} -> {dark}");
            assert!(dark >= hue - TURN - 1e-3, "{colour}: {hue} -> {dark}");
            for share in SHARES {
                let (turned, ..) = hsv(darken(colour, share));
                assert!(
                    turned <= hue + 1e-2 && turned >= dark - 1e-2,
                    "{colour} at {share}: {hue} -> {turned}, its end {dark}"
                );
            }
        }
        let (hue, saturation, value) = hsv(from_hsv(350.0, 0.3, 0.6));
        let (dark, ..) = dark_end(signed(hue), saturation, value);
        assert!((dark + 10.0).abs() < 0.5, "350 degrees turned to {dark}");
    }

    #[test]
    fn a_shade_turns_its_hue_in_step_with_its_share() {
        // **Warm at every strength, not only at the dark end.** #503's
        // builder mixed each channel in linear light, where the brighter
        // colour carries most of the light: the palest stop's line core kept
        // its hue within two degrees (30 to 28) and the chroma of a plain
        // shadow. On every ramp stop the hue now moves by the share of the
        // way to its dark end's.
        for stop in RAMP.map(Vec3::from_array) {
            let (hue, ..) = hsv(stop);
            let dark = (hue - TURN).max(RED_LIMIT);
            for step in 0..=20 {
                let share = step as f32 / 20.0;
                let (turned, ..) = hsv(darken(stop, share));
                let expected = hue + (dark - hue) * share;
                assert!(
                    (turned - expected).abs() < 0.1,
                    "{stop} at {share}: {turned} against {expected}"
                );
            }
        }
        let pale = Vec3::from_array(RAMP[0]);
        let (hue, ..) = hsv(darken(pale, crate::texture::lines::K_LINE));
        assert!(
            hue < 20.0,
            "the palest stop's line core sits at {hue} degrees"
        );
    }

    #[test]
    fn darken_is_never_greyer_than_the_colour() {
        // Saturation (range over max) of every complexion's shade, at every
        // share: never lower than the tone's own, the "muddy" #502's per-
        // channel floor made of the deepest (0.34 to 0.25 at the lines'
        // share).
        let saturation = |c: Vec3| hsv(c).1;
        for (melanin, undertone, tone) in complexions() {
            for step in 0..=20 {
                let share = step as f32 / 20.0;
                let out = darken(tone, share);
                assert!(
                    saturation(out) >= saturation(tone) - 1e-3,
                    "melanin {melanin}, undertone {undertone}, share {share}: {} -> {}",
                    saturation(tone),
                    saturation(out)
                );
            }
        }
    }

    #[test]
    fn a_shade_is_never_greyer_than_a_plain_shadow() {
        // **Warm, not grey, by chroma** (#503's critic): a hue turned toward
        // red at an unchanged saturation is a little greyer than a plain
        // shadow of the same luminance, so a shade must gain enough
        // saturation (`RICHER`) to stay at least as chromatic as that shadow,
        // on every complexion at every share. Before #508 lifted the deep
        // end, the deepest tone at a warm undertone needed a slack of 0.35
        // here, the floor capping its saturation; none does now.
        for (melanin, undertone, tone) in complexions() {
            for share in [0.1f32, 0.3, crate::texture::lines::K_LINE, 0.8, 1.0] {
                let shade = darken(tone, share);
                let (got, plain) = (chroma(shade), chroma(plain_shadow(tone, shade)));
                assert!(
                    got >= plain - 1e-3,
                    "melanin {melanin}, undertone {undertone}, share {share}: \
                     chroma {got} against a plain shadow's {plain}"
                );
            }
        }
    }

    #[test]
    fn darken_never_raises_a_channel_as_its_share_grows() {
        // Monotone channel by channel, not only in luminance: a deeper shade
        // never lightens any channel of a shallower one.
        for colour in skins() {
            let mut last = colour;
            for step in 1..=20 {
                let now = darken(colour, step as f32 / 20.0);
                for axis in 0..3 {
                    assert!(
                        now[axis] <= last[axis] + 1e-6,
                        "{colour} at step {step}: {last} -> {now}"
                    );
                }
                last = now;
            }
        }
    }

    #[test]
    fn darken_is_monotone_in_its_share_and_the_identity_at_zero() {
        for colour in skins() {
            assert_eq!(darken(colour, 0.0), colour, "{colour}");
            assert_eq!(darken(colour, f32::NAN), colour, "{colour}");
            let mut last = luminance(colour);
            for step in 1..=20 {
                let now = luminance(darken(colour, step as f32 / 20.0));
                assert!(
                    now <= last + 1e-6,
                    "{colour} at step {step}: {last} -> {now}"
                );
                last = now;
            }
        }
    }

    #[test]
    fn a_shift_keeps_both_bounds_and_both_signs() {
        let colours =
            skins()
                .map(linear)
                .chain([Vec3::ZERO, Vec3::ONE, linear(Vec3::new(0.95, 0.5, 0.1))]);
        for colour in colours {
            for share in [-1.0f32, -0.5, -0.1, 0.0, 0.1, 0.5, 1.0, 3.0, -3.0] {
                for axis in 0..3 {
                    let mut shares = Vec3::ZERO;
                    shares[axis] = share;
                    let out = shift_linear(colour, shares);
                    let (before, after) = (colour[axis], out[axis]);
                    // Only the channel asked moves, the others to the bit.
                    for other in (0..3).filter(|&other| other != axis) {
                        assert_eq!(out[other], colour[other], "{colour} {shares}");
                    }
                    if share > 0.0 {
                        assert!(after >= before, "{colour} {shares}: {before} -> {after}");
                        assert!(
                            after <= before.max(CEILING) + 1e-6,
                            "{colour} {shares}: {before} -> {after}"
                        );
                    } else if share < 0.0 {
                        assert!(after <= before, "{colour} {shares}: {before} -> {after}");
                        assert!(
                            after >= before.min(FLOOR) - 1e-6,
                            "{colour} {shares}: {before} -> {after}"
                        );
                    } else {
                        assert_eq!(after, before, "{colour}");
                    }
                }
            }
        }
        // A lift never more than the same share of the channel itself: a
        // deep channel is tinted, not lit (the module's docs).
        let deep = linear(Vec3::from_array(RAMP[RAMP.len() - 1]));
        let lifted = shift_linear(deep, Vec3::splat(0.1));
        for axis in 0..3 {
            let ratio = lifted[axis] / deep[axis];
            assert!(ratio <= 1.1 + 1e-4, "{axis}: {ratio}");
        }
        // A share that is not a number moves nothing; glam's clamp alone
        // would make it -1, a full darkening (#503's critic).
        let colour = linear(Vec3::new(0.6, 0.5, 0.4));
        assert_eq!(shift_linear(colour, Vec3::new(f32::NAN, 0.0, 0.0)), colour);
        assert_eq!(shift_linear(colour, Vec3::splat(f32::NAN)), colour);
    }

    #[test]
    fn a_lift_is_the_share_of_the_channel_where_the_ceiling_is_far() {
        // **The old multiply wherever there is room** (#503's critic): a lift
        // bounded by the smaller of the channel and its headroom gave every
        // channel over sRGB 176 only a share of its headroom, so the default
        // complexion's blush lost its red (232 at a blood of 0.1, where the
        // multiply gave 238). The eased lift stays within a tenth of the
        // share of the channel while that is under a tenth of the headroom,
        // and still never reaches the ceiling.
        for step in 1..=99 {
            let x = step as f32 / 100.0 * CEILING;
            for share in [0.01f32, 0.05, 0.1, 0.3, 0.6, 1.0] {
                let lifted = shift_linear(Vec3::splat(x), Vec3::splat(share)).x;
                let (lift, room) = (share * x, CEILING - x);
                assert!(lifted < CEILING, "{x} at {share}: {lifted}");
                assert!(lifted - x <= lift + 1e-7, "{x} at {share}: {lifted}");
                if lift <= 0.1 * room {
                    assert!(
                        lifted - x >= 0.9 * lift,
                        "{x} at {share}: lifted {} of {lift}",
                        lifted - x
                    );
                }
            }
        }
    }

    #[test]
    fn a_line_shows_on_the_deepest_complexion_by_hue_and_keeps_its_chroma() {
        // **The defects it guards.** #502's critic found a floor of the
        // colour's own hue at 0.95 of the deepest tone, so a line's core
        // moved it one or two sRGB units and no line showed on complexion VI;
        // #502's per-channel floor then drew it by taking red down alone,
        // greyer than the skin (saturation 0.34 to 0.25). Here the core must
        // differ from the deepest tone by a colour difference a viewer sees
        // side by side, CIE76 3.0 (2.3 is the usual just-noticeable figure),
        // with chroma no lower than the tone's, at every undertone.
        //
        // **What the floor leaves** (the module's docs): on the deep end
        // #503 left, a cool undertone's line turned only toward the red
        // limit, 1.2 at undertone -1, and a warm one kept 0.93 of its chroma.
        // Since #508 lifted the deepest stop to the strict floor's luminance
        // the model gives 3.2 at -1, 4.7 at a neutral undertone and 3.9 at
        // +1, and at least 1.069 of the chroma.
        for undertone in [-1.0f32, -0.5, -0.25, 0.0, 0.25, 0.5, 1.0] {
            let deep = crate::texture::skin::SkinParams {
                melanin: 1.0,
                undertone,
                ..Default::default()
            }
            .base_tone();
            let core = darken(deep, crate::texture::lines::K_LINE);
            let (before, after) = (lab(deep), lab(core));
            let difference = before.distance(after);
            println!(
                "undertone {undertone}: {deep} -> {core}: lab {before} -> {after}, \
                 delta E {difference}"
            );
            assert!(
                difference >= 3.0,
                "undertone {undertone}: the deepest tone's line differs by {difference}"
            );
            assert!(
                chroma(core) >= chroma(deep),
                "undertone {undertone}: the deepest tone's line lost chroma: {} -> {}",
                chroma(deep),
                chroma(core)
            );
        }
        // And on the palest stop the line reads about as strongly as #502's,
        // whose core kept 0.48 of its luminance.
        let pale = Vec3::from_array(RAMP[0]);
        let ratio = luminance(darken(pale, crate::texture::lines::K_LINE)) / luminance(pale);
        assert!((0.43..=0.53).contains(&ratio), "the palest keeps {ratio}");
    }

    /// A freckle's keep, as `texture::skin` paints it.
    const FRECKLE: Vec3 = Vec3::new(0.62, 0.45, 0.34);

    #[test]
    fn a_pigment_is_the_painters_lerp_wherever_the_floor_leaves_its_end() {
        // A freckle on every tone whose end stays over the floor paints as
        // the sRGB lerp it was before #503, to well under a byte.
        let mut checked = 0;
        for colour in skins() {
            let target = colour * FRECKLE;
            if target.min_element() < FLOOR_SRGB {
                continue;
            }
            checked += 1;
            for share in SHARES {
                let out = pigment(colour, FRECKLE, share);
                let lerp = colour.lerp(target, share);
                assert!(
                    (out - lerp).abs().max_element() < 1e-6,
                    "{colour} at {share}: {out} against {lerp}"
                );
            }
        }
        assert!(checked > 100, "only {checked} colours checked");
    }

    #[test]
    fn a_pigment_keeps_the_floor_lifts_nothing_and_is_never_greyer() {
        for colour in skins().chain([Vec3::new(0.30, 0.20, 0.05), Vec3::ZERO, Vec3::ONE]) {
            for share in SHARES {
                let out = pigment(colour, FRECKLE, share);
                for (before, after) in colour.to_array().into_iter().zip(out.to_array()) {
                    assert!(after <= before, "{colour} at {share}: {before} -> {after}");
                    assert!(
                        decode(after) >= decode(before).min(FLOOR) - 1e-6,
                        "{colour} at {share}: {before} -> {after}"
                    );
                }
                // **Never grey**: #503's builder took each channel down by a
                // share of its headroom, which on complexion VI held blue on
                // the floor while red fell, saturation 0.34 to 0.25.
                if decode(colour.min_element()) > FLOOR {
                    assert!(
                        hsv(out).1 >= hsv(colour).1 - 1e-3,
                        "{colour} at {share}: {} -> {}",
                        hsv(colour).1,
                        hsv(out).1
                    );
                }
            }
        }
        assert_eq!(
            pigment(Vec3::splat(0.5), FRECKLE, f32::NAN),
            Vec3::splat(0.5)
        );
    }

    #[test]
    fn a_pigment_keeps_a_channel_at_the_floor_to_the_bit() {
        // glam's lerp lost an ulp on a channel the end keeps, and a channel at
        // exactly sRGB 30 then truncated to 29 (#503's critic).
        for byte in [20u8, 25, 28, 29, 30] {
            let colour = Vec3::new(0.4, 0.18, f32::from(byte) / 255.0);
            for step in 1..=100 {
                let share = step as f32 / 100.0;
                let out = pigment(colour, FRECKLE, share);
                assert_eq!(out.z, colour.z, "blue {byte} at {share}");
                assert_eq!((out.z * 255.0) as u8, byte, "blue {byte} at {share}");
            }
        }
    }

    #[test]
    fn a_bounded_pigment_keeps_the_painters_depth_where_the_colours_saturation_allows() {
        // **Darker before redder** (`Yield::Richness`): where the painter's
        // end falls under the floor but the colour's own saturation still
        // holds the floor at that end's value, the end keeps the value and
        // gives up saturation alone, so a full freckle is as dark as the lerp
        // painted it.
        let floor = FLOOR_SRGB;
        let mut checked = 0;
        for colour in skins() {
            let target = colour * FRECKLE;
            let (_, saturation, _) = hsv(colour);
            let value = target.max_element();
            if target.min_element() >= floor || value * (1.0 - saturation) < floor {
                continue;
            }
            checked += 1;
            let out = pigment(colour, FRECKLE, 1.0);
            assert!(
                (out.max_element() - value).abs() < 1e-5,
                "{colour}: {out} against the lerp's value {value}"
            );
        }
        assert!(checked > 10, "only {checked} colours checked");
    }
}
