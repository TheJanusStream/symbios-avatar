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
use super::hat::Block;
use super::shape::Shaped;
use super::template::{MIRROR, Template};
use super::wardrobe::{Garment, HELD, Hem, Wardrobe};
use crate::dress::{HANDS, HEADS, NECKS, NONE, OVERS, OutfitParams, SHOES, TOPS, TROUSERS};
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
    /// What is worn on the head, by itself: hair lies flat under it.
    pub hat: Option<PolyMesh>,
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
    /// Whether it is taken in toward the skin.
    tight: bool,
    half: cut::Half,
    /// The points of the skin it hides, of the left half.
    hides: Vec<bool>,
}

/// The seven places a garment is worn in, in the order they are painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Top,
    Over,
    Trousers,
    Shoes,
    Hands,
    Neck,
    Head,
}

/// Where down the leg what is worn over a ball gown ends.
const SEAT: f32 = 0.12;

/// Where what is worn over a tutu ends.
const HIPS: f32 = 0.01;

/// The garments an outfit asks for, how far each runs and how it sits.
fn picked(outfit: &OutfitParams) -> Vec<(Slot, &'static Garment, Option<f32>, f32)> {
    let wardrobe = Wardrobe::get();
    let alone = kind::of(outfit.top.worn(&TOPS)).goes == Goes::Alone;
    let closed = closed(outfit);
    // Where what is worn over it has to end: where a ball gown spreads, or the
    // net of a tutu stands out.
    let spreads = match (outfit.top.worn(&TOPS), outfit.trousers.worn(&TROUSERS)) {
        _ if closed => None,
        ("gown", _) => Some(SEAT),
        (_, "tutu") if !alone => Some(HIPS),
        _ => None,
    };
    [
        (Slot::Top, &outfit.top, &TOPS[..]),
        (Slot::Over, &outfit.over, &OVERS[..]),
        (Slot::Trousers, &outfit.trousers, &TROUSERS[..]),
        (Slot::Shoes, &outfit.shoes, &SHOES[..]),
        (Slot::Hands, &outfit.hands, &HANDS[..]),
        (Slot::Neck, &outfit.neck, &NECKS[..]),
        (Slot::Head, &outfit.head, &HEADS[..]),
    ]
    .into_iter()
    .filter_map(|(slot, worn, styles)| {
        let style = worn.worn(styles);
        // Nothing is worn under a dress.
        if style == NONE || (alone && slot == Slot::Trousers) {
            return None;
        }
        let (top, over) = (outfit.top.worn(&TOPS), outfit.over.worn(&OVERS));
        // A headscarf is worn round the neck as well.
        let round = slot == Slot::Neck && veils(outfit.head.worn(&HEADS));
        if round || slot == Slot::Neck && !kind::suits(style, top, over) {
            return None;
        }
        // Nor a skirt inside what is wrapped close round both legs.
        if closed && slot == Slot::Trousers && kind::of(style).goes == Goes::Skirt {
            return None;
        }
        let garment = wardrobe.garment(style)?;
        let end = end(garment, worn.length);
        if let Some(most) = spreads
            && slot == Slot::Over
            && garment.free
            && garment.hem == Hem::Legs
        {
            let end = Some(end.unwrap_or(1.0).min(most));
            return Some((slot, garment, end, worn.fit));
        }
        Some((slot, garment, end, worn.fit))
    })
    .collect()
}

/// Whether what is worn over the top is closed all round the legs: a kimono.
fn closed(outfit: &OutfitParams) -> bool {
    let over = outfit.over.worn(&OVERS);
    over != NONE && kind::of(over).goes == Goes::Alone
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

/// Whether what is worn on the head is wound round it and hides all the hair.
pub(crate) fn veils(head: &str) -> bool {
    kind::of(head).goes == Goes::Veil
}

/// Whether an outfit's top is cut so low or so bare that the painted vest
/// under it would show.
pub(crate) fn bares_neck(outfit: &OutfitParams) -> bool {
    matches!(
        outfit.top.worn(&TOPS),
        "tank"
            | "dress"
            | "tunic"
            | "top"
            | "polo"
            | "gown"
            | "sundress"
            | "pirate"
            | "jersey"
            | "hanbok"
            | "caftan"
    )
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

/// Stands the feet as the shoes of an outfit hold them: turned down at the
/// ankles, the toes level again, and the whole body as much higher as its
/// ankles then are over the balls of its feet. This is the body everything
/// else is built on, so a walk rolls over such a foot as over any other.
pub(crate) fn stand(outfit: &OutfitParams, shaped: &mut Shaped) {
    use crate::det::DetMath;
    /// The left and the right foot: the ankle, what turns with it, and the ball
    /// of the foot with what stays level.
    const FEET: [(usize, [usize; 3], [usize; 2]); 2] =
        [(9, [9, 14, 20], [21, 31]), (8, [8, 13, 18], [19, 30])];
    let steep = kind::steep(outfit.shoes.worn(&SHOES));
    if steep == 0.0 {
        return;
    }
    let template = Template::get();
    let (sin, cos) = (steep.det_sin(), steep.det_cos());
    let mut moved: Vec<(usize, Vec3)> = Vec::new();
    let mut rise = 0.0f32;
    for (ankle, turns, level) in FEET {
        let middle = shaped.joints[ankle];
        let ball = shaped.joints[level[0]];
        let fore = (ball - middle).with_y(0.0).normalize_or(Vec3::Z);
        // Toes down, about the ankle.
        let turned = |at: Vec3| {
            let off = at - middle;
            let (along, up) = (off.dot(fore), off.y);
            let aside = off - fore * along - Vec3::Y * up;
            middle + aside + fore * (along * cos + up * sin) + Vec3::Y * (up * cos - along * sin)
        };
        let drop = turned(ball) - ball;
        rise = rise.max(-drop.y);
        for (at, (point, skin)) in shaped.points.iter().zip(&template.skin).enumerate() {
            let held = |by: &[usize]| -> f32 {
                let own = skin
                    .iter()
                    .filter(|own| by.contains(&usize::from(own.joint)));
                own.map(|own| own.weight).sum()
            };
            let by = (turned(*point) - *point) * held(&turns) + drop * held(&level);
            if by != Vec3::ZERO {
                moved.push((at, by));
            }
        }
        for joint in turns {
            shaped.joints[joint] = turned(shaped.joints[joint]);
        }
        for joint in level {
            shaped.joints[joint] += drop;
        }
    }
    shaped.pull(template, &moved);
    let up = shaped.points.iter_mut().chain(&mut shaped.joints);
    up.for_each(|at| at.y += rise);
}

/// How far the shoes of an outfit raise the person in them, in metres.
pub(crate) fn lift(outfit: &OutfitParams, shaped: &Shaped) -> f32 {
    let (shaped, up) = at_size(shaped);
    let lift = picked(outfit)
        .into_iter()
        .filter(|(slot, ..)| *slot == Slot::Shoes)
        .map(|(_, garment, ..)| {
            let points = cut::hang(garment, &shaped, 0.0);
            -points.iter().fold(0.0f32, |low, p| low.min(p.y))
        })
        .fold(0.0, f32::max);
    lift / up
}

/// How far off the skin cloth is lifted that would let it show, and a coat off
/// a skirt, which folds under it with every step, in metres.
const OFF: f32 = 0.0025;
const FOLDED: f32 = 0.038;

/// The least cloth stands off the skin that is pressed under another, and the
/// least of a coat that is pressed under a scarf.
const LEAST: f32 = 0.0015;
const OVER_TOP: f32 = 0.010;

/// How far under the skin cloth still belongs over it, in metres. A glove lies
/// so close all round that further down there is only its own thick edge, which
/// is not to be lifted.
fn reach(slot: Slot) -> f32 {
    match slot {
        Slot::Hands => 0.003,
        // A scarf that spreads from the neck sinks deep on a heavy chest.
        Slot::Head => 0.030,
        _ => 0.014,
    }
}

/// Dresses a person. `None` when the outfit is empty.
pub(crate) fn dress(outfit: &OutfitParams, shaped: &Shaped, atlas: u32) -> Option<Worn> {
    let (large, up) = at_size(shaped);
    let mut worn = dressed(outfit, &large, atlas)?;
    if up > 1.0 {
        worn.mesh.positions.iter_mut().for_each(|at| *at /= up);
        worn.over.iter_mut().for_each(|off| *off /= up);
        let hat = worn.hat.iter_mut().flat_map(|hat| &mut hat.positions);
        hat.for_each(|at| *at /= up);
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
        .map(|(slot, garment, end, fit)| Layer {
            garment,
            slot,
            tight: fit < 0.0,
            half: cut::Half::of(garment, shaped, template, end, fit),
            hides: hides(garment, wardrobe, end),
        })
        .collect();
    if layers.is_empty() {
        return None;
    }
    cuffs(&mut layers, wardrobe, shaped.joints[free::SHOULDER].y);
    waistband(&mut layers);
    hems(&mut layers, shaped);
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
    if closed(outfit) {
        let hip = shaped.joints[free::LEGS[0][0]].y;
        for layer in layers.iter_mut().filter(|on| on.slot == Slot::Top) {
            for point in &mut layer.half.points {
                point.lost |= point.at.y < hip;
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
        layer.half.clear(&shown, reach(layer.slot), OFF);
    }
    let images: Vec<bool> = template
        .image_of
        .iter()
        .map(|&of| hidden[of as usize])
        .collect();
    hidden.extend(images);

    // What an outer layer hides of the ones below it. A coat or a bib that
    // itself has something over it, a scarf or the cuff of a gauntlet, comes
    // before the rest, which are then laid under it as it lies in the end.
    let outer =
        |layer: &Layer| layer.slot == Slot::Over || kind::of(layer.garment.name).goes == Goes::Bib;
    let is_under = |below: usize| (0..layers.len()).any(|at| covers(&layers[at], &layers[below]));
    let mut order: Vec<usize> = (0..layers.len()).collect();
    order.sort_by_key(|&below| {
        match (outer(&layers[below]) && is_under(below), layers[below].slot) {
            (true, Slot::Over) => 0,
            (true, _) => 1,
            _ => 2,
        }
    });
    for below in order {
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
                        // The collar of a coat may stand up beside a scarf.
                        let beside = layers[at].slot == Slot::Neck && outer(&layers[below]);
                        !beside
                            && point.hold.iter().all(|&(to, share)| {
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
                // Under a scarf a coat still lies on what is worn under it.
                let least = if layers[at].slot == Slot::Neck && outer(&layers[below]) {
                    OVER_TOP
                } else {
                    LEAST
                };
                half.press(&layers[at].half, &gone, moves, least);
            }
            // Pressed flat, a neckline would sink into the skin beside it.
            half.clear(&shown, reach(layers[below].slot), OFF);
        }
        let walls: Vec<&cut::Half> = over.iter().map(|&at| &layers[at].half).collect();
        half.drop_hidden(&gone, &walls);
        layers[below].half = half;
        // A coat lies on the skirt it is worn over, however wide that is, and
        // a waistband on what is tucked into it.
        // Over a shirt it only has to miss the few points that would show.
        let tucked = kind::of(layers[below].garment.name).goes == Goes::Tucked;
        let shirt = layers[below].slot == Slot::Top && !swings;
        let tight = over.iter().any(|&at| layers[at].tight);
        if swings || tucked || shirt || tight {
            let inner = layers[below].half.outside();
            for at in over {
                let (deep, off) = if swings && layers[at].garment.free {
                    (0.050, FOLDED)
                } else if tucked && layers[at].slot == Slot::Trousers {
                    (0.050, OFF)
                } else if shirt && layers[at].slot == Slot::Over {
                    (0.012, OFF)
                } else if layers[at].tight {
                    // Taken in, it lies on what it was sewn to hang over.
                    (0.030, OFF)
                } else {
                    continue;
                };
                // Only what swings folds; the sleeves of these stay close.
                if swings && matches!(layers[at].garment.name, "mail" | "tailcoat" | "gi") {
                    let bend = shaped.joints[free::LEGS[0][0]].y + 0.08;
                    let (low, high): (Vec<_>, Vec<_>) =
                        inner.iter().copied().partition(|(place, _)| place.y < bend);
                    layers[at].half.clear(&high, 0.012, OFF);
                    layers[at].half.clear(&low, deep, off);
                    continue;
                }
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

    // Cloth that is longer than the leg lies on the floor, not in it, and a
    // sole that a broad foot has pushed down is flat on it.
    for layer in &mut layers {
        let above = if layer.slot == Slot::Shoes {
            0.0
        } else {
            0.010
        };
        layer.half.stay_above(above);
    }

    let places: Vec<Slot> = layers.iter().map(|layer| layer.slot).collect();
    let slots: Vec<paint::Paint> = layers
        .iter()
        .map(|layer| {
            let worn = match layer.slot {
                Slot::Top => &outfit.top,
                Slot::Over => &outfit.over,
                Slot::Trousers => &outfit.trousers,
                Slot::Shoes => &outfit.shoes,
                Slot::Hands => &outfit.hands,
                Slot::Neck => &outfit.neck,
                Slot::Head => &outfit.head,
            };
            paint::Paint::of(layer.garment, paint::room(layer.slot, &places), worn)
        })
        .collect();
    let high = paint::height(&slots);
    let mut mesh = PolyMesh::default();
    let mut over = over::Over::of(shaped, template);
    let mut linings = Vec::new();
    let mut hat = None;
    for (layer, paint) in layers.iter().zip(&slots) {
        let mut part = layer.half.whole(&|at| paint.place(at, high));
        let leans = kind::leans(layer.garment.name);
        if leans != 0.0
            && let Some(block) = Block::of(shaped)
        {
            block.lean(&mut part, leans);
        }
        mesh.append(&part);
        if layer.slot == Slot::Head {
            hat = Some(part);
            continue;
        }
        over.lay(&part, layer.garment.free, layer.garment.name == "cloak");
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
        hat,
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
        // A gauntlet's cuff goes over the sleeve, a glove into it.
        (Slot::Hands, Slot::Over | Slot::Top) => over == Goes::Boot,
        (Slot::Over | Slot::Top, Slot::Hands) => under != Goes::Boot,
        // A scarf goes over every collar but into a hood, a tie under what is
        // worn open.
        (Slot::Neck, Slot::Top) => true,
        (Slot::Neck, Slot::Over) => over == Goes::Boot && inner.garment.name != "hoodie",
        (Slot::Over, Slot::Neck) => under != Goes::Boot || outer.garment.name == "hoodie",
        // A headscarf goes over a top and into everything else; a hat touches
        // nothing.
        (Slot::Over | Slot::Neck, Slot::Head) => under == Goes::Veil,
        (Slot::Head, Slot::Top) => over == Goes::Veil,
        (Slot::Head, _) | (_, Slot::Head) => false,
        (Slot::Over, _) => true,
        // The straps of dungarees run under a scarf, and over a tie.
        (Slot::Neck, Slot::Trousers) => over == Goes::Boot && under == Goes::Bib,
        (Slot::Trousers, Slot::Neck) => over == Goes::Bib && under == Goes::Collar,
        // A tucked top goes into the waistband, a loose one over it.
        // Dungarees go over it either way, but for a tunic.
        (Slot::Top, Slot::Trousers) => {
            over != Goes::Tucked && (under != Goes::Bib || outer.garment.free)
        }
        (Slot::Trousers, Slot::Top) => {
            under == Goes::Tucked || (over == Goes::Bib && !inner.garment.free)
        }
        // Slim legs go into boots; every other leg falls over the shoe.
        (Slot::Shoes, Slot::Trousers) => goes_into(inner, outer),
        (Slot::Trousers, Slot::Shoes) => !goes_into(outer, inner),
        (Slot::Top, Slot::Shoes) => true,
        _ => false,
    }
}

/// Whether the legs of a pair of trousers go into a pair of shoes.
fn goes_into(legs: &Layer, shoes: &Layer) -> bool {
    let [legs_go, shoes_go] = [legs, shoes].map(|layer| kind::of(layer.garment.name).goes);
    match shoes_go {
        Goes::Boot => legs_go == Goes::Slim,
        Goes::Greave => !legs.garment.free && legs.garment.name != "wide",
        _ => false,
    }
}

/// Lets a top end inside what is worn over it: its hem under a closed one,
/// and a sleeve the longer sleeve worn over it: a hand's breadth
/// up from that one's cuff nobody sees it, and at the cuff itself the two
/// would come through each other and through the hand.
fn cuffs(layers: &mut [Layer], wardrobe: &Wardrobe, shoulder: f32) {
    /// How far inside, as a share of the arm.
    const INSIDE: f32 = 0.15;
    /// How far a hem may hang below another and still be hidden, and how far
    /// up inside it the hidden cloth ends, in metres.
    const PEEP: f32 = 0.11;
    const INSIDE_HEM: f32 = 0.09;
    /// How steeply a poncho's edge runs up to the sides, how far above it a shirt
    /// ends, its fringe and a little more, and how far below the shoulders it begins,
    /// in metres.
    const RISE: f32 = 0.86;
    const FRINGE: f32 = 0.10;
    const NECK: f32 = 0.05;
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
    if matches!(
        over_name,
        "suit" | "hoodie" | "biker" | "parka" | "puffer" | "bomber" | "raincoat"
    ) && top_low > low - PEEP
    {
        for point in &mut top.half.points {
            point.lost = point.at.y < low + INSIDE_HEM;
        }
    }
    // A poncho folds in between the arms and the body, and a shirt would stand out
    // of that fold: there is none of it between the neck and the fringe.
    if over_name == "poncho" {
        for point in &mut top.half.points {
            let edge = low + RISE * point.at.x.abs() + FRINGE;
            point.lost |= point.at.y > edge && point.at.y < shoulder - NECK;
        }
        return;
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
    // The highest of a pair of dungarees is a strap, not the waist.
    let waisted = |layer: &&Layer| {
        layer.slot == Slot::Trousers && kind::of(layer.garment.name).goes != Goes::Bib
    };
    let band = layers.iter().find(waisted).map(|layer| {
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
fn hems(layers: &mut [Layer], shaped: &Shaped) {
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
    // The legs it no longer reaches are seen again.
    for (hides, at) in skirt.hides.iter_mut().zip(&shaped.points) {
        *hides &= at.y > to + ABOVE;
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
