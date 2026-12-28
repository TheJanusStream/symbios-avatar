//! The animals the tests ask for by name: one on four legs, and those that fly.

use symbios_avatar::animal::species;
use symbios_avatar::{Archetype, AvatarRecord, WingedFamily};

/// Three on four legs whose ways differ most: paws and a trot, paws and a back
/// that bends, and hooves.
pub const BEASTS: [&str; 3] = ["wolf", "house cat", "horse"];

/// Bodies that fly, no two alike: a bird that walks, one that turns its head and
/// not its eyes, one that hops, one that is all neck, a bat of either size and a
/// glider.
pub const FLIERS: [&str; 7] = [
    "raven",
    "barn owl",
    "songbird",
    "swan",
    "fruit bat",
    "mouse-eared bat",
    "sugar glider",
];

/// Those of them that stand on four.
pub const ON_FOUR: [&str; 3] = ["fruit bat", "mouse-eared bat", "sugar glider"];

/// The one that stands for its family.
pub fn first(family: WingedFamily) -> &'static str {
    match family {
        WingedFamily::Bird => "raven",
        WingedFamily::Bat => "fruit bat",
        WingedFamily::Glider => "sugar glider",
    }
}

/// An animal of a species, as it is.
pub fn animal(name: &str) -> AvatarRecord {
    sized(name, 0.0)
}

/// An animal of a species, its slider for how large it is at `size`.
pub fn sized(name: &str, size: f32) -> AvatarRecord {
    let kind = species::named(name).expect("a species");
    let mut params = symbios_avatar::AnimalParams::of(kind);
    params.traits.size = size;
    AvatarRecord::new("Animal", Archetype::Animal(params))
}

/// One on four legs as `seed` rolls it.
pub fn rolled_beast(seed: i64) -> AvatarRecord {
    let mut record = animal("wolf");
    record.reroll(seed);
    record
}

/// How high an animal's withers stand, in metres.
pub fn withers(record: &AvatarRecord) -> f32 {
    let Archetype::Animal(params) = &record.archetype else {
        unreachable!("every record here is an animal's")
    };
    params.animal().tall
}

/// One that flies as `seed` rolls it: what flies by birth stays among its kind.
pub fn rolled(seed: i64) -> AvatarRecord {
    let mut record = animal("raven");
    record.reroll(seed);
    record
}
