//! The face's crease lines, and the table they are drawn from (#502).
//!
//! The skin's creases came from one measure, the mesh's mean curvature, which
//! saturates on any fold tighter than 9 mm and paints the refinement rows of
//! the lower face as a ladder; held at 30% it leaves the face's features faint
//! (`skin::CREASE_INK`). A painter draws them instead as strokes along the
//! landmarks, and the face build knows where every landmark is, so each is a
//! curve here ([`crate::face::guides`]) and each texel near one is darkened
//! by a profile across it - the painter's stroke, after the research's
//! section 5: a narrow hard core, and a soft skirt on the side the face
//! overhangs, the occluded side, and on that side only.
//!
//! ```text
//! stroke(x) = 1                              |x| <= width        the core
//!           = skirt * exp(-x / falloff)      width < x <= reach  the skirt
//!           = 0                              elsewhere
//! mask      = weight * facing * strength * (stroke averaged over the texel)
//! ```
//!
//! `x` is the texel's distance to the curve's nearest segment **in body
//! space**, signed positive on the occluded side, so a width is millimetres on
//! the skin whatever the chart under it does, and the line runs across a seam
//! unbroken. **The stroke is averaged over the texel's own width across the
//! curve**, its footprint on the skin (#432, #477), in closed form: a texel
//! finer than the core takes it at full strength with an edge one texel soft,
//! and a coarser texel takes a fainter line, never a wider one. A line's ink
//! is its width in millimetres wherever it is drawn. Eased instead over a
//! `smoothstep` as wide as the texel, it kept its full strength out to half a
//! texel past its width: the jaw's 0.6 mm core painted 3.6 mm wide under the
//! jaw, where texels pass 3 mm, and stair-stepped there (#502's critic).
//!
//! **What the line is drawn on is checked, not assumed.** Distance alone
//! cannot tell the skin a curve lies on from skin a millimetre away on the
//! other side of a fold: the inside of the lips beside the parting, the lid
//! beside its crease, the back of an ear beside its rim. So a texel takes a
//! line only if its normal faces the way the curve's skin does ([`FACING`]),
//! only from curves drawn on what drew it - an ear's fold on an ear, every
//! other line on the head's own skin - and never inside the mouth (the
//! painter's check).
//!
//! **The same mask roughens the skin under a line** (#504), on the ORM map's
//! green (`skin::CREASE_ROUGH`): with nothing to occlude specular light on
//! WebGL2, a rougher crease at least spreads the glint it cannot remove. The
//! map's occlusion and the normal map are untouched.
//!
//! Crate-private beside the bake's [`super::bake::Footprints`] and
//! [`super::occlusion::Occlusion`]: built once a person, read only by the
//! skin's painter, and no field on the public [`super::Texel`]. A texel's line
//! depends on its own position and normal alone, so the two triangles a
//! shared texel ties between (#501) cannot make it depend on draw order.
//!
//! Deterministic: segments in the order the curves list them, cells holding
//! them in that order, and nothing hashed.

use glam::Vec3;

use crate::face::guides::{Guide, Kind};

/// How far toward the skin's dark end a line takes a texel at its full mask:
/// see [`super::shade::darken`].
///
/// Provenance: **tuned by render** (#502), at the close view on complexion I
/// under the renderer's key light: raised from zero until the lid's crease and
/// the nostrils' wings read, and stopped where the parting began to read as
/// drawn on. Kept through #503's tone model, whose depth was tuned so a full
/// core keeps about what it kept under #502 on the palest stop: 0.485 of
/// its luminance against 0.48. On complexion VI the floor holds the core's
/// value near the colour's and it reads by hue and richness instead, a CIE76
/// colour difference of 4.7 at a neutral undertone and 3.2 at the coolest,
/// with its chroma kept, since #508 lifted the deep end (2.9 and 1.2 before)
/// (`shade::tests::a_line_shows_on_the_deepest_complexion_by_hue_and_keeps_its_chroma`).
/// The research's 10 to 25 percent value drop is a cavity's, a broad soft
/// term; a line is narrow, and needs more to be seen at all. The GPU lighting
/// matrix (#502's and #503's evidence) checks it.
pub(crate) const K_LINE: f32 = 0.55;

/// How one kind of curve is drawn: its stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Style {
    /// The core's half-width, in metres on the skin: full strength out to
    /// here on a texel finer than it, averaged with the skin beside it on a
    /// coarser one.
    width: f32,
    /// How far the skirt reaches on the occluded side, in metres: the
    /// distance over which it falls to `1/e`.
    falloff: f32,
    /// How strong the skirt is where it starts, as a share of the core.
    skirt: f32,
    /// How strong the whole line is, as a share of [`K_LINE`].
    strength: f32,
}

/// The stroke each kind of curve is drawn with.
///
/// **Widths in millimetres on the skin, about a face texel's.** A stroke is
/// averaged over its texel, so its ink is its width wherever it is drawn: a
/// core narrower than the texel under it is a fainter line, not a thinner
/// one, and on the face's 1 to 2 mm texels at atlas 1024 a core of 0.6 to
/// 0.8 mm read faint. At the game's view (12 m, 109 pixels a metre) the whole
/// face is about 26 pixels, so no line is a line there by construction: what
/// registers is its ink summed over the mip chain. The close view judges the
/// core, and a core wider than the fold it stands for reads as drawn on. Line
/// weight follows the anatomy, the cel pipelines' rule (research section 1):
/// the mouth's parting and the lid's crease are the face's darkest and
/// crispest lines, the nostrils' wings next, the crease under the lip softer
/// and broader, and the fold from the wing to the mouth, an age line the face
/// carves no geometry for, fainter. The jaw's border, which the geometry
/// carves as a crease of its own, is the faintest core and the broadest
/// skirt: a shade under the crease more than a line along it.
///
/// Provenance: **tuned by render** (#502). The builder's close views of the
/// mouth, the eyes and the head (the default person and seeds 7 and 23, at
/// complexions I and VI) set the skirts and the strengths. The widths came
/// from a sweep once the stroke was averaged over its texel (the CPU
/// renderer's mouth, eye and face close-ups at I and VI, before and after,
/// `exports/skin-matrix/findings/502-lines/sweep/`): at half these the lines
/// read faint, at one and a half times these the parting reads as a band and
/// the folds as ink. The fold takes three quarters of the others' doubling:
/// an age line, it read strongly on a young face.
///
/// **The jaw was judged again on the re-meshed neck** (#522, review 512's
/// finding 7). Since #517 the mesh carries the border's crease, and the
/// jaw's line at #502's stroke (a 0.6 mm core, a 3.5 mm skirt at 0.45,
/// strength 0.35) drew a brown seam along it, visible in albedo alone and
/// as a pencilled contour over the crease's own shading in profile and in
/// three quarters. Its core is halved and its strength taken to 0.20, and its
/// skirt broadened to 5 mm at 0.6, so the shade under the border keeps about
/// the ink it had while the line along it all but goes: by the stroke's
/// profile, the skirt's ink at full mask is 0.57 of a millimetre against 0.46,
/// the core's 0.12 against 0.42. Chosen by render on the default and the
/// femininity −1 bodies, lit and in albedo, over the stroke at 0.20 as it was
/// and at 0.25 with its core halved, both of which still drew a line in
/// albedo.
/// Under seed 42's stubble the line never showed.
const fn style(kind: Kind) -> Style {
    match kind {
        Kind::Parting => Style {
            width: 0.0008,
            falloff: 0.0012,
            skirt: 0.55,
            strength: 1.0,
        },
        Kind::Nostril => Style {
            width: 0.0008,
            falloff: 0.0015,
            skirt: 0.5,
            strength: 0.85,
        },
        Kind::Fold => Style {
            width: 0.0004,
            falloff: 0.0025,
            skirt: 0.45,
            strength: 0.4,
        },
        Kind::Sulcus => Style {
            width: 0.0006,
            falloff: 0.0020,
            skirt: 0.5,
            strength: 0.55,
        },
        Kind::Lid => Style {
            width: 0.0008,
            falloff: 0.0012,
            skirt: 0.6,
            strength: 1.0,
        },
        // A shade under the jaw's crease rather than a line along it (#522).
        Kind::Jaw => Style {
            width: 0.0003,
            falloff: 0.0050,
            skirt: 0.6,
            strength: 0.20,
        },
        Kind::Ear => Style {
            width: 0.0008,
            falloff: 0.0020,
            skirt: 0.5,
            strength: 0.7,
        },
    }
}

/// How far each style's skirt is followed, in falloffs: past it the skirt is
/// under 2% of itself, which at the strongest skirt and [`K_LINE`] is under
/// two thirds of one step of a byte of the brightest channel. Provenance:
/// **chosen**, and it is a cost: every texel within the reach of a segment
/// measures its distance to it.
const SKIRT_REACH: f32 = 4.0;

/// The widest a texel is taken to be across a curve, in metres, however
/// coarse the atlas under it: a texel measured wider than this, which on a
/// face means a step across a chart's edge rather than the skin's own
/// spacing, averages the stroke over this. Provenance: **chosen**: about the
/// widest texel step of a person's face at atlas 1024 (#469).
const AA_MOST: f32 = 0.003;

/// The narrowest a texel is taken to be across a curve, in metres, so a
/// texel with no measure of its own still takes a smooth edge. Provenance:
/// **chosen**.
const AA_LEAST: f32 = 0.000_05;

/// Over what span of the cosine between a texel's normal and its curve's skin
/// a line fades in: none at the first, all of it at the second.
///
/// **What keeps a line on its own side of a fold.** The outer lips face out
/// of the head where the pocket's roof and floor face down and up, the socket's
/// skin faces forward where the lid curls under, and an ear's bowl faces away
/// from the head where its back faces into it - each pair a few millimetres
/// apart and sixty to a hundred and eighty degrees apart in facing.
/// Provenance: **chosen**, from the parting: the outer lips beside it face 15
/// to 50 degrees off its horizontal outward, the pocket 90.
const FACING: (f32, f32) = (0.15, 0.45);

/// The side of one of [`Lines`]' cells, in metres. Provenance: **chosen**:
/// about the reach of the widest stroke, so a texel reads the segments of one
/// cell.
const CELL: f32 = 0.008;

/// One segment of a curve, its two ends' sides, normals and weights.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Segment {
    /// Its two ends, in body space.
    ends: [Vec3; 2],
    /// The occluded side at each end: see [`crate::face::guides::Point`].
    side: [Vec3; 2],
    /// The skin's normal at each end.
    normal: [Vec3; 2],
    /// The line's weight at each end.
    weight: [f32; 2],
    /// What it follows.
    kind: Kind,
    /// Which curve it is a segment of, in the order the curves came.
    curve: u32,
}

/// The face's crease lines for one person: every curve's segments, binned in
/// a grid over the face. See the module's docs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Lines {
    /// Every segment, curve by curve.
    segments: Vec<Segment>,
    /// The grid's lowest corner.
    origin: Vec3,
    /// The grid's highest corner.
    top: Vec3,
    /// How many cells along each axis.
    cells: [usize; 3],
    /// Where each cell's segments start in `items`, and one past the last.
    starts: Vec<u32>,
    /// The segments that reach each cell, cell by cell, in segment order.
    items: Vec<u32>,
}

impl Lines {
    /// The lines along `guides`: a segment between every two neighbouring
    /// points that draws anything, binned wherever its stroke reaches.
    #[must_use]
    pub(crate) fn of(guides: &[Guide]) -> Self {
        let mut segments = Vec::new();
        for (curve, guide) in guides.iter().enumerate() {
            for pair in guide.points.windows(2) {
                let [from, to] = [pair[0], pair[1]];
                if from.weight <= 0.0 && to.weight <= 0.0
                    || (to.at - from.at).length_squared() <= f32::EPSILON
                {
                    continue;
                }
                segments.push(Segment {
                    ends: [from.at, to.at],
                    side: [from.side, to.side],
                    normal: [from.normal, to.normal],
                    weight: [from.weight, to.weight],
                    kind: guide.kind,
                    curve: curve as u32,
                });
            }
        }
        let lines = Self::binned(segments);
        #[cfg(test)]
        LAST.with(|last| *last.borrow_mut() = Some(lines.clone()));
        lines
    }

    /// `segments` binned in a grid over their strokes' reach.
    fn binned(segments: Vec<Segment>) -> Self {
        if segments.is_empty() {
            return Self::default();
        }
        let reach = |segment: &Segment| {
            let style = style(segment.kind);
            style.width + AA_MOST + SKIRT_REACH * style.falloff
        };
        let bounds = |segment: &Segment| {
            let grow = Vec3::splat(reach(segment));
            (
                segment.ends[0].min(segment.ends[1]) - grow,
                segment.ends[0].max(segment.ends[1]) + grow,
            )
        };
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for segment in &segments {
            let (from, to) = bounds(segment);
            lo = lo.min(from);
            hi = hi.max(to);
        }
        let cells = ((hi - lo) / CELL)
            .ceil()
            .max(Vec3::ONE)
            .to_array()
            .map(|count| count as usize);
        let total = cells[0] * cells[1] * cells[2];
        let cell = |at: Vec3| {
            let local = ((at - lo) / CELL).floor();
            [0, 1, 2].map(|axis| (local[axis].max(0.0) as usize).min(cells[axis] - 1))
        };
        // Binned where its stroke reaches, not over the box round that: a
        // cell whose middle stands farther from the segment than the reach and
        // half the cell's diagonal holds nothing of it, and leaving the box's
        // corners out keeps a diagonal segment out of most of its box.
        let half = 0.5 * CELL * 3.0f32.sqrt();
        let each = |segment: &Segment, visit: &mut dyn FnMut(usize)| {
            let (from, to) = bounds(segment);
            let (from, to) = (cell(from), cell(to));
            let near = reach(segment) + half;
            for z in from[2]..=to[2] {
                for y in from[1]..=to[1] {
                    for x in from[0]..=to[0] {
                        let middle = lo
                            + (Vec3::new(x as f32, y as f32, z as f32) + Vec3::splat(0.5)) * CELL;
                        if distance_squared(segment.ends, middle) <= near * near {
                            visit((z * cells[1] + y) * cells[0] + x);
                        }
                    }
                }
            }
        };
        let mut starts = vec![0u32; total + 1];
        for segment in &segments {
            each(segment, &mut |at| starts[at + 1] += 1);
        }
        for at in 0..total {
            starts[at + 1] += starts[at];
        }
        let mut fill = starts.clone();
        let mut items = vec![0u32; starts[total] as usize];
        for (index, segment) in segments.iter().enumerate() {
            each(segment, &mut |at| {
                items[fill[at] as usize] = index as u32;
                fill[at] += 1;
            });
        }
        Self {
            segments,
            origin: lo,
            top: lo + Vec3::new(cells[0] as f32, cells[1] as f32, cells[2] as f32) * CELL,
            cells,
            starts,
            items,
        }
    }

    /// How much line a texel at `at`, with unit normal `normal`, takes,
    /// `0..1` of [`K_LINE`]: the strongest of the curves near it, each read
    /// at its nearest segment. `on_a_part` says whether an attached part drew
    /// the texel; `aa` gives how wide the texel is on the skin, in metres,
    /// across a unit direction, which the stroke is averaged over. See the
    /// module's docs.
    #[must_use]
    pub(crate) fn mask(
        &self,
        at: Vec3,
        normal: Vec3,
        on_a_part: bool,
        aa: impl Fn(Vec3) -> f32,
    ) -> f32 {
        let Some(cell) = self.cell(at) else {
            return 0.0;
        };
        let items = &self.items[self.starts[cell] as usize..self.starts[cell + 1] as usize];
        let mut most = 0.0f32;
        let mut index = 0;
        while index < items.len() {
            // The nearest segment of this curve among the cell's: the cell
            // lists them in segment order, which is curve by curve.
            let curve = self.segments[items[index] as usize].curve;
            let mut nearest: Option<(f32, f32, &Segment)> = None;
            while let Some(&item) = items.get(index) {
                let segment = &self.segments[item as usize];
                if segment.curve != curve {
                    break;
                }
                index += 1;
                let (squared, along) = nearest_on(segment.ends, at);
                if nearest.is_none_or(|(best, _, _)| squared < best) {
                    nearest = Some((squared, along, segment));
                }
            }
            let Some((squared, along, segment)) = nearest else {
                continue;
            };
            let style = style(segment.kind);
            if (segment.kind == Kind::Ear) != on_a_part {
                continue;
            }
            let weight = segment.weight[0] + (segment.weight[1] - segment.weight[0]) * along;
            let skin = segment.normal[0].lerp(segment.normal[1], along);
            let facing = smoothstep(FACING.0, FACING.1, normal.dot(skin.normalize_or_zero()));
            let strength = weight * facing * style.strength;
            if strength <= most {
                continue;
            }
            let side = segment.side[0]
                .lerp(segment.side[1], along)
                .normalize_or_zero();
            let distance = squared.sqrt();
            let offset = at - segment.ends[0].lerp(segment.ends[1], along);
            let across = if offset.dot(side) > 0.0 {
                distance
            } else {
                -distance
            };
            let wide = aa(side).clamp(AA_LEAST, AA_MOST);
            most = most.max(strength * stroke(&style, across, 0.5 * wide));
        }
        most
    }

    /// The cell `at` lies in, or `None` outside the grid.
    ///
    /// Asked of every texel of the atlas, nearly all of them nowhere near the
    /// face, so the grid's bounds are compared first.
    fn cell(&self, at: Vec3) -> Option<usize> {
        if self.starts.is_empty() || !(at.cmpge(self.origin).all() && at.cmplt(self.top).all()) {
            return None;
        }
        let local = (at - self.origin) / CELL;
        let mut out = [0usize; 3];
        for axis in 0..3 {
            let value = local[axis].floor();
            if !(0.0..self.cells[axis] as f32).contains(&value) {
                return None;
            }
            out[axis] = value as usize;
        }
        Some((out[2] * self.cells[1] + out[1]) * self.cells[0] + out[0])
    }

    /// What this table holds on the heap, in bytes.
    #[cfg(test)]
    pub(crate) fn heap(&self) -> usize {
        use std::mem::size_of;
        self.segments.len() * size_of::<Segment>()
            + (self.starts.len() + self.items.len()) * size_of::<u32>()
    }

    /// How many segments of each kind, in [`Kind::ALL`]'s order.
    #[cfg(test)]
    pub(crate) fn counts(&self) -> [usize; Kind::ALL.len()] {
        Kind::ALL.map(|kind| {
            self.segments
                .iter()
                .filter(|segment| segment.kind == kind)
                .count()
        })
    }

    /// Every segment's two ends, sides and normals with its kind, for a test
    /// to walk.
    #[cfg(test)]
    pub(crate) fn segments(
        &self,
    ) -> impl Iterator<Item = ([Vec3; 2], [Vec3; 2], [Vec3; 2], Kind)> + '_ {
        self.segments
            .iter()
            .map(|segment| (segment.ends, segment.side, segment.normal, segment.kind))
    }

    /// The core's half-width and the farthest any stroke of `kind` reaches,
    /// in metres, for a test to measure against.
    #[cfg(test)]
    pub(crate) fn reach(kind: Kind) -> (f32, f32) {
        let style = style(kind);
        (
            style.width,
            style.width + AA_MOST + SKIRT_REACH * style.falloff,
        )
    }

    /// These lines with every curve but those of `kind` left out, for a test
    /// to read one curve's stroke where another meets it.
    #[cfg(test)]
    pub(crate) fn alone(&self, kind: Kind) -> Self {
        Self::binned(
            self.segments
                .iter()
                .filter(|segment| segment.kind == kind)
                .copied()
                .collect(),
        )
    }

    /// Where the stroke of `kind` itself ends on its occluded side, in metres
    /// from its curve: past it, nothing, however fine the texel.
    #[cfg(test)]
    pub(crate) fn end(kind: Kind) -> f32 {
        let style = style(kind);
        style.width + SKIRT_REACH * style.falloff
    }
}

/// `style`'s stroke at `across`, signed positive on the occluded side,
/// averaged over a texel reaching `reach` to either side of it: see the
/// module's docs.
///
/// **The average, in closed form**: the core contributes how much of the
/// texel's span lies inside it, and the skirt its exponential's integral over
/// the part of the span past the core, so a texel takes exactly the stroke's
/// ink over its own width. Nothing past the skirt's reach: beyond
/// [`SKIRT_REACH`] falloffs the stroke is zero, not a tail of 1e-4 that a
/// texel twenty millimetres off would still be shaded by.
fn stroke(style: &Style, across: f32, reach: f32) -> f32 {
    let (from, to) = (across - reach, across + reach);
    let end = style.width + SKIRT_REACH * style.falloff;
    if to <= -style.width || from >= end {
        return 0.0;
    }
    let core = (to.min(style.width) - from.max(-style.width)).max(0.0);
    let skirt = if to > style.width {
        let (near, far) = (from.max(style.width), to.min(end));
        style.skirt * style.falloff * ((-near / style.falloff).exp() - (-far / style.falloff).exp())
    } else {
        0.0
    };
    ((core + skirt) / (to - from)).clamp(0.0, 1.0)
}

/// How far along segment `ends` its nearest point to `at` lies, `0..=1`, and
/// the squared distance between them.
fn nearest_on([from, to]: [Vec3; 2], at: Vec3) -> (f32, f32) {
    let span = to - from;
    let along = ((at - from).dot(span) / span.length_squared()).clamp(0.0, 1.0);
    ((at - (from + span * along)).length_squared(), along)
}

/// The squared distance from `at` to segment `ends`.
fn distance_squared(ends: [Vec3; 2], at: Vec3) -> f32 {
    nearest_on(ends, at).0
}

/// Hermite's smooth step of `at` from nothing at `from` to all of it at `to`,
/// clamped.
fn smoothstep(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
thread_local! {
    /// The last lines built on this thread: how a test reads what a real
    /// build drew with, which the build does not hand back.
    static LAST: std::cell::RefCell<Option<Lines>> = const { std::cell::RefCell::new(None) };
}

/// The last [`Lines`] built on this thread, taken: see [`LAST`].
#[cfg(test)]
pub(crate) fn last() -> Option<Lines> {
    LAST.with(|last| last.borrow_mut().take())
}
