//! Who is more than human in a rolled population, and as what.
//!
//! Most people are people: one in [`ONE_IN`] is somebody else. Horns, a tail
//! and scales drawn one by one would be a costume box, so a **kin** is drawn
//! first - an elf, a faun, somebody half machine - and the pieces follow from
//! it: what every one of them has, and what some do.

use super::{Extra, animal_kinds, kinds};
use crate::plan::Rolls;

/// One in how many rolled people is of another kin.
const ONE_IN: f64 = 14.0;

/// How far a rolled piece differs from its design: the spread of each slider
/// that means something to it, and the furthest it goes.
const SPREAD: (f32, f32) = (0.40, 1.3);

/// One piece a kin wears.
struct Part {
    kind: &'static str,
    /// One of these, each as likely.
    styles: &'static [&'static str],
    /// How many of the kin have it, of a hundred.
    of_hundred: u8,
    dye: Dye,
}

/// Where a rolled piece takes its colour from.
#[derive(Clone, Copy)]
enum Dye {
    /// The design's own.
    Design,
    /// The one colour everything of its wearer's kind has ([`Kin::colours`]):
    /// a dragon's tail is as red as its scales.
    Kin,
    /// The wearer's hair: a cat's ears are its own fur.
    Hair,
}

/// A part all of a kin have.
const fn always(kind: &'static str, styles: &'static [&'static str]) -> Part {
    often(100, kind, styles)
}

/// A part some of a kin have.
const fn often(of_hundred: u8, kind: &'static str, styles: &'static [&'static str]) -> Part {
    Part {
        kind,
        styles,
        of_hundred,
        dye: Dye::Design,
    }
}

impl Part {
    const fn dyed(self, dye: Dye) -> Self {
        Self { dye, ..self }
    }
}

struct Kin {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "its name is for whoever reads a test's report")
    )]
    name: &'static str,
    /// How common it is among the others.
    share: f32,
    /// The colours in sRGB its kind comes in, for the parts that ask.
    colours: &'static [[f32; 3]],
    parts: &'static [Part],
}

const EMBERS: &[[f32; 3]] = &[
    [0.70, 0.18, 0.15],
    [0.52, 0.24, 0.58],
    [0.27, 0.34, 0.62],
    [0.36, 0.30, 0.34],
];
const MOSSES: &[[f32; 3]] = &[[0.38, 0.55, 0.30], [0.47, 0.57, 0.40], [0.30, 0.45, 0.36]];
const SEAS: &[[f32; 3]] = &[[0.22, 0.56, 0.58], [0.26, 0.42, 0.66], [0.40, 0.62, 0.55]];
const DRAGONS: &[[f32; 3]] = &[
    [0.55, 0.12, 0.10],
    [0.20, 0.38, 0.20],
    [0.16, 0.30, 0.48],
    [0.20, 0.19, 0.24],
    [0.62, 0.46, 0.20],
    [0.62, 0.64, 0.68],
];

const KINS: &[Kin] = &[
    Kin {
        name: "elf",
        share: 5.0,
        colours: &[],
        parts: &[
            always("ears", &["elf"]),
            often(30, "crown", &["circlet", "laurel", "flowers"]),
            often(25, "tattoo", &["constellation", "runes"]),
        ],
    },
    Kin {
        name: "imp",
        share: 3.0,
        colours: EMBERS,
        parts: &[
            always("horns", &["devil", "goat", "stubs", "oni"]),
            often(80, "tail", &["devil"]),
            often(60, "skin", &["tinted"]).dyed(Dye::Kin),
            often(60, "eyes", &["slit", "ember", "goat"]),
            often(50, "teeth", &["fangs"]),
            often(45, "feet", &["fiend", "cloven"]),
            often(20, "spell", &["fire"]),
        ],
    },
    Kin {
        name: "dragonkin",
        share: 2.5,
        colours: DRAGONS,
        parts: &[
            always("horns", &["dragon", "ram"]),
            always("scales", &["dragon", "lizard"]).dyed(Dye::Kin),
            always("eyes", &["slit"]),
            often(80, "tail", &["dragon"]).dyed(Dye::Kin),
            often(30, "wings", &["dragon"]).dyed(Dye::Kin),
            often(40, "spines", &["plates"]).dyed(Dye::Kin),
            often(55, "feet", &["dragon"]).dyed(Dye::Kin),
        ],
    },
    Kin {
        name: "fae",
        share: 2.5,
        colours: &[],
        parts: &[
            always("wings", &["fairy", "butterfly", "morpho", "dragonfly"]),
            often(60, "antennae", &["butterfly", "moth"]),
            often(50, "ears", &["elf"]),
            often(25, "aura", &["petals", "motes"]),
            often(15, "familiar", &["wisp"]),
        ],
    },
    Kin {
        name: "angel",
        share: 1.5,
        colours: &[],
        parts: &[
            always("wings", &["angel"]),
            often(70, "halo", &["ring", "rays"]),
        ],
    },
    Kin {
        name: "raven",
        share: 1.5,
        colours: &[],
        parts: &[
            always("wings", &["raven"]),
            often(60, "facepaint", &["kohl", "bars"]),
            often(45, "feet", &["bird"]),
        ],
    },
    Kin {
        name: "faun",
        share: 2.5,
        colours: &[],
        parts: &[
            always("antlers", &["stag", "buck", "blossom", "leaves"]),
            always("ears", &["deer"]),
            often(70, "spots", &["fawn"]),
            often(75, "feet", &["cloven"]).dyed(Dye::Hair),
        ],
    },
    Kin {
        name: "cat",
        share: 2.5,
        colours: &[],
        parts: &[
            always("ears", &["cat"]).dyed(Dye::Hair),
            always("tail", &["cat"]).dyed(Dye::Hair),
            often(60, "eyes", &["slit"]),
            often(30, "stripes", &["tiger"]),
            often(40, "feet", &["cat"]).dyed(Dye::Hair),
        ],
    },
    Kin {
        name: "fox",
        share: 2.0,
        colours: &[],
        parts: &[
            always("ears", &["fox"]),
            always("tail", &["fox"]),
            often(35, "facepaint", &["claws"]),
            often(30, "feet", &["wolf"]),
        ],
    },
    Kin {
        name: "wolf",
        share: 1.5,
        colours: &[],
        parts: &[
            always("ears", &["wolf"]).dyed(Dye::Hair),
            always("tail", &["wolf"]).dyed(Dye::Hair),
            often(60, "teeth", &["fangs"]),
            often(50, "feet", &["wolf"]).dyed(Dye::Hair),
        ],
    },
    Kin {
        name: "vampire",
        share: 2.0,
        colours: &[],
        parts: &[
            always("teeth", &["fangs"]),
            often(50, "skin", &["undead"]),
            often(70, "eyes", &["ember", "slit"]),
            often(25, "wings", &["bat"]),
            often(45, "cape", &["tattered", "royal"]),
            often(20, "familiar", &["bat"]),
        ],
    },
    Kin {
        name: "sea",
        share: 2.0,
        colours: SEAS,
        parts: &[
            always("ears", &["fin"]).dyed(Dye::Kin),
            always("scales", &["fish"]).dyed(Dye::Kin),
            often(80, "fins", &["sea", "arms"]).dyed(Dye::Kin),
            often(50, "eyes", &["rings", "slit"]),
        ],
    },
    Kin {
        name: "orc",
        share: 2.0,
        colours: MOSSES,
        parts: &[
            always("teeth", &["tusks", "boar"]),
            always("skin", &["tinted"]).dyed(Dye::Kin),
            often(75, "ears", &["goblin"]),
            often(40, "facepaint", &["claws", "bars", "mask"]),
        ],
    },
    Kin {
        name: "machine",
        share: 3.0,
        colours: &[],
        parts: &[
            always("tech", &["eyepiece", "visor", "plates", "headset"]),
            often(55, "tattoo", &["circuits"]),
            often(40, "limbs", &["elbows", "knees", "bracers"]),
            often(35, "eyes", &["robot"]),
            often(15, "machines", &["jetpack", "drones", "core"]),
            often(45, "feet", &["robot", "blades"]),
        ],
    },
    Kin {
        name: "stone",
        share: 1.5,
        colours: &[],
        parts: &[
            always("skin", &["stone", "jade"]),
            always("cracks", &["gold", "lava", "ice"]),
            often(50, "crystals", &["crest", "temples", "horns"]),
            often(50, "eyes", &["blank", "ember"]),
        ],
    },
    Kin {
        name: "spirit",
        share: 1.5,
        colours: &[],
        parts: &[
            always("skin", &["spirit"]),
            often(70, "aura", &["motes", "runes", "snow"]),
            often(50, "halo", &["stones", "stars"]),
            often(70, "eyes", &["blank", "sparkle"]),
            often(40, "flames", &["spirit", "void"]),
            often(25, "familiar", &["wisp"]),
        ],
    },
    Kin {
        name: "marked",
        share: 4.0,
        colours: &[],
        parts: &[
            always("tattoo", &["runes", "tribal", "constellation"]),
            often(25, "brow", &["gem", "rune"]),
            often(30, "spell", &["runes", "fire", "frost"]),
            often(20, "familiar", &["book"]),
            often(20, "cape", &["tattered", "royal"]),
        ],
    },
    Kin {
        name: "painted",
        share: 3.0,
        colours: &[],
        parts: &[always("facepaint", &["festival", "half", "tears", "kohl"])],
    },
];

/// What a rolled person wears that nobody is born with: nothing, as a rule.
/// `hair` is the colour of theirs, in sRGB.
pub(crate) fn roll(rolls: &Rolls, hair: [f32; 3]) -> Vec<Extra> {
    if !rolls.chance("extras.any", 1.0 / ONE_IN) {
        return Vec::new();
    }
    let shares: Vec<f32> = KINS.iter().map(|kin| kin.share).collect();
    dressed(&KINS[rolls.pick("extras.kin", &shares)], rolls, hair)
}

/// One in how many rolled animals that are of a real species is a fable.
const ONE_FABLE_IN: f64 = 12.0;

/// What a fox, a cat or a horse out of a fable has.
const FABLES: &[Kin] = &[
    Kin {
        name: "winged",
        share: 3.0,
        colours: &[],
        parts: &[always("wings", &["angel", "raven", "hawk", "phoenix"])],
    },
    Kin {
        name: "horned",
        share: 2.0,
        colours: &[],
        parts: &[
            always("horns", &["ram", "goat", "spiral", "bull"]),
            often(25, "mane", &["standing"]),
        ],
    },
    Kin {
        name: "forest spirit",
        share: 2.5,
        colours: &[],
        parts: &[
            always("antlers", &["stag", "buck", "blossom", "leaves"]),
            often(20, "halo", &["stones", "stars"]),
        ],
    },
    Kin {
        name: "one-horned",
        share: 1.5,
        colours: &[],
        parts: &[
            always("unicorn", &["pearl", "crystal"]),
            often(50, "mane", &["falling"]),
        ],
    },
    Kin {
        name: "sprite",
        share: 2.0,
        colours: &[],
        parts: &[
            always(
                "wings",
                &["butterfly", "morpho", "moth", "fairy", "dragonfly"],
            ),
            often(60, "antennae", &["moth", "butterfly"]),
        ],
    },
    Kin {
        name: "dragonblood",
        share: 2.0,
        colours: DRAGONS,
        parts: &[
            always("wings", &["dragon", "bat", "demon"]).dyed(Dye::Kin),
            often(70, "horns", &["dragon", "devil"]),
            often(50, "spines", &["plates", "spikes"]).dyed(Dye::Kin),
        ],
    },
    Kin {
        name: "crystal",
        share: 1.0,
        colours: &[],
        parts: &[
            always("spines", &["crystals"]),
            often(70, "crystals", &["crest", "horns", "temples"]),
        ],
    },
];

/// The pieces of a rolled animal: none for most.
pub(crate) fn fable(rolls: &Rolls) -> Vec<Extra> {
    if !rolls.chance("extras.any", 1.0 / ONE_FABLE_IN) {
        return Vec::new();
    }
    let shares: Vec<f32> = FABLES.iter().map(|kin| kin.share).collect();
    let own = &FABLES[rolls.pick("extras.kin", &shares)];
    dressed(own, rolls, [0.5; 3])
}

/// One of a kin. Every draw is named for the piece it is about, so a new part
/// moves nothing on the others.
fn dressed(kin: &Kin, rolls: &Rolls, hair: [f32; 3]) -> Vec<Extra> {
    let one_of = |name: String, count: usize| rolls.pick(&name, &vec![1.0; count]);
    let mut pieces = Vec::new();
    for part in kin.parts {
        let kind = part.kind;
        if !rolls.chance(
            &format!("extras.{kind}"),
            f64::from(part.of_hundred) / 100.0,
        ) {
            continue;
        }
        let style = part.styles[one_of(format!("extras.{kind}.style"), part.styles.len())];
        let mut piece = Extra::new(kind, style);
        let design = kinds()
            .chain(animal_kinds())
            .find(|known| known.name == kind)
            .and_then(|known| known.style(style));
        for (slider, _) in design.map_or(&[][..], |design| design.sliders) {
            let name = format!("extras.{kind}.{slider:?}");
            *piece.at_mut(*slider) = rolls.shape(&name, 0.0, SPREAD.0, (-SPREAD.1, SPREAD.1));
        }
        piece.colour = match part.dye {
            Dye::Design => None,
            Dye::Kin => Some(kin.colours[one_of("extras.kin.colour".into(), kin.colours.len())]),
            Dye::Hair => Some(hair),
        };
        // The inside of an ear is skin, whatever its fur.
        if matches!(part.dye, Dye::Hair) && kind == "ears" {
            piece.tip = design.map(|design| design.tip);
        }
        piece.sanitize();
        pieces.push(piece);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kin_wears_only_what_the_catalogue_has() {
        for kin in KINS {
            for part in kin.parts {
                let dyed = matches!(part.dye, Dye::Kin);
                assert!(!dyed || !kin.colours.is_empty(), "{}: no colours", kin.name);
                let kind = kinds().find(|kind| kind.name == part.kind);
                let kind = kind.unwrap_or_else(|| panic!("{}: no kind {}", kin.name, part.kind));
                for style in part.styles {
                    assert!(
                        kind.style(style).is_some(),
                        "{}: no {} {style}",
                        kin.name,
                        part.kind
                    );
                }
            }
        }
    }

    #[test]
    fn most_people_are_people() {
        let others = (0..4000)
            .filter(|&seed| !roll(&Rolls::new(seed), [0.3, 0.2, 0.1]).is_empty())
            .count();
        let expected = 4000.0 / ONE_IN;
        assert!(
            (others as f64 - expected).abs() < 60.0,
            "{others} of 4000 are of another kin"
        );
    }

    #[test]
    fn a_kin_is_the_same_on_every_roll_of_a_seed() {
        for seed in 0..200 {
            assert_eq!(
                roll(&Rolls::new(seed), [0.3, 0.2, 0.1]),
                roll(&Rolls::new(seed), [0.3, 0.2, 0.1])
            );
        }
    }

    #[test]
    fn a_fable_has_only_what_fits_an_animal() {
        for kin in FABLES {
            for part in kin.parts {
                let kind = animal_kinds().find(|kind| kind.name == part.kind);
                let kind = kind.unwrap_or_else(|| panic!("{}: no {}", kin.name, part.kind));
                for style in part.styles {
                    assert!(kind.style(style).is_some(), "{} {style}", part.kind);
                }
            }
        }
    }

    #[test]
    fn most_animals_are_of_this_world() {
        let fables = (0..4000).filter(|&seed| !fable(&Rolls::new(seed)).is_empty());
        let expected = 4000.0 / ONE_FABLE_IN;
        let count = fables.count();
        assert!((count as f64 - expected).abs() < 70.0, "{count} of 4000");
    }
}
