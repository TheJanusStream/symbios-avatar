//! The face's shine, and the table it is laid from (#504).
//!
//! Character artists put a face's shine into its roughness, so the real
//! lights place the highlight: the T-zone, the nose's tip and the lips are
//! smoother than the rest of the skin (the research, `claude-hub/reports/Baked
//! light in humanoid avatar textures.md`, lines 3 and 18 to 22). Each of those
//! places is a patch read off the face build
//! ([`crate::face::guides::patches`]): a polyline on the skin, or a point,
//! with a core it is laid at full strength over and a fade past it. A texel's
//! mask for one kind is the strongest of that kind's segments at it:
//!
//! ```text
//! fade(t) = 1                 t <= 0          inside the core
//!         = (1 - t^2)^2       0 < t < 1       the fade
//!         = 0                 t >= 1
//! t       = (distance - core) / falloff
//! mask    = max over segments of weight * fade(t)
//! ```
//!
//! with the distance to the segment's nearest point **in body space**, and
//! the weight, core and falloff read there between its two ends. The fade is
//! smooth at both ends - its slope is zero at the core and at the reach, and
//! never steeper than `1.54 / falloff` between - and the maximum of
//! continuous terms is continuous, so no mask steps anywhere: the painter's
//! rule against zone steps (`project_avatar_skin_shading`, rule 2). A
//! texel's roughness is scaled by the strongest of the kinds' factors at it
//! ([`Shine::scale`]), which is one and leaves the byte alone away from the
//! face.
//!
//! **Left and right mirror by construction**: the patches lie on the face's
//! `+x` half and its midline, and a texel on the other half is folded across
//! the midline before it is measured, so the two halves are one mask read
//! twice. A texel's mask depends on its position alone, so a texel two
//! triangles tie on (#501) reads what the triangle the rasterizer kept says,
//! whatever order they were drawn in.
//!
//! Crate-private beside [`super::lines::Lines`]: built once a person, read
//! only by the skin's painter, and no field on the public [`super::Texel`].
//! Deterministic: segments in the order the patches list them, and nothing
//! hashed.

use glam::Vec3;

use crate::face::guides::{Gloss, Patches};

/// How smooth each kind of patch makes the skin at its full mask: the share
/// of the skin's roughness it keeps, in [`Gloss::ALL`]'s order - the T-zone,
/// the nose's tip, the lips, the lower lids and the cheekbones.
///
/// **The research's starting values, kept by render.** The research (lines
/// 159 and 169) gives a base of about 0.45 to 0.55, the T-zone about 0.85 of
/// it, the nose's tip and the lower lids 0.75 to 0.8 and the lips 0.7 to
/// 0.75: the researchers' inference, anchored on Unreal's skin roughness of
/// about 0.4 and a Daz lip multiplier of 0.75. The skin's base was 0.52 for
/// the sweep below and is 0.70 since #511 (`SKIN_ROUGHNESS` in
/// `texture/skin.rs`), which raised the patches with it. #504 swept these against a stronger cut and a weaker one (0.75, 0.68,
/// 0.62, 0.70, from 1.4 to 1.7 times the cut, and 0.9, 0.85, 0.8, 0.85,
/// about two thirds of it) in the CPU renderer with a Bevy-like GGX
/// highlight, under a noon key and a front spot lamp, complexions I and VI. Under the lamp on VI's face the brightest
/// hundredth of the specular inside the patches rose from 0.151 with no
/// shine to 0.257 here (0.358 at the stronger cut), against 0.078 outside
/// them, where the old uniform head at 0.44 had 0.089 - the highlights
/// gather on the forehead, the nose's tip and the lips, and the even sheen
/// on the cheeks and the chin falls. At noon the stronger cut narrowed the
/// lobes enough that the brow view kept 314 highlight pixels to the old
/// head's 362, 43% of them inside the patches against 56%; these keep 395
/// and 54%, the noon look the research's acceptance asks to keep (line
/// 184).
///
/// **The cheekbones stay at one.** The research names them among the places
/// that shine (line 3) with no number; at 0.9 nothing moved that the render
/// could read (the lamp's highlight pixels on the face 1,853 against 1,851,
/// the inside-to-outside ratio 4.78 against 4.82), and a cheek already
/// takes the blush's smoothing (`skin`'s `blood * 0.12`). The patch is laid
/// and tested, for a later number to try.
///
/// **Kept on the GPU lighting matrix** (`exports/skin-matrix/`, label
/// `504-roughness` against `508-deep`, and `504-strong` for the stronger
/// cut). Under the front spot the brightest glint off the patches, on the
/// inner cheek beside the nose, spreads and dims on V and VI, while the
/// brow's, the nose tip's and the lips' highlights stay; at noon little
/// moves but the lower lids and the lower lip's edge. The stronger cut only
/// sharpened the tip's and the lips' highlights a little under the spot and
/// moved nothing at noon, so the research's values stay until specular
/// occlusion (step 5, the adapter's #64) lets a smoother patch shine without
/// its creases leaking. The face patches' mean luma is the wrong gauge for
/// this: a smoother patch narrows its lobe, so the forehead's box darkened
/// at the stronger cut (59.3 to 57.7 on VI under the spot), and a rougher
/// cheek's lobe spreads, its box up to 5% brighter on VI.
///
/// Provenance: **the research's starting values, settled by render** (#504),
/// on the CPU renderer and then on the GPU lighting matrix.
pub(crate) const FACTOR: [f32; 5] = [0.85, 0.78, 0.72, 0.78, 1.0];

/// One segment of a patch: its two ends, and the weight, core and fade at
/// each.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Segment {
    /// Its two ends, in body space; one point twice for a patch of one.
    ends: [Vec3; 2],
    /// The patch's weight at each end.
    weight: [f32; 2],
    /// The core at each end, in metres.
    core: [f32; 2],
    /// The fade at each end, in metres.
    falloff: [f32; 2],
    /// Which kind it lays.
    kind: Gloss,
    /// The box it reaches, its lowest corner and its highest.
    bounds: [Vec3; 2],
}

/// The face's shine for one person: every patch's segments. See the
/// module's docs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shine {
    /// Every segment, patch by patch.
    segments: Vec<Segment>,
    /// The head's midline, `x` in body space, a texel is folded across.
    middle: f32,
    /// The box every segment reaches, on the `+x` half.
    bounds: [Vec3; 2],
}

impl Shine {
    /// The shine laid by `patches`: a segment between every two neighbouring
    /// spots, and a patch of one spot as a segment of no length.
    #[must_use]
    pub(crate) fn of(patches: &Patches) -> Self {
        let mut segments = Vec::new();
        for patch in &patches.patches {
            let spots = &patch.spots;
            let pairs: Vec<[usize; 2]> = if spots.len() == 1 {
                vec![[0, 0]]
            } else {
                (1..spots.len()).map(|at| [at - 1, at]).collect()
            };
            for [from, to] in pairs {
                let (from, to) = (spots[from], spots[to]);
                if from.weight <= 0.0 && to.weight <= 0.0 {
                    continue;
                }
                let reach = (from.core + from.falloff).max(to.core + to.falloff);
                segments.push(Segment {
                    ends: [from.at, to.at],
                    weight: [from.weight, to.weight],
                    core: [from.core, to.core],
                    falloff: [from.falloff.max(f32::EPSILON), to.falloff.max(f32::EPSILON)],
                    kind: patch.kind,
                    bounds: [
                        from.at.min(to.at) - Vec3::splat(reach),
                        from.at.max(to.at) + Vec3::splat(reach),
                    ],
                });
            }
        }
        let bounds = segments.iter().fold(
            [Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)],
            |[lo, hi], segment| [lo.min(segment.bounds[0]), hi.max(segment.bounds[1])],
        );
        let shine = Self {
            segments,
            middle: patches.middle,
            bounds,
        };
        #[cfg(test)]
        LAST.with(|last| *last.borrow_mut() = Some(shine.clone()));
        shine
    }

    /// Each kind's mask at `at`, `0..1`, in [`Gloss::ALL`]'s order: see the
    /// module's docs.
    ///
    /// Asked of every texel of the atlas, nearly all of them nowhere near the
    /// face, so the bounds are compared first.
    #[must_use]
    pub(crate) fn masks(&self, at: Vec3) -> [f32; Gloss::ALL.len()] {
        let mut masks = [0.0f32; Gloss::ALL.len()];
        let at = Vec3::new(self.middle + (at.x - self.middle).abs(), at.y, at.z);
        if !inside(self.bounds, at) {
            return masks;
        }
        for segment in &self.segments {
            if !inside(segment.bounds, at) {
                continue;
            }
            let (squared, along) = nearest_on(segment.ends, at);
            let between = |pair: [f32; 2]| pair[0] + (pair[1] - pair[0]) * along;
            let t = (squared.sqrt() - between(segment.core)) / between(segment.falloff);
            let mask = between(segment.weight) * fade(t);
            let slot = &mut masks[segment.kind as usize];
            *slot = slot.max(mask);
        }
        masks
    }

    /// The share of the skin's roughness a texel at `at` keeps, `0..=1`: the
    /// smallest of the kinds' [`FACTOR`]s, each eased in by its mask. One,
    /// to the bit, where no patch reaches.
    #[must_use]
    pub(crate) fn scale(&self, at: Vec3) -> f32 {
        self.masks(at)
            .into_iter()
            .zip(FACTOR)
            .fold(1.0f32, |least, (mask, factor)| {
                least.min(1.0 - (1.0 - factor) * mask)
            })
    }

    /// How many segments of each kind, in [`Gloss::ALL`]'s order.
    #[cfg(test)]
    pub(crate) fn counts(&self) -> [usize; Gloss::ALL.len()] {
        Gloss::ALL.map(|kind| {
            self.segments
                .iter()
                .filter(|segment| segment.kind == kind)
                .count()
        })
    }

    /// The steepest any mask can change, per metre, for a test to bound
    /// neighbouring texels with: on each segment the fade's steepest slope
    /// over its narrowest falloff, widened by how fast its core and falloff
    /// change along it, and the weight's change along it over its length.
    #[cfg(test)]
    pub(crate) fn steepest(&self) -> f32 {
        self.segments
            .iter()
            .map(|segment| {
                let length = (segment.ends[1] - segment.ends[0]).length();
                let per = |pair: [f32; 2]| {
                    if length > 0.0 {
                        (pair[1] - pair[0]).abs() / length
                    } else {
                        0.0
                    }
                };
                FADE_STEEPEST * (1.0 + per(segment.core) + per(segment.falloff))
                    / segment.falloff[0].min(segment.falloff[1])
                    + per(segment.weight)
            })
            .fold(0.0, f32::max)
    }

    /// The head's midline the masks mirror across.
    #[cfg(test)]
    pub(crate) fn middle(&self) -> f32 {
        self.middle
    }
}

/// The steepest slope of [`fade`], at `t = 1/sqrt(3)`: `8 / (3 sqrt(3))`.
#[cfg(test)]
const FADE_STEEPEST: f32 = 1.54;

/// The patch's fade at `t` falloffs past its core: see the module's docs.
fn fade(t: f32) -> f32 {
    if t <= 0.0 {
        1.0
    } else if t >= 1.0 {
        0.0
    } else {
        let rest = 1.0 - t * t;
        rest * rest
    }
}

/// Whether `at` lies in the box `[lo, hi]`.
fn inside([lo, hi]: [Vec3; 2], at: Vec3) -> bool {
    at.cmpge(lo).all() && at.cmple(hi).all()
}

/// How far along segment `ends` its nearest point to `at` lies, `0..=1`, and
/// the squared distance between them; the first end for a segment of no
/// length.
fn nearest_on([from, to]: [Vec3; 2], at: Vec3) -> (f32, f32) {
    let span = to - from;
    let length = span.length_squared();
    if length <= f32::EPSILON * f32::EPSILON {
        return ((at - from).length_squared(), 0.0);
    }
    let along = ((at - from).dot(span) / length).clamp(0.0, 1.0);
    ((at - (from + span * along)).length_squared(), along)
}

#[cfg(test)]
thread_local! {
    /// The last shine built on this thread: how a test reads what a real
    /// build laid, which the build does not hand back.
    static LAST: std::cell::RefCell<Option<Shine>> = const { std::cell::RefCell::new(None) };
}

/// The last [`Shine`] built on this thread, taken: see [`LAST`].
#[cfg(test)]
pub(crate) fn last() -> Option<Shine> {
    LAST.with(|last| last.borrow_mut().take())
}
