//! The dinosaurs as species: what each is beside its page.
//!
//! A tyrannosaurus is as tall as a horse here and a velociraptor as a large dog,
//! for they share a world with people.

use super::super::super::species::{Family, Species};
use super::super::species::KOMODO;
use super::super::{Cells, Crest, Scales, Scaly, Teeth, Toes};
use super::horn::Root::{Head, Skin};
use super::{
    Beak, Dino, Hand, Horn, Lump, Plates, Plumes, Sail, Scutes, Shield, Wing, coats, pages,
};
use crate::plan::Pupil;

/// The feet of a heavy one: a round pad with blunt nails before it.
const PILLAR: Toes = Toes {
    many: [4, 3],
    long: 0.62,
    thick: 0.36,
    spread: 38.0,
    turned: 8.0,
    claw: 0.34,
    pad: 1.25,
    arch: 0.02,
    outer: 0.0,
};

/// What they all are but for what each says itself.
const PLAIN: Scaly = Scaly {
    tail: [1.0, 1.0],
    toes: PILLAR,
    jowl: 0.0,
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
        cells: Cells::Mosaic,
        size: 0.028,
        back: 1.25,
        belly: 0.0,
        relief: 0.9,
        gloss: 0.32,
    },
    dino: Some(&Dino::PLAIN),
};

/// The triceratops.
pub const TRICERATOPS: Species = Species {
    name: "triceratops",
    family: Family::Horned,
    often: 1.0,
    page: &pages::TRICERATOPS,
    tall: 1.30,
    iris: [[0.72, 0.46, 0.16], [0.42, 0.22, 0.07]],
    pupil: Pupil::Round,
    scaled: Some(&Scaly {
        jowl: 0.4,
        dino: Some(&Dino {
            horns: &[
                // Over the eyes, ahead and up, and bent forward toward their ends.
                Horn {
                    root: Head([0.55, 0.80, 0.98]),
                    aim: [0.20, 0.96, 0.40],
                    bend: [-0.02, -0.12, 0.34],
                    long: 0.74,
                    thick: [0.078, 1.0],
                    sharp: 0.85,
                    grows: 0.72,
                },
                Horn {
                    root: Head([0.0, 0.8, 1.64]),
                    aim: [0.0, 0.92, 0.36],
                    bend: [0.0, 0.0, 0.10],
                    long: 0.24,
                    thick: [0.070, 0.75],
                    sharp: 0.80,
                    grows: 0.55,
                },
                // The point of the cheek.
                Horn {
                    root: Head([1.0, -0.62, 0.66]),
                    aim: [0.72, -0.62, -0.22],
                    long: 0.15,
                    thick: [0.075, 1.0],
                    sharp: 0.95,
                    ..Horn::KNOB
                },
            ],
            lumps: &[Lump {
                head: true,
                at: [0.80, -0.45, 0.68],
                size: [0.065, 0.070, 0.10],
                dips: 0.0,
                soft: 0.06,
            }],
            shield: Some(Shield {
                wide: 0.52,
                high: 0.47,
                back: [0.74, 0.50, 0.10],
                round: 128.0,
                curl: 0.45,
                studs: 9,
                stud: 0.085,
            }),
            beak: Some(Beak {
                from: [0.68, 0.75],
                past: [0.055, 0.0],
                hook: 0.085,
                broad: 0.35,
                thick: 0.012,
            }),
            childish: [1.24, 1.9],
            ..Dino::PLAIN
        }),
        ..PLAIN
    }),
    coats: &[
        coats::EARTH_TRICERATOPS,
        coats::SUNSET_TRICERATOPS,
        coats::LAGOON_TRICERATOPS,
    ],
    ..KOMODO
};

/// The stegosaurus.
pub const STEGOSAURUS: Species = Species {
    name: "stegosaurus",
    family: Family::Armoured,
    page: &pages::STEGOSAURUS,
    tall: 1.05,
    iris: [[0.62, 0.50, 0.20], [0.34, 0.24, 0.08]],
    scaled: Some(&Scaly {
        jowl: 0.3,
        dino: Some(&Dino {
            // Two pairs of spikes at the end of the tail, out to the sides.
            horns: &[
                Horn {
                    root: Skin([0.27, 0.26]),
                    aim: [0.84, 0.50, -0.20],
                    bend: [0.0, 0.10, -0.16],
                    long: 0.46,
                    thick: [0.044, 1.0],
                    sharp: 0.9,
                    grows: 0.55,
                },
                Horn {
                    root: Skin([0.13, 0.26]),
                    aim: [0.74, 0.46, -0.46],
                    bend: [0.0, 0.06, -0.10],
                    long: 0.40,
                    thick: [0.038, 1.0],
                    sharp: 0.9,
                    grows: 0.55,
                },
            ],
            plates: &[Plates {
                at: &[
                    [2.86, 0.085, 0.105],
                    [2.66, 0.13, 0.145],
                    [2.43, 0.19, 0.19],
                    [2.18, 0.25, 0.24],
                    [1.96, 0.33, 0.29],
                    [1.78, 0.41, 0.34],
                    [1.59, 0.48, 0.38],
                    [1.39, 0.53, 0.41],
                    [1.18, 0.53, 0.41],
                    [0.99, 0.46, 0.37],
                    [0.83, 0.37, 0.32],
                    [0.69, 0.28, 0.26],
                    [0.57, 0.20, 0.20],
                    [0.46, 0.13, 0.145],
                ],
                round: 0.055,
                behind: 0.5,
                lean: [13.0, 7.0],
                thick: 0.10,
            }],
            beak: Some(Beak {
                from: [0.72, 0.76],
                past: [0.02, -0.01],
                hook: 0.03,
                broad: 0.7,
                thick: 0.010,
            }),
            childish: [1.55, 1.75],
            ..Dino::PLAIN
        }),
        ..PLAIN
    }),
    coats: &[
        coats::FERN_STEGOSAURUS,
        coats::RUST_STEGOSAURUS,
        coats::TWILIGHT_STEGOSAURUS,
    ],
    ..TRICERATOPS
};

/// A row of shields of bone in the skin of an ankylosaurus.
const SCUTES: Scutes = Scutes {
    round: 0.0,
    from: 0.35,
    to: 2.9,
    many: 13,
    long: 0.21,
    wide: 0.78,
    high: 0.24,
};

/// The ankylosaurus.
pub const ANKYLOSAURUS: Species = Species {
    name: "ankylosaurus",
    family: Family::Armoured,
    page: &pages::ANKYLOSAURUS,
    tall: 0.95,
    iris: [[0.66, 0.44, 0.18], [0.36, 0.20, 0.07]],
    scaled: Some(&Scaly {
        jowl: 0.3,
        brow: 0.8,
        crests: &[
            // The edge of the shield, in spikes that point outward and back.
            Crest {
                round: 0.47,
                high: &[
                    [0.42, 0.05],
                    [0.80, 0.11],
                    [1.3, 0.17],
                    [1.9, 0.20],
                    [2.6, 0.12],
                ],
                long: 1.05,
                apart: 1.55,
                thick: 0.95,
                lean: 34.0,
                sharp: 0.95,
            },
        ],
        dino: Some(&Dino {
            scutes: &[
                Scutes {
                    round: 0.075,
                    many: 15,
                    ..SCUTES
                },
                Scutes {
                    round: 0.205,
                    from: 0.55,
                    long: 0.24,
                    ..SCUTES
                },
                Scutes {
                    round: 0.335,
                    from: 0.80,
                    many: 11,
                    long: 0.25,
                    high: 0.28,
                    ..SCUTES
                },
            ],
            horns: &[
                Horn {
                    root: Head([0.92, 0.62, 0.42]),
                    aim: [0.72, 0.34, -0.60],
                    long: 0.24,
                    thick: [0.105, 0.8],
                    sharp: 0.95,
                    ..Horn::KNOB
                },
                Horn {
                    root: Head([0.96, -0.55, 0.60]),
                    aim: [0.80, -0.38, -0.46],
                    long: 0.20,
                    thick: [0.095, 0.8],
                    sharp: 0.95,
                    ..Horn::KNOB
                },
            ],
            beak: Some(Beak {
                from: [0.72, 0.78],
                past: [0.015, -0.01],
                hook: 0.045,
                broad: 0.85,
                thick: 0.012,
            }),
            club: 0.44,
            childish: [1.40, 1.75],
            ..Dino::PLAIN
        }),
        ..PLAIN
    }),
    coats: &[
        coats::CLAY_ANKYLOSAURUS,
        coats::GOLDEN_ANKYLOSAURUS,
        coats::ROSE_ANKYLOSAURUS,
    ],
    ..TRICERATOPS
};

/// The brachiosaurus.
pub const BRACHIOSAURUS: Species = Species {
    name: "brachiosaurus",
    family: Family::LongNecks,
    page: &pages::BRACHIOSAURUS,
    tall: 1.75,
    iris: [[0.52, 0.36, 0.16], [0.28, 0.17, 0.07]],
    scaled: Some(&Scaly {
        toes: Toes {
            many: [5, 4],
            long: 0.45,
            thick: 0.32,
            claw: 0.26,
            pad: 1.35,
            ..PILLAR
        },
        jowl: 0.4,
        dino: Some(&Dino {
            // The arch of bone its nose stood on.
            lumps: &[Lump {
                head: true,
                at: [0.0, 0.74, 1.12],
                size: [0.085, 0.22, 0.20],
                dips: 0.0,
                soft: 0.10,
            }],
            childish: [1.75, 1.5],
            looks_up: 0.0,
            ..Dino::PLAIN
        }),
        scales: Scales {
            size: 0.022,
            ..PLAIN.scales
        },
        ..PLAIN
    }),
    coats: &[
        coats::RIVER_BRACHIOSAURUS,
        coats::FOREST_BRACHIOSAURUS,
        coats::DAWN_BRACHIOSAURUS,
    ],
    ..TRICERATOPS
};

/// Three long toes with a claw each, as a hunter's track shows them.
const TALONS: Toes = Toes {
    many: [2, 3],
    long: 2.0,
    thick: 0.50,
    spread: 32.0,
    turned: 4.0,
    claw: 0.90,
    pad: 1.0,
    arch: 0.20,
    outer: 0.0,
};

/// What the large hunters are but for what each says itself.
const PREDATOR: Scaly = Scaly {
    tail: [1.12, 0.90],
    toes: TALONS,
    scales: Scales {
        size: 0.022,
        ..PLAIN.scales
    },
    ..PLAIN
};

/// The tyrannosaurus.
pub const TYRANNOSAURUS: Species = Species {
    name: "tyrannosaurus",
    family: Family::Hunters,
    page: &pages::TYRANNOSAURUS,
    tall: 1.60,
    iris: [[0.80, 0.52, 0.12], [0.50, 0.24, 0.05]],
    scaled: Some(&Scaly {
        tail: [1.12, 0.90],
        toes: TALONS,
        jowl: 0.7,
        ridge: 0.5,
        brow: 1.0,
        dino: Some(&Dino {
            teeth: 11,
            hands: Some(Hand {
                many: 2,
                long: 0.075,
                thick: 0.030,
                spread: 14.0,
                curl: 48.0,
                claw: 0.050,
            }),
            // The rugged ridge over each eye, and a lower one along the bridge.
            lumps: &[
                Lump {
                    head: true,
                    at: [0.72, 0.90, 0.92],
                    size: [0.050, 0.058, 0.105],
                    dips: -8.0,
                    soft: 0.025,
                },
                Lump {
                    head: true,
                    at: [0.50, 0.84, 1.36],
                    size: [0.030, 0.036, 0.130],
                    dips: 8.0,
                    soft: 0.025,
                },
            ],
            childish: [1.35, 1.95],
            ..Dino::PLAIN
        }),
        scales: Scales {
            size: 0.022,
            ..PLAIN.scales
        },
        ..PLAIN
    }),
    coats: &[
        coats::UMBER_TYRANNOSAURUS,
        coats::TIGER_TYRANNOSAURUS,
        coats::AURORA_TYRANNOSAURUS,
    ],
    ..TRICERATOPS
};

/// The velociraptor, at the size its cousins had and films gave it.
pub const VELOCIRAPTOR: Species = Species {
    name: "velociraptor",
    page: &pages::VELOCIRAPTOR,
    tall: 0.66,
    iris: [[0.90, 0.66, 0.16], [0.62, 0.34, 0.06]],
    pupil: Pupil::Round,
    scaled: Some(&Scaly {
        tail: [1.0, 1.0],
        toes: Toes {
            long: 2.3,
            thick: 0.42,
            spread: 26.0,
            claw: 1.05,
            arch: 0.26,
            ..TALONS
        },
        jowl: 0.3,
        ridge: 0.4,
        brow: 0.7,
        dino: Some(&Dino {
            teeth: 12,
            hands: Some(Hand {
                many: 3,
                long: 0.13,
                thick: 0.026,
                spread: 16.0,
                curl: 52.0,
                claw: 0.062,
            }),
            sickle: 0.105,
            plumes: Some(Plumes {
                tail: (11, 0.36),
                from: [0.06, 0.62],
                arm: (11, 0.33),
                nape: (9, 0.13),
            }),
            childish: [1.50, 1.45],
            ..Dino::PLAIN
        }),
        scales: Scales {
            size: 0.020,
            ..PLAIN.scales
        },
        ..PLAIN
    }),
    coats: &[
        coats::HAWK_VELOCIRAPTOR,
        coats::EMERALD_VELOCIRAPTOR,
        coats::SAND_VELOCIRAPTOR,
        coats::ORCHID_VELOCIRAPTOR,
    ],
    ..TYRANNOSAURUS
};

/// The carnotaurus.
pub const CARNOTAURUS: Species = Species {
    name: "carnotaurus",
    page: &pages::CARNOTAURUS,
    tall: 1.40,
    iris: [[0.86, 0.42, 0.10], [0.52, 0.16, 0.04]],
    scaled: Some(&Scaly {
        jowl: 0.6,
        ridge: 0.4,
        brow: 0.6,
        dino: Some(&Dino {
            teeth: 11,
            hands: Some(Hand {
                many: 4,
                long: 0.034,
                thick: 0.016,
                spread: 30.0,
                curl: 30.0,
                claw: 0.012,
            }),
            // Over the eyes, out to the sides and a little up, as a bull's.
            horns: &[Horn {
                root: Head([0.74, 0.86, 0.90]),
                aim: [0.90, 0.52, 0.04],
                bend: [-0.10, 0.30, 0.08],
                long: 0.34,
                thick: [0.076, 0.9],
                sharp: 0.72,
                grows: 0.70,
            }],
            // The knobs in its skin, known from prints of it.
            scutes: &[
                Scutes {
                    round: 0.10,
                    from: 0.20,
                    to: 2.95,
                    many: 22,
                    long: 0.055,
                    wide: 0.85,
                    high: 0.42,
                },
                Scutes {
                    round: 0.28,
                    from: 0.55,
                    to: 2.70,
                    many: 15,
                    long: 0.050,
                    wide: 0.85,
                    high: 0.42,
                },
            ],
            childish: [1.40, 1.85],
            ..Dino::PLAIN
        }),
        ..PREDATOR
    }),
    coats: &[
        coats::RUSSET_CARNOTAURUS,
        coats::CRIMSON_CARNOTAURUS,
        coats::MIDNIGHT_CARNOTAURUS,
    ],
    ..TYRANNOSAURUS
};

/// The spinosaurus.
pub const SPINOSAURUS: Species = Species {
    name: "spinosaurus",
    page: &pages::SPINOSAURUS,
    tall: 1.55,
    iris: [[0.84, 0.66, 0.20], [0.50, 0.36, 0.08]],
    scaled: Some(&Scaly {
        tail: [1.75, 0.70],
        jowl: 0.4,
        ridge: 0.7,
        brow: 0.4,
        // Those that stand out of its long jaws like a crocodile's.
        teeth: Some(Teeth {
            many: [9, 8],
            long: 0.062,
        }),
        dino: Some(&Dino {
            hands: Some(Hand {
                many: 3,
                long: 0.125,
                thick: 0.040,
                spread: 18.0,
                curl: 46.0,
                claw: 0.090,
            }),
            sail: Some(Sail {
                high: &[
                    [0.66, 0.03],
                    [0.95, 0.18],
                    [1.22, 0.46],
                    [1.52, 0.62],
                    [1.80, 0.54],
                    [2.05, 0.27],
                    [2.26, 0.03],
                ],
                fans: 0.24,
                thick: 0.022,
            }),
            childish: [1.40, 1.80],
            ..Dino::PLAIN
        }),
        ..PREDATOR
    }),
    coats: &[
        coats::RIVER_SPINOSAURUS,
        coats::EMBER_SPINOSAURUS,
        coats::CORAL_SPINOSAURUS,
    ],
    ..TYRANNOSAURUS
};

/// Blunt toes, near to hooves.
const TREADS: Toes = Toes {
    many: [3, 3],
    long: 1.15,
    thick: 0.56,
    spread: 28.0,
    turned: 4.0,
    claw: 0.30,
    pad: 1.15,
    arch: 0.10,
    outer: 0.0,
};

/// The parasaurolophus.
pub const PARASAUROLOPHUS: Species = Species {
    name: "parasaurolophus",
    family: Family::Duckbills,
    page: &pages::PARASAUROLOPHUS,
    tall: 1.45,
    iris: [[0.56, 0.36, 0.14], [0.30, 0.17, 0.06]],
    scaled: Some(&Scaly {
        tail: [1.35, 0.72],
        toes: TREADS,
        jowl: 0.5,
        dino: Some(&Dino {
            hands: Some(Hand {
                many: 3,
                long: 0.055,
                thick: 0.040,
                spread: 12.0,
                curl: 26.0,
                claw: 0.016,
            }),
            // The tube of its nose, back over the neck.
            horns: &[Horn {
                root: Head([0.0, 0.70, 0.78]),
                aim: [0.0, 0.46, -0.90],
                bend: [0.0, -0.40, -0.06],
                long: 1.16,
                thick: [0.150, 0.50],
                sharp: 0.32,
                grows: 0.68,
            }],
            beak: Some(Beak {
                from: [0.66, 0.70],
                past: [0.040, 0.020],
                hook: 0.020,
                broad: 1.0,
                thick: 0.012,
            }),
            childish: [1.45, 1.75],
            ..Dino::PLAIN
        }),
        ..PLAIN
    }),
    coats: &[
        coats::MOSS_PARASAUROLOPHUS,
        coats::SCARLET_PARASAUROLOPHUS,
        coats::LILAC_PARASAUROLOPHUS,
    ],
    ..TRICERATOPS
};

/// A knob of the wreath round a pachycephalosaurus's dome.
const WREATH: Horn = Horn {
    long: 0.13,
    thick: [0.052, 1.0],
    sharp: 0.85,
    ..Horn::KNOB
};

/// The pachycephalosaurus.
pub const PACHYCEPHALOSAURUS: Species = Species {
    name: "pachycephalosaurus",
    family: Family::Duckbills,
    page: &pages::PACHYCEPHALOSAURUS,
    tall: 0.95,
    iris: [[0.76, 0.52, 0.20], [0.44, 0.26, 0.08]],
    scaled: Some(&Scaly {
        toes: Toes {
            long: 1.6,
            thick: 0.48,
            claw: 0.55,
            ..TREADS
        },
        jowl: 0.4,
        dino: Some(&Dino {
            hands: Some(Hand {
                many: 4,
                long: 0.070,
                thick: 0.024,
                spread: 20.0,
                curl: 40.0,
                claw: 0.022,
            }),
            // The dome: bone as thick as a fist is long.
            lumps: &[Lump {
                head: true,
                at: [0.0, 0.72, 0.74],
                size: [0.215, 0.290, 0.300],
                dips: 10.0,
                soft: 0.035,
            }],
            horns: &[
                Horn {
                    root: Head([0.30, 0.50, 0.02]),
                    aim: [0.26, 0.16, -0.94],
                    ..WREATH
                },
                Horn {
                    root: Head([0.72, 0.40, 0.08]),
                    aim: [0.62, 0.14, -0.76],
                    long: 0.14,
                    ..WREATH
                },
                Horn {
                    root: Head([0.96, 0.20, 0.24]),
                    aim: [0.88, 0.06, -0.46],
                    ..WREATH
                },
                Horn {
                    root: Head([0.80, 0.62, 1.38]),
                    aim: [0.56, 0.78, 0.18],
                    long: 0.08,
                    ..WREATH
                },
                Horn {
                    root: Head([0.60, 0.80, 1.64]),
                    aim: [0.44, 0.84, 0.30],
                    long: 0.07,
                    ..WREATH
                },
            ],
            beak: Some(Beak {
                from: [0.74, 0.78],
                past: [0.012, 0.0],
                hook: 0.035,
                broad: 0.6,
                thick: 0.010,
            }),
            childish: [1.45, 1.70],
            ..Dino::PLAIN
        }),
        scales: Scales {
            size: 0.026,
            ..PLAIN.scales
        },
        ..PLAIN
    }),
    coats: &[
        coats::ACORN_PACHYCEPHALOSAURUS,
        coats::COBALT_PACHYCEPHALOSAURUS,
        coats::PEACH_PACHYCEPHALOSAURUS,
    ],
    ..PARASAUROLOPHUS
};

/// The pteranodon, somewhat smaller than life, or its wings would span a street.
pub const PTERANODON: Species = Species {
    name: "pteranodon",
    family: Family::FlyingReptiles,
    page: &pages::PTERANODON,
    tall: 1.0,
    iris: [[0.86, 0.60, 0.16], [0.56, 0.30, 0.06]],
    pupil: Pupil::Round,
    scaled: Some(&Scaly {
        tail: [1.0, 1.0],
        toes: Toes {
            many: [4, 3],
            long: 2.0,
            thick: 0.40,
            spread: 34.0,
            claw: 0.60,
            arch: 0.12,
            ..TALONS
        },
        scales: Scales {
            size: 0.012,
            ..PLAIN.scales
        },
        dino: Some(&Dino {
            wing: Some(Wing {
                arm: [
                    [0.10, -0.20, -0.24],
                    [0.15, -0.36, 0.16],
                    [0.16, -0.50, -0.02],
                ],
                finger: 1.45,
                rises: [24.0, 16.0],
                deep: [0.50, 0.50, 0.56, 0.52],
                thick: 0.036,
            }),
            // The crest, a blade of bone behind the skull as long as the skull.
            horns: &[Horn {
                root: Head([0.0, 0.72, 0.45]),
                aim: [0.0, 0.16, -0.98],
                bend: [0.0, 0.16, 0.0],
                long: 0.80,
                thick: [0.105, 0.26],
                sharp: 0.80,
                grows: 0.75,
            }],
            beak: Some(Beak {
                from: [0.30, 0.31],
                past: [0.180, 0.165],
                hook: 0.0,
                broad: 0.0,
                thick: 0.004,
            }),
            childish: [0.95, 1.9],
            ..Dino::PLAIN
        }),
        ..PLAIN
    }),
    coats: &[
        coats::GULL_PTERANODON,
        coats::COBALT_PTERANODON,
        coats::DAWN_PTERANODON,
    ],
    ..TYRANNOSAURUS
};
