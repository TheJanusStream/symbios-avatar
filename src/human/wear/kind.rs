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
    /// Shoes that slim legs go into.
    Boot,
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
        _ => &TEE,
    }
}
