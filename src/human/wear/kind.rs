//! What each garment of the wardrobe is: of what, in which parts, and how it
//! goes with what else is worn. The file has its shape; this is the rest.

use super::paint::{Dye, Part, Stuff};

/// One garment's ways.
pub(super) struct Kind {
    pub stuff: Stuff,
    /// Its parts, in the order of its sheet's regions (the palettes and the
    /// region numbers of `tools/tailor`).
    pub parts: &'static [Part],
    pub goes: Goes,
    /// Where its shortest cut ends, down the limb its length moves along. A
    /// coat's length is the way from there to where it was sculpted to;
    /// sleeves and trouser legs end at the length itself, but not above this.
    pub least: f32,
}

/// How a garment goes with the others.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Goes {
    /// As its slot says: a top over the trousers, legs over the shoes.
    Plainly,
    /// A top that goes into the waistband.
    Tucked,
    /// A dress: no trousers are worn with it.
    Alone,
    /// Trousers that go into boots.
    Slim,
    /// Closed round both legs.
    Skirt,
    /// Trousers with a bib and straps, worn over any top but one that hangs
    /// free itself.
    Bib,
    /// Shoes that slim legs go into.
    Boot,
    /// Boots of plate that every leg goes into but a wide one.
    Greave,
    /// A collar of its own with what is tied round it.
    Collar,
    /// Over the head and round the neck, over a top and into a coat.
    Veil,
    /// Shoes that keep their shape whatever falls over them.
    Stiff,
}

const fn part(dye: Dye, roughness: f32, metallic: f32, cloth: bool) -> Part {
    Part {
        dye,
        roughness,
        metallic,
        cloth,
    }
}
const fn cloth(dye: Dye) -> Part {
    part(dye, 0.94, 0.0, true)
}
const fn silk(dye: Dye) -> Part {
    part(dye, 0.85, 0.0, true)
}
const fn hide(dye: Dye) -> Part {
    part(dye, 0.62, 0.0, false)
}
const fn metal(linear: [f32; 3]) -> Part {
    part(Dye::Always(linear), 0.38, 0.9, false)
}
const fn horn(linear: [f32; 3]) -> Part {
    part(Dye::Always(linear), 0.55, 0.0, false)
}

const BRASS: Part = metal([0.45, 0.32, 0.17]);
const GOLD: Part = metal([0.55, 0.41, 0.20]);
const STEEL: Part = metal([0.42, 0.40, 0.37]);
/// A part number no sculpt of the garment uses.
const UNUSED: Part = cloth(Dye::Main(1.0));
/// The leather of belts and straps.
const BROWN: [f32; 3] = [0.070, 0.034, 0.020];
/// Lines of light on what comes from another century.
const LIT: Part = part(Dye::AccentOr([0.10, 0.62, 0.80]), 0.35, 0.0, false);

const JACKET: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[cloth(Dye::Main(1.0)), cloth(Dye::Lining(0.92)), BRASS],
    goes: Goes::Plainly,
    least: 0.18,
};
const COAT: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.55)),
        horn([0.045, 0.028, 0.018]),
    ],
    least: 0.12,
    ..JACKET
};
const SHIRT: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.72)),
        horn([0.60, 0.50, 0.36]),
    ],
    ..JACKET
};
const TEE: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.78)),
        cloth(Dye::Accent(0.90)),
    ],
    ..SHIRT
};
const TOP: Kind = Kind {
    goes: Goes::Tucked,
    ..TEE
};
const SWEATER: Kind = Kind {
    stuff: Stuff::Knit,
    ..TEE
};
const TUNIC: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.70)),
        cloth(Dye::Accent(0.50)),
        hide(Dye::Always(BROWN)),
        BRASS,
    ],
    least: 0.10,
    ..SHIRT
};
const DRESS: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.70)),
        silk(Dye::Accent(0.55)),
    ],
    goes: Goes::Alone,
    least: 0.26,
    ..SHIRT
};
const HOODIE: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.70)),
        cloth(Dye::AccentOr([0.72, 0.70, 0.66])),
    ],
    ..SHIRT
};
const WAISTCOAT: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.60)),
        horn([0.045, 0.028, 0.018]),
        UNUSED,
        STEEL,
    ],
    ..JACKET
};
const ROBE: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.60)),
        silk(Dye::Accent(0.50)),
        silk(Dye::Accent(0.36)),
    ],
    least: 0.40,
    ..JACKET
};
const CLOAK: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        silk(Dye::Lining(0.62)),
        silk(Dye::Accent(0.50)),
        UNUSED,
        GOLD,
    ],
    least: 0.30,
    ..JACKET
};
const BREASTPLATE: Kind = Kind {
    stuff: Stuff::Plate,
    parts: &[
        part(Dye::Main(1.0), 0.34, 0.92, false),
        hide(Dye::Always([0.05, 0.034, 0.026])),
        part(Dye::AccentOr([0.55, 0.41, 0.20]), 0.34, 0.92, false),
        hide(Dye::Always(BROWN)),
    ],
    ..JACKET
};
const SUIT: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.62, 0.0, true),
        part(Dye::Main(0.35), 0.80, 0.0, false),
        LIT,
        part(Dye::Main(0.42), 0.40, 0.12, false),
        STEEL,
    ],
    ..JACKET
};
const JEANS: Kind = Kind {
    stuff: Stuff::Denim,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.66)),
        hide(Dye::AccentOr(BROWN)),
        STEEL,
    ],
    goes: Goes::Plainly,
    // The painted shorts must not show below the cloth.
    least: 0.36,
};
const SLIMS: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[cloth(Dye::Main(1.0)), GOLD],
    goes: Goes::Slim,
    ..JEANS
};
const CARGO: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.60)),
        part(Dye::AccentOr([0.055, 0.050, 0.044]), 0.85, 0.0, false),
        UNUSED,
        STEEL,
    ],
    ..JEANS
};
const SKIRT: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[cloth(Dye::Main(1.0))],
    goes: Goes::Skirt,
    least: 0.24,
};
const LONG_SKIRT: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.70)),
        cloth(Dye::Accent(0.55)),
        UNUSED,
        cloth(Dye::AccentOr([0.60, 0.52, 0.40])),
    ],
    least: 0.45,
    ..SKIRT
};
const BOOTS: Kind = Kind {
    stuff: Stuff::Leather,
    parts: &[
        hide(Dye::Main(1.0)),
        hide(Dye::Accent(0.56)),
        horn([0.050, 0.032, 0.022]),
        GOLD,
    ],
    goes: Goes::Boot,
    least: 0.0,
};
const SANDALS: Kind = Kind {
    parts: &[
        hide(Dye::Main(1.0)),
        hide(Dye::AccentOr([0.30, 0.17, 0.085])),
        horn([0.070, 0.042, 0.026]),
        GOLD,
    ],
    goes: Goes::Stiff,
    ..BOOTS
};
const TECH_BOOTS: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.40, 0.10, false),
        part(Dye::Main(0.22), 0.85, 0.0, false),
        horn([0.035, 0.036, 0.040]),
        LIT,
    ],
    ..BOOTS
};
const SNEAKERS: Kind = Kind {
    parts: &[
        part(Dye::Main(1.0), 0.80, 0.0, false),
        part(Dye::Main(0.78), 0.88, 0.0, false),
        horn([0.30, 0.160, 0.074]),
        part(Dye::AccentOr([0.105, 0.145, 0.20]), 0.86, 0.0, false),
        cloth(Dye::Always([0.80, 0.785, 0.74])),
    ],
    goes: Goes::Stiff,
    ..BOOTS
};

// More for the legs, the feet, the hands and the neck.
const WIDE: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.62)),
        horn([0.050, 0.032, 0.022]),
    ],
    ..JEANS
};
const DUNGAREES: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::AccentOr([0.30, 0.34, 0.38])),
        cloth(Dye::Main(0.66)),
        UNUSED,
        BRASS,
    ],
    goes: Goes::Bib,
    ..JEANS
};
const PLEATED: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.60)),
        cloth(Dye::AccentOr([0.62, 0.58, 0.50])),
        UNUSED,
        STEEL,
    ],
    ..SKIRT
};
const KILT: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.50)),
        cloth(Dye::Main(0.24)),
        cloth(Dye::AccentOr([0.42, 0.35, 0.21])),
        hide(Dye::Always([0.075, 0.042, 0.026])),
        STEEL,
    ],
    // The pouch is to hang on cloth.
    least: 0.36,
    ..SKIRT
};

const LOAFERS: Kind = Kind {
    parts: &[
        hide(Dye::Main(1.0)),
        hide(Dye::Main(0.45)),
        horn([0.050, 0.032, 0.022]),
    ],
    goes: Goes::Stiff,
    ..BOOTS
};
const HEELS: Kind = Kind {
    parts: &[
        part(Dye::Main(1.0), 0.42, 0.0, false),
        hide(Dye::AccentOr([0.33, 0.22, 0.15])),
        hide(Dye::Main(0.55)),
        GOLD,
    ],
    ..LOAFERS
};
const COWBOY: Kind = Kind {
    parts: &[
        hide(Dye::Main(1.0)),
        hide(Dye::Main(0.42)),
        horn([0.050, 0.032, 0.022]),
        hide(Dye::AccentOr([0.52, 0.36, 0.18])),
    ],
    ..BOOTS
};
const GREAVES: Kind = Kind {
    stuff: Stuff::Plate,
    parts: &[
        part(Dye::Main(1.0), 0.34, 0.92, false),
        hide(Dye::Always([0.05, 0.034, 0.026])),
        horn([0.040, 0.028, 0.022]),
        part(Dye::AccentOr([0.55, 0.41, 0.20]), 0.34, 0.92, false),
    ],
    goes: Goes::Greave,
    ..BOOTS
};

const GLOVES: Kind = Kind {
    stuff: Stuff::Leather,
    parts: &[
        part(Dye::Main(1.0), 0.55, 0.0, false),
        hide(Dye::AccentOr([0.050, 0.030, 0.022])),
        UNUSED,
        UNUSED,
        GOLD,
    ],
    goes: Goes::Plainly,
    least: 0.0,
};
const MITTENS: Kind = Kind {
    stuff: Stuff::Knit,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::AccentOr([0.72, 0.68, 0.60])),
    ],
    ..GLOVES
};
const GAUNTLETS: Kind = Kind {
    stuff: Stuff::Plate,
    parts: &[
        part(Dye::Main(1.0), 0.34, 0.92, false),
        hide(Dye::Always([0.05, 0.034, 0.026])),
        part(Dye::AccentOr([0.55, 0.41, 0.20]), 0.34, 0.92, false),
    ],
    goes: Goes::Boot,
    ..GLOVES
};
const SCARF: Kind = Kind {
    stuff: Stuff::Knit,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.70)),
        cloth(Dye::AccentOr([0.70, 0.64, 0.52])),
    ],
    goes: Goes::Boot,
    least: 0.0,
};
const TIE: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        silk(Dye::Main(1.0)),
        cloth(Dye::Always([0.74, 0.72, 0.68])),
        silk(Dye::Accent(0.45)),
    ],
    goes: Goes::Collar,
    least: 0.0,
};

// Hats.
const BEANIE: Kind = Kind {
    stuff: Stuff::Knit,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        cloth(Dye::Accent(0.80)),
    ],
    goes: Goes::Plainly,
    least: 0.0,
};
const CAP: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        // Its peak and its button.
        cloth(Dye::Accent(0.80)),
    ],
    ..BEANIE
};
const TOP_HAT: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.55)),
        silk(Dye::AccentOr([0.22, 0.035, 0.040])),
    ],
    ..BEANIE
};

const STRAW: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.62)),
        cloth(Dye::AccentOr([0.050, 0.075, 0.13])),
    ],
    ..BEANIE
};
const FELT: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        hide(Dye::AccentOr([0.060, 0.032, 0.020])),
    ],
    ..BEANIE
};
const BERET: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        cloth(Dye::Accent(0.55)),
    ],
    ..BEANIE
};
const FUR_HAT: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        cloth(Dye::AccentOr([0.36, 0.25, 0.15])),
    ],
    ..BEANIE
};
const TURBAN: Kind = Kind {
    stuff: Stuff::Cotton,
    ..BERET
};
const TRICORNE: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        silk(Dye::AccentOr([0.52, 0.38, 0.16])),
    ],
    ..BEANIE
};
const WIZARD: Kind = Kind {
    stuff: Stuff::Wool,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        hide(Dye::AccentOr(BROWN)),
        UNUSED,
        GOLD,
    ],
    ..BEANIE
};

const HEADSCARF: Kind = Kind {
    stuff: Stuff::Cotton,
    goes: Goes::Veil,
    ..BERET
};
const SEDGE: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.62)),
        cloth(Dye::Accent(0.50)),
    ],
    ..STRAW
};
const HELM: Kind = Kind {
    stuff: Stuff::Plate,
    parts: &[
        part(Dye::Main(1.0), 0.34, 0.92, false),
        hide(Dye::Always([0.05, 0.034, 0.026])),
        part(Dye::Always([0.55, 0.41, 0.20]), 0.34, 0.92, false),
        // Its plume.
        cloth(Dye::AccentOr([0.36, 0.030, 0.032])),
    ],
    ..BEANIE
};
const KABUTO: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.32, 0.25, false),
        hide(Dye::Always([0.05, 0.034, 0.026])),
        // The cords its plates hang by.
        cloth(Dye::AccentOr([0.40, 0.040, 0.030])),
        UNUSED,
        GOLD,
    ],
    ..BEANIE
};

/// How far a hat falls to one side over the crown, by its own height: a beret,
/// over the right ear.
pub(super) fn leans(name: &str) -> f32 {
    if name == "beret" { 0.55 } else { 0.0 }
}

/// Whether something worn round the neck goes with a top and what is over it.
/// A tie and a bow have a collar of their own, which closes on the round neck
/// of a tee and nowhere else: a deeper neck would show the chest between, a
/// roll neck stands higher. A hood and a closed suit leave no room for it.
pub(super) fn suits(neck: &str, top: &str, over: &str) -> bool {
    of(neck).goes != Goes::Collar
        || top == "tee"
            && !matches!(
                over,
                "hoodie" | "suit" | "breastplate" | "plate" | "raincoat"
            )
}

/// How steeply the foot stands in a shoe, in radians: a heel holds the ankle
/// up while the toes stay flat. The shoe is sculpted on a foot that stands so.
pub(super) fn steep(name: &str) -> f32 {
    match name {
        "heels" => 0.31,
        "cowboy" => 0.13,
        _ => 0.0,
    }
}

// For work and for play, and of courts and battlefields.
const JERSEY: Kind = Kind {
    parts: &[
        part(Dye::Main(1.0), 0.80, 0.0, true),
        cloth(Dye::Main(0.70)),
        // Its number, its stripes and its sides.
        part(Dye::AccentOr([0.76, 0.75, 0.72]), 0.80, 0.0, true),
    ],
    ..TEE
};
const BOMBER: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        part(Dye::Main(1.0), 0.64, 0.0, true),
        cloth(Dye::Lining(0.60)),
        // The knitted bands.
        cloth(Dye::Accent(0.50)),
        UNUSED,
        STEEL,
    ],
    ..JACKET
};
const LAB_COAT: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.78)),
        // Its buttons and one of its pens.
        part(Dye::AccentOr([0.10, 0.16, 0.34]), 0.50, 0.0, false),
        UNUSED,
        STEEL,
    ],
    ..COAT
};
const APRON: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.66)),
        cloth(Dye::Accent(0.55)),
        cloth(Dye::Accent(0.55)),
    ],
    least: 0.10,
    ..JACKET
};
const RAINCOAT: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.36, 0.0, true),
        cloth(Dye::Main(0.55)),
        UNUSED,
        UNUSED,
        STEEL,
    ],
    least: 0.05,
    ..JACKET
};
/// Worn over any top as dungarees are, which shows at its neck.
const JUMPSUIT: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.72)),
        part(Dye::AccentOr([0.050, 0.046, 0.040]), 0.80, 0.0, true),
        UNUSED,
        STEEL,
    ],
    goes: Goes::Bib,
    ..WIDE
};
const TOGA: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.70)),
        cloth(Dye::AccentOr([0.17, 0.020, 0.090])),
    ],
    goes: Goes::Alone,
    least: 0.45,
    ..COAT
};
/// The colour is its skirt's, the second one its jacket's.
const HANBOK: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.60)),
        silk(Dye::Main(0.52)),
        silk(Dye::AccentOr([0.74, 0.66, 0.50])),
        silk(Dye::Always([0.80, 0.78, 0.74])),
        silk(Dye::Main(0.46)),
    ],
    least: 0.55,
    ..GOWN
};
const CHEONGSAM: Kind = Kind {
    parts: &[
        part(Dye::Main(1.0), 0.58, 0.0, true),
        silk(Dye::Main(0.60)),
        silk(Dye::AccentOr([0.52, 0.38, 0.14])),
        silk(Dye::AccentOr([0.66, 0.50, 0.24])),
    ],
    least: 0.42,
    ..GOWN
};
const CAFTAN: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.60)),
        silk(Dye::AccentOr([0.52, 0.38, 0.16])),
    ],
    ..GOWN
};

// More for the legs, the feet, the hands and the neck, the second time.
const LEGGINGS: Kind = Kind {
    parts: &[
        part(Dye::Main(1.0), 0.78, 0.0, true),
        cloth(Dye::Main(0.60)),
        part(Dye::Accent(0.80), 0.78, 0.0, true),
    ],
    goes: Goes::Slim,
    ..WIDE
};
const JOGGERS: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.66)),
        cloth(Dye::Accent(0.78)),
        cloth(Dye::AccentOr([0.72, 0.70, 0.66])),
    ],
    goes: Goes::Slim,
    ..WIDE
};
const BREECHES: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.62)),
        cloth(Dye::Accent(0.80)),
        BRASS,
    ],
    goes: Goes::Slim,
    ..WIDE
};
const HAREM: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.62)),
        silk(Dye::AccentOr([0.50, 0.34, 0.12])),
    ],
    ..WIDE
};
const HAKAMA: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.60)),
        cloth(Dye::Accent(0.72)),
    ],
    least: 0.45,
    ..SKIRT
};
/// Its second layer is a little deeper in colour, as net on net is.
const TUTU: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.80)),
        silk(Dye::AccentOr([0.62, 0.50, 0.26])),
    ],
    ..SKIRT
};
const CUISSES: Kind = Kind {
    stuff: Stuff::Plate,
    parts: &[
        part(Dye::Main(1.0), 0.34, 0.92, false),
        hide(Dye::Always([0.070, 0.044, 0.030])),
        part(Dye::AccentOr([0.55, 0.41, 0.20]), 0.34, 0.92, false),
        hide(Dye::Always(BROWN)),
    ],
    goes: Goes::Slim,
    ..JEANS
};
const HIGH_TOPS: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.55)),
        // The line round the sole.
        part(Dye::AccentOr([0.36, 0.035, 0.030]), 0.70, 0.0, false),
        horn([0.76, 0.745, 0.70]),
        cloth(Dye::Always([0.80, 0.785, 0.74])),
    ],
    goes: Goes::Stiff,
    ..BOOTS
};
const FLATS: Kind = Kind {
    parts: &[
        hide(Dye::Main(1.0)),
        hide(Dye::AccentOr([0.42, 0.30, 0.21])),
        horn([0.090, 0.060, 0.042]),
        hide(Dye::Main(0.70)),
    ],
    ..LOAFERS
};
const RAIN_BOOTS: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.30, 0.0, false),
        cloth(Dye::Main(0.40)),
        part(Dye::Main(0.42), 0.62, 0.0, false),
        part(Dye::Accent(0.62), 0.34, 0.0, false),
    ],
    ..BOOTS
};
/// Wood, painted where its second colour is.
const CLOGS: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.48, 0.0, false),
        horn([0.46, 0.31, 0.17]),
        horn([0.24, 0.15, 0.08]),
        part(Dye::AccentOr([0.42, 0.050, 0.035]), 0.46, 0.0, false),
    ],
    goes: Goes::Stiff,
    ..BOOTS
};
/// Its colour is the thong's; the wood is wood.
const GETA: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::AccentOr([0.40, 0.25, 0.125]), 0.62, 0.0, false),
        part(Dye::AccentOr([0.46, 0.30, 0.155]), 0.70, 0.0, false),
        horn([0.17, 0.105, 0.055]),
        cloth(Dye::Main(1.0)),
    ],
    ..SANDALS
};
const FINGERLESS: Kind = Kind {
    stuff: Stuff::Knit,
    parts: &[cloth(Dye::Main(1.0)), cloth(Dye::Accent(0.62))],
    ..GLOVES
};
const EVENING: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        part(Dye::Main(1.0), 0.46, 0.0, true),
        part(Dye::Main(0.82), 0.46, 0.0, true),
        UNUSED,
        part(Dye::Always([0.74, 0.71, 0.66]), 0.28, 0.0, false),
    ],
    ..GLOVES
};
const BANDANA: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.80)),
        cloth(Dye::AccentOr([0.76, 0.74, 0.69])),
    ],
    ..SCARF
};
const RUFF: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.84)),
        cloth(Dye::Accent(0.80)),
    ],
    ..SCARF
};
/// Every second blossom is of the second colour.
const GARLAND: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Always([0.055, 0.135, 0.045])),
        silk(Dye::AccentOr([0.76, 0.73, 0.66])),
        silk(Dye::Always([0.62, 0.42, 0.07])),
    ],
    ..SCARF
};

// Everyday, the second rack.
const BIKER: Kind = Kind {
    stuff: Stuff::Leather,
    parts: &[
        hide(Dye::Main(1.0)),
        cloth(Dye::Lining(0.55)),
        hide(Dye::Accent(0.92)),
        hide(Dye::Main(0.80)),
        STEEL,
    ],
    ..JACKET
};

const TURTLENECK: Kind = Kind {
    // Its ribs are the sheet's: finer stitches would swim between them.
    stuff: Stuff::Wool,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.78)),
        cloth(Dye::Accent(1.0)),
    ],
    goes: Goes::Tucked,
    ..TEE
};
const DENIM: Kind = Kind {
    stuff: Stuff::Denim,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(1.25)),
        // The thread is copper on every denim that does not say otherwise.
        cloth(Dye::AccentOr([0.52, 0.29, 0.05])),
        UNUSED,
        metal([0.42, 0.26, 0.14]),
    ],
    ..JACKET
};

const TRENCH: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.55)),
        horn([0.060, 0.034, 0.020]),
        cloth(Dye::Main(0.86)),
    ],
    ..COAT
};
const POLO: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.78)),
        cloth(Dye::Accent(0.72)),
        horn([0.60, 0.50, 0.36]),
    ],
    ..TEE
};

const BLAZER: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Lining(0.60)),
        horn([0.045, 0.028, 0.018]),
        // The cloth in its breast pocket.
        silk(Dye::AccentOr([0.70, 0.68, 0.62])),
    ],
    ..JACKET
};
const PARKA: Kind = Kind {
    stuff: Stuff::Cotton,
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.62)),
        // The fur on its hood.
        cloth(Dye::AccentOr([0.42, 0.31, 0.20])),
        UNUSED,
        STEEL,
    ],
    least: 0.05,
    ..JACKET
};
const BLOUSE: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.78)),
        silk(Dye::Accent(0.88)),
    ],
    ..TOP
};

const CARDIGAN: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.72)),
        cloth(Dye::Accent(0.80)),
    ],
    least: 0.05,
    ..JACKET
};
const PUFFER: Kind = Kind {
    stuff: Stuff::Shell,
    parts: &[
        part(Dye::Main(1.0), 0.66, 0.0, true),
        cloth(Dye::Lining(0.60)),
        // The tape of its zip.
        part(Dye::Accent(0.35), 0.70, 0.0, false),
    ],
    ..JACKET
};

/// What is worn beneath a kimono shows at its neck, and is white.
const KIMONO: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Lining(0.62)),
        cloth(Dye::Always([0.72, 0.70, 0.65])),
        silk(Dye::Accent(0.40)),
        silk(Dye::Always([0.62, 0.16, 0.10])),
        silk(Dye::Main(0.52)),
    ],
    goes: Goes::Alone,
    least: 0.40,
    ..SHIRT
};

/// Its band and what shows below its swags are of the second colour.
const GOWN: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.60)),
        silk(Dye::Accent(0.62)),
    ],
    goes: Goes::Alone,
    least: 0.45,
    ..SHIRT
};

/// Striped in its second colour, undyed wool and a darker shade of its own.
const PONCHO: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.60)),
        cloth(Dye::AccentOr([0.46, 0.13, 0.05])),
        cloth(Dye::Always([0.62, 0.54, 0.42])),
        cloth(Dye::Main(0.38)),
    ],
    ..JACKET
};

/// The mail is what its colour dyes; the tabard over it has the second.
const MAIL: Kind = Kind {
    stuff: Stuff::Mail,
    parts: &[
        part(Dye::Main(1.0), 0.44, 0.88, false),
        hide(Dye::Always([0.045, 0.034, 0.028])),
        cloth(Dye::AccentOr([0.30, 0.030, 0.026])),
        hide(Dye::Always(BROWN)),
        STEEL,
        cloth(Dye::Always([0.55, 0.40, 0.14])),
    ],
    least: 0.10,
    ..JACKET
};

/// Faced with silk, and buttoned in brass.
const TAILCOAT: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        silk(Dye::Lining(0.62)),
        silk(Dye::Accent(0.45)),
        UNUSED,
        GOLD,
    ],
    least: 0.12,
    ..JACKET
};

/// Its dots are pale on every colour.
const SUNDRESS: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.72)),
        cloth(Dye::Accent(0.60)),
        cloth(Dye::Always([0.72, 0.69, 0.62])),
    ],
    goes: Goes::Alone,
    least: 0.30,
    ..SHIRT
};

/// The sash is red, or of the second colour; the lace is leather.
const PIRATE: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.76)),
        cloth(Dye::AccentOr([0.34, 0.035, 0.030])),
        hide(Dye::Always(BROWN)),
    ],
    ..SHIRT
};

/// One colour throughout, with a black belt or one of the second colour.
const GI: Kind = Kind {
    parts: &[
        cloth(Dye::Main(1.0)),
        cloth(Dye::Main(0.74)),
        cloth(Dye::Main(0.88)),
        cloth(Dye::AccentOr([0.018, 0.017, 0.018])),
    ],
    least: 0.10,
    ..SHIRT
};

/// Bound and laced in its second colour, over a dark gap down the front.
const CORSET: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        cloth(Dye::Lining(0.55)),
        silk(Dye::AccentOr([0.55, 0.47, 0.34])),
        cloth(Dye::Main(0.22)),
        GOLD,
    ],
    ..SHIRT
};

/// Its borders are woven in the second colour, with a line beside them.
const SARI: Kind = Kind {
    parts: &[
        silk(Dye::Main(1.0)),
        silk(Dye::Main(0.72)),
        silk(Dye::AccentOr([0.52, 0.34, 0.09])),
        silk(Dye::Always([0.60, 0.44, 0.18])),
    ],
    goes: Goes::Alone,
    least: 0.45,
    ..SHIRT
};

/// The ways of the garment of a name.
pub(super) fn of(name: &str) -> &'static Kind {
    match name {
        "top" => &TOP,
        "tank" => &TOP,
        "sweater" => &SWEATER,
        "tunic" => &TUNIC,
        "dress" => &DRESS,
        "jacket" => &JACKET,
        "coat" | "overcoat" => &COAT,
        "shirt" => &SHIRT,
        "hoodie" => &HOODIE,
        "waistcoat" => &WAISTCOAT,
        "robe" => &ROBE,
        "cloak" => &CLOAK,
        "breastplate" => &BREASTPLATE,
        "suit" => &SUIT,
        "jeans" => &JEANS,
        "slims" => &SLIMS,
        "cargo" => &CARGO,
        "skirt" => &SKIRT,
        "longskirt" => &LONG_SKIRT,
        "boots" | "tallboots" => &BOOTS,
        "sandals" => &SANDALS,
        "techboots" => &TECH_BOOTS,
        "sneakers" => &SNEAKERS,
        // More for the legs, the feet, the hands and the neck.
        "wide" => &WIDE,
        "dungarees" => &DUNGAREES,
        "pleated" => &PLEATED,
        "kilt" => &KILT,
        "loafers" => &LOAFERS,
        "heels" => &HEELS,
        "cowboy" => &COWBOY,
        "greaves" => &GREAVES,
        "gloves" => &GLOVES,
        "mittens" => &MITTENS,
        "gauntlets" => &GAUNTLETS,
        "scarf" => &SCARF,
        "tie" | "bow" => &TIE,
        // On the head.
        "beanie" => &BEANIE,
        "cap" => &CAP,
        "tophat" => &TOP_HAT,
        "straw" => &STRAW,
        "felt" => &FELT,
        "beret" => &BERET,
        "furhat" => &FUR_HAT,
        "turban" => &TURBAN,
        "tricorne" => &TRICORNE,
        "wizard" => &WIZARD,
        "bucket" => &CAP,
        "headscarf" => &HEADSCARF,
        "sedge" => &SEDGE,
        "helm" => &HELM,
        "kabuto" => &KABUTO,
        // For work and for play, and of courts and battlefields.
        "jersey" => &JERSEY,
        "bomber" => &BOMBER,
        "labcoat" => &LAB_COAT,
        "apron" => &APRON,
        "raincoat" => &RAINCOAT,
        "jumpsuit" => &JUMPSUIT,
        "toga" => &TOGA,
        "hanbok" => &HANBOK,
        "cheongsam" => &CHEONGSAM,
        "caftan" => &CAFTAN,
        "plate" => &BREASTPLATE,
        // More for the legs, the feet, the hands and the neck, the second time.
        "leggings" => &LEGGINGS,
        "joggers" => &JOGGERS,
        "breeches" => &BREECHES,
        "harem" => &HAREM,
        "hakama" => &HAKAMA,
        "tutu" => &TUTU,
        "cuisses" => &CUISSES,
        "hightops" => &HIGH_TOPS,
        "flats" => &FLATS,
        "rainboots" => &RAIN_BOOTS,
        "clogs" => &CLOGS,
        "geta" => &GETA,
        "fingerless" => &FINGERLESS,
        "evening" => &EVENING,
        "bandana" => &BANDANA,
        "ruff" => &RUFF,
        "garland" => &GARLAND,
        // Everyday, the second rack.
        "biker" => &BIKER,
        "turtleneck" => &TURTLENECK,
        "denim" => &DENIM,
        "trench" => &TRENCH,
        "polo" => &POLO,
        "blazer" => &BLAZER,
        "parka" => &PARKA,
        "blouse" => &BLOUSE,
        "cardigan" => &CARDIGAN,
        "puffer" => &PUFFER,
        // Of other times and places, and for feasts.
        "kimono" => &KIMONO,
        "gown" => &GOWN,
        "poncho" => &PONCHO,
        "mail" => &MAIL,
        "tailcoat" => &TAILCOAT,
        "sundress" => &SUNDRESS,
        "pirate" => &PIRATE,
        "gi" => &GI,
        "corset" => &CORSET,
        "sari" => &SARI,
        _ => &TEE,
    }
}
