//! The dinosaurs, and the flying reptiles that lived beside them.
//!
//! Their skin is the woven one of every animal with scales (`scaled/body.rs`) and
//! their measures are a page like everybody's. What no lizard has is here: horns
//! and a bony frill, a beak, plates in two rows, spikes and a club at the tail.
//! Each is woven into the skin's own net and painted on its sheet, so it costs no
//! further material, and each goes with the bone it stands on.

mod beak;
mod club;
pub mod coats;
pub(super) mod hand;
mod horn;
pub mod pages;
mod plates;
pub(super) mod plumes;
mod sail;
mod scutes;
mod shield;
pub(super) mod skin;
pub mod species;
pub(super) mod wing;

use glam::Vec3;

use super::super::coat::{Coat, Place};
use super::super::form::{self, Form, Join};
use super::super::page::{Page, SKULL};
use super::super::sculpt::HeadFrame;
use super::body::Woven;
use super::coat::Patch;
use super::crest::Teeth;
use super::net::Net;
use super::shape::Shape;
use crate::det::Rot;

pub use beak::Beak;
pub use hand::Hand;
pub use horn::{Horn, Root};
pub use plates::Plates;
pub use plumes::Plumes;
pub use sail::Sail;
pub use scutes::Scutes;
pub use shield::Shield;
pub use wing::Wing;

/// What a dinosaur has besides what every animal with scales can have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dino {
    /// Its horns, its spikes and the knobs of its armour, one by one.
    pub horns: &'static [Horn],
    /// The bony frill over its neck.
    pub shield: Option<Shield>,
    /// Plates that stand on its back.
    pub plates: &'static [Plates],
    /// The sail on its back.
    pub sail: Option<Sail>,
    /// The rows of its armour.
    pub scutes: &'static [Scutes],
    /// Its beak.
    pub beak: Option<Beak>,
    /// How many teeth a side has in each jaw, behind the lips: they show when the
    /// mouth opens. None for one whose teeth nobody sees.
    pub teeth: u8,
    /// Its hands. One that has them walks on its hind legs and carries its arms.
    pub hands: Option<Hand>,
    /// Its wings, which are its arms: one that has them flies, and walks on its hind
    /// legs.
    pub wing: Option<Wing>,
    /// How long the claw is that it holds off the ground on its inner toe, in withers'
    /// heights.
    pub sickle: f32,
    /// Its feathers, in a coat that has any.
    pub plumes: Option<Plumes>,
    /// How long the club at its tail's end is, in withers' heights.
    pub club: f32,
    /// Masses of bone or muscle a page has no number for.
    pub lumps: &'static [Lump],
    /// How much larger a hatchling's head and its eyes are. Every other animal's
    /// are the same: a head that is a third of the animal grown up would be all of
    /// it, and eyes as small as a giant's would stay small.
    pub childish: [f32; 2],
    /// How much higher a hatchling carries its head, in withers' heights.
    pub looks_up: f32,
}

impl Dino {
    /// One with none of it.
    pub const PLAIN: Self = Self {
        horns: &[],
        shield: None,
        plates: &[],
        sail: None,
        scutes: &[],
        beak: None,
        teeth: 0,
        hands: None,
        wing: None,
        sickle: 0.0,
        plumes: None,
        club: 0.0,
        lumps: &[],
        childish: [1.45, 1.7],
        looks_up: 0.12,
    };

    /// The same on an animal of so many heads: beside another one a frill is narrower,
    /// or the two would stand in each other.
    pub(super) fn shared(&self, heads: u8) -> Self {
        let mut own = *self;
        if let Some(shield) = own.shield.as_mut().filter(|_| heads > 1) {
            shield.wide *= 0.66;
            shield.round *= 0.80;
        }
        own
    }
}

/// The teeth that show past closed lips in a coat that has them bared: science has
/// lips over them, and films do not.
pub(super) const BARED: Teeth = Teeth {
    many: [10, 0],
    long: 0.060,
};

/// Whether a coat bares them.
pub(super) fn bares(coat: &Coat) -> bool {
    coat.strokes
        .iter()
        .any(|stroke| stroke.place == Place::Scaly(Patch::Bared))
}

/// A round mass under the skin, on both sides if it is off the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lump {
    /// Whether it stands on the head, at a place as `on_head` reads it and with
    /// radii in shares of the head, or on the trunk, in withers' heights: across, up,
    /// and toward the nose from the point of the shoulder.
    pub head: bool,
    /// Its middle.
    pub at: [f32; 3],
    /// Its radii, along the same ways.
    pub size: [f32; 3],
    /// How far its nose dips, in degrees.
    pub dips: f32,
    /// How softly it runs into the rest, in the same measure.
    pub soft: f32,
}

/// What youth does to a page here beyond what it does to every animal's: a short
/// round trunk, and the head carried up to look at one.
pub(in super::super) fn childlike(page: &mut Page, own: &Dino, young: f32) {
    let up = own.looks_up * young;
    for (i, row) in page.neck.iter_mut().enumerate() {
        row[0] += up * i as f32 / 4.0;
    }
    page.head[0] += up;
    page.head[2] *= 1.0 - 0.55 * young;
    // Eyes that grow so much sit deeper, or they would stand out like a frog's.
    page.eye[1] += 0.28 * young;
}

/// How far over the ground a dinosaur carries the lowest of its head, in withers'
/// heights.
const NOSE_UP: f32 = 0.13;

/// Carries the head of a dinosaur clear of the ground, however short its legs and
/// large its head are drawn: one that grazes has its beak near the grass already.
pub(in super::super) fn head_up(page: &mut Page) {
    let head = HeadFrame::of(page);
    let low = page
        .skull
        .iter()
        .map(|row| head.at(0.0, row[1] - row[3], row[0]).y)
        .fold(f32::MAX, f32::min);
    let up = (NOSE_UP - low).max(0.0);
    for (i, row) in page.neck.iter_mut().enumerate() {
        row[0] += up * i as f32 / 4.0;
    }
    page.head[0] += up;
}

/// A place of the head that stays where it belongs however the sliders draw the
/// skull: across in half widths of the skull there, up in its reach up or down from
/// its middle, and along it from the back (nought) by the eye (one) to the nose
/// (two).
fn on_head(page: &Page, head: &HeadFrame, [across, up, along]: [f32; 3]) -> Vec3 {
    let (eye, tip) = (page.eye[0], page.skull[SKULL - 1][0]);
    let along = if along < 1.0 {
        eye * along
    } else {
        eye + (tip - eye) * (along - 1.0)
    };
    let [_, middle, above, below, wide, _] = page.skull_at(along);
    let up = middle + up * if up > 0.0 { above } else { below };
    head.at(across * wide, up, along)
}

/// Puts the masses into the flesh the skin is drawn onto.
pub(super) fn masses(form: &mut Form, page: &Page, own: &Dino) {
    let head = HeadFrame::of(page);
    // The page has been moved to stand over its feet, and the shoulder with it.
    let from = page.fore[1][1];
    for lump in own.lumps {
        let [x, y, z] = lump.at;
        let [a, b, c] = lump.size;
        let dips = Rot::x(lump.dips.to_radians());
        let (at, by, turn) = if lump.head {
            (
                on_head(page, &head, lump.at),
                head.long(),
                head.lying(0.0) * dips,
            )
        } else {
            (Vec3::new(x, y, z + from), 1.0, dips)
        };
        let shape = form::Shape::Ball {
            at,
            radii: Vec3::new(a, b, c) * by,
            turn,
        };
        form.lay(shape, lump.soft * by, Join::Add, x == 0.0);
    }
}

/// Puts everything else on the left half of a woven skin.
pub(super) fn grow(
    net: &mut Net,
    woven: &Woven,
    page: &Page,
    shape: &Shape,
    own: &Dino,
    young: f32,
) {
    let head = shape.head;
    let young = young.clamp(0.0, 1.0);
    for plates in own.plates {
        plates::weave(net, woven, plates, 1.0 - 0.45 * young);
    }
    for (row, scutes) in own.scutes.iter().enumerate() {
        scutes::weave(net, woven, scutes, 1.0 - 0.25 * young, row);
    }
    if let Some(sail) = &own.sail {
        sail::weave(net, woven, sail, 1.0 - 0.45 * young);
    }
    if own.club > 0.0 {
        club::weave(net, woven, own.club * (1.0 - 0.35 * young));
    }
    if let Some(shield) = &own.shield {
        shield::weave(net, shield, page, &head, young);
    }
    for (k, horn) in own.horns.iter().enumerate() {
        horn::weave(net, woven, horn, (page, shape), young, k);
    }
    if let Some(beak) = &own.beak {
        beak::weave(net, page, beak, shape);
    }
}
