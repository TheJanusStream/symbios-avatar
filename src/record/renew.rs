//! An old four-legged body read as an animal of a species (#581).
//!
//! Before there were species, a dog, a cat or a horse was one body plan bent by
//! many axes. Such a record becomes the nearest species when it is read, so
//! nobody holds an old body and nothing has to be asked: which animal it is,
//! what coat it wears and in what colours, how large it stands, and how far each
//! of its measures was from the middle of its kind.
//!
//! **Whatever is made here is made again the next time**, on every machine that
//! reads the same record, until its owner saves it: no draw, no clock, and only
//! portable arithmetic.

use super::AvatarRecord;
use crate::animal::Traits;
use crate::animal::species::{self, Species};
use crate::animal::{coat, coats};
use crate::extras::Extra;
use crate::face::EyeParams;
use crate::plan::{
    Agouti, AnimalParams, Archetype, BodyPlan, Coat, CoatChannel, Composites, Family, Fantasy, Fur,
    OwnColours, Pattern, Pigment, QuadrupedParams, White,
};
use crate::texture::coat_colour;

/// The old body's withers over its record's height.
const WITHERS: f32 = 1.2;

/// From this height on, in metres at the withers, an old cat was a great one.
const GREAT_CAT: f32 = 0.75;

/// Up to this height an old horse is a pony.
const PONY: f32 = 1.34;

impl AvatarRecord {
    /// Makes an old four-legged body the nearest animal of a species; any other
    /// body stays as it is.
    pub(super) fn renew(&mut self) {
        let Archetype::Quadruped(mut old) = self.archetype else {
            return;
        };
        old.sanitize();
        let (animal, worn) = renewed(&old, &self.composites, &self.eyes);
        for piece in worn {
            if self.extras.iter().all(|own| own.kind != piece.kind) {
                self.extras.push(piece);
            }
        }
        self.archetype = Archetype::Animal(animal);
    }
}

/// The animal nearest to an old body, and what it wears of its own.
fn renewed(
    old: &QuadrupedParams,
    composites: &Composites,
    eyes: &EyeParams,
) -> (AnimalParams, Vec<Extra>) {
    let family = match old.hybrid {
        Some(other) if old.blend > 0.5 => other,
        _ => old.family,
    };
    let species = nearest(family, old);
    let coat = match family {
        Family::Dog => dogs_coat(species, &old.coat),
        Family::Cat => cats_coat(species, &old.coat),
        Family::Horse => horses_coat(&old.coat),
    };
    let mut animal = AnimalParams::of(species);
    if coat.name != species.coats[0].name {
        animal.coat = coat.name.into();
    }
    animal.colours = colours(&old.coat, coat);
    if *eyes != EyeParams::default() {
        animal.colours.iris = Some(eyes.inner);
    }
    animal.traits = traits(old, composites, eyes, species);
    animal.sanitize();
    (animal, worn(old, species))
}

/// Which species an old body comes nearest to.
fn nearest(family: Family, old: &QuadrupedParams) -> &'static Species {
    let withers = old.height * WITHERS;
    let coat = &old.coat;
    let name = match family {
        Family::Dog => {
            let red = coat.pigment == Pigment::Red && coat.agouti != Agouti::Wild;
            if old.ear_carriage < 0.25 {
                "retriever"
            } else if old.leg_length < -0.45 {
                "corgi"
            } else if red && old.muzzle_breadth < 0.25 && withers < 0.75 {
                "fox"
            } else {
                "wolf"
            }
        }
        Family::Cat if withers < GREAT_CAT => "house cat",
        Family::Cat => match coat.pattern {
            Pattern::Mackerel | Pattern::Blotched | Pattern::Brindle => "tiger",
            Pattern::Rosettes | Pattern::Spotted if coat.dilute => "snow leopard",
            Pattern::Rosettes | Pattern::Spotted => "leopard",
            _ if old.fur.mane > 0.0 || old.fur.ruff > 0.5 => "lion",
            _ => "lioness",
        },
        Family::Horse if old.ornaments.horn.is_some() => "unicorn",
        Family::Horse if withers < PONY => "pony",
        Family::Horse => "horse",
    };
    species::named(name).expect("a species of this build")
}

/// Whether a red coat ran to cream.
fn pale(coat: &Coat) -> bool {
    coat.dilute || coat.intensity < -0.35
}

fn dogs_coat(species: &Species, coat: &Coat) -> &'static coat::Coat {
    use Pigment::{Black, Liver, Red};
    let pied = matches!(coat.white, White::Piebald | White::Extreme);
    named(match species.name {
        "fox" if pied || pale(coat) => "arctic fox",
        "fox" => "red fox",
        "wolf" => match (coat.pigment, coat.agouti) {
            _ if coat.white == White::Extreme => "white wolf",
            _ if coat.merle => "blue merle",
            _ if pied || coat.white == White::Irish => "husky",
            (Red, _) if pale(coat) => "white wolf",
            (Red | Liver, _) => "brown wolf",
            (Black, Agouti::Solid) if !coat.dilute => "black wolf",
            (Black, Agouti::TanPoints) => "husky",
            (Black, _) => "grey wolf",
        },
        _ if coat.pattern == Pattern::Spotted => "spotted",
        _ if coat.merle => "blue merle",
        _ if pied => "patched",
        "corgi" if coat.pigment == Red => "red and white",
        _ if coat.agouti == Agouti::TanPoints => "tricolour",
        "corgi" => "tricolour",
        _ => match (coat.pigment, coat.agouti) {
            (Red, _) if pale(coat) => "cream",
            (Red, _) | (_, Agouti::Sable | Agouti::Bay) => "golden",
            (Liver, _) => "chocolate",
            (Black, Agouti::Wild) => "grey wolf",
            (Black, _) if coat.dilute => "slate",
            (Black, _) => "black",
        },
    })
}

fn cats_coat(species: &Species, coat: &Coat) -> &'static coat::Coat {
    use Pigment::Red;
    let striped = matches!(
        coat.pattern,
        Pattern::Mackerel | Pattern::Blotched | Pattern::Ticked | Pattern::Brindle
    );
    let white = coat.white == White::Extreme;
    named(match species.name {
        "tiger" if white || coat.dilute => "white tiger",
        "tiger" => "tiger",
        "snow leopard" => "snow leopard",
        "leopard" => "leopard",
        "lion" | "lioness" => match (coat.pigment, coat.agouti) {
            _ if white || pale(coat) => "white lion",
            (Pigment::Black, Agouti::Solid) => "black panther",
            _ => "tawny",
        },
        _ if white => "white",
        _ if coat.points => "siamese",
        _ if coat.tortie => "calico",
        _ if matches!(coat.pattern, Pattern::Rosettes | Pattern::Spotted) => "leopard",
        _ if coat.pigment == Red => "ginger",
        _ if striped || coat.agouti != Agouti::Solid => {
            if coat.dilute {
                "silver tabby"
            } else if coat.white == White::None {
                "tabby"
            } else {
                "tabby and white"
            }
        }
        _ if coat.white != White::None => "tuxedo",
        _ if coat.dilute => "slate",
        _ if coat.pigment == Pigment::Liver => "chocolate",
        _ => "black",
    })
}

fn horses_coat(coat: &Coat) -> &'static coat::Coat {
    use Pigment::{Black, Liver, Red};
    named(match (coat.pigment, coat.agouti) {
        _ if coat.white == White::Extreme => "white",
        (Black, _) if coat.white == White::Piebald => "piebald",
        _ if coat.white == White::Piebald => "skewbald",
        _ if matches!(coat.pattern, Pattern::Mackerel | Pattern::Blotched) => "zebra",
        _ if matches!(coat.pattern, Pattern::Spotted | Pattern::Rosettes) => "spotted",
        (Black, _) if coat.pattern == Pattern::Dapple || coat.roan => "dapple grey",
        (Red, _) if pale(coat) || coat.dun => "palomino",
        _ if coat.dun => "brown donkey",
        (Red, Agouti::Solid) | (Liver, _) => "chestnut",
        (Black, Agouti::Solid) if coat.dilute => "dapple grey",
        (Black, Agouti::Solid) => "black",
        _ => "bay",
    })
}

fn named(name: &str) -> &'static coat::Coat {
    coats::named(name).expect("a coat of this build")
}

/// The colours an old coat had been given, by a creator or by a palette no
/// animal grows; none of a natural one, which its new coat is painted in.
fn colours(old: &Coat, coat: &coat::Coat) -> OwnColours {
    let mut own = OwnColours::default();
    let picked = &old.colours;
    if old.fantasy != Fantasy::None || picked.dark.is_some() || picked.light.is_some() {
        let of = |channel| coat_colour(old, channel);
        let mix = |a: [f32; 3], b: [f32; 3], share: f32| {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
        };
        let (dark, light) = (of(CoatChannel::Dark), of(CoatChannel::Light));
        let banded = matches!(old.agouti, Agouti::Wild | Agouti::Sable | Agouti::Bay);
        let body = match old.pigment {
            _ if banded || old.points || old.dun => mix(light, dark, 0.15),
            Pigment::Red => light,
            _ => dark,
        };
        // A coat of patches lies in its dark on a ground of white.
        let patched = matches!(
            coat.name,
            "piebald" | "skewbald" | "patched" | "spotted" | "calico" | "zebra"
        );
        let deep = mix(dark, [0.0; 3], 0.45);
        (own.ground, own.dark) = if patched {
            (Some(of(CoatChannel::White)), Some(body))
        } else if body == dark {
            (Some(body), Some(deep))
        } else {
            (Some(body), Some(dark))
        };
        own.light = Some(match old.white {
            White::None => mix(light, [1.0; 3], 0.25),
            _ => of(CoatChannel::White),
        });
        own.warm = Some(mix(body, light, 0.40));
    } else {
        // How rich its red ran is what a natural coat was known by.
        let red = old.pigment == Pigment::Red || old.agouti != Agouti::Solid;
        let named = !matches!(coat.name, "white" | "white wolf" | "arctic fox" | "siamese");
        if red && named && old.intensity.abs() > 0.35 {
            let light = coat_colour(old, CoatChannel::Light);
            own.ground = Some(light);
            own.warm = Some(light.map(|part| part * 0.88));
        }
        if old.white != White::None {
            own.light = picked.white;
        }
        // Patches and spots stay in the pigment they were in.
        let marked = matches!(
            coat.name,
            "patched" | "spotted" | "leopard" | "piebald" | "skewbald"
        );
        if marked && (old.dilute || old.pigment != Pigment::Black) {
            own.dark = Some(coat_colour(old, CoatChannel::Dark));
        } else if coat.name == "patched" {
            own.dark = Some([0.13, 0.12, 0.12]);
        }
    }
    if old.fantasy != Fantasy::None || picked.leather.is_some() {
        own.leather = Some(coat_colour(old, CoatChannel::Leather));
    }
    own
}

/// How far an old body was from the middle of its kind, on the new sliders:
/// as far in the spread of a new roll as it was in that of an old one.
fn traits(
    old: &QuadrupedParams,
    composites: &Composites,
    eyes: &EyeParams,
    species: &Species,
) -> Traits {
    let middle = old.middle();
    let from = |value: f32, (mean, spread): (f32, f32), own: f32| {
        ((value - mean) * own / spread).clamp(-1.0, 1.0)
    };
    let mut traits = Traits {
        // Half of all rolls were drawn as cute as a cub's head on a grown
        // animal: only what was cuter than those is a young one.
        young: ((old.appeal - middle.appeal.0) * 0.55).clamp(0.0, 1.0),
        size: 0.0,
        heft: from(composites.mass, middle.mass, 0.24),
        long: from(old.body_length, middle.body_length, 0.16),
        legs: from(old.leg_length, middle.leg_length, 0.16),
        neck: from(old.neck_length, middle.neck_length, 0.16),
        head: from(old.head_size, middle.head_size, 0.14),
        muzzle: from(old.muzzle_length, middle.muzzle_length, 0.18),
        eyes: ((eyes.size - 0.5) * 0.6).clamp(-1.0, 1.0),
        ears: from(old.ear_size, middle.ear_size, 0.20),
        tail: from(old.tail_length, middle.tail_length, 0.22),
        fur: fur(&old.fur, species),
    };
    if species.name == "corgi" {
        // Its short legs are what it is.
        traits.legs = 0.0;
    }
    traits.size = size(species, traits, old.height * WITHERS);
    traits
}

/// How long the hair of an old body was, against that of its new species.
fn fur(old: &Fur, species: &Species) -> f32 {
    let grown = match species.family {
        species::Family::Horses => return (old.feathering * 0.4).clamp(0.0, 0.6),
        species::Family::Cats => (old.ruff + old.tail) / 2.0,
        _ => (old.ruff + old.tail + old.feathering) / 3.0,
    };
    // A third of a zone's full length is what a species' own coat stands for,
    // and most of the old ones were smooth.
    let over = grown - 0.30;
    (over * if over < 0.0 { 1.7 } else { 0.7 }).clamp(-0.55, 0.8)
}

/// The size slider that makes an animal stand `tall` metres at the withers, or
/// come as near to it as its species goes.
fn size(species: &Species, traits: Traits, tall: f32) -> f32 {
    let mut params = AnimalParams::of(species);
    params.traits = traits;
    let mut stands = |size: f32| {
        params.traits.size = size;
        params.animal().tall
    };
    let (mut low, mut high) = (-1.0, 1.0);
    for end in [low, high] {
        if (stands(end) - tall) * end <= 0.0 {
            return end;
        }
    }
    for _ in 0..12 {
        let middle = (low + high) / 2.0;
        if stands(middle) < tall {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

/// The horns and antlers an old body wore, and a mane or a tail in a colour of
/// its own. Fangs and tusks go: a species has its own teeth.
fn worn(old: &QuadrupedParams, species: &Species) -> Vec<Extra> {
    let mut worn = Vec::new();
    let horns = &old.ornaments;
    if let Some(horn) = &horns.horn {
        let mut piece = Extra::new("unicorn", "pearl");
        if horn.base != crate::plan::Ornament::UNICORN.base {
            (piece.colour, piece.tip) = (Some(horn.base), Some(horn.tip));
        }
        // A unicorn is born with a plain one.
        if species.name != "unicorn" || piece.colour.is_some() {
            worn.push(piece);
        }
    }
    if let Some(horn) = &horns.paired_horns {
        let style = if horn.curve < -0.4 {
            "ram"
        } else if horn.curve < 0.2 {
            "devil"
        } else {
            "bull"
        };
        let mut piece = Extra::new("horns", style);
        (piece.colour, piece.tip) = (Some(horn.base), Some(horn.tip));
        worn.push(piece);
    }
    if let Some(antlers) = &horns.antlers {
        let mut piece = Extra::new("antlers", if antlers.points > 3 { "stag" } else { "buck" });
        (piece.colour, piece.tip) = (Some(antlers.beam.base), Some(antlers.beam.tip));
        worn.push(piece);
    }
    for (kind, colour) in [
        ("mane", old.coat.colours.mane),
        ("brush", old.coat.colours.tail),
    ] {
        let own = species.born.iter().find(|own| own.kind == kind);
        if let (Some(own), Some(colour)) = (own, colour) {
            let mut piece = own.extra();
            piece.colour = Some(colour);
            piece.tip = Some(colour);
            worn.push(piece);
        }
    }
    worn
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Antlers, Ornament};

    /// A record as an older build wrote it, read by this one.
    fn read(old: QuadrupedParams) -> AvatarRecord {
        reread(&AvatarRecord::new("Old", Archetype::Quadruped(old)))
    }

    fn reread(record: &AvatarRecord) -> AvatarRecord {
        let text = serde_json::to_string(record).expect("it is written");
        serde_json::from_str(&text).expect("it is read")
    }

    fn animal(record: &AvatarRecord) -> &AnimalParams {
        match &record.archetype {
            Archetype::Animal(params) => params,
            other => panic!("still {other:?}"),
        }
    }

    /// An old body in the middle of its kind.
    fn middling(family: Family) -> QuadrupedParams {
        let mut old = QuadrupedParams {
            family,
            height: match family {
                Family::Dog => 0.58,
                Family::Cat => 0.40,
                Family::Horse => 1.45,
            },
            ..QuadrupedParams::default()
        };
        let middle = old.middle();
        old.body_length = middle.body_length.0;
        old.leg_length = middle.leg_length.0;
        old.neck_length = middle.neck_length.0;
        old.head_size = middle.head_size.0;
        old.tail_length = middle.tail_length.0;
        old.muzzle_length = middle.muzzle_length.0;
        old.ear_size = middle.ear_size.0;
        old.appeal = middle.appeal.0;
        old
    }

    #[test]
    fn every_rolled_old_body_becomes_an_animal_that_stays_what_it_became() {
        let mut met = std::collections::BTreeMap::<String, usize>::new();
        for seed in 0..600 {
            let mut old = AvatarRecord::rolled(
                "Old",
                Archetype::Quadruped(QuadrupedParams::default()),
                seed,
            );
            let Archetype::Quadruped(params) = old.archetype else {
                unreachable!("a beast was rolled")
            };
            old.name = format!("Old {seed}");
            let new = reread(&old);
            let own = animal(&new);
            assert!(own.is_understood(), "{seed}: {}", own.species);
            assert!(own.coat.is_empty() || coats::named(&own.coat).is_some());
            assert_eq!(
                (&new.name, new.seed, &new.locks),
                (&old.name, old.seed, &old.locks)
            );
            // Read, written and read again it is the same animal, and a record's
            // cleaning finds nothing to do on it.
            assert_eq!(reread(&new), new, "{seed}");
            let mut clean = new.clone();
            clean.sanitize();
            assert_eq!(clean, new, "{seed}");
            // As tall as it was, or as near as its species goes.
            let (tall, was) = (own.animal().tall, params.height * WITHERS);
            let limit = own.traits.size.abs() > 0.999;
            assert!(
                limit || (tall / was - 1.0).abs() < 0.03,
                "{seed}: a {} of {was} m stands {tall} m",
                own.species
            );
            *met.entry(own.species.clone()).or_default() += 1;
        }
        println!("{met:?}");
        for name in [
            "wolf",
            "fox",
            "retriever",
            "corgi",
            "house cat",
            "horse",
            "pony",
        ] {
            assert!(
                met.get(name).is_some_and(|many| *many > 5),
                "{name}: {met:?}"
            );
        }
    }

    #[test]
    fn whatever_an_old_coat_was_there_is_a_new_one_for_it() {
        let mut coats = vec![Coat::default()];
        let mut spread = |set: &[&dyn Fn(&mut Coat)]| {
            coats = coats
                .iter()
                .flat_map(|coat| {
                    set.iter().map(|change| {
                        let mut coat = *coat;
                        change(&mut coat);
                        coat
                    })
                })
                .collect();
        };
        spread(&[
            &|own| own.pigment = Pigment::Black,
            &|own| own.pigment = Pigment::Liver,
            &|own| own.pigment = Pigment::Red,
        ]);
        spread(&[
            &|own| own.agouti = Agouti::Solid,
            &|own| own.agouti = Agouti::Sable,
            &|own| own.agouti = Agouti::Wild,
            &|own| own.agouti = Agouti::TanPoints,
            &|own| own.agouti = Agouti::Bay,
        ]);
        spread(&[
            &|own| own.pattern = Pattern::None,
            &|own| own.pattern = Pattern::Mackerel,
            &|own| own.pattern = Pattern::Spotted,
            &|own| own.pattern = Pattern::Rosettes,
            &|own| own.pattern = Pattern::Dapple,
        ]);
        spread(&[
            &|own| own.white = White::None,
            &|own| own.white = White::Socks,
            &|own| own.white = White::Irish,
            &|own| own.white = White::Piebald,
            &|own| own.white = White::Extreme,
        ]);
        spread(&[
            &|_| {},
            &|own| own.dilute = true,
            &|own| own.points = true,
            &|own| own.merle = true,
            &|own| own.roan = true,
            &|own| own.dun = true,
            &|own| own.tortie = true,
        ]);
        // Each on a small body and on a large one, with ears that hang and that
        // stand: every species there is for an old one.
        for coat in coats {
            for family in [Family::Dog, Family::Cat, Family::Horse] {
                for (height, ears) in [(0.3, -1.0), (0.4, 1.0), (1.4, 1.0)] {
                    let mut old = middling(family);
                    (old.height, old.ear_carriage, old.coat) = (height, ears, coat);
                    let (own, _) = renewed(&old, &Composites::default(), &EyeParams::default());
                    assert!(own.is_understood());
                }
            }
        }
    }

    #[test]
    fn a_saved_cat_keeps_its_stripes_its_socks_and_its_eyes() {
        // As a page saved it: a tabby in white socks, a little cuter than none.
        let text = r#"{
            "name": "Tabby",
            "archetype": {
                "$type": "network.symbios.avatar.defs#quadruped",
                "family": "cat", "height": 464, "appeal": 800, "tailLength": 647,
                "coat": { "agouti": "wild", "pattern": "mackerel", "pigment": "black", "white": "socks" }
            },
            "eyes": { "inner": [685, 695, 215], "outer": [446, 453, 140], "size": 300 },
            "seed": "12", "locks": 4
        }"#;
        let read: AvatarRecord = serde_json::from_str(text).expect("it is read");
        let own = animal(&read);
        assert_eq!(
            (own.species.as_str(), own.coat.as_str()),
            ("house cat", "tabby and white")
        );
        assert_eq!(own.colours.iris, Some([0.685, 0.695, 0.215]));
        assert!(own.colours.ground.is_none(), "a natural coat is painted");
        assert_eq!(read.seed, 12);
    }

    #[test]
    fn the_middle_of_each_old_kind_is_the_middle_of_its_species() {
        for (family, name) in [
            (Family::Dog, "retriever"),
            (Family::Cat, "house cat"),
            (Family::Horse, "horse"),
        ] {
            let read = read(middling(family));
            let own = animal(&read);
            assert_eq!(own.species, name);
            let mut traits = own.traits;
            assert!(traits.young < 0.05, "{name}: {traits:?}");
            // An old one without any fur was smoother than a species is.
            traits.fur = 0.0;
            for slider in &mut traits.sliders()[1..] {
                assert!(slider.abs() < 0.45, "{name}: {:?}", own.traits);
            }
        }
    }

    #[test]
    fn what_an_old_body_wore_and_was_dyed_comes_along() {
        let mut old = middling(Family::Horse);
        old.ornaments.horn = Some(Ornament::UNICORN);
        old.coat.colours.mane = Some([0.5, 0.2, 0.6]);
        old.coat.fantasy = Fantasy::Sky;
        let unicorn = read(old);
        assert_eq!(animal(&unicorn).species, "unicorn");
        assert!(animal(&unicorn).colours.ground.is_some());
        let kinds: Vec<_> = unicorn
            .extras
            .iter()
            .map(|own| (own.kind.as_str(), own.colour))
            .collect();
        assert_eq!(kinds, [("mane", Some([0.5, 0.2, 0.6]))]);

        let mut old = middling(Family::Cat);
        old.ornaments.antlers = Some(Antlers::default());
        old.ornaments.paired_horns = Some(Ornament::RAM);
        old.ornaments.tusks = Some(Ornament::RAM);
        let kinds: Vec<_> = read(old)
            .extras
            .into_iter()
            .map(|own| (own.kind, own.style))
            .collect();
        assert_eq!(
            kinds,
            [
                ("horns".into(), "ram".into()),
                ("antlers".into(), "stag".into())
            ]
        );
    }

    #[test]
    fn an_old_share_code_gives_the_new_animal_and_other_bodies_are_left_alone() {
        let old = AvatarRecord::new("Old", Archetype::Quadruped(middling(Family::Cat)));
        let read = AvatarRecord::from_share_code("New", &old.share_code()).expect("it is read");
        assert_eq!(animal(&read).species, "house cat");
        let mut over = AvatarRecord::default();
        over.apply_share_code(&old.share_code())
            .expect("it is read");
        assert_eq!(over.archetype, read.archetype);

        for kept in [
            AvatarRecord::default(),
            AvatarRecord::new(
                "Bird",
                Archetype::Winged(crate::plan::WingedParams::default()),
            ),
        ] {
            assert_eq!(reread(&kept).archetype, kept.archetype);
        }
    }
}
