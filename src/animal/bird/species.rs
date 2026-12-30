//! The species of birds: for each its page, its feet, its eyes and its coats.

use super::super::coat::{Coat, Hair};
use super::super::parts::{Foot, Nose};
use super::super::species::{Family, Species};
use super::{Bird, Comb, Spray, Stand, Toes, Ways, coats, kinds};
use crate::plan::Pupil;

/// What every bird has in the places of a species that ask for a beast.
const BIRD: Species = Species {
    name: "",
    family: Family::Raptors,
    often: 1.0,
    page: &super::super::kinds::NEUTRAL,
    tall: 0.8,
    foot: Foot::Talons,
    fore: None,
    nose: Nose::Soft,
    iris: [[0.62, 0.36, 0.08], [0.45, 0.22, 0.05]],
    pupil: Pupil::Round,
    hair: Hair {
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
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    scaled: None,
    bug: None,
    coats: &[coats::GOLDEN_EAGLE],
};

/// A bird of prey's ways, and an owl's: it strides, its head rides along.
const STRIDES: Ways = Ways {
    bob: 0.0,
    hops: None,
    aloft: 0.15,
    swims: 0.15,
};
/// A crow's: it walks nodding, and hops when it is in a hurry.
const HOPS: Ways = Ways {
    bob: 0.8,
    hops: Some(0.5),
    aloft: 0.2,
    swims: 0.1,
};
/// A parrot's: it waddles, and hops when it is in a hurry.
const WADDLES: Ways = Ways {
    bob: 0.2,
    hops: Some(0.5),
    aloft: 0.2,
    swims: 0.0,
};
/// A duck's: its neck stretched ahead in the air.
const PADDLES: Ways = Ways {
    bob: 0.35,
    hops: None,
    aloft: 0.95,
    swims: 1.0,
};
/// A hen's: its head goes by jerks.
const NODS: Ways = Ways {
    bob: 1.0,
    hops: None,
    aloft: 0.45,
    swims: 0.2,
};
/// A crane's: neck and legs stretched out in one line.
const TRAILS: Ways = Ways {
    bob: 0.7,
    hops: None,
    aloft: 1.0,
    swims: 0.5,
};

/// A bird with bare legs, three toes before and one behind, and nothing on it.
const PLAIN: Bird = Bird {
    page: kinds::EAGLE,
    toes: Toes::Three,
    trousers: 0.8,
    ways: STRIDES,
    sprays: &[],
    grown: [1.0; 2],
    third: false,
    comb: None,
};

const fn named(
    name: &'static str,
    family: Family,
    tall: f32,
    iris: [[f32; 3]; 2],
    bird: &'static Bird,
    coats: &'static [Coat],
) -> Species {
    Species {
        name,
        family,
        tall,
        iris,
        bird: Some(bird),
        coats,
        ..BIRD
    }
}

/// Eyes: brown so dark that they pass for black, yellow, orange.
const DARK: [[f32; 3]; 2] = [[0.085, 0.042, 0.020], [0.050, 0.026, 0.014]];
const YELLOW: [[f32; 3]; 2] = [[0.95, 0.72, 0.10], [0.88, 0.58, 0.05]];
const ORANGE: [[f32; 3]; 2] = [[0.95, 0.50, 0.05], [0.85, 0.32, 0.03]];

/// One row of pointed feathers over the nape, or under the throat, that stand a
/// little off the neck: how far along they grow, how far round the first and the
/// last, how steeply they fall, how far the last leans out, and how long they are.
const fn hackles(at: f32, round: [f32; 2], falls: [f32; 2], aside: f32, long: f32) -> Spray {
    Spray {
        many: 5,
        first: Stand {
            at: [at, round[0]],
            way: [falls[0], 2.0],
            long,
            bows: -14.0,
        },
        last: Stand {
            at: [at, round[1]],
            way: [falls[1], aside],
            long: long * 0.85,
            bows: -10.0,
        },
        wide: 0.030,
        bare: 0.0,
        sharp: 0.75,
        edge: 0.0,
        chain: 1,
        shown: None,
        sways: 0.0,
        paint: [0, 0],
    }
}

/// An eagle's nape.
const NAPE: [Spray; 3] = [
    hackles(1.25, [6.0, 66.0], [20.0, 12.0], 20.0, 0.19),
    hackles(1.52, [12.0, 70.0], [22.0, 12.0], 20.0, 0.18),
    hackles(1.82, [6.0, 64.0], [22.0, 13.0], 18.0, 0.16),
];

/// A raven's throat.
const BEARD: [Spray; 2] = [
    hackles(1.35, [176.0, 118.0], [-26.0, -12.0], 14.0, 0.14),
    hackles(1.68, [176.0, 122.0], [-28.0, -12.0], 12.0, 0.12),
];

/// The golden eagle.
pub const GOLDEN_EAGLE: Species = named(
    "golden eagle",
    Family::Raptors,
    0.85,
    [[0.62, 0.36, 0.08], [0.45, 0.22, 0.05]],
    &Bird {
        sprays: &NAPE,
        ..PLAIN
    },
    &[coats::GOLDEN_EAGLE],
);

/// The white-headed eagle.
pub const WHITE_HEADED_EAGLE: Species = named(
    "white-headed eagle",
    Family::Raptors,
    0.85,
    [[0.95, 0.82, 0.42], [0.90, 0.70, 0.25]],
    &Bird {
        page: kinds::SEA_EAGLE,
        sprays: &NAPE,
        ..PLAIN
    },
    &[coats::WHITE_HEADED],
);

/// The peregrine falcon.
pub const FALCON: Species = named(
    "falcon",
    Family::Raptors,
    0.52,
    DARK,
    &Bird {
        page: kinds::FALCON,
        ..PLAIN
    },
    &[coats::PEREGRINE],
);

/// A bird as large as a storm, two crests over its brows.
pub const THUNDERBIRD: Species = named(
    "thunderbird",
    Family::Raptors,
    1.30,
    [[0.70, 0.95, 1.00], [0.30, 0.70, 0.95]],
    &Bird {
        page: kinds::THUNDERBIRD,
        sprays: &[Spray {
            many: 5,
            first: Stand {
                at: [2.62, 34.0],
                way: [42.0, 10.0],
                long: 0.30,
                bows: 30.0,
            },
            last: Stand {
                at: [2.20, 46.0],
                way: [24.0, 16.0],
                long: 0.20,
                bows: 20.0,
            },
            wide: 0.026,
            bare: 0.0,
            sharp: 0.8,
            edge: 60.0,
            chain: 0,
            shown: Some([[80.0, 16.0], [50.0, 24.0]]),
            sways: 0.02,
            paint: [0, 0],
        }],
        ..PLAIN
    },
    &[coats::THUNDER],
);

/// The bird of fire.
pub const PHOENIX: Species = named(
    "phoenix",
    Family::Raptors,
    1.10,
    [[1.00, 0.80, 0.25], [0.95, 0.45, 0.05]],
    &Bird {
        page: kinds::PHOENIX,
        sprays: &[
            Spray {
                many: 5,
                first: Stand {
                    at: [2.60, 6.0],
                    way: [52.0, 3.0],
                    long: 0.36,
                    bows: -38.0,
                },
                last: Stand {
                    at: [2.10, 26.0],
                    way: [22.0, 14.0],
                    long: 0.26,
                    bows: -10.0,
                },
                wide: 0.026,
                bare: 0.10,
                sharp: 0.7,
                edge: 70.0,
                chain: 0,
                shown: Some([[92.0, 6.0], [48.0, 26.0]]),
                sways: 0.03,
                paint: [0, 0],
            },
            Spray {
                many: 3,
                first: Stand {
                    at: [0.10, 10.0],
                    way: [30.0, 3.0],
                    long: 3.90,
                    bows: -52.0,
                },
                last: Stand {
                    at: [0.08, 60.0],
                    way: [20.0, 14.0],
                    long: 3.00,
                    bows: -40.0,
                },
                wide: 0.085,
                bare: 0.0,
                sharp: 0.9,
                edge: 0.0,
                chain: 4,
                shown: None,
                sways: 0.035,
                paint: [1, 1],
            },
            Spray {
                many: 5,
                first: Stand {
                    at: [0.14, 8.0],
                    way: [38.0, 4.0],
                    long: 1.60,
                    bows: -78.0,
                },
                last: Stand {
                    at: [0.08, 80.0],
                    way: [18.0, 26.0],
                    long: 1.10,
                    bows: -40.0,
                },
                wide: 0.065,
                bare: 0.0,
                sharp: 0.9,
                edge: 0.0,
                chain: 3,
                shown: None,
                sways: 0.03,
                paint: [2, 2],
            },
        ],
        ..PLAIN
    },
    &[coats::PHOENIX],
);

/// The barn owl.
pub const BARN_OWL: Species = named(
    "barn owl",
    Family::Owls,
    0.50,
    DARK,
    &Bird {
        page: kinds::BARN_OWL,
        toes: Toes::Turned,
        trousers: 1.7,
        ..PLAIN
    },
    &[coats::BARN_OWL],
);

/// The snowy owl.
pub const SNOWY_OWL: Species = named(
    "snowy owl",
    Family::Owls,
    0.66,
    YELLOW,
    &Bird {
        page: kinds::SNOWY_OWL,
        toes: Toes::Turned,
        trousers: 2.4,
        ..PLAIN
    },
    &[coats::SNOWY_OWL],
);

/// The eagle owl.
pub const EAGLE_OWL: Species = named(
    "eagle owl",
    Family::Owls,
    0.70,
    ORANGE,
    &Bird {
        page: kinds::OWL,
        toes: Toes::Turned,
        trousers: 2.2,
        sprays: &[Spray {
            many: 3,
            first: Stand {
                at: [2.70, 42.0],
                way: [70.0, 24.0],
                long: 0.21,
                bows: -16.0,
            },
            last: Stand {
                at: [2.62, 50.0],
                way: [52.0, 34.0],
                long: 0.15,
                bows: -16.0,
            },
            wide: 0.042,
            bare: 0.0,
            sharp: 0.9,
            edge: 8.0,
            chain: 0,
            shown: Some([[92.0, 14.0], [82.0, 30.0]]),
            sways: 0.0,
            paint: [0, 0],
        }],
        ..PLAIN
    },
    &[coats::EAGLE_OWL],
);

/// The mallard.
pub const DUCK: Species = named(
    "duck",
    Family::Waterfowl,
    0.50,
    DARK,
    &Bird {
        page: kinds::DUCK,
        ways: PADDLES,
        ..PLAIN
    },
    &[coats::MALLARD],
);

/// The greylag goose, and the white one of the farm.
pub const GOOSE: Species = named(
    "goose",
    Family::Waterfowl,
    0.78,
    DARK,
    &Bird {
        page: kinds::GOOSE,
        ways: PADDLES,
        ..PLAIN
    },
    &[coats::GREYLAG, coats::WHITE_GOOSE],
);

/// The mute swan.
pub const SWAN: Species = named(
    "swan",
    Family::Waterfowl,
    1.10,
    DARK,
    &Bird {
        page: kinds::SWAN,
        ways: PADDLES,
        ..PLAIN
    },
    &[coats::SWAN, coats::BLACK_SWAN],
);

/// The flamingo.
pub const FLAMINGO: Species = named(
    "flamingo",
    Family::Waders,
    1.40,
    [[0.90, 0.72, 0.25], [0.80, 0.55, 0.12]],
    &Bird {
        page: kinds::FLAMINGO,
        ways: Ways {
            // It has webs, and swims where it cannot stand.
            swims: 0.8,
            ..TRAILS
        },
        ..PLAIN
    },
    &[coats::FLAMINGO],
);

/// The grey heron.
pub const HERON: Species = named(
    "heron",
    Family::Waders,
    1.05,
    YELLOW,
    &Bird {
        page: kinds::HERON,
        ways: Ways {
            // It flies with its neck drawn in.
            aloft: -0.9,
            ..TRAILS
        },
        sprays: &[
            Spray {
                many: 2,
                first: Stand {
                    at: [2.42, 26.0],
                    way: [6.0, 4.0],
                    long: 0.62,
                    bows: -34.0,
                },
                last: Stand {
                    at: [2.34, 44.0],
                    way: [2.0, 9.0],
                    long: 0.44,
                    bows: -30.0,
                },
                wide: 0.013,
                bare: 0.0,
                sharp: 1.0,
                edge: 50.0,
                chain: 0,
                shown: Some([[48.0, 8.0], [36.0, 14.0]]),
                sways: 0.03,
                paint: [0, 0],
            },
            Spray {
                many: 4,
                first: Stand {
                    at: [1.10, 176.0],
                    way: [-72.0, 3.0],
                    long: 0.42,
                    bows: 0.0,
                },
                last: Stand {
                    at: [1.02, 146.0],
                    way: [-58.0, 6.0],
                    long: 0.34,
                    bows: 0.0,
                },
                wide: 0.014,
                bare: 0.0,
                sharp: 1.0,
                edge: 0.0,
                chain: 1,
                shown: None,
                sways: 0.02,
                paint: [1, 1],
            },
        ],
        ..PLAIN
    },
    &[coats::HERON],
);

/// The crane of the old tales, white as snow with a red crown.
pub const CRANE: Species = named(
    "crane",
    Family::Waders,
    1.45,
    DARK,
    &Bird {
        page: kinds::CRANE,
        ways: TRAILS,
        sprays: &[Spray {
            many: 6,
            first: Stand {
                at: [0.30, 16.0],
                way: [16.0, 3.0],
                long: 0.72,
                bows: -84.0,
            },
            last: Stand {
                at: [0.24, 78.0],
                way: [2.0, 14.0],
                long: 0.56,
                bows: -56.0,
            },
            wide: 0.060,
            bare: 0.0,
            sharp: 0.7,
            edge: 0.0,
            chain: 1,
            shown: None,
            sways: 0.015,
            paint: [0, 0],
        }],
        ..PLAIN
    },
    &[coats::CRANE],
);

/// The raven.
pub const RAVEN: Species = named(
    "raven",
    Family::Crows,
    0.58,
    DARK,
    &Bird {
        page: kinds::RAVEN,
        ways: HOPS,
        sprays: &BEARD,
        ..PLAIN
    },
    &[coats::RAVEN],
);

/// The magpie.
pub const MAGPIE: Species = named(
    "magpie",
    Family::Crows,
    0.42,
    DARK,
    &Bird {
        page: kinds::MAGPIE,
        ways: HOPS,
        ..PLAIN
    },
    &[coats::MAGPIE],
);

/// The songbird of the hedge: a robin, and in other coats its neighbours.
pub const SONGBIRD: Species = named(
    "songbird",
    Family::Songbirds,
    0.34,
    DARK,
    &Bird {
        page: kinds::SONGBIRD,
        ways: Ways {
            hops: Some(0.0),
            ..HOPS
        },
        ..PLAIN
    },
    &[
        coats::ROBIN,
        coats::BLUEBIRD,
        coats::BLUE_TIT,
        coats::SPARROW,
    ],
);

/// The crow that lives in the sun, on three legs.
pub const SUN_CROW: Species = named(
    "sun crow",
    Family::Crows,
    0.75,
    [[1.00, 0.72, 0.15], [0.95, 0.40, 0.03]],
    &Bird {
        page: kinds::RAVEN,
        ways: HOPS,
        third: true,
        ..PLAIN
    },
    &[coats::SUN_CROW],
);

/// The macaw.
pub const MACAW: Species = named(
    "macaw",
    Family::Parrots,
    0.62,
    [[0.95, 0.88, 0.55], [0.90, 0.78, 0.35]],
    &Bird {
        page: kinds::MACAW,
        ways: WADDLES,
        toes: Toes::Paired,
        ..PLAIN
    },
    &[coats::SCARLET_MACAW, coats::BLUE_MACAW],
);

/// The cockatoo.
pub const COCKATOO: Species = named(
    "cockatoo",
    Family::Parrots,
    0.55,
    DARK,
    &Bird {
        page: kinds::COCKATOO,
        ways: WADDLES,
        toes: Toes::Paired,
        sprays: &[Spray {
            many: 6,
            first: Stand {
                at: [2.62, 5.0],
                way: [12.0, 3.0],
                long: 0.42,
                bows: 40.0,
            },
            last: Stand {
                at: [2.22, 14.0],
                way: [-6.0, 6.0],
                long: 0.24,
                bows: 34.0,
            },
            wide: 0.030,
            bare: 0.0,
            sharp: 0.6,
            edge: 74.0,
            chain: 0,
            shown: Some([[112.0, 6.0], [40.0, 14.0]]),
            sways: 0.0,
            paint: [0, 0],
        }],
        ..PLAIN
    },
    &[coats::COCKATOO],
);

/// The green parrot.
pub const PARROT: Species = named(
    "parrot",
    Family::Parrots,
    0.42,
    [[0.95, 0.45, 0.10], [0.85, 0.30, 0.06]],
    &Bird {
        page: kinds::AMAZON,
        ways: WADDLES,
        toes: Toes::Paired,
        ..PLAIN
    },
    &[coats::AMAZON],
);

/// The hen.
pub const HEN: Species = named(
    "hen",
    Family::Fowl,
    0.46,
    ORANGE,
    &Bird {
        page: kinds::HEN,
        ways: NODS,
        comb: Some(Comb {
            from: 2.30,
            to: 2.92,
            over: 0.06,
            high: 0.34,
            points: 5.0,
            wattles: [0.26, 0.10],
        }),
        ..PLAIN
    },
    &[coats::BROWN_HEN, coats::WHITE_HEN],
);

/// The rooster.
pub const ROOSTER: Species = named(
    "rooster",
    Family::Fowl,
    0.64,
    ORANGE,
    &Bird {
        page: kinds::ROOSTER,
        ways: NODS,
        sprays: &[
            Spray {
                many: 6,
                first: Stand {
                    at: [0.10, 3.0],
                    way: [80.0, 2.0],
                    long: 1.05,
                    bows: -170.0,
                },
                last: Stand {
                    at: [0.06, 60.0],
                    way: [46.0, 16.0],
                    long: 0.70,
                    bows: -120.0,
                },
                wide: 0.044,
                bare: 0.0,
                sharp: 0.8,
                edge: 66.0,
                chain: 1,
                shown: None,
                sways: 0.02,
                paint: [0, 0],
            },
            Spray {
                many: 6,
                first: Stand {
                    at: [0.30, 24.0],
                    way: [6.0, 8.0],
                    long: 0.42,
                    bows: -80.0,
                },
                last: Stand {
                    at: [0.16, 74.0],
                    way: [-10.0, 20.0],
                    long: 0.36,
                    bows: -60.0,
                },
                wide: 0.022,
                bare: 0.0,
                sharp: 1.0,
                edge: 30.0,
                chain: 1,
                shown: None,
                sways: 0.0,
                paint: [1, 1],
            },
        ],
        comb: Some(Comb {
            from: 2.16,
            to: 2.93,
            over: 0.10,
            high: 0.70,
            points: 5.0,
            wattles: [0.50, 0.17],
        }),
        ..PLAIN
    },
    &[coats::RED_ROOSTER],
);

/// The peacock.
pub const PEACOCK: Species = named(
    "peacock",
    Family::Fowl,
    1.05,
    DARK,
    &Bird {
        page: kinds::PEACOCK,
        ways: NODS,
        sprays: &[
            Spray {
                many: 5,
                first: Stand {
                    at: [2.60, 4.0],
                    way: [98.0, 3.0],
                    long: 0.20,
                    bows: -10.0,
                },
                last: Stand {
                    at: [2.38, 10.0],
                    way: [66.0, 10.0],
                    long: 0.18,
                    bows: -10.0,
                },
                wide: 0.026,
                bare: 0.66,
                sharp: 0.0,
                edge: 80.0,
                chain: 1,
                shown: None,
                sways: 0.02,
                paint: [0, 0],
            },
            Spray {
                many: 11,
                first: Stand {
                    at: [0.20, 4.0],
                    way: [4.0, 0.5],
                    long: 2.70,
                    bows: -14.0,
                },
                last: Stand {
                    at: [0.12, 84.0],
                    way: [-2.0, 13.0],
                    long: 1.70,
                    bows: -4.0,
                },
                wide: 0.082,
                bare: 0.10,
                sharp: 0.1,
                edge: 0.0,
                chain: 0,
                shown: Some([[82.0, 4.0], [82.0, 104.0]]),
                sways: 0.0,
                paint: [1, 1],
            },
            Spray {
                many: 9,
                first: Stand {
                    at: [0.28, 8.0],
                    way: [7.0, 1.5],
                    long: 1.70,
                    bows: -18.0,
                },
                last: Stand {
                    at: [0.20, 76.0],
                    way: [0.0, 11.0],
                    long: 1.05,
                    bows: -4.0,
                },
                wide: 0.082,
                bare: 0.05,
                sharp: 0.1,
                edge: 0.0,
                chain: 0,
                shown: Some([[86.0, 9.0], [86.0, 96.0]]),
                sways: 0.0,
                paint: [1, 2],
            },
        ],
        ..PLAIN
    },
    &[coats::PEACOCK],
);

/// The king penguin.
pub const PENGUIN: Species = named(
    "penguin",
    Family::Penguins,
    0.85,
    DARK,
    &Bird {
        page: kinds::PENGUIN,
        ways: PADDLES,
        trousers: 1.2,
        ..PLAIN
    },
    &[coats::KING_PENGUIN],
);
