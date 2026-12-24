//! The styles of the hair of the head, drawn by `human::hair::cuts`.

use serde::{Deserialize, Serialize};

use super::Style;
use crate::plan::scaled;

/// The base styles of the hair of the head.
///
/// Each variant carries the one axis that is its own; the four every style
/// shares - length, thickness, density, how far it hangs - are
/// [`Cut`](super::Cut)'s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum ScalpStyle {
    /// Nothing is grown here: the scalp is painted, or bare.
    #[default]
    None,
    /// Short hair combed forward from the crown, from a buzz to a mop.
    Crop,
    /// To about the jaw, parted at the side.
    Bob {
        /// What the front does: `0` swept aside to the temples, a little more a
        /// full fringe down to the brows, and `1` a short one well above them
        /// (#341).
        #[serde(with = "crate::plan::scaled")]
        fringe: f32,
    },
    /// Hair past the shoulders, in slow waves.
    Long {
        /// How much longer the back is than the sides, `0` even all round and
        /// `1` strongly back-weighted.
        #[serde(with = "crate::plan::scaled")]
        weight: f32,
    },
    /// Hair drawn back against the skull into a tail.
    TiedBack {
        /// Where the tail is gathered, `0` at the nape and `1` high on the crown.
        #[serde(with = "crate::plan::scaled")]
        tail: f32,
    },
    /// Curls that spring off the head and fall to the jaw.
    Curly {
        /// How tight the coil is, `0` a loose wave and `1` a tight curl.
        #[serde(with = "crate::plan::scaled")]
        curl: f32,
    },
    /// One smooth fall from the crown to an even edge all round, as if cut
    /// under a bowl.
    Cap {
        /// How high the edge sits in front, `0` at the eyes and `1` high on the
        /// forehead.
        #[serde(with = "crate::plan::scaled")]
        fringe: f32,
    },
    /// Combed straight back off the forehead.
    SlickBack {
        /// How much the front rises over the forehead, `0` combed flat and `1` a
        /// full pompadour.
        #[serde(with = "crate::plan::scaled")]
        volume: f32,
    },
    /// Parted down the middle, falling smooth and turning out at the ends.
    Bell {
        /// How far it falls, `0` to the chin and `1` to the shoulders.
        #[serde(with = "crate::plan::scaled")]
        length: f32,
    },
    /// Combed back into a bun.
    Bun {
        /// Where the bun sits, `0` low on the nape and `1` high on the crown.
        #[serde(with = "crate::plan::scaled")]
        height: f32,
    },
    /// A crest down the middle of a head shaved at the sides, which are painted
    /// as stubble whatever the record's own paint asks for (#347).
    Crest {
        /// How tall the crest is, `0` a low ridge and `1` a full crest.
        #[serde(with = "crate::plan::scaled")]
        height: f32,
    },
    /// One great round cloud of tight coils.
    Afro {
        /// How far the mass stands off the head, `0` close-cropped coils and `1`
        /// a full crown.
        #[serde(with = "crate::plan::scaled")]
        size: f32,
    },
    /// Rows plaited close to the scalp from the hairline back, their ends
    /// hanging at the nape.
    Braids {
        /// How many rows, `0` few broad ones and `1` many narrow ones.
        #[serde(with = "crate::plan::scaled")]
        rows: f32,
    },
    /// Loose to the shoulder, one side thrown over the forehead and the other
    /// tucked behind the ear.
    Tucked,
    /// Middling long tufts out of a whorl, over forehead, ears and neck.
    Tousled,
    /// Short back and sides, the top thrown over from a parting.
    SidePart,
    /// Ropes from a parting to the shoulders.
    Locs,
    /// Short and soft, longest across the forehead.
    Pixie,
    /// Shaved round the sides, the top long and combed back.
    Undercut,
    /// Short tight coils, close to the head.
    Coily,
    /// Long and straight under a full fringe.
    Fringe,
    /// Combed up into a knot on the crown.
    TopKnot,
}

impl ScalpStyle {
    /// Every name this build writes, in declaration order.
    ///
    /// What a reader checks a name against before it trusts one (#351): see
    /// [`crate::hair::HairRecord`]. `tests/lexicon.rs` holds this list to the
    /// lexicon's knownValues.
    pub const NAMES: &'static [&'static str] = &[
        "none",
        "crop",
        "bob",
        "long",
        "tied_back",
        "curly",
        "cap",
        "slick_back",
        "bell",
        "bun",
        "crest",
        "afro",
        "braids",
        "tucked",
        "tousled",
        "side_part",
        "locs",
        "pixie",
        "undercut",
        "coily",
        "fringe",
        "top_knot",
    ];
}

impl Style for ScalpStyle {
    fn grows(&self) -> bool {
        !matches!(self, Self::None)
    }

    fn sanitize(&mut self) {
        match self {
            Self::None
            | Self::Crop
            | Self::Tucked
            | Self::Tousled
            | Self::SidePart
            | Self::Locs
            | Self::Pixie
            | Self::Undercut
            | Self::Coily
            | Self::Fringe
            | Self::TopKnot => {}
            Self::Bob { fringe } => *fringe = scaled::quantize(fringe.clamp(0.0, 1.0)),
            Self::Long { weight } => *weight = scaled::quantize(weight.clamp(0.0, 1.0)),
            Self::TiedBack { tail } => *tail = scaled::quantize(tail.clamp(0.0, 1.0)),
            Self::Curly { curl } => *curl = scaled::quantize(curl.clamp(0.0, 1.0)),
            Self::Cap { fringe } => *fringe = scaled::quantize(fringe.clamp(0.0, 1.0)),
            Self::SlickBack { volume } => *volume = scaled::quantize(volume.clamp(0.0, 1.0)),
            Self::Bell { length } => *length = scaled::quantize(length.clamp(0.0, 1.0)),
            Self::Bun { height } | Self::Crest { height } => {
                *height = scaled::quantize(height.clamp(0.0, 1.0));
            }
            Self::Afro { size } => *size = scaled::quantize(size.clamp(0.0, 1.0)),
            Self::Braids { rows } => *rows = scaled::quantize(rows.clamp(0.0, 1.0)),
        }
    }

    fn paint_floor(&self) -> Option<f32> {
        match self {
            // The locks of these end over a painted scalp.
            Self::Tucked
            | Self::Tousled
            | Self::SidePart
            | Self::Locs
            | Self::Pixie
            | Self::Undercut
            | Self::Coily
            | Self::Fringe
            | Self::TopKnot => Some(0.85),
            Self::Crest { .. } => Some(SHAVED),
            _ => None,
        }
    }
}

/// How dense the paint is on a crest's shaved sides: stubble rather than a
/// shave.
///
/// Provenance: **tuned by render**.
const SHAVED: f32 = 0.66;
