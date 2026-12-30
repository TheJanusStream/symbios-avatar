//! What of a body its motion has to know ([`crate::anim::crawl`]), and how one of
//! its kind carries itself.

use glam::Vec3;

use super::bones::{Both, Joints};
use super::page::{Cut, Hand, Leg, Lobe, Page};
use crate::anim::crawl::{Crawl, Limbed, Sails, Temper};
use crate::det::DetMath;
use crate::rig::Rig;

/// How often wings of a cut beat, a second, and how far to each side.
///
/// Provenance: **chosen by render**, in the order the animals have: a butterfly's
/// large ones slowly, a bee's small ones so fast that nobody sees them. In life the
/// latter are at two hundred a second; at ten a screen can still draw them.
fn beat(cut: Cut) -> [f32; 2] {
    match cut {
        Cut::Butterfly | Cut::ButterflyHind => [2.7, 1.05],
        Cut::Moth | Cut::MothHind => [5.0, 0.90],
        Cut::Dragonfly | Cut::DragonflyHind => [8.5, 0.55],
        Cut::Leaf | Cut::Fan => [8.0, 0.80],
        Cut::Bee | Cut::BeeHind => [11.0, 0.95],
    }
}

/// How many beats a second one flies at, or `None` without wings.
pub(super) fn beats(page: &Page) -> Option<f32> {
    page.wings.get(0).map(|wing| beat(wing.cut)[0])
}

/// How it carries itself.
fn temper(page: &Page) -> Temper {
    let cut = page.wings.get(0).map(|wing| wing.cut);
    let is = |own: Cut| cut == Some(own);
    // A mantis, which lies in wait on four legs, turns its head after everything; a
    // head that is one with the body does not turn at all.
    let looks = match &page.head {
        None => 0.0,
        Some(_) if page.pairs == 2 => 0.62,
        Some(_) if page.cases.is_some() => 0.12,
        Some(_) => 0.24,
    };
    Temper {
        beat: cut.map_or([0.0; 2], beat),
        apart: if is(Cut::Dragonfly) { 0.30 } else { 0.03 },
        sails: is(Cut::Butterfly) || is(Cut::Dragonfly),
        fans: is(Cut::Butterfly),
        nose: match cut {
            Some(Cut::Dragonfly) => 0.06,
            Some(Cut::Butterfly) => 0.22,
            Some(Cut::Leaf) => 0.62,
            _ if page.cases.is_some() => 0.50,
            _ => 0.38,
        },
        looks,
        grasps: page.arm.as_ref().is_some_and(|arm| arm.hand != Hand::Tip),
        waggles: is(Cut::Bee) && page.cases.is_none(),
    }
}

/// Where the left one of two limbs cleans the face from: the nearest place before it
/// that the limb reaches with nothing of itself in the body, wiping up and down.
fn grooms(rig: &Rig, page: &Page, limbs: &[Limbed; 2], face: Vec3, long: f32) -> Vec3 {
    let tall = super::top(page) * long;
    let lobes = [Some(&page.hind), Some(&page.chest), page.head.as_ref()];
    let cases = page.cases.as_ref().map(|own| &own.lobe);
    let lobes: Vec<&Lobe> = lobes.into_iter().chain([cases]).flatten().collect();
    let inside = |at: Vec3| lobes.iter().any(|own| own.holds(at / long));
    let wanted = face + Vec3::new(0.05, 0.0, 0.05) * tall;
    let [_, high, far] = crate::anim::crawl::ways::WIPES;
    let cost = |at: Vec3, least: f32| {
        let mut cost = at.distance(wanted) / tall;
        for wipe in [
            Vec3::ZERO,
            Vec3::new(0.0, high, far),
            Vec3::new(0.0, -high, -far),
        ] {
            if cost >= least {
                break;
            }
            let to = at + wipe * tall;
            let ([hip, knee, ankle, tip], short) =
                crate::anim::crawl::legs::bent_to(rig, &limbs[0], to);
            cost += 8.0 * short / tall;
            // The root of a leg is in the body anyway.
            for (from, to, starts) in [(hip, knee, 0.45), (knee, ankle, 0.0), (ankle, tip, 0.0)] {
                for k in 0..5 {
                    let share = starts + (1.0 - starts) * (k as f32 + 0.5) / 5.0;
                    if inside(from.lerp(to, share)) {
                        cost += 0.5;
                    }
                }
            }
        }
        cost
    };
    let mut best = (f32::MAX, wanted);
    for aside in 0..9 {
        for up in -4..=4 {
            for ahead in 0..6 {
                let by = Vec3::new(aside as f32 * 0.08, up as f32 * 0.08, ahead as f32 * 0.09);
                let at = wanted + by * tall;
                let cost = cost(at, best.0);
                if cost < best.0 {
                    best = (cost, at);
                }
            }
        }
    }
    best.1
}

/// What the crawl moves of a body `long` metres to a unit of its page.
pub(super) fn crawl(rig: &Rig, page: &Page, joints: &Joints, long: f32) -> Crawl {
    let limbed = |leg: &Leg, of: &Both<4>| {
        [0, 1].map(|side| {
            let [x, y, z] = leg.at[4];
            Limbed {
                joints: of[side],
                tip: Vec3::new(if side == 0 { x } else { -x }, y, z) * long,
            }
        })
    };
    let pairs = usize::from(page.pairs);
    let legs: Vec<[Limbed; 2]> = page.legs[..pairs]
        .iter()
        .zip(&joints.legs)
        .map(|(leg, of)| limbed(leg, of))
        .collect();
    let (reach, stride, shifts) = crate::anim::crawl::measure(rig, &legs);
    // Its belly: the lowest any of its lobes comes, but not as low as its legs.
    let lobes = [Some(&page.hind), Some(&page.chest), page.head.as_ref()];
    let jaws = page.jaw.as_ref().map(|jaw| {
        let [root, middle, tip] = jaw.thick;
        let thick = [root, middle, (middle + tip) * 0.5, tip];
        let under = jaw.at.iter().zip(thick).map(|(at, thick)| at[1] - thick);
        under.fold(1.0, f32::min)
    });
    let feelers = page.feeler.as_ref().map(|feeler| {
        let low = feeler.at.iter().map(|at| at[1]).fold(1.0, f32::min);
        // They droop a little when it lies.
        low - feeler.thick[0] - 0.015
    });
    let belly = lobes
        .into_iter()
        .flatten()
        .flat_map(|own| (0..=12).map(move |k| own.at(k as f32 / 12.0, 1.0, 0.0).y))
        .chain(jaws)
        .chain(feelers)
        .fold(1.0, f32::min);
    // How steep the way is from its middle to under the end of its hind part.
    let middle = page.chest.middle(0.5);
    let end = page.hind.at(0.12, 1.0, 0.0);
    let steep = (end.y / (middle.z - end.z).abs().max(0.1)).det_atan();
    let own = page.head.as_ref().unwrap_or(&page.chest);
    let face = own.at(0.97, 0.5, 0.0) * long;
    let top = super::top(page);
    let one = |both: [usize; 2]| (both != [0; 2]).then_some(both);
    let cases = page.cases.as_ref().map(|own| &own.lobe);
    let (mut ends, mut wide) = ([0.0f32; 2], 0.0f32);
    for lobe in lobes.into_iter().chain([cases]).flatten() {
        ends = [ends[0].min(lobe.from[1]), ends[1].max(lobe.to[1])];
        wide = (0..=12)
            .map(|k| lobe.reach(k as f32 / 12.0)[2])
            .fold(wide, f32::max);
    }
    let arms = page.arm.as_ref().map(|arm| limbed(&arm.leg, &joints.arm));
    let grooms = grooms(rig, page, arms.as_ref().unwrap_or(&legs[0]), face, long);
    Crawl {
        tall: top * long,
        ends: ends.map(|own| own * long),
        wide: wide * long,
        reach,
        stride,
        shifts,
        rears: (steep * 0.8).clamp(0.08, 0.44),
        face,
        grooms,
        down: ((belly - 0.02) / top).clamp(0.0, 0.5),
        trunk: joints.trunk,
        head: joints.head,
        hind: joints.hind.clone(),
        tail: joints.tail.clone(),
        arms,
        fingers: page
            .arm
            .as_ref()
            .filter(|arm| matches!(arm.hand, Hand::Pincer(_)))
            .map(|_| joints.finger),
        feelers: page.feeler.as_ref().map(|_| joints.feeler),
        jaws: one(joints.jaw),
        cases: one(joints.cases),
        wings: page
            .wings
            .iter()
            .zip(&joints.wings)
            .map(|(wing, &joints)| Sails {
                joints,
                rest: wing.rest,
                spread: wing.spread,
                folded: wing.folded,
                long: wing.size[0] * long,
            })
            .collect(),
        legs,
        seats: super::worn::seats(page, joints, long),
        temper: temper(page),
    }
}
