//! Painting skin into a baked atlas.
//!
//! The layer stack is the one stylised character art converges on, and it is
//! mostly *texture* rather than shading — which is why it is worth doing well
//! here rather than deferring it to a shader:
//!
//! 1. a base tone along a melanin ramp, shifted by undertone;
//! 2. **subdermal colour** where blood runs close to the surface — cheeks, ears,
//!    knuckles, knees. Overwatch shipped a dedicated "blood map" for exactly
//!    this, and it does more for skin reading as skin than any lighting model;
//! 3. cavity shading, darkening and reddening creases;
//! 4. freckles as masked high-frequency detail, and hair painted through the
//!    follicle regions the grown layer shares.
//!
//! Every layer samples noise in **body space, never atlas space**. Atlas space
//! is discontinuous across chart boundaries, so a freckle field sampled there
//! would visibly break at every seam; body space is continuous by construction,
//! so detail flows over a shoulder without noticing the seam beneath it.
//!
//! Colours are authored and blended directly in sRGB, the way a texture painter
//! works, rather than in linear light. [`TextureMap::albedo`] is sRGB-encoded,
//! so this is also what the container asks for. **The skin's shade and tint
//! terms go through `texture::shade`** (#503): the mottle, the blood, the
//! composition's cavity band, the freckles and the crease lines each move a
//! colour within the room the albedo floor and ceiling leave it, the shade
//! and tint terms in linear light, so no skin texel leaves sRGB 30 to 240.

use glam::Vec3;
use noise::{NoiseFn, Simplex};
use serde::{Deserialize, Serialize};
use symbios_texture::generator::TextureMap;
use symbios_texture::normal::{BoundaryMode, height_to_normal};

use super::bake::{AtlasGeometry, Footprint, Footprints};
use super::lines::{K_LINE, Lines};
use super::occlusion::Occlusion;
use super::shine::Shine;
use crate::hair::follicle::{Follicle, Follicles};
use crate::hair::painted::PaintedHair;
use crate::plan::{Composites, Zone};
use crate::rig::Rig;

/// The painted hair layer, and the regions it is painted through.
///
/// Bundled because the two are useless apart: a colour with no mask paints the
/// whole head and a mask with no colour paints nothing.
#[derive(Clone, Copy, Debug)]
pub struct PaintedLayer<'a> {
    /// Where each kind of hair may grow on this head.
    pub follicles: &'a Follicles,
    /// What to paint in each of those regions.
    pub painted: &'a PaintedHair,
}

/// The melanin ramp, palest to deepest, in sRGB.
///
/// Fitted to the ten shades of the **Monk Skin Tone Scale** — Ellis Monk's open
/// scale, developed with Google to replace Fitzpatrick in computer vision —
/// rather than authored by eye. A skin-tone ramp is the one thing in this crate
/// where "it looks right to me" is the least trustworthy possible test, and a
/// published reference is available for free.
///
/// It replaces a two-stop cosine ramp between a pale and a deep colour, and
/// measuring the two against each other says exactly why two stops cannot work:
///
/// - **Hue was flat.** The old ramp held 18–21° from end to end. Real skin runs
///   30–40° at the pale end, falls through the high teens in the middle, and
///   comes back up toward 26° at the deepest. A straight line between two
///   colours cannot do that, which is what "give it an interior control point"
///   meant.
/// - **Saturation was inverted where it matters most.** The old ramp climbed
///   monotonically to `0.56` at full melanin. The reference *peaks* near `0.48`
///   around the seventh shade and falls to `0.22` at the tenth: deep skin is
///   darker and **less** saturated, not more. Climbing saturation into a dark
///   value is the definition of a garish orange, and that is what the deep end
///   was.
/// - **It did not go dark enough.** The old deepest tone sat at value `0.28`,
///   about the eighth shade. The scale reaches `0.16`.
///
/// **Hue and value are the reference's; saturation is held up at the ends.**
/// That deviation was forced by the render, and measuring the lit result is the
/// only way it showed. The scale's outermost chips are nearly neutral — 0.07
/// saturation at the palest, 0.22 at the deepest — which is right for a chip
/// judged flat under neutral light and wrong for a character: rendered against
/// a cool fill, melanin `0.05` came back at 0.05 saturation, a colourless
/// mannequin, and melanin `0.95` at 0.21, charcoal-grey. The middle of the
/// ramp, where the reference is already saturated, needed nothing — melanin
/// `0.70` measured 0.52 and read as skin immediately.
///
/// So the ends are lifted to 0.16 and 0.34, and the deepest value is raised
/// from `0.16` to `0.19` (and to `0.232` since #508, below). That is a
/// deliberate move from a colorimetric scale toward the stylised
/// semi-realistic target the project is aimed at, and it keeps everything
/// the reference is actually being used for: the hue curve,
/// and saturation that *peaks* in the deep middle and falls away either side
/// rather than climbing into the dark.
///
/// One more stop moved, for an unrelated reason. The scale is a set of sample
/// chips, not a ramp, and its third chip is *lighter* than its second — read as
/// a slider it briefly runs backwards. The third stop is darkened from `0.97`
/// to `0.94` to fix that. Imperceptible either way, and still worth doing:
/// dragging melanin up has to darken skin at every point on the axis, and
/// `the_ramp_runs_dark_monotonically` is what noticed.
///
/// **The two palest stops sit under the albedo ceiling** (#503). Their red
/// was 0.960 and 0.950, sRGB 245 and 242, over the 240 a physically based
/// renderer allows a non-metal's base colour ([`super::shade::CEILING`]),
/// and every lift on top clamped at 255: red read 255 on 82% of complexion
/// I's head skin, with no variation left. Each is scaled by one factor
/// across its three channels, 0.9804 and 0.9907, until its red is 240 / 255,
/// so hue and saturation keep and only value moves, by two and one percent;
/// the second stop stays a hair lighter than the third (0.9412 against
/// 0.940), so the ramp still runs dark. Their value is now the same, so from
/// melanin 0 to 0.11 the tone darkens by luminance alone, green and blue
/// falling under an unchanged red, which `the_ramp_runs_dark_monotonically`
/// allows. Provenance: **derived**.
///
/// **The deepest stop's luminance sits on the strict albedo floor** (#508,
/// the owner's call). At (0.190, 0.154, 0.125), sRGB (48, 39, 32), its
/// luminance was sRGB 41 and its blue a hair over the tolerant floor 30, so
/// the shade terms had nothing to take: a crease line's core differed from it
/// by a CIE76 colour difference of 2.9 at a neutral undertone and 1.2 at
/// undertone -1, under the 2.3 a viewer notices. It is scaled by one factor,
/// 1.2209, until its luminance is sRGB 50, the strict floor (Filament), so
/// hue and saturation keep; the line's core now differs by 3.2 to 4.7 across
/// the undertones. Stop 8 is scaled by 1.1290 to keep its place between
/// stops 7 and 9, a quarter of the way up in value from stop 9 as before, so
/// the last stretch of the slider still darkens. Deep skin goes from L* 16.6
/// to 20.8, still under the measured albedo of the deepest skin, sRGB
/// (85, 63, 39).
/// Provenance: **derived** from that target, chosen by render among a lift
/// to blue 40, to blue 50 and to the measured albedo (#503's evidence,
/// `exports/skin-matrix/findings/503-tone/deep-*`): this one, within a unit
/// of blue 40, is the largest that still reads as the deepest complexion
/// rather than as V.
pub(crate) const RAMP: [[f32; 3]; 10] = [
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

/// How far each end of the undertone axis rotates the hue, in degrees.
///
/// A rotation, in degrees, because that is the quantity the axis is *about* —
/// and getting there took two wrong answers, both of which measured as the same
/// failure at opposite ends of the ramp.
///
/// The original shift was **absolute**: `0.06` of blue whatever lay underneath
/// it. That is 15% of the blue in the palest complexion and **100%** of the blue
/// in the deepest, so full warmth drove deep skin to `rgb(71, 52, 15)` — a
/// garish orange rather than a complexion.
///
/// Making the shift **proportional to each channel** fixed the deep end and
/// broke the pale one, for the mirror-image reason. The palest tones are nearly
/// neutral — barely 7% saturated — so a 7.5% swing of green against blue is
/// enormous in *hue* terms even while it is tiny in absolute ones: it clipped
/// green and swung the pale end from magenta to yellow-green.
///
/// What is actually wanted is the same *hue* movement everywhere, and saying so
/// directly costs one conversion. Value and saturation are untouched, so no
/// channel can clip and no tone can leave the skin range it started in.
const UNDERTONE_DEGREES: f32 = 15.0;
/// How blood shifts the skin's colour where it runs close to the surface: a
/// share per unit of blood for each channel, red, green and blue, given to
/// [`super::shade::shift_linear`].
///
/// A *shift*, not a colour to blend toward: haemoglobin absorbs green and blue
/// and passes red, so it warms the existing tone rather than replacing it.
/// Blending toward a red target instead crushes the other channels and turns
/// every knuckle salmon-pink.
///
/// **Bounded since #503**: green and blue give up a share of their headroom
/// over the floor, red gains a share of its headroom under the ceiling. It
/// was a multiply by `1 + (0.30, -0.10, -0.13) * blood`, which on the
/// default complexion drove red past 255 from a blood of 0.34 of the 0.9 it
/// reaches, clamped, so a stronger blush showed only by green and blue
/// falling.
///
/// Provenance: **measured**, against that multiply. Green and blue are
/// fitted on the default complexion over the whole blood range, 0 to 0.9,
/// within 0.35 of an sRGB unit (on complexion V within 0.5 and 1.3). Red is
/// fitted where the ceiling is far, on complexion V, whose red lifts by
/// nearly the share of itself ([`super::shade::shift_linear`]), within 1.3
/// of a unit; on the default complexion the lift eases under the ceiling,
/// 235.7 at a blood of 0.1 where the multiply gave 238.4, and 239.1 at the
/// strongest blood.
const SUBDERMAL_TINT: Vec3 = Vec3::new(0.805, -0.22, -0.28);

/// How far the skin's broad mottling moves each channel at the noise field's
/// extremes, as a share for [`super::shade::shift_linear`]: lifted by it toward the
/// ceiling where the field is positive, darkened toward the floor where it
/// is negative.
///
/// Provenance: **measured**, against the multiply by `1 + noise * 0.035` it
/// replaces (#503): on the default complexion the darker half matches it
/// within 0.1 of an sRGB unit in every channel. The lighter half rises
/// (4.1, 5.9, 5.6) against (8.1, 7.4, 6.1): the lift eases under the ceiling
/// ([`super::shade::shift_linear`]), and red has 9 units under 240 on that
/// complexion. So on the palest tones the field darkens a little on average,
/// by 2.0 units of red on the default complexion and 4.2 on I, where red sits
/// at the ceiling and only darkens. On complexion VI (since #508) the lift is
/// the share of the channel itself, 2.4 units of red against the multiply's
/// 2.1, and the floor eases the darker half, 1.7 against 2.1.
const MOTTLE: f32 = 0.079;

/// How dark the body composition's share of a fold paints, as a share of the
/// way to the skin's dark end ([`super::shade::darken`]) per unit of that
/// share.
///
/// Provenance: **measured**, against the multiply by
/// `1 - (crease - fold) * 0.35` it replaces (#503): on the default complexion
/// the luminance it takes away matches within 0.13 of a percent over the
/// whole band, 0 to 0.25 (the most [`DEFINITION_INK`] and [`AGE_INK`]
/// together can add, at a fold of two thirds), 18.6% at the top of it. It
/// darkens toward a warmer, deeper tone rather than scaling the colour, and
/// on complexion VI the floor leaves it 6.4% of the luminance where the
/// multiply took 15.6% (3.6% before #508 lifted the deep end).
const K_BAND: f32 = 0.72;

/// What a freckle keeps of each channel at its strongest, in sRGB, red,
/// green and blue: a freckle is a patch of denser melanin, which absorbs
/// blue the most and red the least.
///
/// Provenance: **chosen** before #503, which recorded none for it and keeps
/// the value. Since #503 the floor bounds the pigment's end
/// ([`super::shade::pigment`]): on every tone where `colour * FRECKLE_KEEP`
/// stays over sRGB 30 a freckle paints as before, and on the deepest it holds
/// the floor and keeps its colour's saturation, where the lerp ran blue to
/// sRGB 16 on complexion VI. There a full freckle is the faintest on the
/// ramp, a CIE76 colour difference of 4.6 (6.5 at melanin 0.9, 32 on the
/// default complexion), as freckles are on the deepest skin; before #508
/// lifted the deep end it all but vanished, at 1.5.
const FRECKLE_KEEP: Vec3 = Vec3::new(0.62, 0.45, 0.34);

/// How far toward [`FRECKLE_KEEP`]'s pigment a freckle's core goes.
///
/// Provenance: **chosen** before #503, which recorded none for it and keeps
/// the value.
const FRECKLE_REACH: f32 = 0.75;

/// The colour the mouth's cavity is painted, in sRGB: #154's dark red held to
/// the albedo floor (#507).
///
/// #154 painted it (0.23, 0.08, 0.07), sRGB (58, 20, 17), a deep warm dark
/// standing in for the depth a 13 mm pocket does not have; green and blue
/// sat under the floor ([`super::shade::FLOOR_SRGB`], sRGB 30) on 56.71% of
/// the mouth's 559 texels at every complexion. Here the floor bounds it as
/// it bounds a pigment's end ([`super::shade::pigment`]): its saturation
/// comes down until its smallest channel sits on the floor, from 0.696 to
/// 0.488, and its hue (3.75 degrees) and its value (0.23) are kept. So it is
/// as dark as it was by value and gives up richness: L* 12.5 to 15.7, CIE76
/// chroma 21.7 to 14.4, written as (58, 31, 30). The pocket's occlusion is
/// in the ORM's red (#501, 0.23 to 0.57 over the cavity), which Bevy applies
/// to ambient light only, so the albedo still carries the darkness the
/// pocket cannot cast under a direct light. bevy_symbios_avatar's skin
/// material lays that red on direct light too since its #66, which darkens
/// the open mouth further under a lamp; in its viewer, by day and under the
/// lamp at complexions I and VI, it still reads as a mouth.
///
/// Provenance: **derived** from #154's colour and the floor, and held to
/// both by `the_mouth_s_cavity_sits_on_the_floor_at_its_old_hue_and_value`.
/// **Checked by render** (#507): the CPU renderer's open mouth at 20 degrees,
/// complexions I and VI, a key from the side, in front and below, in a sweep
/// that lit it as Bevy does (the baked occlusion on ambient light alone,
/// none on direct light). The cavity renders 1.12 to 1.29 times as bright as
/// before and, on VI under the lamp in front, 0.37 of the skin's luminance
/// around the mouth, against 0.30. Kept saturated instead, with its value
/// raised until it held the floor, (98, 34, 30), it rendered 1.8 to 3.1
/// times as bright, 0.81 of VI's skin: a lit red wall filling the open
/// mouth, the failure #156 fixed.
const MOUTH_CAVITY: Vec3 = Vec3::new(0.23, 0.124_757, super::shade::FLOOR_SRGB);

/// How much of a measured fold the painter is allowed to ink.
///
/// [`crate::mesh::PolyMesh::crease`] saturates on anything tighter than 9 mm,
/// and at full strength every saturated fold paints as ink: −35% albedo, −70%
/// baked occlusion and +80% blush, stacked. On a face that is most of what a
/// viewer sees — the lip grooves, the jaw hollow, and every resolution
/// boundary's curvature row painted as a ladder of dark bars between the mouth
/// and the chin, with a dark line across the whole throat where the refinement
/// passes end at the head zone's edge. The upper skull stays clean
/// only because its forms are broader than the crease measure's floor, which
/// is why the lower face reads a class below it.
///
/// Zeroing the response cleans the whole lower face in one move and costs the
/// body almost nothing — the occlusion pass is already near-white everywhere
/// but the artifacts — but it also erases the parting's own shadow, and a
/// mouth needs its line. So the response is *compressed*, not removed: fold
/// shading survives at this fraction, which keeps the parting, the nostrils
/// and the eye sockets readable while a saturated artifact row can no longer
/// paint darker than a deliberate groove.
///
/// Provenance: **tuned by render**, closed and open profile shots
/// against the untouched upper skull.
///
/// **And no longer in the albedo** (#502): the fold's share now darkens the
/// ORM map's occlusion, and the colour only by what a body's composition
/// adds on its band ([`DEFINITION_INK`], [`AGE_INK`]). It smoothed the
/// roughness as well until #504 gave the creases the lines' mask instead
/// ([`CREASE_ROUGH`]). The parting, the nostrils and the sockets it was kept for
/// have crisp lines of their own (`texture::lines`), and with them in, the
/// fold's albedo share drew nothing a line does not draw better and kept
/// both of its artifacts: compared by render (`--pass albedo` on the default
/// person, the mouth, the throat and the jaw), the ladder of bars between the
/// mouth and the chin and the band across the throat are gone without it
/// and every line still reads. It was also the only thing taking the head's
/// skin under the albedo floor: on complexion VI, 15.6% of the head skin's
/// texels sat under sRGB 30 by the darkest channel with it and none without
/// it (`skinaudit`, #500's baseline; the body's 0.07% went to none too). At
/// I the head skin's first percentile of red reads 228 with the lines in and
/// the fold out, against 239 before #502 and 219 with both; its darkest red,
/// the lines' cores, 194 against 236 and 181. Kept in the ORM map, which Bevy
/// applies to ambient light alone and bevy_symbios_avatar's skin material to
/// direct light as well (its #66), it still says where the face folds without
/// painting it into the colour.
const CREASE_INK: f32 = 0.30;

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

/// What the body under the skin is made of.
///
/// **The composites reach the painter through this and not directly.**
/// Every other consumer of the record's high-level axes has a derived read of
/// its own — the cage has `plan::derive`, the skull has `face::HeadTraits` —
/// and the skin wants the same thing for the same reason: what a painter needs
/// is not a body-fat fraction, it is whether the muscle under this texel shows,
/// and the two are not the same question on a masculine and a feminine frame.
///
/// Everything here is derived. No axis was added to the record for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Condition {
    /// How sharply the muscle under the skin reads, `0` where a body carries
    /// enough fat to hide it and `1` at the leanest a record can describe.
    ///
    /// **The threshold it is measured from is dimorphic, and that is the whole
    /// derivation.** `plan::BODY_FAT_RANGE` already records the bands
    /// this comes from: visible definition below about 10% of body fat on men
    /// and about 18% on women. Those are not two opinions about one number,
    /// they are essential fat differing by sex — so the same 0.16 fraction is a
    /// lean woman and a soft man, and a definition signal that read the
    /// fraction alone would have painted them the same.
    ///
    /// Provenance: **derived** from `BODY_FAT_RANGE`'s own looked-up bands,
    /// interpolated by `femininity` the way every other cross-composite
    /// term in the crate is.
    pub definition: f32,
    /// How far into the changes of age this body is, straight off
    /// [`Composites::ageing`].
    ///
    /// The skin's share of ageing: an old skin creases where a young one does
    /// not, and it is drier.
    pub ageing: f32,
}

impl Condition {
    /// Reads the composites into what the painter needs.
    #[must_use]
    pub fn of(composites: &Composites) -> Self {
        use crate::plan::derive::humanoid::between;

        // The lean end of the axis, which is where definition is total: a body
        // cannot be leaner than the record allows, so the ramp is measured from
        // the threshold down to that floor rather than down to zero fat.
        let floor = crate::plan::BODY_FAT_RANGE.0;
        let shows = between(composites.femininity.clamp(-1.5, 1.5), 0.10, 0.18);
        let definition = ((shows - composites.body_fat) / (shows - floor)).clamp(0.0, 1.0);
        Self {
            definition,
            ageing: composites.ageing(),
        }
    }
}

impl Default for Condition {
    /// A middling
    /// adult at the default fat fraction, which is well above every definition
    /// threshold, and under the age pivot.
    fn default() -> Self {
        Self::of(&Composites::default())
    }
}

/// How much of the crease ink definition may add, at the middle of the fold
/// measure.
///
/// **A gain on a BAND rather than on the signal.** `CREASE_INK`
/// is held at 0.30 because saturated folds paint as ink ladders, and the
/// obvious way to make a lean body read — raising the ink — would bring those
/// ladders straight back. So this multiplies a hump that is zero at both ends of
/// the fold measure and one in the middle: a saturated artifact row cannot be
/// made darker by any body composition, and a shallow fold that a lean body
/// would actually show gets the whole of it.
///
/// **This one IS visible to the render**, unlike the two relief constants
/// below it: what it adds to a crease multiplies the colour as well as the
/// occlusion, so the ink lands in the albedo the contact sheet samples. The
/// fold's own share left the albedo at #502 ([`CREASE_INK`]); this gain did
/// not, and darkens toward the skin's dark end since #503 ([`K_BAND`]).
///
/// Provenance: **tuned by render**, against the lean end of the body-fat
/// sweep at a fixed light.
const DEFINITION_INK: f32 = 0.55;
/// The perceptual roughness of plain skin on the ORM map's green, before the
/// zone, blood, hair, crease, definition and age terms and the face's shine
/// ([`super::shine`]), which keeps a share of it (#511).
///
/// **Rougher than the research's base, by render.** The research gives about
/// 0.45 to 0.55 (line 169), the researchers' inference anchored on Unreal's
/// skin roughness of about 0.4, and this was 0.52 until #511. On the GPU
/// lighting matrix deep skin read as polished bronze, and two diagnostic
/// renders (on the 0.60 build, one with no reflection of the sky, one with no
/// specular at all) traced it to specular alone: the sun's broad lobe across
/// the lit side, 13 to 19% of the cheek patches' luma on VI under SIDE, and
/// the sky's grey reflection on the shadowed side, 21.5% of the forehead
/// patch's. With no specular the same face read as warm matte skin; on I and
/// III specular was under 1% of the patches. Roughness reaches both parts: it
/// spreads and dims the lobe, and Bevy's environment weight at a glance falls
/// steeply with it (its polynomial `F_ab` at a cosine of 0.2 and an F0 of
/// 0.028: 0.133 at 0.52, 0.084 at 0.60, 0.044 at 0.70). At 0.60 a lamp's
/// highlights softened and the sheen in sunlight stayed. At 0.70 the bronze
/// turns to a satin sheen on V and VI under SIDE and the spot lamp, I and III
/// look as they did, and the shine's patches keep their shares of it, so the
/// T-zone, the nose's tip and the lips stay the glossiest skin (`511-rough70`
/// against `68-direct`). At the game's camera the face moves a few levels.
///
/// Provenance: **chosen by render** (#511).
const SKIN_ROUGHNESS: f32 = 0.70;
/// How much rougher the skin is under a crease line at its full mask (#504),
/// on the ORM map's green: the #502 lines' own mask, which lies on the
/// landmark creases (`texture::lines`).
///
/// **Rougher, where it was smoother.** A crease was `0.05` of the fold
/// measure smoother, for moisture held in it - at most 0.015 once the fold
/// measure was held at [`CREASE_INK`] (0.023 at full definition and age),
/// so it did next to nothing either way. The
/// research argues the other way (lines 76, 105 and 170): WebGL2 has no
/// specular occlusion, so a lamp's highlight and the environment's
/// reflection stay at full strength inside a fold, and a rougher cavity at
/// least spreads the glint it cannot remove; on deep skin, whose albedo has
/// little room to darken, roughness carries the crease. The research gives
/// +0.05 to +0.1 on a cavity mask.
///
/// **On the lines' mask, not the fold measure nor the macro occlusion**,
/// judged by render (#504, the CPU renderer with a Bevy-like GGX highlight
/// under a noon key and a front spot lamp, complexion VI). The fold measure
/// at 0.08 drew the lower face's refinement rows as ladders in `--pass
/// roughness`, the trap #502 met in the albedo. #501's occlusion at 0.30 cut
/// the parting's corner glint the most (0.321 to 0.167 of linear specular
/// under the lamp), but it is broad and the lips and the lower lids sit in
/// it: it took the upper lip's highlight from 0.469 to 0.377 and gave the
/// lower lids back 0.071 of the 0.088 their shine takes off (0.420 to 0.491,
/// against 0.508 with no shine), undoing the very patches the shine lays.
/// The lines' mask reaches the parting, the wings' creases, the fold, the
/// crease under the lip, the lid's crease, the jaw's border and the ears'
/// rims, and nothing the shine lays: at 0.10 the corner glint fell from
/// 0.321 to 0.252 under the lamp and from 0.316 to 0.245 at noon, with the
/// lips' highlights to the third decimal what they were. 0.05 kept 0.271
/// and 0.264, 0.20 0.242 and 0.234: past 0.10 a doubling buys a hundredth.
/// On the GPU lighting matrix (`504-roughness` against `508-deep`) no crease
/// sparkles, close up or at the game's camera.
///
/// Provenance: **the research's range, its top end settled by render**.
const CREASE_ROUGH: f32 = 0.10;

/// How much less rough taut skin over a muscle belly is.
///
/// Small: skin is skin, and this is the difference between a highlight that
/// finds an edge and one that does not.
///
/// **NOT judged by render yet.** This said it could not be: the render
/// example once sampled the albedo of this atlas alone. Its lit shading has
/// read the ORM map's green per texel since #45 and `--pass roughness` draws
/// it, and #504 settled the face's shine and the crease's roughness on it, but
/// nobody has swept this term. Sized instead against the span of the
/// roughness axis it moves, which is 0.25 to 0.85, and left at a sixteenth of
/// it until somebody looks.
///
/// Provenance: **sized against the axis it moves**.
const DEFINITION_SHEEN: f32 = 0.05;
/// Relief the striation grain adds over a muscle group at full definition, as a
/// share of what the pores add.
///
/// **Gated to the muscle zones and to the same resolvability fade the pores
/// take.** A striation is a 15 mm feature and most charts carry 3–5 mm of body
/// per texel, so it is inside what the atlas can hold — but only just, and the
/// fade is what keeps it from becoming per-texel noise on the finely-packed
/// charts.
///
/// **NOT judged by render**: this rides the height field, which becomes
/// the normal map, and the contact sheet reads only the albedo. Sized instead
/// against the field it sits beside — at a typical body chart the pore term
/// lands near 0.31 of the height range after its own resolvability fade, and
/// this is 0.45 at full definition, so a defined muscle carries about half
/// again the relief of the skin over it and no more.
///
/// Provenance: **sized against the pore field's own amplitude**.
const STRIATION: f32 = 0.45;
/// How much of the crease ink age may add, on the same band as
/// [`DEFINITION_INK`].
///
/// Larger than the definition gain, because a fold is what age does to skin
/// most directly, and taken on the same hump for the same reason.
///
/// Visible to the render for the reason [`DEFINITION_INK`] gives.
///
/// Provenance: **tuned by render**, on `--head --bare` at `--age` 18
/// against 80, where the change it carries is a low-contrast field over the
/// cheek and jaw — 5.3 grey levels mean over the quarter of the sheet it
/// touches — rather than a drawn line.
const AGE_INK: f32 = 0.85;
/// How much rougher old skin is.
///
/// Sebum production falls over a life and the surface loses its sheen. The
/// roughness axis in this painter spans 0.25 to 0.85, so this is about a
/// twelfth of it end to end.
///
/// **NOT judged by render yet** - see [`DEFINITION_SHEEN`].
///
/// Provenance: **looked up for the direction, sized against the axis it
/// moves**.
const AGE_DRY: f32 = 0.05;
/// Relief the wrinkle grain adds at the top of the age ramp, as a share of what
/// the pores add.
///
/// **Where a face wrinkles, not everywhere.** Wrinkles are a photo-ageing and
/// expression phenomenon before they are a whole-body one: the face, the neck
/// and the backs of the hands carry them decades before covered skin does, and
/// a body-wide wrinkle field reads as dirt rather than as age.
///
/// **NOT judged by render**, for the reason [`STRIATION`] gives. Sized
/// the same way: about three times the pore relief on a finely-charted face,
/// where the wrinkle's 6.7 mm period is inside what the atlas resolves and the
/// pore's 2.5 mm one is not.
///
/// Provenance: **looked up for where, sized against the pore field for how
/// much**.
const WRINKLE: f32 = 0.9;

/// The share of a composite's crease gain a fold of this depth may take.
///
/// Zero at a flat texel, zero at a saturated one and one in the middle. The
/// second of those is the load-bearing end: `CREASE_INK` exists because
/// saturated folds paint as ink ladders, so no body composition may
/// darken one.
fn crease_band(crease: f32) -> f32 {
    4.0 * crease * (1.0 - crease)
}

/// Whether a zone is one whose muscle can show through at low body fat.
///
/// The limbs and the chest. The abdomen is deliberately out: it is where the
/// last of the fat leaves, so a defined belly is a body-fat statement the
/// definition ramp is already making at the waist's own girth, and painting
/// striations onto it reads as a drawn-on six-pack.
fn defined(zone: Zone) -> bool {
    matches!(zone, Zone::Chest | Zone::UpperLimb(_) | Zone::LowerLimb(_))
}

/// Whether a zone wrinkles with age.
///
/// See [`WRINKLE`]: the exposed skin, which is the face, the neck and the
/// hands and feet.
fn wrinkled(zone: Zone) -> bool {
    matches!(zone, Zone::Head | Zone::Neck | Zone::Extremity(_))
}

/// Paints skin over a baked body.
///
/// Returns a [`TextureMap`] — the same container every other symbios generator
/// produces, so an avatar's skin travels through the existing image-conversion
/// and upload path unchanged.
///
/// The result is *not* tileable and its size is fixed by `geometry`, which is
/// why this is a plain function rather than a
/// [`symbios_texture::generator::TextureGenerator`]: that trait promises to
/// generate at any requested size, and a baked atlas cannot honour it.
///
/// A beard painted here has the hard edge: its masks are read at each texel's
/// centre alone, because how much skin a texel spans is measured beside the
/// atlas rather than in it, and [`crate::Avatar::build`] is what bakes and
/// paints with that measure, feathering the edge over the texels the atlas has
/// (#432). For the same reason painted hair here reaches an attached part
/// charted with the head, an ear or a lid, by position as it reaches the skin
/// beside it; the build tells the two apart and paints the parts bare (#471).
#[must_use]
pub fn paint_skin(
    geometry: &AtlasGeometry,
    rig: &Rig,
    params: &SkinParams,
    condition: &Condition,
    hair: Option<&PaintedLayer>,
) -> TextureMap {
    paint_skin_with(geometry, None, None, rig, params, condition, hair)
}

/// How far apart the texel at `index`, at `position`, and its neighbours lie
/// on the body: the widest step to any of the four, which sees through a
/// dilated texel's zero-distance clones to the real interior spacing.
fn spacing_at(geometry: &AtlasGeometry, index: usize, position: Vec3) -> f32 {
    let x = (index as u32) % geometry.width;
    let y = (index as u32) / geometry.width;
    let mut widest = 0.0f32;
    for (dx, dy) in [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)] {
        let (nx, ny) = (i64::from(x) + dx, i64::from(y) + dy);
        if nx < 0 || ny < 0 {
            continue;
        }
        if let Some(near) = geometry.get(nx as u32, ny as u32) {
            widest = widest.max((near.position - position).length());
        }
    }
    widest
}

/// How far apart two texels may lie and still be one texel and its dilated
/// clone, in metres: the bake's dilation copies a neighbour's position.
const CLONE: f32 = 1e-6;

/// How wide the texel at `index`, at `position`, is on the skin across the
/// unit direction `across`, from the steps to its neighbours: for a texel the
/// bake measured no footprint for, an attached part's, which is where the
/// crease lines read it (#502).
///
/// **The nearer neighbour along each axis, the two steps read as the texel's
/// frame.** [`spacing_at`]'s widest step sees through a dilated texel's
/// clones, which is what the grains want, but on an ear it also reads
/// straight across a chart's edge: 4.5 to 15 mm at the median, up to 1.67 m
/// (#502's critic), so every ear texel averaged its fold over the widest
/// window the lines allow. A chart's edge lies on one side of a texel, so the
/// nearer of the two neighbours along an axis is the skin's own step; a clone,
/// at no distance, is passed over; and the width across the curve is the two
/// steps' reach along it, as a footprint's axes give it. With one axis
/// measured, its step; with neither, [`spacing_at`]'s.
pub(super) fn width_across(
    geometry: &AtlasGeometry,
    index: usize,
    position: Vec3,
    across: Vec3,
) -> f32 {
    let x = i64::from((index as u32) % geometry.width);
    let y = i64::from((index as u32) / geometry.width);
    let step = |dx: i64, dy: i64| {
        let (nx, ny) = (x + dx, y + dy);
        if nx < 0 || ny < 0 {
            return None;
        }
        let step = geometry.get(nx as u32, ny as u32)?.position - position;
        (step.length_squared() > CLONE * CLONE).then_some(step)
    };
    let nearer = |one: Option<Vec3>, other: Option<Vec3>| match (one, other) {
        (Some(one), Some(other)) if other.length_squared() < one.length_squared() => Some(other),
        (Some(one), _) => Some(one),
        (None, other) => other,
    };
    match (
        nearer(step(1, 0), step(-1, 0)),
        nearer(step(0, 1), step(0, -1)),
    ) {
        (Some(one), Some(other)) => (one.dot(across).powi(2) + other.dot(across).powi(2)).sqrt(),
        (Some(only), None) | (None, Some(only)) => only.length(),
        (None, None) => spacing_at(geometry, index, position),
    }
}

/// How much of a field of `cycles` a metre texels `spacing` apart can carry.
fn resolvable_at(spacing: f32, cycles: f32) -> f32 {
    if spacing > f32::EPSILON {
        (1.0 / (2.0 * spacing * cycles)).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// How far apart texel `index`, `texel`, lies from its neighbours on the
/// skin, for the painted scalp's grain: its footprint's longer axis where the
/// bake measured one (#473's second fixer), [`spacing_at`] elsewhere.
///
/// The step to a neighbouring texel is a property of the atlas, and at a
/// chart's rim the neighbour across it is skin from somewhere else: the
/// crown's rim texels read 23 to 95 mm there, so the grain faded out along
/// every rim and a close frame showed the crown's outline as a thin line. A
/// footprint is the surface's own, continuous over every seam
/// (`super::bake::Footprint`).
fn scalp_spacing_at(
    geometry: &AtlasGeometry,
    footprints: Option<&Footprints>,
    index: usize,
    texel: &super::bake::Texel,
) -> f32 {
    footprints
        .and_then(|all| all.get(index, texel.normal))
        .map(|footprint| footprint.axes[0].length())
        .filter(|spacing| *spacing > 0.0)
        .unwrap_or_else(|| spacing_at(geometry, index, texel.position))
}

/// The finest the painted scalp's grain is drawn at, by where on the head a
/// texel lies (#469's fixer; #473's second fixer).
///
/// **Why a floor.** Every grain fades by how finely its texel is sampled, so
/// that a grain the atlas cannot carry is not drawn as noise. A person's head
/// is charted in three (`uv::PersonHead`): the face's chart reaches up over
/// the front of the scalp and the crown's chart sits on top, both finer than
/// the band round the back of the head between them; drawn at their own
/// spacing, the stubble grain would be crisp on the crown and the front of the
/// scalp and soft on the band - from above, a disc of speckle on a bald or
/// shaved head, its rim the crown's seam (0.24.5's one chart closed on its
/// crown, finer still).
///
/// **Taken from the band, laid on the other two.** The floor is the band's
/// middling spacing ([`ScalpFloor::of`]), and it holds where the skin lies on
/// the crown's chart or the face's, eased in across their seams with the band:
/// so the grain reads as the band's wherever the band's would show beside it,
/// and the band keeps its own, the scalp's coarsest. A head charted finer all
/// over draws a finer grain all over. (Before, the floor was the whole
/// scalp's eightieth percentile, laid everywhere: on long, narrow and large
/// heads, whose bands are the coarsest, it took the mean grain resolution a
/// fifth under 0.24.5's.)
///
/// **The whole of the face's chart, not a strip by its seam** (#473's third
/// fixer). #473's second fixer held the floor on the face's chart only within
/// half a radian of its seam with the band, and the front of the scalp above
/// the forehead drew its grain at the face's own spacing: from above, a crisp
/// band of speckle along the hairline, the front's grain resolution 1.29 to
/// 1.41 times the back's on seeds 42, 175, 237 and 9 (seed 7 and slider draw
/// u23 1.09 and 1.10). Held over all of it, 1.00 to 1.02 on all six, and the
/// crown's 1.00 to 1.02 too. What it costs: draw u23, whose band is the
/// coarsest of the heads read, draws its grain at 0.290 of its full strength
/// on the mean over its scalp against 0.24.5's 0.298 - 0.24.5 averaged a
/// crisp front and crown, 0.353 and 0.351, with a soft back, 0.235, where it
/// is now 0.289 to 0.290 all over; every other head read draws it finer than
/// 0.24.5 did (seeds 42, 175, 237, 9 and 7 0.706, 0.425, 0.483, 0.331 and
/// 0.457 against 0.583, 0.374, 0.439, 0.312 and 0.413).
#[derive(Clone, Copy, Debug, Default)]
struct ScalpFloor {
    /// The band's middling spacing, in metres; `0` where no texel is the
    /// band's scalp.
    spacing: f32,
    /// The head's height above its joint, in metres: the highest of the
    /// painted scalp's texels.
    top: f32,
}

impl ScalpFloor {
    /// The floor over `geometry`'s head, for the scalp of `hair`: the median
    /// spacing ([`scalp_spacing_at`]) over the head's own texels where the
    /// scalp's mask holds at least half and [`Self::share`] less than half, to
    /// within a step of its table, 2.7%.
    ///
    /// Counted into a fixed table of spacings rather than a list, so that a
    /// build allocates nothing for it.
    fn of(geometry: &AtlasGeometry, footprints: Option<&Footprints>, hair: &PaintedLayer) -> Self {
        let origin = hair.follicles.origin();
        let scalp = |index: usize, texel: &super::bake::Texel| {
            texel.zone == Zone::Head
                && !footprints.is_some_and(|all| all.on_a_part(index))
                && hair
                    .follicles
                    .weight_in_body(Follicle::Scalp, texel.position)
                    >= 0.5
        };
        let top = geometry
            .texels
            .iter()
            .enumerate()
            .filter_map(|(index, sample)| sample.as_ref().filter(|texel| scalp(index, texel)))
            .map(|texel| (texel.position - origin).y)
            .fold(0.0f32, f32::max);
        let mut floor = Self { spacing: 0.0, top };
        let mut counts = [0u32; SCALP_SPACING_BINS];
        let mut total = 0u32;
        let span = (SCALP_SPACING_MOST / SCALP_SPACING_LEAST).ln();
        for (index, sample) in geometry.texels.iter().enumerate() {
            let Some(texel) = sample else { continue };
            if !scalp(index, texel) || floor.share(texel.position - origin) >= 0.5 {
                continue;
            }
            let spacing = scalp_spacing_at(geometry, footprints, index, texel);
            if spacing <= f32::EPSILON {
                continue;
            }
            let at = ((spacing / SCALP_SPACING_LEAST).ln() / span * SCALP_SPACING_BINS as f32)
                .clamp(0.0, (SCALP_SPACING_BINS - 1) as f32) as usize;
            counts[at] += 1;
            total += 1;
        }
        let mut run = 0u32;
        for (at, &count) in counts.iter().enumerate() {
            run += count;
            if total > 0 && 2 * run >= total {
                let middle = (at as f32 + 0.5) / SCALP_SPACING_BINS as f32;
                floor.spacing = SCALP_SPACING_LEAST * (span * middle).exp();
                break;
            }
        }
        floor
    }

    /// How much of the floor holds at `local`, head-local: one on the
    /// crown's chart and all of the face's, nothing on the band between them,
    /// eased over [`SCALP_FLOOR_EASE`] of the head's height and of a radian
    /// across their seams (`uv::CROWN_CUT`, `uv::FACE_SIDE`).
    fn share(&self, local: Vec3) -> f32 {
        let ease = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let height = local.y / self.top.max(f32::EPSILON);
        let crown = ease((height - crate::uv::CROWN_CUT) / SCALP_FLOOR_EASE + 0.5);
        let turn = local.x.atan2(local.z).abs();
        let face = ease((crate::uv::FACE_SIDE - turn) / SCALP_FLOOR_EASE + 0.5);
        crown.max(face)
    }

    /// The floor at `local`, head-local, in metres.
    fn at(&self, local: Vec3) -> f32 {
        self.spacing * self.share(local)
    }
}

/// Over what share of the head's height, and of a radian round it, the
/// scalp's floor eases in across the seams of the band round the back of the
/// head ([`ScalpFloor::share`]). Provenance: **chosen** (#473's second fixer):
/// about the reach of a footprint's own blend across a seam, a ring of faces.
const SCALP_FLOOR_EASE: f32 = 0.1;

/// How many steps [`ScalpFloor::of`]'s table counts spacings in, evenly by ratio
/// from [`SCALP_SPACING_LEAST`] to [`SCALP_SPACING_MOST`]. Provenance:
/// **chosen**: each step 2.7% wider than the last.
const SCALP_SPACING_BINS: usize = 256;

/// The finest spacing [`ScalpFloor::of`] tells apart, in metres: a twentieth of
/// a millimetre, a fortieth of the crown's finest. Provenance: **chosen**.
const SCALP_SPACING_LEAST: f32 = 5.0e-5;

/// The coarsest spacing [`ScalpFloor::of`] tells apart, in metres: five
/// centimetres, past any head a person can be drawn with. Provenance:
/// **chosen**.
const SCALP_SPACING_MOST: f32 = 5.0e-2;

/// [`paint_skin`], with how much skin each texel spans, from
/// [`super::bake::bake_measured`], to feather a beard's edge by - see
/// [`feathered`] - and which texels an attached part drew, which take no
/// painted hair (#471). `None` paints the hard edge, and hair on the parts.
///
/// And with the [`Occlusion`] the same bake measured (#501), multiplied into
/// the ORM map's red at full strength: Bevy applies that channel to ambient
/// light alone, so it cannot contradict the sun or a lamp. It touches nothing
/// else - the albedo, the roughness and the normal map are the same bytes
/// with it or without it - and `None`, or a texel it holds nothing for,
/// leaves the red what the crease alone makes it.
#[must_use]
pub(crate) fn paint_skin_with(
    geometry: &AtlasGeometry,
    footprints: Option<&Footprints>,
    occlusion: Option<&Occlusion>,
    rig: &Rig,
    params: &SkinParams,
    condition: &Condition,
    hair: Option<&PaintedLayer>,
) -> TextureMap {
    paint_skin_measured(
        geometry,
        &Measured {
            footprints,
            occlusion,
            lines: None,
            shine: None,
        },
        rig,
        params,
        condition,
        hair,
    )
}

/// What a build measured beside its bake for the skin's painter: everything
/// [`paint_skin_measured`] reads that the public [`AtlasGeometry`] does not
/// carry. `None` in any of them paints as if it were not measured.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Measured<'a> {
    /// How much skin each texel spans, and which an attached part drew: see
    /// [`paint_skin_with`].
    pub(crate) footprints: Option<&'a Footprints>,
    /// How much ambient light reaches each texel (#501): see
    /// [`paint_skin_with`].
    pub(crate) occlusion: Option<&'a Occlusion>,
    /// The face's crease lines (#502), darkened into the albedo toward the
    /// skin's dark end ([`super::shade::darken`]) before the painted hair
    /// is laid, so a beard covers them; and, since #504, rougher in the ORM
    /// map's green by [`CREASE_ROUGH`] at their full mask. The ORM map's
    /// occlusion and the normal map are the same bytes with them or without.
    pub(crate) lines: Option<&'a Lines>,
    /// The face's shine (#504), which scales the skin's roughness down over
    /// the T-zone, the nose's tip, the lips, the lower lids and the
    /// cheekbones ([`Shine::scale`]). The roughness alone: the albedo, the
    /// occlusion and the normal map are the same bytes with it or without.
    pub(crate) shine: Option<&'a Shine>,
}

/// [`paint_skin_with`], with the face's crease lines (#502) and its shine
/// (#504) as well: see [`Measured`].
#[must_use]
pub(crate) fn paint_skin_measured(
    geometry: &AtlasGeometry,
    measured: &Measured<'_>,
    rig: &Rig,
    params: &SkinParams,
    condition: &Condition,
    hair: Option<&PaintedLayer>,
) -> TextureMap {
    let Measured {
        footprints,
        occlusion,
        lines,
        shine,
    } = *measured;
    let count = geometry.texels.len();
    let mut albedo = vec![0u8; count * 4];
    let mut orm = vec![0u8; count * 4];
    let mut heights = vec![0.0f64; count];

    let base = params.base_tone();
    // In linear light once a body: the mottle and the blood shift it there,
    // and each texel encodes it once (see [`super::shade::shift_linear`]).
    let base_linear = super::shade::linear(base);
    // The body's thickest point, which every other radius is read against.
    let stoutest = rig
        .joints
        .iter()
        .map(|joint| joint.radius)
        .fold(f32::MIN_POSITIVE, f32::max);
    // Distinct seeds so the freckle field and the skin's own mottling do not
    // line up with each other.
    let mottle = Simplex::new(11);
    let pores = Simplex::new(23);
    let freckle_field = Simplex::new(37);
    let stubble_field = Simplex::new(53);
    // Two more fields with seeds of their own, for the same reason the four
    // above have them: a grain that lines up with the pores is one grain at
    // twice the amplitude.
    let striation_field = Simplex::new(71);
    let wrinkle_field = Simplex::new(89);
    // And the beard's ragged edge (#475), whose tufts must not line up with
    // its own strands.
    let ragged_field = Simplex::new(97);
    // How much of a fold's ink the body's own composition adds, at the middle
    // of the fold measure. One number for both terms, because they are the
    // same physical claim — this skin holds a crease the neutral body does not
    // — and they are additive rather than multiplicative so a lean eighty-year
    // -old is not creased twice.
    let ink_gain = DEFINITION_INK * condition.definition + AGE_INK * condition.ageing;
    // The finest the painted scalp's grain is drawn at, where any scalp is
    // painted: see [`ScalpFloor`].
    let scalp_floor = hair
        .filter(|hair| hair.painted.of(Follicle::Scalp).shows())
        .map_or(ScalpFloor::default(), |hair| {
            ScalpFloor::of(geometry, footprints, hair)
        });

    for (index, sample) in geometry.texels.iter().enumerate() {
        let Some(texel) = sample else { continue };
        let p = texel.position;

        // Large-scale mottling keeps a broad expanse of skin from reading
        // flat: lifted toward the ceiling and darkened toward the floor
        // rather than scaled, so pale skin keeps its variation under 240
        // (see [`MOTTLE`]). In linear light until the blood is in.
        let mottled =
            super::shade::shift_linear(base_linear, Vec3::splat(noise3(&mottle, p, 9.0) * MOTTLE));

        // Subdermal blood, from how thin the flesh is rather than from which
        // zone this is. A per-zone weight steps abruptly where two zones meet,
        // and a visible seam in skin tone across a jaw or a wrist is far worse
        // than the slight loss of control. Thinness is smooth everywhere and
        // means the same thing anatomically: less flesh between blood and air.
        // How much the surface folds back on itself here, measured from the
        // geometry at bake time. It used to be derived from the nearest bone,
        // which is only meaningful where the surface was swept around one — an
        // attached hand, nose or ear sits past the end of the nearest bone and
        // read as a full crease everywhere, darkening every one of them by up
        // to 35% (#63).
        let hit = rig.nearest_bone(p);
        // **On an extremity the bone's own radius is not a flesh reading any
        // more** (#297): the wrist stub was slimmed so the welded hand could
        // contain it, and the interpolated radius falling toward that slimmed
        // end painted the whole hand a step redder than the forearm — a hard
        // seam at the crease, found by `--pass albedo` with the blush zeroed.
        // The proximal end of the same bone is the wrist or ankle the limb
        // actually tapers to, so an extremity reads THAT: continuous where the
        // two surfaces meet, and the hand no thinner than the wrist it hangs
        // from.
        let flesh = if matches!(rig.joints[hit.joint].zone, Zone::Extremity(_)) {
            rig.bone_radii(hit.joint).0
        } else {
            hit.radius
        };
        // **The band, and it is the whole of #158's caution honoured** — see
        // [`DEFINITION_INK`]. `4c(1−c)` is zero at a flat texel and zero at a
        // saturated fold, so nothing a composite can do reaches the rows that
        // painted as ladders, and a half-strength fold gets the full gain.
        let band = crease_band(texel.crease);
        let fold = texel.crease * CREASE_INK;
        let crease = fold * (1.0 + ink_gain * band);
        let thinness = (1.0 - flesh / stoutest).clamp(0.0, 1.0).powf(0.7);
        // Melanin sits above the blood and absorbs what would have shown
        // through it, so the same blush axis has to mean less on deeper skin —
        // held at full strength it painted a red cheek onto a complexion that
        // physically cannot have one. Not all the way to nothing at the deepest
        // end, because deep skin does still warm where it is thin.
        let showing = 1.0 - 0.75 * params.melanin.clamp(0.0, 1.0);
        let blood = params.blush
            * showing
            * (0.25 + 0.95 * thinness)
            * (0.7 + 0.3 * noise3(&mottle, p, 6.0).abs())
            * (1.0 + crease * 0.8);
        let mut colour = super::shade::srgb(super::shade::shift_linear(
            mottled,
            SUBDERMAL_TINT * blood.clamp(0.0, 0.9),
        ));

        // Cavity shading, the body composition's share of it alone: a lean
        // body's definition and an old one's folds (#165, #228), each tuned by
        // render on its own sweep and zero at a saturated fold by the band.
        // **The fold's own share left the albedo at #502** - see
        // [`CREASE_INK`] - and stays in the occlusion below; the roughness
        // takes the lines' mask instead (#504, [`CREASE_ROUGH`]).
        // Toward the skin's dark end, never under the floor (#503, see
        // [`K_BAND`]). Nothing to add on a body whose composition adds
        // nothing, whose colour keeps its bits.
        colour = super::shade::darken(colour, K_BAND * (crease - fold));

        // Freckles: thresholded so they read as discrete spots rather than a
        // haze, and only where sun reaches; toward their pigment, the floor
        // bounding it ([`super::shade::pigment`]).
        if params.freckles > 0.0 && freckled(texel.zone) {
            let spots = noise3(&freckle_field, p, 120.0);
            let threshold = 1.0 - params.freckles * 0.55;
            if spots > threshold {
                let strength = ((spots - threshold) / (1.0 - threshold)).clamp(0.0, 1.0);
                colour = super::shade::pigment(colour, FRECKLE_KEEP, strength * FRECKLE_REACH);
            }
        }

        // How much of a field's own frequency this texel can carry, which every
        // grain in this painter is faded by.
        //
        // **Hoisted above the painted layer by #205**, which found the one grain
        // that was not faded: the painted hair's. Read the reasoning at
        // [`Grain::cells`] and at the micro-relief below — it is one argument and
        // #158 paid for it. Spacing is the widest step to a neighbouring texel,
        // which sees through a dilated texel's zero-distance clones to the real
        // interior spacing.
        let spacing = spacing_at(geometry, index, p);
        let resolvable = |cycles: f32| resolvable_at(spacing, cycles);
        // Whether an attached part drew this texel rather than the head's own
        // skin (#471): see the painted layer below, and the lines (#502), which
        // draw an ear's fold on an ear and every other line on the skin.
        let on_a_part = footprints.is_some_and(|all| all.on_a_part(index));

        // **The face's crease lines** (#502), before the painted hair so a
        // beard covers them, and never inside the mouth. Darkened toward the
        // skin's warmer, deeper dark end in linear light, never under the
        // floor ([`super::shade::darken`]); a texel no line reaches keeps its
        // colour to the bit. A stroke is averaged over the texel's own width
        // across the curve: its footprint's - a disc one texel across, so
        // twice its reach - or, on an attached part the bake measured none
        // for, the steps to its neighbours ([`width_across`]).
        // The same mask roughens the skin under the line (#504): see
        // [`CREASE_ROUGH`].
        let line = lines.filter(|_| texel.mouth <= 0.05).map_or(0.0, |lines| {
            lines.mask(p, texel.normal, on_a_part, |across| {
                let footprint = footprints.and_then(|all| all.get(index, texel.normal));
                footprint.map_or_else(
                    || width_across(geometry, index, p, across),
                    |footprint| {
                        let [major, minor] = footprint.axes;
                        2.0 * (major.dot(across).powi(2) + minor.dot(across).powi(2)).sqrt()
                    },
                )
            })
        });
        if line > 0.0 {
            colour = super::shade::darken(colour, K_LINE * line);
        }

        // **Painted hair, region by region** (#200). What used to be one
        // stubble scalar over a hand-drawn window — the lower half of the head,
        // weighted forward — is now the same five masks the grown layer roots
        // in, so a beard's painted edge and its grown edge are the same line
        // and a shaved jaw ends where the jaw does.
        // How much painted hair covers this texel, over every region at once.
        // Kept because the relief and the roughness want it: hair standing out
        // of skin catches light differently from skin, whichever region it
        // belongs to, and that is one property rather than five.
        let mut painted = 0.0f32;
        // **On the head's own skin, never on a part hung on it** (#471). An ear
        // is charted with the head and stands beside the scalp and the
        // sideburn, and the masks are asked by position alone - the scalp's
        // line passes over the ear's middle and drops to the nape behind it -
        // so on most heads with painted hair nine tenths of every ear was the
        // hair's colour. A lid under a brow took the brow's edge the same way.
        // Only the bake can tell a part's texel from the skin beside it; with
        // no footprints, nothing marks one and the masks reach it as before.
        if let Some(hair) = hair.filter(|_| texel.zone == Zone::Head && !on_a_part) {
            let local = p - hair.follicles.origin();
            // The coarsest grain any region asked for, for the coverage figure
            // the relief and roughness take: they want one number for hair
            // standing out of skin, whichever region it belongs to.
            let mut coarsest = 1.0f32;
            // **The beard regions are read through a feather and laid as one**
            // (#432). See [`feathered`] for the first and
            // [`crate::hair::painted::Beard`] for the second.
            let bearded = Follicle::ALL.into_iter().any(|follicle| {
                crate::hair::painted::Cover::of(follicle).is_some()
                    && hair.painted.of(follicle).shows()
            });
            let footprint = footprints.and_then(|all| all.get(index, texel.normal));
            let feather = bearded.then(|| {
                feathered(
                    hair.follicles,
                    local,
                    texel.normal,
                    footprint.as_ref(),
                    &Ragged {
                        field: &ragged_field,
                        reach: RAGGED * resolvable(RAGGED_ACROSS),
                    },
                )
            });
            let mut beard = crate::hair::painted::Beard::default();
            for (slot, follicle) in Follicle::ALL.into_iter().enumerate() {
                let paint = hair.painted.of(follicle);
                if !paint.shows() {
                    continue;
                }
                // **A beard region's paint is coverage** (#344): at a density of
                // one the texel is the hair's colour, with the grain in the
                // coverage and the shade rather than in skin showing through.
                // See [`crate::hair::painted::Cover`]. Gathered here and laid
                // below, all three at once.
                if crate::hair::painted::Cover::of(follicle).is_some() {
                    if let Some(weights) = feather {
                        beard.add(follicle, weights[slot], paint);
                    }
                    continue;
                }
                let held = hair.follicles.weight(follicle, local) * paint.density;
                if held <= 0.0 {
                    continue;
                }
                // **The grain is the region's own, not one shared number**
                // (#205). A brow is dense hair and a jaw is a shave, and the
                // stubble grain drawn over a twelve-millimetre brow was three
                // cells of checkerboard. See [`Grain`].
                let grain = crate::hair::painted::Grain::of(follicle);
                let speckle = noise3(&stubble_field, p, grain.cells) * 0.5 + 0.5;
                // The scalp's grain no finer than the band round the back of
                // the head beside it: see [`ScalpFloor`].
                let resolved = if follicle == Follicle::Scalp {
                    let spacing = scalp_spacing_at(geometry, footprints, index, texel);
                    resolvable_at(spacing.max(scalp_floor.at(local)), grain.cells)
                } else {
                    resolvable(grain.cells)
                };
                let broken = grain.at(speckle, resolved);
                // Toward the hair's own colour, darkened by the skin under it
                // rather than replacing it: a hair painted on skin is a hair
                // seen end-on through the skin around it, so the complexion
                // still shows and a pale face keeps its own tone between the
                // hairs. The grain is what makes that read as hairs rather than
                // as a wash.
                colour = colour.lerp(paint.tone(), held * broken * grain.reach);
                painted = (painted + held).min(1.0);
                coarsest = coarsest.min(broken);
            }
            // The beard, laid once over whichever of its regions reach here.
            if let Some((held, tone, follicle)) = beard.laid() {
                // **Strands, along the hair's own way** (#475): the beard's
                // grain is stretched along the direction it grows and fine
                // across it, so it reads as hairs lying on the skin rather
                // than as a speckle. 0.24.5's moustache read that way by
                // accident - stray texels from the bake (#472) - and this is
                // the same look drawn on purpose, in body space, faded by what
                // the atlas can carry across the strands.
                let way = strand_way(hair.follicles, local);
                let speckle =
                    strand(&stubble_field, p, way, STRAND_ACROSS, STRAND_ALONG) * 0.5 + 0.5;
                let resolved = resolvable(STRAND_ACROSS);
                if let Some(cover) = crate::hair::painted::Cover::of(follicle) {
                    let hair = (tone * cover.shade(speckle, resolved)).clamp(Vec3::ZERO, Vec3::ONE);
                    colour = colour.lerp(hair, cover.amount(held, speckle, resolved));
                    painted = (painted + held).min(1.0);
                }
            }
            painted *= coarsest;
        }

        // The mouth's interior (#154), keyed by the surgery's own channel
        // rather than by anything inferred: the cavity goes to a deep warm
        // dark on the albedo floor (`MOUTH_CAVITY`, #507) and the teeth ridge
        // to an ivory that no complexion axis touches. The two ends of one
        // scalar, so a texel between them blends gum-ward rather than
        // banding; both sit inside the albedo range, so a blend of them with
        // skin inside it stays inside it.
        if texel.mouth > 0.05 {
            let toward = |edge: f32, width: f32| -> f32 {
                let t = ((texel.mouth - edge) / width).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            // The cavity's onset sits just past the teeth's own 0.5 and
            // rises steeply: the stretch membrane behind the ridge — the one
            // face of a split-territory pocket that must stretch — runs 0.5
            // to 1.0 across its height, and with a lazy onset it painted as a
            // light wall filling the open mouth (#156). A throat is dark from
            // the first centimetre.
            let cavity = toward(0.55, 0.18);
            let ridge = toward(0.15, 0.2) * (1.0 - cavity);
            let ivory = Vec3::new(0.87, 0.84, 0.74);
            colour = colour.lerp(MOUTH_CAVITY, cavity).lerp(ivory, ridge * 0.85);
        }

        // Micro-relief. Skin detail is mostly specular, so it belongs in the
        // normal and roughness maps rather than the albedo.
        //
        // **Faded by what the atlas can resolve.** Pores at 400 cycles per
        // metre have a 2.5 mm period, and most charts carry 3–5 mm of body
        // per texel — past Nyquist, so the sampled field was per-texel random.
        // Turned into normals that drew as a structured herringbone of wrong
        // directions across every grazing-lit surface, worst on the jaw flank
        // whose region packs finely-meshed skin into few texels (#158). The
        // frequency cannot vary per texel — `noise3` scales the domain, so a
        // varying frequency warps the field and rebuilds the same noise — but
        // the amplitude can: scale by the share of the pore period the local
        // texel spacing resolves, the same fade a mip chain applies. Spacing
        // is the widest step to a neighbouring texel, which sees through a
        // dilated texel's zero-distance clones to the real interior spacing.
        // Hoisted into a closure by #165, which adds two more fields at two
        // more frequencies. The pore case is unchanged: `resolvable(400.0)` is
        // the expression that stood here.
        let pore = noise3(&pores, p, 400.0) * resolvable(400.0);
        // A muscle belly's own grain, on the zones that have one, and a life's
        // creasing on the skin that shows it. Both ride in the height map
        // rather than the albedo, because both are relief: what makes a lean
        // arm read is the light finding an edge, not a darker arm.
        let striation = if condition.definition > 0.0 && defined(texel.zone) {
            noise3(&striation_field, p, 65.0) * resolvable(65.0) * condition.definition * STRIATION
        } else {
            0.0
        };
        let wrinkle = if condition.ageing > 0.0 && wrinkled(texel.zone) {
            noise3(&wrinkle_field, p, 150.0) * resolvable(150.0) * condition.ageing * WRINKLE
        } else {
            0.0
        };
        // The pore grain is age-gated (#228): young skin is glass, by owner's
        // call, and `ageing` is exactly the curve for it — zero through the
        // twenties, quadratic into age. Deliberately NOT a factor on the whole
        // height field: striation belongs to muscle definition whatever the
        // age, the wrinkle term already carries its own ageing, and the
        // stubble grain under `painted` is hair, not age.
        heights[index] = f64::from(pore) * 0.35 * f64::from(condition.ageing)
            + f64::from(striation + wrinkle) * 0.35
            + f64::from(painted) * f64::from(grain_bias(pore));

        // Roughness: calloused hands, flushed skin a little smoother, hair
        // standing out of it rougher, the face's creases rougher and its shine
        // smoother (#504). Metallic is zero - skin is a dielectric.
        //
        // **The shine scales the skin's own roughness, not the hair's**: a
        // texel keeps [`Shine::scale`] of its skin terms, eased back to all of
        // them under painted hair - a brow on the T-zone is hair, not oil -
        // and inside the mouth, which is not skin. Exactly one, and so the
        // same byte, where no patch reaches.
        let skin = SKIN_ROUGHNESS + roughness_bias(texel.zone)
            - blood * 0.12
            - DEFINITION_SHEEN * condition.definition * f32::from(defined(texel.zone))
            + AGE_DRY * condition.ageing;
        let inside = (texel.mouth / 0.05).clamp(0.0, 1.0);
        let gloss = shine.map_or(1.0, |shine| shine.scale(p));
        let gloss = gloss + (1.0 - gloss) * painted.max(inside);
        let roughness = (SKIN_ROUGHNESS + roughness_bias(texel.zone) - blood * 0.12
            + painted * 0.15
            + CREASE_ROUGH * line
            - DEFINITION_SHEEN * condition.definition * f32::from(defined(texel.zone))
            + AGE_DRY * condition.ageing
            - (1.0 - gloss) * skin)
            .clamp(0.25, 0.85);

        let at = index * 4;
        let rgb = colour.clamp(Vec3::ZERO, Vec3::ONE) * 255.0;
        albedo[at] = rgb.x as u8;
        albedo[at + 1] = rgb.y as u8;
        albedo[at + 2] = rgb.z as u8;
        albedo[at + 3] = 255;

        // ORM: occlusion, roughness, metallic. The occlusion is the crease's,
        // which #502 kept here and took out of the albedo ([`CREASE_INK`]),
        // times how much of the sky the body leaves this skin (#501): exactly
        // one, and so the same byte, where nothing was measured.
        let open = occlusion.and_then(|all| all.get(index)).unwrap_or(1.0);
        orm[at] = ((1.0 - crease * 0.7) * open * 255.0) as u8;
        orm[at + 1] = (roughness * 255.0) as u8;
        orm[at + 2] = 0;
        orm[at + 3] = 255;
    }

    TextureMap {
        albedo,
        // Clamped, not wrapped: an atlas has edges, and wrapping would fold the
        // far side of the texture into the near one's gradients.
        //
        // The strength is RENDER-TUNED, not derived (#227). It shipped at 1.6
        // for months, sized against the pore field's own amplitude while no
        // renderer sampled the map; the day both did (#45), skin drew as stone
        // in each of them. 0.15 is where a strength sweep {1.6, 0.6, 0.3,
        // 0.15} reads as skin again in BOTH instruments — judged in the Bevy
        // viewer, whose bilinear sampling shows relief harder than the
        // software renderer's nearest-neighbour — while staying nonzero, so a
        // whisper of stubble relief survives at the jaw and the map keeps
        // carrying signal. Retune by render or not at all.
        normal: height_to_normal(
            &heights,
            geometry.width,
            geometry.height,
            0.15,
            BoundaryMode::Clamp,
        ),
        roughness: orm,
        emissive: None,
        width: geometry.width,
        height: geometry.height,
        mip_level_count: 1,
    }
}

/// The follicle weights at one texel, read over a little ellipse of skin
/// around it rather than at its centre alone (#432).
///
/// **A mask's edge is a few millimetres of skin, and under the jaw that is less
/// than a texel.** The head is one chart wrapped round the neck, so its texel
/// rows go by height and its columns by the way round: where the skin under the
/// jaw and behind it turns to face along that wrap, a texel spanned four to
/// eight millimetres of it, and a chin patch fading over five went from bare
/// skin to its whole colour between one texel and the next - the coarse,
/// hard-edged patches under the chin and down the back of the jaw. Measured on
/// seeds 175 and 237 (#432), a beard-texel's widest step to its neighbour was
/// 1.6 to 2.0 mm at the median, 7.4 to 7.8 at the ninetieth percentile. The
/// chart is finer there since #469 - its coarser step 2.5 mm under the jaw and
/// 3.7 at the sideburn at the median - but still coarse one way and fine the
/// other.
///
/// So the weights are averaged over a little ellipse of the skin round the
/// texel, a Gaussian [`FEATHER`] of the texel's own [`Footprint`] across each
/// way: on the face, where a texel is a millimetre, it moves an edge by a
/// fraction of its own fade; under the jaw it spreads the edge over the texels
/// the atlas actually has there. **An ellipse, not a disc**, because under the
/// jaw the atlas is coarse one way and fine the other: a disc as wide as the
/// coarse step spread the edge over four to sixteen of the fine texels, painting
/// a half-tone halo past a mask's edge and thinning the beard inside it - though
/// no flatter than [`FEATHER_ROUNDNESS`], whose reasons are the fold under the
/// chin. Sampled in body space like every other field here, and sized
/// by a field that is itself continuous over the body, so the feather agrees
/// with itself across the chart's seams: sized by the painter's own step to the
/// next texel instead, two texels at one place on the jaw read different steps
/// and painted up to a third of the beard's density apart. A whole mask stays
/// whole and an empty one empty, to the bit: the weights are normalised by the
/// same sum, in the same order. No footprint, or one of no size, reads the
/// centre alone.
///
/// **And at the end of each sample's strand as well** (#475): every place the
/// masks are read is read again along the hair's way and the lesser kept, so
/// the edge breaks into tufts; see [`RAGGED`].
fn feathered(
    follicles: &Follicles,
    local: Vec3,
    normal: Vec3,
    footprint: Option<&Footprint>,
    ragged: &Ragged,
) -> [f32; 5] {
    // **Every sample read along its strand as well** (#475): see [`RAGGED`].
    // Read inside the feather, so a tuft narrower than the texels the atlas
    // has is averaged over them rather than drawn as a step.
    let origin = follicles.origin();
    let weights = |at: Vec3| {
        let here = follicles.weights_on(at, normal);
        if ragged.reach <= 0.0 || here.iter().all(|weight| *weight <= 0.0) {
            return here;
        }
        let way = strand_way(follicles, at);
        let tuft = strand(ragged.field, at + origin, way, RAGGED_ACROSS, RAGGED_ALONG);
        let there = follicles.weights_on(
            at + way * (reach_at(follicles, at, ragged.reach) * tuft),
            normal,
        );
        let mut least = here;
        for (into, other) in least.iter_mut().zip(there) {
            *into = into.min(other);
        }
        least
    };
    let Some([major, minor]) = footprint
        .map(|footprint| footprint.axes)
        .filter(|[major, _]| major.length() > f32::EPSILON)
    else {
        return weights(local);
    };
    // No flatter than `FEATHER_ROUNDNESS`, the fine way read at right angles
    // to the coarse one where the footprint has no width that way at all.
    let least = FEATHER_ROUNDNESS * major.length();
    let minor = if minor.length() >= least {
        minor
    } else {
        minor
            .try_normalize()
            .unwrap_or_else(|| normal.cross(major).normalize_or_zero())
            * least
    };
    let (major, minor) = (major * FEATHER, minor * FEATHER);
    let mut sum = weights(local);
    let mut total = 1.0f32;
    let mut take = |offset: Vec3, weight: f32| {
        let weights = weights(local + offset);
        for (into, from) in sum.iter_mut().zip(weights) {
            *into += from * weight;
        }
        total += weight;
    };
    for (inner, outer) in FEATHER_RING.iter().zip(FEATHER_RING_TURNED) {
        take(major * inner[0] + minor * inner[1], FEATHER_INNER);
        take((major * outer[0] + minor * outer[1]) * 2.0, FEATHER_OUTER);
    }
    sum.map(|weight| weight / total)
}

/// How wide the beard's feather is, in the texel's own footprints each way:
/// the Gaussian's deviation, whose two rings [`feathered`] samples at one and
/// two of it.
///
/// Provenance: **measured** (#432) between guards that pull opposite ways,
/// with [`FEATHER_ROUNDNESS`], each held to a hundredth inside its bound under
/// every nudge of libm the engine's gate tries. Wider takes more off the
/// largest step a beard's coverage takes between two neighbouring texels
/// (`a_painted_beard_fades_over_texels_the_atlas_has`, bound 0.80 and the
/// thousandth-worst 0.55): on seed 237 0.733 and 0.511 here, at most 0.736 and
/// 0.526 under a nudge; at 1.0 the thousandth-worst read 0.541 under one.
/// Narrower paints less of a halo past a mask's edge and thins less of the
/// beard inside it (`a_feathered_beard_paints_no_halo_and_thins_no_edge`), and
/// reads more of the flanks under a whole mask as whole
/// (`a_beard_painted_at_full_density_is_its_own_colour`, the lowest tenth
/// bound at 0.95 and the mean at 0.975): 0.964 and 0.986 here, under every
/// nudge. Builder E's round disc of one footprint read 0.711 and 0.475 on the
/// first and 0.952 and 0.983 on the second, and painted the most halo: 182 to
/// 446 texels across twelve bearded rolls, against 108 to 301 here.
///
/// **Re-measured on #469's chart, and widened from 1.05**: the chart is finer
/// under the jaw and at the sideburn, and at 1.05 seed 237's steepest step read
/// 0.661, but 0.792 under a nudge of libm, inside its bound by less than the
/// hundredth this is held to. At 1.15 it reads 0.637, at most 0.764 under a
/// nudge, the thousandth-worst at most 0.446; the halo at most 181 more than
/// the hard edge and the thinned 320, against bounds of 350 and 600; and the
/// flanks under a whole mask 0.972 at their lowest tenth and 0.993 at the mean,
/// under every nudge.
const FEATHER: f32 = 1.15;

/// How flat the feather's ellipse may be: its short axis no shorter than this
/// share of its long one.
///
/// **The footprint's fine way is not to be trusted all the way down.** Where
/// the head's chart folds under the chin, two sheets of skin lie over one
/// patch of the atlas and the texels in it fall to one sheet or the other, so
/// two texels side by side stand five to ten millimetres apart on the skin
/// where the faces there read one or two the fine way, and elsewhere under the
/// jaw the faces round a vertex read the fine way finer than the texels stand.
/// A feather that fine left those steps nearly as hard as no feather at all:
/// with no floor, seed 237's steepest step read 0.957 of the density at 1.0
/// footprint and still 0.920 at 1.25 (bound 0.80), its thousandth-worst 0.608
/// and 0.551 (bound 0.55); at 0.6 of the long axis 0.775 and 0.544, at 0.7
/// 0.749 and 0.526. Rounder gives the halo back: 0.8 at 1.0 footprint painted
/// more of it than 0.7 at 1.05 on four of five rolls, and as much on the fifth.
///
/// Provenance: **measured** (#432), with [`FEATHER`].
const FEATHER_ROUNDNESS: f32 = 0.7;

/// The inner ring's directions, a hexagon.
const FEATHER_RING: [[f32; 2]; 6] = [
    [1.0, 0.0],
    [0.5, 0.866_025_4],
    [-0.5, 0.866_025_4],
    [-1.0, 0.0],
    [-0.5, -0.866_025_4],
    [0.5, -0.866_025_4],
];

/// The outer ring's, the same hexagon turned by half a step so its samples
/// fall between the inner ring's.
const FEATHER_RING_TURNED: [[f32; 2]; 6] = [
    [0.866_025_4, 0.5],
    [0.0, 1.0],
    [-0.866_025_4, 0.5],
    [-0.866_025_4, -0.5],
    [0.0, -1.0],
    [0.866_025_4, -0.5],
];

/// A Gaussian's weight one deviation out, `exp(-1/2)`, written out so that no
/// platform's `exp` decides a byte of the atlas.
const FEATHER_INNER: f32 = 0.606_530_66;

/// And two deviations out, `exp(-2)`.
const FEATHER_OUTER: f32 = 0.135_335_28;

/// A beard's ragged edge at one texel: its noise, and how far it reaches
/// there, [`RAGGED`] faded by what the atlas can carry of its tufts.
struct Ragged<'a> {
    field: &'a Simplex,
    reach: f32,
}

/// How far a beard's ragged edge reaches into it along its strands, in
/// metres (#475).
///
/// **A hair's end is not on the mask's line.** Strands of one beard are not
/// one length, so where a region ends the hairs end over a few millimetres,
/// each strand at its own place along the way it grows: a fringe of bristles
/// at a moustache's edges and a tufted edge under a jaw. Drawn as that
/// sentence says: every place the masks are read is read a second time this
/// far along the hair's own way, by a noise that varies fast across the
/// strands and slowly along them, and keeps the lesser of the two. So the
/// edge breaks into tufts in the direction the hair grows and never across
/// it, and only ever INTO the region: a whole mask stays whole, an empty one
/// empty, nothing paints past the masks' own edge (no halo, no hair on the
/// lip's vermilion or up the nose's underside), and nothing steps - the edge
/// is the mask's own smooth one, moved.
///
/// 0.24.5's moustache had a bristly edge by accident, from stray bake texels
/// (#472); this one is on purpose. Faded by what the atlas can carry of the
/// tufts, like every grain here.
///
/// Provenance: **tuned by render**, held under the beard feather's guards
/// (`texture::beard_tests`).
const RAGGED: f32 = 0.0050;

/// How much of the moustache's own height the ragged edge may reach into it
/// over the upper lip (#475's fixer).
///
/// **The band under the nose is a few millimetres tall** - 4.6 on the default
/// face, between the nose's foot and the vermilion - and [`RAGGED`]'s 5 mm read
/// along a strand that runs down over the lip reached clean across it: where
/// a tuft drew deep, the band's whole height was read from bare skin and the
/// lesser kept, so the middle of a moustache broke into wisps between two
/// side tufts, and under a big nose all but vanished. Over the upper lip the
/// edge reaches no more than this share of the patch's height there, either
/// way, so a tuft breaks an edge and never the band.
///
/// Provenance: **tuned by render**.
const RAGGED_LIP: f32 = 0.2;

/// How far the ragged edge reaches at a head-local point: [`RAGGED`]'s reach,
/// held over the upper lip to [`RAGGED_LIP`] of the moustache's height there.
fn reach_at(follicles: &Follicles, local: Vec3, reach: f32) -> f32 {
    let outline = follicles.outline();
    let fade = outline.lip.fade.max(f32::EPSILON);
    let over_the_lip = crate::face::smooth((local.y - outline.side()) / (2.0 * fade))
        * (1.0 - crate::face::smooth((local.x.abs() - outline.lip.half) / fade));
    let tall = (outline.ceiling(local.x) - outline.floor(local.x)).max(0.0);
    let held = reach.min(tall * RAGGED_LIP);
    reach + (held - reach) * over_the_lip
}

/// How many tufts the ragged edge has a metre across the strands.
///
/// A tuft every 3 mm or so, two to three of the face chart's texels: finer
/// draws a texel-wide checker the feather then averages away, coarser reads
/// as a wavy line rather than as hair.
///
/// Provenance: **tuned by render**.
const RAGGED_ACROSS: f32 = 240.0;

/// And along them: a tuft is long, as a lock of hair is.
///
/// Provenance: **tuned by render**.
const RAGGED_ALONG: f32 = 50.0;

/// How fine a beard's strand grain is across its strands, in cycles a metre.
///
/// About as fine as the face chart can draw: its texels are 0.8 to 1.3 mm
/// over the beard (#473's charts), so 380 cycles is resolved there in full
/// and faded under the jaw where they are coarser.
///
/// Provenance: **tuned by render**.
const STRAND_ACROSS: f32 = 380.0;

/// And along them: a strand five times as long as it is wide.
///
/// Provenance: **tuned by render**.
const STRAND_ALONG: f32 = 75.0;

/// How far a moustache's strands lean outward from straight down, as a share
/// of their fall: a moustache is combed down and out from the philtrum.
///
/// Provenance: **tuned by render**.
const MOUSTACHE_LEAN: f32 = 0.6;

/// How wide the parting at the philtrum is that the lean turns over, in
/// metres: the two halves of a moustache lean apart without a seam between.
///
/// Provenance: **tuned by render**.
const LEAN_PARTING: f32 = 0.003;

/// Which way a beard's hair runs at a head-local point, unit length.
///
/// Down, over the chin, the jaw and the ends of a moustache that run down
/// beside the mouth; and down and out over the upper lip, parted at the
/// philtrum. Continuous everywhere, because a strand grain sampled in a frame
/// that jumps draws a seam.
fn strand_way(follicles: &Follicles, local: Vec3) -> Vec3 {
    let outline = follicles.outline();
    let parted = local.x / (local.x * local.x + LEAN_PARTING * LEAN_PARTING).sqrt();
    let above = crate::face::smooth(
        (local.y - outline.side()) / (2.0 * outline.lip.fade).max(f32::EPSILON),
    );
    Vec3::new(MOUSTACHE_LEAN * parted * above, -1.0, 0.0).normalize()
}

/// Samples 3-D noise in a frame stretched along `way`: `across` cycles a
/// metre across it and `along` along it, in `-1..=1`.
fn strand(field: &Simplex, point: Vec3, way: Vec3, across: f32, along: f32) -> f32 {
    let scaled = point * across + way * (way.dot(point) * (along - across));
    field.get([
        f64::from(scaled.x),
        f64::from(scaled.y),
        f64::from(scaled.z),
    ]) as f32
}

/// Samples 3-D noise at `frequency` cycles per metre, in `-1..=1`.
fn noise3(field: &Simplex, point: Vec3, frequency: f32) -> f32 {
    let scaled = point * frequency;
    field.get([
        f64::from(scaled.x),
        f64::from(scaled.y),
        f64::from(scaled.z),
    ]) as f32
}

/// Whether a part of the body ever freckles.
fn freckled(zone: Zone) -> bool {
    matches!(
        zone,
        Zone::Head | Zone::Neck | Zone::Chest | Zone::Extremity(_) | Zone::UpperLimb(_)
    )
}

/// How much rougher than average a part of the body is.
///
/// **The extremity and the lower limb share one figure, and that is a seam
/// fix, not a taste** (#297): the two zones meet mid-forearm — wherever the
/// nearest bone flips to the wrist stub — and a 0.06 roughness step there
/// rendered as a pale scalloped panel on every arm, the one seam at the wrist
/// that survived the geometry, the blood and the occlusion all being made
/// continuous. It was found by elimination through the render's own passes:
/// absent in `--pass normal`, absent in albedo with the blush zeroed, faint
/// in `--pass ao`, present in the lit sheet — which leaves the specular
/// response. Calloused knuckles, if they come back, come back as a smooth
/// field, not as a zone constant.
///
/// **The head's own -0.08, an oily face, went the same way at #504**: a zone
/// constant, it drew the head-to-neck boundary in `--pass roughness` as a
/// step, jagged where the zones interleave down the neck. The face's shine is
/// now a smooth field over the features that shine ([`Shine`]), and the rest
/// of the head is skin like the neck under it.
fn roughness_bias(zone: Zone) -> f32 {
    match zone {
        Zone::Extremity(_) | Zone::LowerLimb(_) => 0.06,
        _ => 0.0,
    }
}

/// Extra relief stubble adds, beyond the skin's own pores.
fn grain_bias(pore: f32) -> f32 {
    0.6 + 0.4 * pore.abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cage::{CageConfig, build_cage};
    use crate::plan::{BodyPlan, HumanoidParams};
    use crate::rig::{SkinConfig, skin};
    use crate::subdiv::catmull_clark;
    use crate::texture::bake::{Texel, bake_geometry};
    use crate::uv::{UvConfig, unwrap};

    fn painted(params: &SkinParams) -> (AtlasGeometry, Rig, TextureMap) {
        let skeleton = HumanoidParams::default().skeleton(&crate::Composites::default());
        let cage = build_cage(&skeleton, &CageConfig::default()).expect("meshes");
        let mesh = catmull_clark(&cage, 2);
        let rig = Rig::from_skeleton(&skeleton).expect("rigs");
        let zones = skin::bind(&mesh, &rig, &SkinConfig::default()).zone_map(&mesh, &rig);
        let uv = unwrap(&mesh, &rig, &zones, &UvConfig::default());
        let geometry = bake_geometry(&mesh, &uv, 128);
        let map = paint_skin(&geometry, &rig, params, &Condition::default(), None);
        (geometry, rig, map)
    }

    /// Mean albedo over the texels the body actually covers.
    fn mean_albedo(geometry: &AtlasGeometry, map: &TextureMap) -> Vec3 {
        let mut total = Vec3::ZERO;
        let mut count = 0.0f32;
        for (index, sample) in geometry.texels.iter().enumerate() {
            if sample.is_none() {
                continue;
            }
            let at = index * 4;
            total += Vec3::new(
                f32::from(map.albedo[at]),
                f32::from(map.albedo[at + 1]),
                f32::from(map.albedo[at + 2]),
            );
            count += 1.0;
        }
        total / count.max(1.0)
    }

    #[test]
    fn the_map_is_the_right_shape_for_the_atlas() {
        let (geometry, _, map) = painted(&SkinParams::default());
        assert_eq!(map.width, geometry.width);
        assert_eq!(map.height, geometry.height);
        assert_eq!(map.albedo.len(), map.base_len());
        assert_eq!(map.roughness.len(), map.base_len());
        assert_eq!(map.normal.len(), map.base_len());
        assert!(map.emissive.is_none(), "skin does not glow");
    }

    #[test]
    fn the_mouth_s_cavity_sits_on_the_floor_at_its_old_hue_and_value() {
        // #507: #154's colour with its saturation cut until its smallest
        // channel holds the albedo floor, and nothing else moved. The hue as
        // a share of the red sector, (green - blue) / (red - blue).
        let old = Vec3::new(0.23, 0.08, 0.07);
        let hue = |colour: Vec3| (colour.y - colour.z) / (colour.x - colour.z);
        assert_eq!(MOUTH_CAVITY.max_element(), old.max_element(), "the value");
        assert!(
            (hue(MOUTH_CAVITY) - hue(old)).abs() < 1e-5,
            "the hue: {} against {}",
            hue(MOUTH_CAVITY),
            hue(old)
        );
        assert_eq!(
            MOUTH_CAVITY.min_element(),
            super::super::shade::FLOOR_SRGB,
            "on the floor and no higher"
        );
        // What the painter writes, truncating to bytes: green and blue no
        // longer under sRGB 30, red as it was.
        let bytes = (MOUTH_CAVITY * 255.0)
            .to_array()
            .map(|channel| channel as u8);
        assert_eq!(bytes, [58, 31, 30]);
        assert_eq!(
            (old * 255.0).to_array().map(|channel| channel as u8),
            [58, 20, 17]
        );
    }

    #[test]
    fn melanin_darkens_the_whole_body() {
        let pale = SkinParams {
            melanin: 0.05,
            ..Default::default()
        };
        let deep = SkinParams {
            melanin: 0.95,
            ..Default::default()
        };
        let (geometry, _, light) = painted(&pale);
        let (_, _, dark) = painted(&deep);
        assert!(
            mean_albedo(&geometry, &light).element_sum()
                > mean_albedo(&geometry, &dark).element_sum() * 1.8,
            "melanin should move the tone substantially"
        );
    }

    /// Hue in degrees, saturation and value, for a tone in `0..=1` sRGB.
    fn hsv(c: Vec3) -> (f32, f32, f32) {
        let (max, min) = (c.max_element(), c.min_element());
        let range = max - min;
        let hue = if range <= f32::EPSILON {
            0.0
        } else if max == c.x {
            60.0 * ((c.y - c.z) / range).rem_euclid(6.0)
        } else if max == c.y {
            60.0 * ((c.z - c.x) / range + 2.0)
        } else {
            60.0 * ((c.x - c.y) / range + 4.0)
        };
        (hue, if max <= 0.0 { 0.0 } else { range / max }, max)
    }

    #[test]
    fn undertone_turns_the_hue_and_changes_nothing_else() {
        // This test used to assert that warm skin "loses blue and gains green".
        // That was a description of the arithmetic rather than of the axis: red
        // is the largest channel in every complexion and blue the smallest, so
        // turning the hue between them moves *green* and leaves blue exactly
        // where it was. The old assertion passed only because the old shift was
        // a hand-written offset that happened to move both.
        //
        // What the axis is actually for is hue, so that is what is checked —
        // along with the two things it must not do, which is where both earlier
        // attempts failed. See `UNDERTONE_DEGREES`.
        for melanin in [0.0f32, 0.2, 0.5, 0.8, 1.0] {
            let at = |undertone: f32| {
                hsv(SkinParams {
                    melanin,
                    undertone,
                    ..Default::default()
                }
                .base_tone())
            };
            let (cool_h, cool_s, cool_v) = at(-1.0);
            let (warm_h, warm_s, warm_v) = at(1.0);

            let turned = (warm_h - cool_h + 540.0).rem_euclid(360.0) - 180.0;
            assert!(
                (turned - 2.0 * UNDERTONE_DEGREES).abs() < 1.0,
                "melanin {melanin} turned {turned}°, not {}°",
                2.0 * UNDERTONE_DEGREES
            );
            assert!(
                (warm_v - cool_v).abs() < 1e-4,
                "melanin {melanin} changed how light the skin is"
            );
            assert!(
                (warm_s - cool_s).abs() < 1e-4,
                "melanin {melanin} changed how saturated the skin is"
            );
        }
    }

    #[test]
    fn no_complexion_clips_a_channel() {
        // The failure mode of the second attempt: a swing proportional to each
        // channel drove green past 1.0 on the palest tones, which both clips and
        // silently changes the hue it was trying to preserve.
        for step in 0..=20 {
            let melanin = step as f32 / 20.0;
            for undertone in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
                let tone = SkinParams {
                    melanin,
                    undertone,
                    ..Default::default()
                }
                .base_tone();
                for channel in [tone.x, tone.y, tone.z] {
                    assert!(
                        (0.02..=0.999).contains(&channel),
                        "melanin {melanin} undertone {undertone} reached {tone:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn saturation_peaks_in_the_middle_of_the_ramp_and_falls_at_both_ends() {
        // The defect that made deep skin read as a garish orange. The ramp this
        // replaced climbed saturation monotonically to 0.56 at full melanin,
        // which is what "saturated colour at a dark value" means. Real skin
        // peaks in the deep middle and falls away either side, and that shape —
        // not any particular colour — is what the reference scale is here for.
        let saturation = |melanin: f32| {
            hsv(SkinParams {
                melanin,
                undertone: 0.0,
                ..Default::default()
            }
            .base_tone())
            .1
        };
        let peak = (0..=20)
            .map(|step| (step as f32 / 20.0, saturation(step as f32 / 20.0)))
            .fold(
                (0.0f32, 0.0f32),
                |best, at| if at.1 > best.1 { at } else { best },
            );
        assert!(
            (0.5..=0.9).contains(&peak.0),
            "saturation peaked at melanin {}, not in the deep middle",
            peak.0
        );
        assert!(
            saturation(1.0) < peak.1 * 0.85,
            "the deepest tone is {} saturated against a peak of {}; a dark tone \
             that stays this saturated is the orange this ramp replaced",
            saturation(1.0),
            peak.1
        );
        assert!(
            saturation(0.0) < peak.1 * 0.5,
            "the palest tone is nearly as saturated as the peak"
        );
    }

    #[test]
    fn the_ramp_runs_dark_monotonically() {
        // Whatever else it does, more melanin is never lighter skin. The value
        // curve is the reference's and this is the one property of it that a
        // creator would notice being wrong immediately.
        let value = |melanin: f32| {
            hsv(SkinParams {
                melanin,
                undertone: 0.0,
                ..Default::default()
            }
            .base_tone())
            .2
        };
        for step in 0..40 {
            let (here, next) = (step as f32 / 40.0, (step + 1) as f32 / 40.0);
            assert!(
                value(next) <= value(here) + 1e-4,
                "melanin {next} is lighter than {here}"
            );
        }
        assert!(value(0.0) > 0.9, "the palest tone should be pale");
        assert!(value(1.0) < 0.25, "the deepest tone should be deep");
    }

    #[test]
    fn blush_reddens_the_face_more_than_the_torso() {
        let params = SkinParams {
            blush: 1.0,
            ..Default::default()
        };
        let (geometry, _, map) = painted(&params);

        let redness = |zone: Zone| {
            let mut total = 0.0;
            let mut count = 0.0f32;
            for (index, sample) in geometry.texels.iter().enumerate() {
                let Some(texel) = sample else { continue };
                if texel.zone != zone {
                    continue;
                }
                let at = index * 4;
                let red = f32::from(map.albedo[at]);
                let green = f32::from(map.albedo[at + 1]);
                total += red - green;
                count += 1.0;
            }
            total / count.max(1.0)
        };

        assert!(
            redness(Zone::Head) > redness(Zone::Abdomen),
            "blood shows through a face more than a belly"
        );
    }

    #[test]
    fn blush_shows_through_pale_skin_more_than_deep_skin() {
        // Melanin sits above the blood and absorbs what would have shown
        // through it. Held at full strength regardless, the blush axis painted
        // a red cheek onto a complexion that physically cannot have one.
        //
        // Measured as how far the face's red runs ahead of its green, against
        // the same body with no blush at all — the difference the axis makes,
        // rather than the absolute redness, which melanin moves on its own.
        let face_warmth = |melanin: f32, blush: f32| {
            let params = SkinParams {
                melanin,
                blush,
                ..Default::default()
            };
            let (geometry, _, map) = painted(&params);
            let mut total = 0.0;
            let mut count = 0.0f32;
            for (index, sample) in geometry.texels.iter().enumerate() {
                let Some(texel) = sample else { continue };
                if texel.zone != Zone::Head {
                    continue;
                }
                let at = index * 4;
                total += f32::from(map.albedo[at]) - f32::from(map.albedo[at + 1]);
                count += 1.0;
            }
            total / count.max(1.0)
        };

        let pale = face_warmth(0.15, 1.0) - face_warmth(0.15, 0.0);
        let deep = face_warmth(0.95, 1.0) - face_warmth(0.95, 0.0);
        assert!(
            pale > deep * 1.5,
            "blush added {pale} to pale skin and {deep} to deep skin; it should \
             show through far less where there is melanin above it"
        );
        assert!(
            deep > 0.0,
            "deep skin still warms where it is thin; blush should not vanish"
        );
    }

    #[test]
    fn the_tint_terms_paint_as_the_old_multiplies_where_the_ceiling_leaves_room() {
        // **Calibrated, not re-tuned by eye** (#503). The blood and the
        // mottle were multiplies in sRGB, `1 + (0.30, -0.10, -0.13) * blood`
        // and `1 + noise * 0.035`. On the headroom rule they keep that look
        // wherever the ceiling is far and ease under it only near 240. #503's
        // builder bounded a lift by the smaller of the channel and its
        // headroom, and the default complexion's blush lost its red with every
        // other test passing (#503's critic).
        use super::super::shade::{linear, shift_linear, srgb};
        let tone = |melanin: f32| {
            SkinParams {
                melanin,
                undertone: 0.0,
                ..Default::default()
            }
            .base_tone()
        };
        let (default, deep) = (tone(0.35), tone(0.75));
        for step in 0..=90 {
            let blood = step as f32 / 100.0;
            let old = |base: Vec3| base * (Vec3::ONE + Vec3::new(0.30, -0.10, -0.13) * blood);
            let new = |base: Vec3| srgb(shift_linear(linear(base), SUBDERMAL_TINT * blood));
            // Complexion V, far from the ceiling: every channel within 1.4.
            let (was, now) = (old(deep) * 255.0, new(deep) * 255.0);
            assert!(
                (was - now).abs().max_element() < 1.4,
                "V at blood {blood}: {now} against {was}"
            );
            // The default: green and blue within 0.4; red under 240, and
            // within 2.5 wherever the multiply left it 2 units under 240.
            let (was, now) = (old(default) * 255.0, new(default) * 255.0);
            assert!(
                (was.y - now.y).abs() < 0.4 && (was.z - now.z).abs() < 0.4,
                "default at blood {blood}: {now} against {was}"
            );
            assert!(now.x < 240.0, "default at blood {blood}: {now}");
            if was.x <= 238.0 {
                assert!(
                    was.x - now.x < 2.5,
                    "default at blood {blood}: red {} against {}",
                    now.x,
                    was.x
                );
            }
        }
        // The mottle's darker half, on the default complexion.
        for step in 1..=10 {
            let noise = -(step as f32) / 10.0;
            let was = default * (1.0 + noise * 0.035) * 255.0;
            let now = srgb(shift_linear(linear(default), Vec3::splat(noise * MOTTLE))) * 255.0;
            assert!(
                (was - now).abs().max_element() < 0.15,
                "mottle at {noise}: {now} against {was}"
            );
        }
    }

    #[test]
    fn freckles_only_appear_where_they_are_asked_for() {
        let clear = SkinParams {
            freckles: 0.0,
            ..Default::default()
        };
        let spotted = SkinParams {
            freckles: 1.0,
            ..Default::default()
        };
        let (geometry, _, plain) = painted(&clear);
        let (_, _, marked) = painted(&spotted);

        let differing = geometry
            .texels
            .iter()
            .enumerate()
            .filter(|(_, sample)| sample.is_some())
            .filter(|(index, _)| plain.albedo[index * 4] != marked.albedo[index * 4])
            .count();
        assert!(differing > 0, "freckles must change something");
        assert!(
            differing < geometry.covered() / 2,
            "freckles are spots, not a wash: {differing} of {} texels",
            geometry.covered()
        );
    }

    #[test]
    fn creases_are_more_occluded_than_open_skin_and_no_darker_in_the_albedo() {
        // Driven by two texels differing in nothing but their crease, rather
        // than by whichever texels of a body happen to be creased. The earlier
        // version compared "occluded" against "open" texels of the default
        // body, and passed because the crease it read was derived from the
        // nearest bone and so was non-zero almost everywhere. Measured against
        // the geometry, that body has no cavity below the jaw at all (#63) —
        // the test was asserting a property of a defect.
        let mut geometry = AtlasGeometry {
            width: 2,
            height: 1,
            texels: vec![None; 2],
        };
        let at = Vec3::new(0.0, 1.2, 0.1);
        for (index, crease) in [0.0f32, 0.8].into_iter().enumerate() {
            geometry.texels[index] = Some(Texel {
                position: at,
                normal: Vec3::Z,
                crease,
                mouth: 0.0,
                zone: Zone::Chest,
            });
        }

        let rig =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        let map = paint_skin(
            &geometry,
            &rig,
            &SkinParams::default(),
            &Condition::default(),
            None,
        );

        // **The fold's own darkening left the albedo at #502** (see
        // [`CREASE_INK`]): with no composition to add its share, a crease
        // paints the colour open skin does, but for the blush that pools in
        // it, a step or two warmer. It was 35% of the crease darker before.
        for channel in 0..3 {
            let (open, fold) = (map.albedo[channel], map.albedo[4 + channel]);
            assert!(
                open.abs_diff(fold) <= 2,
                "channel {channel}: a crease painted {fold} against open skin's {open}"
            );
        }
        assert!(
            map.roughness[4] < map.roughness[0],
            "a crease must be more occluded than open skin: {} against {}",
            map.roughness[4],
            map.roughness[0]
        );
    }

    #[test]
    fn a_body_is_creased_only_where_it_actually_folds() {
        // The regression #63 was: crease came from the nearest bone, which only
        // means anything where the surface was swept around that bone. Anything
        // attached — a hand, a nose, an ear — sits past the end of the nearest
        // bone and read as a deep cavity over its whole surface, so the painter
        // darkened every one of them by up to 35%.
        let avatar = crate::avatar::demo().expect("a default body builds");

        let features = avatar.parts.features.as_ref().expect("a face");
        for (index, mesh) in features.meshes().enumerate() {
            let mean = mesh.crease().iter().sum::<f32>() / mesh.vertex_count() as f32;
            assert!(
                mean < 0.30,
                "facial feature {index} reads as a cavity over its whole surface: mean crease {mean:.3}"
            );
        }

        for part in avatar.parts.extremities.all() {
            let crease = part.mesh.crease();
            let mean = crease.iter().sum::<f32>() / crease.len() as f32;
            assert!(
                mean < 0.05,
                "{:?} reads as a cavity: mean crease {mean:.3}",
                part.limb
            );
        }
    }

    #[test]
    fn detail_is_continuous_across_chart_seams() {
        // The reason noise is sampled in body space: two texels that are far
        // apart in the atlas but adjacent on the body must agree. Sampling in
        // atlas space would make them unrelated, and every seam would show.
        let (geometry, rig, _) = painted(&SkinParams::default());
        let params = SkinParams::default();

        let mut pairs = 0;
        for (index, sample) in geometry.texels.iter().enumerate() {
            let Some(texel) = sample else { continue };
            // Find a texel elsewhere in the atlas covering nearly the same spot.
            let twin =
                geometry.texels[index + 1..]
                    .iter()
                    .enumerate()
                    .find_map(|(offset, other)| {
                        let other = (*other)?;
                        (other.position.distance(texel.position) < 1e-4
                            && offset > geometry.width as usize)
                            .then_some(index + 1 + offset)
                    });
            let Some(twin) = twin else { continue };

            let map = paint_skin(&geometry, &rig, &params, &Condition::default(), None);
            assert_eq!(
                map.albedo[index * 4],
                map.albedo[twin * 4],
                "the same point on the body painted differently in two charts"
            );
            pairs += 1;
            if pairs >= 3 {
                break;
            }
        }
        assert!(pairs > 0, "no duplicated surface points found to compare");
    }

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

    #[test]
    fn no_body_composition_can_darken_a_saturated_fold() {
        // The #158 revert, held as arithmetic. `CREASE_INK` was cut because a
        // saturated fold painted as an ink ladder, and #165 wants MORE ink on a
        // lean body — so the gain rides a band that is zero exactly where the
        // ladders were.
        assert_eq!(crease_band(0.0), 0.0);
        assert_eq!(crease_band(1.0), 0.0);
        assert!((crease_band(0.5) - 1.0).abs() < 1e-6);
        assert!(crease_band(0.25) < crease_band(0.5));
    }

    #[test]
    fn definition_is_read_against_a_dimorphic_threshold() {
        use crate::plan::{BODY_FAT_RANGE, Composites, DEFAULT_BODY_FAT};

        // The default body is well above every threshold: nothing shows.
        assert_eq!(Condition::default().definition, 0.0);
        assert_eq!(Condition::of(&Composites::default()).definition, 0.0);

        // The leanest a record can be is total definition on any frame.
        for femininity in [-1.0f32, 0.0, 1.0] {
            let leanest = Condition::of(&Composites {
                femininity,
                body_fat: BODY_FAT_RANGE.0,
                ..Composites::default()
            });
            assert_eq!(leanest.definition, 1.0, "femininity {femininity}");
        }

        // **The point of the type.** 0.14 of body fat is a lean woman and a
        // soft man, and a signal that read the fraction alone would paint them
        // the same.
        let at = |femininity: f32| {
            Condition::of(&Composites {
                femininity,
                body_fat: 0.14,
                ..Composites::default()
            })
            .definition
        };
        assert_eq!(at(-1.0), 0.0, "a masculine body at 0.14 shows nothing");
        assert!(
            at(1.0) > 0.25,
            "a feminine body at 0.14 is a quarter of the way into the ramp, not off it: {}",
            at(1.0)
        );
        // 0.14 is exactly the neutral frame's own threshold — the midpoint of
        // 0.10 and 0.18 — so the middle of the axis sits on the edge of the
        // ramp here by arithmetic rather than by coincidence, and a body a
        // point leaner is on it.
        assert_eq!(at(0.0), 0.0);
        assert!(
            Condition::of(&Composites {
                body_fat: 0.13,
                ..Composites::default()
            })
            .definition
                > 0.0
        );

        // Monotone in the fraction, which is the direction the whole term is
        // for.
        let leaner = |fat| {
            Condition::of(&Composites {
                body_fat: fat,
                ..Composites::default()
            })
            .definition
        };
        assert!(leaner(0.08) > leaner(0.12));
        assert_eq!(leaner(DEFAULT_BODY_FAT), 0.0);
    }

    #[test]
    fn the_body_under_the_skin_reaches_the_paint() {
        // The plumbing #165 was raised for, end to end: the same complexion on
        // two bodies of different composition has to paint differently, and the
        // neutral body has to paint what it painted before the axis existed.
        use crate::plan::{AGE_RANGE, BODY_FAT_RANGE, Composites};

        let params = SkinParams::default();
        let (geometry, rig, neutral) = painted(&params);
        let paint = |composites: Composites| {
            paint_skin(&geometry, &rig, &params, &Condition::of(&composites), None)
        };

        assert_eq!(
            neutral.roughness,
            paint(Composites::default()).roughness,
            "the neutral composites must paint the body that was already painted"
        );

        let lean = paint(Composites {
            body_fat: BODY_FAT_RANGE.0,
            ..Composites::default()
        });
        assert_ne!(
            lean.roughness, neutral.roughness,
            "definition reaches the skin"
        );

        let old = paint(Composites {
            age: AGE_RANGE.1,
            ..Composites::default()
        });
        assert_ne!(old.roughness, neutral.roughness, "age reaches the skin");
        assert_ne!(old.normal, neutral.normal, "age reaches the relief");
    }

    #[test]
    fn painting_is_deterministic() {
        let params = SkinParams::default();
        let (geometry, rig, first) = painted(&params);
        let second = paint_skin(&geometry, &rig, &params, &Condition::default(), None);
        assert_eq!(first.albedo, second.albedo);
        assert_eq!(first.roughness, second.roughness);
    }
}
