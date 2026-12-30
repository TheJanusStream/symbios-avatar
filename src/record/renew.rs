//! An old four-legged body, or an old bird, bat or glider, read as an animal of a
//! species (#581).
//!
//! Before there were species, a dog, a cat or a horse was one body plan bent by
//! many axes, and so was a bird. Such a record becomes the nearest species when it is read, so
//! nobody holds an old body and nothing has to be asked: which animal it is,
//! what coat it wears and in what colours, how large it stands, and how far each
//! of its measures was from the middle of its kind.
//!
//! **Whatever is made here is made again the next time**, on every machine that
//! reads the same record, until its owner saves it: no draw, no clock, and only
//! portable arithmetic.
//!
//! Bats and gliders were of the birds' plan: which of the three a cross of them
//! was, the one that led it says.

use super::old::{
    Agouti, Beast, BirdKind, Coat, Family, Fantasy, Flier, Fur, Horn, Old, Order, Pattern, Pigment,
    Plumage, White,
};
use super::{AvatarRecord, given_eyes};
use crate::animal::Traits;
use crate::animal::species::{self, Species};
use crate::animal::{coat, coats};
use crate::extras::Extra;
use crate::face::EyeParams;
use crate::plan::{AnimalParams, Archetype, BodyPlan, Composites, OwnColours};

/// The old body's withers over its record's height.
const WITHERS: f32 = 1.2;

/// From this height on, in metres at the withers, an old cat was a great one.
const GREAT_CAT: f32 = 0.75;

/// Up to this height an old horse is a pony.
const PONY: f32 = 1.34;

impl AvatarRecord {
    /// Makes an old body on four legs or with wings the nearest animal of a
    /// species; a person stays as they are.
    ///
    /// One whose fields do not read stays as it was written, a body this build does
    /// not know.
    pub(super) fn renew(&mut self) {
        if let Archetype::Unknown { type_name, fields } = &self.archetype
            && let Some(old) = Old::read(type_name, fields)
        {
            self.become_new(&old);
        }
    }

    /// Makes this record's body the animal nearest to `old`, which had this record's
    /// composites and its eyes.
    pub(super) fn become_new(&mut self, old: &Old) {
        let animal = match old {
            Old::Flier(old) => match old.leading() {
                Order::Bird => bird(old, &self.composites, &self.eyes),
                leading => webbed(old, leading, &self.composites, &self.eyes),
            },
            Old::Beast(old) => {
                let (animal, worn) = renewed(old, &self.composites, &self.eyes);
                for piece in worn {
                    if self.extras.iter().all(|own| own.kind != piece.kind) {
                        self.extras.push(piece);
                    }
                }
                animal
            }
        };
        self.archetype = Archetype::Animal(animal);
    }
}

/// The animal nearest to an old body, and what it wears of its own.
fn renewed(old: &Beast, composites: &Composites, eyes: &EyeParams) -> (AnimalParams, Vec<Extra>) {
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

/// The bird nearest to an old one.
fn bird(old: &Flier, composites: &Composites, eyes: &EyeParams) -> AnimalParams {
    let (kind, which, natural) = feathered(old);
    let (name, coat, mut colours) = plumed(kind, which, &old.plumage, natural);
    let species = species::named(name).expect("a species of this build");
    let coat = named(coat);
    let mut animal = AnimalParams::of(species);
    if coat.name != species.coats[0].name {
        animal.coat = coat.name.into();
    }
    // Its own eyes, unless they are the ones every bird of its plan was given.
    let given = given_eyes(old);
    if ![EyeParams::default().inner, given.inner].contains(&eyes.inner) {
        colours.iris = Some(eyes.inner);
    }
    animal.colours = colours;
    animal.marks = old.plumage.marks;
    let middle = old.middle();
    animal.traits = Traits {
        young: old.young(),
        heft: from(composites.mass, middle.mass, 0.24),
        legs: from(old.leg_length, middle.leg_length, 0.16),
        neck: from(old.neck_length, middle.neck_length, 0.16),
        head: from(old.head_size, middle.head_size, 0.14),
        muzzle: from(old.beak_length, middle.muzzle_length, 0.18),
        eyes: ((eyes.size - 0.5) * 0.6).clamp(-1.0, 1.0),
        tail: from(old.tail_length, middle.tail_length, 0.22),
        ..Traits::default()
    };
    // Its size was its length from the bill to the root of the tail; this is how
    // high it stood, measured on the old bodies.
    let tall = old.size * 1.11 * (1.0 + 0.065 * old.appeal);
    animal.traits.size = size(species, animal.traits, tall);
    animal.sanitize();
    animal
}

/// From this size on, in metres from the nose to the root of the tail, an old bat
/// was a flying fox.
const FLYING_FOX: f32 = 0.55;

/// The bat or the glider nearest to an old one that `leading` led.
fn webbed(old: &Flier, leading: Order, composites: &Composites, eyes: &EyeParams) -> AnimalParams {
    let species = species::named(match leading {
        Order::Glider => "sugar glider",
        _ if old.size >= FLYING_FOX => "fruit bat",
        _ => "mouse-eared bat",
    })
    .expect("a species of this build");
    let mut animal = AnimalParams::of(species);
    // One that wore its family's own coat wears its species'.
    if let Some(own) = old.coat.filter(|own| *own != leading.default_coat()) {
        let coat = match leading {
            Order::Glider if pale(&own) => "moonlight",
            Order::Glider if own.pigment != Pigment::Black => "honey glider",
            _ => species.coats[0].name,
        };
        if coat != species.coats[0].name {
            animal.coat = coat.into();
        }
        animal.colours = colours(&own, named(coat));
        // The coats these were drawn from were dyed whole or not at all.
        if animal.colours == OwnColours::default() && coat == species.coats[0].name {
            let shades = own.shades();
            animal.colours.ground = Some(shades.dark);
            animal.colours.light = Some(shades.light);
        }
        animal.marks = own.marks;
    }
    let given = given_eyes(old);
    if ![EyeParams::default().inner, given.inner].contains(&eyes.inner) {
        animal.colours.iris = Some(eyes.inner);
    }
    let middle = old.middle();
    animal.traits = Traits {
        young: old.young(),
        heft: from(composites.mass, middle.mass, 0.24),
        legs: from(old.leg_length, middle.leg_length, 0.16),
        neck: from(old.neck_length, middle.neck_length, 0.16),
        head: from(old.head_size, middle.head_size, 0.14),
        eyes: ((eyes.size - 0.5) * 0.6).clamp(-1.0, 1.0),
        tail: from(old.tail_length, middle.tail_length, 0.22),
        ..Traits::default()
    };
    // As long from the nose to the root of the tail as it was: how high at the
    // withers one stands against that.
    let stands = if leading == Order::Glider { 0.48 } else { 0.56 };
    animal.traits.size = size(species, animal.traits, old.size * stands);
    animal.sanitize();
    animal
}

/// Which kind of bird an old one was, which palette of that kind it wore or came
/// nearest to, and whether it is that one unchanged.
///
/// Its disc says whether it was an owl. A beak alone does not always tell the
/// other three apart, their rolls overlap, but a plumage nobody changed does.
fn feathered(old: &Flier) -> (BirdKind, usize, bool) {
    let own = old.bird_kind();
    let mut kinds = vec![own];
    if own != BirdKind::Owl {
        kinds.extend([BirdKind::Parrot, BirdKind::Crow, BirdKind::Songbird]);
    }
    for kind in kinds {
        if let (which, true) = old.plumage.nearest(kind) {
            return (kind, which, true);
        }
    }
    (own, old.plumage.nearest(own).0, false)
}

/// The species and the coat for a palette of the old birds, in the order
/// `plumage::palettes` has them, and the colours that go over that coat: those a
/// creator gave it, or those of a bird that has no coat of its own among the new.
fn plumed(
    kind: BirdKind,
    which: usize,
    old: &Plumage,
    natural: bool,
) -> (&'static str, &'static str, OwnColours) {
    // Ground, dark, light and warm: what a coat paints with each is its own.
    let inks = |ground, dark, light, warm| OwnColours {
        ground,
        dark,
        light,
        warm,
        ..OwnColours::default()
    };
    let (head, upper) = (Some(old.head), Some(old.upper));
    let (under, flight) = (Some(old.under), Some(old.flight));
    let (mark, ruff, tail) = (Some(old.mark), Some(old.ruff), Some(old.tail));
    let deep = Some(old.flight.map(|part| part * 0.45));
    let owlish = inks(upper, ruff, under, None);
    // Whether the coat named is that bird's own, and what a changed one keeps.
    let (species, coat, own, colours) = match (kind, which) {
        // A barn owl and a snowy owl; a great grey one; a little and a tawny owl.
        (BirdKind::Owl, 2) => ("barn owl", "barn owl", true, inks(upper, deep, under, mark)),
        (BirdKind::Owl, 3) => (
            "snowy owl",
            "snowy owl",
            true,
            inks(upper, mark, under, None),
        ),
        (BirdKind::Owl, 4) => ("eagle owl", "eagle owl", false, owlish),
        (BirdKind::Owl, _) => ("eagle owl", "eagle owl", true, owlish),
        // A jackdaw with its grey nape; a hooded crow; a magpie; the black ones.
        (BirdKind::Crow, 2) if natural => ("raven", "raven", false, inks(None, None, head, None)),
        (BirdKind::Crow, 3) => ("magpie", "magpie", false, inks(head, None, under, flight)),
        (BirdKind::Crow, 4) => ("magpie", "magpie", true, inks(head, None, under, flight)),
        (BirdKind::Crow, _) => ("raven", "raven", true, inks(upper, flight, head, None)),
        // The two macaws; a cockatoo; a lorikeet, a budgerigar and a grey parrot.
        (BirdKind::Parrot, 0) => (
            "macaw",
            "scarlet macaw",
            true,
            inks(upper, None, None, mark),
        ),
        (BirdKind::Parrot, 1) => ("macaw", "blue macaw", true, inks(upper, None, None, under)),
        (BirdKind::Parrot, 5) => (
            "cockatoo",
            "sulphur-crested cockatoo",
            true,
            inks(upper, None, under, tail),
        ),
        (BirdKind::Parrot, 4) => (
            // The green parrot's brow is blue whatever its colours; this is plain.
            "parrot",
            "sulphur-crested cockatoo",
            false,
            inks(upper, None, under, head),
        ),
        (BirdKind::Parrot, _) => (
            "parrot",
            "green parrot",
            false,
            inks(upper, flight, under, head),
        ),
        // A robin; a sparrow; a cardinal, red all over; a blue tit; a thrush.
        (BirdKind::Songbird, 1) => ("songbird", "robin", true, inks(upper, flight, None, under)),
        (BirdKind::Songbird, 2) => ("songbird", "sparrow", true, inks(upper, mark, under, head)),
        (BirdKind::Songbird, 3) => ("songbird", "robin", false, inks(upper, flight, under, head)),
        (BirdKind::Songbird, 4) => ("songbird", "blue tit", true, inks(upper, None, None, under)),
        (BirdKind::Songbird, 5) => ("songbird", "sparrow", false, inks(upper, mark, under, head)),
        (BirdKind::Songbird, _) => (
            "songbird",
            "bluebird",
            true,
            inks(upper, flight, None, under),
        ),
    };
    let painted = natural && own;
    (
        species,
        coat,
        if painted {
            OwnColours::default()
        } else {
            colours
        },
    )
}

/// How far `value` lay from the middle of its kind, on a new slider: as far in
/// the spread of a new roll as it was in that of an old one.
fn from(value: f32, (mean, spread): (f32, f32), own: f32) -> f32 {
    ((value - mean) * own / spread).clamp(-1.0, 1.0)
}

/// Which species an old body comes nearest to.
fn nearest(family: Family, old: &Beast) -> &'static Species {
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
    let shades = old.shades();
    if old.fantasy != Fantasy::None || picked.dark.is_some() || picked.light.is_some() {
        let mix = |a: [f32; 3], b: [f32; 3], share: f32| {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
        };
        let (dark, light) = (shades.dark, shades.light);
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
            (Some(shades.white), Some(body))
        } else if body == dark {
            (Some(body), Some(deep))
        } else {
            (Some(body), Some(dark))
        };
        own.light = Some(match old.white {
            White::None => mix(light, [1.0; 3], 0.25),
            _ => shades.white,
        });
        own.warm = Some(mix(body, light, 0.40));
    } else {
        // How rich its red ran is what a natural coat was known by.
        let red = old.pigment == Pigment::Red || old.agouti != Agouti::Solid;
        let named = !matches!(coat.name, "white" | "white wolf" | "arctic fox" | "siamese");
        if red && named && old.intensity.abs() > 0.35 {
            let light = shades.light;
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
            own.dark = Some(shades.dark);
        } else if coat.name == "patched" {
            own.dark = Some([0.13, 0.12, 0.12]);
        }
    }
    if old.fantasy != Fantasy::None || picked.leather.is_some() {
        own.leather = Some(shades.leather);
    }
    own
}

/// How far an old body was from the middle of its kind, on the new sliders.
fn traits(old: &Beast, composites: &Composites, eyes: &EyeParams, species: &Species) -> Traits {
    let middle = old.middle();
    let mut traits = Traits {
        young: old.young(),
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
fn worn(old: &Beast, species: &Species) -> Vec<Extra> {
    let mut worn = Vec::new();
    let horns = &old.ornaments;
    if let Some(horn) = &horns.horn {
        let mut piece = Extra::new("unicorn", "pearl");
        if horn.base != Horn::UNICORN.base {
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
    use crate::WingedFamily;
    use crate::record::old::{Antlers, palettes};
    use serde_json::json;

    /// The record a body of the old plans is read as.
    fn read(old: Old) -> AvatarRecord {
        let mut record = AvatarRecord::new("Old", Archetype::default());
        record.become_new(&old);
        record
    }

    fn reread(record: &AvatarRecord) -> AvatarRecord {
        let text = serde_json::to_string(record).expect("it is written");
        serde_json::from_str(&text).expect("it is read")
    }

    /// A winged one of which a record says `fields`, in thousandths.
    fn flier(fields: serde_json::Value) -> Flier {
        let serde_json::Value::Object(fields) = fields else {
            unreachable!("a record's body is a map")
        };
        match Old::read("network.symbios.avatar.defs#winged", &fields) {
            Some(Old::Flier(old)) => old,
            other => panic!("{other:?}"),
        }
    }

    fn animal(record: &AvatarRecord) -> &AnimalParams {
        match &record.archetype {
            Archetype::Animal(params) => params,
            other => panic!("still {other:?}"),
        }
    }

    /// An old body in the middle of its kind.
    fn middling(family: Family) -> Beast {
        let mut old = Beast::default();
        old.family = family;
        old.height = match family {
            Family::Dog => 0.58,
            Family::Cat => 0.40,
            Family::Horse => 1.45,
        };
        let middle = old.middle();
        old.body_length = middle.body_length.0;
        old.leg_length = middle.leg_length.0;
        old.neck_length = middle.neck_length.0;
        old.head_size = middle.head_size.0;
        old.tail_length = middle.tail_length.0;
        old.muzzle_length = middle.muzzle_length.0;
        old.ear_size = middle.ear_size.0;
        old
    }

    #[test]
    fn every_older_body_becomes_an_animal_of_its_kind_that_stays_what_it_became() {
        // Ninety an older engine rolled, thirty on four legs and sixty with wings;
        // what each became is `tests/older.rs`'s to say.
        for line in include_str!("../../tests/fixtures/older_bodies.jsonl").lines() {
            let own: serde_json::Value = serde_json::from_str(line).expect("a line is JSON");
            let was = &own["record"];
            let body = was["archetype"].as_object().expect("a body");
            let kind = body["$type"].as_str().expect("its kind");
            let old = Old::read(kind, body).expect("it is an old one");
            let new: AvatarRecord = serde_json::from_value(was.clone()).expect("it is read");
            let own = animal(&new);
            let name = &own.species;
            assert!(own.is_understood(), "{name}");
            assert!(own.coat.is_empty() || coats::named(&own.coat).is_some());
            // Read, written and read again it is the same animal, and a record's
            // cleaning finds nothing to do on it.
            assert_eq!(reread(&new).archetype, new.archetype, "{name}");
            let mut clean = new.clone();
            clean.sanitize();
            assert_eq!(clean.archetype, new.archetype, "{name}");
            // As tall as it was, or as near as its species goes.
            let tall = match old {
                Old::Beast(old) => {
                    assert_eq!(own.kind().family.wings(), None, "{name}");
                    old.height * WITHERS
                }
                Old::Flier(old) => {
                    let leading = match old.leading() {
                        Order::Bird => WingedFamily::Bird,
                        Order::Bat => WingedFamily::Bat,
                        Order::Glider => WingedFamily::Glider,
                    };
                    assert_eq!(own.kind().family.wings(), Some(leading), "{name}");
                    if own.kind().family.is_bird() {
                        assert_eq!(own.marks, old.plumage.marks);
                    }
                    match old.leading() {
                        Order::Bird => old.size * 1.11 * (1.0 + 0.065 * old.appeal),
                        Order::Bat => old.size * 0.56,
                        Order::Glider => old.size * 0.48,
                    }
                }
            };
            let stands = own.animal().tall;
            assert!(
                own.traits.size.abs() > 0.999 || (stands / tall - 1.0).abs() < 0.03,
                "a {name} of {tall} m stands {stands} m"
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
            let read = read(Old::Beast(middling(family)));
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
        old.ornaments.horn = Some(Horn::UNICORN);
        old.coat.colours.mane = Some([0.5, 0.2, 0.6]);
        old.coat.fantasy = Fantasy::Sky;
        let unicorn = read(Old::Beast(old));
        assert_eq!(animal(&unicorn).species, "unicorn");
        assert!(animal(&unicorn).colours.ground.is_some());
        let kinds: Vec<_> = unicorn
            .extras
            .iter()
            .map(|own| (own.kind.as_str(), own.colour))
            .collect();
        assert_eq!(kinds, [("mane", Some([0.5, 0.2, 0.6]))]);

        let mut old = middling(Family::Cat);
        old.ornaments.antlers = Some(Antlers {
            beam: Horn::UNICORN,
            points: 5,
        });
        old.ornaments.paired_horns = Some(Horn {
            curve: -1.0,
            ..Horn::UNICORN
        });
        let kinds: Vec<_> = read(Old::Beast(old))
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
    fn an_old_share_code_gives_the_same_animal_and_other_bodies_are_left_alone() {
        for line in include_str!("../../tests/fixtures/older_bodies.jsonl").lines() {
            let own: serde_json::Value = serde_json::from_str(line).expect("a line is JSON");
            let code = own["code"].as_str().expect("a code");
            let read = AvatarRecord::from_share_code("New", code).expect("it is read");
            let mut over = AvatarRecord::default();
            over.apply_share_code(code).expect("it is read");
            assert_eq!(over.archetype, read.archetype);
        }
        let kept = AvatarRecord::default();
        assert_eq!(reread(&kept).archetype, kept.archetype);
        let read = AvatarRecord::from_share_code("Someone", &kept.share_code()).expect("read");
        assert_eq!(read.archetype.name(), kept.archetype.name());
    }

    #[test]
    fn each_old_plumage_becomes_the_bird_it_was_painted_after() {
        /// Its species, its coat, and whether it wears that as it is.
        type Became = (&'static str, &'static str, bool);
        // In the order `plumage::palettes` has them.
        let birds: [(BirdKind, &[Became]); 4] = [
            (
                BirdKind::Owl,
                &[
                    ("eagle owl", "eagle owl", true),
                    ("eagle owl", "eagle owl", true),
                    ("barn owl", "barn owl", true),
                    ("snowy owl", "snowy owl", true),
                    ("eagle owl", "eagle owl", false),
                ],
            ),
            (
                BirdKind::Parrot,
                &[
                    ("macaw", "scarlet macaw", true),
                    ("macaw", "blue macaw", true),
                    ("parrot", "green parrot", false),
                    ("parrot", "green parrot", false),
                    ("parrot", "sulphur-crested cockatoo", false),
                    ("cockatoo", "sulphur-crested cockatoo", true),
                ],
            ),
            (
                BirdKind::Crow,
                &[
                    ("raven", "raven", true),
                    ("raven", "raven", true),
                    ("raven", "raven", false),
                    ("magpie", "magpie", false),
                    ("magpie", "magpie", true),
                ],
            ),
            (
                BirdKind::Songbird,
                &[
                    ("songbird", "bluebird", true),
                    ("songbird", "robin", true),
                    ("songbird", "sparrow", true),
                    ("songbird", "robin", false),
                    ("songbird", "blue tit", true),
                    ("songbird", "sparrow", false),
                ],
            ),
        ];
        for (kind, birds) in birds {
            let [length, hook, disc] = kind.axes().map(|axis| (axis * 1000.0).round() as i32);
            let mut old = flier(json!({
                "beakLength": length, "beakHook": hook, "facialDisc": disc,
            }));
            let palettes = palettes(kind);
            assert_eq!(palettes.len(), birds.len());
            for (palette, &(species, coat, painted)) in palettes.iter().zip(birds) {
                old.plumage = *palette;
                let read = read(Old::Flier(old));
                let own = animal(&read);
                assert_eq!((own.species.as_str(), own.dressed().name), (species, coat));
                assert_eq!(own.colours.is_empty(), painted, "{species} in {coat}");
                assert_eq!(own.traits.young, 0.0);
            }
        }
    }

    #[test]
    fn a_dyed_old_bird_keeps_its_colours_and_its_eyes() {
        let mut old = Flier::default();
        old.plumage.upper = [0.5, 0.2, 0.6];
        old.plumage.marks = 77;
        let mut record = AvatarRecord::new("Old", Archetype::default());
        record.become_new(&Old::Flier(old));
        assert_eq!(animal(&record).colours.iris, None);
        record.eyes.inner = [0.1, 0.8, 0.3];
        record.become_new(&Old::Flier(old));
        let own = animal(&record);
        assert_eq!(own.colours.ground, Some([0.5, 0.2, 0.6]));
        assert_eq!(own.colours.iris, Some([0.1, 0.8, 0.3]));
        assert_eq!(own.marks, 77);
    }

    #[test]
    fn a_cross_becomes_what_led_it() {
        for (family, hybrid, blend, name) in [
            ("bird", "bat", 400, "eagle owl"),
            ("glider", "bird", 600, "eagle owl"),
            ("bat", "bird", 400, "bat"),
            ("bat", "none", 0, "bat"),
            ("glider", "none", 0, "sugar glider"),
        ] {
            let old = flier(json!({ "family": family, "hybrid": hybrid, "blend": blend }));
            let read = read(Old::Flier(old));
            let own = &animal(&read).species;
            assert!(own.ends_with(name), "{family} and {hybrid}: {own}");
        }
    }
}
