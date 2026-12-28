//! The one hide every four-legged animal wears, read out of `assets/hide.bin`.
//!
//! It was cut from one animal, [`NEUTRAL`], by `tools/furrier`: even triangles
//! with open eyes and an open mouth, what holds each point, and where each lies
//! on the painted sheet. The file has one half; the other is its mirror image,
//! made here, with a place of its own on the sheet so that a patch over one eye
//! stays over one eye.
//!
//! The edges of the lids and of the lips are lines of the net, and their
//! insides are rows beside those lines: [`Openings`] says which points they are.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};

use super::bones::{BODY, skeleton};
use super::face::{DEEP, Face};
use super::page::Page;
use super::parts::Cast;
use super::sculpt::nose_at;
use crate::rig::skin::{Influence, MAX_INFLUENCES};
use crate::rig::{Rig, Role};

/// The animal the hide was cut from. It stands apart from the wolf it was
/// copied from: a change here asks for a new cut.
pub const NEUTRAL: Page = super::kinds::NEUTRAL;

/// How many joints a lid and a globe have on either side, and how the joints
/// the file names go on after the body's own: both lids of the left eye, both
/// of the right, the two globes, the jaw.
pub const LIDS: usize = BODY;
/// The joint of the lower jaw, after the lids and the globes.
pub const JAW: usize = BODY + 6;

/// The step lengths are rounded in.
pub const FINE: f32 = 1.0 / 20_000.0;

/// A corner of the drawn hide: its point, and where it lies on the sheet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corner {
    /// Its point.
    pub point: u16,
    /// Its place on the sheet.
    pub uv: Vec2,
}

/// How many rows of points a lid has: its edge on the skin, two round the edge
/// and one under it on the globe.
pub const LID_ROWS: usize = 4;

/// Where the openings of the face stand among the points of the first half: last
/// of all, first the lids' rows, each once round the slit; then the line between
/// the lips from the corner to the midline as the upper lip has it and as the
/// lower has it, without the corner; then what [`super::Face::mouth`] makes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Openings {
    /// The first of them; the points before it are open skin.
    pub first: usize,
    /// How many points go once round the slit between the lids.
    pub round: usize,
    /// How many points the line between the lips has.
    pub line: usize,
}

impl Openings {
    /// How many points they are.
    #[must_use]
    pub fn count(&self) -> usize {
        self.round * LID_ROWS + 2 * self.line - 1 + (2 * self.line + 1) * DEEP
    }

    /// The points of the lids.
    #[must_use]
    pub fn lids(&self) -> std::ops::Range<usize> {
        self.first..self.first + self.round * LID_ROWS
    }

    /// The point `i` places along the line between the lips, on the upper one or
    /// the lower.
    #[must_use]
    pub fn lip(&self, i: usize, upper: bool) -> usize {
        let line = self.lids().end;
        if upper || i == 0 {
            line + i
        } else {
            line + self.line + i - 1
        }
    }

    /// The first point of the lips' insides.
    #[must_use]
    pub fn mouth(&self) -> usize {
        self.lids().end + 2 * self.line - 1
    }
}

/// The hide, both halves of it.
#[derive(Debug)]
pub struct Hide {
    /// Where each point lies on [`NEUTRAL`], the withers one high.
    pub points: Vec<Vec3>,
    /// How far outside the skin each lies: nought everywhere but on a lid's
    /// inside, on a lip's and in the mouth, where it is below.
    pub level: Vec<f32>,
    /// What holds each point.
    pub holds: Vec<[Influence; MAX_INFLUENCES]>,
    /// The corners the triangles are made of.
    pub corners: Vec<Corner>,
    /// The triangles, each three corners.
    pub triangles: Vec<[u32; 3]>,
    /// The same skin of fewer triangles between the same corners: what the
    /// layers of standing hair are drawn from ([`super::Pelt::shells`]).
    pub coarse: Vec<[u32; 3]>,
    /// The points of the first half its openings are made of.
    pub openings: Openings,
    /// The points round each point of the open skin of the first half, and what
    /// share each has in where it lies among them on [`NEUTRAL`]; none for one
    /// of a lid's edge or a lip's, or on their insides.
    pub(super) around: Vec<Vec<(u16, f32)>>,
    /// Those of them that lie round an eye, as far as the nose, the nearest first.
    pub(super) by_eye: Vec<u16>,
    /// The mirror image of each point of the first half; a point of the midline
    /// is its own. Every page is the same left and right, so whatever is found
    /// for a point holds for its image.
    pub(super) twins: Vec<u16>,
    /// A paw, a hoof, a cloven hoof and talons, in the order of
    /// [`super::parts::Foot`].
    pub feet: [Cast; 4],
}

impl Hide {
    /// The hide, read once.
    #[must_use]
    pub fn get() -> &'static Self {
        static HIDE: OnceLock<Hide> = OnceLock::new();
        HIDE.get_or_init(|| Self::read(include_bytes!("../../assets/hide.bin")))
    }

    /// Reads the file `tools/furrier` writes.
    ///
    /// # Panics
    ///
    /// Panics on bytes that are not such a file: it is compiled in.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Self {
        let mut words = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| u16::from_le_bytes(pair));
        let mut word = || words.next().expect("the hide is whole");
        let [points, corners, triangles, round, line] = [(); 5].map(|()| usize::from(word()));
        let mut openings = Openings {
            first: 0,
            round,
            line,
        };
        openings.first = points - openings.count();
        let length = |word: u16| f32::from(word.cast_signed()) * FINE;
        let mut hide = Self {
            points: (0..points)
                .map(|_| Vec3::from([(); 3].map(|()| length(word()))))
                .collect(),
            level: (0..points).map(|_| length(word())).collect(),
            holds: Vec::new(),
            corners: Vec::new(),
            triangles: Vec::new(),
            coarse: Vec::new(),
            openings,
            around: Vec::new(),
            by_eye: Vec::new(),
            twins: Vec::new(),
            feet: [(); 4].map(|()| Cast {
                points: Vec::new(),
                horn: Vec::new(),
                corners: Vec::new(),
                triangles: Vec::new(),
                coarse: Vec::new(),
            }),
        };
        hide.holds = (0..points)
            .map(|_| {
                let mut hold = [(); MAX_INFLUENCES].map(|()| {
                    let [joint, share] = word().to_le_bytes();
                    Influence {
                        joint: u16::from(joint),
                        weight: f32::from(share),
                    }
                });
                let sum: f32 = hold.iter().map(|own| own.weight).sum();
                hold.iter_mut().for_each(|own| own.weight /= sum);
                hold
            })
            .collect();
        let mut sides = [Vec::with_capacity(corners), Vec::with_capacity(corners)];
        for _ in 0..corners {
            for side in &mut sides {
                side.push(Vec2::new(share(word()), share(word())));
            }
        }
        let of: Vec<u16> = (0..corners).map(|_| word()).collect();
        let half: Vec<[u32; 3]> = (0..triangles)
            .map(|_| [(); 3].map(|()| u32::from(word())))
            .collect();
        hide.feet = [(); 4].map(|()| cast(&mut word));
        // The coarse lists stand behind the cut: the furrier finds them in a
        // second run, and until then the layers are as fine as the skin.
        let mut coarse = |fine: &[[u32; 3]]| {
            let Some(count) = words.next() else {
                return fine.to_vec();
            };
            let mut word = || u32::from(words.next().expect("the hide is whole"));
            (0..count).map(|_| [(); 3].map(|()| word())).collect()
        };
        let half_coarse: Vec<[u32; 3]> = coarse(&half);
        for foot in &mut hide.feet {
            foot.coarse = coarse(&foot.triangles);
        }

        // The other half: a point of the midline is both halves' own.
        let pairs = pairs();
        let twin: Vec<u16> = (0..points)
            .map(|point| {
                if hide.points[point].x == 0.0 {
                    return point as u16;
                }
                let at = hide.points[point];
                hide.points.push(Vec3::new(-at.x, at.y, at.z));
                hide.level.push(hide.level[point]);
                hide.holds.push(hide.holds[point].map(|own| Influence {
                    joint: pairs[usize::from(own.joint)],
                    ..own
                }));
                hide.points.len() as u16 - 1
            })
            .collect();
        hide.twins.clone_from(&twin);
        let [near, far] = sides;
        let corner = |(&point, uv): (&u16, Vec2)| Corner { point, uv };
        hide.corners = of.iter().zip(near).map(corner).collect();
        hide.corners
            .extend(of.iter().zip(far).map(|(&point, uv)| Corner {
                point: twin[usize::from(point)],
                uv,
            }));
        let whole = |half: Vec<[u32; 3]>| {
            let image = |&[a, b, c]: &[u32; 3]| [a, c, b].map(|corner| corner + corners as u32);
            let other: Vec<[u32; 3]> = half.iter().map(image).collect();
            [half, other].concat()
        };
        hide.triangles = whole(half);
        hide.coarse = whole(half_coarse);
        hide.around = hide.rounds();
        hide.by_eye = hide.beside_eye();
        hide
    }

    /// The points of the whole hide, given those of its first half.
    pub(super) fn whole(&self, half: &[Vec3]) -> Vec<Vec3> {
        let mut whole = half.to_vec();
        for (&twin, at) in self.twins.iter().zip(half) {
            if usize::from(twin) >= half.len() {
                whole.push(Vec3::new(-at.x, at.y, at.z));
            }
        }
        whole
    }

    fn beside_eye(&self) -> Vec<u16> {
        const NEAR: f32 = 12.0;
        let face = Face::of(&NEUTRAL);
        let [up, along] = nose_at(&NEUTRAL);
        let nose = face.head.at(0.0, up, along);
        let leather = NEUTRAL.nose[0] * 1.6 * NEUTRAL.head[3];
        let far = |point: u16| face.from_eye(self.points[usize::from(point)]).length();
        let mut all: Vec<u16> = (0..self.openings.first as u16)
            .filter(|&point| {
                far(point) < NEAR && self.points[usize::from(point)].distance(nose) > leather
            })
            .collect();
        all.sort_by(|&a, &b| far(a).total_cmp(&far(b)).then(a.cmp(&b)));
        all
    }

    /// Mean value coordinates (Floater): shares that are never below nought and
    /// give a point back where it was, so that an animal made like the neutral
    /// one is left as it is, and a net between fixed edges cannot stay folded.
    fn rounds(&self) -> Vec<Vec<(u16, f32)>> {
        let first = self.openings.first;
        let mut around: Vec<Vec<(u16, f32)>> = vec![Vec::new(); first];
        for corners in &self.triangles {
            let t = corners.map(|corner| self.corners[corner as usize].point);
            for i in 0..3 {
                let Some(round) = around.get_mut(usize::from(t[i])) else {
                    continue;
                };
                let others = [t[(i + 1) % 3], t[(i + 2) % 3]];
                let [a, b] =
                    others.map(|k| self.points[usize::from(k)] - self.points[usize::from(t[i])]);
                // The tangent of half the angle between the two.
                let half = a.cross(b).length() / (a.length() * b.length() + a.dot(b)).max(1e-12);
                for (k, way) in others.into_iter().zip([a, b]) {
                    let share = half / way.length().max(FINE);
                    match round.iter_mut().find(|own| own.0 == k) {
                        Some(own) => own.1 += share,
                        None => round.push((k, share)),
                    }
                }
            }
        }
        for round in &mut around {
            let whole: f32 = round.iter().map(|own| own.1).sum();
            round.iter_mut().for_each(|own| own.1 /= whole);
        }
        around
    }
}

/// The step a foot's lengths are rounded in, in half widths of it.
const STEP: f32 = 1.0 / 6000.0;

fn share(word: u16) -> f32 {
    f32::from(word) / f32::from(u16::MAX)
}

/// Reads one foot off the file.
fn cast(word: &mut impl FnMut() -> u16) -> Cast {
    let [points, corners, triangles] = [(); 3].map(|()| usize::from(word()));
    let points: Vec<Vec3> = (0..points)
        .map(|_| Vec3::from([(); 3].map(|()| f32::from(word().cast_signed()) * STEP)))
        .collect();
    let horn = points.iter().map(|_| word() != 0).collect();
    let uvs: Vec<Vec2> = (0..corners)
        .map(|_| Vec2::new(share(word()), share(word())))
        .collect();
    let corners = uvs
        .into_iter()
        .map(|uv| Corner { point: word(), uv })
        .collect();
    let triangles = (0..triangles)
        .map(|_| [(); 3].map(|()| u32::from(word())))
        .collect();
    Cast {
        points,
        horn,
        corners,
        triangles,
        coarse: Vec::new(),
    }
}

/// The rig of [`NEUTRAL`] with the joints the hide is held by after the body's
/// own.
#[must_use]
pub fn neutral_rig() -> Rig {
    let mut rig =
        Rig::from_skeleton(&skeleton(&NEUTRAL, 1.0, false)).expect("the neutral animal rigs");
    for _ in LIDS..=JAW {
        rig.attach(0, Vec3::ZERO, Role::Deform);
    }
    rig
}

/// The joint on the other side of each joint; a joint of the middle is its own.
pub(super) fn pairs() -> Vec<u16> {
    let rig = neutral_rig();
    let mut pairs: Vec<u16> = (0..BODY)
        .map(|joint| {
            let at = rig.joints[joint].position;
            let image = Vec3::new(-at.x, at.y, at.z);
            let near = |&other: &usize| rig.joints[other].position.distance_squared(image);
            (0..BODY)
                .min_by(|a, b| near(a).total_cmp(&near(b)))
                .expect("a body has joints") as u16
        })
        .collect();
    let (left, right) = ([0, 1, 4], [2, 3, 5]);
    let mut after = [0u16; 7];
    for (left, right) in left.into_iter().zip(right) {
        after[left] = (LIDS + right) as u16;
        after[right] = (LIDS + left) as u16;
    }
    after[6] = JAW as u16;
    pairs.extend(after);
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal::Sculpt;

    /// The edges of the whole hide, each the way a triangle walks it.
    fn walked(hide: &Hide) -> std::collections::HashMap<(u16, u16), usize> {
        let mut sides = std::collections::HashMap::new();
        for corners in &hide.triangles {
            let t = corners.map(|corner| hide.corners[corner as usize].point);
            for i in 0..3 {
                *sides.entry((t[i], t[(i + 1) % 3])).or_insert(0) += 1;
            }
        }
        sides
    }

    #[test]
    fn the_hide_lies_on_the_animal_it_was_cut_from() {
        let hide = Hide::get();
        let sculpt = Sculpt::of(&NEUTRAL, false);
        for (&at, &level) in hide.points.iter().zip(&hide.level) {
            let off = sculpt.skin(at);
            if level == 0.0 {
                assert!(off.abs() < 0.002, "{at} lies {off} off");
            } else {
                assert!(off < 0.0, "{at} is an inside and lies {off} out");
            }
        }
    }

    #[test]
    fn the_hide_is_closed_but_for_its_sockets() {
        let hide = Hide::get();
        let sides = walked(hide);
        // The last places of a lip's inside lie in the mirror, and a triangle
        // between three of them is its own image.
        let mirrored = |point: u16| hide.points[usize::from(point)].x == 0.0;
        for (&(a, b), &count) in &sides {
            assert!(
                count == 1 || count == 2 && mirrored(a) && mirrored(b),
                "the edge from {a} to {b} is walked {count} times the same way"
            );
        }
        let open = sides
            .keys()
            .filter(|&&(a, b)| !sides.contains_key(&(b, a)))
            .count();
        // The last row of the lids on either side, and nothing else.
        assert_eq!(open, 2 * hide.openings.round);
    }

    #[test]
    fn the_edges_of_lids_and_lips_are_lines_of_the_net() {
        let hide = Hide::get();
        let sides = walked(hide);
        let openings = hide.openings;
        let along = |a: usize, b: usize| {
            let (a, b) = (a as u16, b as u16);
            assert!(
                sides.contains_key(&(a, b)) && sides.contains_key(&(b, a)),
                "no edge runs from {a} to {b}"
            );
        };
        for i in 0..openings.round {
            let at = |i: usize| openings.first + i % openings.round;
            along(at(i), at(i + 1));
        }
        for i in 1..openings.line {
            for upper in [true, false] {
                along(openings.lip(i - 1, upper), openings.lip(i, upper));
            }
            // Closed lips touch.
            let [upper, lower] = [true, false].map(|upper| hide.points[openings.lip(i, upper)]);
            assert_eq!(upper, lower);
        }
        assert_eq!(hide.points[openings.lip(openings.line - 1, true)].x, 0.0);
    }
}
