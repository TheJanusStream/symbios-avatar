//! Animals with their bones outside: insects, spiders, scorpions.
//!
//! Nothing of a beast's hide is of use for these: they are hard pieces that hinge
//! on each other. So each piece is woven whole and held by one joint, and only what
//! is soft, a wing or a caterpillar of a hind part, bends between two. What they
//! share with every other animal is how they are handed over: one [`Avatar`] with a
//! rig, one skin on one sheet, and a way to go of their own
//! ([`crate::anim::crawl`]).

mod bent;
mod body;
mod bones;
pub(super) mod coat;
pub mod coats;
mod goes;
mod hair;
pub mod kinds;
mod net;
pub mod page;
mod paint;
mod shape;
pub mod species;
#[cfg(test)]
mod tests;
mod wing;
mod worn;

use glam::{Vec2, Vec3};

pub use bones::ANATOMY;
pub use net::Piece;
pub use page::Page;

use super::Animal;
use crate::avatar::{Avatar, AvatarConfig, AvatarMesh, Budget, MeshKind, Parts};
use crate::human::extras::Grown;
use crate::rig::skin::SkinWeights;
use crate::rig::{Outline, Surface};
use crate::skeleton::Skeleton;
use crate::uv::UvUnwrap;

/// What its skin is like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shell {
    /// How rough its plates are: a polished beetle's hardly.
    pub rough: f32,
    /// How many rings its hind part has.
    pub rings: f32,
    /// How many ribs run along each of its cases.
    pub ribs: f32,
    /// How large the pits in its plates are, or nought for none.
    pub pits: f32,
    /// How long its hair is, against its height: on the hind part, the middle, the
    /// head and the legs.
    pub hair: [f32; 4],
    /// The colour of the wings light passes through, and of the veins in them, in
    /// sRGB.
    pub gauze: [[f32; 3]; 2],
    /// Whether a dark spot stands in each of its eyes.
    pub pupils: bool,
}

impl Shell {
    /// How long the hair of a piece is.
    fn hair_of(&self, piece: Piece) -> f32 {
        match piece {
            Piece::Hind => self.hair[0],
            Piece::Chest => self.hair[1],
            Piece::Head => self.hair[2],
            Piece::Leg(_) | Piece::Arm => self.hair[3],
            _ => 0.0,
        }
    }

    /// Whether it has any.
    #[must_use]
    pub fn is_furred(&self) -> bool {
        self.hair.iter().any(|own| *own > 0.0)
    }
}

/// What a species of them is beside its height and its coats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bug {
    /// Its measures.
    pub page: Page,
    /// What its skin is like.
    pub shell: Shell,
}

/// What the sliders of an animal ([`Traits`](super::Traits)) are called on an insect or
/// a spider where they mean another part of it than a beast's. `None` where the slider
/// does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    /// What `neck` lengthens: its wings, or the waist of one without.
    pub neck: &'static str,
    /// What `muzzle` lengthens: what it bites, grasps or butts with.
    pub muzzle: Option<&'static str>,
    /// What `ears` lengthens: its feelers.
    pub ears: Option<&'static str>,
    /// What `tail` makes larger: its hind part.
    pub tail: &'static str,
    /// What `fur` lengthens: its hair.
    pub fur: Option<&'static str>,
}

impl Bug {
    /// What its sliders are called.
    #[must_use]
    pub fn words(&self) -> Words {
        let page = &self.page;
        let grasps = matches!(&page.arm, Some(arm) if matches!(arm.hand, page::Hand::Pincer(_)));
        let muzzle = if grasps {
            Some("pincers")
        } else if !page.horns.is_empty() {
            Some("horns")
        } else if page.jaw.is_some() {
            Some(if page.head.is_some() { "jaws" } else { "fangs" })
        } else {
            None
        };
        Words {
            neck: if page.wings.is_empty() {
                "waist"
            } else {
                "wings"
            },
            muzzle,
            ears: page.feeler.as_ref().map(|_| "feelers"),
            tail: "hind part",
            fur: self.shell.is_furred().then_some("fur"),
        }
    }

    /// How many beats a second it flies at, or `None` for one that does not fly.
    pub(crate) fn beats(&self) -> Option<f32> {
        goes::beats(&self.page)
    }

    /// Whether it flies on wings that are painted, which most of its sheet is for.
    fn is_dusted(&self) -> bool {
        self.page
            .wings
            .iter()
            .any(|own| !own.clear && matches!(own.cut, page::Cut::Butterfly | page::Cut::Moth))
    }

    /// How long a piece is and how far it is round half of it, for what is painted
    /// on it at its own size.
    fn measure(&self, piece: Piece) -> Vec2 {
        let page = &self.page;
        let lobe = |own: &page::Lobe| {
            let [up, down, wide] = own.reach(0.5);
            Vec2::new(
                own.long(),
                std::f32::consts::PI * (0.25 * (up + down) + 0.5 * wide),
            )
        };
        let limb = |own: &page::Leg| {
            let at = own.at.map(Vec3::from);
            let long: f32 = at.windows(2).map(|own| own[0].distance(own[1])).sum();
            Vec2::new(long, std::f32::consts::PI * own.thick[3])
        };
        let line = |at: &[Vec3], thick: f32| {
            let long: f32 = at.windows(2).map(|own| own[0].distance(own[1])).sum();
            Vec2::new(long, std::f32::consts::PI * thick)
        };
        let level = |own: [f32; 2]| Vec3::new(0.0, own[0], own[1]);
        let none = Vec2::splat(0.1);
        match piece {
            Piece::Hind => lobe(&page.hind),
            Piece::Chest => lobe(&page.chest),
            Piece::Head => page.head.as_ref().map_or(none, lobe),
            Piece::Cases => page
                .cases
                .as_ref()
                .map_or(none, |own| lobe(&own.lobe) * Vec2::new(1.0, own.edge)),
            Piece::Leg(k) => limb(&page.legs[usize::from(k)]),
            Piece::Arm => page.arm.as_ref().map_or(none, |own| limb(&own.leg)),
            Piece::Feeler => page
                .feeler
                .as_ref()
                .map_or(none, |own| line(&own.at.map(Vec3::from), own.thick[0])),
            Piece::Jaw => page
                .jaw
                .as_ref()
                .map_or(none, |own| line(&own.at.map(Vec3::from), own.thick[0])),
            Piece::Horn => page
                .horns
                .get(0)
                .map_or(none, |own| line(&own.at.map(level), own.thick[0])),
            Piece::Tail => page
                .tail
                .as_ref()
                .map_or(none, |own| line(&own.at.map(level), own.thick[0])),
            Piece::Upper(k) | Piece::Lower(k) => {
                page.wings.get(usize::from(k)).map_or(none, |own| {
                    Vec2::new(own.size[0], own.size[0] * own.size[1] * 0.7)
                })
            }
        }
    }

    /// How many veins a wing has, or nought for what is none.
    fn veins(&self, piece: Piece) -> f32 {
        match piece {
            Piece::Upper(k) | Piece::Lower(k) => self
                .page
                .wings
                .get(usize::from(k))
                .map_or(0.0, |own| wing::Sail::of(own).veins() as f32),
            _ => 0.0,
        }
    }
}

/// How high the back of a page stands: what a species' height counts to. No wing,
/// horn, feeler or tail over the back is any of it.
fn top(page: &Page) -> f32 {
    let lobes = [Some(&page.hind), Some(&page.chest), page.head.as_ref()];
    let cases = page.cases.as_ref().map(|own| &own.lobe);
    lobes
        .into_iter()
        .chain([cases])
        .flatten()
        .flat_map(|own| (0..=12).map(move |k| own.at(k as f32 / 12.0, 0.0, 0.0).y))
        .fold(0.01, f32::max)
}

/// The place in the middle of its head and how large that is, for a picture.
#[must_use]
pub fn face(animal: &Animal) -> Option<(Vec3, f32)> {
    let page = animal.bug?.page;
    let long = animal.tall / top(&page);
    let own = page.head.unwrap_or(page.chest);
    let t = if page.head.is_some() { 0.6 } else { 0.85 };
    let [up, _, wide] = own.reach(0.5);
    Some((own.middle(t) * long, (up + wide) * 1.6 * long))
}

/// The bones of one.
pub(super) fn skeleton(animal: &Animal, bug: &Bug) -> Skeleton {
    bones::skeleton(&bug.page, animal.tall / top(&bug.page))
}

/// What it goes on, without the body round it.
pub(crate) fn crawl(animal: &Animal) -> Option<crate::anim::crawl::Crawl> {
    let page = &animal.bug.as_ref()?.page;
    let long = animal.tall / top(page);
    let (rig, joints) = bones::rig(page, long)?;
    Some(goes::crawl(&rig, page, &joints, long))
}

/// Builds one.
pub(super) fn stand(animal: &Animal, bug: &Bug, config: &AvatarConfig) -> Option<Avatar> {
    let page = &bug.page;
    let long = animal.tall / top(page);
    let (mut rig, joints) = bones::rig(page, long)?;
    rig.crawl = Some(goes::crawl(&rig, page, &joints, long));
    let mut net = net::Net::default();
    body::weave(&mut net, page, &joints, bug.is_dusted());
    let sheet = paint::paint(animal, bug, &net, config.atlas.max(1));
    let strands = hair::laid(bug, &net);
    net.mirror(&joints.across);
    net.shade();
    let pelt = hair::grow(&mut net, &strands, long);

    let body = net.shape(long);
    let weights = SkinWeights {
        vertices: net.points.iter().map(|own| own.hold).collect(),
    };
    rig.outline = Some(Outline::measure(&body, &weights));
    let surface = Surface::measure(&body, &rig);
    let zones = weights.zone_map(&body, &rig);
    let colours = animal.iris.map(Vec3::from);
    let mut worn = Grown::default();
    body::gauze(
        page,
        &joints,
        bug.shell.gauze.map(Vec3::from),
        long,
        &mut worn,
    );
    let (more, finish) = worn.drawn();
    let mut meshes = vec![AvatarMesh {
        kind: MeshKind::Skin,
        mesh: net.drawn(long),
    }];
    meshes.extend(more);
    let eyes = body::eyes(page, colours, bug.shell.pupils, joints.head, long);
    let mut avatar = Avatar {
        rig,
        meshes,
        skin: sheet,
        cloth: None,
        finish,
        budget: Budget::default(),
        far_hair: None,
        far_body: None,
        pelt,
        parts: Parts {
            body,
            weights,
            zones,
            unwrap: UvUnwrap::default(),
            surface,
            eyes: None,
            beside: Some(eyes),
        },
    };
    avatar.budget = avatar.measure();
    Some(avatar)
}
