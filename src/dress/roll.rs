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
//! about them already: horns, wings, a mark that glows. So is what somebody
//! puts on for a feast or brings from elsewhere, a gown, a kimono, a kilt:
//! each with what belongs to it, for alone among everyday things it reads as
//! a mistake.
//!
//! **Culture, not anatomy**, with one gentle lean: how often a skirt or a
//! dress is drawn reads the frame axis, as the haircut does since #486. The
//! other things read are legibility: a top the colour of the skin under it
//! reads as bare skin, and two garments of one lightness read as one.
//!
//! Every weight here is **a judgement, not a measurement**, tuned by eye on
//! sheets of rolled people. They are the place to tune again.

mod more;

use rand::Rng as _;
use serde_json::Value;

use super::dye;
use super::params::{FIT_RANGE, GarmentParams, NONE, OutfitParams};
use super::surface::{GarmentTexture, SurfaceConfig};
use crate::extras::Extra;
use crate::hair::ScalpStyle;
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

/// The leather of a biker's jacket.
const HIDES: [([f32; 3], f32); 4] = [
    ([0.10, 0.10, 0.11], 62.0), // black
    ([0.24, 0.15, 0.11], 20.0), // dark brown
    ([0.33, 0.10, 0.11], 12.0), // oxblood
    ([0.80, 0.75, 0.66], 6.0),  // cream
];

/// What a trench coat is cut from.
const GABARDINES: [([f32; 3], f32); 4] = [
    ([0.74, 0.63, 0.45], 52.0), // sand
    (NAVY, 20.0),
    (BLACK, 16.0),
    ([0.36, 0.37, 0.27], 12.0), // olive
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

/// A raincoat, and what it is bright with.
const OILSKINS: [([f32; 3], f32); 5] = [
    ([0.86, 0.68, 0.16], 46.0), // yellow
    ([0.18, 0.25, 0.38], 20.0), // navy
    ([0.62, 0.17, 0.14], 14.0), // red
    ([0.30, 0.38, 0.29], 12.0), // moss
    ([0.70, 0.76, 0.78], 8.0),  // fog
];

/// The rubber of a boot.
const RUBBERS: [([f32; 3], f32); 4] = [
    ([0.16, 0.24, 0.19], 40.0), // green
    ([0.12, 0.13, 0.15], 26.0), // black
    ([0.84, 0.66, 0.16], 20.0), // yellow
    ([0.58, 0.15, 0.13], 14.0), // red
];

/// What a hat of straw is plaited from, and the wood of a clog.
const STRAWS: [([f32; 3], f32); 3] = [
    ([0.85, 0.74, 0.51], 60.0), // pale
    ([0.74, 0.59, 0.36], 28.0), // ripe
    ([0.90, 0.85, 0.74], 12.0), // bleached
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
const TRENCHES: &Cuts = &[((1.0, 1.0), 55.0), ((0.75, 0.95), 45.0)];
const PARKAS: &Cuts = &[((1.0, 1.0), 70.0), ((0.70, 0.95), 30.0)];
/// A sleeve or none: a vest.
const VESTS: &Cuts = &[((1.0, 1.0), 90.0), ((0.18, 0.18), 10.0)];
const PADDED: &Cuts = &[((1.0, 1.0), 86.0), ((0.0, 0.0), 14.0)];
const POLOS: &Cuts = &[((0.24, 0.40), 88.0), ((1.0, 1.0), 12.0)];
const SUNDRESSES: &Cuts = &[((0.80, 1.0), 1.0)];
const GOWNS: &Cuts = &[((1.0, 1.0), 70.0), ((0.85, 0.95), 30.0)];
const KIMONOS: &Cuts = &[((1.0, 1.0), 72.0), ((0.30, 0.75), 28.0)];
const TAILS: &Cuts = &[((1.0, 1.0), 60.0), ((0.80, 0.95), 40.0)];
const JUDOKA: &Cuts = &[((1.0, 1.0), 50.0), ((0.60, 0.90), 50.0)];
const MAIL: &Cuts = &[((1.0, 1.0), 60.0), ((0.50, 0.85), 40.0)];
/// Above the knee, all of them: a pleated skirt and a kilt.
const PLEATS: &Cuts = &[((0.45, 0.70), 60.0), ((0.80, 1.0), 40.0)];
/// To the ankle, or to below the knee.
const LEGGINGS: &Cuts = &[((1.0, 1.0), 74.0), ((0.62, 0.74), 26.0)];
const KILTS: &Cuts = &[((1.0, 1.0), 1.0)];
/// No sleeve at all, as under a sari.
const BARE: &Cuts = &[((0.0, 0.0), 1.0)];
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
    /// Dressed for a feast, or as people dress elsewhere.
    Feast,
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

/// How often one that is everyday is a feast's instead.
const FEAST: f64 = 0.10;

/// Draws a fresh outfit. `frame` is the record's femininity, -1 to 1;
/// `extras` are this person's horns, wings and the like: people who have some
/// dress for them, and nothing lies on a back that is taken. `hair` is what
/// is on the head already: some of it no hat goes on.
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
    hair: &ScalpStyle,
) {
    let tone = skin.base_tone().to_array();
    let frame = frame.clamp(-1.0, 1.0);
    let fabulous = [Look::Wanderer, Look::Mage, Look::Traveller]
        [rolls.pick("outfit.fabulous", &[44.0, 26.0, 30.0])];
    let look = if rolls.chance("outfit.look", FABULOUS[usize::from(!extras.is_empty())]) {
        fabulous
    } else if rolls.chance("outfit.feast", FEAST) {
        Look::Feast
    } else {
        Look::Everyday
    };
    let first = pieces(rolls, look, frame);
    let [top, over, trousers, shoes] = more::swapped(rolls, look, frame, first);
    let over = match over {
        "cloak" | "hoodie" | "parka" | "raincoat" if extras.iter().any(Extra::on_the_back) => NONE,
        _ => over,
    };
    let worn = [top, over, trousers, shoes];
    let [hands, neck] = more::smalls(rolls, look, worn, small(rolls, look, top, over));
    let crowned = extras.iter().any(Extra::on_the_head);
    let hat = more::hat(rolls, look, worn, hair, crowned);
    let tied = matches!(neck, "tie" | "bow");
    let colours = match look {
        Look::Everyday | Look::Feast => {
            &EVERYDAY[rolls.pick("outfit.palette", &[1.0; EVERYDAY.len()])]
        }
        Look::Wanderer | Look::Mage => &FABLED[rolls.pick("outfit.fabled", &[1.0; FABLED.len()])],
        Look::Traveller => &DISTANT[rolls.pick("outfit.distant", &[1.0; DISTANT.len()])],
    };
    let loud = match look {
        _ if over == "puffer" || over == "mail" => Loud::Over,
        _ if matches!(trousers, "tutu" | "harem") => Loud::Trousers,
        // Dyed, or white, whatever the rest is.
        _ if matches!(over, "raincoat" | "labcoat" | "toga" | "plate") => Loud::Top,
        // What has a dye of its own leaves the loud one to another.
        Look::Everyday if matches!(over, "denim" | "biker" | "trench") => {
            [Loud::Top, Loud::Trousers, Loud::None][rolls.pick("outfit.loud", &[62.0, 6.0, 32.0])]
        }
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
    let plate = weighted(rolls, "outfit.over.plate", &PLATES);
    let trousers_colour = {
        let own = if matches!(trousers, "jeans" | "dungarees") {
            denim
        } else if trousers == "cuisses" {
            plate
        } else if loud == Loud::Trousers {
            main
        } else {
            quiet("outfit.trousers", [8.0, 34.0, 58.0])
        };
        settle(own, |colour| clear_of(colour, tone))
    };
    let top_colour = {
        let own = if tied {
            // A tie is worn on a shirt, and that is a light one.
            quiet("outfit.top", [1.0, 0.0, 0.0])
        } else if loud == Loud::Top {
            main
        } else {
            quiet("outfit.top", [58.0, 18.0, 24.0])
        };
        settle(own, |colour| {
            clear_of(colour, tone)
                && (matches!(
                    top,
                    "dress" | "sundress" | "gown" | "hanbok" | "cheongsam" | "caftan"
                ) || (lightness(colour) - lightness(trousers_colour)).abs() >= PAIR_CONTRAST)
        })
    };
    let over_colour = {
        let own = match over {
            "breastplate" | "mail" | "plate" => plate,
            "raincoat" => weighted(rolls, "outfit.over.oilskin", &OILSKINS),
            "labcoat" | "toga" => shaded(rolls, "outfit.over", WHITE),
            "denim" => shaded(
                rolls,
                "outfit.over.denim",
                weighted(rolls, "outfit.over.denim.colour", &DENIMS),
            ),
            "biker" => weighted(rolls, "outfit.over.hide", &HIDES),
            "trench" => weighted(rolls, "outfit.over.gabardine", &GABARDINES),
            "gi" => quiet("outfit.over", [80.0, 0.0, 20.0]),
            _ if loud == Loud::Over => main,
            _ => quiet("outfit.over", [16.0, 40.0, 44.0]),
        };
        settle(own, |colour| {
            (lightness(colour) - lightness(top_colour)).abs() >= PAIR_CONTRAST
                && !same(colour, trousers_colour)
        })
    };

    let straw = shaded(
        rolls,
        "outfit.straw",
        weighted(rolls, "outfit.straw.colour", &STRAWS),
    );
    let heeled = rolls.chance("outfit.shoes.heeled", 0.6);
    let leather = shaded(
        rolls,
        "outfit.leather",
        weighted(rolls, "outfit.leather.colour", &LEATHERS),
    );
    let shoe_colour = match shoes {
        "sneakers" => weighted(rolls, "outfit.shoes.colour", &SNEAKERS),
        // Canvas is dyed as often as not.
        "hightops" if heeled => shaded(rolls, "outfit.shoes", colours.loud),
        "hightops" => weighted(rolls, "outfit.shoes.colour", &SNEAKERS),
        "rainboots" => weighted(rolls, "outfit.shoes.rubber", &RUBBERS),
        "clogs" => straw,
        "geta" => mate,
        "techboots" => shaded(
            rolls,
            "outfit.shoes",
            if lightness(over_colour) > 0.5 {
                colours.quiet[1]
            } else {
                colours.loud
            },
        ),
        // Of the same metal as what is worn with them.
        "greaves" => plate,
        "heels" | "flats" if heeled => shaded(rolls, "outfit.shoes", colours.loud),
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
    let banded = rolls.chance("outfit.top.banded", 0.25);

    outfit.top = GarmentParams {
        style: top.to_owned(),
        colour: top_colour,
        accent: match top {
            "tunic" | "dress" | "gown" | "sundress" | "hanbok" | "caftan" => Some(mate),
            // These have one that goes with every colour.
            "jersey" | "cheongsam" => lined.then_some(mate),
            // Seldom, and never on wool.
            "sweater" => None,
            // Its sash is red, or answers the rest.
            "pirate" => lined.then_some(mate),
            _ => banded.then_some(if loud == Loud::Top { mate } else { echo }),
        },
        length: length(
            rolls,
            "outfit.top",
            match (top, over) {
                ("dress", _) => DRESSES,
                ("sundress", _) => SUNDRESSES,
                ("gown", _) => GOWNS,
                ("tunic", _) => TUNICS,
                ("polo", _) => POLOS,
                (_, "sari") => BARE,
                // Bare arms out of armour or a waistcoat look half dressed,
                // and a tie wants a sleeve.
                (
                    "sweater" | "turtleneck" | "blouse" | "pirate" | "jersey" | "hanbok"
                    | "cheongsam" | "caftan",
                    _,
                )
                | (_, "waistcoat" | "breastplate" | "mail" | "plate" | "labcoat") => WHOLE,
                _ if tied => WHOLE,
                _ => SLEEVES,
            },
        ),
        fit: match top {
            "gown" | "sundress" | "dress" | "hanbok" | "cheongsam" | "caftan" => 0.0,
            // Nothing baggy goes under what is close itself.
            _ if over != NONE => sits(rolls, "outfit.top", 0.0),
            _ => sits(rolls, "outfit.top", 0.24),
        },
        texture: texture(rolls, "outfit.top"),
    };
    outfit.over = GarmentParams {
        style: over.to_owned(),
        colour: over_colour,
        accent: match over {
            "robe" | "cloak" | "suit" | "kimono" | "sari" => Some(mate),
            // The cloth over the rings is what is looked at.
            "mail" => Some(main),
            "breastplate" => lined.then_some(GOLD),
            // These have a second colour of their own that goes with the first.
            "hoodie" | "shirt" | "biker" | "denim" | "parka" | "trench" | "puffer" | "raincoat"
            | "labcoat" => None,
            "plate" => lined.then_some(GOLD),
            "waistcoat" => Some(shaded(rolls, "outfit.lining", colours.quiet[2])),
            _ => lined.then_some(mate),
        },
        length: length(
            rolls,
            "outfit.over",
            match over {
                "shirt" => SHIRTS,
                "coat" | "overcoat" | "labcoat" => COATS,
                "trench" => TRENCHES,
                "parka" | "cardigan" | "raincoat" => PARKAS,
                "jacket" | "blazer" => JACKETS,
                "denim" | "biker" => VESTS,
                "puffer" => PADDED,
                "kimono" => KIMONOS,
                "tailcoat" => TAILS,
                "gi" => JUDOKA,
                "mail" => MAIL,
                _ => WHOLE,
            },
        ),
        fit: match over {
            "jacket" | "shirt" | "hoodie" | "coat" | "overcoat" | "denim" | "cardigan"
            | "puffer" | "parka" | "bomber" | "raincoat" => sits(rolls, "outfit.over", 0.24),
            _ => 0.0,
        },
        // Metal, leather and shells are what they are.
        texture: texture(rolls, "outfit.over").filter(|_| {
            !matches!(
                over,
                "breastplate"
                    | "suit"
                    | "mail"
                    | "biker"
                    | "puffer"
                    | "kimono"
                    | "sari"
                    | "plate"
                    | "raincoat"
                    | "bomber"
            )
        }),
    };
    let long = matches!(
        over,
        "coat" | "overcoat" | "robe" | "cloak" | "trench" | "parka" | "raincoat" | "labcoat"
    );
    let legs = match trousers {
        "skirt" => SKIRTS,
        "longskirt" => LONG_SKIRTS,
        "pleated" => PLEATS,
        "kilt" => KILTS,
        "leggings" => LEGGINGS,
        "wide" | "dungarees" | "jumpsuit" | "joggers" | "breeches" | "harem" | "hakama"
        | "tutu" | "cuisses" => WHOLE,
        _ if look != Look::Everyday || tied || shoes == "tallboots" => WHOLE,
        _ => TROUSER_LEGS,
    };
    let leg = length(rolls, "outfit.trousers", legs);
    outfit.trousers = GarmentParams {
        style: trousers.to_owned(),
        colour: trousers_colour,
        accent: match trousers {
            // A belt goes with the boots.
            "jeans" => Some(leather),
            "longskirt" | "leggings" => banded.then_some(mate),
            "harem" => Some(mate),
            "cuisses" => lined.then_some(GOLD),
            _ => None,
        },
        // Nobody wears shorts under a coat, and a skirt ends above its hem.
        length: match (long, trousers) {
            (true, "skirt" | "pleated") => leg.min(0.75),
            (true, _) => leg.max(0.86),
            _ => leg,
        },
        fit: match trousers {
            "jeans" | "cargo" | "dungarees" | "joggers" | "jumpsuit" => {
                sits(rolls, "outfit.trousers", 0.30)
            }
            "slims" => sits(rolls, "outfit.trousers", 0.0),
            _ => 0.0,
        },
        // Steel is steel, and what is close on the leg is knitted.
        texture: texture(rolls, "outfit.trousers")
            .filter(|_| !matches!(trousers, "cuisses" | "leggings" | "tutu")),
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
        fit: 0.0,
        texture: None,
    };
    let whole = |style: &str, colour: [f32; 3], accent: Option<[f32; 3]>| GarmentParams {
        style: style.to_owned(),
        colour,
        accent,
        length: 1.0,
        fit: 0.0,
        texture: None,
    };
    // What nobody wears keeps the colours a record leaves unsaid.
    let bare = OutfitParams::default();
    let wool = if loud == Loud::None { main } else { mate };
    outfit.hands = match hands {
        NONE => bare.hands,
        "gauntlets" => whole(hands, plate, None),
        "mittens" | "fingerless" => whole(hands, wool, None),
        "evening" => whole(hands, if banded { mate } else { WHITE }, None),
        _ => whole(hands, leather, None),
    };
    outfit.neck = match neck {
        NONE => bare.neck,
        // Black to a tailcoat; else what answers the rest.
        "bow" if over == "tailcoat" => whole(neck, BLACK, None),
        "ruff" => whole(neck, WHITE, None),
        "garland" => whole(neck, colours.loud, None),
        _ => whole(neck, wool, None),
    };
    outfit.head = match hat {
        NONE => bare.head,
        "straw" | "sedge" => whole(hat, straw, None),
        "helm" => whole(hat, plate, None),
        "tophat" => whole(hat, BLACK, None),
        "kabuto" => whole(hat, colours.quiet[2], None),
        // A mage's is of the cloth the robe is of.
        "wizard" => whole(hat, over_colour, Some(leather)),
        "turban" => whole(hat, if banded { WHITE } else { mate }, None),
        "tricorne" | "furhat" => whole(hat, shaded(rolls, "outfit.hat", colours.quiet[2]), None),
        "felt" => whole(hat, quiet("outfit.hat", [10.0, 45.0, 45.0]), Some(leather)),
        "cap" | "bucket" if lined => whole(hat, quiet("outfit.hat", [30.0, 30.0, 40.0]), None),
        _ => whole(hat, wool, None),
    };
}

/// One of a table of names, each as often as it says.
fn drawn(rolls: &Rolls, axis: &str, table: &[(&'static str, f32)]) -> &'static str {
    let weights: Vec<f32> = table.iter().map(|(_, weight)| weight.max(0.0)).collect();
    table[rolls.pick(axis, &weights)].0
}

/// How a garment sits: as it was sewn on most people, too large on `loose` of
/// them, and close on a few.
fn sits(rolls: &Rolls, garment: &str, loose: f32) -> f32 {
    let far = rolls.range(&format!("{garment}.fit"), 0.0, 1.0);
    let way = rolls.pick(&format!("{garment}.sits"), &[0.86 - loose, loose, 0.14]);
    let fit: f32 = [0.0, 0.15 + 0.60 * far * far, -0.2 - 0.6 * far][way];
    fit.clamp(FIT_RANGE.0, FIT_RANGE.1)
}

/// What somebody dressed like that has on their hands and round their neck:
/// nothing, mostly.
fn small(rolls: &Rolls, look: Look, top: &str, over: &str) -> [&'static str; 2] {
    let warm = matches!(over, "coat" | "overcoat" | "trench" | "parka" | "puffer");
    let light = matches!(over, "jacket" | "denim" | "biker" | "blazer" | "cardigan");
    let armed = rolls.chance(
        "outfit.gauntlets",
        match over {
            "breastplate" => 0.60,
            "mail" => 0.35,
            _ => 0.0,
        },
    );
    // A tie closes on a tee and on nothing else.
    let [tie, bow] = match over {
        "tailcoat" => [0.0, 0.80],
        "blazer" => [0.40, 0.08],
        "waistcoat" => [0.26, 0.14],
        "jacket" | "coat" | "overcoat" | "trench" => [0.10, 0.02],
        _ => [0.0, 0.0],
    };
    let tied = drawn(
        rolls,
        "outfit.tie",
        &[("tie", tie), ("bow", bow), (NONE, 1.0 - tie - bow)],
    );
    let scarf = match (top, over) {
        // One thing round a neck is enough.
        ("turtleneck" | "blouse", _) => 0.0,
        _ if warm => 0.24,
        _ if light => 0.10,
        ("sweater", NONE) => 0.10,
        _ => 0.0,
    };
    let scarf = rolls.chance("outfit.scarf", scarf);
    let mittens = rolls.chance("outfit.mittens", 0.30);
    let gloves = rolls.chance(
        "outfit.gloves",
        match look {
            Look::Wanderer => 0.20,
            Look::Traveller => 0.35,
            _ if warm => 0.15,
            _ if over == "biker" || over == "jacket" => 0.07,
            _ => 0.0,
        },
    );
    let neck = match (top, tied) {
        ("tee", "tie" | "bow") => tied,
        _ if scarf && matches!(look, Look::Everyday) => "scarf",
        _ => NONE,
    };
    let hands = if armed {
        "gauntlets"
    } else if neck == "scarf" && mittens && (warm || over == NONE) {
        "mittens"
    } else if gloves {
        "gloves"
    } else {
        NONE
    };
    [hands, neck]
}

/// The garments of a look: a top, what goes over it, trousers and shoes that
/// are worn together.
fn pieces(rolls: &Rolls, look: Look, frame: f32) -> [&'static str; 4] {
    let gown = rolls.chance("outfit.gown", 0.35 + 0.35 * f64::from(frame));
    match look {
        Look::Everyday => everyday(rolls, frame),
        Look::Feast => feast(rolls, frame),
        Look::Wanderer => {
            let over = drawn(
                rolls,
                "outfit.wanderer.over",
                &[
                    (NONE, 20.0),
                    ("cloak", 36.0),
                    ("breastplate", 24.0),
                    ("mail", 20.0),
                ],
            );
            let shoes = ["tallboots", "boots", "sandals"]
                [rolls.pick("outfit.wanderer.shoes", &[64.0, 26.0, 10.0])];
            // Armour on the shins, where there is some on the chest.
            let shod = rolls.chance(
                "outfit.wanderer.greaves",
                match over {
                    "breastplate" => 0.60,
                    "mail" => 0.30,
                    _ => 0.0,
                },
            );
            let laced = rolls.chance("outfit.wanderer.laced", 0.22);
            let top = match over {
                NONE | "cloak" if gown => "dress",
                NONE | "cloak" if laced => "pirate",
                _ => "tunic",
            };
            [top, over, "slims", if shod { "greaves" } else { shoes }]
        }
        Look::Mage => {
            let shoes = ["boots", "sandals"][rolls.pick("outfit.mage.shoes", &[62.0, 38.0])];
            let over = drawn(
                rolls,
                "outfit.mage.over",
                &[("robe", 84.0), ("kimono", 16.0)],
            );
            ["top", over, "slims", shoes]
        }
        Look::Traveller => {
            let trousers =
                ["slims", "cargo"][rolls.pick("outfit.traveller.trousers", &[70.0, 30.0])];
            ["top", "suit", trousers, "techboots"]
        }
    }
}

/// What people wear on a day like any other: each piece drawn by itself, and
/// what does not go with the others left at home.
fn everyday(rolls: &Rolls, frame: f32) -> [&'static str; 4] {
    let top = drawn(
        rolls,
        "outfit.top.style",
        &[
            ("tee", 33.0),
            ("top", 22.0),
            ("sweater", 14.0),
            ("tank", 7.0),
            ("dress", 6.0 + 6.0 * frame),
            ("turtleneck", 9.0),
            ("polo", 8.0),
            ("blouse", 4.0 + 5.0 * frame),
            ("sundress", 3.0 + 3.0 * frame),
        ],
    );
    let over = drawn(
        rolls,
        "outfit.over.style",
        &[
            (NONE, 34.0),
            ("jacket", 13.0),
            ("shirt", 10.0),
            ("coat", 9.0),
            ("hoodie", 10.0),
            ("waistcoat", 6.0),
            ("denim", 10.0),
            ("biker", 7.0),
            ("blazer", 8.0),
            ("cardigan", 5.0 + 4.0 * frame),
            ("trench", 5.0),
            ("puffer", 5.0),
            ("parka", 4.0),
        ],
    );
    let over = match (top, over) {
        // One thick thing is enough.
        (
            "sweater",
            "shirt" | "hoodie" | "jacket" | "denim" | "biker" | "blazer" | "cardigan" | "puffer",
        ) => NONE,
        (
            "dress" | "sundress",
            "shirt" | "hoodie" | "waistcoat" | "puffer" | "parka" | "blazer",
        ) => NONE,
        // Its bow wants to be seen.
        ("blouse", "shirt" | "hoodie" | "puffer" | "parka") => NONE,
        // Two cuts of coat, and either on anyone.
        (_, "coat") if rolls.chance("outfit.over.straight", 0.5 - 0.3 * f64::from(frame)) => {
            "overcoat"
        }
        (_, over) => over,
    };
    let trousers = drawn(
        rolls,
        "outfit.trousers.style",
        &[
            ("jeans", 40.0),
            ("slims", 26.0),
            ("cargo", 12.0),
            ("skirt", 6.0 + 6.0 * frame),
            ("longskirt", 3.5 + 3.5 * frame),
            ("wide", 5.0 + 3.0 * frame),
            ("dungarees", 5.0),
            ("pleated", 2.5 + 2.5 * frame),
        ],
    );
    let trousers = match (top, trousers) {
        // A bib over a bow, or a skirt under a polo's hem.
        ("blouse", "dungarees") => "slims",
        (_, trousers) => trousers,
    };
    // A skirt goes with something that ends at the waist, and a bib is not
    // buttoned into a waistcoat.
    let over = match (trousers, over) {
        ("longskirt", "coat" | "overcoat" | "hoodie" | "trench" | "cardigan") => NONE,
        ("dungarees", "waistcoat" | "blazer") => NONE,
        (_, over) => over,
    };
    let shod = |[sneakers, boots, tallboots, sandals, loafers, heels, cowboy]: [f32; 7]| {
        drawn(
            rolls,
            "outfit.shoes.style",
            &[
                ("sneakers", sneakers),
                ("boots", boots),
                ("tallboots", tallboots),
                ("sandals", sandals),
                ("loafers", loafers),
                ("heels", heels),
                ("cowboy", cowboy),
            ],
        )
    };
    let shoes = match (top, trousers) {
        ("dress" | "sundress", _) | (_, "skirt" | "longskirt" | "pleated") => {
            shod([20.0, 32.0, 13.0, 18.0, 5.0, 4.0 + 9.0 * frame, 4.0])
        }
        (_, "slims") => shod([32.0, 28.0, 21.0, 4.0, 8.0, 2.0 + 6.0 * frame, 4.0]),
        (_, "cargo" | "dungarees") => shod([60.0, 32.0, 0.0, 5.0, 0.0, 0.0, 3.0]),
        (_, "wide") => shod([32.0, 22.0, 0.0, 10.0, 16.0, 8.0 + 8.0 * frame, 2.0]),
        _ => shod([56.0, 24.0, 0.0, 6.0, 8.0, 1.0 + 2.0 * frame, 5.0]),
    };
    let shoes = match (over, shoes) {
        // No one wears sandals under a winter coat.
        ("coat" | "overcoat" | "trench" | "parka" | "puffer", "sandals") => "boots",
        ("blazer", "sneakers") => "loafers",
        (_, shoes) => shoes,
    };
    [top, over, trousers, shoes]
}

/// A whole outfit of somebody dressed up, or dressed as people are elsewhere:
/// one piece says which, and the others are what goes with it.
fn feast(rolls: &Rolls, frame: f32) -> [&'static str; 4] {
    let which = drawn(
        rolls,
        "outfit.feast.which",
        &[
            ("gown", 13.0 + 12.0 * frame),
            ("kimono", 14.0),
            ("sari", 9.0 + 9.0 * frame),
            ("gi", 7.0),
            ("tailcoat", 11.0 - 5.0 * frame),
            ("poncho", 14.0),
            ("corset", 9.0 + 9.0 * frame),
            ("kilt", 9.0 - 8.0 * frame),
            ("pirate", 11.0),
        ],
    );
    let one = |axis: &str, table: &[&'static str]| {
        table[rolls.pick(&format!("outfit.feast.{axis}"), &vec![1.0; table.len()])]
    };
    match which {
        // Under it no trousers are worn.
        "gown" => ["gown", NONE, "slims", one("shoes", &["heels", "boots"])],
        "kimono" => [
            "top",
            "kimono",
            "slims",
            one("shoes", &["sandals", "boots"]),
        ],
        "sari" => ["top", "sari", "slims", "sandals"],
        "gi" => [
            one("top", &["tank", "tee"]),
            "gi",
            "cargo",
            one("shoes", &["sandals", "sneakers"]),
        ],
        "tailcoat" => [
            one("top", &["tee", "tee", "pirate"]),
            "tailcoat",
            "slims",
            one("shoes", &["loafers", "boots", "tallboots"]),
        ],
        "poncho" => [
            one("top", &["tee", "sweater", "pirate"]),
            "poncho",
            one("legs", &["jeans", "cargo", "slims"]),
            one("shoes", &["cowboy", "boots"]),
        ],
        "corset" => [
            one("top", &["dress", "pirate", "blouse", "top"]),
            "corset",
            one("legs", &["longskirt", "pleated", "slims"]),
            one("shoes", &["tallboots", "boots", "heels"]),
        ],
        "kilt" => [
            one("top", &["sweater", "turtleneck", "top"]),
            one("over", &[NONE, NONE, "waistcoat", "blazer"]),
            "kilt",
            one("shoes", &["boots", "loafers"]),
        ],
        _ => [
            "pirate",
            one("over", &[NONE, NONE, "waistcoat"]),
            one("legs", &["slims", "cargo", "longskirt"]),
            one("shoes", &["tallboots", "tallboots", "boots"]),
        ],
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
    use crate::dress::{HANDS, HEADS, NECKS, OVERS, SHOES, SHORTS, TOPS, TROUSERS};

    fn rolled(seed: i64) -> OutfitParams {
        let mut outfit = OutfitParams::default();
        let horns = [Extra::new("horns", "")];
        reroll_outfit(
            &mut outfit,
            &Rolls::new(seed),
            &SkinParams::default(),
            0.0,
            if seed % 4 == 0 { &horns } else { &[] },
            &ScalpStyle::Bob { fringe: 0.0 },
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

        // Every piece of the wardrobe is worn by somebody, the rarest by one in
        // some hundreds.
        let outfits: Vec<OutfitParams> = (0..3000).map(rolled).collect();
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
            (&HANDS[..], outfits.iter().map(|o| &o.hands.style).collect()),
            (&NECKS[..], outfits.iter().map(|o| &o.neck.style).collect()),
            (&HEADS[..], outfits.iter().map(|o| &o.head.style).collect()),
        ] {
            for style in styles.iter().filter(|style| **style != NONE) {
                assert!(worn.iter().any(|own| own == style), "nobody wears {style}");
            }
        }

        let some = outfits.iter().take(200);
        let textured = some.filter(|o| o.is_textured()).count();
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
            .filter(|(_, outfit)| {
                !matches!(
                    outfit.top.style.as_str(),
                    "dress" | "sundress" | "gown" | "hanbok" | "cheongsam" | "caftan"
                )
            })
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
                reroll_outfit(
                    &mut outfit,
                    &Rolls::new(seed),
                    &skin,
                    0.0,
                    extras,
                    &ScalpStyle::Crop,
                );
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
                reroll_outfit(
                    &mut outfit,
                    &Rolls::new(seed),
                    &skin,
                    0.0,
                    &[],
                    &ScalpStyle::Crop,
                );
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
