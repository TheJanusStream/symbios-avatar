//! The species: for each its page, its feet, its eyes and its coats.

use super::coat::{Coat, Hair};
use super::coats;
use super::kinds;
use super::page::Page;
use super::parts::{Foot, Nose};
use crate::plan::Pupil;

/// What kind of animal a species is. Two species cross only inside a family:
/// their pages say the same things in the same places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Wolves, foxes and house dogs: the Canidae.
    Dogs,
    /// House cats and the great cats: the Felidae.
    Cats,
    /// The bears: the Ursidae.
    Bears,
    /// Horses, donkeys and zebras: the Equidae.
    Horses,
    /// The deer: the Cervidae.
    Deer,
}

impl Family {
    /// The families that have a species, in the order of [`ALL`].
    #[must_use]
    pub fn all() -> Vec<Self> {
        let mut all = Vec::new();
        for species in &ALL {
            if !all.contains(&species.family) {
                all.push(species.family);
            }
        }
        all
    }

    /// Its name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Dogs => "dogs",
            Self::Cats => "cats",
            Self::Bears => "bears",
            Self::Horses => "horses",
            Self::Deer => "deer",
        }
    }

    /// Its species, the real ones first.
    pub fn species(self) -> impl Iterator<Item = &'static Species> {
        ALL.iter().filter(move |species| species.family == self)
    }
}

/// A species.
#[derive(Clone, Copy, Debug)]
pub struct Species {
    /// Its name, which a record keeps: it never changes again.
    pub name: &'static str,
    /// What kind of animal it is.
    pub family: Family,
    /// How often a roll draws it against the others of its family.
    pub often: f32,
    /// Its measures.
    pub page: &'static Page,
    /// Its height at the withers, in metres.
    pub tall: f32,
    /// What it stands on.
    pub foot: Foot,
    /// What its nose is.
    pub nose: Nose,
    /// Its iris at the pupil and at its edge, in sRGB.
    pub iris: [[f32; 3]; 2],
    /// Its pupil.
    pub pupil: Pupil,
    /// How long its hair is.
    pub hair: Hair,
    /// How many heads it has.
    pub heads: u8,
    /// How many tails it has.
    pub tails: u8,
    /// What it may wear, the commonest first.
    pub coats: &'static [Coat],
}

/// The grey wolf.
pub const GREY_WOLF: Species = Species {
    name: "wolf",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::WOLF,
    tall: 0.80,
    foot: Foot::Paw,
    nose: Nose::Button,
    iris: [[0.66, 0.47, 0.18], [0.46, 0.29, 0.10]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.034,
        ruff: 0.062,
        belly: 0.040,
        tail: 0.050,
        legs: 0.010,
        face: 0.016,
        ears: 0.010,
    },
    heads: 1,
    tails: 1,
    coats: &[
        coats::GREY_WOLF,
        coats::BLACK_WOLF,
        coats::WHITE_WOLF,
        coats::BROWN_WOLF,
        coats::HUSKY,
    ],
};

/// The red fox.
pub const RED_FOX: Species = Species {
    name: "fox",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::FOX,
    tall: 0.38,
    foot: Foot::Paw,
    nose: Nose::Button,
    iris: [[0.66, 0.42, 0.12], [0.44, 0.24, 0.07]],
    pupil: Pupil::Slit,
    hair: Hair {
        body: 0.036,
        ruff: 0.062,
        belly: 0.045,
        tail: 0.080,
        legs: 0.012,
        face: 0.018,
        ears: 0.012,
    },
    heads: 1,
    tails: 1,
    coats: &[
        coats::RED_FOX,
        coats::SILVER_FOX,
        coats::ARCTIC_FOX,
        coats::SPIRIT_FOX,
    ],
};

/// The retriever.
pub const RETRIEVER: Species = Species {
    name: "retriever",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::RETRIEVER,
    tall: 0.58,
    foot: Foot::Paw,
    nose: Nose::Button,
    iris: [[0.34, 0.20, 0.09], [0.22, 0.12, 0.05]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.034,
        ruff: 0.040,
        belly: 0.070,
        tail: 0.075,
        legs: 0.012,
        face: 0.009,
        ears: 0.020,
    },
    heads: 1,
    tails: 1,
    coats: &[
        coats::GOLDEN,
        coats::CREAM,
        coats::BLACK,
        coats::CHOCOLATE,
        coats::SPOTTED,
        coats::PATCHED,
        coats::EMBER,
    ],
};

/// The corgi.
pub const CORGI: Species = Species {
    name: "corgi",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::CORGI,
    tall: 0.30,
    foot: Foot::Paw,
    nose: Nose::Button,
    iris: [[0.32, 0.18, 0.08], [0.20, 0.11, 0.05]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.060,
        ruff: 0.070,
        belly: 0.070,
        tail: 0.090,
        legs: 0.018,
        face: 0.018,
        ears: 0.018,
    },
    heads: 1,
    tails: 1,
    coats: &[
        coats::RED_AND_WHITE,
        coats::TRICOLOUR,
        coats::MERLE,
        coats::PATCHED,
    ],
};

/// The fox with nine tails of the stories of East Asia.
pub const NINE_TAILS: Species = Species {
    name: "nine-tailed fox",
    often: 0.5,
    tall: 0.62,
    iris: [[0.86, 0.60, 0.16], [0.72, 0.30, 0.06]],
    tails: 9,
    coats: &[
        coats::SPIRIT_FOX,
        coats::RED_FOX,
        coats::SILVER_FOX,
        coats::ARCTIC_FOX,
    ],
    ..RED_FOX
};

/// The hound with three heads that guards the gate of the underworld.
pub const THREE_HEADS: Species = Species {
    name: "three-headed hound",
    family: Family::Dogs,
    often: 0.5,
    page: &kinds::HOUND,
    tall: 0.95,
    foot: Foot::Paw,
    nose: Nose::Button,
    iris: [[0.95, 0.52, 0.12], [0.78, 0.20, 0.04]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.014,
        ruff: 0.030,
        belly: 0.014,
        tail: 0.014,
        legs: 0.006,
        face: 0.005,
        ears: 0.005,
    },
    heads: 3,
    tails: 1,
    coats: &[
        coats::EMBER,
        coats::BLACK,
        coats::BLACK_WOLF,
        coats::CHOCOLATE,
    ],
};

/// Every species there is.
pub static ALL: [Species; 6] = [
    GREY_WOLF,
    RED_FOX,
    RETRIEVER,
    CORGI,
    NINE_TAILS,
    THREE_HEADS,
];

/// The species of a name.
#[must_use]
pub fn named(name: &str) -> Option<&'static Species> {
    ALL.iter().find(|species| species.name == name)
}

const SHORT: Hair = Hair {
    body: 0.010,
    ruff: 0.012,
    belly: 0.012,
    tail: 0.014,
    legs: 0.005,
    face: 0.004,
    ears: 0.004,
};

macro_rules! plain {
    ($name:literal, $family:ident, $page:ident, $tall:literal, $foot:ident, $nose:ident, $iris:expr, $pupil:ident, $coat:ident) => {
        Species {
            name: $name,
            family: Family::$family,
            often: 1.0,
            page: &kinds::$page,
            tall: $tall,
            foot: Foot::$foot,
            nose: Nose::$nose,
            iris: $iris,
            pupil: Pupil::$pupil,
            hair: SHORT,
            heads: 1,
            tails: 1,
            coats: &[coats::$coat],
        }
    };
}

/// Species whose faces are still to be mended: nothing asks for them yet but
/// the drawing tool.
#[doc(hidden)]
pub static DRAFTS: [Species; 5] = [
    plain!(
        "lioness",
        Cats,
        LIONESS,
        1.05,
        Paw,
        Triangle,
        [[0.80, 0.62, 0.28], [0.62, 0.44, 0.18]],
        Round,
        GREY_WOLF
    ),
    plain!(
        "house cat",
        Cats,
        HOUSE_CAT,
        0.26,
        Paw,
        Triangle,
        [[0.62, 0.68, 0.30], [0.44, 0.54, 0.20]],
        Slit,
        GREY_WOLF
    ),
    plain!(
        "bear",
        Bears,
        BROWN_BEAR,
        1.05,
        Paw,
        Plate,
        [[0.34, 0.22, 0.12], [0.24, 0.15, 0.09]],
        Round,
        GREY_WOLF
    ),
    plain!(
        "horse",
        Horses,
        HORSE,
        1.58,
        Hoof,
        Soft,
        [[0.24, 0.15, 0.09], [0.18, 0.11, 0.07]],
        Bar,
        GREY_WOLF
    ),
    plain!(
        "red deer",
        Deer,
        RED_DEER,
        1.20,
        Cloven,
        Wet,
        [[0.26, 0.17, 0.10], [0.18, 0.11, 0.07]],
        Bar,
        GREY_WOLF
    ),
];
