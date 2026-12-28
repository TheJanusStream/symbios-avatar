//! An old body's coat: the genes it was written as, and the colours they made.

use glam::Vec3;
use serde::Deserialize;

use super::{choice, signed, take};
use crate::plan::{PlanDecodeError, sanitize_axis, scaled, take_byte, take_unit};

/// The pigment a coat is built on: black or liver eumelanin, or red
/// phaeomelanin alone (a ginger cat, a chestnut horse, a red setter).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Pigment {
    /// Black eumelanin.
    Black,
    /// Brown eumelanin: liver, chocolate.
    Liver,
    /// No eumelanin in the coat: red, ginger, chestnut, cream.
    #[default]
    Red,
}

choice!(Pigment: Black => "black", Liver => "liver", Red => "red");

/// How the dark and the light are spread over the body: the agouti locus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Agouti {
    /// One colour all over.
    #[default]
    Solid,
    /// A light coat tipped dark along the back: sable.
    Sable,
    /// Every hair banded dark and light, a grizzle: the wild type, and the
    /// ground a tabby's marks are drawn on.
    Wild,
    /// A dark coat with light points: the muzzle, brows, chest, legs and the
    /// underside of the tail - a black-and-tan.
    TanPoints,
    /// A light coat with dark points: the legs, ear rims and the edge of the
    /// muzzle - a bay.
    Bay,
}

choice!(Agouti: Solid => "solid", Sable => "sable", Wild => "wild", TanPoints => "tanPoints", Bay => "bay");

/// Marks drawn over the coat in its dark pigment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Pattern {
    /// None.
    #[default]
    None,
    /// A tabby's narrow stripes round the body, rings on the legs and tail.
    Mackerel,
    /// A tabby's swirls, a bullseye on each flank.
    Blotched,
    /// A tabby's ticked coat: the grizzle alone, faint bars on the legs.
    Ticked,
    /// Round spots: a spotted tabby, a dalmatian, an appaloosa.
    Spotted,
    /// Rings round a lighter centre: a leopard's, a Bengal's.
    Rosettes,
    /// Thin dark stripes, broken and wavering: a brindle.
    Brindle,
    /// Lighter rings netted over a grey: a dapple.
    Dapple,
}

choice!(Pattern: None => "none", Mackerel => "mackerel", Blotched => "blotched", Ticked => "ticked", Spotted => "spotted", Rosettes => "rosettes", Brindle => "brindle", Dapple => "dapple");

/// How much white the coat carries: the white spotting locus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum White {
    /// None.
    #[default]
    None,
    /// White feet.
    Socks,
    /// White feet, chest, a blaze down the face and a white tail tip: the
    /// Irish pattern, a tuxedo cat's.
    Irish,
    /// Large white patches, most of the underside: a piebald, a paint.
    Piebald,
    /// White nearly all over, colour left on the head and the base of the
    /// tail.
    Extreme,
}

choice!(White: None => "none", Socks => "socks", Irish => "irish", Piebald => "piebald", Extreme => "extreme");

/// An unnatural palette: the coat's dark and
/// light drawn in a pair of colours no animal grows. None on a natural coat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Fantasy {
    /// A natural coat.
    #[default]
    None,
    /// Blues.
    Sky,
    /// Greens.
    Mint,
    /// Lilacs.
    Lilac,
    /// Pinks.
    Rose,
    /// Golds and yellows.
    Sunny,
    /// Deep teals.
    Ocean,
}

choice!(Fantasy: None => "none", Sky => "sky", Mint => "mint", Lilac => "lilac", Rose => "rose", Sunny => "sunny", Ocean => "ocean");

/// An old coat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in super::super) struct Coat {
    pub pigment: Pigment,
    /// Black to blue-grey, liver to lilac, red to cream.
    pub dilute: bool,
    pub agouti: Agouti,
    pub pattern: Pattern,
    /// Whether face, ears, legs and tail were darker than the body: a Siamese.
    pub points: bool,
    pub white: White,
    /// Whether its dark was broken into patches over a diluted ground.
    pub merle: bool,
    /// Whether white hairs were scattered through it.
    pub roan: bool,
    /// Whether it was diluted with a dark stripe down the back.
    pub dun: bool,
    /// Whether red and dark were mixed in patches: a tortoiseshell.
    pub tortie: bool,
    /// How rich its red ran: cream at -1, a setter's red at 1.
    #[serde(with = "scaled")]
    pub intensity: f32,
    pub fantasy: Fantasy,
    /// The seed its marks were laid out from.
    pub marks: u16,
    pub colours: Picked,
}

/// The colours a creator had picked over what the genes made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub(in super::super) struct Picked {
    #[serde(with = "scaled::chosen")]
    pub dark: Option<[f32; 3]>,
    #[serde(with = "scaled::chosen")]
    pub light: Option<[f32; 3]>,
    #[serde(with = "scaled::chosen")]
    pub white: Option<[f32; 3]>,
    #[serde(with = "scaled::chosen")]
    pub leather: Option<[f32; 3]>,
    #[serde(with = "scaled::chosen")]
    pub horn: Option<[f32; 3]>,
    #[serde(with = "scaled::chosen")]
    pub mane: Option<[f32; 3]>,
    #[serde(with = "scaled::chosen")]
    pub tail: Option<[f32; 3]>,
}

impl Picked {
    /// Every one, in the order of a share code.
    fn all(&mut self) -> [&mut Option<[f32; 3]>; 7] {
        [
            &mut self.dark,
            &mut self.light,
            &mut self.white,
            &mut self.leather,
            &mut self.horn,
            &mut self.mane,
            &mut self.tail,
        ]
    }

    fn sanitize(&mut self) {
        for colour in self.all().into_iter().flatten() {
            *colour = colour.map(|part| sanitize_axis(part, 0.0, (0.0, 1.0)));
        }
    }
}

/// The colours a coat came out in.
pub(in super::super) struct Shades {
    pub dark: [f32; 3],
    pub light: [f32; 3],
    pub white: [f32; 3],
    pub leather: [f32; 3],
}

impl Coat {
    pub(super) fn sanitize(&mut self) {
        self.intensity = sanitize_axis(self.intensity, 0.0, signed());
        self.colours.sanitize();
    }

    /// It off a share code: three bytes of genes, how rich its red ran and the two
    /// bytes of its marks.
    pub(super) fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let bits = u32::from_le_bytes([take_byte(bytes)?, take_byte(bytes)?, take_byte(bytes)?, 0]);
        let field = |shift: u32, width: u32| ((bits >> shift) & ((1 << width) - 1)) as u8;
        let flag = |shift: u32| field(shift, 1) == 1;
        let mut coat = Self {
            pigment: Pigment::from_code(field(0, 2)),
            dilute: flag(2),
            agouti: Agouti::from_code(field(3, 3)),
            pattern: Pattern::from_code(field(6, 3)),
            points: flag(9),
            white: White::from_code(field(10, 3)),
            merle: flag(13),
            roan: flag(14),
            dun: flag(15),
            tortie: flag(16),
            fantasy: Fantasy::from_code(field(17, 3)),
            intensity: take(bytes)?,
            marks: u16::from_le_bytes([take_byte(bytes)?, take_byte(bytes)?]),
            colours: Picked::default(),
        };
        coat.sanitize();
        Ok(coat)
    }

    /// The colours picked for it, off a share code: a mask of which follow, then
    /// each.
    pub(super) fn decode_colours(&mut self, bytes: &mut &[u8]) -> Result<(), PlanDecodeError> {
        let mask = take_byte(bytes)?;
        self.colours = Picked::default();
        for (bit, colour) in self.colours.all().into_iter().enumerate() {
            if mask & 1 << bit != 0 {
                *colour = Some([take_unit(bytes)?, take_unit(bytes)?, take_unit(bytes)?]);
            }
        }
        self.colours.sanitize();
        Ok(())
    }

    /// What it was painted in, in sRGB: the colours picked, or those of its genes.
    pub(in super::super) fn shades(&self) -> Shades {
        let picked = self.colours;
        let chosen = |colour: Option<[f32; 3]>| colour.map(Vec3::from_array);
        let (dark, light) = match self.fantasy {
            Fantasy::None => (eumelanin(self), phaeomelanin(self)),
            palette => fantasy(palette),
        };
        let light = chosen(picked.light).unwrap_or(light);
        // A red coat had no dark pigment to draw its marks in: they were its own
        // red, deepened.
        let dark = chosen(picked.dark).unwrap_or(match self.pigment {
            Pigment::Red => light * 0.62,
            _ => dark,
        });
        Shades {
            dark: dark.to_array(),
            light: light.to_array(),
            white: chosen(picked.white).unwrap_or(WHITE).to_array(),
            leather: chosen(picked.leather)
                .unwrap_or_else(|| leather(self, dark))
                .to_array(),
        }
    }
}

/// White fur.
const WHITE: Vec3 = Vec3::new(0.94, 0.93, 0.90);

/// Black eumelanin.
const BLACK: Vec3 = Vec3::new(0.08, 0.075, 0.075);

/// Brown eumelanin: liver, chocolate.
const LIVER: Vec3 = Vec3::new(0.34, 0.19, 0.12);

/// Black, diluted: blue-grey.
const BLUE: Vec3 = Vec3::new(0.44, 0.46, 0.50);

/// Liver, diluted: lilac, isabella.
const LILAC: Vec3 = Vec3::new(0.64, 0.56, 0.50);

/// Phaeomelanin at the bottom of its classic range: cream.
const CREAM: Vec3 = Vec3::new(0.96, 0.88, 0.72);

/// Phaeomelanin past the classic range at the pale end, as far as
/// `intensity` reaches: ivory.
const IVORY: Vec3 = Vec3::new(0.98, 0.95, 0.88);

/// Phaeomelanin at the top of its classic range: a red setter's.
const RED: Vec3 = Vec3::new(0.74, 0.36, 0.13);

/// Phaeomelanin past the classic range at the deep end, as far as
/// `intensity` reaches: mahogany.
const MAHOGANY: Vec3 = Vec3::new(0.52, 0.18, 0.07);

/// Red's leather, and diluted.
const RED_LEATHER: Vec3 = Vec3::new(0.20, 0.14, 0.13);
const CREAM_LEATHER: Vec3 = Vec3::new(0.62, 0.46, 0.44);

/// The coat's eumelanin, diluted if it is.
fn eumelanin(coat: &Coat) -> Vec3 {
    match (coat.pigment, coat.dilute) {
        (Pigment::Liver, false) => LIVER,
        (Pigment::Liver, true) => LILAC,
        (_, false) => BLACK,
        (_, true) => BLUE,
    }
}

/// The coat's phaeomelanin by its intensity - cream at -1 through red at 1,
/// on to ivory at -3 and mahogany at 3, the envelope's ends - and toward
/// cream again if it is diluted.
fn phaeomelanin(coat: &Coat) -> Vec3 {
    let intensity = coat.intensity;
    let red = if intensity < -1.0 {
        CREAM.lerp(IVORY, ((-1.0 - intensity) * 0.5).min(1.0))
    } else if intensity <= 1.0 {
        CREAM.lerp(RED, (intensity + 1.0) * 0.5)
    } else {
        RED.lerp(MAHOGANY, ((intensity - 1.0) * 0.5).min(1.0))
    };
    if coat.dilute {
        red.lerp(CREAM, 0.6)
    } else {
        red
    }
}

/// The nose and the pads: the eumelanin, whatever the coat shows, as a
/// yellow dog's nose is black - deepened on a red coat, which has none in
/// its fur to say so.
fn leather(coat: &Coat, dark: Vec3) -> Vec3 {
    match (coat.fantasy, coat.pigment, coat.dilute) {
        (Fantasy::None, Pigment::Red, false) => RED_LEATHER,
        (Fantasy::None, Pigment::Red, true) => CREAM_LEATHER,
        (Fantasy::None, _, _) => eumelanin(coat) * 1.15,
        _ => dark * 0.6,
    }
}

/// An unnatural palette's dark and light.
/// Provenance: **chosen** (#368), as pastels over deep tones of one hue.
fn fantasy(palette: Fantasy) -> (Vec3, Vec3) {
    match palette {
        Fantasy::Sky => (Vec3::new(0.20, 0.34, 0.70), Vec3::new(0.70, 0.85, 0.97)),
        Fantasy::Mint => (Vec3::new(0.14, 0.48, 0.38), Vec3::new(0.72, 0.95, 0.82)),
        Fantasy::Lilac => (Vec3::new(0.40, 0.27, 0.60), Vec3::new(0.86, 0.76, 0.96)),
        Fantasy::Rose => (Vec3::new(0.62, 0.22, 0.40), Vec3::new(0.98, 0.78, 0.86)),
        Fantasy::Sunny => (Vec3::new(0.76, 0.44, 0.06), Vec3::new(1.00, 0.92, 0.46)),
        Fantasy::Ocean | Fantasy::None => {
            (Vec3::new(0.05, 0.30, 0.38), Vec3::new(0.46, 0.80, 0.80))
        }
    }
}
