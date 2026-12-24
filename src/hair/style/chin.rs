//! The chin's styles, drawn by `human::hair::beard`.

use serde::{Deserialize, Serialize};

use super::{SCULPTED_PAINT, Style};
use crate::plan::scaled;

/// The base styles of the chin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum ChinStyle {
    /// Nothing is grown here: the chin is painted, or shaved.
    #[default]
    None,
    /// Hair on the chin's own pad and barely past it.
    Goatee {
        /// How the hang ends, `0` a rounded tuft and `1` drawn to a point.
        #[serde(with = "crate::plan::scaled")]
        point: f32,
    },
    /// The pad and the plane under it, hanging clear of the jaw.
    Full,
    /// The whole hang gathered into one turning rope.
    Braided {
        /// How tightly the rope turns, `0` a loose rope and `1` a hard twist.
        #[serde(with = "crate::plan::scaled")]
        twist: f32,
    },
    /// One closed mass over the patch, hanging from the chin (#349).
    Sculpted {
        /// How far the mass hangs, `0` a short boxed beard and `1` a long spade.
        #[serde(with = "crate::plan::scaled")]
        length: f32,
    },
}

impl ChinStyle {
    /// Every name this build writes, in declaration order.
    ///
    /// What a reader checks a name against before it trusts one (#351): see
    /// [`crate::hair::HairRecord`]. `tests/lexicon.rs` holds this list to the
    /// lexicon's knownValues.
    pub const NAMES: &'static [&'static str] = &["none", "goatee", "full", "braided", "sculpted"];
}

impl Style for ChinStyle {
    fn grows(&self) -> bool {
        !matches!(self, Self::None)
    }

    fn sanitize(&mut self) {
        match self {
            Self::None | Self::Full => {}
            Self::Goatee { point } => *point = scaled::quantize(point.clamp(0.0, 1.0)),
            Self::Braided { twist } => *twist = scaled::quantize(twist.clamp(0.0, 1.0)),
            Self::Sculpted { length } => *length = scaled::quantize(length.clamp(0.0, 1.0)),
        }
    }

    fn paint_floor(&self) -> Option<f32> {
        match self {
            Self::Sculpted { .. } => Some(SCULPTED_PAINT),
            // Skin between the locks of a full beard is never clean.
            Self::Full | Self::Braided { .. } => Some(0.5),
            _ => None,
        }
    }
}
