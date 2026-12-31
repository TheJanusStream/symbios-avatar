//! The animals with scales: lizards, crocodiles, dragons, and the smooth
//! salamanders with them.
//!
//! **They wear no stretched hide.** The one hide of the four-legged animals was
//! cut from a dog's body: on a lizard it tears behind the elbows, which stand out
//! to the side, ends in a step where a tail as thick as the trunk begins, and is
//! drawn out until its paint is a blur. So their skin is woven by code along one
//! line from the tail's tip to the nose (`body`), and drawn onto the same flesh
//! every animal is sculpted of (`shape`). The rest is shared: the page of
//! numbers, the bones and so every gait, the sliders, horns and wings, further
//! heads.
//!
//! Nothing of it is a file: a net of rows and columns knows what each place on it
//! is, and scales are laid along its rows.

mod body;
pub mod coat;
pub mod coats;
mod crest;
pub mod dino;
mod foot;
pub mod kinds;
mod net;
mod paint;
mod shape;
pub mod species;
#[cfg(test)]
mod tests;
mod wings;

use glam::Vec3;

use super::Animal;
use super::bones::skeleton;
use super::build;
use super::coat::Ink;
use super::mouth;
use super::sculpt::{HeadFrame, place};
use super::species::Family;
use crate::anim::Manner;
use crate::avatar::{Avatar, AvatarConfig, AvatarMesh, Budget, MeshKind, Parts};
use crate::extras::Extra;
use crate::human::extras::beast::{self, Beast, Nets};
use crate::human::extras::{Piece, WINGS};
use crate::mesh::PolyMesh;
use crate::plan::Legs;
use crate::rig::skin::SkinWeights;
use crate::rig::{Outline, Rig, Surface};
use crate::texture::shade;
use crate::uv::UvUnwrap;

pub use crest::{Crest, Feeler, Frill, Teeth};
pub use dino::Dino;
pub use foot::Toes;
use net::Part;
pub use paint::{Cells, Scales};
use shape::Shape;

/// What an animal with scales is beside its page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scaly {
    /// How high its tail is and how wide, against the page's round one: a
    /// crocodile's is an oar.
    pub tail: [f32; 2],
    /// Its toes.
    pub toes: Toes,
    /// How far the jaw's muscle stands out behind the lips' corner.
    pub jowl: f32,
    /// How strong the pair of ridges along the muzzle is, with the nostrils at
    /// their ends.
    pub ridge: f32,
    /// How deep the skin under its throat hangs, in shares of the head.
    pub dewlap: f32,
    /// How large the one round shield on its cheek is, in shares of the head.
    pub cheek: f32,
    /// How strong the bony roof over the eyes is.
    pub brow: f32,
    /// What stands on it in rows.
    pub crests: &'static [Crest],
    /// What stands round its neck.
    pub frills: &'static [Frill],
    /// The feelers beside its nose.
    pub feelers: &'static [Feeler],
    /// Its teeth that show with the mouth shut.
    pub teeth: Option<Teeth>,
    /// How long the blade at the end of its tail is, in withers' heights.
    pub blade: f32,
    /// What it is clad in.
    pub scales: Scales,
    /// What it has besides if it is a dinosaur.
    pub dino: Option<&'static Dino>,
}

impl Scaly {
    /// What a cross is, `share` of the way to `other`: what has a measure between
    /// the two, and what is one or the other from the nearer.
    pub(super) fn crossed(mut self, other: &Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        let (mine, theirs) = (self, other);
        if share > 0.5 {
            self = *other;
        }
        self.tail = [0, 1].map(|k| mix(mine.tail[k], theirs.tail[k]));
        self.jowl = mix(mine.jowl, theirs.jowl);
        self.ridge = mix(mine.ridge, theirs.ridge);
        self.dewlap = mix(mine.dewlap, theirs.dewlap);
        self.cheek = mix(mine.cheek, theirs.cheek);
        self.brow = mix(mine.brow, theirs.brow);
        self.blade = mix(mine.blade, theirs.blade);
        self.scales.size = mix(mine.scales.size, theirs.scales.size);
        self.scales.relief = mix(mine.scales.relief, theirs.scales.relief);
        self.scales.gloss = mix(mine.scales.gloss, theirs.scales.gloss);
        self
    }
}

/// Builds an animal with scales, standing with its origin under its trunk.
pub(super) fn stand(
    animal: &Animal,
    scaly: &Scaly,
    extras: &[Extra],
    config: &AvatarConfig,
) -> Option<Avatar> {
    let Animal { page, tall, .. } = animal;
    let tall = *tall;
    let shape = Shape::of(page, scaly);
    let bones = |tall: f32| {
        let mut bones = skeleton(page, tall, false);
        if animal.on_two() {
            bones.anatomy.legs = Some(Legs::HIND);
        }
        bones
    };
    let one = Rig::from_skeleton(&bones(1.0)).ok()?;
    let mut rig = Rig::from_skeleton(&bones(tall)).ok()?;
    let head = HeadFrame::of(page);
    let mut eyes = build::eyes(animal, &rig, &head, Some(body::SWING));
    eyes.rig(&mut rig);
    build::hang(&mut rig, page, &head, tall)?;

    let mut net = net::Net::default();
    if scaly.dino.is_some() {
        net.shields = net::PLATES;
    }
    let mut loom = body::Loom::of(page, &shape, &one)?;
    loom.measured = scaly.dino.is_some();
    let wing = scaly.dino.and_then(|own| own.wing.as_ref());
    loom.arms = wing.is_none();
    let (woven, ankles) = loom.weave(&mut net);
    let hands = scaly.dino.and_then(|own| own.hands.as_ref());
    for ankle in &ankles {
        if let Some(hand) = hands.filter(|_| ankle.fore) {
            let along = place(page.fore[4]) - place(page.fore[3]);
            dino::hand::weave(&mut net, ankle, along, hand, &loom.kin);
            continue;
        }
        foot::weave(&mut net, ankle, page.foot, &scaly.toes, &loom.kin);
        let sickle = scaly.dino.map_or(0.0, |own| own.sickle);
        if sickle > 0.0 && !ankle.fore {
            dino::hand::sickle(&mut net, ankle, sickle, &loom.kin);
        }
    }
    // Seats on the skin need to know which way it faces.
    net.shade();
    if scaly.dewlap > 0.0 {
        crest::dewlap(&mut net, scaly.dewlap * page.head[3]);
        net.shade();
    }
    if scaly.scales.cells == Cells::Shell {
        crest::shell(&mut net, loom.joints.spine[2]);
        net.shade();
    }
    let grown = 1.0 - 0.55 * animal.young.clamp(0.0, 1.0);
    for (row, crest) in scaly.crests.iter().enumerate() {
        crest::crest(&mut net, &woven, crest, grown, row);
    }
    // Gills are what a larva has most of.
    let gills = if animal.family == Family::Salamanders {
        1.0
    } else {
        grown
    };
    for frill in scaly.frills {
        crest::frill(&mut net, &woven, frill, gills);
    }
    for feeler in scaly.feelers {
        crest::feeler(&mut net, &woven, feeler, grown);
    }
    if let Some(own) = &scaly.teeth {
        crest::teeth(&mut net, &woven, own, &head);
    }
    if scaly.dino.is_some_and(|own| own.teeth > 0) && dino::bares(&animal.coat) {
        crest::teeth(&mut net, &woven, &dino::BARED, &head);
    }
    if scaly.blade > 0.0 {
        crest::blade(&mut net, &woven, scaly.blade * grown);
    }
    if let Some(own) = scaly.dino {
        let own = &own.shared(animal.heads);
        dino::grow(&mut net, &woven, page, &shape, own, animal.young);
        if let Some(plumes) = own.plumes.filter(|_| dino::plumes::worn(&animal.coat)) {
            let [_, _, elbow, wrist, knuckle, _] = loom.joints.fore;
            let arm = ([elbow, wrist, knuckle], &loom.kin);
            dino::plumes::weave(&mut net, &woven, &plumes, page, grown, arm);
        }
    }
    net.mirror(&super::hide::pairs());
    net.shade();
    let mut skin = net.skin(tall);
    let body = skin.shape();
    let weights = SkinWeights {
        vertices: skin.holds.clone(),
    };
    rig.outline = Some(Outline::measure(&body, &weights));
    let serpent = animal.winds();
    rig.way = Some(crate::anim::way_of(
        &mut rig,
        if serpent {
            Manner::Serpent
        } else {
            build::manner(animal)
        },
        &body,
        &weights,
    ));
    let surface = Surface::measure(&body, &rig);
    let zones = weights.zone_map(&body, &rig);
    let painted = paint::paint(animal, scaly, &net, &shape, config.atlas.max(1));
    let kin: Vec<Option<Vec3>> = net
        .points
        .iter()
        .map(|own| matches!(own.part, Part::Body | Part::Leg).then_some(own.kin))
        .collect();
    let nets = Nets::of(&skin, &kin);
    let beast = Beast {
        points: &skin.points,
        normals: &skin.normals,
        tall,
        head: page.head[3] * tall,
        tone: shade::srgb(animal.coat.inks[0].into()),
        nets: Some(&nets),
    };
    let folded = folded(extras, animal);
    let others: Vec<Extra> = extras
        .iter()
        .filter(|extra| folded.is_none() || extra.kind != "wings")
        .cloned()
        .collect();
    if serpent {
        rig.tucks = wings::tucks(&rig, &loom.joints);
        // A leap's nose goes down as it falls, and over so long a back too far.
        rig.tucks.push(wings::level(loom.joints.spine[0]));
        rig.waves = wings::waves(&loom.joints);
    }
    let mut arms = PolyMesh::new();
    let mut worn = beast::grow(&others, &beast, &mut rig);
    if let Some(extra) = &folded
        && let Some(piece) = leather(extra)
    {
        let sizes = (tall, animal.young);
        let joins = (beast.tone, woven.flank);
        rig.tucks = wings::tucks(&rig, &loom.joints);
        (rig.folds, arms) = wings::grow(&piece, page, &shape, sizes, joins, &mut rig, &mut worn)?;
    }
    if let Some(wing) = wing.filter(|_| folded.is_none()) {
        let ink = |ink: Ink| shade::srgb(animal.coat.inks[ink as usize].into());
        let inks = dino::wing::Inks {
            ground: ink(Ink::Ground),
            dark: ink(Ink::Dark),
            light: ink(Ink::Light),
            warm: ink(Ink::Warm),
            claw: ink(Ink::Leather),
            flank: woven.flank,
        };
        rig.tucks = wings::tucks(&rig, &loom.joints);
        let sizes = (tall, animal.young);
        let flesh = (page, &shape, &loom.joints);
        (rig.folds, arms) = dino::wing::grow(wing, flesh, sizes, &inks, &mut rig, &mut worn)?;
    }
    rig.moving.extend_from_slice(&worn.moving);
    let (more, finish) = worn.drawn();
    let mut meshes = vec![AvatarMesh {
        kind: MeshKind::Skin,
        mesh: skin.drawn(),
    }];
    meshes.extend(more);
    meshes.extend(build::hair(extras, &beast, animal, &mut rig));
    // A tortoise bites with the edge of its jaw, a gecko's teeth are too small.
    let teeth = scaly.dino.map_or(0, |own| own.teeth);
    // And beside a beak as thin as a flying reptile's a tongue would hang out of it.
    let beside = if wing.is_some() {
        PolyMesh::new()
    } else if teeth > 0 {
        mouth::fanged(page, teeth, tall)
    } else if scaly.teeth.is_some() {
        mouth::mouth(page, animal.foot, tall)
    } else {
        mouth::toothless(page, animal.foot, tall)
    };
    let mut avatar = Avatar {
        rig,
        meshes,
        skin: painted,
        cloth: None,
        finish,
        budget: Budget::default(),
        far_hair: None,
        far_body: None,
        pelt: None,
        parts: Parts {
            body,
            weights,
            zones,
            unwrap: UvUnwrap::default(),
            surface,
            eyes: Some(eyes),
            beside: Some(beside),
        },
    };
    if animal.heads > 1 || animal.tails > 1 {
        build::several(&mut avatar, &mut skin, animal);
    }
    if !arms.is_empty() {
        avatar.meshes[0].mesh.append(&arms);
    }
    avatar.budget = avatar.measure();
    Some(avatar)
}

/// A pair of wings as a piece, if it is one of leather.
fn leather(extra: &Extra) -> Option<Piece<'_>> {
    Piece::of(extra, &WINGS).filter(|piece| wings::folds(piece.style.name))
}

/// The last pair of wings among `extras`, if it folds. In no colour of their own
/// they have the animal's: its back's on the bones and its fourth one between them.
fn folded(extras: &[Extra], animal: &Animal) -> Option<Extra> {
    let last = extras.iter().rev().find(|extra| extra.kind == "wings")?;
    leather(last)?;
    let mut own = last.clone();
    if own.colour.is_none() && own.tip.is_none() {
        let inks = animal.coat.inks.map(|ink| shade::srgb(ink.into()));
        own.colour = Some(inks[Ink::Dark as usize].to_array());
        own.tip = Some(inks[Ink::Warm as usize].to_array());
    }
    Some(own)
}
