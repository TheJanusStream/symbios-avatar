//! The species with scales, and the smooth salamanders with them.
//!
//! Their sizes are held between a cat and a horse, like everybody's here: a gecko
//! is far larger than life, a crocodile shorter than one.

use super::super::coat::Hair;
use super::super::parts::{Foot, Nose};
use super::super::species::{Born, Family, Species};
use super::coats;
use super::kinds;
use super::{Cells, Crest, Feeler, Frill, Scales, Scaly, Teeth, Toes};
use crate::extras::Slider;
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

/// Toes of a climber, long and thin.
const CLIMBER: Toes = Toes {
    many: [5, 5],
    long: 1.6,
    thick: 0.17,
    spread: 46.0,
    turned: 24.0,
    claw: 0.42,
    pad: 1.0,
    arch: 0.05,
    outer: 1.0,
};

/// A dragon's four.
const TALONS: Toes = Toes {
    many: [4, 4],
    long: 1.30,
    thick: 0.30,
    spread: 36.0,
    turned: 6.0,
    claw: 0.72,
    pad: 1.0,
    arch: 0.10,
    outer: 0.0,
};

/// What a monitor is beside its page, and the others of its kind but for what
/// they say themselves.
const LIZARD: Scaly = Scaly {
    tail: [1.0, 0.9],
    toes: CLIMBER,
    jowl: 0.6,
    ridge: 0.0,
    dewlap: 0.0,
    cheek: 0.0,
    brow: 0.0,
    crests: &[],
    frills: &[],
    feelers: &[],
    teeth: None,
    blade: 0.0,
    scales: Scales {
        cells: Cells::Beads,
        size: 0.030,
        back: 1.0,
        belly: 0.05,
        relief: 0.8,
        gloss: 0.40,
    },
    dino: None,
};

/// The Komodo dragon.
pub const KOMODO: Species = Species {
    name: "komodo dragon",
    family: Family::Lizards,
    often: 1.0,
    page: &kinds::MONITOR,
    tall: 0.46,
    foot: Foot::Paw,
    fore: None,
    nose: Nose::Triangle,
    iris: [[0.42, 0.27, 0.13], [0.22, 0.13, 0.07]],
    pupil: Pupil::Round,
    hair: BARE,
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    scaled: Some(&LIZARD),
    bug: None,
    coats: &[coats::KOMODO, coats::WATER_MONITOR],
};

/// The green iguana.
pub const IGUANA: Species = Species {
    name: "iguana",
    page: &kinds::IGUANA,
    tall: 0.40,
    iris: [[0.80, 0.50, 0.20], [0.50, 0.25, 0.10]],
    scaled: Some(&Scaly {
        tail: [1.1, 0.8],
        jowl: 1.0,
        dewlap: 0.42,
        cheek: 0.085,
        crests: &[Crest {
            round: 0.0,
            high: &[
                [0.30, 0.03],
                [1.00, 0.09],
                [1.60, 0.14],
                [2.20, 0.24],
                [2.72, 0.27],
                [2.98, 0.12],
            ],
            long: 0.30,
            apart: 0.95,
            thick: 0.45,
            lean: 34.0,
            sharp: 0.95,
        }],
        scales: Scales {
            cells: Cells::Keeled,
            size: 0.034,
            back: 1.0,
            belly: 0.05,
            relief: 0.7,
            gloss: 0.35,
        },
        ..LIZARD
    }),
    coats: &[coats::GREEN_IGUANA, coats::RED_IGUANA],
    ..KOMODO
};

/// The gecko.
pub const GECKO: Species = Species {
    name: "gecko",
    page: &kinds::GECKO,
    tall: 0.32,
    iris: [[0.86, 0.62, 0.30], [0.62, 0.36, 0.16]],
    pupil: Pupil::Slit,
    scaled: Some(&Scaly {
        tail: [1.0, 1.05],
        toes: Toes {
            long: 1.25,
            thick: 0.24,
            claw: 0.12,
            pad: 1.25,
            ..CLIMBER
        },
        jowl: 0.7,
        scales: Scales {
            cells: Cells::Beads,
            size: 0.040,
            back: 1.3,
            belly: 0.0,
            relief: 0.9,
            gloss: 0.30,
        },
        ..LIZARD
    }),
    coats: &[coats::LEOPARD_GECKO, coats::BANDED_GECKO, coats::TOKAY],
    ..KOMODO
};

/// The basilisk, which stands higher than any of them and wears a crown.
pub const BASILISK: Species = Species {
    name: "basilisk",
    often: 0.5,
    page: &kinds::BASILISK,
    tall: 0.62,
    iris: [[1.0, 0.80, 0.15], [0.90, 0.42, 0.05]],
    pupil: Pupil::Slit,
    scaled: Some(&Scaly {
        tail: [1.1, 0.8],
        toes: Toes {
            claw: 0.60,
            ..CLIMBER
        },
        jowl: 0.9,
        ridge: 0.8,
        dewlap: 0.16,
        brow: 0.8,
        crests: &[
            Crest {
                round: 0.0,
                high: &[
                    [0.45, 0.04],
                    [0.80, 0.16],
                    [1.00, 0.12],
                    [1.25, 0.30],
                    [1.65, 0.40],
                    [2.00, 0.24],
                    [2.40, 0.14],
                    [2.90, 0.10],
                ],
                long: 0.42,
                apart: 0.80,
                thick: 0.22,
                lean: 24.0,
                sharp: 0.55,
            },
            Crest {
                round: 0.0,
                high: &[[2.94, 0.16], [3.10, 0.30], [3.32, 0.22], [3.46, 0.08]],
                long: 0.32,
                apart: 0.90,
                thick: 0.5,
                lean: 14.0,
                sharp: 0.95,
            },
            Crest {
                round: 0.24,
                high: &[[2.92, 0.12], [3.06, 0.22], [3.26, 0.14], [3.36, 0.05]],
                long: 0.34,
                apart: 1.0,
                thick: 0.6,
                lean: 26.0,
                sharp: 0.95,
            },
        ],
        teeth: Some(Teeth {
            many: [2, 0],
            long: 0.10,
        }),
        scales: Scales {
            cells: Cells::Keeled,
            size: 0.044,
            back: 1.3,
            belly: 0.060,
            relief: 0.9,
            gloss: 0.50,
        },
        ..LIZARD
    }),
    coats: &[coats::KING_BASILISK, coats::ASH_BASILISK],
    ..KOMODO
};

/// The crocodile.
pub const CROCODILE: Species = Species {
    name: "crocodile",
    family: Family::Crocodiles,
    often: 1.0,
    page: &kinds::CROCODILE,
    tall: 0.50,
    iris: [[0.80, 0.68, 0.26], [0.46, 0.40, 0.14]],
    pupil: Pupil::Slit,
    scaled: Some(&Scaly {
        tail: [1.25, 0.62],
        toes: Toes {
            many: [5, 4],
            long: 1.2,
            thick: 0.20,
            spread: 42.0,
            turned: 24.0,
            claw: 0.30,
            pad: 1.0,
            arch: 0.03,
            outer: 0.4,
        },
        jowl: 0.5,
        ridge: 0.5,
        dewlap: 0.0,
        cheek: 0.0,
        brow: 0.8,
        crests: &[
            Crest {
                round: 0.06,
                high: &[[1.0, 0.055], [1.5, 0.045], [2.1, 0.045], [2.5, 0.03]],
                ..PLATE
            },
            Crest {
                round: 0.18,
                high: &[[1.0, 0.055], [1.5, 0.045], [2.1, 0.045], [2.5, 0.03]],
                ..PLATE
            },
            Crest {
                round: 0.31,
                high: &[[1.05, 0.04], [1.5, 0.04], [2.0, 0.03]],
                ..PLATE
            },
            // The two rows of the tail, which run into one.
            Crest {
                round: 0.13,
                high: &[[0.52, 0.09], [0.75, 0.10], [1.0, 0.06]],
                long: 1.25,
                lean: 30.0,
                sharp: 0.7,
                ..PLATE
            },
            Crest {
                round: 0.0,
                high: &[[0.03, 0.05], [0.25, 0.13], [0.52, 0.10]],
                long: 1.0,
                lean: 30.0,
                sharp: 0.7,
                ..PLATE
            },
        ],
        frills: &[],
        feelers: &[],
        teeth: Some(Teeth {
            many: [9, 8],
            long: 0.05,
        }),
        blade: 0.0,
        scales: Scales {
            cells: Cells::Plates,
            size: 0.085,
            back: 1.6,
            belly: 0.085,
            relief: 1.0,
            gloss: 0.42,
        },
        dino: None,
    }),
    coats: &[
        coats::NILE_CROCODILE,
        coats::MUD_CROCODILE,
        coats::WHITE_CROCODILE,
    ],
    ..KOMODO
};

/// The keeled plates of a crocodile's back.
const PLATE: Crest = Crest {
    round: 0.0,
    high: &[],
    long: 1.9,
    apart: 1.25,
    thick: 0.55,
    lean: 24.0,
    sharp: 0.55,
};

/// The tortoise.
pub const TORTOISE: Species = Species {
    name: "tortoise",
    family: Family::Tortoises,
    often: 1.0,
    page: &kinds::TORTOISE,
    tall: 0.60,
    iris: [[0.24, 0.16, 0.10], [0.12, 0.08, 0.05]],
    pupil: Pupil::Round,
    scaled: Some(&Scaly {
        tail: [1.0, 1.0],
        toes: Toes {
            many: [5, 4],
            long: 0.50,
            thick: 0.30,
            spread: 34.0,
            turned: 8.0,
            claw: 0.42,
            pad: 1.4,
            arch: 0.0,
            outer: 0.0,
        },
        jowl: 0.2,
        ridge: 0.0,
        dewlap: 0.0,
        cheek: 0.0,
        brow: 0.0,
        crests: &[],
        frills: &[],
        feelers: &[],
        teeth: None,
        blade: 0.0,
        scales: Scales {
            cells: Cells::Shell,
            size: 0.050,
            back: 1.0,
            belly: 0.0,
            relief: 1.0,
            gloss: 0.38,
        },
        dino: None,
    }),
    coats: &[coats::GIANT_TORTOISE, coats::LEOPARD_TORTOISE],
    ..KOMODO
};

const WET: Scales = Scales {
    cells: Cells::Smooth,
    size: 0.04,
    back: 1.0,
    belly: 0.0,
    relief: 0.3,
    gloss: 0.72,
};

/// The salamander.
pub const SALAMANDER: Species = Species {
    name: "salamander",
    family: Family::Salamanders,
    often: 1.0,
    page: &kinds::SALAMANDER,
    tall: 0.30,
    iris: [[0.08, 0.06, 0.05], [0.05, 0.04, 0.035]],
    pupil: Pupil::Round,
    scaled: Some(&Scaly {
        tail: [1.05, 0.95],
        toes: Toes {
            many: [4, 5],
            long: 0.95,
            thick: 0.26,
            spread: 44.0,
            turned: 22.0,
            claw: 0.0,
            pad: 1.0,
            arch: 0.0,
            outer: 0.0,
        },
        jowl: 0.6,
        scales: WET,
        ..LIZARD
    }),
    coats: &[coats::FIRE_SALAMANDER, coats::RED_SALAMANDER],
    ..KOMODO
};

/// The axolotl, which keeps its gills and the fin of its tail.
pub const AXOLOTL: Species = Species {
    name: "axolotl",
    tall: 0.30,
    scaled: Some(&Scaly {
        tail: [1.85, 0.55],
        toes: Toes {
            many: [4, 5],
            long: 1.05,
            thick: 0.20,
            spread: 46.0,
            turned: 22.0,
            claw: 0.0,
            pad: 0.9,
            arch: 0.0,
            outer: 0.0,
        },
        jowl: 0.9,
        frills: &[
            Frill { way: 2.93, ..GILLS },
            Frill {
                way: 2.86,
                round: [0.24, 0.52],
                high: [0.36, 0.42, 0.30],
                lean: 46.0,
                ..GILLS
            },
        ],
        scales: WET,
        ..LIZARD
    }),
    coats: &[coats::PALE_AXOLOTL, coats::WILD_AXOLOTL],
    ..SALAMANDER
};

const GILLS: Frill = Frill {
    way: 2.9,
    round: [0.20, 0.56],
    many: 3,
    high: [0.44, 0.52, 0.38],
    wide: 0.30,
    lean: 26.0,
    sharp: 0.55,
};

/// What the dragons are beside their pages.
const DRAKE: Scaly = Scaly {
    tail: [1.0, 0.9],
    toes: TALONS,
    jowl: 0.8,
    ridge: 1.5,
    dewlap: 0.0,
    cheek: 0.0,
    brow: 1.0,
    crests: &[
        Crest {
            round: 0.0,
            high: &[
                [0.12, 0.02],
                [0.90, 0.10],
                [1.30, 0.12],
                [1.90, 0.15],
                [2.30, 0.17],
                [2.80, 0.14],
                [3.05, 0.08],
            ],
            long: 0.75,
            apart: 1.25,
            thick: 0.30,
            lean: 38.0,
            sharp: 0.9,
        },
        CHEEKS,
        SNOUT,
    ],
    frills: &[],
    feelers: &[],
    teeth: Some(Teeth {
        many: [6, 4],
        long: 0.075,
    }),
    blade: 0.42,
    scales: Scales {
        cells: Cells::Keeled,
        size: 0.052,
        back: 1.5,
        belly: 0.075,
        relief: 1.0,
        gloss: 0.55,
    },
    dino: None,
};

/// The spikes behind a dragon's jaw.
const CHEEKS: Crest = Crest {
    round: 0.50,
    high: &[[2.80, 0.06], [2.94, 0.17], [3.10, 0.13], [3.30, 0.05]],
    long: 0.42,
    apart: 1.35,
    thick: 0.8,
    lean: 48.0,
    sharp: 1.0,
};

/// And those on its nose.
const SNOUT: Crest = Crest {
    round: 0.0,
    high: &[[3.66, 0.04], [3.78, 0.10], [3.90, 0.04]],
    long: 0.75,
    apart: 1.3,
    thick: 0.5,
    lean: 30.0,
    sharp: 1.0,
};

/// The dragon.
pub const DRAGON: Species = Species {
    name: "dragon",
    family: Family::Dragons,
    often: 1.0,
    page: &kinds::DRAGON,
    tall: 1.45,
    iris: [[1.0, 0.72, 0.16], [0.86, 0.30, 0.04]],
    pupil: Pupil::Slit,
    born: &[Born::new("wings", "dragon"), Born::new("horns", "dragon")],
    scaled: Some(&DRAKE),
    coats: &[coats::RED_DRAGON, coats::BLACK_DRAGON, coats::GOLD_DRAGON],
    ..KOMODO
};

/// The wood dragon: lighter, with a sail down its back and a frill of leaves.
pub const WOOD_DRAGON: Species = Species {
    name: "wood dragon",
    page: &kinds::WOOD,
    tall: 1.30,
    iris: [[0.86, 0.90, 0.30], [0.36, 0.52, 0.10]],
    born: &[
        Born::new("wings", "dragon"),
        Born {
            colours: Some([[0.33, 0.24, 0.16], [0.66, 0.54, 0.36]]),
            ..Born::new("antlers", "buck")
        },
    ],
    scaled: Some(&Scaly {
        toes: Toes {
            thick: 0.24,
            long: 1.40,
            ..TALONS
        },
        ridge: 0.9,
        brow: 0.6,
        crests: &[Crest {
            round: 0.0,
            high: &[
                [0.05, 0.06],
                [0.35, 0.24],
                [0.80, 0.16],
                [1.20, 0.20],
                [1.90, 0.26],
                [2.50, 0.30],
                [2.95, 0.22],
                [3.15, 0.08],
            ],
            long: 0.50,
            apart: 0.82,
            thick: 0.14,
            lean: 44.0,
            sharp: 0.45,
        }],
        frills: &[
            Frill {
                way: 2.93,
                round: [0.24, 0.72],
                many: 5,
                high: [0.30, 0.44, 0.26],
                wide: 0.42,
                lean: 46.0,
                sharp: 0.5,
            },
            Frill {
                way: 2.80,
                round: [0.20, 0.62],
                many: 4,
                high: [0.24, 0.34, 0.20],
                wide: 0.42,
                lean: 56.0,
                sharp: 0.5,
            },
        ],
        teeth: Some(Teeth {
            many: [4, 2],
            long: 0.055,
        }),
        blade: 0.0,
        scales: Scales {
            size: 0.046,
            back: 1.3,
            ..DRAKE.scales
        },
        ..DRAKE
    }),
    coats: &[coats::LEAF_DRAGON, coats::AUTUMN_DRAGON],
    ..DRAGON
};

/// The frost dragon, with splinters of ice for spines.
pub const FROST_DRAGON: Species = Species {
    name: "frost dragon",
    tall: 1.45,
    iris: [[0.72, 0.95, 1.0], [0.20, 0.55, 0.86]],
    born: &[
        Born::new("wings", "dragon"),
        Born {
            colours: Some([[0.42, 0.62, 0.80], [0.90, 0.97, 1.0]]),
            ..Born::new("horns", "goat")
        },
    ],
    scaled: Some(&Scaly {
        crests: &[
            Crest {
                round: 0.0,
                high: &[
                    [0.10, 0.05],
                    [0.60, 0.14],
                    [1.20, 0.22],
                    [1.90, 0.28],
                    [2.40, 0.30],
                    [2.85, 0.24],
                    [3.05, 0.10],
                ],
                ..SPLINTER
            },
            Crest {
                round: 0.16,
                high: &[[1.40, 0.10], [1.90, 0.17], [2.40, 0.18], [2.90, 0.12]],
                apart: 2.6,
                ..SPLINTER
            },
            Crest {
                round: 0.50,
                high: &[[2.76, 0.12], [2.92, 0.30], [3.10, 0.22], [3.34, 0.08]],
                lean: 54.0,
                ..SPLINTER
            },
        ],
        blade: 0.50,
        ..DRAKE
    }),
    coats: &[coats::GLACIER_DRAGON, coats::SNOW_DRAGON],
    ..DRAGON
};

const SPLINTER: Crest = Crest {
    round: 0.0,
    high: &[],
    long: 0.34,
    apart: 1.7,
    thick: 0.75,
    lean: 40.0,
    sharp: 1.0,
};

/// The eastern dragon: long as a river, with a stag's antlers and no wings.
pub const EASTERN_DRAGON: Species = Species {
    name: "eastern dragon",
    page: &kinds::EASTERN,
    tall: 1.15,
    iris: [[1.0, 0.86, 0.36], [0.82, 0.42, 0.08]],
    pupil: Pupil::Round,
    born: &[
        Born {
            colours: Some([[0.60, 0.42, 0.20], [0.94, 0.82, 0.56]]),
            sliders: &[(Slider::Size, -0.25), (Slider::Detail, -0.5)],
            ..Born::new("antlers", "stag")
        },
        Born {
            sliders: &[(Slider::Length, 0.35), (Slider::Detail, -1.0)],
            ..Born::new("mane", "collar")
        },
        Born::new("brush", "tuft"),
    ],
    scaled: Some(&Scaly {
        tail: [1.05, 0.95],
        ridge: 1.2,
        crests: &[Crest {
            round: 0.0,
            high: &[
                [0.08, 0.05],
                [0.60, 0.11],
                [1.50, 0.13],
                [2.40, 0.14],
                [2.90, 0.08],
            ],
            long: 0.85,
            apart: 2.15,
            thick: 0.20,
            lean: 40.0,
            sharp: 0.75,
        }],
        feelers: &[Feeler {
            at: [3.80, 0.34],
            long: 1.05,
            thick: 0.020,
            rise: 0.22,
        }],
        teeth: Some(Teeth {
            many: [4, 3],
            long: 0.065,
        }),
        blade: 0.0,
        scales: Scales {
            cells: Cells::Keeled,
            size: 0.062,
            back: 1.2,
            belly: 0.080,
            relief: 1.0,
            gloss: 0.62,
        },
        ..DRAKE
    }),
    coats: &[
        coats::JADE_DRAGON,
        coats::VERMILION_DRAGON,
        coats::AZURE_DRAGON,
    ],
    ..DRAGON
};

/// The hydra.
pub const HYDRA: Species = Species {
    name: "hydra",
    often: 0.5,
    page: &kinds::WOOD,
    tall: 1.40,
    iris: [[0.96, 0.86, 0.20], [0.70, 0.50, 0.06]],
    heads: 3,
    born: &[],
    scaled: Some(&Scaly {
        ridge: 1.0,
        brow: 1.0,
        crests: &[Crest {
            round: 0.0,
            high: &[
                [0.10, 0.04],
                [0.70, 0.14],
                [1.50, 0.18],
                [2.20, 0.16],
                [2.80, 0.18],
                [3.15, 0.10],
            ],
            long: 0.60,
            apart: 1.5,
            thick: 0.24,
            lean: 42.0,
            sharp: 0.8,
        }],
        frills: &[Frill {
            way: 2.90,
            round: [0.22, 0.66],
            many: 5,
            high: [0.16, 0.30, 0.18],
            wide: 0.50,
            lean: 40.0,
            sharp: 0.7,
        }],
        teeth: Some(Teeth {
            many: [6, 4],
            long: 0.080,
        }),
        blade: 0.0,
        ..DRAKE
    }),
    coats: &[coats::SWAMP_HYDRA, coats::SEA_HYDRA],
    ..DRAGON
};

/// The dragonet: a cat's size, for a shoulder or a hearth.
pub const DRAGONET: Species = Species {
    name: "dragonet",
    page: &kinds::DRAGONET,
    tall: 0.38,
    iris: [[1.0, 0.80, 0.26], [0.72, 0.42, 0.08]],
    born: &[Born::new("wings", "dragon"), Born::new("horns", "stubs")],
    scaled: Some(&Scaly {
        toes: Toes {
            long: 1.0,
            thick: 0.32,
            claw: 0.45,
            ..TALONS
        },
        jowl: 0.6,
        ridge: 0.6,
        brow: 0.35,
        crests: &[Crest {
            round: 0.0,
            high: &[
                [0.15, 0.04],
                [0.80, 0.09],
                [1.50, 0.12],
                [2.40, 0.14],
                [2.90, 0.13],
                [3.15, 0.07],
            ],
            long: 0.95,
            apart: 1.10,
            thick: 0.35,
            lean: 30.0,
            sharp: 0.7,
        }],
        teeth: None,
        blade: 0.36,
        scales: Scales {
            cells: Cells::Keeled,
            size: 0.066,
            back: 1.3,
            belly: 0.085,
            relief: 0.8,
            gloss: 0.50,
        },
        ..DRAKE
    }),
    coats: &[
        coats::MOSS_DRAGONET,
        coats::PLUM_DRAGONET,
        coats::COPPER_DRAGONET,
    ],
    ..DRAGON
};
