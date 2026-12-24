//! The jaw flanks' styles, drawn by `human::hair::beard`.

use serde::{Deserialize, Serialize};

use super::{SCULPTED_PAINT, Style};
use crate::plan::scaled;

/// The base styles of the jaw's flanks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum FlankStyle {
    /// Nothing is grown here: the flank is painted, or shaved.
    #[default]
    None,
    /// A strip from the ear down toward the jaw's corner, and no cheek.
    Sideburns {
        /// How far down the strip runs, `0` a tab beside the ear and `1` down
        /// to the jaw's corner.
        #[serde(with = "crate::plan::scaled")]
        drop: f32,
    },
    /// The whole flank, carried forward to meet the chin's own patch.
    FullConnect {
        /// How far below the jawline the beard rides, `0` stopping on the
        /// crease and `1` down onto the upper neck.
        #[serde(with = "crate::plan::scaled")]
        reach: f32,
    },
    /// One closed band over each flank from the beard line to the jaw's edge
    /// (#349).
    Sculpted,
}

impl FlankStyle {
    /// Every name this build writes, in declaration order.
    ///
    /// What a reader checks a name against before it trusts one (#351): see
    /// [`crate::hair::HairRecord`]. `tests/lexicon.rs` holds this list to the
    /// lexicon's knownValues.
    pub const NAMES: &'static [&'static str] = &["none", "sideburns", "full_connect", "sculpted"];
}

impl Style for FlankStyle {
    fn grows(&self) -> bool {
        !matches!(self, Self::None)
    }

    fn sanitize(&mut self) {
        match self {
            Self::None | Self::Sculpted => {}
            Self::Sideburns { drop } => *drop = scaled::quantize(drop.clamp(0.0, 1.0)),
            Self::FullConnect { reach } => *reach = scaled::quantize(reach.clamp(0.0, 1.0)),
        }
    }

    fn paint_floor(&self) -> Option<f32> {
        match self {
            Self::Sculpted => Some(SCULPTED_PAINT),
            // Skin between the locks of a full beard is never clean.
            Self::FullConnect { .. } => Some(0.5),
            _ => None,
        }
    }
}
