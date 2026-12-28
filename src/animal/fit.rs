//! The hide stretched over an animal.
//!
//! Every point knows what holds it, and what holds it says where on the
//! neutral animal it lies: so far along the trunk's sections and so far out in
//! them, so far down a bone, so far along the skull. The same place on the
//! other animal's page is where it goes, a point between two parts between the
//! two; and from there it is pulled onto that animal's own skin. The nose is
//! carried over whole and so is what lies round an eye.
//!
//! **A lid is its globe's.** Its edge and its inside are carried by the eye
//! alone, and never pulled onto a skin: the closed skin over an eye is as thick
//! as the brow, which is another on every page, and a lid that kept its depth
//! under it sank into the globe or stood off it. The lips are found again on
//! each page as the line where they meet, and their insides made from it.

use glam::{Quat, Vec3};

use super::bones::skeleton;
use super::face::Face;
use super::hide::{Hide, LIDS, NEUTRAL, Openings, neutral_rig};
use super::page::{NECK, Page, SKULL, TRUNK};
use super::sculpt::{HeadFrame, Sculpt, along, lips_at, mouth_corner, nose_at};
use crate::plan::Zone;
use crate::rig::Rig;

/// How often a point is pulled onto the skin.
const PULLS: usize = 5;

/// How often the skin is evened out once it lies on its animal.
const EVENED: usize = 6;
/// How often once more round the eyes, and how often after that close to them.
const ROUND_EYES: [usize; 2] = [9, 9];

/// How deep under the skin the inside of a lip lies at the least, in shares of
/// the head.
const BEHIND: f32 = 0.004;

/// The hide on one animal, the withers one high.
#[derive(Clone, Debug)]
pub struct Fitted {
    /// Where every point of [`Hide::points`] lies.
    pub points: Vec<Vec3>,
    /// Which way the skin faces there.
    pub normals: Vec<Vec3>,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where `at` lies between the ascending `keys`: a whole number for each and
/// the share of the way to the next, going on evenly past both ends.
fn between(keys: impl ExactSizeIterator<Item = f32> + Clone, at: f32) -> (usize, f32) {
    let last = keys.len() - 1;
    let after = keys
        .clone()
        .position(|key| key >= at)
        .unwrap_or(last)
        .max(1);
    let key = |i: usize| keys.clone().nth(i).unwrap_or_default();
    let (a, b) = (key(after - 1), key(after));
    (after - 1, (at - a) / (b - a))
}

fn mixed<const N: usize>(rows: &[[f32; N]], (i, share): (usize, f32)) -> [f32; N] {
    std::array::from_fn(|c| rows[i][c] + (rows[i + 1][c] - rows[i][c]) * share)
}

/// Like [`mixed`], but a size is held at its last beyond the ends.
fn held<const N: usize>(rows: &[[f32; N]], (i, share): (usize, f32)) -> [f32; N] {
    mixed(rows, (i, share.clamp(0.0, 1.0)))
}

pub(super) fn trunk(from: &Page, to: &Page, at: Vec3) -> Vec3 {
    let keys = |page: &Page| page.trunk.map(|row| row[0]);
    let place = between(keys(from).into_iter(), at.z);
    debug_assert!(place.0 < TRUNK - 1);
    let ([_, top, bottom, wide, widest], [_, top2, bottom2, wide2, widest2]) =
        (held(&from.trunk, place), held(&to.trunk, place));
    let (middle, middle2) = (
        bottom + (top - bottom) * widest,
        bottom2 + (top2 - bottom2) * widest2,
    );
    let high = if at.y > middle {
        (top2 - middle2) / (top - middle)
    } else {
        (middle2 - bottom2) / (middle - bottom)
    };
    Vec3::new(
        at.x * wide2 / wide,
        middle2 + (at.y - middle) * high,
        mixed(&to.trunk, place)[0],
    )
}

/// The frame a neck's sections stand in: its root, and the turn that lays the
/// y axis along it.
fn neck_frame(page: &Page) -> (Vec3, Quat) {
    let end = |[y, z, ..]: [f32; 5]| Vec3::new(0.0, y, z);
    let from = end(page.neck[0]);
    (from, along(end(page.neck[NECK - 1]) - from))
}

pub(super) fn neck(from: &Page, to: &Page, at: Vec3) -> Vec3 {
    let own = |page: &Page| {
        let (root, turn) = neck_frame(page);
        page.neck.map(|[y, z, nape, throat, wide]| {
            let at = turn.inverse() * (Vec3::new(0.0, y, z) - root);
            [at.y, at.z, nape, throat, wide]
        })
    };
    let ((root, turn), (root2, turn2)) = (neck_frame(from), neck_frame(to));
    let (rows, rows2) = (own(from), own(to));
    let p = turn.inverse() * (at - root);
    let place = between(rows.map(|row| row[0]).into_iter(), p.y);
    let ([_, z, nape, throat, wide], [_, z2, nape2, throat2, wide2]) =
        (held(&rows, place), held(&rows2, place));
    let deep = if p.z > z {
        throat2 / throat
    } else {
        nape2 / nape
    };
    let on = Vec3::new(
        p.x * wide2 / wide,
        mixed(&rows2, place)[0],
        z2 + (p.z - z) * deep,
    );
    root2 + turn2 * on
}

/// A thing carried over whole within a reach: where it is on both, how it is
/// turned on both, and how much larger it is on the second.
struct Carried {
    at: [Vec3; 2],
    turn: [Quat; 2],
    grown: Vec3,
    /// Whole within the first, gone past the second.
    reach: [f32; 2],
}

/// What carries the skull over: in shares of the head, across, up and along.
pub(super) struct Skull {
    frames: [HeadFrame; 2],
    from: Page,
    to: Page,
    eye: Carried,
    nose: Carried,
    corner: [f32; 2],
}

impl Skull {
    pub(super) fn of(from: &Page, to: &Page) -> Self {
        let eye = |page: &Page| Vec3::new(page.eye_out(), page.eye[2], page.eye[0]);
        // In the head's own shares z runs along and y up, so a gaze turned
        // outward turns about y.
        let gaze = |page: &Page| {
            crate::det::Rot::y(page.eye[4].to_radians())
                * crate::det::Rot::z(page.lids[0].to_radians())
        };
        let nose = |page: &Page| {
            let [up, along] = nose_at(page);
            Vec3::new(0.0, up, along)
        };
        let size = |page: &Page| {
            let [wide, high] = page.nose;
            // One that stands out little is not carried far back either.
            let deep = high * page.muzzle[4].max(0.4);
            Vec3::new(wide, high, deep).max(Vec3::splat(0.03))
        };
        Self {
            frames: [HeadFrame::of(from), HeadFrame::of(to)],
            from: *from,
            to: *to,
            eye: Carried {
                at: [eye(from), eye(to)],
                turn: [gaze(from), gaze(to)],
                grown: Vec3::splat(to.eye[3] / from.eye[3]),
                reach: [from.eye[3] * 1.5, from.eye[3] * 3.6],
            },
            nose: Carried {
                at: [nose(from), nose(to)],
                turn: [Quat::IDENTITY; 2],
                grown: size(to) / size(from),
                reach: [from.nose[0] * 1.2, from.nose[0] * 2.6],
            },
            corner: [mouth_corner(from), mouth_corner(to)],
        }
    }

    /// How far along the second head what lies at `along` the first goes: the
    /// back to the back, the eye to the eye, the lips' corner to the lips'
    /// corner and the nose to the nose.
    fn along(&self, along: f32) -> f32 {
        let marks = |page: &Page| {
            [
                0.0,
                page.eye[0],
                mouth_corner(page),
                page.skull[SKULL - 1][0],
            ]
        };
        let (from, to) = (marks(&self.from), marks(&self.to));
        let (i, share) = between(from.into_iter(), along);
        to[i] + (to[i + 1] - to[i]) * share
    }

    /// Section by section, without what is carried whole.
    fn plain(&self, p: Vec3) -> Vec3 {
        let tip = self.from.skull[SKULL - 1][0];
        let to = self.along(p.z);
        let [_, y, up, down, wide, _] = self.from.skull_at(p.z);
        let [_, y2, up2, down2, wide2, _] = self.to.skull_at(to);
        let along = if p.z > tip {
            self.to.skull[SKULL - 1][0] + (p.z - tip) * self.to.snout() / self.from.snout()
        } else if p.z < 0.0 {
            p.z * down2 / down
        } else {
            to
        };
        let high = if p.y > y { up2 / up } else { down2 / down };
        Vec3::new(p.x * wide2 / wide, y2 + (p.y - y) * high, along)
    }

    /// Where a place of the first head lies on the second.
    pub(super) fn over(&self, at: Vec3) -> Vec3 {
        let side = if at.x < 0.0 { -1.0 } else { 1.0 };
        let mut p = self.frames[0].local(at);
        p.x *= side;
        let mut to = self.plain(p);
        // The mouth's line goes to the mouth's line, or the lips would not meet
        // on it.
        let line = lips_at(&self.from, p.x, p.z.max(self.corner[0]));
        let own = lips_at(&self.to, to.x, to.z.max(self.corner[1]))
            - self.plain(Vec3::new(0.0, line, p.z)).y;
        to.y += own
            * (1.0 - ease((p.y - line).abs() / 0.12))
            * ease((p.z - self.corner[0] + 0.12) / 0.12);
        for (i, thing) in [&self.nose, &self.eye].into_iter().enumerate() {
            let far = (p - thing.at[0]).length();
            let mut share = 1.0 - ease((far - thing.reach[0]) / (thing.reach[1] - thing.reach[0]));
            if i == 0 {
                // The lips below it go with the mouth.
                share *= ease((p.y - line - 0.015) / 0.05);
            }
            if share > 0.0 {
                let own = thing.turn[0].inverse() * (p - thing.at[0]) * thing.grown;
                to = to.lerp(thing.at[1] + thing.turn[1] * own, share);
            }
        }
        to.x *= side;
        self.frames[1].at(to.x, to.y, to.z)
    }
}

/// How a bone's flesh is carried over: by the bone's own length and girth.
pub(super) struct Bone {
    ends: [[Vec3; 2]; 2],
    turns: [Quat; 2],
    girth: [f32; 2],
}

impl Bone {
    pub(super) fn of(rigs: [&Rig; 2], joint: usize, end: usize) -> Self {
        let ends = rigs.map(|rig| [joint, end].map(|j| rig.joints[j].position));
        let grown = [joint, end].map(|j| rigs[1].joints[j].radius / rigs[0].joints[j].radius);
        Self {
            ends,
            turns: ends.map(|[a, b]| along(b - a)),
            girth: grown,
        }
    }

    pub(super) fn over(&self, at: Vec3) -> Vec3 {
        let [[a, b], [a2, b2]] = self.ends;
        let own = self.turns[0].inverse() * (at - a);
        let share = own.y / a.distance(b);
        let wide = self.girth[0] + (self.girth[1] - self.girth[0]) * share.clamp(0.0, 1.0);
        // Past an end the flesh goes on by its girth, not by the bone's length.
        let long = a2.distance(b2);
        let on = if share < 0.0 {
            own.y * wide
        } else if share > 1.0 {
            long + (own.y - a.distance(b)) * wide
        } else {
            share * long
        };
        a2 + self.turns[1] * Vec3::new(own.x * wide, on, own.z * wide)
    }
}

/// The step that takes a place onto a skin it lies `off` outside of, where that
/// falls off by `slope`.
fn onto(slope: Vec3, off: f32) -> Vec3 {
    slope * (off / slope.length_squared().max(0.25))
}

impl Hide {
    /// Evens the skin out over the animal it lies on, as it was even on the one
    /// it was cut from: where two parts of a body meet in another way than
    /// there, points come to lie too close or pass each other. The edges of the
    /// lids and the lips stay where they are.
    fn spread(&self, half: &mut [Vec3], sculpt: &Sculpt) {
        let moved = |from: &[Vec3], point: usize, slope: Vec3, much: f32| {
            let at = from[point];
            let round = self.around[point].iter();
            let middle: Vec3 = round.map(|&(k, own)| from[usize::from(k)] * own).sum();
            let out = slope.normalize_or_zero();
            let step = middle - at;
            let mut to = at + (step - out * step.dot(out)) * much;
            to -= onto(slope, sculpt.skin(to)).clamp_length_max(0.02);
            if self.points[point].x == 0.0 {
                to.x = 0.0;
            }
            to
        };
        for _ in 0..EVENED {
            let from = self.whole(half);
            for (point, to) in half.iter_mut().enumerate().take(self.openings.first) {
                *to = moved(&from, point, sculpt.skin_slope(from[point]), 0.6);
            }
        }
        // An eye is carried whole, and what lies round it may be half as far
        // from the nose as it was, or turned another way: there it takes longer.
        // Each point sees where those before it have gone already and goes a
        // little further than it is drawn, which takes a third of the rounds.
        let mut all = self.whole(half);
        let mut slopes = vec![Vec3::ZERO; self.by_eye.len()];
        for round in 0..ROUND_EYES[0] + ROUND_EYES[1] {
            // The nearest need the most, and as many would drag what lies beside
            // the nose over it.
            let many = if round < ROUND_EYES[0] {
                self.by_eye.len()
            } else {
                self.by_eye.len() / 3
            };
            for (&point, slope) in self.by_eye[..many].iter().zip(&mut slopes) {
                let point = usize::from(point);
                // Which way the skin faces changes little from round to round.
                if round % 3 == 0 {
                    *slope = sculpt.skin_slope(all[point]);
                }
                let to = moved(&all, point, *slope, 1.3);
                all[point] = to;
                let twin = usize::from(self.twins[point]);
                if twin != point {
                    all[twin] = Vec3::new(-to.x, to.y, to.z);
                }
            }
        }
        half.copy_from_slice(&all[..half.len()]);
        // Where the skin turns sharply, before an eye, that leaves some off it.
        for (point, to) in half.iter_mut().enumerate().take(self.openings.first) {
            for _ in 0..2 {
                let off = sculpt.skin(*to);
                if off.abs() < 0.003 {
                    break;
                }
                *to -= onto(sculpt.skin_slope(*to), off).clamp_length_max(0.02);
                if self.points[point].x == 0.0 {
                    to.x = 0.0;
                }
            }
        }
    }
}

/// The points of the lids and the lips on an animal, given where every place
/// of the neutral one is carried.
fn opened(
    openings: Openings,
    sculpt: &Sculpt,
    place: impl Fn(usize) -> Vec3,
) -> impl Iterator<Item = Vec3> {
    let hide = Hide::get();
    let (from, to) = (Face::of(&NEUTRAL), sculpt.face);
    let lids = openings
        .lids()
        .map(move |point| to.to_eye(from.from_eye(hide.points[point])));
    let line: Vec<Vec3> = (0..openings.line)
        .map(|i| {
            let mut at = place(openings.lip(i, true));
            if i + 1 == openings.line {
                at.x = 0.0;
            }
            to.onto_lips(at, i == 0, &|at| sculpt.skin(at))
        })
        .collect();
    let mut within = to.mouth(&line);
    // Where the jaw is bent short its sides draw in behind the lips' corner,
    // and what is folded in there is taken along.
    for at in &mut within {
        for _ in 0..3 {
            let over = sculpt.skin(*at) + BEHIND * to.head.long();
            if over <= 0.0 {
                break;
            }
            let middle = at.x == 0.0;
            *at -= onto(sculpt.skin_slope(*at), over).clamp_length_max(0.02);
            at.x = if middle { 0.0 } else { at.x.max(0.0) };
        }
    }
    let lower = line[1..].to_vec();
    lids.chain(line).chain(lower).chain(within)
}

impl Fitted {
    /// The hide on the animal of a page.
    ///
    /// # Panics
    ///
    /// Never: every page's skeleton rigs.
    #[must_use]
    pub fn of(page: &Page, hoofed: bool) -> Self {
        let hide = Hide::get();
        let first = neutral_rig();
        let second = Rig::from_skeleton(&skeleton(page, 1.0, hoofed)).expect("a page rigs");
        let sculpt = Sculpt::of(page, hoofed);
        let head = Skull::of(&NEUTRAL, page);
        let bones: Vec<Option<Bone>> = (0..LIDS)
            .map(|joint| {
                let limb = first.joints[joint].zone.limb();
                let end = (0..LIDS).find(|&end| first.joints[end].parent == Some(joint))?;
                (limb.is_some() || first.joints[joint].zone == Zone::Tail)
                    .then(|| Bone::of([&first, &second], joint, end))
            })
            .collect();
        let place = |point: usize| {
            let at = hide.points[point];
            let mut to = Vec3::ZERO;
            for own in hide.holds[point].iter().filter(|own| own.weight > 0.0) {
                let joint = usize::from(own.joint);
                let zone = if joint >= LIDS {
                    Zone::Head
                } else {
                    first.joints[joint].zone
                };
                to += own.weight
                    * match (zone, bones.get(joint).and_then(Option::as_ref)) {
                        (_, Some(bone)) => bone.over(at),
                        (Zone::Head, _) => head.over(at),
                        (Zone::Neck, _) => neck(&NEUTRAL, page, at),
                        _ => trunk(&NEUTRAL, page, at),
                    };
            }
            to
        };
        let openings = hide.openings;
        let mut half: Vec<Vec3> = (0..openings.first)
            .map(|point| {
                let mut to = place(point);
                for _ in 0..PULLS {
                    let off = sculpt.skin(to);
                    if off.abs() < 5e-5 {
                        break;
                    }
                    to -= onto(sculpt.skin_slope(to), off).clamp_length_max(0.05);
                }
                if hide.points[point].x == 0.0 {
                    to.x = 0.0;
                }
                to
            })
            .collect();
        half.extend(opened(openings, &sculpt, place));
        hide.spread(&mut half, &sculpt);
        let points = hide.whole(&half);
        let mut normals = vec![Vec3::ZERO; points.len()];
        for corners in &hide.triangles {
            let t = corners.map(|corner| usize::from(hide.corners[corner as usize].point));
            let [a, b, c] = t.map(|k| points[k]);
            let facing = (b - a).cross(c - a);
            for k in t {
                normals[k] += facing;
            }
        }
        let normals = normals.into_iter().map(Vec3::normalize_or_zero).collect();
        Self { points, normals }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal::Animal;
    use crate::animal::Traits;
    use crate::animal::species::beasts;

    #[test]
    fn the_hide_fits_its_own_animal_as_it_was_cut() {
        let fitted = Fitted::of(&NEUTRAL, false);
        for (at, was) in fitted.points.iter().zip(&Hide::get().points) {
            // Evening it out once more moves a point along the skin by a share
            // of an edge, which are up to 0.043 long.
            assert!(at.distance(*was) < 0.020, "{at} was {was}");
        }
    }

    #[test]
    fn the_hide_lies_on_every_animal() {
        let hide = Hide::get();
        let mut wrong = Vec::new();
        for species in beasts() {
            let hoofed = species.foot.hoofed();
            let sculpt = Sculpt::of(species.page, hoofed);
            let fitted = Fitted::of(species.page, hoofed);
            let outer = |point: &usize| hide.level[*point] == 0.0;
            let off = |point: usize| sculpt.skin(fitted.points[point]).abs();
            let worst = (0..hide.points.len())
                .filter(outer)
                .max_by(|&a, &b| off(a).total_cmp(&off(b)))
                .expect("a hide has points");
            if off(worst) >= 0.006 {
                let at = hide.points[worst];
                wrong.push(format!("{}: {} off at {at}", species.name, off(worst)));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn what_is_folded_in_behind_the_lips_stays_there() {
        let hide = Hide::get();
        let openings = hide.openings;
        for species in beasts() {
            for by in Traits::ends_of_the_face() {
                let animal = Animal::of(species, &species.coats[0]).bent(&by);
                let hoofed = species.foot.hoofed();
                let sculpt = Sculpt::of(&animal.page, hoofed);
                let points = Fitted::of(&animal.page, hoofed).points;
                for at in &points[openings.mouth()..openings.first + openings.count()] {
                    let off = sculpt.skin(*at) / animal.page.head[3];
                    assert!(
                        off < -0.001,
                        "{} with {by:?}: {off} out at {:.3}",
                        species.name,
                        sculpt.face.head.local(*at)
                    );
                }
            }
        }
    }

    #[test]
    fn no_skin_of_a_face_is_folded_over() {
        let hide = Hide::get();
        let mut wrong = Vec::new();
        for species in beasts() {
            for by in Traits::ends_of_the_face() {
                let animal = Animal::of(species, &species.coats[0]).bent(&by);
                let hoofed = species.foot.hoofed();
                let sculpt = Sculpt::of(&animal.page, hoofed);
                let points = Fitted::of(&animal.page, hoofed).points;
                let folded: Vec<Vec3> = hide.triangles[..hide.triangles.len() / 2]
                    .iter()
                    .map(|t| t.map(|corner| usize::from(hide.corners[corner as usize].point)))
                    .filter(|t| t.iter().all(|&k| hide.level[k] == 0.0))
                    .map(|t| t.map(|k| points[k]))
                    .filter(|[a, b, c]| {
                        let middle = (a + b + c) / 3.0;
                        let own = sculpt.face.head.local(middle);
                        // Not where the jaw meets the throat.
                        own.z > 0.30
                            && own.y > -0.25
                            && (b - a).cross(c - a).dot(sculpt.skin_slope(middle)) < 0.0
                    })
                    .map(|[a, _, _]| sculpt.face.head.local(a))
                    .collect();
                // A sliver at a lid's corner or under a chin may stand on its
                // edge, and some more round an eye as small as a pig's in the
                // smallest head, where the net is wider than the lids are.
                let few = if by.head < 0.0 { 12 } else { 5 };
                if folded.len() > few {
                    wrong.push(format!(
                        "{} with {by:?}: {} folded, {:.2?}",
                        species.name,
                        folded.len(),
                        &folded[..folded.len().min(3)]
                    ));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
