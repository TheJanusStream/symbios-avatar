//! **The sliders: each bends a page as a whole.**
//!
//! A slider never touches one number. Longer legs move the back, the neck, the
//! tail's root and the bend of the hind leg; a longer muzzle moves the eye back
//! along the head. What comes out is a page as any species has one, so whatever
//! reads a page - sculpt, hide, bones, coat - needs to know nothing of them.

use glam::Vec2;
use serde::{Deserialize, Serialize};

use super::build::Animal;
use super::coat::Hair;
use super::page::{NECK, Page, SKULL};
use super::parts::EarSeat;
use super::sculpt::HeadFrame;
use super::species::BARE;
use crate::det::DetMath;

/// The heights at the withers an animal may stand at, in metres: a small cat's
/// and a tall horse's. A mouse is drawn larger than life and an elephant smaller,
/// because all of them share a world with people.
pub const HEIGHTS: (f32, f32) = (0.22, 1.80);

/// How an animal differs from its species: nought everywhere is the species.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Traits {
    /// How young it looks, nought to one: large head and eyes, short muzzle,
    /// round ears, stout legs on large feet.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub young: f32,
    /// How large it is, minus one to one as all that follow.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub size: f32,
    /// How heavy.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub heft: f32,
    /// How long in the body.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub long: f32,
    /// How long in the leg.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub legs: f32,
    /// How long in the neck.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub neck: f32,
    /// How large its head is.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub head: f32,
    /// How long its muzzle is.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub muzzle: f32,
    /// How large its eyes are.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub eyes: f32,
    /// How large its ears are.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub ears: f32,
    /// How long its tail is.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub tail: f32,
    /// How long its hair is.
    #[serde(with = "crate::plan::scaled", skip_serializing_if = "nought")]
    pub fur: f32,
}

// serde hands a field by reference, whatever its size.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn nought(value: &f32) -> bool {
    *value == 0.0
}

impl Traits {
    /// Every slider but youth, each minus one to one, in the order a share code
    /// has them.
    pub(crate) fn sliders(&mut self) -> [&mut f32; 11] {
        [
            &mut self.size,
            &mut self.heft,
            &mut self.long,
            &mut self.legs,
            &mut self.neck,
            &mut self.head,
            &mut self.muzzle,
            &mut self.eyes,
            &mut self.ears,
            &mut self.tail,
            &mut self.fur,
        ]
    }

    /// Nothing changed, each slider that shapes a face at both its ends, and
    /// some of those together.
    #[cfg(test)]
    pub(crate) fn ends_of_the_face() -> Vec<Self> {
        let none = Self::default;
        let mut all = vec![none()];
        all.push(Self {
            young: 1.0,
            ..none()
        });
        for end in [-1.0, 1.0] {
            all.extend([
                Self {
                    head: end,
                    ..none()
                },
                Self {
                    muzzle: end,
                    ..none()
                },
                Self {
                    eyes: end,
                    ..none()
                },
                Self {
                    young: 1.0,
                    muzzle: -end,
                    eyes: end,
                    ..none()
                },
            ]);
        }
        all
    }

    /// The factor of one slider that reaches `most` and one over it, and of
    /// youth, which reaches `young`.
    fn times(&self, slider: f32, most: f32, young: f32) -> f32 {
        most.det_powf(slider) * young.det_powf(self.young)
    }
}

impl Animal {
    /// The same animal, bent by its sliders.
    #[must_use]
    pub fn bent(mut self, by: &Traits) -> Self {
        if let Some(bird) = self.bird {
            let (bird, taller) = bird.bent(by);
            self.bird = Some(bird);
            self.tall =
                (self.tall * by.times(by.size, 1.7, 0.78) * taller).clamp(HEIGHTS.0, HEIGHTS.1);
            return self;
        }
        if let Some(bug) = self.bug {
            let (bug, taller) = bug.bent(by);
            self.bug = Some(bug);
            self.tall =
                (self.tall * by.times(by.size, 1.7, 0.78) * taller).clamp(HEIGHTS.0, HEIGHTS.1);
            return self;
        }
        let on_two = self.on_two();
        let page = &mut self.page;
        let stout = stoutness(page).map(|(own, height)| *own / height);
        let low = lowest(page);
        let hung = page.tail.map(|row| row[0]);
        // An ear that is a fan already, an elephant's, does not keep up with a
        // young one's head: it would cover the animal to the hips.
        let fan = ((page.ears[3] - 0.65) / 0.30).clamp(0.0, 1.0);
        // A dinosaur has its own share of a child's face.
        let childish = self.scaled.and_then(|own| own.dino);
        let [large, wide_eyed] = childish.map_or([1.62, 1.34], |own| own.childish);
        muzzle(page, by.times(by.muzzle, 1.8, 0.50));
        dome(page, by.young);
        head(page, by.times(by.head, 1.8, large));
        page.eye[3] *= by.times(by.eyes, 1.55, wide_eyed);
        eyes(page, by.young);
        page.eye[3] = held_back(page.eye[3]);
        ears(page, by.times(by.ears, 2.1, 0.92), by.young);
        page.ears[3] *= 1.0 - 0.26 * fan * by.young;
        neck(page, by.times(by.neck, 2.1, 0.62));
        heft(page, by.times(by.heft, 1.75, 1.10), low);
        if let Some(own) = childish {
            crate::animal::scaled::dino::childlike(page, own, by.young);
        }
        long(
            page,
            by.times(by.long, 1.6, childish.map_or(0.86, |_| 0.74)),
        );
        // The long toes of one on its hind legs are large enough as they are.
        page.foot *= by.times(by.heft, 1.2, if on_two { 1.04 } else { 1.30 });
        for radius in page.arm[..3].iter_mut().chain(&mut page.leg[..3]) {
            *radius *= by.times(0.0, 1.0, childish.map_or(1.25, |_| 1.04));
        }
        let taller = if on_two {
            legs_of_two(page, by.times(by.legs, 1.45, 0.80))
        } else {
            legs(page, by.times(by.legs, 1.8, 0.74))
        };
        off_the_ground(page, stout);
        // What stands on a pig or an elephant is no fur: made longer it is a
        // patch here and there.
        let bare = self.scaled.is_none() && self.hair.body < BARE;
        let fur = if bare { 0.0 } else { by.fur };
        self.hair = hair(&self.hair, by.times(fur, 2.3, 1.12) / taller);
        // A lion's mane comes with the years.
        self.hair.mane *= 1.0 - by.young;
        self.young = by.young;
        // One whose legs stand out to the side carries its belly low.
        let sprawls = self.scaled.is_some() && page.fore[2][2] > 0.4;
        clear(
            page,
            self.hair.belly,
            if sprawls { 0.12 } else { low.min(TROTTING) },
        );
        tail(page, by.times(by.tail, 1.9, 0.68), self.hair.tail, &hung);
        if childish.is_some() {
            crate::animal::scaled::dino::head_up(page);
        }
        self.tall = (self.tall * by.times(by.size, 1.7, 0.78) * taller).clamp(HEIGHTS.0, HEIGHTS.1);
        self
    }

    /// The animal `share` of the way from this one to `other`: its measures
    /// between the two, what can only be one or the other from the nearer.
    #[must_use]
    pub fn crossed(mut self, other: &Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        self.page = self.page.toward(&other.page, share);
        self.tall = mix(self.tall, other.tall);
        for (mine, theirs) in self.iris.iter_mut().zip(&other.iris) {
            for (mine, theirs) in mine.iter_mut().zip(theirs) {
                *mine = mix(*mine, *theirs);
            }
        }
        self.hair = Hair {
            body: mix(self.hair.body, other.hair.body),
            ruff: mix(self.hair.ruff, other.hair.ruff),
            belly: mix(self.hair.belly, other.hair.belly),
            tail: mix(self.hair.tail, other.hair.tail),
            legs: mix(self.hair.legs, other.hair.legs),
            face: mix(self.hair.face, other.hair.face),
            ears: mix(self.hair.ears, other.hair.ears),
            mane: mix(self.hair.mane, other.hair.mane),
            plumes: mix(self.hair.plumes, other.hair.plumes),
            scaled: mix(self.hair.scaled, other.hair.scaled),
        };
        if let (Some(mine), Some(theirs)) = (&mut self.bird, &other.bird) {
            let page = mine.page.toward(&theirs.page, share);
            if share > 0.5 {
                *mine = *theirs;
            }
            mine.page = page;
        }
        if let (Some(mine), Some(theirs)) = (&self.bug, &other.bug) {
            self.bug = Some(mine.crossed(theirs, share));
        }
        self.scaled = match (self.scaled, other.scaled) {
            (Some(mine), Some(theirs)) => Some(mine.crossed(&theirs, share)),
            (mine, _) => mine,
        };
        if share > 0.5 {
            self.pupil = other.pupil;
            self.foot = other.foot;
            self.fore = other.fore;
            self.born = other.born;
            self.nose = other.nose;
        }
        self
    }
}

fn hair(own: &Hair, by: f32) -> Hair {
    Hair {
        body: own.body * by,
        ruff: own.ruff * by,
        belly: own.belly * by,
        tail: own.tail * by,
        legs: own.legs * by,
        face: own.face * by,
        ears: own.ears * by,
        mane: own.mane * by,
        ..*own
    }
}

/// Draws the muzzle out before the eye, and measures the head anew: a page has
/// everything in shares of the head's length.
fn muzzle(page: &mut Page, by: f32) {
    let eye = page.eye[0];
    let last = page.skull[SKULL - 1][0];
    let grown = (eye + (last - eye) * by) / last;
    for row in &mut page.skull {
        if row[0] > eye {
            row[0] = eye + (row[0] - eye) * by;
        }
        for own in &mut row[..5] {
            *own /= grown;
        }
    }
    for own in [0, 2, 3] {
        page.eye[own] /= grown;
    }
    for own in page.nose.iter_mut().chain(&mut page.ears[..5]) {
        *own /= grown;
    }
    page.head[3] *= grown;
}

/// Rounds the brain's part of the skull and the cheeks, as the young have them.
fn dome(page: &mut Page, young: f32) {
    let eye = page.eye[0];
    for row in &mut page.skull {
        let back = 1.0 - (row[0] / eye).min(1.0).det_powf(3.0);
        row[2] *= 1.0 + 0.26 * young * back;
        row[4] *= 1.0 + 0.14 * young * back;
    }
}

/// Makes the head larger, with the neck that carries it.
fn head(page: &mut Page, by: f32) {
    page.head[3] *= by;
    for (i, row) in page.neck.iter_mut().enumerate() {
        let own = by.det_powf(0.8 * i as f32 / (NECK - 1) as f32);
        for reach in &mut row[2..] {
            *reach *= own;
        }
    }
}

/// The radius of a globe that would be `own` in shares of the head: past what
/// the largest eyes have it grows ever less, or the two would meet in the nose.
fn held_back(own: f32) -> f32 {
    const LARGE: f32 = 0.10;
    let over = (own - LARGE).max(0.0);
    own - over + over / (1.0 + over / 0.045)
}

/// Opens the eyes wide under a smooth brow, a little lower in the face.
fn eyes(page: &mut Page, young: f32) {
    page.brow *= 1.0 - 0.85 * young;
    page.lids[0] += (-9.0 - page.lids[0]) * young;
    page.lids[1] += (15.0 - page.lids[1]) * young;
    page.lids[2] += (9.0 - page.lids[2]) * young;
    page.eye[2] -= 0.022 * young;
    page.eye[1] -= 0.22 * young;
}

fn ears(page: &mut Page, by: f32, young: f32) {
    page.ears[3] *= by;
    page.ears[4] *= by.det_powf(0.55);
    page.lobe[0] += (1.0 - page.lobe[0]) * 0.5 * young;
}

/// How thick the limbs are for the height they are at: wrist and knuckle of
/// the foreleg, calf, hock and knuckle of the hind leg.
fn stoutness(page: &mut Page) -> [(&mut f32, f32); 5] {
    let [.., wrist, knuckle] = page.fore.map(|row| row[0]);
    let [_, stifle, hock, toe, _] = page.hind.map(|row| row[0]);
    let [_, a, b, ..] = &mut page.arm;
    let [c, d, e, ..] = &mut page.leg;
    let calf = stifle + (hock - stifle) * 0.30;
    [(a, wrist), (b, knuckle), (c, calf), (d, hock), (e, toe)]
}

/// Keeps short stout legs from swelling into the ground: past a share of the
/// height it is at, or past what the species itself has, a limb grows ever less.
fn off_the_ground(page: &mut Page, species: [f32; 5]) {
    const MOST: [f32; 5] = [0.58, 0.92, 0.42, 0.50, 0.92];
    for ((own, height), (most, species)) in
        stoutness(page).into_iter().zip(MOST.iter().zip(species))
    {
        let free = species.max(most * 0.72) * height;
        let over = (*own - free).max(0.0);
        *own -= over - over / (1.0 + over / (most * height - free).max(1e-4));
    }
}

/// How low a species' own belly hangs.
fn lowest(page: &Page) -> f32 {
    page.trunk.iter().map(|row| row[2]).fold(f32::MAX, f32::min)
}

/// How high a belly has to be at least: a trotting trunk goes a fifth of its height
/// down for its legs to reach.
const TROTTING: f32 = 0.24;

/// Keeps a belly and its hair off the ground, and ears that would hang into it.
///
/// `trotting` is how low it may be for its gait: [`TROTTING`], or less where a
/// species' own is lower, as a hedgehog's, whose gait heeds it.
fn clear(page: &mut Page, belly: f32, trotting: f32) {
    const LOW: f32 = 0.06;
    for row in &mut page.trunk {
        let least = (LOW + belly).max(trotting);
        row[2] = row[2].max(least).min(row[1] - 0.1);
    }
    // A head carried low comes up with the end of its neck before its chin
    // would plough the ground.
    let head = HeadFrame::of(page);
    let chin = page
        .skull
        .iter()
        .map(|&[along, middle, _, down, ..]| head.at(0.0, middle - down, along).y)
        .fold(f32::MAX, f32::min);
    let up = (LOW + 0.02 - chin).max(0.0);
    if up > 0.0 {
        for (i, row) in page.neck.iter_mut().enumerate() {
            row[0] += up * i as f32 / (NECK - 1) as f32;
        }
        page.head[0] += up;
    }
    let seat = EarSeat::of(page);
    let [root, tip] = [0.0, 1.0].map(|t| seat.middle(t).y);
    if tip < LOW {
        page.ears[3] *= ((root - LOW) / (root - tip)).max(0.1);
    }
}

/// How far from the line between its ends a neck that is drawn out may hang, in
/// its own depth there: further off it would come apart.
const HANGS: f32 = 1.25;

/// Draws the neck out from the chest; the head goes with its end.
fn neck(page: &mut Page, by: f32) {
    let [y, z, ..] = page.neck[0];
    let end = page.neck[NECK - 1];
    let from = Vec2::new(y, z);
    let run = (Vec2::new(end[0], end[1]) - from).normalize_or(Vec2::X);
    for row in &mut page.neck {
        let at = Vec2::new(row[0], row[1]) - from;
        let along = run * at.dot(run);
        // Only a camel's hangs so far that it is drawn out straighter.
        let hangs = at - along;
        let most = HANGS * row[2].min(row[3]) / hangs.length().max(1e-4);
        if by > most.max(1.0) {
            let at = from + along * by + hangs * most.max(1.0);
            [row[0], row[1]] = [at.x, at.y];
        } else {
            row[0] = y + (row[0] - y) * by;
            row[1] = z + (row[1] - z) * by;
        }
    }
    page.head[0] += page.neck[NECK - 1][0] - end[0];
    page.head[1] += page.neck[NECK - 1][1] - end[1];
}

/// Makes it heavier: wide and deep in the trunk, thick in limb and neck, and
/// the legs stand as much further out.
fn heft(page: &mut Page, by: f32, low: f32) {
    let lesser = by.det_powf(0.55);
    let thin = *page;
    for row in &mut page.trunk {
        row[3] *= by;
        let deep = row[1] - row[2];
        row[2] = (row[1] - deep * by.det_powf(0.45)).max(low.min(0.16));
    }
    for row in page.fore.iter_mut().chain(&mut page.hind) {
        let wide = thin.trunk_at(row[1])[3];
        row[2] += wide * (by - 1.0) * 0.8;
    }
    for row in &mut page.neck {
        for reach in &mut row[2..] {
            *reach *= lesser;
        }
    }
    for own in page.arm.iter_mut().chain(&mut page.leg) {
        *own *= lesser;
    }
    for row in &mut page.skull {
        row[4] *= by.det_powf(0.22);
    }
    for row in &mut page.tail {
        row[2] *= by.det_powf(0.3);
    }
    page.soft *= by;
}

/// Draws the trunk out behind the shoulders, and the hindquarters go back.
fn long(page: &mut Page, by: f32) {
    let back = |z: f32| if z < 0.0 { z * by } else { z };
    for row in &mut page.trunk {
        row[0] = back(row[0]);
    }
    let (hip, root) = (page.hind[0][1], page.tail[0][1]);
    let behind = [hip, root].map(|z| back(z) - z);
    for row in &mut page.hind {
        row[1] += behind[0];
    }
    for row in &mut page.tail {
        row[1] += behind[1];
    }
}

/// Draws the tail out; one that would lie on the ground bends to run along
/// above it, clear of it by its hair. `hung` is how high its species carries it,
/// before the legs took it down with them.
fn tail(page: &mut Page, by: f32, hair: f32, hung: &[f32]) {
    let [root, back, _] = page.tail[0];
    for (row, &hung) in page.tail.iter_mut().zip(hung) {
        row[2] *= by.det_powf(0.3);
        // How far the ground keeps a point up.
        let kept = |y: f32| {
            let off = y - row[2] - hair;
            0.5 * ((off * off + 0.03).sqrt() - off)
        };
        let y = root + (row[0] - root) * by;
        // What the species' own is kept up by is in its height already, and
        // counts the less the lower the tail comes.
        let up = (kept(y) - kept(hung) * (y / hung).clamp(0.0, 1.0)).max(0.0);
        row[0] = y + up;
        row[1] = back + (row[1] - back) * by - up;
    }
}

/// Draws the legs out between knuckle and elbow and sets everything above on
/// them, then measures the page anew by its new height at the withers. Gives
/// back how much taller the animal is.
fn legs(page: &mut Page, by: f32) -> f32 {
    let (elbow, low) = (page.fore[2][0], page.fore[4][0]);
    let rise = (elbow - low) * (by - 1.0);
    let lift = |y: f32| {
        if y < low {
            y
        } else {
            low + (y.min(elbow) - low) * by + (y - elbow).max(0.0)
        }
    };
    for row in &mut page.trunk {
        row[1] += rise;
        row[2] += rise;
    }
    for row in &mut page.neck {
        row[0] += rise;
    }
    page.head[0] += rise;
    for row in &mut page.fore {
        row[0] = lift(row[0]);
    }
    let stifle = page.hind[1][1];
    let bend = by.det_powf(0.6);
    for (i, row) in page.hind.iter_mut().enumerate() {
        row[0] = lift(row[0]);
        if i == 2 || i == 3 {
            row[1] = stifle + (row[1] - stifle) * bend;
        }
    }
    for row in &mut page.tail {
        row[0] = lift(row[0]);
    }
    let taller = 1.0 + rise;
    page.measured(1.0 / taller);
    taller
}

/// The same for one that walks on its hind legs: they are drawn out between
/// knuckle and stifle, and arms and all go up with the trunk.
fn legs_of_two(page: &mut Page, by: f32) -> f32 {
    let (stifle, low) = (page.hind[1], page.hind[3][0]);
    let rise = (stifle[0] - low) * (by - 1.0);
    for row in &mut page.trunk {
        row[1] += rise;
        row[2] += rise;
    }
    let up = page.neck.iter_mut().map(|row| &mut row[0]);
    let up = up.chain(page.fore.iter_mut().map(|row| &mut row[0]));
    let up = up.chain(page.tail.iter_mut().map(|row| &mut row[0]));
    for y in up.chain([&mut page.head[0]]) {
        *y += rise;
    }
    let bend = by.det_powf(0.6);
    for (i, row) in page.hind.iter_mut().enumerate() {
        if i == 2 || i == 3 {
            row[0] = low + (row[0] - low) * by;
            row[1] = stifle[1] + (row[1] - stifle[1]) * bend;
        } else {
            row[0] += rise;
        }
    }
    let taller = 1.0 + rise;
    page.measured(1.0 / taller);
    taller
}

impl Page {
    /// Every length that is a share of the withers' height, times `by`.
    fn measured(&mut self, by: f32) {
        let lengths = self
            .trunk
            .iter_mut()
            .flat_map(|row| &mut row[..4])
            .chain(self.neck.iter_mut().flatten())
            .chain(self.fore.iter_mut().flatten())
            .chain(self.hind.iter_mut().flatten())
            .chain(&mut self.arm)
            .chain(&mut self.leg)
            .chain(self.tail.iter_mut().flatten())
            .chain([&mut self.foot]);
        for own in lengths {
            *own *= by;
        }
        self.head[0] *= by;
        self.head[1] *= by;
        self.head[3] *= by;
    }
}

#[cfg(test)]
mod tests {
    use super::super::species;
    use super::*;

    #[test]
    fn nought_everywhere_is_the_species() {
        for own in &species::ALL {
            let plain = Animal::of(own, &own.coats[0]);
            let bent = plain.bent(&Traits::default());
            for (a, b) in plain
                .page
                .trunk
                .iter()
                .flatten()
                .zip(bent.page.trunk.iter().flatten())
            {
                assert!((a - b).abs() < 1e-5, "{}: {a} against {b}", own.name);
            }
            assert!((plain.tall - bent.tall).abs() < 1e-5, "{}", own.name);
        }
    }

    /// A shaggy wolf made a pig is a pig: the slider stays where it was, and there
    /// is no fur for it to lengthen.
    #[test]
    fn a_bare_skin_stays_bare() {
        let shaggy = Traits {
            fur: 1.0,
            ..Traits::default()
        };
        let longer = |own: &species::Species| {
            let plain = Animal::of(own, &own.coats[0]);
            plain.bent(&shaggy).hair != plain.bent(&Traits::default()).hair
        };
        let bare = ["pig", "elephant", "rhinoceros", "hippopotamus"];
        for name in bare {
            assert!(!longer(species::named(name).expect(name)), "{name}");
        }
        for name in ["wolf", "wild boar", "mammoth"] {
            assert!(longer(species::named(name).expect(name)), "{name}");
        }
    }
}
