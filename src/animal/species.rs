//! The species: for each its page, its feet, its eyes and its coats.

use super::bird::{Bird, species as bird};
use super::bug::{Bug, species as bugs};
use super::coat::{Coat, Hair};
use super::coats;
use super::kinds;
use super::mammals::species as mammals;
use super::page::Page;
use super::parts::{Foot, Nose};
use super::scaled::dino::species as dino;
use super::scaled::{Scaly, species as scales};
use super::webbed;
use crate::extras::{Extra, Slider};
use crate::plan::{Pupil, WingedFamily};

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
    /// Cattle, goats and sheep: the Bovidae.
    Cattle,
    /// The pigs: the Suidae.
    Pigs,
    /// Eagles, falcons and what else hunts by day.
    Raptors,
    /// The owls.
    Owls,
    /// Ducks, geese and swans.
    Waterfowl,
    /// Flamingos, herons and what else stands in shallow water.
    Waders,
    /// Ravens, magpies and the other crows.
    Crows,
    /// Robins, tits and what else sings in a hedge.
    Songbirds,
    /// The parrots.
    Parrots,
    /// Hens and peafowl.
    Fowl,
    /// The penguins.
    Penguins,
    /// The bats.
    Bats,
    /// The sugar gliders.
    Gliders,
    /// Monitors, iguanas and geckos, and the basilisk with them.
    Lizards,
    /// The crocodiles.
    Crocodiles,
    /// The tortoises.
    Tortoises,
    /// The salamanders, which have no scales.
    Salamanders,
    /// The dragons, which nobody has seen.
    Dragons,
    /// Hares and rabbits: the Leporidae.
    Hares,
    /// Squirrels, mice and beavers: the Rodentia.
    Rodents,
    /// Otters, martens, weasels and badgers: the Mustelidae.
    Martens,
    /// The raccoons: the Procyonidae.
    Raccoons,
    /// The hedgehogs: the Erinaceidae.
    Hedgehogs,
    /// The elephants, the woolly one among them: the Elephantidae.
    Elephants,
    /// The rhinoceroses: the Rhinocerotidae.
    Rhinoceroses,
    /// The hippopotamuses: the Hippopotamidae.
    Hippopotamuses,
    /// Camels and llamas: the Camelidae.
    Camels,
    /// The giraffes: the Giraffidae.
    Giraffes,
    /// The horned dinosaurs: the Ceratopsia.
    Horned,
    /// The plated and the armoured ones: the Thyreophora.
    Armoured,
    /// The long-necked giants: the Sauropoda.
    LongNecks,
    /// The hunters on two legs: the Theropoda.
    Hunters,
    /// The duckbills and the domeheads, plant eaters on two legs: the Ornithopoda
    /// and the Pachycephalosauria.
    Duckbills,
    /// The flying reptiles, which are no dinosaurs: the Pterosauria.
    FlyingReptiles,
    /// Beetles, with hard cases over their wings.
    Beetles,
    /// Bees, wasps and ants.
    Bees,
    /// Mantises.
    Mantises,
    /// Grasshoppers.
    Grasshoppers,
    /// Butterflies and moths.
    Butterflies,
    /// Dragonflies.
    Dragonflies,
    /// Spiders.
    Spiders,
    /// Scorpions.
    Scorpions,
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
            Self::Cattle => "cattle and goats",
            Self::Pigs => "pigs",
            Self::Lizards => "lizards",
            Self::Crocodiles => "crocodiles",
            Self::Tortoises => "tortoises",
            Self::Salamanders => "salamanders",
            Self::Dragons => "dragons",
            Self::Raptors => "birds of prey",
            Self::Owls => "owls",
            Self::Waterfowl => "ducks, geese and swans",
            Self::Waders => "waders",
            Self::Crows => "crows",
            Self::Songbirds => "songbirds",
            Self::Parrots => "parrots",
            Self::Fowl => "fowl",
            Self::Penguins => "penguins",
            Self::Bats => "bats",
            Self::Gliders => "gliders",
            Self::Hares => "hares and rabbits",
            Self::Rodents => "rodents",
            Self::Martens => "martens and otters",
            Self::Raccoons => "raccoons",
            Self::Hedgehogs => "hedgehogs",
            Self::Elephants => "elephants",
            Self::Rhinoceroses => "rhinoceroses",
            Self::Hippopotamuses => "hippopotamuses",
            Self::Camels => "camels and llamas",
            Self::Giraffes => "giraffes",
            Self::Horned => "horned dinosaurs",
            Self::Armoured => "armoured dinosaurs",
            Self::LongNecks => "long-necked dinosaurs",
            Self::Hunters => "hunting dinosaurs",
            Self::Duckbills => "duckbills and domeheads",
            Self::FlyingReptiles => "flying reptiles",
            Self::Beetles => "beetles",
            Self::Bees => "bees, wasps and ants",
            Self::Mantises => "mantises",
            Self::Grasshoppers => "grasshoppers",
            Self::Butterflies => "butterflies and moths",
            Self::Dragonflies => "dragonflies",
            Self::Spiders => "spiders",
            Self::Scorpions => "scorpions",
        }
    }

    /// Whether its species are the ones with scales, or a salamander.
    #[must_use]
    pub fn is_scaled(self) -> bool {
        matches!(
            self,
            Self::Lizards | Self::Crocodiles | Self::Tortoises | Self::Salamanders | Self::Dragons
        ) || self.is_dinosaur()
    }

    /// Whether its species are dinosaurs, or the flying reptiles that lived beside
    /// them. A roll that is given no family stays among them.
    #[must_use]
    pub fn is_dinosaur(self) -> bool {
        matches!(
            self,
            Self::Horned
                | Self::Armoured
                | Self::LongNecks
                | Self::Hunters
                | Self::Duckbills
                | Self::FlyingReptiles
        )
    }

    /// Whether its species have their bones outside: insects, spiders, scorpions.
    #[must_use]
    pub fn is_shelled(self) -> bool {
        matches!(
            self,
            Self::Beetles
                | Self::Bees
                | Self::Mantises
                | Self::Grasshoppers
                | Self::Butterflies
                | Self::Dragonflies
                | Self::Spiders
                | Self::Scorpions
        )
    }

    /// Which of the three it is of those that fly by birth, a bird, a bat or a
    /// glider: nothing for all that go on four legs, and nothing for an insect,
    /// which flies as none of the three does ([`crate::anim::Flier::Insect`]).
    #[must_use]
    pub fn wings(self) -> Option<WingedFamily> {
        match self {
            Self::Dogs
            | Self::Cats
            | Self::Bears
            | Self::Horses
            | Self::Deer
            | Self::Cattle
            | Self::Pigs
            | Self::Lizards
            | Self::Crocodiles
            | Self::Tortoises
            | Self::Salamanders
            | Self::Dragons
            | Self::Hares
            | Self::Rodents
            | Self::Martens
            | Self::Raccoons
            | Self::Hedgehogs
            | Self::Elephants
            | Self::Rhinoceroses
            | Self::Hippopotamuses
            | Self::Camels
            | Self::Giraffes
            | Self::Horned
            | Self::Armoured
            | Self::LongNecks
            | Self::Hunters
            | Self::Duckbills
            | Self::FlyingReptiles
            | Self::Beetles
            | Self::Bees
            | Self::Mantises
            | Self::Grasshoppers
            | Self::Butterflies
            | Self::Dragonflies
            | Self::Spiders
            | Self::Scorpions => None,
            Self::Raptors
            | Self::Owls
            | Self::Waterfowl
            | Self::Waders
            | Self::Crows
            | Self::Songbirds
            | Self::Parrots
            | Self::Fowl
            | Self::Penguins => Some(WingedFamily::Bird),
            Self::Bats => Some(WingedFamily::Bat),
            Self::Gliders => Some(WingedFamily::Glider),
        }
    }

    /// Whether its species fly by birth: every bird, a hen and a penguin too, every
    /// bat and every glider. A roll that is given no family stays among those that
    /// do or those that do not ([`crate::AnimalParams::reroll_kind`]). A griffin has
    /// its wings from its species and is of a family that does not.
    #[must_use]
    pub fn flies(self) -> bool {
        self.wings().is_some()
    }

    /// Whether its species are birds.
    #[must_use]
    pub fn is_bird(self) -> bool {
        self.wings() == Some(WingedFamily::Bird)
    }

    /// What it flies with, if that is skin between its limbs.
    #[must_use]
    pub fn webbed(self) -> Option<WingedFamily> {
        self.wings().filter(|own| *own != WingedFamily::Bird)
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
    /// What its fore legs stand on, if that is something else.
    pub fore: Option<Foot>,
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
    /// The horns, the wings or whatever else its kind is born with.
    pub born: &'static [Born],
    /// What it is if it is a bird, whose measures are of another kind.
    pub bird: Option<&'static Bird>,
    /// What it is besides if it has scales, and a skin of its own.
    pub scaled: Option<&'static Scaly>,
    /// What it is if it has its bones outside, whose measures are of another kind
    /// again.
    pub bug: Option<&'static Bug>,
    /// What it may wear, the commonest first.
    pub coats: &'static [Coat],
}

impl Species {
    /// Whether it is born with more than hair: horns, antlers, wings, a beak. A
    /// bird always is, and nothing else grows on it; nor does it on scales by
    /// itself.
    #[must_use]
    pub fn is_adorned(&self) -> bool {
        let hair = ["mane", "brush", "whiskers"];
        self.bird.is_some()
            || self.scaled.is_some()
            || self.bug.is_some()
            || self.born.iter().any(|own| !hair.contains(&own.kind))
    }

    /// What its body is covered with.
    #[must_use]
    pub fn covering(&self) -> Covering {
        if let Some(bug) = self.bug {
            if bug.shell.is_furred() {
                Covering::Hair
            } else {
                Covering::Shell
            }
        } else if self.bird.is_some() {
            Covering::Feathers
        } else if self.family == Family::Salamanders {
            Covering::Skin
        } else if self.scaled.is_some() {
            Covering::Scales
        } else if self.born.iter().any(|own| own.kind == "quills") {
            Covering::Spines
        } else if self.hair.body < BARE {
            Covering::Skin
        } else {
            Covering::Hair
        }
    }
}

/// Shorter than this, in shares of an animal's height, no hair of its body is
/// drawn.
pub(super) const BARE: f32 = 0.003;

/// What the body of a species is covered with: what its coat is to be called, and
/// whether there is a fur to make longer or shorter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Covering {
    /// Hair.
    Hair,
    /// Spines on the back, and hair on the face, the legs and the belly: a
    /// hedgehog's.
    Spines,
    /// Bare skin: an elephant's, a pig's, a salamander's.
    Skin,
    /// Feathers.
    Feathers,
    /// Scales.
    Scales,
    /// A hard shell: a beetle's.
    Shell,
}

impl Covering {
    /// Whether the slider of the fur changes anything one sees.
    #[must_use]
    pub fn has_fur(self) -> bool {
        matches!(self, Self::Hair | Self::Spines)
    }
}

/// A piece of [`crate::extras`] a species is born with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Born {
    /// What it is.
    pub kind: &'static str,
    /// Which one of its kind.
    pub style: &'static str,
    /// The sliders that do not rest where the design left them.
    pub sliders: &'static [(Slider, f32)],
    /// Its colour and the one it runs to, in sRGB, or the design's own.
    pub colours: Option<[[f32; 3]; 2]>,
}

impl Born {
    /// The piece as it was designed.
    #[must_use]
    pub const fn new(kind: &'static str, style: &'static str) -> Self {
        Self {
            kind,
            style,
            sliders: &[],
            colours: None,
        }
    }

    /// The piece as a record would have it.
    #[must_use]
    pub fn extra(&self) -> Extra {
        let mut extra = Extra::new(self.kind, self.style);
        for &(slider, value) in self.sliders {
            *extra.at_mut(slider) = value;
        }
        extra.colour = self.colours.map(|[colour, _]| colour);
        extra.tip = self.colours.map(|[_, tip]| tip);
        extra
    }

    /// The piece on an animal this `young`, nought to one. Antlers and horns
    /// grow with their wearer, and one that is too young has none yet; a foal's
    /// mane and tail are short.
    #[must_use]
    pub fn grown(&self, young: f32) -> Option<Extra> {
        let mut extra = self.extra();
        let (until, slider, less) = match self.kind {
            "antlers" => (0.5, Slider::Size, 1.4),
            "horns" => (0.75, Slider::Size, 1.1),
            "unicorn" => (1.0, Slider::Length, 0.8),
            "tusks" | "nose horn" => (0.6, Slider::Length, 1.9),
            "mane" | "brush" => (1.0, Slider::Length, 0.7),
            _ => return Some(extra),
        };
        let own = extra.at_mut(slider);
        *own = (*own - less * young).max(-1.0);
        (young <= until).then_some(extra)
    }
}

/// The grey wolf.
pub const GREY_WOLF: Species = Species {
    name: "wolf",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::WOLF,
    tall: 0.80,
    foot: Foot::Paw,
    fore: None,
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
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    bug: None,
    coats: &[
        coats::GREY_WOLF,
        coats::BLACK_WOLF,
        coats::WHITE_WOLF,
        coats::BROWN_WOLF,
        coats::HUSKY,
    ],
    scaled: None,
};

/// The red fox.
pub const RED_FOX: Species = Species {
    name: "fox",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::FOX,
    tall: 0.38,
    foot: Foot::Paw,
    fore: None,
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
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    bug: None,
    coats: &[
        coats::RED_FOX,
        coats::SILVER_FOX,
        coats::ARCTIC_FOX,
        coats::SPIRIT_FOX,
    ],
    scaled: None,
};

/// The retriever.
pub const RETRIEVER: Species = Species {
    name: "retriever",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::RETRIEVER,
    tall: 0.58,
    foot: Foot::Paw,
    fore: None,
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
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    bug: None,
    coats: &[
        coats::GOLDEN,
        coats::CREAM,
        coats::BLACK,
        coats::CHOCOLATE,
        coats::SPOTTED,
        coats::PATCHED,
        coats::EMBER,
    ],
    scaled: None,
};

/// The corgi.
pub const CORGI: Species = Species {
    name: "corgi",
    family: Family::Dogs,
    often: 1.0,
    page: &kinds::CORGI,
    tall: 0.30,
    foot: Foot::Paw,
    fore: None,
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
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    born: &[],
    bird: None,
    bug: None,
    coats: &[
        coats::RED_AND_WHITE,
        coats::TRICOLOUR,
        coats::MERLE,
        coats::PATCHED,
    ],
    scaled: None,
};

/// The fox with nine tails of the stories of East Asia.
pub const NINE_TAILS: Species = Species {
    name: "nine-tailed fox",
    often: 0.5,
    tall: 0.62,
    iris: [[0.86, 0.60, 0.16], [0.72, 0.30, 0.06]],
    tails: 9,
    born: &[],
    bird: None,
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
    fore: None,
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
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 3,
    tails: 1,
    born: &[],
    bird: None,
    bug: None,
    coats: &[
        coats::EMBER,
        coats::BLACK,
        coats::BLACK_WOLF,
        coats::CHOCOLATE,
    ],
    scaled: None,
};

/// Every species there is.
pub static ALL: [Species; 129] = [
    GREY_WOLF,
    RED_FOX,
    RETRIEVER,
    CORGI,
    NINE_TAILS,
    THREE_HEADS,
    LIONESS,
    LION,
    TIGER,
    LEOPARD,
    SNOW_LEOPARD,
    HOUSE_CAT,
    BROWN_BEAR,
    POLAR_BEAR,
    BLACK_BEAR,
    PANDA,
    HORSE,
    PONY,
    DONKEY,
    ZEBRA,
    RED_DEER,
    FALLOW_DEER,
    REINDEER,
    COW,
    HIGHLAND_COW,
    GOAT,
    SHEEP,
    WILD_BOAR,
    PIG,
    UNICORN,
    PEGASUS,
    GRIFFIN,
    HIPPOGRIFF,
    bird::GOLDEN_EAGLE,
    bird::WHITE_HEADED_EAGLE,
    bird::FALCON,
    bird::BARN_OWL,
    bird::SNOWY_OWL,
    bird::EAGLE_OWL,
    bird::RAVEN,
    bird::MAGPIE,
    bird::SONGBIRD,
    bird::MACAW,
    bird::COCKATOO,
    bird::PARROT,
    bird::DUCK,
    bird::GOOSE,
    bird::SWAN,
    bird::HEN,
    bird::ROOSTER,
    bird::PEACOCK,
    bird::FLAMINGO,
    bird::HERON,
    bird::CRANE,
    bird::PENGUIN,
    bird::PHOENIX,
    bird::THUNDERBIRD,
    bird::SUN_CROW,
    webbed::FLYING_FOX,
    webbed::MOUSE_EARED,
    webbed::GLIDER,
    scales::KOMODO,
    scales::IGUANA,
    scales::GECKO,
    scales::BASILISK,
    scales::CROCODILE,
    scales::TORTOISE,
    scales::SALAMANDER,
    scales::AXOLOTL,
    scales::DRAGON,
    scales::WOOD_DRAGON,
    scales::FROST_DRAGON,
    scales::EASTERN_DRAGON,
    scales::HYDRA,
    scales::DRAGONET,
    mammals::HARE,
    mammals::RABBIT,
    mammals::SQUIRREL,
    mammals::MOUSE,
    mammals::BEAVER,
    mammals::OTTER,
    mammals::MARTEN,
    mammals::WEASEL,
    mammals::BADGER,
    mammals::RACCOON,
    mammals::HEDGEHOG,
    mammals::ELEPHANT,
    mammals::MAMMOTH,
    mammals::RHINOCEROS,
    mammals::HIPPOPOTAMUS,
    mammals::CAMEL,
    mammals::LLAMA,
    mammals::GIRAFFE,
    mammals::MOOSE,
    mammals::BISON,
    mammals::SABRE_TOOTH,
    mammals::MANTICORE,
    mammals::JACKALOPE,
    mammals::WOLPERTINGER,
    mammals::QILIN,
    dino::TRICERATOPS,
    dino::STEGOSAURUS,
    dino::ANKYLOSAURUS,
    dino::BRACHIOSAURUS,
    dino::TYRANNOSAURUS,
    dino::VELOCIRAPTOR,
    dino::CARNOTAURUS,
    dino::SPINOSAURUS,
    dino::PARASAUROLOPHUS,
    dino::PACHYCEPHALOSAURUS,
    dino::PTERANODON,
    bugs::LADYBIRD,
    bugs::STAG,
    bugs::RHINO,
    bugs::SCARAB,
    bugs::BUMBLEBEE,
    bugs::HONEYBEE,
    bugs::WASP,
    bugs::ANT,
    bugs::MANTIS,
    bugs::GRASSHOPPER,
    bugs::BUTTERFLY,
    bugs::MOTH,
    bugs::DRAGONFLY,
    bugs::JUMPER,
    bugs::TARANTULA,
    bugs::GARDEN,
    bugs::WIDOW,
    bugs::SCORPION,
];

/// The species that go on four legs and no other way, all in the one hide.
pub fn beasts() -> impl Iterator<Item = &'static Species> {
    ALL.iter().filter(|species| {
        !species.family.flies() && species.scaled.is_none() && species.bug.is_none()
    })
}

/// The ones with skin between their limbs, in the same hide.
pub fn webbed() -> impl Iterator<Item = &'static Species> {
    ALL.iter()
        .filter(|species| species.family.webbed().is_some())
}

/// The ones with scales and the salamanders, on four legs in a skin of their own.
pub fn scaled() -> impl Iterator<Item = &'static Species> {
    ALL.iter().filter(|species| species.scaled.is_some())
}

/// The birds.
pub fn birds() -> impl Iterator<Item = &'static Species> {
    ALL.iter().filter(|species| species.bird.is_some())
}

/// What has its bones outside: insects, spiders, scorpions.
pub fn bugs() -> impl Iterator<Item = &'static Species> {
    ALL.iter().filter(|species| species.bug.is_some())
}

/// The species of a name.
#[must_use]
pub fn named(name: &str) -> Option<&'static Species> {
    ALL.iter().find(|species| species.name == name)
}

/// The smooth coat of an animal that lives where it is warm.
const SHORT: Hair = Hair {
    body: 0.010,
    ruff: 0.012,
    belly: 0.012,
    tail: 0.014,
    legs: 0.005,
    face: 0.004,
    ears: 0.004,
    mane: 0.0,
    plumes: 0.0,
    scaled: 0.0,
};

/// The lioness.
pub const LIONESS: Species = Species {
    name: "lioness",
    family: Family::Cats,
    often: 1.0,
    page: &kinds::LIONESS,
    tall: 1.02,
    foot: Foot::Paw,
    iris: [[0.80, 0.62, 0.28], [0.62, 0.44, 0.18]],
    pupil: Pupil::Round,
    hair: SHORT,
    heads: 1,
    tails: 1,
    coats: &[coats::LION, coats::WHITE_LION],

    fore: None,
    nose: Nose::Triangle,
    born: &[Born::new("whiskers", "fan"), Born::new("brush", "tuft")],
    bird: None,
    scaled: None,
    bug: None,
};

/// The lion.
pub const LION: Species = Species {
    name: "lion",
    page: &kinds::LION,
    tall: 1.15,
    hair: Hair {
        mane: 0.115,
        ..SHORT
    },
    ..LIONESS
};

/// The tiger.
pub const TIGER: Species = Species {
    name: "tiger",
    page: &kinds::TIGER,
    tall: 1.02,
    iris: [[0.78, 0.66, 0.30], [0.60, 0.46, 0.16]],
    hair: Hair {
        body: 0.014,
        ruff: 0.022,
        belly: 0.024,
        tail: 0.016,
        legs: 0.007,
        face: 0.010,
        ears: 0.006,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::TIGER, coats::WHITE_TIGER],
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    ..LIONESS
};

/// The leopard.
pub const LEOPARD: Species = Species {
    name: "leopard",
    page: &kinds::LEOPARD,
    tall: 0.70,
    iris: [[0.70, 0.68, 0.36], [0.54, 0.50, 0.22]],
    coats: &[coats::LEOPARD, coats::BLACK_PANTHER],
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    ..LIONESS
};

/// The snow leopard.
pub const SNOW_LEOPARD: Species = Species {
    name: "snow leopard",
    page: &kinds::SNOW_LEOPARD,
    tall: 0.62,
    iris: [[0.66, 0.70, 0.62], [0.46, 0.52, 0.46]],
    hair: Hair {
        body: 0.026,
        ruff: 0.034,
        belly: 0.050,
        tail: 0.050,
        legs: 0.014,
        face: 0.014,
        ears: 0.012,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::SNOW_LEOPARD],
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    ..LIONESS
};

/// The house cat.
pub const HOUSE_CAT: Species = Species {
    name: "house cat",
    family: Family::Cats,
    often: 2.0,
    page: &kinds::HOUSE_CAT,
    tall: 0.27,
    foot: Foot::Paw,
    iris: [[0.62, 0.68, 0.30], [0.44, 0.54, 0.20]],
    pupil: Pupil::Slit,
    hair: Hair {
        body: 0.024,
        ruff: 0.027,
        belly: 0.034,
        tail: 0.038,
        legs: 0.014,
        face: 0.018,
        ears: 0.010,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    bug: None,
    coats: &[
        coats::TABBY,
        coats::TABBY_AND_WHITE,
        coats::BLACK,
        coats::GINGER,
        coats::CALICO,
        coats::TUXEDO,
        coats::WHITE,
        coats::SIAMESE,
        coats::SLATE,
        coats::SILVER_TABBY,
    ],

    fore: None,
    nose: Nose::Triangle,
    born: &[Born::new("whiskers", "fan")],
    bird: None,
    scaled: None,
};

/// The brown bear.
pub const BROWN_BEAR: Species = Species {
    name: "brown bear",
    family: Family::Bears,
    often: 1.0,
    page: &kinds::BROWN_BEAR,
    tall: 1.15,
    foot: Foot::Paw,
    iris: [[0.34, 0.22, 0.12], [0.24, 0.15, 0.09]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.034,
        ruff: 0.040,
        belly: 0.046,
        tail: 0.030,
        legs: 0.017,
        face: 0.016,
        ears: 0.018,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    bug: None,
    coats: &[
        coats::BROWN_BEAR,
        coats::GRIZZLY,
        coats::BLACK_BEAR,
        coats::POLAR_BEAR,
    ],

    fore: None,
    nose: Nose::Plate,
    born: &[],
    bird: None,
    scaled: None,
};

/// The polar bear.
pub const POLAR_BEAR: Species = Species {
    name: "polar bear",
    page: &kinds::POLAR_BEAR,
    tall: 1.35,
    iris: [[0.22, 0.14, 0.09], [0.15, 0.09, 0.06]],
    hair: Hair {
        body: 0.023,
        ruff: 0.025,
        belly: 0.046,
        tail: 0.030,
        legs: 0.018,
        face: 0.010,
        ears: 0.014,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::POLAR_BEAR],
    ..BROWN_BEAR
};

/// The black bear.
pub const BLACK_BEAR: Species = Species {
    name: "black bear",
    page: &kinds::BLACK_BEAR,
    tall: 0.88,
    hair: Hair {
        body: 0.027,
        ruff: 0.031,
        belly: 0.038,
        tail: 0.030,
        legs: 0.022,
        face: 0.010,
        ears: 0.016,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::BLACK_BEAR, coats::CINNAMON],
    ..BROWN_BEAR
};

/// The panda.
pub const PANDA: Species = Species {
    name: "panda",
    page: &kinds::PANDA,
    tall: 0.78,
    iris: [[0.26, 0.17, 0.10], [0.17, 0.11, 0.07]],
    hair: Hair {
        body: 0.030,
        ruff: 0.034,
        belly: 0.040,
        tail: 0.040,
        legs: 0.018,
        face: 0.022,
        ears: 0.022,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::PANDA],
    ..BROWN_BEAR
};

/// The horse. Its mane, its forelock and the long hair of its tail are parts of
/// their own, which the slim tail of the page carries.
pub const HORSE: Species = Species {
    name: "horse",
    family: Family::Horses,
    often: 1.0,
    page: &kinds::HORSE,
    tall: 1.55,
    foot: Foot::Hoof,
    iris: [[0.24, 0.15, 0.09], [0.18, 0.11, 0.07]],
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.005,
        ruff: 0.005,
        belly: 0.005,
        tail: 0.012,
        legs: 0.004,
        face: 0.003,
        ears: 0.004,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    bug: None,
    coats: &[
        coats::BAY,
        coats::CHESTNUT,
        coats::BLACK,
        coats::DAPPLE_GREY,
        coats::PALOMINO,
        coats::PIEBALD,
        coats::WHITE,
    ],

    fore: None,
    nose: Nose::Soft,
    born: &[Born::new("mane", "falling"), Born::new("brush", "flowing")],
    bird: None,
    scaled: None,
};

/// The pony.
pub const PONY: Species = Species {
    name: "pony",
    page: &kinds::PONY,
    tall: 1.08,
    hair: Hair {
        body: 0.014,
        ruff: 0.016,
        belly: 0.020,
        tail: 0.016,
        legs: 0.012,
        face: 0.006,
        ears: 0.010,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[
        coats::SKEWBALD,
        coats::CHESTNUT,
        coats::BAY,
        coats::BLACK,
        coats::PALOMINO,
        coats::PIEBALD,
        coats::DAPPLE_GREY,
    ],
    ..HORSE
};

/// The donkey.
pub const DONKEY: Species = Species {
    name: "donkey",
    page: &kinds::DONKEY,
    tall: 1.10,
    hair: Hair {
        body: 0.014,
        ruff: 0.016,
        belly: 0.018,
        tail: 0.012,
        legs: 0.008,
        face: 0.007,
        ears: 0.012,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::DONKEY, coats::BROWN_DONKEY],
    born: &[Born::new("mane", "standing"), Born::new("brush", "tuft")],
    bird: None,
    ..HORSE
};

/// The zebra.
pub const ZEBRA: Species = Species {
    name: "zebra",
    page: &kinds::ZEBRA,
    tall: 1.30,
    hair: Hair {
        body: 0.006,
        ruff: 0.006,
        belly: 0.006,
        tail: 0.008,
        legs: 0.004,
        face: 0.003,
        ears: 0.006,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::ZEBRA],
    born: &[Born::new("mane", "standing"), Born::new("brush", "tuft")],
    bird: None,
    ..HORSE
};

/// The red deer.
pub const RED_DEER: Species = Species {
    name: "red deer",
    family: Family::Deer,
    often: 1.0,
    page: &kinds::RED_DEER,
    tall: 1.20,
    foot: Foot::Cloven,
    iris: [[0.26, 0.17, 0.10], [0.18, 0.11, 0.07]],
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.010,
        ruff: 0.022,
        belly: 0.014,
        tail: 0.018,
        legs: 0.005,
        face: 0.005,
        ears: 0.010,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    bug: None,
    coats: &[coats::RED_DEER, coats::WINTER_DEER],

    fore: None,
    nose: Nose::Wet,
    born: &[Born::new("antlers", "stag")],
    bird: None,
    scaled: None,
};

/// The fallow deer.
pub const FALLOW_DEER: Species = Species {
    name: "fallow deer",
    page: &kinds::FALLOW_DEER,
    tall: 0.90,
    hair: Hair {
        body: 0.010,
        ruff: 0.012,
        belly: 0.014,
        tail: 0.026,
        legs: 0.005,
        face: 0.005,
        ears: 0.010,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::FALLOW_DEER, coats::WINTER_DEER, coats::WHITE],
    born: &[Born::new("antlers", "moose")],
    bird: None,
    ..RED_DEER
};

/// The reindeer.
pub const REINDEER: Species = Species {
    name: "reindeer",
    page: &kinds::REINDEER,
    tall: 1.12,
    hair: Hair {
        body: 0.024,
        ruff: 0.040,
        belly: 0.034,
        tail: 0.034,
        legs: 0.012,
        face: 0.010,
        ears: 0.014,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::REINDEER, coats::WHITE_REINDEER],
    born: &[Born::new("antlers", "stag")],
    bird: None,
    ..RED_DEER
};

/// The cow.
pub const COW: Species = Species {
    name: "cow",
    family: Family::Cattle,
    often: 1.0,
    page: &kinds::COW,
    tall: 1.40,
    foot: Foot::Cloven,
    iris: [[0.22, 0.14, 0.09], [0.15, 0.09, 0.06]],
    pupil: Pupil::Bar,
    hair: Hair {
        body: 0.006,
        ruff: 0.007,
        belly: 0.006,
        tail: 0.006,
        legs: 0.004,
        face: 0.004,
        ears: 0.010,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    bug: None,
    coats: &[
        coats::HOLSTEIN,
        coats::BROWN_COW,
        coats::SKEWBALD,
        coats::BLACK,
        coats::CREAM,
    ],

    fore: None,
    nose: Nose::Wet,
    born: &[Born::new("horns", "bull"), Born::new("brush", "tuft")],
    bird: None,
    scaled: None,
};

/// The highland cow.
pub const HIGHLAND_COW: Species = Species {
    name: "highland cow",
    page: &kinds::HIGHLAND_COW,
    tall: 1.12,
    hair: Hair {
        body: 0.062,
        ruff: 0.076,
        belly: 0.085,
        tail: 0.016,
        legs: 0.030,
        face: 0.050,
        ears: 0.060,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[
        coats::HIGHLAND,
        coats::BLACK,
        coats::CREAM,
        coats::BROWN_COW,
    ],
    born: &[Born::new("horns", "bull"), Born::new("brush", "tuft")],
    bird: None,
    ..COW
};

/// The goat.
pub const GOAT: Species = Species {
    name: "goat",
    page: &kinds::GOAT,
    tall: 0.72,
    iris: [[0.76, 0.60, 0.28], [0.58, 0.42, 0.16]],
    hair: Hair {
        body: 0.020,
        ruff: 0.022,
        belly: 0.028,
        tail: 0.026,
        legs: 0.007,
        face: 0.007,
        ears: 0.008,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[
        coats::BEZOAR,
        coats::WHITE,
        coats::VALAIS,
        coats::PATCHED,
        coats::BLACK,
    ],
    nose: Nose::Soft,
    born: &[Born::new("horns", "goat")],
    bird: None,
    ..COW
};

/// The sheep.
pub const SHEEP: Species = Species {
    name: "sheep",
    page: &kinds::SHEEP,
    tall: 0.70,
    iris: [[0.62, 0.48, 0.24], [0.44, 0.31, 0.14]],
    hair: Hair {
        body: 0.040,
        ruff: 0.042,
        belly: 0.056,
        tail: 0.044,
        legs: 0.010,
        face: 0.008,
        ears: 0.006,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::WOOL, coats::BLACKFACE, coats::BLACK],
    born: &[],
    bird: None,
    ..COW
};

/// The wild boar.
pub const WILD_BOAR: Species = Species {
    name: "wild boar",
    family: Family::Pigs,
    often: 1.0,
    page: &kinds::WILD_BOAR,
    tall: 0.85,
    foot: Foot::Cloven,
    iris: [[0.26, 0.16, 0.09], [0.18, 0.10, 0.06]],
    pupil: Pupil::Round,
    hair: Hair {
        body: 0.034,
        ruff: 0.050,
        belly: 0.030,
        tail: 0.026,
        legs: 0.010,
        face: 0.016,
        ears: 0.018,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    heads: 1,
    tails: 1,
    bug: None,
    coats: &[coats::WILD_BOAR, coats::PIGLET],

    fore: None,
    nose: Nose::Plate,
    born: &[],
    bird: None,
    scaled: None,
};

/// The house pig.
pub const PIG: Species = Species {
    name: "pig",
    page: &kinds::PIG,
    tall: 0.78,
    iris: [[0.34, 0.24, 0.16], [0.24, 0.16, 0.10]],
    // Bristles too short and too few to stand: painted alone.
    hair: Hair {
        body: 0.0015,
        ruff: 0.0015,
        belly: 0.0015,
        tail: 0.0015,
        legs: 0.0015,
        face: 0.0015,
        ears: 0.0015,
        mane: 0.0,
        plumes: 0.0,
        scaled: 0.0,
    },
    coats: &[coats::PINK_PIG, coats::PIED_PIG, coats::SADDLEBACK],
    ..WILD_BOAR
};

/// The unicorn.
pub const UNICORN: Species = Species {
    name: "unicorn",
    often: 0.5,
    tall: 1.45,
    foot: Foot::Cloven,
    iris: [[0.34, 0.48, 0.66], [0.20, 0.30, 0.48]],
    born: &[
        Born::new("unicorn", ""),
        Born::new("mane", "falling"),
        Born::new("brush", "flowing"),
    ],
    bird: None,
    coats: &[coats::WHITE, coats::BLACK],
    ..HORSE
};

/// The horse with wings.
pub const PEGASUS: Species = Species {
    name: "pegasus",
    often: 0.5,
    born: &[
        Born::new("wings", "angel"),
        Born::new("mane", "falling"),
        Born::new("brush", "flowing"),
    ],
    bird: None,
    coats: &[coats::WHITE, coats::PALOMINO, coats::DAPPLE_GREY],
    ..HORSE
};

/// The griffin: an eagle before, a lion behind.
pub const GRIFFIN: Species = Species {
    name: "griffin",
    often: 0.5,
    page: &kinds::GRIFFIN,
    tall: 1.10,
    fore: Some(Foot::Talons),
    nose: Nose::Button,
    iris: [[0.95, 0.70, 0.18], [0.78, 0.46, 0.08]],
    hair: Hair {
        ruff: 0.020,
        belly: 0.020,
        plumes: 0.55,
        scaled: 0.27,
        ..SHORT
    },
    born: &[
        Born::new("beak", "eagle"),
        Born::new("wings", "hawk"),
        Born::new("brush", "tuft"),
    ],
    bird: None,
    coats: &[coats::GOLDEN_GRIFFIN, coats::WHITE_HEADED_GRIFFIN],
    ..LIONESS
};

/// The hippogriff: an eagle before, a horse behind.
pub const HIPPOGRIFF: Species = Species {
    name: "hippogriff",
    often: 0.5,
    page: &kinds::HIPPOGRIFF,
    tall: 1.50,
    fore: Some(Foot::Talons),
    nose: Nose::Button,
    iris: [[0.95, 0.70, 0.18], [0.78, 0.46, 0.08]],
    pupil: Pupil::Round,
    hair: Hair {
        ruff: 0.018,
        plumes: 0.55,
        scaled: 0.29,
        ..SHORT
    },
    born: &[
        Born::new("beak", "eagle"),
        Born::new("wings", "hawk"),
        Born::new("brush", "flowing"),
    ],
    bird: None,
    coats: &[coats::DAPPLED_HIPPOGRIFF],
    ..HORSE
};
