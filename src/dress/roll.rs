//! What a re-roll dresses a body in (#358).
//!
//! An outfit is its own lockable [`Category::Outfit`](crate::Category::Outfit),
//! drawn from streams named for itself, so no other axis moves on any seed.
//!
//! **A palette, then a look, then the pieces.** One [`Palette`] is drawn for
//! the whole outfit - a colour to be looked at, one that goes with it, and
//! three quiet ones of its own warmth - and every piece takes its colour from
//! there: that is most of what makes a rolled stranger look dressed by
//! themselves rather than by five dice. One piece at most is loud; the trim
//! of another may answer it.
//!
//! **Everyday clothes, as a rule.** Tunics, robes, cloaks, armour and the
//! suits of another century are drawn as whole looks ([`Look`]), a few times
//! in a hundred on ordinary people and mostly on those who have something
//! about them already: horns, wings, a mark that glows.
//!
//! **Culture, not anatomy**, with one gentle lean: how often a skirt or a
//! dress is drawn reads the frame axis, as the haircut does since #486. The
//! other things read are legibility: a top the colour of the skin under it
//! reads as bare skin, and two garments of one lightness read as one.
//!
//! Every weight here is **a judgement, not a measurement**, tuned by eye on
//! sheets of rolled people. They are the place to tune again.

use rand::Rng as _;
use serde_json::Value;

use super::dye;
use super::params::{GarmentParams, NONE, OutfitParams};
use super::surface::{GarmentTexture, SurfaceConfig};
use crate::extras::Extra;
use crate::plan::Rolls;
use crate::texture::SkinParams;

/// The colours of one outfit, sRGB.
struct Palette {
    /// The one that is looked at.
    loud: [f32; 3],
    /// The one that answers it: a trim, a lining, a sash.
    mate: [f32; 3],
    /// What everything else wears, light, middling and dark.
    quiet: [[f32; 3]; 3],
}

const fn palette(loud: [f32; 3], mate: [f32; 3], quiet: [[f32; 3]; 3]) -> Palette {
    Palette { loud, mate, quiet }
}

const WHITE: [f32; 3] = [0.91, 0.90, 0.87];
const CREAM: [f32; 3] = [0.87, 0.82, 0.72];
const SAND: [f32; 3] = [0.75, 0.68, 0.57];
const LIGHT_GREY: [f32; 3] = [0.68, 0.67, 0.66];
const CAMEL: [f32; 3] = [0.60, 0.45, 0.29];
const GREY: [f32; 3] = [0.45, 0.44, 0.43];
const CHOCOLATE: [f32; 3] = [0.27, 0.19, 0.14];
const CHARCOAL: [f32; 3] = [0.21, 0.21, 0.23];
const NAVY: [f32; 3] = [0.13, 0.16, 0.25];
const BLACK: [f32; 3] = [0.09, 0.09, 0.10];
const MUSTARD: [f32; 3] = [0.80, 0.63, 0.28];
const TERRACOTTA: [f32; 3] = [0.72, 0.38, 0.26];
const BLUSH: [f32; 3] = [0.86, 0.71, 0.68];
const BURGUNDY: [f32; 3] = [0.41, 0.11, 0.15];
const INK: [f32; 3] = [0.17, 0.27, 0.48];

/// What people wear on a day like any other.
const EVERYDAY: [Palette; 18] = [
    palette([0.11, 0.30, 0.32], MUSTARD, [CREAM, CAMEL, CHARCOAL]), // petrol
    palette([0.20, 0.42, 0.43], TERRACOTTA, [CREAM, SAND, CHARCOAL]), // teal
    palette([0.60, 0.27, 0.16], [0.20, 0.42, 0.43], [CREAM, SAND, NAVY]), // rust
    palette(TERRACOTTA, NAVY, [WHITE, SAND, CHOCOLATE]),
    palette([0.74, 0.53, 0.18], INK, [WHITE, LIGHT_GREY, NAVY]), // ochre
    palette(MUSTARD, [0.11, 0.30, 0.32], [WHITE, GREY, CHARCOAL]),
    palette([0.33, 0.36, 0.19], TERRACOTTA, [CREAM, CAMEL, CHOCOLATE]), // olive
    palette([0.52, 0.58, 0.45], BLUSH, [WHITE, SAND, CHARCOAL]),        // sage
    palette([0.13, 0.27, 0.19], MUSTARD, [CREAM, CAMEL, BLACK]),        // forest
    palette(BURGUNDY, BLUSH, [WHITE, GREY, CHARCOAL]),
    palette([0.58, 0.15, 0.14], NAVY, [WHITE, LIGHT_GREY, NAVY]), // brick red
    palette(
        [0.34, 0.20, 0.33],
        [0.62, 0.66, 0.52],
        [LIGHT_GREY, GREY, CHARCOAL],
    ), // plum
    palette([0.70, 0.47, 0.48], BURGUNDY, [CREAM, GREY, CHARCOAL]), // old rose
    palette([0.30, 0.40, 0.55], [0.60, 0.27, 0.16], [WHITE, SAND, NAVY]), // slate blue
    palette(INK, MUSTARD, [WHITE, GREY, CHARCOAL]),
    palette([0.60, 0.70, 0.79], INK, [WHITE, LIGHT_GREY, NAVY]), // pale blue
    palette(
        [0.58, 0.54, 0.68],
        [0.34, 0.20, 0.33],
        [WHITE, LIGHT_GREY, CHARCOAL],
    ), // lavender
    palette(CAMEL, BURGUNDY, [CREAM, SAND, CHOCOLATE]),
];

const GOLD: [f32; 3] = [0.79, 0.61, 0.27];
const SILVER: [f32; 3] = [0.74, 0.75, 0.77];

/// What comes out of a tale: deep dyes, and metal on them.
const FABLED: [Palette; 8] = [
    palette(
        [0.12, 0.15, 0.36],
        GOLD,
        [[0.80, 0.77, 0.70], [0.36, 0.38, 0.47], [0.11, 0.12, 0.18]],
    ),
    palette(
        [0.48, 0.09, 0.11],
        GOLD,
        [CREAM, [0.45, 0.36, 0.30], [0.16, 0.11, 0.11]],
    ),
    palette(
        [0.13, 0.26, 0.17],
        GOLD,
        [CREAM, [0.45, 0.40, 0.28], [0.15, 0.13, 0.10]],
    ),
    palette(
        [0.29, 0.14, 0.40],
        SILVER,
        [LIGHT_GREY, [0.40, 0.36, 0.46], [0.13, 0.11, 0.17]],
    ),
    palette(
        [0.10, 0.32, 0.34],
        [0.74, 0.44, 0.26],
        [CREAM, [0.42, 0.42, 0.38], [0.11, 0.14, 0.15]],
    ),
    palette(
        [0.84, 0.82, 0.77],
        GOLD,
        [WHITE, [0.58, 0.55, 0.50], [0.27, 0.25, 0.25]],
    ),
    palette(
        [0.13, 0.12, 0.14],
        [0.55, 0.10, 0.12],
        [LIGHT_GREY, GREY, BLACK],
    ),
    palette(
        [0.43, 0.30, 0.19],
        [0.22, 0.34, 0.24],
        [CREAM, SAND, CHOCOLATE],
    ),
];

/// What comes from a century that is not here yet: shells, and light on them.
const DISTANT: [Palette; 6] = [
    palette(
        [0.84, 0.86, 0.88],
        [0.22, 0.78, 0.90],
        [WHITE, [0.46, 0.49, 0.53], [0.13, 0.14, 0.17]],
    ),
    palette(
        [0.15, 0.16, 0.19],
        [0.98, 0.52, 0.14],
        [LIGHT_GREY, GREY, BLACK],
    ),
    palette(
        [0.13, 0.12, 0.17],
        [0.70, 0.36, 0.95],
        [LIGHT_GREY, [0.38, 0.36, 0.44], BLACK],
    ),
    palette(
        [0.20, 0.27, 0.36],
        [0.35, 0.92, 0.72],
        [LIGHT_GREY, [0.42, 0.47, 0.52], [0.10, 0.12, 0.16]],
    ),
    palette(
        [0.70, 0.22, 0.13],
        [0.96, 0.86, 0.62],
        [WHITE, GREY, CHARCOAL],
    ),
    palette(
        [0.42, 0.45, 0.38],
        [0.80, 0.92, 0.30],
        [SAND, GREY, [0.14, 0.15, 0.14]],
    ),
];

/// The metal a breastplate is beaten of.
const PLATES: [([f32; 3], f32); 4] = [
    ([0.74, 0.74, 0.76], 46.0), // steel
    ([0.40, 0.41, 0.45], 24.0), // blackened
    ([0.72, 0.54, 0.33], 18.0), // bronze
    ([0.84, 0.70, 0.42], 12.0), // gilt
];

/// Denim, and how often each wash is drawn.
const DENIMS: [([f32; 3], f32); 5] = [
    ([0.23, 0.30, 0.41], 34.0), // mid blue
    ([0.13, 0.17, 0.26], 26.0), // indigo
    ([0.45, 0.54, 0.64], 14.0), // washed
    ([0.13, 0.13, 0.14], 16.0), // black
    ([0.36, 0.36, 0.37], 10.0), // grey
];

/// Boots and belts: leathers.
const LEATHERS: [([f32; 3], f32); 5] = [
    ([0.44, 0.27, 0.17], 30.0), // tan
    ([0.29, 0.17, 0.11], 28.0), // brown
    ([0.11, 0.10, 0.10], 30.0), // black
    ([0.35, 0.12, 0.11], 7.0),  // oxblood
    ([0.55, 0.50, 0.42], 5.0),  // stone suede
];

/// Sneakers, and the colour of their heel.
const SNEAKERS: [([f32; 3], f32); 5] = [
    ([0.81, 0.79, 0.76], 44.0), // white
    ([0.14, 0.14, 0.15], 22.0), // black
    ([0.48, 0.48, 0.49], 12.0), // grey
    ([0.72, 0.64, 0.52], 10.0), // sand
    ([0.17, 0.22, 0.34], 12.0), // navy
];

/// Lengths by cut: a span and a weight.
type Cuts = [((f32, f32), f32)];

const SLEEVES: &Cuts = &[
    ((0.0, 0.05), 6.0),
    ((0.22, 0.34), 58.0),
    ((0.45, 0.50), 8.0),
    ((0.72, 0.80), 6.0),
    ((1.0, 1.0), 22.0),
];
const TROUSER_LEGS: &Cuts = &[
    ((0.24, 0.36), 13.0),
    ((0.44, 0.48), 4.0),
    ((0.84, 0.92), 13.0),
    ((1.0, 1.0), 70.0),
];
const SKIRTS: &Cuts = &[((0.35, 0.65), 40.0), ((0.80, 1.0), 60.0)];
const LONG_SKIRTS: &Cuts = &[((0.55, 0.80), 25.0), ((1.0, 1.0), 75.0)];
const DRESSES: &Cuts = &[
    ((0.12, 0.42), 62.0),
    ((0.55, 0.75), 14.0),
    ((1.0, 1.0), 24.0),
];
const TUNICS: &Cuts = &[((1.0, 1.0), 70.0), ((0.4, 0.8), 30.0)];
const JACKETS: &Cuts = &[((1.0, 1.0), 86.0), ((0.72, 0.84), 14.0)];
const SHIRTS: &Cuts = &[
    ((1.0, 1.0), 58.0),
    ((0.60, 0.72), 28.0),
    ((0.36, 0.44), 14.0),
];
const COATS: &Cuts = &[((1.0, 1.0), 65.0), ((0.55, 0.80), 35.0)];
const WHOLE: &Cuts = &[((1.0, 1.0), 1.0)];

/// How often a rolled garment is a visible weave rather than plain cloth.
const WOVEN: f64 = 0.10;

/// How often a rolled garment is a costume surface instead: the rare
/// surprise, the hair roll's dyed head for clothes.
const COSTUME: f64 = 0.015;

/// The surfaces a costume draws from: the ones that read as something worn.
const COSTUMES: [&str; 5] = ["Metal", "Chitin", "Enamel", "Truchet", "Encaustic"];

/// How far apart in lightness a top and its trousers must sit before they
/// read as two garments.
const PAIR_CONTRAST: f32 = 0.12;

/// How near a garment's colour may come to the skin under it before it reads
/// as bare skin.
const SKIN_CONTRAST: f32 = 0.14;

/// Which piece of a look carries its colour.
#[derive(Clone, Copy, PartialEq)]
enum Loud {
    Over,
    Top,
    Trousers,
    None,
}

/// What an outfit is about.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Everyday,
    /// A tunic, armour, a cloak: somebody on the way somewhere.
    Wanderer,
    /// A robe to the ankle.
    Mage,
    /// A suit with lights on it.
    Traveller,
}

/// How often a look that is not everyday is drawn: on anybody, and on
/// somebody who has extras.
const FABULOUS: [f64; 2] = [0.045, 0.62];

/// Draws a fresh outfit. `frame` is the record's femininity, -1 to 1;
/// `extras` are this person's horns, wings and the like: people who have some
/// dress for them, and nothing lies on a back that is taken.
///
/// Every stream is drawn on every roll whatever the branches decide: a draw
/// that is skipped costs nothing, and one that is added moves no other axis
/// on any seed.
pub(crate) fn reroll_outfit(
    outfit: &mut OutfitParams,
    rolls: &Rolls,
    skin: &SkinParams,
    frame: f32,
    extras: &[Extra],
) {
    let tone = skin.base_tone().to_array();
    let frame = frame.clamp(-1.0, 1.0);
    let fabulous = [Look::Wanderer, Look::Mage, Look::Traveller]
        [rolls.pick("outfit.fabulous", &[44.0, 26.0, 30.0])];
    let look = if rolls.chance("outfit.look", FABULOUS[usize::from(!extras.is_empty())]) {
        fabulous
    } else {
        Look::Everyday
    };
    let [top, over, trousers, shoes] = pieces(rolls, look, frame);
    let over = match over {
        "cloak" | "hoodie" if extras.iter().any(Extra::on_the_back) => NONE,
        _ => over,
    };
    let colours = match look {
        Look::Everyday => &EVERYDAY[rolls.pick("outfit.palette", &[1.0; EVERYDAY.len()])],
        Look::Wanderer | Look::Mage => &FABLED[rolls.pick("outfit.fabled", &[1.0; FABLED.len()])],
        Look::Traveller => &DISTANT[rolls.pick("outfit.distant", &[1.0; DISTANT.len()])],
    };
    let loud = match look {
        Look::Everyday if over == NONE => {
            [Loud::Top, Loud::Trousers, Loud::None][rolls.pick("outfit.loud", &[66.0, 12.0, 22.0])]
        }
        Look::Everyday => {
            [Loud::Over, Loud::Top, Loud::None][rolls.pick("outfit.loud", &[56.0, 18.0, 26.0])]
        }
        _ if over == NONE || over == "breastplate" => Loud::Top,
        _ => Loud::Over,
    };
    let main = dyed(rolls, colours);
    // The quiet ones, each a little lighter or darker than the next one's.
    let quiet = |garment: &str, weights: [f32; 3]| {
        let own = colours.quiet[rolls.pick(&format!("{garment}.quiet"), &weights)];
        shaded(rolls, garment, own)
    };
    let mate = shaded(rolls, "outfit.mate", colours.mate);

    // The trousers keep clear of the skin; the top keeps clear of both, and
    // is settled against the two together; what goes over it, of the top.
    let denim = shaded(
        rolls,
        "outfit.trousers",
        weighted(rolls, "outfit.trousers.colour", &DENIMS),
    );
    let trousers_colour = {
        let own = if trousers == "jeans" {
            denim
        } else if loud == Loud::Trousers {
            main
        } else {
            quiet("outfit.trousers", [8.0, 34.0, 58.0])
        };
        settle(own, |colour| clear_of(colour, tone))
    };
    let top_colour = {
        let own = if loud == Loud::Top {
            main
        } else {
            quiet("outfit.top", [58.0, 18.0, 24.0])
        };
        settle(own, |colour| {
            clear_of(colour, tone)
                && (top == "dress"
                    || (lightness(colour) - lightness(trousers_colour)).abs() >= PAIR_CONTRAST)
        })
    };
    let plate = weighted(rolls, "outfit.over.plate", &PLATES);
    let over_colour = {
        let own = if over == "breastplate" {
            plate
        } else if loud == Loud::Over {
            main
        } else {
            quiet("outfit.over", [16.0, 40.0, 44.0])
        };
        settle(own, |colour| {
            (lightness(colour) - lightness(top_colour)).abs() >= PAIR_CONTRAST
                && !same(colour, trousers_colour)
        })
    };

    let leather = shaded(
        rolls,
        "outfit.leather",
        weighted(rolls, "outfit.leather.colour", &LEATHERS),
    );
    let shoe_colour = match shoes {
        "sneakers" => weighted(rolls, "outfit.shoes.colour", &SNEAKERS),
        "techboots" => shaded(
            rolls,
            "outfit.shoes",
            if lightness(over_colour) > 0.5 {
                colours.quiet[1]
            } else {
                colours.loud
            },
        ),
        _ => leather,
    };
    // A small second colour picks up the loud piece, now and then.
    let echo = match loud {
        Loud::Over => over_colour,
        Loud::Top => top_colour,
        Loud::Trousers => trousers_colour,
        Loud::None => mate,
    };
    let lined = rolls.chance("outfit.over.lined", 0.45);
    let heeled = rolls.chance("outfit.shoes.heeled", 0.6);
    let banded = rolls.chance("outfit.top.banded", 0.25);

    outfit.top = GarmentParams {
        style: top.to_owned(),
        colour: top_colour,
        accent: match top {
            "tunic" | "dress" => Some(mate),
            // Seldom, and never on wool.
            "sweater" => None,
            _ => banded.then_some(if loud == Loud::Top { mate } else { echo }),
        },
        length: length(
            rolls,
            "outfit.top",
            match (top, over) {
                ("dress", _) => DRESSES,
                ("tunic", _) => TUNICS,
                // Bare arms out of armour or a waistcoat look half dressed.
                ("sweater", _) | (_, "waistcoat" | "breastplate") => WHOLE,
                _ => SLEEVES,
            },
        ),
        texture: texture(rolls, "outfit.top"),
    };
    outfit.over = GarmentParams {
        style: over.to_owned(),
        colour: over_colour,
        accent: match over {
            "robe" | "cloak" | "suit" => Some(mate),
            "breastplate" => lined.then_some(GOLD),
            "hoodie" | "shirt" => None,
            "waistcoat" => Some(shaded(rolls, "outfit.lining", colours.quiet[2])),
            _ => lined.then_some(mate),
        },
        length: length(
            rolls,
            "outfit.over",
            match over {
                "shirt" => SHIRTS,
                "coat" | "overcoat" => COATS,
                "jacket" => JACKETS,
                _ => WHOLE,
            },
        ),
        // Metal and shells are what they are.
        texture: texture(rolls, "outfit.over").filter(|_| !matches!(over, "breastplate" | "suit")),
    };
    let long = matches!(over, "coat" | "overcoat" | "robe" | "cloak");
    let legs = match trousers {
        "skirt" => SKIRTS,
        "longskirt" => LONG_SKIRTS,
        _ if look != Look::Everyday || shoes == "tallboots" => WHOLE,
        _ => TROUSER_LEGS,
    };
    let leg = length(rolls, "outfit.trousers", legs);
    outfit.trousers = GarmentParams {
        style: trousers.to_owned(),
        colour: trousers_colour,
        accent: match trousers {
            // A belt goes with the boots.
            "jeans" => Some(leather),
            "longskirt" => banded.then_some(mate),
            _ => None,
        },
        // Nobody wears shorts under a coat, and a skirt ends above its hem.
        length: match (long, trousers) {
            (true, "skirt") => leg.min(0.75),
            (true, _) => leg.max(0.86),
            _ => leg,
        },
        texture: texture(rolls, "outfit.trousers"),
    };
    outfit.shoes = GarmentParams {
        style: shoes.to_owned(),
        colour: shoe_colour,
        accent: match shoes {
            "sneakers" => heeled.then_some(echo),
            "techboots" => Some(mate),
            _ => None,
        },
        length: 1.0,
        texture: None,
    };
}

/// The garments of a look: a top, what goes over it, trousers and shoes that
/// are worn together.
fn pieces(rolls: &Rolls, look: Look, frame: f32) -> [&'static str; 4] {
    let gown = rolls.chance("outfit.gown", 0.35 + 0.35 * f64::from(frame));
    match look {
        Look::Everyday => {
            let top = ["tee", "top", "sweater", "tank", "dress"][rolls.pick(
                "outfit.top.style",
                &[36.0, 25.0, 17.0, 8.0, 7.5 + 7.5 * frame],
            )];
            let over = [NONE, "jacket", "shirt", "coat", "hoodie", "waistcoat"]
                [rolls.pick("outfit.over.style", &[36.0, 20.0, 13.0, 11.0, 12.0, 8.0])];
            // Two cuts of coat, and either on anyone.
            let straight = rolls.chance("outfit.over.straight", 0.5 - 0.3 * f64::from(frame));
            let over = match (top, over) {
                // One thick thing is enough.
                ("sweater", "shirt" | "hoodie" | "jacket") => NONE,
                ("dress", "shirt" | "hoodie" | "waistcoat") => NONE,
                (_, "coat") if straight => "overcoat",
                (_, over) => over,
            };
            let trousers = ["jeans", "slims", "cargo", "skirt", "longskirt"][rolls.pick(
                "outfit.trousers.style",
                &[44.0, 29.0, 13.0, 8.0 + 8.0 * frame, 4.0 + 4.0 * frame],
            )];
            // A skirt goes with something that ends at the waist.
            let over = match (trousers, over) {
                ("longskirt", "coat" | "overcoat" | "hoodie") => NONE,
                (_, over) => over,
            };
            let weights = match (top, trousers) {
                ("dress", _) | (_, "skirt" | "longskirt") => [24.0, 40.0, 14.0, 22.0],
                (_, "slims") => [38.0, 34.0, 24.0, 4.0],
                (_, "cargo") => [62.0, 34.0, 0.0, 4.0],
                _ => [66.0, 28.0, 0.0, 6.0],
            };
            let shoes = ["sneakers", "boots", "tallboots", "sandals"]
                [rolls.pick("outfit.shoes.style", &weights)];
            // No one wears sandals under a winter coat.
            let shoes = match (over, shoes) {
                ("coat" | "overcoat", "sandals") => "boots",
                (_, shoes) => shoes,
            };
            [top, over, trousers, shoes]
        }
        Look::Wanderer => {
            let over = [NONE, "cloak", "breastplate"]
                [rolls.pick("outfit.wanderer.over", &[22.0, 40.0, 38.0])];
            let shoes = ["tallboots", "boots", "sandals"]
                [rolls.pick("outfit.wanderer.shoes", &[64.0, 26.0, 10.0])];
            [
                if gown && over != "breastplate" {
                    "dress"
                } else {
                    "tunic"
                },
                over,
                "slims",
                shoes,
            ]
        }
        Look::Mage => {
            let shoes = ["boots", "sandals"][rolls.pick("outfit.mage.shoes", &[62.0, 38.0])];
            ["top", "robe", "slims", shoes]
        }
        Look::Traveller => {
            let trousers =
                ["slims", "cargo"][rolls.pick("outfit.traveller.trousers", &[70.0, 30.0])];
            ["top", "suit", trousers, "techboots"]
        }
    }
}

/// One of a weighted table.
fn weighted(rolls: &Rolls, axis: &str, table: &[([f32; 3], f32)]) -> [f32; 3] {
    let weights: Vec<f32> = table.iter().map(|(_, weight)| *weight).collect();
    table[rolls.pick(axis, &weights)].0
}

/// The palette's own colour as this person has it: a little to one side on
/// the wheel, and now and then off the card altogether.
fn dyed(rolls: &Rolls, colours: &Palette) -> [f32; 3] {
    let any = dye(
        rolls.range("outfit.dye.hue", 0.0, 1.0),
        rolls.range("outfit.dye.shade", 0.2, 0.8),
    );
    // Off the wheel it is a paint; cloth takes a dye less evenly, and this
    // one leans to what goes with the rest.
    let share = if rolls.chance("outfit.dye.wild", 0.12) {
        0.5
    } else {
        0.10
    };
    let mixed = std::array::from_fn(|k| colours.loud[k] + (any[k] - colours.loud[k]) * share);
    shaded(rolls, "outfit.dye", mixed)
}

/// A colour a little lighter or darker than its table has it.
fn shaded(rolls: &Rolls, garment: &str, colour: [f32; 3]) -> [f32; 3] {
    let value = rolls.range(&format!("{garment}.value"), 0.86, 1.12);
    colour.map(|channel| (channel * value).clamp(0.0, 1.0))
}

/// Whether two garments would read as one.
fn same(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f32>() < 0.12 * 0.12
}

/// A garment's length: a cut from `cuts`, then a length inside its span.
fn length(rolls: &Rolls, garment: &str, cuts: &Cuts) -> f32 {
    let weights: Vec<f32> = cuts.iter().map(|(_, weight)| *weight).collect();
    let within = rolls.range(&format!("{garment}.length"), 0.0, 1.0);
    let ((low, high), _) = cuts[rolls.pick(&format!("{garment}.cut"), &weights)];
    low + (high - low) * within
}

/// A garment's texture, if the roll gives it one: a weave a fifth of the
/// time, a costume surface rarely, plain cloth otherwise.
fn texture(rolls: &Rolls, garment: &str) -> Option<GarmentTexture> {
    let draw = |axis: &str| format!("{garment}.{axis}");
    let woven = rolls.chance(&draw("woven"), WOVEN);
    let costume = rolls.chance(&draw("costume"), COSTUME);
    let weave = weave(rolls, garment);
    let dressing = COSTUMES[rolls.pick(&draw("costumeSurface"), &[1.0; COSTUMES.len()])];
    let seed = rolls.stream(&draw("surfaceSeed")).random::<u32>();
    let scale = rolls.range(&draw("tile"), 3.0, 7.0);
    let surface = if costume {
        reseeded(SurfaceConfig::named(dressing)?, seed)
    } else if woven {
        weave
    } else {
        return None;
    };
    Some(GarmentTexture {
        surface,
        scale,
        rotation: 0.0,
    })
}

/// A woven fabric in near-white threads, so the garment's colour is the
/// cloth's and the weave is what the texture adds.
fn weave(rolls: &Rolls, garment: &str) -> SurfaceConfig {
    use symbios_texture::fabric::{FabricConfig, WeaveKind};
    let draw = |axis: &str| format!("{garment}.{axis}");
    let weave = match rolls.pick(&draw("weave"), &[40.0, 35.0, 10.0, 15.0]) {
        1 => WeaveKind::Twill,
        2 => WeaveKind::Satin,
        3 => WeaveKind::Basket,
        _ => WeaveKind::Plain,
    };
    // The fabric's own colours are linear. A weft a little darker than the
    // warp is what shows the weave under a dye; the same colour both ways
    // reads as felt.
    let warp = 0.92;
    let weft = warp - rolls.range(&draw("twoTone"), 0.02, 0.25);
    SurfaceConfig::Fabric(FabricConfig {
        seed: rolls.stream(&draw("fabricSeed")).random::<u32>(),
        weave,
        thread_count: rolls.range(&draw("threads"), 14.0, 36.0).round().into(),
        weave_contrast: rolls.range(&draw("contrast"), 0.3, 0.8).into(),
        fuzz: rolls.range(&draw("fuzz"), 0.15, 0.5).into(),
        color_warp: [warp; 3],
        color_weft: [weft; 3],
        ..FabricConfig::default()
    })
}

/// A surface with its seed replaced, for the generators that have one.
///
/// Through the wire rather than per generator, because the costume list is
/// names and every surface calls its seed `seed`.
fn reseeded(surface: SurfaceConfig, seed: u32) -> SurfaceConfig {
    let mut wire = surface.to_wire();
    if wire.contains_key("seed") {
        wire.insert("seed".into(), Value::from(seed));
    }
    SurfaceConfig::from_wire(&wire)
}

/// How light a colour reads, as sRGB luma.
fn lightness(colour: [f32; 3]) -> f32 {
    0.2126 * colour[0] + 0.7152 * colour[1] + 0.0722 * colour[2]
}

/// `colour`, or the nearest of its lighter and darker versions that reads
/// as it should.
///
/// Out in thirds toward white and toward black, lighter first at each step;
/// the colour itself if nothing within three steps either way will do, which
/// neither garment of seeds 0 to 4,999 needed at any of eleven even steps
/// along the melanin ramp.
fn settle(colour: [f32; 3], reads: impl Fn([f32; 3]) -> bool) -> [f32; 3] {
    let lighter = |c: [f32; 3]| c.map(|channel| channel + (1.0 - channel) / 3.0);
    let darker = |c: [f32; 3]| c.map(|channel| channel * 2.0 / 3.0);
    let (mut up, mut down) = (colour, colour);
    let mut candidates = vec![colour];
    for _ in 0..3 {
        up = lighter(up);
        down = darker(down);
        candidates.extend([up, down]);
    }
    candidates
        .into_iter()
        .find(|&candidate| reads(candidate))
        .unwrap_or(colour)
}

/// Whether a colour sits far enough from a skin tone not to read as it.
fn clear_of(colour: [f32; 3], tone: [f32; 3]) -> bool {
    colour
        .iter()
        .zip(tone)
        .map(|(a, b)| (a - b) * (a - b))
        .sum::<f32>()
        .sqrt()
        >= SKIN_CONTRAST
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dress::{OVERS, SHOES, SHORTS, TOPS, TROUSERS};

    fn rolled(seed: i64) -> OutfitParams {
        let mut outfit = OutfitParams::default();
        let horns = [Extra::new("horns", "")];
        reroll_outfit(
            &mut outfit,
            &Rolls::new(seed),
            &SkinParams::default(),
            0.0,
            if seed % 4 == 0 { &horns } else { &[] },
        );
        outfit.sanitize();
        outfit
    }

    #[test]
    fn a_seed_always_dresses_the_same_way() {
        assert_eq!(rolled(42), rolled(42));
        assert_ne!(rolled(42), rolled(43));
    }

    #[test]
    fn a_rolled_population_varies_in_every_way_an_outfit_can() {
        // What the owner asked for: seeded bodies that do not all wear one
        // outfit. Over two hundred seeds every axis has to move, and the
        // distributions have to land where the tables put them.
        let outfits: Vec<OutfitParams> = (0..200).map(rolled).collect();
        let distinct = |read: &dyn Fn(&OutfitParams) -> [i64; 3]| {
            let mut seen: Vec<[i64; 3]> = outfits.iter().map(read).collect();
            seen.sort_unstable();
            seen.dedup();
            seen.len()
        };
        let quantised = |colour: [f32; 3]| colour.map(|channel| (channel * 1000.0).round() as i64);
        assert!(distinct(&|o| quantised(o.top.colour)) > 100);
        assert!(distinct(&|o| quantised(o.trousers.colour)) > 100);

        let sleeved = |o: &&OutfitParams| matches!(o.top.style.as_str(), "tee" | "top" | "sweater");
        let capped = outfits
            .iter()
            .filter(sleeved)
            .filter(|o| o.top.length <= 0.05)
            .count();
        let long = outfits
            .iter()
            .filter(sleeved)
            .filter(|o| o.top.length == 1.0)
            .count();
        let shorts = outfits.iter().filter(|o| o.trousers.length < 0.31).count();
        let full = outfits.iter().filter(|o| o.trousers.length == 1.0).count();
        assert!((2..=30).contains(&capped), "{capped} in cap sleeves");
        assert!((35..=120).contains(&long), "{long} long-sleeved");
        assert!((4..=40).contains(&shorts), "{shorts} in shorts");
        assert!((100..=180).contains(&full), "{full} full-length");

        // Every piece of the wardrobe is worn by somebody.
        for (styles, worn) in [
            (
                &TOPS[..],
                outfits.iter().map(|o| &o.top.style).collect::<Vec<_>>(),
            ),
            (&OVERS[..], outfits.iter().map(|o| &o.over.style).collect()),
            (
                &TROUSERS[..],
                outfits.iter().map(|o| &o.trousers.style).collect(),
            ),
            (&SHOES[..], outfits.iter().map(|o| &o.shoes.style).collect()),
        ] {
            for style in styles.iter().filter(|style| **style != NONE) {
                assert!(worn.iter().any(|own| own == style), "nobody wears {style}");
            }
        }

        let textured = outfits.iter().filter(|o| o.is_textured()).count();
        assert!(
            (30..=110).contains(&textured),
            "{textured} of 200 rolled bodies carry a texture"
        );
    }

    #[test]
    fn a_rolled_outfit_is_already_in_range() {
        for seed in 0..100 {
            let outfit = rolled(seed);
            let mut again = outfit.clone();
            again.sanitize();
            assert_eq!(again, outfit, "seed {seed} rolled off the wire's grid");
            assert!(outfit.trousers.length >= SHORTS);
        }
    }

    #[test]
    fn a_top_and_its_trousers_never_read_as_one_garment() {
        // Under a dress no trousers are worn.
        for (seed, outfit) in (0..300)
            .map(|seed| (seed, rolled(seed)))
            .filter(|(_, outfit)| outfit.top.style != "dress")
        {
            let apart = (lightness(outfit.top.colour) - lightness(outfit.trousers.colour)).abs();
            let distance = outfit
                .top
                .colour
                .iter()
                .zip(outfit.trousers.colour)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(
                apart >= PAIR_CONTRAST * 0.5 || distance > 0.15,
                "seed {seed}: {:?} over {:?}",
                outfit.top.colour,
                outfit.trousers.colour
            );
        }
    }

    #[test]
    fn nothing_lies_on_a_back_that_is_taken() {
        let skin = SkinParams::default();
        let mut lay = 0;
        for seed in 0..400 {
            let over = |extras: &[Extra]| {
                let mut outfit = OutfitParams::default();
                reroll_outfit(&mut outfit, &Rolls::new(seed), &skin, 0.0, extras);
                matches!(outfit.over.style.as_str(), "cloak" | "hoodie")
            };
            lay += usize::from(over(&[Extra::new("horns", "")]));
            assert!(!over(&[Extra::new("cape", "")]), "seed {seed}");
            assert!(!over(&[Extra::new("wings", "")]), "seed {seed}");
        }
        assert!(lay > 20, "only {lay} cloaks and hoods on others");
    }

    #[test]
    fn a_garment_is_never_the_colour_of_the_skin_under_it() {
        // Across the complexion ramp, since the rule reads the skin.
        for melanin in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let skin = SkinParams {
                melanin,
                ..SkinParams::default()
            };
            let tone = skin.base_tone().to_array();
            for seed in 0..200 {
                let mut outfit = OutfitParams::default();
                reroll_outfit(&mut outfit, &Rolls::new(seed), &skin, 0.0, &[]);
                for colour in [outfit.top.colour, outfit.trousers.colour] {
                    let distance = colour
                        .iter()
                        .zip(tone)
                        .map(|(a, b)| (a - b) * (a - b))
                        .sum::<f32>()
                        .sqrt();
                    assert!(
                        distance >= SKIN_CONTRAST * 0.5,
                        "seed {seed} at melanin {melanin}: {colour:?} on skin {tone:?}"
                    );
                }
            }
        }
    }
}
