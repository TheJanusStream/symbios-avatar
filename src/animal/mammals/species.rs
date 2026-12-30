//! The species of the wild mammals.

use super::super::coat::Hair;
use super::super::parts::{Foot, Nose};
use super::super::species::{Born, Family, LION, LIONESS, RED_DEER, Species};
use super::{coats, fabled, large, small};
use crate::extras::Slider;
use crate::plan::Pupil;

/// The nearly black eyes of the small ones.
const BLACK: [[f32; 3]; 2] = [[0.13, 0.075, 0.045], [0.075, 0.045, 0.030]];
/// Dark brown ones.
const DARK: [[f32; 3]; 2] = [[0.27, 0.15, 0.075], [0.16, 0.09, 0.045]];
/// A hare's.
const AMBER: [[f32; 3]; 2] = [[0.70, 0.45, 0.16], [0.48, 0.27, 0.08]];

/// The hare.
pub const HARE: Species = Species {
    name: "hare",
    family: Family::Hares,
    often: 1.0,
    page: &small::HARE,
    tall: 0.34,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Triangle,
    iris: AMBER,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.026,
        ruff: 0.034,
        belly: 0.034,
        tail: 0.040,
        legs: 0.010,
        face: 0.012,
        ears: 0.007,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::BROWN_HARE, coats::SNOW_HARE],
};

/// The rabbit.
pub const RABBIT: Species = Species {
    name: "rabbit",
    family: Family::Hares,
    often: 1.0,
    page: &small::RABBIT,
    tall: 0.27,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Triangle,
    iris: DARK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.034,
        ruff: 0.046,
        belly: 0.042,
        tail: 0.050,
        legs: 0.014,
        face: 0.016,
        ears: 0.009,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::WILD_RABBIT, coats::DUTCH_RABBIT, coats::WHITE_RABBIT],
};

/// The squirrel.
pub const SQUIRREL: Species = Species {
    name: "squirrel",
    family: Family::Rodents,
    often: 1.0,
    page: &small::SQUIRREL,
    tall: 0.28,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Triangle,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.022,
        ruff: 0.026,
        belly: 0.026,
        tail: 0.090,
        legs: 0.010,
        face: 0.012,
        ears: 0.012,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[
        coats::RED_SQUIRREL,
        coats::GREY_SQUIRREL,
        coats::BLACK_SQUIRREL,
    ],
};

/// The mouse, much larger than life.
pub const MOUSE: Species = Species {
    name: "mouse",
    family: Family::Rodents,
    often: 1.0,
    page: &small::MOUSE,
    tall: 0.24,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.026,
        ruff: 0.030,
        belly: 0.028,
        tail: 0.000,
        legs: 0.008,
        face: 0.012,
        ears: 0.002,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::WOOD_MOUSE, coats::GREY_MOUSE, coats::WHITE_MOUSE],
};

/// The beaver.
pub const BEAVER: Species = Species {
    name: "beaver",
    family: Family::Rodents,
    often: 1.0,
    page: &small::BEAVER,
    tall: 0.34,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Plate,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.038,
        ruff: 0.046,
        belly: 0.044,
        tail: 0.000,
        legs: 0.012,
        face: 0.020,
        ears: 0.010,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[
        Born::new("tail end", "paddle"),
        Born::new("tusks", "gnawing"),
        Born::new("whiskers", "fan"),
    ],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::BROWN_BEAVER, coats::BLACK_BEAVER],
};

/// The otter.
pub const OTTER: Species = Species {
    name: "otter",
    family: Family::Martens,
    often: 1.0,
    page: &small::OTTER,
    tall: 0.28,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Plate,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.020,
        ruff: 0.024,
        belly: 0.022,
        tail: 0.020,
        legs: 0.010,
        face: 0.012,
        ears: 0.006,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::RIVER_OTTER, coats::SILVER_OTTER],
};

/// The marten.
pub const MARTEN: Species = Species {
    name: "marten",
    family: Family::Martens,
    often: 1.0,
    page: &small::MARTEN,
    tall: 0.27,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.036,
        ruff: 0.046,
        belly: 0.044,
        tail: 0.080,
        legs: 0.016,
        face: 0.018,
        ears: 0.014,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::PINE_MARTEN, coats::SABLE],
};

/// The weasel.
pub const WEASEL: Species = Species {
    name: "weasel",
    family: Family::Martens,
    often: 1.0,
    page: &small::WEASEL,
    tall: 0.22,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.018,
        ruff: 0.020,
        belly: 0.020,
        tail: 0.030,
        legs: 0.008,
        face: 0.010,
        ears: 0.008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::WEASEL, coats::STOAT, coats::ERMINE],
};

/// The badger.
pub const BADGER: Species = Species {
    name: "badger",
    family: Family::Martens,
    often: 1.0,
    page: &small::BADGER,
    tall: 0.35,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.052,
        ruff: 0.050,
        belly: 0.050,
        tail: 0.055,
        legs: 0.014,
        face: 0.014,
        ears: 0.008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::GREY_BADGER, coats::RED_BADGER],
};

/// The raccoon.
pub const RACCOON: Species = Species {
    name: "raccoon",
    family: Family::Raccoons,
    often: 1.0,
    page: &small::RACCOON,
    tall: 0.35,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.052,
        ruff: 0.066,
        belly: 0.052,
        tail: 0.062,
        legs: 0.014,
        face: 0.028,
        ears: 0.014,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::GREY_RACCOON, coats::RED_RACCOON],
};

/// The hedgehog.
pub const HEDGEHOG: Species = Species {
    name: "hedgehog",
    family: Family::Hedgehogs,
    often: 1.0,
    page: &small::HEDGEHOG,
    tall: 0.24,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Button,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.018,
        ruff: 0.030,
        belly: 0.030,
        tail: 0.004,
        legs: 0.008,
        face: 0.016,
        ears: 0.006,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("quills", "hedgehog")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::BROWN_HEDGEHOG, coats::WHITE_HEDGEHOG],
};

/// The elephant, smaller than life.
pub const ELEPHANT: Species = Species {
    name: "elephant",
    family: Family::Elephants,
    often: 1.0,
    page: &large::ELEPHANT,
    tall: 1.75,
    foot: Foot::Round,
    fore: None,
    nose: Nose::Soft,
    iris: DARK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.0008,
        ruff: 0.0008,
        belly: 0.0008,
        tail: 0.0008,
        legs: 0.0008,
        face: 0.0008,
        ears: 0.0008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[
        Born::new("trunk", "long"),
        Born::new("tusks", "elephant"),
        Born::new("brush", "tuft"),
    ],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[
        coats::GREY_ELEPHANT,
        coats::RED_ELEPHANT,
        coats::WHITE_ELEPHANT,
    ],
};

/// The woolly mammoth.
pub const MAMMOTH: Species = Species {
    name: "mammoth",
    family: Family::Elephants,
    often: 0.7,
    page: &fabled::MAMMOTH,
    tall: 1.75,
    foot: Foot::Round,
    fore: None,
    nose: Nose::Soft,
    iris: DARK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.06,
        ruff: 0.08,
        belly: 0.13,
        tail: 0.03,
        legs: 0.05,
        face: 0.03,
        ears: 0.03,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[
        Born::new("trunk", "long"),
        Born::new("tusks", "mammoth"),
        Born::new("brush", "tuft"),
    ],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::RUSSET_MAMMOTH, coats::BLACK_MAMMOTH],
};

/// The rhinoceros.
pub const RHINOCEROS: Species = Species {
    name: "rhinoceros",
    family: Family::Rhinoceroses,
    often: 1.0,
    page: &large::RHINO,
    tall: 1.35,
    foot: Foot::Round,
    fore: None,
    nose: Nose::Soft,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.0008,
        ruff: 0.0008,
        belly: 0.0008,
        tail: 0.0008,
        legs: 0.0008,
        face: 0.0008,
        ears: 0.0008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("nose horn", "two"), Born::new("brush", "tuft")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::GREY_RHINO, coats::BROWN_RHINO],
};

/// The hippopotamus.
pub const HIPPOPOTAMUS: Species = Species {
    name: "hippopotamus",
    family: Family::Hippopotamuses,
    often: 1.0,
    page: &large::HIPPO,
    tall: 1.15,
    foot: Foot::Round,
    fore: None,
    nose: Nose::Soft,
    iris: BLACK,
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.0008,
        ruff: 0.0008,
        belly: 0.0008,
        tail: 0.0008,
        legs: 0.0008,
        face: 0.0008,
        ears: 0.0008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::SLATE_HIPPO, coats::ROSE_HIPPO],
};

/// The camel with one hump.
pub const CAMEL: Species = Species {
    name: "camel",
    family: Family::Camels,
    often: 1.0,
    page: &large::CAMEL,
    tall: 1.60,
    foot: Foot::Pad,
    fore: None,
    nose: Nose::Soft,
    iris: BLACK,
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.012,
        ruff: 0.026,
        belly: 0.016,
        tail: 0.014,
        legs: 0.008,
        face: 0.012,
        ears: 0.01,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("brush", "tuft")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::SAND_CAMEL, coats::WHITE_CAMEL, coats::BROWN_CAMEL],
};

/// The llama.
pub const LLAMA: Species = Species {
    name: "llama",
    family: Family::Camels,
    often: 1.0,
    page: &large::LLAMA,
    tall: 1.10,
    foot: Foot::Pad,
    fore: None,
    nose: Nose::Soft,
    iris: BLACK,
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.06,
        ruff: 0.066,
        belly: 0.06,
        tail: 0.05,
        legs: 0.018,
        face: 0.012,
        ears: 0.012,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::WHITE_LLAMA, coats::BROWN_LLAMA, coats::PIED_LLAMA],
};

/// The giraffe.
pub const GIRAFFE: Species = Species {
    name: "giraffe",
    family: Family::Giraffes,
    often: 1.0,
    page: &large::GIRAFFE,
    tall: 1.75,
    foot: Foot::Cloven,
    fore: None,
    nose: Nose::Soft,
    iris: BLACK,
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.006,
        ruff: 0.006,
        belly: 0.006,
        tail: 0.006,
        legs: 0.004,
        face: 0.004,
        ears: 0.005,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[GIRAFFE_HORNS, GIRAFFE_MANE, Born::new("brush", "tuft")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::CHESTNUT_GIRAFFE, coats::DARK_GIRAFFE],
};

/// Its mane is no more than a brush.
const GIRAFFE_MANE: Born = Born {
    sliders: &[(Slider::Length, -1.0)],
    ..Born::new("mane", "standing")
};

/// What stands on a giraffe's brow: bone under skin, dark at the ends.
const GIRAFFE_HORNS: Born = Born {
    kind: "horns",
    style: "stubs",
    sliders: &[],
    colours: Some([[0.62, 0.42, 0.24], [0.13, 0.09, 0.07]]),
};

/// The moose.
pub const MOOSE: Species = Species {
    name: "moose",
    family: Family::Deer,
    often: 1.0,
    page: &large::MOOSE,
    tall: 1.65,
    foot: Foot::Cloven,
    fore: None,
    nose: Nose::Soft,
    iris: BLACK,
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.026,
        ruff: 0.046,
        belly: 0.034,
        tail: 0.02,
        legs: 0.008,
        face: 0.01,
        ears: 0.012,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[Born::new("antlers", "moose")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::BROWN_MOOSE, coats::WHITE_MOOSE],
};

/// The bison.
pub const BISON: Species = Species {
    name: "bison",
    family: Family::Cattle,
    often: 1.0,
    page: &large::BISON,
    tall: 1.50,
    foot: Foot::Cloven,
    fore: None,
    nose: Nose::Wet,
    iris: BLACK,
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.018,
        ruff: 0.095,
        belly: 0.06,
        tail: 0.014,
        legs: 0.03,
        face: 0.055,
        ears: 0.03,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[BISON_HORNS, Born::new("brush", "tuft")],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::BROWN_BISON, coats::WHITE_BISON],
};

/// A bison's: short, black and turned up.
const BISON_HORNS: Born = Born {
    kind: "horns",
    style: "bull",
    sliders: &[(Slider::Size, -0.6)],
    colours: Some([[0.17, 0.14, 0.12], [0.07, 0.06, 0.055]]),
};

/// The sabre-toothed cat.
pub const SABRE_TOOTH: Species = Species {
    name: "sabre-toothed cat",
    often: 0.7,
    page: &fabled::SABRE_TOOTH,
    tall: 1.10,
    hair: Hair {
        body: 0.010,
        ruff: 0.024,
        belly: 0.014,
        tail: 0.012,
        legs: 0.010,
        face: 0.008,
        ears: 0.008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    born: &[Born::new("tusks", "sabre"), Born::new("whiskers", "fan")],
    coats: &[coats::SABRE_TOOTH],
    ..LIONESS
};

/// The manticore: a lion with a scorpion's sting and a bat's wings.
pub const MANTICORE: Species = Species {
    name: "manticore",
    often: 0.5,
    page: &fabled::MANTICORE,
    iris: [[0.95, 0.66, 0.12], [0.80, 0.30, 0.05]],
    born: &[
        Born::new("tail end", "sting"),
        Born::new("wings", "bat"),
        Born::new("whiskers", "fan"),
    ],
    coats: &[coats::MANTICORE],
    ..LION
};

/// The jackalope: a hare with a buck's antlers.
pub const JACKALOPE: Species = Species {
    name: "jackalope",
    often: 0.5,
    born: &[SMALL_ANTLERS, Born::new("whiskers", "fan")],
    ..HARE
};

/// The wolpertinger: a hare with antlers and wings.
pub const WOLPERTINGER: Species = Species {
    name: "wolpertinger",
    often: 0.5,
    born: &[
        SMALL_ANTLERS,
        // Off the nape, which a hare carries low between its shoulders.
        Born {
            kind: "wings",
            style: "hawk",
            sliders: &[(Slider::Lean, -1.0)],
            colours: None,
        },
        Born::new("whiskers", "fan"),
    ],
    ..HARE
};

/// The antlers of an animal that has to carry its ears as well.
const SMALL_ANTLERS: Born = Born {
    kind: "antlers",
    style: "buck",
    sliders: &[],
    colours: None,
};

/// The qilin: a deer in scales, with a lion's mane of hair and a stag's
/// antlers.
pub const QILIN: Species = Species {
    name: "qilin",
    often: 0.5,
    page: &fabled::QILIN,
    tall: 1.30,
    iris: [[0.95, 0.76, 0.26], [0.74, 0.44, 0.08]],
    hair: Hair {
        body: 0.004,
        ruff: 0.004,
        belly: 0.006,
        tail: 0.010,
        legs: 0.004,
        face: 0.004,
        ears: 0.008,
        mane: 0.0,
        plumes: 4.0,
        scaled: 0.0,
    },
    born: &[
        Born::new("antlers", "stag"),
        QILIN_MANE,
        Born {
            kind: "brush",
            ..QILIN_MANE_FLOWING
        },
    ],
    coats: &[coats::JADE_QILIN, coats::CRIMSON_QILIN],
    ..RED_DEER
};

/// Its mane and the hair of its tail: like flames.
const QILIN_MANE: Born = Born {
    kind: "mane",
    style: "standing",
    sliders: &[(Slider::Length, 0.6)],
    colours: Some([[0.90, 0.42, 0.08], [1.0, 0.72, 0.24]]),
};
const QILIN_MANE_FLOWING: Born = Born {
    style: "flowing",
    sliders: &[],
    ..QILIN_MANE
};
