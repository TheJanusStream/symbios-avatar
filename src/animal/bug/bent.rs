//! The sliders and the crossings of a body with its bones outside.
//!
//! The same twelve sliders every animal has, read for what such a body is made of:
//! what is an ear on a beast is a feeler here, what is a muzzle the jaws and the
//! horns, what is a tail the hind part, and what is a neck the wings, or the waist
//! of one that has none. Everything that stands on a piece goes where the piece
//! goes, so nothing comes loose.

use glam::Vec3;

use super::page::{Arm, End, Hand, Leg, Lobe, PAIRS, Page, ROWS};
use super::wing::Sail;
use super::{Bug, Shell};
use crate::animal::traits::Traits;
use crate::det::DetMath;

/// The factor a slider makes that reaches `most` and one over it, with youth,
/// which reaches `young`.
fn times(by: &Traits, slider: f32, most: f32, young: f32) -> f32 {
    most.det_powf(slider) * young.det_powf(by.young)
}

/// Moves a place about another by a factor to each side.
fn about(at: &mut [f32; 3], from: Vec3, by: Vec3) {
    *at = (from + (Vec3::from(*at) - from) * by).to_array();
}

/// The same of a place in the middle, up and to the front.
fn level(at: &mut [f32; 2], from: Vec3, by: Vec3) {
    let mut own = [0.0, at[0], at[1]];
    about(&mut own, from, by);
    *at = [own[1], own[2]];
}

/// The same of a lobe, whose girths grow as much as what is round it.
fn lobe(own: &mut Lobe, from: Vec3, by: Vec3) {
    level(&mut own.from, from, by);
    level(&mut own.to, from, by);
    own.bow *= by.y;
    for row in &mut own.rows {
        *row = [row[0] * by.y, row[1] * by.y, row[2] * by.x];
    }
}

fn leg(own: &mut Leg, by: Vec3) {
    for at in &mut own.at {
        *at = (Vec3::from(*at) + by).to_array();
    }
}

/// Makes everything on the head larger about where it is joined, `jaws` and
/// `horns` with it.
fn head(page: &mut Page, by: f32) {
    let all = Vec3::splat(by);
    let from = match &mut page.head {
        Some(own) => {
            let from = own.middle(0.08);
            lobe(own, from, all);
            from
        }
        // A head that is one with the middle: the front of that grows.
        None => {
            let own = &mut page.chest;
            let from = own.middle(0.55);
            for (k, row) in own.rows.iter_mut().enumerate() {
                let share = smooth((k as f32 / (ROWS - 1) as f32 - 0.35) / 0.4);
                for reach in row {
                    *reach *= 1.0 + (by - 1.0) * share;
                }
            }
            level(
                &mut own.to,
                from,
                Vec3::new(1.0, 1.0, 1.0 + 0.5 * (by - 1.0)),
            );
            from
        }
    };
    let along = Vec3::new(
        by,
        by,
        if page.head.is_some() {
            by
        } else {
            1.0 + 0.5 * (by - 1.0)
        },
    );
    for eye in page.eyes.iter_mut() {
        about(&mut eye.at, from, along);
        eye.size = eye.size.map(|own| own * by);
    }
    if let Some(feeler) = &mut page.feeler {
        shifted(&mut feeler.at, from, along);
    }
    if let Some(jaw) = &mut page.jaw {
        shifted(&mut jaw.at, from, along);
        grow_jaw(jaw, by);
    }
    for horn in page.horns.iter_mut().filter(|own| own.on_head) {
        let mut root = [0.0, horn.at[0][0], horn.at[0][1]];
        let was = Vec3::from(root);
        about(&mut root, from, along);
        let moved = Vec3::from(root) - was;
        for at in &mut horn.at {
            *at = [at[0] + moved.y, at[1] + moved.z];
        }
    }
}

/// Takes a line of places along as the first of them is moved.
fn shifted(line: &mut [[f32; 3]; 4], from: Vec3, by: Vec3) {
    let was = Vec3::from(line[0]);
    let mut root = line[0];
    about(&mut root, from, by);
    let moved = Vec3::from(root) - was;
    for at in line {
        *at = (Vec3::from(*at) + moved).to_array();
    }
}

fn grow_jaw(jaw: &mut super::page::Jaw, by: f32) {
    let root = Vec3::from(jaw.at[0]);
    for at in &mut jaw.at {
        about(at, root, Vec3::splat(by));
    }
    jaw.thick = jaw.thick.map(|own| own * by.det_powf(0.7));
}

/// What it bites, grasps and butts with.
fn weapons(page: &mut Page, by: f32) {
    if let Some(jaw) = &mut page.jaw {
        grow_jaw(jaw, by);
    }
    for horn in page.horns.iter_mut() {
        let root = Vec3::new(0.0, horn.at[0][0], horn.at[0][1]);
        for at in &mut horn.at {
            level(at, root, Vec3::splat(by));
        }
        horn.thick = horn.thick.map(|own| own * by.det_powf(0.6));
        horn.fork *= by;
    }
    if let Some(arm) = &mut page.arm
        && let Hand::Pincer(size) = &mut arm.hand
    {
        let by = by.det_powf(0.7);
        *size = size.map(|own| own * by);
        // Its tip goes out as far as it is longer.
        let [.., wrist, tip] = &mut arm.leg.at;
        let wrist = Vec3::from(*wrist);
        about(tip, wrist, Vec3::splat(by));
    }
}

/// Its feelers, longer from where they stand.
fn feelers(page: &mut Page, by: f32) {
    let Some(feeler) = &mut page.feeler else {
        return;
    };
    let root = Vec3::from(feeler.at[0]);
    for at in &mut feeler.at {
        about(at, root, Vec3::splat(by));
        // Never into the ground.
        at[1] = at[1].max(0.05);
    }
    let thick = by.det_powf(0.4);
    feeler.thick = feeler.thick.map(|own| own * thick);
    feeler.end = match feeler.end {
        End::Plain => End::Plain,
        End::Knob(own) => End::Knob(own * thick),
        End::Leaves(n, own) => End::Leaves(n, own * by),
        End::Comb(own) => End::Comb(own * by),
    };
}

/// Its hind part, longer from the waist on, with the tail at its end.
fn hind(page: &mut Page, by: f32) {
    let from = page.hind.middle(0.94);
    let end = page.hind.middle(0.0);
    let thick = by.det_powf(0.35);
    let to = Vec3::new(thick, thick, by);
    lobe(&mut page.hind, from, to);
    // Longer it may not hang into the ground.
    let low = (0..=10)
        .map(|k| page.hind.at(k as f32 / 10.0, 1.0, 0.0).y)
        .fold(f32::MAX, f32::min);
    let up = (0.05 - low).max(0.0);
    page.hind.from[0] += up;
    if let Some(tail) = &mut page.tail {
        let moved = page.hind.middle(0.0) - end;
        let root = Vec3::new(0.0, tail.at[0][0], tail.at[0][1]);
        for at in tail.at.iter_mut().chain([&mut tail.tip]) {
            level(at, root, Vec3::splat(by));
            *at = [at[0] + moved.y, at[1] + moved.z];
        }
        tail.thick = tail.thick.map(|own| own * thick);
    }
    if let Some(cases) = &mut page.cases {
        lobe(&mut cases.lobe, from, Vec3::new(thick, thick, by));
    }
    if page.cases.is_some() {
        for wing in page.wings.iter_mut() {
            wing.size[0] *= by;
        }
    }
}

/// Its wings larger, or the waist of one longer that has none.
fn wings(page: &mut Page, by: f32) {
    if page.wings.is_empty() {
        let back = page
            .chest
            .middle(0.0)
            .distance(page.hind.middle(1.0))
            .max(0.06);
        let moved = Vec3::NEG_Z * (back + 0.10) * (by - 1.0);
        for at in [&mut page.hind.from, &mut page.hind.to] {
            at[1] += moved.z;
        }
        page.chest.from[1] += moved.z;
        if let Some(tail) = &mut page.tail {
            for at in tail.at.iter_mut().chain([&mut tail.tip]) {
                at[1] += moved.z;
            }
        }
        return;
    }
    // Those under cases have to go in there again.
    let by = if page.cases.is_some() {
        by.clamp(0.7, 1.08)
    } else {
        by
    };
    for wing in page.wings.iter_mut() {
        wing.size[0] *= by;
    }
}

/// Heavier: every girth, and what stands on it further out.
fn heft(page: &mut Page, by: f32) {
    let deep = by.det_powf(0.55);
    let from = page.chest.middle(0.5);
    let all = Vec3::new(by, deep, 1.0);
    let waist = Vec3::new(0.0, page.hind.middle(1.0).y, 0.0);
    lobe(&mut page.hind, waist, all);
    lobe(&mut page.chest, from, all);
    if let Some(cases) = &mut page.cases {
        lobe(&mut cases.lobe, waist, all);
    }
    for wing in page.wings.iter_mut() {
        about(&mut wing.hinge, from, all);
    }
    let arm = page.arm.as_mut().map(|arm| &mut arm.leg);
    for own in page.legs.iter_mut().chain(arm) {
        let hip = own.at[1];
        let mut out = hip;
        about(
            &mut out,
            Vec3::new(0.0, hip[1], hip[2]),
            Vec3::new(by.det_powf(0.9), 1.0, 1.0),
        );
        leg(own, Vec3::from(out) - Vec3::from(hip));
        own.thick = own.thick.map(|thick| thick * by.det_powf(0.6));
    }
    for horn in page.horns.iter_mut().filter(|own| !own.on_head) {
        let was = horn.at[0];
        let mut root = was;
        level(&mut root, from, all);
        for at in &mut horn.at {
            *at = [at[0] + root[0] - was[0], at[1] + root[1] - was[1]];
        }
    }
}

/// Longer: each piece, and what stands on the middle one further apart.
fn long(page: &mut Page, by: f32) {
    let all = Vec3::new(1.0, 1.0, by);
    let was = [page.chest.middle(1.0), page.hind.middle(1.0)];
    lobe(&mut page.hind, Vec3::ZERO, all);
    lobe(&mut page.chest, Vec3::ZERO, all);
    if let Some(cases) = &mut page.cases {
        lobe(&mut cases.lobe, Vec3::ZERO, all);
    }
    let front = page.chest.middle(1.0) - was[0];
    let back = page.hind.middle(0.0).z * (1.0 - 1.0 / by);
    if let Some(own) = &mut page.head {
        for at in [&mut own.from, &mut own.to] {
            at[1] += front.z;
        }
    }
    let arm = page.arm.as_mut().map(|arm| &mut arm.leg);
    for own in page.legs.iter_mut().chain(arm) {
        let hip = own.at[1][2];
        leg(own, Vec3::Z * hip * (by - 1.0));
    }
    for eye in page.eyes.iter_mut() {
        eye.at[2] += front.z;
    }
    let feeler = page.feeler.as_mut().map(|own| &mut own.at);
    let jaw = page.jaw.as_mut().map(|own| &mut own.at);
    for at in feeler.into_iter().chain(jaw).flatten() {
        at[2] += front.z;
    }
    for horn in page.horns.iter_mut() {
        let moved = if horn.on_head {
            front.z
        } else {
            horn.at[0][1] * (by - 1.0)
        };
        for at in &mut horn.at {
            at[1] += moved;
        }
    }
    if let Some(tail) = &mut page.tail {
        for at in tail.at.iter_mut().chain([&mut tail.tip]) {
            at[1] += back;
        }
    }
    for wing in page.wings.iter_mut() {
        wing.hinge[2] *= by;
        if page.cases.is_some() {
            wing.size[0] *= by.det_powf(0.8);
        }
    }
}

/// How low the lowest of what the legs carry hangs, its feelers aside.
fn lowest(page: &Page) -> f32 {
    let cases = page.cases.as_ref().map(|own| &own.lobe);
    let lobes = [&page.hind, &page.chest]
        .into_iter()
        .chain(page.head.as_ref())
        .chain(cases)
        .flat_map(|own| (1..=9).map(|k| own.at(k as f32 / 10.0, 1.0, 0.0).y));
    let limb = |at: &[f32; 3], thick: f32| at[1] - thick;
    let arm = page.arm.iter().flat_map(|own| {
        let thick = own.leg.thick;
        let hand = match own.hand {
            Hand::Pincer([_, wide]) => 0.5 * wide,
            _ => 0.0,
        };
        let at = own.leg.at.iter().enumerate();
        at.map(move |(k, at)| limb(at, thick[k].max(if k > 2 { hand } else { 0.0 })))
    });
    let jaw = page
        .jaw
        .iter()
        .flat_map(|own| own.at.iter().map(|at| limb(at, own.thick[1])));
    let horns = page
        .horns
        .iter()
        .flat_map(|own| own.at.iter().map(|at| at[0] - own.thick[1]));
    let wings = page.wings.iter().flat_map(|own| {
        let sail = Sail::of(own);
        [0.0, 0.5, 1.0].map(|across| sail.at(across, 1.0).y - 0.01)
    });
    let limbs = arm.chain(jaw).chain(horns);
    lobes.chain(limbs).chain(wings).fold(f32::MAX, f32::min)
}

/// Longer legs, and everything they carry higher: never so low that it comes nearer
/// to the ground than `keeps`.
fn legs(page: &mut Page, by: f32, stout: f32, keeps: f32) {
    // What a mantis holds before it are two legs.
    if let Some(Arm {
        leg,
        hand: Hand::Scythe(thorns),
    }) = &mut page.arm
    {
        let hip = Vec3::from(leg.at[1]);
        for at in &mut leg.at[2..] {
            about(at, hip, Vec3::splat(by));
        }
        *thorns *= by;
    }
    let pairs = usize::from(page.pairs);
    let high = |own: &Leg| own.at[1][1];
    let hips = page.legs[..pairs].iter().map(high).sum::<f32>() / pairs as f32;
    // Its belly keeps off the ground, so short legs may stay steeper than they are
    // short.
    let up = (hips * (by - 1.0)).max(keeps - lowest(page));
    let stands = page.legs.map(|own| own.at[4][1] * stout);
    raise(page, up);
    let deep = 1.0 + up / hips;
    let wide = 0.5 * (by + deep);
    for (own, stands) in page.legs[..pairs].iter_mut().zip(stands) {
        let hip = Vec3::from(own.at[1]);
        for at in &mut own.at[2..] {
            about(at, hip, Vec3::new(wide, deep, wide));
        }
        own.thick = own.thick.map(|thick| thick * stout);
        // On the ground again, each by itself.
        let off = stands - own.at[4][1];
        for (at, share) in own.at[2..].iter_mut().zip([0.35, 1.0, 1.0]) {
            at[1] += off * share;
        }
        own.claws *= by.det_powf(0.5);
    }
    if let Some(arm) = &mut page.arm {
        arm.leg.thick = arm.leg.thick.map(|thick| thick * stout);
    }
}

/// Everything but the feet, higher by so much.
fn raise(page: &mut Page, up: f32) {
    let cases = page.cases.as_mut().map(|own| &mut own.lobe);
    for own in [&mut page.hind, &mut page.chest]
        .into_iter()
        .chain(page.head.as_mut())
        .chain(cases)
    {
        own.from[0] += up;
        own.to[0] += up;
    }
    let pairs = usize::from(page.pairs);
    let arm = page.arm.as_mut().map(|arm| &mut arm.leg);
    for own in page.legs[..pairs].iter_mut().chain(arm) {
        leg(own, Vec3::Y * up);
    }
    let feeler = page.feeler.as_mut().map(|own| &mut own.at);
    let jaw = page.jaw.as_mut().map(|own| &mut own.at);
    for at in feeler.into_iter().chain(jaw).flatten() {
        at[1] += up;
    }
    for horn in page.horns.iter_mut() {
        for at in &mut horn.at {
            at[0] += up;
        }
    }
    if let Some(tail) = &mut page.tail {
        for at in tail.at.iter_mut().chain([&mut tail.tip]) {
            at[0] += up;
        }
    }
    for wing in page.wings.iter_mut() {
        wing.hinge[1] += up;
    }
    for eye in page.eyes.iter_mut() {
        eye.at[1] += up;
    }
}

/// How deep in the head a feeler is rooted, in shares of the way out to its skin.
const ROOTED: f32 = 0.90;

/// How far out of the skin the middle of an eye may be, whatever its size, in that.
const DEEPEST: f32 = 0.5;

fn least(size: [f32; 3]) -> f32 {
    size.into_iter().fold(f32::MAX, f32::min)
}

/// Puts what stands on the head where it stood on the head it had: every slider bends
/// the pieces in a way of its own, and none of what is on them may come loose.
fn holds_on(page: &mut Page, before: &Page) {
    let was = before.head.unwrap_or(before.chest);
    let now = page.head.unwrap_or(page.chest);
    let same = |at: Vec3| now.shows(was.sees(at));
    if now != was {
        for (own, old) in page.eyes.iter_mut().zip(before.eyes.iter()) {
            let mut at = same(Vec3::from(old.at));
            // A smaller one sits as deep in the skin, for its size, as the one it was.
            let most = was.clear(Vec3::from(old.at)) / least(old.size);
            let most = most.clamp(DEEPEST, 1.0) * least(own.size);
            for _ in 0..4 {
                let inward = now.middle(now.sees(at).along) - at;
                at += inward.normalize_or_zero() * (now.clear(at) - most).max(0.0);
            }
            own.at = at.to_array();
        }
        let put = |line: &mut [[f32; 3]; 4], old: &[[f32; 3]; 4]| {
            let by = same(Vec3::from(old[0])) - Vec3::from(line[0]);
            line.iter_mut().for_each(|at| go(at, by));
        };
        if let (Some(own), Some(old)) = (&mut page.jaw, &before.jaw) {
            put(&mut own.at, &old.at);
        }
        if let (Some(own), Some(old)) = (&mut page.feeler, &before.feeler) {
            put(&mut own.at, &old.at);
        }
    }
    if let Some(feeler) = &mut page.feeler {
        let root = Vec3::from(feeler.at[0]);
        let mut spot = now.sees(root);
        let out = spot.out(now.square);
        spot.past = spot.past.clamp(-0.02, 0.02);
        if out > ROOTED {
            spot.up *= ROOTED / out;
            spot.aside *= ROOTED / out;
        }
        let by = now.shows(spot) - root;
        feeler.at.iter_mut().for_each(|at| go(at, by));
    }
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

impl Bug {
    /// The same body bent by its sliders, and how much taller that is.
    pub(in crate::animal) fn bent(mut self, by: &Traits) -> (Self, f32) {
        let page = &mut self.page;
        let before = *page;
        let was = super::top(page);
        let keeps = lowest(page).min(0.035);
        // Of the two ends of the head's slider the large one is for a small head: a
        // beetle's is under its shield anyway.
        head(page, times(by, by.head, 1.55, 1.28));
        weapons(page, times(by, by.muzzle, 1.90, 0.72));
        feelers(page, times(by, by.ears, 2.00, 0.86));
        let eyes = times(by, by.eyes, 1.60, 1.24);
        for eye in page.eyes.iter_mut() {
            eye.size = eye.size.map(|own| own * eyes);
        }
        hind(page, times(by, by.tail, 1.65, 0.88));
        wings(page, times(by, by.neck, 1.60, 0.86));
        heft(page, times(by, by.heft, 1.48, 1.08));
        long(page, times(by, by.long, 1.38, 0.90));
        legs(
            page,
            times(by, by.legs, 1.60, 0.84),
            times(by, 0.0, 1.0, 1.16),
            keeps,
        );
        holds_on(page, &before);
        if let Some(feeler) = &mut page.feeler {
            // Long ones trail over the ground and not under it.
            for at in &mut feeler.at {
                at[1] = at[1].max(0.02 + feeler.thick[0]);
            }
        }
        let taller = super::top(page) / was;
        let fur = times(by, by.fur, 2.1, 1.12) / taller;
        self.shell.hair = self.shell.hair.map(|own| own * fur);
        (self, taller)
    }

    /// The body `share` of the way from this one to `other`: what can only be one or
    /// the other from the nearer.
    pub(in crate::animal) fn crossed(&self, other: &Self, share: f32) -> Self {
        let (near, far, share) = if share > 0.5 {
            (other, self, 1.0 - share)
        } else {
            (self, other, share)
        };
        Self {
            page: near.page.toward(&far.page, share),
            shell: near.shell.toward(&far.shell, share),
        }
    }
}

impl Shell {
    fn toward(mut self, other: &Self, share: f32) -> Self {
        let mix = |a: &mut f32, b: f32| *a += (b - *a) * share;
        mix(&mut self.rough, other.rough);
        for (own, to) in self.hair.iter_mut().zip(other.hair) {
            mix(own, to);
        }
        self
    }
}

/// Numbers that stand for the same on both, brought nearer to each other.
fn mix<const N: usize>(own: &mut [f32; N], to: &[f32; N], share: f32) {
    for (own, to) in own.iter_mut().zip(to) {
        *own += (to - *own) * share;
    }
}

fn mixed(own: &mut Lobe, to: &Lobe, share: f32) {
    mix(&mut own.from, &to.from, share);
    mix(&mut own.to, &to.to, share);
    mix(&mut own.ends, &to.ends, share);
    own.bow += (to.bow - own.bow) * share;
    own.square += (to.square - own.square) * share;
    for (own, to) in own.rows.iter_mut().zip(&to.rows) {
        mix(own, to, share);
    }
}

fn mixed_leg(own: &mut Leg, to: &Leg, share: f32) {
    for (own, to) in own.at.iter_mut().zip(&to.at) {
        mix(own, to, share);
    }
    mix(&mut own.thick, &to.thick, share);
    own.claws += (to.claws - own.claws) * share;
    own.thorns += (to.thorns - own.thorns) * share;
}

impl Page {
    /// This page `share` of the way toward another.
    ///
    /// What stands on a piece is mixed only where both pages have it: the horn of
    /// the one stays the horn it is, on a head on its way to the other's.
    fn toward(mut self, other: &Self, share: f32) -> Self {
        mixed(&mut self.hind, &other.hind, share);
        mixed(&mut self.chest, &other.chest, share);
        let was = self.head.map(|own| own.middle(0.5));
        if let (Some(own), Some(to)) = (&mut self.head, &other.head) {
            mixed(own, to, share);
        }
        let moved = match (was, &self.head) {
            (Some(was), Some(own)) => own.middle(0.5) - was,
            _ => Vec3::ZERO,
        };
        let pairs = usize::from(self.pairs).min(PAIRS);
        let theirs = usize::from(other.pairs);
        for (k, own) in self.legs[..pairs].iter_mut().enumerate() {
            let at = k * (theirs - 1) + (pairs - 1) / 2;
            mixed_leg(own, &other.legs[at / (pairs - 1).max(1)], share);
        }
        if let (Some(own), Some(to)) = (&mut self.arm, &other.arm)
            && std::mem::discriminant(&own.hand) == std::mem::discriminant(&to.hand)
        {
            mixed_leg(&mut own.leg, &to.leg, share);
        }
        match (&mut self.feeler, &other.feeler) {
            (Some(own), Some(to)) => {
                for (own, to) in own.at.iter_mut().zip(&to.at) {
                    mix(own, to, share);
                }
                mix(&mut own.thick, &to.thick, share);
            }
            (Some(own), None) => own.at.iter_mut().for_each(|at| go(at, moved)),
            _ => {}
        }
        match (&mut self.jaw, &other.jaw) {
            (Some(own), Some(to)) => {
                for (own, to) in own.at.iter_mut().zip(&to.at) {
                    mix(own, to, share);
                }
                mix(&mut own.thick, &to.thick, share);
            }
            (Some(own), None) => own.at.iter_mut().for_each(|at| go(at, moved)),
            _ => {}
        }
        for horn in self.horns.iter_mut() {
            // It shrinks on the way to one that has none.
            let less = if other.horns.is_empty() {
                1.0 - share
            } else {
                1.0
            };
            let root = horn.at[0];
            let moved = if horn.on_head { moved } else { Vec3::ZERO };
            for at in &mut horn.at {
                *at = [
                    root[0] + (at[0] - root[0]) * less + moved.y,
                    root[1] + (at[1] - root[1]) * less + moved.z,
                ];
            }
        }
        if let (Some(own), Some(to)) = (&mut self.cases, &other.cases) {
            mixed(&mut own.lobe, &to.lobe, share);
            own.edge += (to.edge - own.edge) * share;
        }
        for (own, to) in self.wings.iter_mut().zip(other.wings.iter()) {
            mix(&mut own.hinge, &to.hinge, share);
            mix(&mut own.size, &to.size, share);
            mix(&mut own.rest, &to.rest, share);
            mix(&mut own.spread, &to.spread, share);
        }
        for (own, to) in self.eyes.iter_mut().zip(other.eyes.iter()) {
            mix(&mut own.at, &to.at, share);
            mix(&mut own.size, &to.size, share);
        }
        self
    }
}

fn go(at: &mut [f32; 3], by: Vec3) {
    *at = (Vec3::from(*at) + by).to_array();
}
