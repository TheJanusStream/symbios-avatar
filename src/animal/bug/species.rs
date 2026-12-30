//! The insects, the spiders and the scorpion.
//!
//! All far larger than life: between a cat and a horse, like everybody here.

use super::super::coat::Hair;
use super::super::parts::{Foot, Nose};
use super::super::species::{Family, Species};
use super::{Bug, Shell, coats, kinds};
use crate::plan::Pupil;

const BARE: Hair = Hair {
    body: 0.0,
    ruff: 0.0,
    belly: 0.0,
    tail: 0.0,
    legs: 0.0,
    face: 0.0,
    ears: 0.0,
    mane: 0.0,
    plumes: 0.0,
    scaled: 0.0,
};

/// A polished shell.
const POLISHED: Shell = Shell {
    rough: 0.16,
    rings: 6.0,
    ribs: 0.0,
    pits: 0.0,
    hair: [0.0; 4],
    gauze: [[0.74, 0.66, 0.50], [0.34, 0.24, 0.13]],
    pupils: false,
};

/// The seven-spotted ladybird, and what the others are but for what they say.
pub const LADYBIRD: Species = Species {
    name: "ladybird",
    family: Family::Beetles,
    often: 1.0,
    page: &super::super::kinds::WOLF,
    tall: 0.62,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Triangle,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    pupil: Pupil::Round,
    hair: BARE,
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    scaled: None,
    bug: Some(&Bug {
        page: kinds::LADYBIRD,
        shell: POLISHED,
    }),
    coats: &[coats::SEVEN_SPOTS, coats::LEMON, coats::TWO_SPOTS],
};

/// A stag beetle.
pub const STAG: Species = Species {
    name: "stag beetle",
    family: Family::Beetles,
    tall: 0.52,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::STAG,
        shell: Shell {
            rough: 0.24,
            pits: 0.022,
            ..POLISHED
        },
    }),
    coats: &[coats::CHESTNUT, coats::GOLDEN_STAG, coats::BLUE_STAG],
    ..LADYBIRD
};

/// A rhinoceros beetle.
pub const RHINO: Species = Species {
    name: "rhinoceros beetle",
    family: Family::Beetles,
    tall: 0.74,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::RHINO,
        shell: Shell {
            rough: 0.18,
            ..POLISHED
        },
    }),
    coats: &[coats::MAHOGANY, coats::HERCULES],
    ..LADYBIRD
};

/// A scarab.
pub const SCARAB: Species = Species {
    name: "scarab",
    family: Family::Beetles,
    tall: 0.58,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::SCARAB,
        shell: Shell {
            rough: 0.22,
            ribs: 6.0,
            ..POLISHED
        },
    }),
    coats: &[coats::EMERALD, coats::LAPIS, coats::JET],
    ..LADYBIRD
};

/// A bumblebee.
pub const BUMBLEBEE: Species = Species {
    name: "bumblebee",
    family: Family::Bees,
    tall: 0.72,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::BUMBLEBEE,
        shell: Shell {
            rough: 0.45,
            rings: 5.0,
            hair: [0.075, 0.085, 0.045, 0.016],
            gauze: [[0.62, 0.62, 0.60], [0.22, 0.17, 0.13]],
            ..POLISHED
        },
    }),
    coats: &[coats::WHITE_TAIL, coats::CARDER],
    ..LADYBIRD
};

/// A honeybee.
pub const HONEYBEE: Species = Species {
    name: "honeybee",
    family: Family::Bees,
    tall: 0.66,
    iris: [[0.022, 0.014, 0.012], [0.12, 0.08, 0.07]],
    bug: Some(&Bug {
        page: kinds::HONEYBEE,
        shell: Shell {
            rough: 0.32,
            rings: 6.0,
            hair: [0.0, 0.050, 0.026, 0.0],
            gauze: [[0.72, 0.72, 0.68], [0.36, 0.26, 0.15]],
            ..POLISHED
        },
    }),
    coats: &[coats::HONEY, coats::HEATHER_BEE],
    ..LADYBIRD
};

/// A wasp.
pub const WASP: Species = Species {
    name: "wasp",
    family: Family::Bees,
    tall: 0.66,
    iris: [[0.03, 0.022, 0.012], [0.14, 0.11, 0.06]],
    bug: Some(&Bug {
        page: kinds::WASP,
        shell: Shell {
            rough: 0.22,
            rings: 6.0,
            gauze: [[0.76, 0.62, 0.36], [0.46, 0.28, 0.10]],
            ..POLISHED
        },
    }),
    coats: &[coats::YELLOW_JACKET, coats::HORNET, coats::STEEL_WASP],
    ..LADYBIRD
};

/// An ant.
pub const ANT: Species = Species {
    name: "ant",
    family: Family::Bees,
    tall: 0.56,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::ANT,
        shell: Shell {
            rough: 0.28,
            rings: 8.0,
            ..POLISHED
        },
    }),
    coats: &[coats::WOOD_ANT, coats::GARDEN_ANT, coats::AMBER_ANT],
    ..LADYBIRD
};

/// A praying mantis.
pub const MANTIS: Species = Species {
    name: "praying mantis",
    family: Family::Mantises,
    tall: 1.1,
    iris: [[0.10, 0.24, 0.06], [0.42, 0.62, 0.22]],
    bug: Some(&Bug {
        page: kinds::MANTIS,
        shell: Shell {
            rough: 0.46,
            rings: 8.0,
            gauze: [[0.72, 0.80, 0.60], [0.36, 0.48, 0.22]],
            pupils: true,
            ..POLISHED
        },
    }),
    coats: &[coats::LEAF_GREEN, coats::DRY_LEAF, coats::ORCHID],
    ..LADYBIRD
};

/// A grasshopper.
pub const GRASSHOPPER: Species = Species {
    name: "grasshopper",
    family: Family::Grasshoppers,
    tall: 0.66,
    iris: [[0.16, 0.08, 0.05], [0.42, 0.24, 0.14]],
    bug: Some(&Bug {
        page: kinds::GRASSHOPPER,
        shell: Shell {
            rough: 0.44,
            rings: 9.0,
            gauze: [[0.70, 0.78, 0.74], [0.34, 0.38, 0.26]],
            pupils: true,
            ..POLISHED
        },
    }),
    coats: &[coats::MEADOW, coats::LOCUST, coats::RAINBOW],
    ..LADYBIRD
};

/// A butterfly.
pub const BUTTERFLY: Species = Species {
    name: "butterfly",
    family: Family::Butterflies,
    tall: 0.62,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::BUTTERFLY,
        shell: Shell {
            rough: 0.6,
            rings: 8.0,
            hair: [0.012, 0.022, 0.012, 0.0],
            ..POLISHED
        },
    }),
    coats: &[
        coats::MONARCH,
        coats::MORPHO,
        coats::PEACOCK_EYES,
        coats::BRIMSTONE,
    ],
    ..LADYBIRD
};

/// A moth.
pub const MOTH: Species = Species {
    name: "moth",
    family: Family::Butterflies,
    tall: 0.6,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::MOTH,
        shell: Shell {
            rough: 0.7,
            rings: 6.0,
            hair: [0.036, 0.055, 0.032, 0.020],
            ..POLISHED
        },
    }),
    coats: &[coats::MOON, coats::EMPEROR, coats::TIGER_MOTH],
    ..LADYBIRD
};

/// A dragonfly.
pub const DRAGONFLY: Species = Species {
    name: "dragonfly",
    family: Family::Dragonflies,
    tall: 0.7,
    iris: [[0.03, 0.10, 0.10], [0.22, 0.56, 0.48]],
    bug: Some(&Bug {
        page: kinds::DRAGONFLY,
        shell: Shell {
            rough: 0.28,
            rings: 9.0,
            gauze: [[0.74, 0.84, 0.90], [0.13, 0.15, 0.17]],
            pupils: true,
            ..POLISHED
        },
    }),
    coats: &[
        coats::BLUE_EMPEROR,
        coats::RED_DARTER,
        coats::EMERALD_DAMSEL,
    ],
    ..LADYBIRD
};

/// A jumping spider.
pub const JUMPER: Species = Species {
    name: "jumping spider",
    family: Family::Spiders,
    tall: 0.6,
    iris: [[0.012, 0.014, 0.016], [0.10, 0.16, 0.14]],
    bug: Some(&Bug {
        page: kinds::JUMPER,
        shell: Shell {
            rough: 0.5,
            rings: 0.0,
            hair: [0.045, 0.034, 0.030, 0.034],
            ..POLISHED
        },
    }),
    coats: &[coats::BOLD, coats::ZEBRA_JUMPER, coats::PEACOCK_SPIDER],
    ..LADYBIRD
};

/// A tarantula.
pub const TARANTULA: Species = Species {
    name: "tarantula",
    family: Family::Spiders,
    tall: 0.56,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::TARANTULA,
        shell: Shell {
            rough: 0.6,
            rings: 0.0,
            hair: [0.080, 0.034, 0.030, 0.060],
            ..POLISHED
        },
    }),
    coats: &[coats::RED_KNEE, coats::COBALT, coats::PINK_TOE],
    ..LADYBIRD
};

/// A garden spider.
pub const GARDEN: Species = Species {
    name: "garden spider",
    family: Family::Spiders,
    tall: 0.66,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::GARDEN,
        shell: Shell {
            rough: 0.55,
            rings: 0.0,
            hair: [0.016, 0.020, 0.012, 0.014],
            ..POLISHED
        },
    }),
    coats: &[coats::CROSS, coats::WASP_SPIDER, coats::CUCUMBER],
    ..LADYBIRD
};

/// A black widow.
pub const WIDOW: Species = Species {
    name: "black widow",
    family: Family::Spiders,
    tall: 0.66,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::WIDOW,
        shell: Shell {
            rough: 0.1,
            rings: 0.0,
            ..POLISHED
        },
    }),
    coats: &[coats::HOURGLASS, coats::REDBACK, coats::FALSE_WIDOW],
    ..LADYBIRD
};

/// A scorpion.
pub const SCORPION: Species = Species {
    name: "scorpion",
    family: Family::Scorpions,
    tall: 0.42,
    iris: [[0.02, 0.02, 0.025], [0.09, 0.09, 0.11]],
    bug: Some(&Bug {
        page: kinds::SCORPION,
        shell: Shell {
            rough: 0.3,
            rings: 7.0,
            pits: 0.03,
            ..POLISHED
        },
    }),
    coats: &[coats::EMPEROR_SCORPION, coats::DESERT, coats::MOONLIT],
    ..LADYBIRD
};
