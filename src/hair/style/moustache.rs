//! The upper lip's styles, drawn by `human::hair::beard`.

use serde::{Deserialize, Serialize};

use super::{SCULPTED_PAINT, Style};
use crate::plan::scaled;

/// The base styles of the upper lip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum MoustacheStyle {
    /// Nothing is grown here: the lip is painted, or bare.
    #[default]
    None,
    /// A full moustache over the whole patch, sweeping down and out.
    Chevron,
    /// The same, with the ends carried past the mouth's corners and turned up.
    Handlebar {
        /// How far the ends sweep, `0` barely past the corners and `1` a full
        /// waxed curl.
        #[serde(with = "crate::plan::scaled")]
        sweep: f32,
    },
    /// A thin line along the top of the vermilion.
    Pencil {
        /// How high the line sits, `0` on the lip's own border and `1` halfway
        /// to the nostrils.
        #[serde(with = "crate::plan::scaled")]
        ride: f32,
    },
    /// Full and heavy, its ends from turned down to thrown wide (#349).
    Sculpted {
        /// How far its ends flare, `0` a chevron and `1` a handlebar turned up.
        #[serde(with = "crate::plan::scaled")]
        flare: f32,
    },
}

impl MoustacheStyle {
    /// Every name this build writes, in declaration order.
    ///
    /// What a reader checks a name against before it trusts one (#351): see
    /// [`crate::hair::HairRecord`]. `tests/lexicon.rs` holds this list to the
    /// lexicon's knownValues.
    pub const NAMES: &'static [&'static str] =
        &["none", "chevron", "handlebar", "pencil", "sculpted"];
}

impl Style for MoustacheStyle {
    fn grows(&self) -> bool {
        !matches!(self, Self::None)
    }

    fn sanitize(&mut self) {
        match self {
            Self::None | Self::Chevron => {}
            Self::Handlebar { sweep } => *sweep = scaled::quantize(sweep.clamp(0.0, 1.0)),
            Self::Pencil { ride } => *ride = scaled::quantize(ride.clamp(0.0, 1.0)),
            Self::Sculpted { flare } => *flare = scaled::quantize(flare.clamp(0.0, 1.0)),
        }
    }

    fn paint_floor(&self) -> Option<f32> {
        matches!(self, Self::Sculpted { .. }).then_some(SCULPTED_PAINT)
    }
}
