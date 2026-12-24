//! The eyebrows' styles, drawn by `human::paint`.

use serde::{Deserialize, Serialize};

use super::{SCULPTED_PAINT, Style};

/// The base styles of the eyebrows.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum BrowStyle {
    /// The brow is only as dark as the record's own paint makes it, or bare.
    #[default]
    None,
    /// A tapered stroke following the ridge, thinning to the tail.
    Natural,
    /// A fuller, blunter one, whose tail keeps most of its width.
    Thick,
    /// A solid wedge along the ridge (#349), painted to full density.
    Sculpted,
}

impl BrowStyle {
    /// Every name this build writes, in declaration order.
    ///
    /// What a reader checks a name against before it trusts one (#351): see
    /// [`crate::hair::HairRecord`]. `tests/lexicon.rs` holds this list to the
    /// lexicon's knownValues.
    pub const NAMES: &'static [&'static str] = &["none", "natural", "thick", "sculpted"];
}

impl Style for BrowStyle {
    fn grows(&self) -> bool {
        !matches!(self, Self::None)
    }

    fn paint_floor(&self) -> Option<f32> {
        matches!(self, Self::Sculpted).then_some(SCULPTED_PAINT)
    }
}
