//! What a skin can be covered with that no skin grows: scales and stripes,
//! cracks full of fire, runes that glow (#573).
//!
//! A marking is an [`Extra`] like a horn is, but it is painted instead of
//! grown. A [`Marker`] is its catalogue entry and the function that lays it on
//! a [`Coat`]; the painter then asks the coat about every texel, under the lips,
//! the lashes, the brows and the hair.
//!
//! **Everything is laid out on one resting figure**, 1.75 m tall, its arms held
//! out, in the frame [`Spot::at`] is in, and on its left half: the right one is
//! its mirror image, as a limb's place in the atlas is. A stripe therefore
//! travels with the skin under it, whatever body wears it.

mod drawn;
mod hide;
mod lie;
mod patterns;
mod strewn;
mod strokes;

use glam::Vec3;
use noise::{NoiseFn, Simplex};

use super::extras::Piece;
use super::paint::Painted;
use crate::extras::{Extra, Kind, MOST};
pub(crate) use lie::{Lie, room};

/// One kind of marking and how it is laid.
pub(crate) struct Marker {
    pub kind: Kind,
    pub lay: fn(&Piece, &Ground, &mut Coat),
}

/// Every marker there is, and what each lays in a table of its own, for whoever
/// asks for names alone (see [`crate::human::extras::MAKERS`]).
macro_rules! table {
    ($($marker:expr),+ $(,)?) => {
        /// Every marker there is, in the order an editor offers their kinds.
        pub(crate) const MARKERS: &[Marker] = &[$($marker),+];
        /// What they lay, in the same order.
        pub(crate) const KINDS: &[Kind] = &[$($marker.kind),+];
    };
}

table![
    hide::MARKER,
    patterns::SCALES,
    patterns::STRIPES,
    patterns::SPOTS,
    patterns::CRACKS,
    drawn::VEINS,
    drawn::TATTOO,
    drawn::WARPAINT,
    hide::FADE,
];

/// A piece of the resting figure's skin with a place of its own in the atlas.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facet {
    pub at: [Vec3; 3],
    /// The way it faces.
    pub out: Vec3,
}

/// The resting figure's skin, for whoever lays something out on it.
pub(crate) struct Ground {
    /// By the painter's own numbering.
    pub facets: Vec<Facet>,
}

/// A smooth field between `-1` and `1` that varies `cycles` times a metre.
pub(crate) fn noise(field: &Simplex, at: Vec3, cycles: f32) -> f32 {
    let at = at * cycles;
    field.get([f64::from(at.x), f64::from(at.y), f64::from(at.z)]) as f32
}

/// One place on the skin, as a marking is asked about it.
pub(crate) struct Spot<'a> {
    /// On the left half of the resting figure.
    pub at: Vec3,
    /// Whether this is the left side itself, not its image.
    pub left: bool,
    /// Which facet it lies in.
    pub facet: usize,
    /// How it lies on the body.
    pub lie: Lie,
    /// How much of a marking shows here, out of regard for the eyes and lips.
    pub room: f32,
    pub field: &'a Simplex,
}

impl Spot<'_> {
    pub fn noise(&self, cycles: f32) -> f32 {
        noise(self.field, self.at, cycles)
    }
}

/// A marking, ready to change what is painted at a spot.
pub(crate) type Mark = Box<dyn Fn(&Spot, &mut Painted)>;

/// What the skin itself is, where it is not a person's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hide {
    /// In linear light, as every colour here.
    pub tone: Vec3,
    pub lip: Vec3,
    pub roughness: f32,
    pub metal: f32,
    /// How much of a blush still shows.
    pub blood: f32,
    pub glow: Vec3,
}

/// Everything painted on one person that no person is born with.
#[derive(Default)]
pub(crate) struct Coat {
    pub hide: Option<Hide>,
    pub marks: Vec<Mark>,
    /// Whether any of it gives off light.
    pub lit: bool,
}

impl Coat {
    /// Whether a record wears anything that is painted.
    #[must_use]
    pub fn worn(extras: &[Extra]) -> bool {
        extras
            .iter()
            .take(MOST)
            .any(|extra| marker(extra).is_some())
    }

    /// Lays out every marking a record wears, in its order: the last lies on
    /// top.
    #[must_use]
    pub fn of(extras: &[Extra], ground: &Ground) -> Self {
        let mut coat = Self::default();
        for extra in extras.iter().take(MOST) {
            if let Some(marker) = marker(extra)
                && let Some(piece) = Piece::of(extra, &marker.kind)
            {
                (marker.lay)(&piece, ground, &mut coat);
                coat.lit |= piece.glow > 0.0;
            }
        }
        coat
    }

    /// The skin's own colour alone, for a caller that paints nothing: what a
    /// pointed ear or a horn's root has to match.
    #[must_use]
    pub fn hide_of(extras: &[Extra]) -> Option<Hide> {
        extras.iter().take(MOST).rev().find_map(|extra| {
            (extra.kind == hide::MARKER.kind.name)
                .then(|| Piece::of(extra, &hide::MARKER.kind))
                .flatten()
                .map(|piece| hide::hide(&piece))
        })
    }
}

fn marker(extra: &Extra) -> Option<&'static Marker> {
    MARKERS.iter().find(|marker| marker.kind.name == extra.kind)
}

pub(crate) fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A share between 0 and 1 for a number, the same on every machine.
pub(crate) fn roll(of: u32) -> f32 {
    let mut bits = of.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    bits = (bits ^ (bits >> 16)).wrapping_mul(0x85EB_CA6B);
    bits = (bits ^ (bits >> 13)).wrapping_mul(0xC2B2_AE35);
    ((bits ^ (bits >> 16)) >> 8) as f32 / 16_777_216.0
}

/// Lays `colour` over what is painted, `cover` of it.
pub(crate) fn over(painted: &mut Painted, colour: Vec3, cover: f32) {
    painted.colour = painted.colour.lerp(colour, cover.clamp(0.0, 1.0));
}
