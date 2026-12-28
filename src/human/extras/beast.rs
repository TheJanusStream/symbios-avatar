//! The same pieces on an animal: horns on a goat, wings on a horse.
//!
//! A maker asks a [`Body`] for places of a person: the crown, the brow, the
//! spine between the shoulder blades. Here every point of the animals' one hide
//! has the place on a person that it answers to, so the makers find their way
//! about an animal without knowing it is one.
//!
//! **To a piece for the back an animal is a person bent forward.** It is built on
//! the animal stood upright, its nose up and its back behind it, and laid down
//! with it afterwards: a wing that opened behind a person's shoulders opens over
//! an animal's withers, its feathers trail toward the tail, and it beats about
//! the line of the back.

use std::sync::OnceLock;

use glam::Vec3;

use super::seat::Body;
use super::{Grown, MAKERS, Piece};
use crate::animal::bones::CRANIUM;
use crate::animal::hide::{Hide, JAW, LIDS, NEUTRAL};
use crate::animal::{HeadFrame, Page};
use crate::extras::{Extra, MOST};
use crate::human::shape::Shaped;
use crate::human::template::{Corner, JOINTS, Lips, Place, Template};
use crate::mesh::VertexSkin;
use crate::rig::Rig;

/// The joints of the first neck's end and its head, which a place on a head is
/// held by.
const HEADED: [usize; 4] = [27, CRANIUM, 33, 36];

/// A person's joints the makers name, and the animal's that stand for them.
const CARRIERS: [(usize, usize); 3] = [
    (crate::human::HEAD, CRANIUM),
    // The upper chest, and the ring of the trunk between the blades.
    (7, 17),
    (0, 0),
];

/// What carries on an animal what `joint` carries on a person. Joints hung on
/// since are beyond all a person's makers name.
pub(crate) fn carrier(joint: usize) -> usize {
    CARRIERS
        .into_iter()
        .find_map(|(own, its)| (own == joint).then_some(its))
        .unwrap_or(joint)
}

/// A place of an animal on its feet, on the same animal stood upright.
pub(crate) fn raised(at: Vec3) -> Vec3 {
    Vec3::new(at.x, at.z, -at.y)
}

/// And back.
pub(crate) fn laid(at: Vec3) -> Vec3 {
    Vec3::new(at.x, -at.z, at.y)
}

/// A row of a table read between its rows, by its first number.
fn between<const N: usize>(rows: &[[f32; N]], at: f32) -> [f32; N] {
    let after = rows
        .iter()
        .position(|row| row[0] >= at)
        .unwrap_or(rows.len() - 1)
        .max(1);
    let (a, b) = (&rows[after - 1], &rows[after]);
    let share = ((at - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}

/// Along an animal's head from its back to its nose: where on the reference head
/// that is, how high its upper line lies there, and how wide it is to either
/// side. Between the ears is the crown, over the eyes the brow, and the whole
/// muzzle is no more than a nose.
const ALONG: [[f32; 4]; 6] = [
    [0.0, -0.080, 0.385, 0.066],
    [0.16, 0.020, 0.413, 0.072],
    [0.30, 0.060, 0.390, 0.066],
    [0.50, 0.112, 0.357, 0.052],
    [0.75, 0.128, 0.310, 0.028],
    [1.0, 0.141, 0.275, 0.014],
];
/// The height of the eyes and of the chin on the reference head.
const EYES: f32 = 0.303;
const CHIN: f32 = 0.193;

/// The place on the reference person's head that a place of the neutral
/// animal's answers to.
fn on_head(page: &Page, local: Vec3) -> Vec3 {
    let [_, ahead, top, wide] = between(&ALONG, local.z);
    let [_, middle, up, down, side, _] = page.skull_at(local.z);
    let eyes = page.eye[2];
    let high = if local.y > eyes {
        EYES + (local.y - eyes) / (middle + up - eyes).max(0.02) * (top - EYES)
    } else {
        EYES - (eyes - local.y) / (eyes - middle + down).max(0.02) * (EYES - CHIN)
    };
    Vec3::new(local.x / side * wide, high, ahead)
}

/// The same for the trunk: the withers are the nape's end, the root of the tail
/// the small of the back.
fn on_body(page: &Page, at: Vec3) -> Vec3 {
    let [_, top, ..] = page.trunk_at(at.z);
    Vec3::new(at.x * 1.05, 1.40 + at.z * 0.52, -0.080 + (top - at.y) * 0.4)
}

/// Whether a joint is one of its head's.
fn headed(joint: u16) -> bool {
    let joint = usize::from(joint);
    HEADED.contains(&joint) || (LIDS..=JAW).contains(&joint)
}

/// The animals' hide with a person's places.
fn template() -> &'static Template {
    static BEAST: OnceLock<Template> = OnceLock::new();
    BEAST.get_or_init(|| {
        let hide = Hide::get();
        let head = HeadFrame::of(&NEUTRAL);
        placed(|point| {
            let at = hide.points[point];
            let on: f32 = hide.holds[point]
                .iter()
                .filter(|own| headed(own.joint))
                .map(|own| own.weight)
                .sum();
            if on > 0.5 {
                (on_head(&NEUTRAL, head.local(at)), true)
            } else {
                (on_body(&NEUTRAL, at), false)
            }
        })
    })
}

/// The hide with its own places on the neutral animal, for what no person has.
fn own_template() -> &'static Template {
    static OWN: OnceLock<Template> = OnceLock::new();
    OWN.get_or_init(|| placed(|point| (Hide::get().points[point], false)))
}

/// The hide with a place for each of its points, and whether that is on a head.
fn placed(place: impl Fn(usize) -> (Vec3, bool)) -> Template {
    let hide = Hide::get();
    let places = (0..hide.points.len())
        .map(|point| {
            let (at, head) = place(point);
            Place {
                at,
                head,
                inside: hide.level[point] != 0.0,
                ..Place::default()
            }
        })
        .collect();
    net(places, &hide.holds, &hide.corners, &hide.triangles)
}

fn net(
    places: Vec<Place>,
    holds: &[VertexSkin],
    corners: &[crate::animal::hide::Corner],
    triangles: &[[u32; 3]],
) -> Template {
    Template {
        half: 0,
        image_of: Vec::new(),
        points: Vec::new(),
        skin: holds.to_vec(),
        turn: Vec::new(),
        places,
        corners: corners
            .iter()
            .map(|corner| Corner {
                point: corner.point,
                uv: corner.uv,
                island: 0,
            })
            .collect(),
        triangles: triangles.to_vec(),
        joints: [Vec3::ZERO; JOINTS],
        directions: Vec::new(),
        islands: Vec::new(),
        #[cfg(test)]
        marks: Vec::new(),
        teeth: Default::default(),
        lips: Lips::default(),
        globe: 0.0,
        swing: [0.0; 2],
    }
}

/// The skin of an animal that wears another net than the one hide, with a
/// person's places and with its own.
pub(crate) struct Nets {
    person: Template,
    own: Template,
}

impl Nets {
    /// `kin` is where on the neutral animal each point of the skin is, or nothing
    /// for one no piece may sit on.
    pub fn of(skin: &crate::animal::skin::Skin, kin: &[Option<Vec3>]) -> Self {
        let head = HeadFrame::of(&NEUTRAL);
        let all = |person: bool| {
            let places = kin.iter().zip(&skin.holds).map(|(kin, hold)| {
                let at = kin.unwrap_or(Vec3::ZERO);
                let on: f32 = hold
                    .iter()
                    .filter(|own| headed(own.joint))
                    .map(|own| own.weight)
                    .sum();
                let (at, head) = match (person, on > 0.5) {
                    (true, true) => (on_head(&NEUTRAL, head.local(at)), true),
                    (true, false) => (on_body(&NEUTRAL, at), false),
                    _ => (at, false),
                };
                Place {
                    at,
                    head,
                    inside: kin.is_none(),
                    ..Place::default()
                }
            });
            net(
                places.collect(),
                &skin.holds,
                &skin.corners,
                &skin.triangles,
            )
        };
        Self {
            person: all(true),
            own: all(false),
        }
    }
}

/// One animal its pieces are made for.
pub(crate) struct Beast<'a> {
    /// The points of its hide and the way the skin faces there.
    pub points: &'a [Vec3],
    pub normals: &'a [Vec3],
    /// Its height at the withers and its head's length, in metres.
    pub tall: f32,
    pub head: f32,
    /// What most of its coat is, in sRGB.
    pub tone: Vec3,
    /// The places of its skin, if it does not wear the one hide.
    pub nets: Option<&'a Nets>,
}

impl Beast<'_> {
    /// Its hide alone.
    pub fn hide(&self) -> Shaped {
        let count = match self.nets {
            Some(nets) => nets.own.places.len(),
            None => Hide::get().points.len(),
        };
        Shaped {
            points: self.points[..count].to_vec(),
            normals: self.normals[..count].to_vec(),
            joints: [Vec3::ZERO; JOINTS],
            globe: 0.0,
        }
    }

    /// Its hide as a body whose places are the neutral animal's.
    pub fn body<'a>(&'a self, hide: &'a Shaped, rig: &'a mut Rig) -> Body<'a> {
        let sizes = [self.tall, self.head / 0.25];
        let places = match self.nets {
            Some(nets) => &nets.own,
            None => own_template(),
        };
        Body::beast(hide, places, rig, sizes, self.tone, false)
    }
}

/// Builds everything an animal wears of what a person can wear too.
pub(crate) fn grow(extras: &[Extra], beast: &Beast, rig: &mut Rig) -> Grown {
    let own = beast.hide();
    let upright = Shaped {
        points: own.points.iter().copied().map(raised).collect(),
        normals: own.normals.iter().copied().map(raised).collect(),
        ..own.clone()
    };
    let mut grown = Grown {
        beast: true,
        ..Grown::default()
    };
    for extra in extras.iter().take(MOST) {
        let Some(maker) = MAKERS.iter().find(|maker| maker.kind.name == extra.kind) else {
            continue;
        };
        if !maker.kind.fits_animals() {
            continue;
        }
        let Some(piece) = Piece::of(extra, &maker.kind) else {
            continue;
        };
        let stood = maker.kind.group == "Back";
        // A maker's sizes are a person's of 1.75 m with a head of 22 cm.
        let sizes = [beast.tall, beast.head / 0.25];
        let from = grown.marks();
        let mut body = Body::beast(
            if stood { &upright } else { &own },
            match beast.nets {
                Some(nets) => &nets.person,
                None => template(),
            },
            rig,
            sizes,
            beast.tone,
            stood,
        );
        (maker.grow)(&piece, &mut body, &mut grown);
        if stood {
            grown.lay_down(from);
        }
    }
    grown
}
