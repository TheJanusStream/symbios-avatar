//! The tailor: finished clothing sculpts into `assets/wear.bin`.
//!
//! ```text
//! tailor sculpt SCULPTS [name ...]
//! tailor sew SCULPTS OUT.bin [garment ...]
//! ```
//!
//! `sculpt` makes the big sculpts ([`sculpt`]), `sew` the light garments. The
//! folder `SCULPTS` holds one dump per sculpted piece, `jacket.raw` and so on,
//! standing in the engine's own resting pose on the engine's own woman (1.70 m)
//! or man (1.80 m). For every garment of [`TABLE`] the left half is
//!
//! 1. rid of what nobody can see ([`mesh::seen`]) and reduced ([`reduce`]),
//! 2. cut into charts and laid out on a sheet ([`charts`]),
//! 3. painted with what the reduction lost ([`bake`]),
//! 4. hung on the points of the body ([`bind`]),
//!
//! and written with the list of skin points it hides ([`file`]). The engine
//! mirrors the half. Charts named in [`Garment::whole`] are painted once for
//! each side, so a fly or a one-sided fold stays one-sided.

mod bake;
mod bind;
mod charts;
mod file;
mod mesh;
mod pack;
mod reduce;
mod sculpt;

use glam::{Vec2, Vec3};
use mesh::{Mesh, Tree};
use rayon::prelude::*;

/// Which end of a garment its length moves.
#[derive(Clone, Copy, PartialEq)]
enum Hem {
    Sleeves,
    Legs,
    None,
}

/// How one garment is made.
struct Garment {
    name: &'static str,
    /// The femininity of the body it was sculpted on.
    woman: bool,
    /// The sculpts it is made of, and how many triangles the left half of each keeps.
    of: &'static [(&'static str, usize)],
    /// The colours of the sculpt, in the order of the engine's regions.
    palette: &'static [[f32; 4]],
    sheet: [usize; 2],
    way: bind::Way,
    hem: Hem,
    /// Whether a chart across the midline is painted for each side.
    whole: bool,
    /// How much of the sheet a texel of the inside gets against the outside.
    inside: f32,
    /// Whether it is a shoe: it grows with the foot, and lies on its sheet any
    /// way it fits.
    foot: bool,
    /// Whether it is worn on the hand: it hangs on more points there than the
    /// rest of the body has, so that every finger of it follows its own.
    hand: bool,
    /// Whether it is a hat: it keeps its shape on every head, and is only made
    /// as broad, as long and as high as that is.
    hat: bool,
    /// Whether it lies on the skin of the head, which nothing else hangs on.
    veil: bool,
    /// Whether its threads run along the sheet instead of down it: long legs
    /// lie better so.
    turned: bool,
    /// How often the sculpt is evened out before it is reduced.
    calm: usize,
    /// Whether a piece it has on the left alone is larger than a button: the
    /// cloth below is then painted as it is without that, for the other side.
    lone: bool,
    /// How far in from its edges the inside of the cloth is there, in metres.
    /// The engine draws both sides of a triangle: it is needed where one
    /// looks into a garment and sees another colour or its thickness.
    lining: f32,
    /// How far out to the side the cloth is the sleeve's alone, in metres:
    /// sleeves that hang deep come nearer to the thigh than to the arm.
    wings: f32,
    /// How far past the edge of a chart its colours run, in texels: where a
    /// pale part lies beside a dark one on the sheet, less than two let the
    /// one shine through the seam of the other.
    margin: f32,
    /// A broad piece lies on the left alone, over cloth that is seen on the
    /// right: it hides nothing of that, and does not shade it.
    alone: bool,
}

/// How a garment is made unless it says otherwise.
const PLAIN: Garment = Garment {
    name: "",
    woman: true,
    of: &[],
    palette: &sculpt::CODES,
    sheet: [512, 256],
    way: bind::Way {
        soft: 0.018,
        even: 3,
        free: false,
        arms: 1.0,
    },
    hem: Hem::None,
    whole: false,
    inside: 0.45,
    foot: false,
    hand: false,
    hat: false,
    veil: false,
    turned: false,
    calm: 12,
    lone: false,
    lining: 0.022,
    wings: f32::MAX,
    margin: 1.2,
    alone: false,
};

/// How a hat is made.
const HAT: Garment = Garment {
    hat: true,
    woman: false,
    sheet: [320, 128],
    calm: 5,
    ..PLAIN
};

/// Everything the engine can wear. The order of a palette is the order of
/// the garment's parts in `src/human/wear/paint.rs`.
const TABLE: &[Garment] = &[
    Garment {
        name: "jacket",
        lining: 9.0,
        of: &[("jacket", 1200)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.020,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "shirt",
        lining: 9.0,
        woman: false,
        of: &[("shirt", 1150)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.024,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "coat",
        lining: 9.0,
        of: &[("coat", 1250)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.024,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "overcoat",
        lining: 9.0,
        woman: false,
        of: &[("overcoat", 1250)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "tee",
        woman: false,
        of: &[("tee", 780)],
        way: bind::Way {
            soft: 0.020,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        whole: true,
        ..PLAIN
    },
    Garment {
        name: "top",
        of: &[("top", 680)],
        way: bind::Way {
            soft: 0.012,
            even: 2,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        whole: true,
        ..PLAIN
    },
    Garment {
        name: "sweater",
        woman: false,
        of: &[("sweater", 900)],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "tank",
        of: &[("tank", 480)],
        way: bind::Way {
            soft: 0.014,
            even: 2,
            free: false,
            arms: 0.5,
        },
        ..PLAIN
    },
    Garment {
        name: "tunic",
        woman: false,
        of: &[("tunic", 1000)],
        way: bind::Way {
            soft: 0.022,
            even: 4,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        ..PLAIN
    },
    Garment {
        name: "dress",
        of: &[("dress", 960)],
        way: bind::Way {
            soft: 0.020,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "hoodie",
        woman: false,
        of: &[("hoodie", 1300)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.024,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "waistcoat",
        woman: false,
        of: &[("waistcoat", 760)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 0.3,
        },
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "robe",
        woman: false,
        of: &[("robe", 1450)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "cloak",
        woman: false,
        of: &[("cloak", 1200)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.030,
            even: 5,
            free: true,
            arms: 0.05,
        },
        hem: Hem::Legs,
        turned: true,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "breastplate",
        woman: false,
        of: &[("breastplate", 900)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.040,
            even: 4,
            free: false,
            arms: 0.1,
        },
        ..PLAIN
    },
    Garment {
        name: "suit",
        of: &[("suit", 1300)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.020,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "cargo",
        woman: false,
        of: &[("cargo", 900)],
        way: bind::Way {
            soft: 0.020,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "longskirt",
        of: &[("longskirt", 520)],
        way: bind::Way {
            soft: 0.024,
            even: 5,
            free: true,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "tallboots",
        woman: false,
        of: &[("tallboots", 700)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.014,
            even: 3,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "sandals",
        of: &[("sandals", 640)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 2,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 4,
        ..PLAIN
    },
    Garment {
        name: "techboots",
        woman: false,
        of: &[("techboots", 760)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.014,
            even: 3,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "jeans",
        woman: false,
        of: &[("man-jeans", 720), ("man-belt", 170)],
        palette: &[
            [0.044, 0.064, 0.094, 0.06],
            [0.028, 0.040, 0.060, 0.05],
            [0.070, 0.034, 0.020, 0.32],
            [0.20, 0.195, 0.185, 0.70],
        ],
        hem: Hem::Legs,
        whole: true,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "slims",
        of: &[("woman-slims", 600), ("woman-button", 26)],
        palette: &[[0.056, 0.048, 0.044, 0.07], [0.40, 0.29, 0.135, 0.70]],
        way: bind::Way {
            soft: 0.012,
            even: 2,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "skirt",
        of: &[("woman-skirt", 420)],
        palette: &[[0.078, 0.066, 0.060, 0.07]],
        way: bind::Way {
            soft: 0.024,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "boots",
        of: &[("woman-boots", 640)],
        palette: &[
            [0.165, 0.062, 0.025, 0.34],
            [0.095, 0.034, 0.015, 0.36],
            [0.060, 0.034, 0.022, 0.25],
            [0.50, 0.37, 0.18, 0.70],
        ],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.012,
            even: 3,
            free: false,
            arms: 1.0,
        },
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "sneakers",
        woman: false,
        of: &[("man-sneakers", 680)],
        palette: &[
            [0.62, 0.595, 0.545, 0.14],
            [0.50, 0.460, 0.395, 0.08],
            [0.30, 0.160, 0.074, 0.18],
            [0.105, 0.145, 0.20, 0.10],
            [0.80, 0.785, 0.74, 0.06],
        ],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.012,
            even: 3,
            free: false,
            arms: 1.0,
        },
        foot: true,
        calm: 5,
        ..PLAIN
    },
    // More for the legs, the feet, the hands and the neck.
    Garment {
        name: "wide",
        of: &[("wide", 820)],
        way: bind::Way {
            soft: 0.026,
            even: 4,
            free: false,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "dungarees",
        woman: false,
        of: &[("dungarees", 1150)],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 0.1,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "pleated",
        of: &[("pleated", 820)],
        way: bind::Way {
            soft: 0.024,
            even: 5,
            free: true,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "kilt",
        woman: false,
        of: &[("kilt", 980)],
        way: bind::Way {
            soft: 0.024,
            even: 5,
            free: true,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "loafers",
        woman: false,
        of: &[("loafers", 640)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 3,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "heels",
        of: &[("heels", 700)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 3,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 4,
        ..PLAIN
    },
    Garment {
        name: "cowboy",
        woman: false,
        of: &[("cowboy", 760)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.014,
            even: 3,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "greaves",
        woman: false,
        of: &[("greaves", 960)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.014,
            even: 3,
            free: false,
            arms: 0.0,
        },
        foot: true,
        calm: 4,
        ..PLAIN
    },
    Garment {
        name: "gloves",
        woman: false,
        of: &[("gloves", 780)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.005,
            even: 1,
            free: false,
            arms: 1.0,
        },
        hand: true,
        calm: 4,
        lining: 0.022,
        ..PLAIN
    },
    Garment {
        name: "mittens",
        woman: false,
        of: &[("mittens", 520)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 2,
            free: false,
            arms: 1.0,
        },
        hand: true,
        calm: 5,
        lining: 0.022,
        ..PLAIN
    },
    Garment {
        name: "gauntlets",
        woman: false,
        of: &[("gauntlets", 840)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.006,
            even: 1,
            free: false,
            arms: 1.0,
        },
        hand: true,
        calm: 6,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "scarf",
        woman: false,
        of: &[("scarf", 560)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.030,
            even: 4,
            free: false,
            arms: 0.05,
        },
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "tie",
        woman: false,
        of: &[("tie", 420)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.018,
            even: 3,
            free: false,
            arms: 0.05,
        },
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "bow",
        woman: false,
        of: &[("bow", 420)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.018,
            even: 3,
            free: false,
            arms: 0.05,
        },
        calm: 5,
        ..PLAIN
    },
    // On the head.
    Garment {
        name: "beanie",
        of: &[("beanie", 420)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "cap",
        of: &[("cap", 460)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "tophat",
        of: &[("tophat", 460)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "beret",
        of: &[("beret", 440)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "straw",
        of: &[("straw", 500)],
        sheet: [384, 128],
        ..HAT
    },
    Garment {
        name: "felt",
        of: &[("felt", 520)],
        sheet: [384, 128],
        ..HAT
    },
    Garment {
        name: "wizard",
        of: &[("wizard", 620)],
        sheet: [512, 128],
        ..HAT
    },
    Garment {
        name: "tricorne",
        of: &[("tricorne", 560)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "turban",
        of: &[("turban", 520)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "furhat",
        of: &[("furhat", 460)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "bucket",
        of: &[("bucket", 440)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "sedge",
        of: &[("sedge", 420)],
        sheet: [320, 128],
        ..HAT
    },
    Garment {
        name: "helm",
        of: &[("helm", 560)],
        sheet: [384, 128],
        ..HAT
    },
    Garment {
        name: "kabuto",
        of: &[("kabuto", 720)],
        sheet: [512, 128],
        ..HAT
    },
    Garment {
        name: "headscarf",
        woman: true,
        veil: true,
        of: &[("headscarf", 620)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.016,
            even: 3,
            free: false,
            arms: 0.3,
        },
        ..PLAIN
    },
    // For work and for play.
    Garment {
        name: "jersey",
        woman: false,
        of: &[("jersey", 820)],
        sheet: [512, 256],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        whole: true,
        ..PLAIN
    },
    Garment {
        name: "bomber",
        woman: false,
        of: &[("bomber", 1200)],
        sheet: [512, 320],
        way: bind::Way {
            soft: 0.024,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "apron",
        woman: false,
        of: &[("apron", 950)],
        sheet: [512, 224],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 0.1,
        },
        hem: Hem::Legs,
        turned: true,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "raincoat",
        woman: false,
        of: &[("raincoat", 1250)],
        sheet: [512, 320],
        way: bind::Way {
            soft: 0.030,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        ..PLAIN
    },
    Garment {
        name: "labcoat",
        woman: false,
        of: &[("labcoat", 1250)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.022,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "jumpsuit",
        woman: false,
        of: &[("jumpsuit", 1350)],
        sheet: [512, 256],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 0.6,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    // Of courts, temples and battlefields.
    Garment {
        name: "toga",
        woman: false,
        of: &[("toga", 1300)],
        sheet: [512, 288],
        way: bind::Way {
            soft: 0.024,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        margin: 2.4,
        alone: true,
        ..PLAIN
    },
    Garment {
        name: "hanbok",
        woman: true,
        of: &[("hanbok", 1300)],
        sheet: [512, 256],
        way: bind::Way {
            soft: 0.020,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        margin: 2.4,
        lone: true,
        ..PLAIN
    },
    Garment {
        name: "cheongsam",
        woman: true,
        of: &[("cheongsam", 1000)],
        sheet: [512, 256],
        way: bind::Way {
            soft: 0.018,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "caftan",
        woman: false,
        of: &[("caftan", 1150)],
        sheet: [512, 288],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "plate",
        woman: false,
        of: &[("plate", 1350)],
        sheet: [512, 320],
        way: bind::Way {
            soft: 0.045,
            even: 6,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    // More for the legs, the feet, the hands and the neck, the second time.
    Garment {
        name: "leggings",
        woman: true,
        of: &[("leggings", 560)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.012,
            even: 2,
            free: false,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "joggers",
        woman: false,
        of: &[("joggers", 820)],
        sheet: [512, 192],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "hakama",
        woman: false,
        of: &[("hakama", 880)],
        sheet: [512, 224],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "tutu",
        woman: true,
        of: &[("tutu", 780)],
        sheet: [512, 192],
        way: bind::Way {
            soft: 0.026,
            even: 4,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        calm: 5,
        lining: 9.0,
        ..PLAIN
    },
    Garment {
        name: "breeches",
        woman: false,
        of: &[("breeches", 760)],
        sheet: [512, 192],
        way: bind::Way {
            soft: 0.018,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "harem",
        woman: true,
        of: &[("harem", 900)],
        sheet: [512, 224],
        way: bind::Way {
            soft: 0.028,
            even: 4,
            free: false,
            arms: 0.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "cuisses",
        woman: false,
        of: &[("cuisses", 950)],
        sheet: [512, 224],
        way: bind::Way {
            soft: 0.018,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "rainboots",
        woman: false,
        of: &[("rainboots", 560)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.014,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "clogs",
        woman: false,
        of: &[("clogs", 560)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "hightops",
        woman: false,
        of: &[("hightops", 720)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "flats",
        woman: true,
        of: &[("flats", 520)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 3,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "geta",
        woman: false,
        of: &[("geta", 520)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.010,
            even: 2,
            free: false,
            arms: 0.0,
        },
        hem: Hem::None,
        foot: true,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "fingerless",
        woman: false,
        of: &[("fingerless", 580)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.006,
            even: 1,
            free: false,
            arms: 1.0,
        },
        hem: Hem::None,
        hand: true,
        calm: 4,
        ..PLAIN
    },
    Garment {
        name: "evening",
        woman: true,
        of: &[("evening", 760)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.005,
            even: 1,
            free: false,
            arms: 1.0,
        },
        hem: Hem::None,
        hand: true,
        calm: 4,
        ..PLAIN
    },
    Garment {
        name: "ruff",
        woman: false,
        of: &[("ruff", 620)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.030,
            even: 5,
            free: false,
            arms: 0.05,
        },
        hem: Hem::None,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "bandana",
        woman: false,
        of: &[("bandana", 520)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.024,
            even: 4,
            free: false,
            arms: 0.05,
        },
        hem: Hem::None,
        calm: 5,
        ..PLAIN
    },
    Garment {
        name: "garland",
        woman: true,
        of: &[("garland", 580)],
        sheet: [512, 128],
        way: bind::Way {
            soft: 0.026,
            even: 4,
            free: false,
            arms: 0.05,
        },
        hem: Hem::None,
        calm: 5,
        ..PLAIN
    },
    // Everyday, the second rack.
    Garment {
        name: "biker",
        woman: false,
        of: &[("biker", 1300)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        whole: true,
        ..PLAIN
    },
    Garment {
        name: "turtleneck",
        of: &[("turtleneck", 860)],
        way: bind::Way {
            soft: 0.014,
            even: 2,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "denim",
        lining: 9.0,
        woman: false,
        of: &[("denim", 1200)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "trench",
        lining: 9.0,
        woman: false,
        of: &[("trench", 1600)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        lone: true,
        ..PLAIN
    },
    Garment {
        name: "polo",
        woman: false,
        of: &[("polo", 880)],
        way: bind::Way {
            soft: 0.020,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "blazer",
        woman: false,
        of: &[("blazer", 1200)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        lone: true,
        ..PLAIN
    },
    Garment {
        name: "parka",
        woman: false,
        of: &[("parka", 1350)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.030,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        ..PLAIN
    },
    Garment {
        name: "blouse",
        of: &[("blouse", 1250)],
        way: bind::Way {
            soft: 0.016,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        ..PLAIN
    },
    Garment {
        name: "cardigan",
        lining: 9.0,
        of: &[("cardigan", 1250)],
        sheet: [512, 384],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        ..PLAIN
    },
    Garment {
        name: "puffer",
        woman: false,
        of: &[("puffer", 1350)],
        sheet: [512, 256],
        way: bind::Way {
            soft: 0.026,
            even: 3,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        calm: 8,
        ..PLAIN
    },
    // Of other times and places, and for feasts.
    Garment {
        name: "kimono",
        woman: false,
        of: &[("kimono", 1250)],
        sheet: [512, 288],
        way: bind::Way {
            soft: 0.026,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        lining: 9.0,
        wings: 0.28,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "gown",
        of: &[("gown", 1150)],
        way: bind::Way {
            soft: 0.018,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "poncho",
        woman: false,
        of: &[("poncho", 1250)],
        sheet: [448, 256],
        way: bind::Way {
            soft: 0.050,
            even: 6,
            free: false,
            arms: 0.8,
        },
        lining: 9.0,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "mail",
        woman: false,
        of: &[("mail", 1250)],
        sheet: [512, 320],
        way: bind::Way {
            soft: 0.024,
            even: 4,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "tailcoat",
        woman: false,
        of: &[("tailcoat", 1250)],
        sheet: [512, 320],
        way: bind::Way {
            soft: 0.022,
            even: 4,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        lining: 9.0,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "sundress",
        of: &[("sundress", 1050)],
        way: bind::Way {
            soft: 0.018,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        turned: true,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "pirate",
        woman: false,
        of: &[("pirate", 1050)],
        way: bind::Way {
            soft: 0.026,
            even: 4,
            free: false,
            arms: 1.0,
        },
        hem: Hem::Sleeves,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "gi",
        woman: false,
        of: &[("gi", 1100)],
        sheet: [512, 256],
        way: bind::Way {
            soft: 0.024,
            even: 4,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "corset",
        of: &[("corset", 700)],
        sheet: [384, 256],
        way: bind::Way {
            soft: 0.022,
            even: 3,
            free: false,
            arms: 0.2,
        },
        margin: 2.4,
        ..PLAIN
    },
    Garment {
        name: "sari",
        of: &[("sari", 1250)],
        sheet: [512, 288],
        way: bind::Way {
            soft: 0.022,
            even: 5,
            free: true,
            arms: 1.0,
        },
        hem: Hem::Legs,
        whole: true,
        turned: true,
        margin: 2.4,
        alone: true,
        ..PLAIN
    },
];

fn main() {
    let mut args = std::env::args().skip(1);
    let what = args.next().unwrap_or_default();
    let mut next = |what: &str| args.next().unwrap_or_else(|| panic!("{what} is missing"));
    let sculpts = next("a folder of sculpts");
    let bodies = [Body::of(1.0, 1.70), Body::of(-1.0, 1.80)];
    // Those who stand on a heel.
    let raised = |name: &str| {
        let woman = match name {
            "heels" => true,
            "cowboy" => false,
            _ => return None,
        };
        Some(Body::in_shoes(
            if woman { 1.0 } else { -1.0 },
            if woman { 1.70 } else { 1.80 },
            Some(name),
        ))
    };
    if what == "sculpt" {
        let only: Vec<String> = args.collect();
        let [woman, man] = [0, 1].map(|k| sculpt::Body::of(&bodies[k].figure, k == 1));
        let raised = |name: &str| Some(sculpt::Body::of(&raised(name)?.figure, name != "heels"));
        return sculpt::all(&sculpts, &only, [&woman, &man], &raised);
    }
    assert_eq!(what, "sew", "what to do: sculpt or sew");
    let out = next("a file to write");
    let only: Vec<String> = args.collect();
    let mut file = file::Out::default();
    file.0.extend(b"SYMW");
    let half = bodies[0].half;
    file.u32(2);
    file.u32(half);
    let anchors = bind::anchors();
    // How far down the arm and the leg every point of the skin lies, and
    // which points hold cloth.
    let mut squeeze = file::Squeeze::new();
    let mut number = file::Number::default();
    let mut on_hand = Vec::new();
    let mut on_head = Vec::new();
    for limb in 0..2 {
        let mut last = 0;
        for i in 0..half {
            let along = bodies[0].along(bodies[0].figure.skin.points[i], &bodies[0].figure.hold[i]);
            let steps =
                along[limb].map_or(-128, |t| (t * 100.0).round().clamp(-120.0, 120.0) as i32);
            number.put(&mut squeeze, steps - last);
            last = steps;
            if limb == 0 {
                on_hand.push(steps);
            } else {
                on_head.push(steps);
            }
        }
    }
    let mut last = 0;
    for &k in &anchors {
        number.put(&mut squeeze, i32::from(k) - last);
        last = i32::from(k);
    }
    let limbs = squeeze.end();
    file.u32(limbs.len());
    file.0.extend(limbs);
    let on_hand = bind::on_hand(&on_hand);
    let on_head = bind::on_head(&on_head);
    file.u32(TABLE.len());
    let fine: f32 = std::env::var("FINE")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(FINE);
    for garment in TABLE {
        let anchors = match garment {
            Garment { hand: true, .. } => &on_hand,
            Garment { veil: true, .. } => &on_head,
            _ => &anchors,
        };
        // What was sewn before is taken as it was, unless it is asked for.
        let kept = format!("{sculpts}/{}.sewn", garment.name);
        // What stands on a heel hangs on a foot that does, in the file as well.
        let raised = raised(garment.name);
        let body = raised
            .as_ref()
            .unwrap_or(&bodies[usize::from(!garment.woman)]);
        if only.is_empty()
            || only.iter().any(|o| o == garment.name)
            || !std::fs::exists(&kept).unwrap_or(false)
        {
            make(garment, &sculpts, body, anchors).save(&kept);
        }
        let on: Vec<Vec3> = anchors
            .iter()
            .map(|&k| body.figure.skin.points[usize::from(k)])
            .collect();
        let sewn = pack::Sewn::open(&kept, garment.name);
        let [mesh, sheet] = sewn.pack(&on, fine, &mut file);
        println!(
            "{}: {} points, mesh {mesh} bytes, sheet {sheet} bytes",
            garment.name,
            sewn.points.len()
        );
    }
    println!("{out}: {} bytes", file.0.len());
    std::fs::write(out, file.0).expect("the file writes");
}

/// How wide the steps are that a sheet is rounded in: more is smaller and
/// blurs the finest threads first.
const FINE: f32 = 7.0;

/// A body to sew on, and the others its clothes must follow.
struct Body {
    figure: bind::Figure,
    others: Vec<Vec<Vec3>>,
    /// Points of the left half and the midline come first.
    half: usize,
}

impl Body {
    fn of(femininity: f64, height: f64) -> Self {
        Self::in_shoes(femininity, height, None)
    }

    /// The same, its feet as the shoes of a name hold them.
    fn in_shoes(femininity: f64, height: f64, shoes: Option<&str>) -> Self {
        let axes = [("femininity", femininity), ("height", height)];
        let figure = shoes.map_or_else(
            || bind::Figure::of(&axes),
            |shoes| bind::Figure::in_shoes(&axes, shoes),
        );
        let others = bind::others(&figure, femininity, shoes);
        // The figure's own file says how many points its left half has.
        let human = include_bytes!("../../../assets/human.bin");
        let half = (2..6)
            .map(|k| u32::from_le_bytes(human[k * 4..k * 4 + 4].try_into().unwrap()) as usize)
            .sum();
        Self {
            figure,
            others,
            half,
        }
    }

    fn on_arm(&self, p: Vec3) -> bool {
        let j = &self.figure.joints;
        let (sleeve, off) = ((j[34] - j[17]).normalize(), p - j[17]);
        let down = off.dot(sleeve);
        down > 0.02 && (off - sleeve * down).length() < 0.12
    }

    /// How far down the arm (0 the shoulder, a half the elbow, 1 the wrist)
    /// and the leg (0 the hip, 1 the ankle) a place lies, by whose skin it is on.
    fn along(&self, p: Vec3, hold: &[(u16, f32)]) -> [Option<f32>; 2] {
        let j = &self.figure.joints;
        let p = Vec3::new(p.x.abs(), p.y, p.z);
        let share = |set: &[u16]| {
            hold.iter()
                .filter(|(j, _)| set.contains(j))
                .map(|(_, w)| w)
                .sum::<f32>()
        };
        let arm = share(&[16, 17, 28, 29, 33, 34, 35, 36]) + share(&(37..77).collect::<Vec<_>>());
        let down = |a: Vec3, b: Vec3| (p - a).dot(b - a) / (b - a).length_squared();
        let (upper, lower) = (down(j[17], j[29]), down(j[29], j[34]));
        let sleeve = if upper < 1.0 && lower < 0.0 {
            upper * 0.5
        } else {
            0.5 + lower.max(0.0) * 0.5
        };
        let leg = if p.y > j[6].y {
            0.5 * (j[3].y - p.y) / (j[3].y - j[6].y)
        } else {
            0.5 + 0.5 * (j[6].y - p.y) / (j[6].y - j[9].y)
        };
        [(arm > 0.5).then_some(sleeve), (arm <= 0.5).then_some(leg)]
    }
}

impl Body {
    /// Which way on a flat chart runs down the body, or down the arm: the way
    /// the cloth's threads are to run on the sheet.
    fn grain(&self, light: &Mesh, chart: &charts::Chart) -> Vec2 {
        let j = &self.figure.joints;
        let sleeve = (j[34] - j[17]).normalize();
        let middle = chart
            .points
            .iter()
            .map(|&k| light.points[k as usize])
            .sum::<Vec3>()
            / chart.points.len() as f32;
        let way = if self.on_arm(middle) {
            sleeve
        } else {
            Vec3::NEG_Y
        };
        // The slope of that way over the chart, by least squares.
        let flat = chart.flat.iter().sum::<Vec2>() / chart.flat.len() as f32;
        let (mut xx, mut xy, mut yy, mut x, mut y) = (1e-9, 0.0, 1e-9, 0.0, 0.0);
        for (&k, at) in chart.points.iter().zip(&chart.flat) {
            let (d, f) = (*at - flat, (light.points[k as usize] - middle).dot(way));
            xx += d.x * d.x;
            xy += d.x * d.y;
            yy += d.y * d.y;
            x += d.x * f;
            y += d.y * f;
        }
        let det = xx * yy - xy * xy;
        Vec2::new(yy * x - xy * y, xx * y - xy * x) * det.signum()
    }
}

/// Whether a piece on the left has its image on the right.
fn paired(spans: &[(Vec3, Vec3)], of: usize) -> bool {
    let middle = |(low, high): (Vec3, Vec3)| (low + high) * 0.5;
    let image = middle(spans[of]) * Vec3::new(-1.0, 1.0, 1.0);
    spans.iter().any(|&own| middle(own).distance(image) < 0.004)
}

fn make(garment: &Garment, sculpts: &str, body: &Body, anchors: &[u16]) -> pack::Sewn {
    let open = |name: &str| {
        let mut mesh = Mesh::open(&format!("{sculpts}/{name}.raw"));
        // Behind the neck the sculpts' two sides meet in a faint line.
        let nape = body.figure.joints[10].y - 0.05;
        for (p, n) in mesh.points.iter().zip(&mut mesh.normals) {
            if p.y > nape && p.z < 0.0 {
                n.x *= bind::smooth(0.0, 0.016, p.x.abs());
                *n = n.normalize_or(Vec3::NEG_Z);
            }
        }
        mesh
    };
    let parts: Vec<Mesh> = garment.of.iter().map(|(name, _)| open(name)).collect();
    let (mut all, mut plain) = (Mesh::default(), Mesh::default());
    // What both sides have.
    let mut common = Mesh::default();
    for part in &parts {
        all.join(part);
        // What is not a button: cloth is painted as it is without them, for
        // the side that has none.
        let (piece, count) = part.pieces();
        let mut spans = vec![(Vec3::MAX, Vec3::MIN); count];
        for (t, &k) in piece.iter().enumerate() {
            for p in part.corners(t) {
                spans[k] = (spans[k].0.min(p), spans[k].1.max(p));
            }
        }
        plain.join(&part.only(|t| {
            let (low, high) = spans[piece[t]];
            let alone = garment.lone && low.x > 0.0 && !paired(&spans, piece[t]);
            (high - low).max_element() >= charts::SMALL && !alone
        }));
        common.join(&part.only(|t| {
            let (low, high) = spans[piece[t]];
            (high - low).max_element() >= charts::SMALL && !(garment.alone && low.x > -0.004)
        }));
    }
    let skin = &body.figure.skin;

    // The light half, piece by piece.
    let mut light = Mesh::default();
    let mut lone = Vec::new();
    let (whole, bare) = (Tree::new(&all), Tree::new(skin));
    for (part, &(_, target)) in parts.iter().zip(garment.of) {
        let (piece, count) = part.pieces();
        let mut middles = vec![(Vec3::ZERO, 0.0f32); count];
        for (t, &k) in piece.iter().enumerate() {
            middles[k].0 += part.corners(t).iter().sum::<Vec3>();
            middles[k].1 += 3.0;
        }
        let middles: Vec<Vec3> = middles.iter().map(|(sum, n)| *sum / n.max(1.0)).collect();
        let mut shells = Vec::new();
        for k in 0..count {
            let mesh = part.only(|t| piece[t] == k);
            if mesh.triangles.len() < 60 {
                continue;
            }
            let (low, high) = mesh
                .points
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
            if high < 0.0 {
                continue;
            }
            // A piece on the left alone has no twin on the right.
            let image = Vec3::new(-middles[k].x, middles[k].y, middles[k].z);
            // Only the left hand is sculpted, for both.
            let twin = garment.hand
                || garment.hat && low < -0.004 && high > 0.004
                || low < -0.004 && high > 0.03
                || (0..count).any(|o| o != k && middles[o].distance(image) < 0.004);
            shells.push((if low < 0.0 { mesh.left() } else { mesh }, twin));
        }
        let size = |m: &Mesh| {
            (0..m.triangles.len())
                .map(|t| {
                    let [a, b, c] = m.corners(t);
                    (b - a).cross(c - a).length()
                })
                .sum::<f32>()
        };
        let sum: f32 = shells.iter().map(|(m, _)| size(m)).sum();
        for (mesh, twin) in shells {
            let share = size(&mesh) / sum;
            // A button is a button however small it is against a coat.
            let small = mesh::span(&mesh) < charts::SMALL;
            let target = if small {
                26
            } else if garment.lone && !twin {
                // A pocket or a belt's end is small against a coat as well.
                ((target as f32 * share) as usize).max(32)
            } else {
                (target as f32 * share) as usize
            };
            let blocks = [
                Tree::new(if twin { &common } else { &plain }),
                Tree::new(skin),
            ];
            let seen = mesh::seen(&mesh, &blocks, 96);
            let looked = if small {
                vec![1; seen.len()]
            } else {
                mesh::looked_at(&mesh, &blocks)
            };
            let near = mesh::neighbours(mesh.points.len(), &mesh.triangles);
            let shown = if garment.hand {
                // Between two fingers it is dark until they are spread.
                vec![true; seen.len()]
            } else if small {
                spread(&mesh, &near, &seen, &looked, 0.045, 0.003, &|_| 0.0)
            } else {
                // The inside of a sleeve is soon too dark to look at.
                spread(&mesh, &near, &seen, &looked, 0.035, 0.010, &|p| {
                    if body.on_arm(p) { 0.04 } else { 0.35 }
                })
            };
            if !small {
                println!("  state whole {:?}", mesh.state());
            }
            let lined = if small {
                shown
            } else {
                lined(
                    &mesh,
                    &near,
                    skin,
                    shown,
                    garment.lining,
                    // One looks into collars, and under a brim.
                    if garment.hat {
                        0.0
                    } else {
                        body.figure.joints[17].y - 0.02
                    },
                )
            };
            let kept = mesh.mended(&lined, 0.0012);
            let mesh = mesh.only(|t| kept[t]).parted();
            // Scraps of the inside that a stray ray found.
            let (piece, count) = mesh.pieces();
            let mut spans = vec![0.0f32; count];
            for k in 0..count {
                spans[k] = mesh::span(&mesh.only(|t| piece[t] == k));
            }
            let mesh = if small {
                mesh
            } else {
                mesh.only(|t| spans[piece[t]] > 0.05)
            };
            if mesh.triangles.is_empty() {
                continue;
            }
            if !small {
                println!(
                    "  state worn {:?} of {}",
                    mesh.state(),
                    mesh.triangles.len()
                );
            }
            let seen = mesh::seen(&mesh, &blocks, 48);
            let weight: Vec<f32> = seen
                .iter()
                .map(|s| 0.22 + 0.78 * bind::smooth(0.03, 0.22, *s))
                .collect();
            let care = |weight| reduce::Care {
                weight,
                even: 1.6,
                half: true,
            };
            // Seams and wrinkles are the sheet's to show: without them the
            // triangles go where the outline needs them.
            let calm = if small {
                mesh.clone()
            } else {
                mesh.calm(garment.calm)
            };
            // Hems, lapels and cuffs are outlines wherever one looks from.
            let sharp = mesh::sharp(&calm);
            let weight: Vec<f32> = weight
                .iter()
                .zip(&sharp)
                .map(|(w, s)| w * (1.0 + 3.0 * s))
                .collect();
            let mut small = reduce::reduce(&calm, &care(&weight), target);
            // Crumbs that hung on by a hair.
            let (piece, count) = small.pieces();
            if count > 1 {
                let spans: Vec<f32> = (0..count)
                    .map(|k| mesh::span(&small.only(|t| piece[t] == k)))
                    .collect();
                small = small.only(|t| spans[piece[t]] > 0.03);
            }
            println!(
                "  state light {:?} of {}",
                small.state(),
                small.triangles.len()
            );
            let first = light.triangles.len();
            light.join(&small);
            if !twin {
                lone.push(first..light.triangles.len());
            }
        }
    }
    midline(&mut light);
    let needles = light.needles();
    if !needles.is_empty() {
        println!(
            "  {} needles, one at {}",
            needles.len(),
            light.corners(needles[0])[0]
        );
    }
    let is_lone = |t: usize| lone.iter().any(|r| r.contains(&t));
    println!(
        "{}: {} triangles, {} on the left alone",
        garment.name,
        light.triangles.len() * 2,
        lone.iter().map(|r| r.len()).sum::<usize>()
    );

    // Its charts: those across the midline twice where the sides differ.
    let charts = charts::cut(&light);
    let blocks = [&whole, &bare];
    let shown: Vec<f32> = light
        .points
        .par_iter()
        .zip(&light.normals)
        .map(|(&p, &n)| {
            let from = p + n * 0.003;
            mesh::dome(n, 48, 0.3)
                .filter(|&way| !blocks.iter().any(|b| b.blocked(from, way, 2.0)))
                .count() as f32
                / 48.0
        })
        .collect();
    let twice: Vec<bool> = charts
        .iter()
        .map(|c| garment.whole && c.points.iter().any(|&k| light.points[k as usize].x == 0.0))
        .collect();
    let mut every = charts.clone();
    let share_of = |c: &charts::Chart| {
        let s = c.points.iter().map(|&k| shown[k as usize]).sum::<f32>() / c.points.len() as f32;
        garment.inside + (1.0 - garment.inside) * bind::smooth(0.04, 0.28, s)
    };
    let mut share: Vec<f32> = charts.iter().map(share_of).collect();
    for (k, chart) in charts.iter().enumerate().filter(|(k, _)| twice[*k]) {
        every.push(chart.clone());
        share.push(share[k]);
    }
    let grain: Vec<Option<Vec2>> = every
        .iter()
        .map(|chart| {
            (!garment.foot).then(|| {
                let way = body.grain(&light, chart);
                // A quarter turn, so that it comes to lie along the rows.
                if garment.turned { way.perp() } else { way }
            })
        })
        .collect();
    let (mut at, density) = charts::lay_out(&light, &every, &share, &grain, garment.sheet);
    // As they will be written.
    at.iter_mut()
        .flatten()
        .for_each(|p| *p = (*p * 4.0).round() / 4.0);
    println!(
        "  {} charts, {:.2} mm a texel",
        charts.len(),
        1000.0 / density
    );

    // The sheet.
    let mirrored = {
        let mut m = plain.clone();
        m.points
            .iter_mut()
            .chain(&mut m.normals)
            .for_each(|p| p.x = -p.x);
        m.triangles.iter_mut().for_each(|t| t.swap(1, 2));
        m
    };
    let (own, other) = (Tree::new(&plain), Tree::new(&mirrored));
    let both = Tree::new(&common);
    let mut faces = charts::faces(&light, &charts);
    for k in (0..charts.len()).filter(|&k| twice[k]) {
        faces.push(faces[k].clone());
    }
    let places = |chart: &charts::Chart,
                  at: &[Vec2],
                  faces: &[Vec3]|
     -> Vec<(usize, [Vec2; 3], [Vec3; 3])> {
        chart
            .triangles
            .iter()
            .zip(&chart.corners)
            .map(|(&t, own)| (t, own.map(|k| at[k]), own.map(|k| faces[k])))
            .collect()
    };
    let jobs: Vec<bake::Job> = every
        .iter()
        .zip(&at)
        .enumerate()
        .map(|(k, (chart, at))| bake::Job {
            light: &light,
            places: places(chart, at, &faces[k]),
            sculpt: if k >= charts.len() {
                &other
            } else if charts::is_small(&light, chart) || garment.lone && is_lone(chart.triangles[0])
            {
                &whole
            } else if twice[k] || is_lone(chart.triangles[0]) {
                &own
            } else {
                &both
            },
            palette: garment.palette,
        })
        .collect();
    let texels = bake::paint(&jobs, garment.sheet, garment.margin);

    // The hold.
    let about = if garment.hand { 0.007 } else { 0.022 };
    let holds = if garment.hat {
        // One point says it hangs there; the engine asks for the head itself.
        let hold = |_: &Vec3| bind::Hold {
            to: vec![0],
            share: vec![1.0],
            offset: Vec3::ZERO,
        };
        light.points.iter().map(hold).collect()
    } else {
        bind::hold(
            &light,
            &body.figure,
            &body.others,
            &garment.way,
            garment.wings,
            garment.veil,
            anchors,
            about,
        )
    };
    let mut worst = 0.0f32;
    for moved in &body.others {
        for (h, p) in holds.iter().zip(&light.points) {
            let of = |k: usize| skin.points[k] + moved[k];
            let held: Vec3 =
                h.to.iter()
                    .zip(&h.share)
                    .map(|(k, share)| of(usize::from(anchors[usize::from(*k)])) * *share)
                    .sum();
            worst = worst.max((held + h.offset - *p).length());
        }
    }
    let covered = {
        let covered = bind::covered(&body.figure, &whole, 0.022);
        (0..body.half).map(|i| covered[i]).collect::<Vec<_>>()
    };
    println!(
        "  moved by up to {:.0} mm on the other bodies, hides {} of {} points",
        worst * 1000.0,
        covered.iter().filter(|c| **c).count(),
        body.half
    );

    let points = (0..light.points.len())
        .map(|k| {
            let at = light.points[k];
            let h = &holds[k];
            let joints: Vec<(u16, f32)> =
                h.to.iter()
                    .zip(&h.share)
                    .flat_map(|(to, share)| {
                        body.figure.hold[usize::from(anchors[usize::from(*to)])]
                            .map(|(joint, w)| (joint, w * share))
                    })
                    .collect();
            let along = body.along(at, &joints);
            // How far off the skin it lies on its own body.
            let gap = bare.nearest(at, 0.3, |_| true).map_or(0.05, |hit| {
                let [a, b, c] = skin.corners(hit.triangle);
                let side = (at - hit.mix(skin, |i| skin.points[i])).dot((b - a).cross(c - a));
                hit.far.copysign(side)
            });
            pack::Point {
                // The file has how far it is from what holds it.
                at: if garment.hat {
                    skin.points[usize::from(anchors[0])] + body.figure.head.written(at)
                } else {
                    at
                },
                hold: h.to.iter().copied().zip(h.share.iter().copied()).collect(),
                along: match garment.hem {
                    Hem::None => None,
                    Hem::Sleeves => along[0],
                    Hem::Legs => along[1],
                },
                gap,
            }
        })
        .collect();
    // Where the right side of a corner lies on the sheet: with the left one, or on its own.
    let mut extra = charts.len();
    let pieces = charts
        .iter()
        .enumerate()
        .map(|(c, chart)| {
            let right = if twice[c] {
                extra += 1;
                at[extra - 1].clone()
            } else {
                Vec::new()
            };
            pack::Chart {
                paired: !is_lone(chart.triangles[0]),
                corners: chart
                    .points
                    .iter()
                    .copied()
                    .zip(at[c].iter().copied())
                    .collect(),
                right,
                triangles: chart.corners.iter().map(|t| t.map(|k| k as u32)).collect(),
            }
        })
        .collect();
    let hem = match garment.hem {
        Hem::None => 0,
        Hem::Sleeves => 1,
        Hem::Legs => 2,
    };
    if let Ok(dir) = std::env::var("TAILOR_LOOK") {
        look(&format!("{dir}/{}", garment.name), &texels, garment.sheet);
        let mut obj = String::new();
        light
            .points
            .iter()
            .for_each(|p| obj += &format!("v {} {} {}\n", p.x, p.y, p.z));
        light
            .triangles
            .iter()
            .for_each(|t| obj += &format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1));
        std::fs::write(format!("{dir}/{}.obj", garment.name), obj).expect("the shape writes");
        let mut obj = String::new();
        skin.points
            .iter()
            .for_each(|p| obj += &format!("v {} {} {}\n", p.x, p.y, p.z));
        for t in skin.triangles.iter().filter(|t| {
            t.iter()
                .all(|&k| (k as usize) < body.half && covered[k as usize])
        }) {
            obj += &format!("f {} {} {}\n", t[0] + 1, t[1] + 1, t[2] + 1);
        }
        std::fs::write(format!("{dir}/{}-hides.obj", garment.name), obj).expect("the shape writes");
    }
    pack::Sewn {
        name: garment.name.to_owned(),
        marks: [
            hem,
            if garment.hand {
                2
            } else if garment.veil {
                4
            } else if garment.hat {
                3
            } else {
                u8::from(garment.foot)
            },
            u8::from(garment.way.free),
            u8::from(garment.turned),
        ],
        measure: if garment.foot {
            body.figure.joints[31].distance(body.figure.joints[20])
        } else {
            body.figure.height
        },
        density,
        size: garment.sheet,
        points,
        charts: pieces,
        covers: covered,
        texels,
    }
}

/// Of the points kept, those that are not the inside of the cloth farther
/// from its edge than `deep`; above `top` one looks into collars and hoods.
fn lined(
    mesh: &Mesh,
    near: &[Vec<u32>],
    skin: &Mesh,
    kept: Vec<bool>,
    deep: f32,
    top: f32,
) -> Vec<bool> {
    if deep > 1.0 {
        return kept;
    }
    let (own, bare) = (Tree::new(mesh), Tree::new(skin));
    let was: Vec<bool> = (0..mesh.points.len())
        .into_par_iter()
        .map(|k| {
            let (p, n) = (mesh.points[k], mesh.normals[k]);
            let depth = |way: Vec3| {
                bare.all(p, way, 0.25)
                    .iter()
                    .map(|h| h.far)
                    .fold(1.0, f32::min)
            };
            p.y < top
                && own.all(p - n * 0.0005, -n, 0.014).iter().any(|hit| {
                    let [a, b, c] = mesh.corners(hit.triangle);
                    (b - a).cross(c - a).normalize_or_zero().dot(n) < -0.5
                })
                && depth(n) < depth(-n)
        })
        .collect();
    // A speck in the middle of the lining is no edge.
    let patches = mesh.only(|t| mesh.triangles[t].iter().all(|&k| !was[k as usize]));
    let (piece, count) = patches.pieces();
    let mut size = vec![0usize; count];
    piece.iter().for_each(|&k| size[k] += 1);
    let mut inside = vec![true; was.len()];
    let kept_out = mesh
        .triangles
        .iter()
        .filter(|t| t.iter().all(|&k| !was[k as usize]));
    for (t, k) in kept_out.zip(&piece) {
        if size[*k] > 400 {
            t.iter().for_each(|&k| inside[k as usize] = false);
        }
    }
    let mut far: Vec<f32> = inside
        .iter()
        .map(|i| if *i { f32::MAX } else { 0.0 })
        .collect();
    let mut todo: std::collections::VecDeque<u32> = (0..far.len() as u32)
        .filter(|&k| !inside[k as usize])
        .collect();
    while let Some(k) = todo.pop_front() {
        for &n in &near[k as usize] {
            let d = far[k as usize] + mesh.points[k as usize].distance(mesh.points[n as usize]);
            if d < deep && d < far[n as usize] - 1e-5 {
                far[n as usize] = d;
                todo.push_back(n);
            }
        }
    }
    kept.iter()
        .zip(&far)
        .map(|(kept, far)| *kept && *far < deep)
        .collect()
}

/// What is worth keeping: points seen well, by at least `well` of the sky;
/// from them on, as far along the cloth as `deep` says, what any view
/// shows without lying in a slit; and everything within `margin` of those.
fn spread(
    mesh: &Mesh,
    near: &[Vec<u32>],
    seen: &[f32],
    looked: &[u32],
    well: f32,
    margin: f32,
    deep: &dyn Fn(Vec3) -> f32,
) -> Vec<bool> {
    let walk = |from: &dyn Fn(usize) -> bool, most: f32| {
        let mut far: Vec<f32> = (0..seen.len())
            .map(|k| if from(k) { 0.0 } else { f32::MAX })
            .collect();
        let mut todo: std::collections::VecDeque<u32> = (0..far.len() as u32)
            .filter(|&k| far[k as usize] == 0.0)
            .collect();
        while let Some(k) = todo.pop_front() {
            for &n in &near[k as usize] {
                let d = far[k as usize] + mesh.points[k as usize].distance(mesh.points[n as usize]);
                if d < most && d < far[n as usize] - 1e-5 {
                    far[n as usize] = d;
                    todo.push_back(n);
                }
            }
        }
        far
    };
    let tree = Tree::new(mesh);
    let slit: Vec<bool> = (0..seen.len())
        .into_par_iter()
        .map(|k| {
            let (p, n) = (mesh.points[k], mesh.normals[k]);
            seen[k] < 0.12
                && mesh::dome(n, 24, k as f32)
                    .filter(|&way| tree.blocked(p + n * 0.0008, way, 0.012))
                    .count()
                    >= 22
        })
        .collect();
    let from = walk(&|k| seen[k] >= well && !slit[k], 0.2);
    let kept: Vec<bool> = (0..seen.len())
        .map(|k| from[k] == 0.0 || (looked[k] >= 1 && !slit[k] && from[k] < deep(mesh.points[k])))
        .collect();
    walk(&|k| kept[k], margin)
        .iter()
        .map(|d| *d < margin)
        .collect()
}

/// At the midline the surface runs straight across.
fn midline(mesh: &mut Mesh) {
    for (p, n) in mesh.points.iter().zip(&mut mesh.normals) {
        if p.x == 0.0 {
            n.x = 0.0;
            *n = n.normalize_or(Vec3::Y);
        }
    }
}

/// The sheet as a picture to look at: leans and shade, and the regions.
fn look(path: &str, texels: &[Option<bake::Texel>], size: [usize; 2]) {
    let mut out = format!("P6 {} {} 255\n", size[0], size[1]).into_bytes();
    for t in texels {
        let byte = |x: f32| (x * 255.0) as u8;
        out.extend(t.map_or([40, 0, 40], |t| {
            [
                byte(t.lean[0] * 0.5 + 0.5),
                byte(t.lean[1] * 0.5 + 0.5),
                byte(t.shade),
            ]
        }));
    }
    std::fs::write(format!("{path}.ppm"), out).expect("the picture writes");
}
