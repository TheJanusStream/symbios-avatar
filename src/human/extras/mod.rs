//! Growing what no body grows: every [`Extra`] of a record, made for one
//! person's own figure (#573).
//!
//! A maker is one kind of piece: its catalogue entry and the function that
//! builds it. It is handed the [`Body`] to sit on and a [`Grown`] to put its
//! geometry into, and never has to know how any of it is drawn:
//!
//! - geometry is a [`PolyMesh`] with vertex colours, in body space, at rest;
//! - a [`Finish`] says whether it is horn, metal, a gem or a lamp;
//! - a [`Hold`] says what carries it.

mod antennae;
mod antlers;
mod aura;
#[cfg(test)]
mod back_tests;
pub(crate) mod beast;
mod brow;
mod cape;
#[cfg(test)]
mod ceiling_tests;
mod claws;
mod craft;
mod crown;
mod crystals;
mod ears;
mod eyes;
mod familiar;
mod feet;
mod fins;
mod flames;
mod halo;
mod horns;
mod machines;
pub(crate) mod make;
mod mask;
#[cfg(test)]
mod over_tests;
mod plates;
pub(crate) mod seat;
mod skull;
mod spell;
mod spines;
mod tail;
mod tech;
mod teeth;
mod thin;
mod wings;

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;

use crate::avatar::{AvatarMesh, MeshKind};
use crate::extras::{Extra, Kind, MOST, Slider, Style};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::{Moving, Rig};
use seat::Body;
pub(crate) use thin::{CEILING, thin, whole};

/// One kind of piece and how it is built.
pub(crate) struct Maker {
    pub kind: Kind,
    pub grow: fn(&Piece, &mut Body, &mut Grown),
}

/// Sets down every maker, and what each makes in a table of its own. Whoever
/// reads a function's address is linked with the function: a program that only
/// asks for names would carry every maker and the figure they sit on.
macro_rules! table {
    ($($maker:expr),+ $(,)?) => {
        /// Every maker there is, in the order an editor offers their kinds.
        pub(crate) const MAKERS: &[Maker] = &[$($maker),+];
        /// What they make, in the same order.
        pub(crate) const KINDS: &[Kind] = &[$($maker.kind),+];
    };
}

table![
    horns::MAKER,
    antlers::MAKER,
    horns::UNICORN,
    crystals::MAKER,
    antennae::MAKER,
    ears::MAKER,
    crown::MAKER,
    halo::MAKER,
    tech::MAKER,
    brow::MAKER,
    teeth::MAKER,
    mask::MAKER,
    eyes::MAKER,
    wings::MAKER,
    tail::MAKER,
    spines::MAKER,
    plates::SHOULDERS,
    plates::LIMBS,
    claws::MAKER,
    feet::MAKER,
    fins::MAKER,
    machines::MAKER,
    aura::MAKER,
    cape::MAKER,
    flames::MAKER,
    spell::MAKER,
    familiar::MAKER,
];

/// A piece to be built: what the record asks for over what its style is.
pub(crate) struct Piece<'a> {
    pub extra: &'a Extra,
    pub style: &'static Style,
    /// Its colours in sRGB: the record's, or the style's own.
    pub colour: Vec3,
    pub tip: Vec3,
    pub glow: f32,
}

impl<'a> Piece<'a> {
    /// What `extra` asks of a kind, unless it names a style this build does
    /// not know.
    pub fn of(extra: &'a Extra, kind: &Kind) -> Option<Self> {
        let style = if extra.style.is_empty() {
            kind.styles.first()?
        } else {
            kind.style(&extra.style)?
        };
        let colour = Vec3::from(extra.colour.unwrap_or(style.colour));
        // A new colour takes the second one with it, as much lighter or darker
        // as the design has it; the white of an eye stays what it is.
        let tip = match (extra.tip, extra.colour) {
            (Some(tip), _) => Vec3::from(tip),
            (None, Some(_)) if kind.group != "Eyes" => {
                let light = |of: [f32; 3]| Vec3::from(of).element_sum() + 0.05;
                (colour * (light(style.tip) / light(style.colour))).min(Vec3::ONE)
            }
            _ => Vec3::from(style.tip),
        };
        Some(Self {
            extra,
            style,
            colour,
            tip,
            glow: extra.glow.unwrap_or(style.glow),
        })
    }

    /// `base` times as much as a slider asks for: `each` more for its first
    /// step, and further apart toward the ends.
    pub fn grown(&self, slider: Slider, base: f32, each: f32) -> f32 {
        base * crate::det::DetMath::det_powf(1.0 + each, self.extra.at(slider))
    }

    /// `base` plus `each` per step of a slider.
    pub fn moved(&self, slider: Slider, base: f32, each: f32) -> f32 {
        base + each * self.extra.at(slider)
    }

    /// Its colour `along` its length, from the root's to the tip's.
    pub fn shade(&self, along: f32) -> Vec3 {
        self.colour.lerp(self.tip, along.clamp(0.0, 1.0))
    }
}

/// What a surface is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Finish {
    pub roughness: f32,
    pub metal: f32,
    /// The light it gives off, in sRGB; black for none.
    pub glow: Vec3,
}

impl Finish {
    pub const HORN: Self = Self::dull(0.42);
    pub const BONE: Self = Self::dull(0.55);
    pub const FEATHER: Self = Self::dull(0.88);
    pub const SKIN: Self = Self::dull(0.56);
    pub const SHELL: Self = Self::dull(0.25);
    pub const GEM: Self = Self::dull(0.06);
    pub const STEEL: Self = Self {
        roughness: 0.28,
        metal: 1.0,
        glow: Vec3::ZERO,
    };

    pub const fn dull(roughness: f32) -> Self {
        Self {
            roughness,
            metal: 0.0,
            glow: Vec3::ZERO,
        }
    }

    /// The same, giving off `colour` as brightly as `share` says.
    #[must_use]
    pub fn lit(self, colour: Vec3, share: f32) -> Self {
        Self {
            glow: colour * share.clamp(0.0, 1.0),
            ..self
        }
    }
}

/// What carries a piece.
#[derive(Clone, Debug)]
pub(crate) enum Hold {
    /// One joint, whole.
    Joint(usize),
    /// As the skin at one place is carried.
    Skin(VertexSkin),
    /// Each vertex by its own.
    Each(Vec<VertexSkin>),
}

/// What has been built so far.
#[derive(Default)]
pub(crate) struct Grown {
    solid: PolyMesh,
    veil: PolyMesh,
    finishes: Vec<Finish>,
    /// Body points nothing should be drawn of any more: a human ear under a
    /// wolf's.
    pub hidden: Vec<usize>,
    /// Whether the left and the right eye have been replaced.
    pub eyes: [bool; 2],
    /// Body points a piece moves, and how far: skin that swells round a
    /// horn's root.
    pub moved: Vec<(usize, Vec3)>,
    /// At which vertex of the solid and of the veiled mesh each piece begins.
    pub starts: Vec<[usize; 2]>,
    /// Whether other feet stand where the wearer's own did.
    pub shod: bool,
    /// Whether a cape hangs there already, and a scarf.
    pub draped: [bool; 2],
    /// Joints that move by themselves.
    pub moving: Vec<Moving>,
    /// Whether an animal wears them: see [`beast`].
    beast: bool,
}

/// How many finishes one person's pieces may have, and the side of the sheet
/// they are laid out on, in swatches.
const SWATCHES: usize = 8;

/// The side of one swatch, in texels: a sample blurred by one stays inside.
const SWATCH: usize = 4;

impl Grown {
    /// Adds a solid piece.
    pub fn add(&mut self, mesh: PolyMesh, finish: Finish, hold: &Hold) {
        let ready = self.ready(mesh, finish, hold);
        self.solid.append(&ready);
    }

    /// Adds a piece and its image on the other side.
    pub fn add_pair(&mut self, mesh: &PolyMesh, finish: Finish, hold: &Hold) {
        self.add(make::mirrored(mesh), finish, hold);
        self.add(mesh.clone(), finish, hold);
    }

    /// Adds a piece light passes through: a fairy's wing, a visor. Its share
    /// of cover is `cover`, the same all over.
    pub fn add_veil(&mut self, mesh: PolyMesh, finish: Finish, hold: &Hold) {
        let ready = self.ready(mesh, finish, hold);
        self.veil.append(&ready);
    }

    fn ready(&mut self, mut mesh: PolyMesh, finish: Finish, hold: &Hold) -> PolyMesh {
        let count = mesh.vertex_count();
        let place = self.swatch(finish);
        mesh.set_uvs(vec![place; count]);
        if mesh.colours.len() != count {
            mesh.paint(Vec3::ONE);
        }
        if mesh.normals.len() != count {
            mesh.set_normals(mesh.vertex_normals());
        }
        match hold {
            Hold::Joint(joint) if self.beast => {
                mesh.bind_rigidly(beast::carrier(*joint) as u16);
            }
            Hold::Joint(joint) => mesh.bind_rigidly(*joint as u16),
            Hold::Skin(skin) => mesh.set_skin(vec![*skin; count]),
            Hold::Each(skins) => mesh.set_skin(skins.clone()),
        }
        mesh
    }

    /// How much there is so far of the solid, of the veiled and of what moves.
    fn marks(&self) -> [usize; 3] {
        [
            self.solid.vertex_count(),
            self.veil.vertex_count(),
            self.moving.len(),
        ]
    }

    /// Lays down with their animal what was built on it upright since `from`.
    fn lay_down(&mut self, [solid, veil, moving]: [usize; 3]) {
        for (mesh, from) in [(&mut self.solid, solid), (&mut self.veil, veil)] {
            for at in &mut mesh.positions[from..] {
                *at = beast::laid(*at);
            }
            for out in &mut mesh.normals[from..] {
                *out = beast::laid(*out);
            }
        }
        for own in &mut self.moving[moving..] {
            own.axis = beast::laid(own.axis);
        }
    }

    /// Where a finish lies on the sheet: a new swatch, or the nearest one when
    /// all are taken.
    fn swatch(&mut self, finish: Finish) -> Vec2 {
        let apart = |other: &Finish| {
            (other.roughness - finish.roughness).abs()
                + (other.metal - finish.metal).abs()
                + (other.glow - finish.glow).length()
        };
        let known = self.finishes.iter().position(|other| *other == finish);
        let at = known.unwrap_or_else(|| {
            if self.finishes.len() < SWATCHES * SWATCHES {
                self.finishes.push(finish);
                return self.finishes.len() - 1;
            }
            (0..self.finishes.len())
                .min_by(|&a, &b| apart(&self.finishes[a]).total_cmp(&apart(&self.finishes[b])))
                .unwrap_or(0)
        });
        let middle = |cell: usize| (cell as f32 + 0.5) / SWATCHES as f32;
        Vec2::new(middle(at % SWATCHES), middle(at / SWATCHES))
    }

    /// The sheet every piece reads its finish from.
    fn sheet(&self) -> TextureMap {
        let side = SWATCHES * SWATCH;
        let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
        let mut sheet = TextureMap {
            albedo: vec![255; side * side * 4],
            normal: [128, 128, 255, 255].repeat(side * side),
            roughness: Vec::with_capacity(side * side * 4),
            emissive: None,
            width: side as u32,
            height: side as u32,
            mip_level_count: 1,
        };
        let mut glow = Vec::with_capacity(side * side * 4);
        for texel in 0..side * side {
            let cell = (texel / side / SWATCH) * SWATCHES + (texel % side) / SWATCH;
            let finish = self.finishes.get(cell).copied().unwrap_or(Finish::BONE);
            sheet
                .roughness
                .extend([255, byte(finish.roughness), byte(finish.metal), 255]);
            glow.extend([
                byte(finish.glow.x),
                byte(finish.glow.y),
                byte(finish.glow.z),
                255,
            ]);
        }
        if self.finishes.iter().any(|finish| finish.glow != Vec3::ZERO) {
            sheet.emissive = Some(glow);
        }
        sheet
    }

    /// The finished draws, and the sheet they read.
    pub fn drawn(&self) -> (Vec<AvatarMesh>, Option<TextureMap>) {
        let meshes: Vec<AvatarMesh> =
            [(MeshKind::Extra, &self.solid), (MeshKind::Veil, &self.veil)]
                .into_iter()
                .filter(|(_, mesh)| !mesh.is_empty())
                .map(|(kind, mesh)| AvatarMesh {
                    kind,
                    mesh: mesh.clone(),
                })
                .collect();
        let sheet = (!meshes.is_empty()).then(|| self.sheet());
        (meshes, sheet)
    }
}

/// What a record's pieces change of the figure itself, before anything reads
/// it: a person's own ears, drawn out or put away.
pub(crate) fn bend(extras: &[Extra], shaped: &mut super::Shaped) {
    ears::bend(extras, shaped);
}

/// The hair as it is worn with these pieces: none where a head burns, and none
/// that is seen where a scarf is wound round it.
pub(crate) fn shorn<'a>(
    extras: &[Extra],
    veiled: bool,
    hair: &'a crate::hair::style::HairRecord,
) -> std::borrow::Cow<'a, crate::hair::style::HairRecord> {
    let mut hair = std::borrow::Cow::Borrowed(hair);
    if veiled || flames::burns(extras) {
        let scalp = &mut hair.to_mut().scalp;
        scalp.style = crate::hair::style::ScalpStyle::None;
        // Nor the shade of a shaved head around the fire.
        scalp.skin.density = 0.0;
    }
    hair
}

/// The outfit as it is worn with these pieces: no shoe fits a hoof, nobody
/// stands on the soles of one, and no hat goes over a crown.
pub(crate) fn fitted(
    extras: &[Extra],
    outfit: &crate::dress::OutfitParams,
) -> crate::dress::OutfitParams {
    let mut fitted = outfit.clone();
    if feet::replaced(extras) {
        fitted.shoes.style = crate::dress::NONE.to_owned();
    }
    // One thing on a head: a crown is not worn on a hat, and nothing on a fire.
    let known = |extra: &&Extra| {
        let kind = &crown::MAKER.kind;
        extra.kind == kind.name && (extra.style.is_empty() || kind.style(&extra.style).is_some())
    };
    if extras.iter().take(MOST).any(|extra| known(&extra)) || flames::burns(extras) {
        fitted.head.style = crate::dress::NONE.to_owned();
    }
    fitted
}

/// Pairs of wings, for whoever asks whether a record has one: without their
/// maker.
pub(crate) const WINGS: Kind = wings::MAKER.kind;

/// Whether a person with these grows a pair of wings, of whatever style.
pub(crate) fn has_wings(extras: &[Extra]) -> bool {
    let mut worn = extras.iter().take(MOST);
    worn.any(|extra| extra.kind == WINGS.name && Piece::of(extra, &WINGS).is_some())
}

/// Builds everything a record wears that no body grows. Pieces may hang joints
/// of their own on the rig. `over` says how far off each point of the skin the
/// outermost cloth lies, for the pieces that are worn over it.
pub(crate) fn grow(
    extras: &[Extra],
    shaped: &super::Shaped,
    rig: &mut Rig,
    tone: Vec3,
    over: Option<&[f32]>,
) -> Grown {
    let mut grown = Grown::default();
    for extra in extras.iter().take(MOST) {
        let Some(maker) = MAKERS.iter().find(|maker| maker.kind.name == extra.kind) else {
            continue;
        };
        let Some(piece) = Piece::of(extra, &maker.kind) else {
            continue;
        };
        let mut body = Body::new(shaped, rig, tone);
        body.clothes = over;
        body.worn = maker.kind.over_clothes(piece.style.name);
        let start = [grown.solid.vertex_count(), grown.veil.vertex_count()];
        grown.starts.push(start);
        (maker.grow)(&piece, &mut body, &mut grown);
    }
    grown
}
