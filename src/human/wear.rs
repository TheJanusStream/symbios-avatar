//! Dressing a person: the garments of the wardrobe hung on their own skin,
//! cut to the length asked for, and painted in the record's colours.
//!
//! A cloth point is where a few points of the skin hold it, plus an offset, so
//! whatever makes the body makes the clothes. Nothing is searched here. What
//! an outer layer hides is not drawn, of the skin and of the layers below it:
//! nothing can poke through that is not there.

use std::borrow::Cow;

use glam::{Vec2, Vec3};
use symbios_texture::generator::TextureMap;

use self::kind::Goes;
use super::shape::Shaped;
use super::template::{MIRROR, Template};
use super::wardrobe::{Garment, HELD, Hem, Wardrobe};
use crate::dress::{NONE, OVERS, OutfitParams, SHOES, TOPS, TROUSERS};
use crate::mesh::{PolyMesh, VertexSkin};
use crate::rig::Rig;
use crate::rig::skin::{Influence, MAX_INFLUENCES};

mod cut;
mod free;
mod kind;
mod over;
mod paint;
#[cfg(test)]
mod tests;

/// What a person wears, ready to be drawn.
pub(crate) struct Worn {
    pub mesh: PolyMesh,
    pub cloth: TextureMap,
    /// The points of the skin nobody sees.
    pub hidden: Vec<bool>,
    /// How far off every point of the skin the outermost cloth lies, in metres.
    pub over: Vec<f32>,
    /// What of it hangs free, for [`Self::hang`].
    free: free::Free,
}

impl Worn {
    /// Gives the cloth that hangs free joints of its own.
    pub fn hang(&mut self, rig: &mut Rig, shaped: &Shaped) {
        let hung = self.free.hang(rig, &mut self.mesh, shaped);
        debug_assert!(hung.is_some());
    }
}

/// One garment on its way onto the body.
struct Layer<'a> {
    garment: &'a Garment,
    slot: Slot,
    half: cut::Half,
    /// The points of the skin it hides, of the left half.
    hides: Vec<bool>,
}

/// The four places a garment is worn in, in the order they are painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Top,
    Over,
    Trousers,
    Shoes,
}

/// The garments an outfit asks for, and how far each runs.
fn picked(outfit: &OutfitParams) -> Vec<(Slot, &'static Garment, Option<f32>)> {
    let wardrobe = Wardrobe::get();
    let alone = kind::of(outfit.top.worn(&TOPS)).goes == Goes::Alone;
    [
        (Slot::Top, &outfit.top, &TOPS[..]),
        (Slot::Over, &outfit.over, &OVERS[..]),
        (Slot::Trousers, &outfit.trousers, &TROUSERS[..]),
        (Slot::Shoes, &outfit.shoes, &SHOES[..]),
    ]
    .into_iter()
    .filter_map(|(slot, worn, styles)| {
        let style = worn.worn(styles);
        // Nothing is worn under a dress.
        if style == NONE || (alone && slot == Slot::Trousers) {
            return None;
        }
        let garment = wardrobe.garment(style)?;
        Some((slot, garment, end(garment, worn.length)))
    })
    .collect()
}

/// Where along the limb a length ends a garment, if it is shorter than it was
/// sculpted.
fn end(garment: &Garment, length: f32) -> Option<f32> {
    // Its own end is as it was sewn.
    if length > 0.985 {
        return None;
    }
    let full = garment
        .points
        .iter()
        .filter_map(|p| p.along)
        .fold(f32::MIN, f32::max);
    let least = kind::of(garment.name).least;
    let end = match garment.hem {
        Hem::None => return None,
        // What hangs free ends between its shortest cut and its own hem.
        Hem::Legs if garment.free => least + (full - least) * length,
        _ => length.max(least),
    };
    (end < full - 0.03).then_some(end)
}

/// Whether an outfit's top is cut so low or so bare that the painted vest
/// under it would show.
pub(crate) fn bares_neck(outfit: &OutfitParams) -> bool {
    matches!(outfit.top.worn(&TOPS), "tank" | "dress" | "tunic" | "top")
}

/// The least height, in metres, somebody is dressed at. What keeps two layers
/// apart is measured in metres, and on a doll it would stand off like a
/// balloon: whoever is smaller is dressed at this height, and the clothes are
/// shrunk to them.
const SMALL: f32 = 1.2;

/// A person at the size they are dressed at, and how much larger that is.
fn at_size(shaped: &Shaped) -> (Cow<'_, Shaped>, f32) {
    let (low, high) = shaped
        .points
        .iter()
        .fold((f32::MAX, f32::MIN), |(low, high), at| {
            (low.min(at.y), high.max(at.y))
        });
    let up = SMALL / (high - low).max(0.01);
    if up <= 1.0 {
        return (Cow::Borrowed(shaped), 1.0);
    }
    let mut large = shaped.clone();
    large.globe *= up;
    for at in large.points.iter_mut().chain(&mut large.joints) {
        *at *= up;
    }
    (Cow::Owned(large), up)
}

/// How far the shoes of an outfit raise the person in them, in metres.
pub(crate) fn lift(outfit: &OutfitParams, shaped: &Shaped) -> f32 {
    let (shaped, up) = at_size(shaped);
    let lift = picked(outfit)
        .into_iter()
        .filter(|(slot, ..)| *slot == Slot::Shoes)
        .map(|(_, garment, _)| {
            let points = cut::hang(garment, &shaped);
            -points.iter().fold(0.0f32, |low, p| low.min(p.y))
        })
        .fold(0.0, f32::max);
    lift / up
}

/// How far off the skin cloth is lifted that would let it show, and a coat off
/// a skirt, which folds under it with every step, in metres.
const OFF: f32 = 0.0025;
const FOLDED: f32 = 0.038;

/// Dresses a person. `None` when the outfit is empty.
pub(crate) fn dress(outfit: &OutfitParams, shaped: &Shaped, atlas: u32) -> Option<Worn> {
    let (large, up) = at_size(shaped);
    let mut worn = dressed(outfit, &large, atlas)?;
    if up > 1.0 {
        worn.mesh.positions.iter_mut().for_each(|at| *at /= up);
        worn.over.iter_mut().for_each(|off| *off /= up);
        worn.free.shrink(1.0 / up);
    }
    Some(worn)
}

/// Dresses a person of the size they are.
fn dressed(outfit: &OutfitParams, shaped: &Shaped, atlas: u32) -> Option<Worn> {
    let template = Template::get();
    let wardrobe = Wardrobe::get();
    let mut layers: Vec<Layer> = picked(outfit)
        .into_iter()
        .map(|(slot, garment, end)| Layer {
            garment,
            slot,
            half: cut::Half::of(garment, shaped, template, end),
            hides: hides(garment, wardrobe, end),
        })
        .collect();
    if layers.is_empty() {
        return None;
    }
    cuffs(&mut layers, wardrobe);
    waistband(&mut layers);
    hems(&mut layers);
    // Behind, under a coat, nobody sees the hem of a shirt, and a seat that
    // sits would push it through.
    let ring = |layer: &Layer| layer.garment.free && layer.garment.name != "cloak";
    if layers.iter().any(|on| on.slot == Slot::Over && ring(on)) {
        let hip = shaped.joints[free::LEGS[0][0]];
        for layer in layers
            .iter_mut()
            .filter(|on| on.slot == Slot::Top && !on.garment.free)
        {
            for point in &mut layer.half.points {
                point.lost |= point.at.y < hip.y + 0.08 && point.at.z < hip.z - 0.02;
            }
        }
    }
    let mut hidden = vec![false; template.half];
    for layer in &layers {
        for (all, own) in hidden.iter_mut().zip(&layer.hides) {
            *all |= own;
        }
    }
    let shown = shown(template, shaped, &hidden);
    for layer in &mut layers {
        layer.half.clear(&shown, 0.014, OFF);
    }
    let images: Vec<bool> = template
        .image_of
        .iter()
        .map(|&of| hidden[of as usize])
        .collect();
    hidden.extend(images);

    // What an outer layer hides of the ones below it.
    for below in 0..layers.len() {
        let over: Vec<usize> = (0..layers.len())
            .filter(|&at| at != below && covers(&layers[at], &layers[below]))
            .collect();
        if over.is_empty() {
            continue;
        }
        let gone: Vec<bool> = layers[below]
            .half
            .points
            .iter()
            .map(|point| {
                point.lost
                    || over.iter().any(|&at| {
                        point.hold.iter().all(|&(to, share)| {
                            share < 0.04 || layers[at].hides[template.left(usize::from(to))]
                        })
                    })
            })
            .collect();
        // Trousers go with the legs in them, whatever is worn over them, and
        // what swings goes as it does by itself.
        let swings = layers[below].garment.free;
        let moves = layers[below].slot == Slot::Top && !swings;
        let mut half = std::mem::take(&mut layers[below].half);
        // A sneaker keeps its shape whatever falls over it.
        if kind::of(layers[below].garment.name).goes != Goes::Stiff {
            for &at in &over {
                // A cloak hangs from the shoulders.
                let moves = moves && layers[at].garment.name != "cloak";
                half.press(&layers[at].half, &gone, moves);
            }
            // Pressed flat, a neckline would sink into the skin beside it.
            half.clear(&shown, 0.014, OFF);
        }
        let walls: Vec<&cut::Half> = over.iter().map(|&at| &layers[at].half).collect();
        half.drop_hidden(&gone, &walls);
        layers[below].half = half;
        // A coat lies on the skirt it is worn over, however wide that is, and
        // a waistband on what is tucked into it.
        // Over a shirt it only has to miss the few points that would show.
        let tucked = kind::of(layers[below].garment.name).goes == Goes::Tucked;
        let shirt = layers[below].slot == Slot::Top && !swings;
        if swings || tucked || shirt {
            let inner = layers[below].half.outside();
            for at in over {
                let (deep, off) = if swings && layers[at].garment.free {
                    (0.050, FOLDED)
                } else if tucked && layers[at].slot == Slot::Trousers {
                    (0.050, OFF)
                } else if shirt && layers[at].slot == Slot::Over {
                    (0.012, OFF)
                } else {
                    continue;
                };
                layers[at].half.clear(&inner, deep, off);
            }
        }
    }

    // What is left of that hem goes as the skirt or the coat does.
    if layers.iter().any(ring) {
        for layer in &mut layers {
            if layer.slot == Slot::Top && !layer.garment.free {
                layer.half.hang_free(shaped);
            }
        }
    }

    // Cloth that is longer than the leg lies on the floor, not in it.
    let floor = layers
        .iter()
        .filter(|layer| layer.slot == Slot::Shoes)
        .flat_map(|layer| &layer.half.points)
        .fold(0.0f32, |low, point| low.min(point.at.y));
    for layer in layers.iter_mut().filter(|layer| layer.slot != Slot::Shoes) {
        layer.half.rest_on(floor);
    }

    let slots: Vec<paint::Paint> = layers
        .iter()
        .map(|layer| {
            let worn = match layer.slot {
                Slot::Top => &outfit.top,
                Slot::Over => &outfit.over,
                Slot::Trousers => &outfit.trousers,
                Slot::Shoes => &outfit.shoes,
            };
            paint::Paint::of(layer.garment, layer.slot, worn)
        })
        .collect();
    let mut mesh = PolyMesh::default();
    let mut over = over::Over::of(shaped, template);
    let mut linings = Vec::new();
    for (layer, paint) in layers.iter().zip(&slots) {
        let part = layer.half.whole(&|at| paint.place(at));
        over.lay(&part, layer.garment.free, layer.garment.name == "cloak");
        mesh.append(&part);
        if ring(layer)
            && let Some(&on) = part.uvs.get(part.uvs.len() / 2)
            && let Some(lining) = free::lining(layer, on, shaped)
        {
            linings.push(lining);
        }
    }
    mesh.paint(Vec3::ONE);
    for mut lining in linings {
        // Nothing much shines up there.
        lining.paint(Vec3::splat(0.10));
        mesh.append(&lining);
    }
    Some(Worn {
        over: over.done(),
        free: free::Free::of(&layers, shaped),
        mesh,
        cloth: paint::atlas(&slots, atlas),
        hidden,
    })
}

/// Places on the skin of the left half that is drawn near where cloth begins,
/// and which way is out there.
fn shown(template: &Template, shaped: &Shaped, hidden: &[bool]) -> Vec<(Vec3, Vec3)> {
    /// So many triangles past what the cloth hides, the cloth is over.
    const RINGS: usize = 3;
    let faces: Vec<[usize; 3]> = template
        .triangles
        .iter()
        .map(|t| t.map(|k| template.corners[k as usize].point as usize))
        .filter(|own| own.iter().all(|&k| k < template.half))
        .collect();
    let mut near = hidden.to_vec();
    for _ in 0..RINGS {
        let old = near.clone();
        for own in &faces {
            if own.iter().any(|&k| old[k]) {
                own.iter().for_each(|&k| near[k] = true);
            }
        }
    }
    let mut out = Vec::new();
    for own in faces {
        if !own.iter().all(|&k| near[k]) || own.iter().all(|&k| hidden[k]) {
            continue;
        }
        let [a, b, c] = own.map(|k| (shaped.points[k], shaped.normals[k]));
        let mid = |x: (Vec3, Vec3), y: (Vec3, Vec3)| ((x.0 + y.0) * 0.5, x.1 + y.1);
        let middle = ((a.0 + b.0 + c.0) / 3.0, a.1 + b.1 + c.1);
        out.extend(
            [a, b, c, mid(a, b), mid(b, c), mid(c, a), middle]
                .map(|(at, way)| (at, way.normalize_or_zero())),
        );
    }
    out
}

/// Whether one layer is worn over another where both lie.
fn covers(outer: &Layer, inner: &Layer) -> bool {
    let [over, under] = [outer, inner].map(|layer| kind::of(layer.garment.name).goes);
    match (outer.slot, inner.slot) {
        (Slot::Over, _) => true,
        // A tucked top goes into the waistband, a loose one over it.
        (Slot::Top, Slot::Trousers) => over != Goes::Tucked,
        (Slot::Trousers, Slot::Top) => under == Goes::Tucked,
        // Slim legs go into boots; every other leg falls over the shoe.
        (Slot::Shoes, Slot::Trousers) => over == Goes::Boot && under == Goes::Slim,
        (Slot::Trousers, Slot::Shoes) => !(over == Goes::Slim && under == Goes::Boot),
        (Slot::Top, Slot::Shoes) => true,
        _ => false,
    }
}

/// Lets a top end inside what is worn over it: its hem under a closed one,
/// and a sleeve the longer sleeve worn over it: a hand's breadth
/// up from that one's cuff nobody sees it, and at the cuff itself the two
/// would come through each other and through the hand.
fn cuffs(layers: &mut [Layer], wardrobe: &Wardrobe) {
    /// How far inside, as a share of the arm.
    const INSIDE: f32 = 0.15;
    /// How far a hem may hang below another and still be hidden, and how far
    /// up inside it the hidden cloth ends, in metres.
    const PEEP: f32 = 0.11;
    const INSIDE_HEM: f32 = 0.09;
    let down = |point: &cut::Point| -> Option<f32> {
        let template = Template::get();
        let (sum, share) = point
            .hold
            .iter()
            .filter_map(|&(to, share)| {
                wardrobe.along[0][template.left(usize::from(to))].map(|at| (at * share, share))
            })
            .fold((0.0, 0.0), |(a, b), (c, d)| (a + c, b + d));
        (share > 0.5).then(|| sum / share)
    };
    let longest = |layer: &Layer| layer.half.drawn().filter_map(down).fold(0.0, f32::max);
    let Some(over) = layers.iter().find(|layer| layer.slot == Slot::Over) else {
        return;
    };
    let end = longest(over);
    let lowest = |layer: &Layer| layer.half.drawn().fold(f32::MAX, |low, p| low.min(p.at.y));
    let (low, over_name) = (lowest(over), over.garment.name);
    let Some(top) = layers.iter_mut().find(|layer| layer.slot == Slot::Top) else {
        return;
    };
    let top_low = lowest(top);
    // Under what is closed in front a top that ends at the same hem would
    // only show as a thread below it.
    if matches!(over_name, "suit" | "hoodie") && top_low > low - PEEP {
        for point in &mut top.half.points {
            point.lost = point.at.y < low + INSIDE_HEM;
        }
    }
    // A sleeve that is longer by more is meant to be seen.
    if end < 0.3 || longest(top) > end + 0.12 {
        return;
    }
    let end = end - INSIDE;
    for point in &mut top.half.points {
        point.lost |= down(point).is_some_and(|at| at > end);
    }
    for (hides, at) in top.hides.iter_mut().zip(&wardrobe.along[0]) {
        *hides &= at.is_none_or(|at| at < end - 0.05);
    }
}

/// Lets a top that is tucked in end a little below the waistband: further
/// down nobody sees it, and wide hips would push it through the skirt.
fn waistband(layers: &mut [Layer]) {
    /// How far below the band's upper edge, in metres.
    const TUCKED: f32 = 0.05;
    let band = layers
        .iter()
        .find(|layer| layer.slot == Slot::Trousers)
        .map(|layer| {
            layer
                .half
                .drawn()
                .fold(f32::MIN, |high, p| high.max(p.at.y))
        });
    let top = layers
        .iter_mut()
        .find(|layer| layer.slot == Slot::Top && kind::of(layer.garment.name).goes == Goes::Tucked);
    if let (Some(band), Some(top)) = (band, top) {
        for point in &mut top.half.points {
            point.lost |= point.at.y < band - TUCKED && point.along.is_none();
        }
    }
}

/// Takes a skirt up a little that would end a finger's breadth below the coat
/// over it: a strip that narrow looks torn, not worn.
fn hems(layers: &mut [Layer]) {
    /// How far below the coat's hem a skirt is meant to be seen, in metres.
    const SEEN: f32 = 0.09;
    /// How far above that hem it ends otherwise.
    const ABOVE: f32 = 0.03;
    /// Over how much of the skirt that is made up.
    const OVER: f32 = 0.30;
    let lowest = |layer: &Layer| layer.half.drawn().fold(f32::MAX, |low, p| low.min(p.at.y));
    let coat = layers
        .iter()
        .find(|layer| layer.slot == Slot::Over && layer.garment.free)
        .map(lowest);
    let skirt = layers
        .iter_mut()
        .find(|layer| layer.garment.free && matches!(layer.slot, Slot::Trousers | Slot::Top));
    let (Some(coat), Some(skirt)) = (coat, skirt) else {
        return;
    };
    let (low, to) = (lowest(skirt), coat + ABOVE);
    if low < coat - SEEN || low > to {
        return;
    }
    let from = low + OVER;
    for point in &mut skirt.half.points {
        if point.at.y < from {
            point.at.y = to + (point.at.y - low) * (from - to) / OVER;
        }
    }
}

/// The skin a garment hides, less what a shorter cut bares.
fn hides(garment: &Garment, wardrobe: &Wardrobe, end: Option<f32>) -> Vec<bool> {
    /// How far above a hem the skin is still drawn, as a share of the limb.
    const MARGIN: f32 = 0.035;
    let along = match (garment.hem, end) {
        (Hem::Sleeves, Some(_)) => &wardrobe.along[0],
        (Hem::Legs, Some(_)) => &wardrobe.along[1],
        _ => return garment.covers.clone(),
    };
    let end = end.unwrap_or(f32::MAX);
    garment
        .covers
        .iter()
        .zip(along)
        .map(|(&covered, along)| covered && along.is_none_or(|along| along < end - MARGIN))
        .collect()
}

/// The joints several points of the skin hang on, mixed.
fn mixed(hold: &[(u16, f32)], skin: &[VertexSkin]) -> VertexSkin {
    let mut all: Vec<Influence> = Vec::with_capacity(HELD * 2);
    for &(to, share) in hold {
        for own in &skin[usize::from(to)] {
            let weight = own.weight * share;
            match all.iter_mut().find(|known| known.joint == own.joint) {
                Some(known) => known.weight += weight,
                None => all.push(Influence {
                    joint: own.joint,
                    weight,
                }),
            }
        }
    }
    strongest(all)
}

/// The few strongest of many joints, adding up to one again.
fn strongest(mut all: Vec<Influence>) -> VertexSkin {
    all.sort_by(|a, b| b.weight.total_cmp(&a.weight).then(a.joint.cmp(&b.joint)));
    let mut out = [Influence::default(); MAX_INFLUENCES];
    let sum: f32 = all
        .iter()
        .take(MAX_INFLUENCES)
        .map(|i| i.weight.max(0.0))
        .sum();
    for (slot, own) in out.iter_mut().zip(&all) {
        *slot = Influence {
            joint: own.joint,
            weight: own.weight.max(0.0) / sum.max(f32::EPSILON),
        };
    }
    out
}

/// The same hold on the other side of the body.
fn mirrored(skin: VertexSkin) -> VertexSkin {
    skin.map(|own| Influence {
        joint: free::twin(usize::from(own.joint)) as u16,
        weight: own.weight,
    })
}

/// The image of a point or a way across the midline.
fn image(at: Vec3) -> Vec3 {
    at * MIRROR
}

/// A place on a garment's own sheet, moved onto the shared atlas.
type Place<'a> = &'a dyn Fn(Vec2) -> Vec2;
