//! The line a hat, a circlet or a headband sits on, and what it does to the
//! hair.

use glam::{Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

use super::HEAD;
use super::shape::Shaped;
use super::template::{FIRST_LID, Template};
use crate::avatar::Avatar;
use crate::mesh::PolyMesh;

/// How many heights are looked at between the forehead and the crown.
const STEPS: usize = 16;

/// The middle of the forehead, by its share of the way from the eyes to the
/// crown: no band is worn lower. Heads are widest just over the brows, but a
/// band there covers half the look.
const FOREHEAD: f32 = 0.36;

/// The room for hair pressed flat between the skin and a band, as a share of
/// the head's own half breadth there: some five millimetres.
const ROOM: f32 = 0.055;

/// How much of what an oval would have to grow to clear a head's four corners
/// it does grow: the rest comes out of that room, or the band would stand off
/// at the forehead and the temples.
const CORNERS: f32 = 0.5;

/// Something worn on the head that is not on the record, for
/// [`crate::AvatarConfig::hat`]: hair lies flat under it instead of coming
/// through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hat {
    /// A circlet or a headband: it presses the hair at the hat line alone.
    Band,
    /// A helmet or a cap: it covers everything from the hat line up.
    Cap,
}

/// The widest level line round a person's head from the middle of the forehead
/// up: a band anywhere narrower would slide down to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HatLine {
    /// The head's joint, an index into the rig's joints.
    pub head: usize,
    /// How high it lies above the head's joint, in metres.
    pub height: f32,
    /// The middle of the band, `x` and `z` off the head's joint in metres: no
    /// head is centred over its joint.
    pub middle: [f32; 2],
    /// How wide the band is inside, across the head and from front to back, in
    /// metres: a head is an oval, and there is room for flat hair all round it.
    pub size: [f32; 2],
}

impl Avatar {
    /// Where a hat sits on this person and how wide it is there, on the bare
    /// skin: neither hair nor ears count.
    ///
    /// `None` for a beast or a bird, and for an avatar that crossed a process
    /// boundary, which leaves `parts.body` behind: measure before it does.
    #[must_use]
    pub fn hat_line(&self) -> Option<HatLine> {
        let points = &self.parts.body.positions;
        if points.len() != Template::get().places.len() || self.rig.wings.is_some() {
            return None;
        }
        let joint = self.rig.joints.get(HEAD)?.position;
        let eyes = joint.y + self.parts.eyes.as_ref()?.left.pivot.y;
        find(points, eyes, joint)
    }
}

/// The head every hat of the wardrobe is cut for, in metres: how broad and how
/// long the hat line is, and how high the crown rises over it. The tailor brings
/// a sculpted hat onto this one, and it is worn from here on every other; the
/// two must agree.
const CUT_FOR: [f32; 3] = [0.16, 0.11, 0.20];

/// How much larger a hat is that sits far too large: how high it stands over
/// the crown and how far its brim reaches, and how high it stands on the crown.
const LOOSE: [f32; 2] = [0.60, 0.22];

/// A person's head as a hat of the wardrobe is fitted to it: the hat keeps its
/// shape whatever the head's, and is only made broader, longer and higher.
pub(super) struct Block {
    /// The middle of the hat line.
    pub middle: Vec3,
    /// How broad and how long the line is.
    size: Vec2,
    /// How high the crown rises over it.
    crown: f32,
}

impl Block {
    pub fn of(shaped: &Shaped) -> Option<Self> {
        let joint = shaped.joints[HEAD];
        let line = find(&shaped.points, shaped.joints[FIRST_LID].y, joint)?;
        let middle = joint + Vec3::new(line.middle[0], line.height, line.middle[1]);
        let top = shaped.points.iter().fold(middle.y, |top, at| top.max(at.y));
        Some(Self {
            middle,
            size: line.size.into(),
            crown: (top - middle.y).max(0.01),
        })
    }

    /// Where a place on a hat lies on this head. `fit` is how large it is, from
    /// -1 to 1: the line round the head stays, the brim and the height do not.
    pub fn place(&self, at: Vec3, fit: f32) -> Vec3 {
        let [broad, high, long] = CUT_FOR;
        let mut at = at;
        if fit != 0.0 {
            // A brim is what lies outside the line.
            let off = Vec2::new(at.x / (0.5 * broad), at.z / (0.5 * long)).length();
            let reach = if off > 1.0 {
                (1.0 + (off - 1.0) * (1.0 + LOOSE[0] * fit)) / off
            } else {
                1.0
            };
            let (on, over) = (at.y.min(high), (at.y - high).max(0.0));
            // However small, it still goes over the crown.
            let on = on * (1.0 + LOOSE[1] * if on > 0.0 { fit.max(0.0) } else { 0.0 });
            at = Vec3::new(
                at.x * reach,
                on + over * (1.0 + LOOSE[0] * fit),
                at.z * reach,
            );
        }
        let grown = self.size / Vec2::new(broad, long);
        let mean = 0.5 * (grown.x + grown.y);
        let up = at.y.clamp(0.0, high) * (self.crown / high)
            + (at.y.min(0.0) + (at.y - high).max(0.0)) * mean;
        self.middle + Vec3::new(at.x * grown.x, up, at.z * grown.y)
    }

    /// Lets a hat fall to the right over the crown, by so much of the crown's
    /// height; its edge stays on the line. The two sides of everything in the
    /// wardrobe are images of each other, and a beret's are not.
    pub fn lean(&self, hat: &mut PolyMesh, by: f32) {
        let half = 0.5 * self.size.x;
        let drop = 0.5 * by * self.crown / half;
        for (at, normal) in hat.positions.iter_mut().zip(&mut hat.normals) {
            let up = ((at.y - self.middle.y) / self.crown).clamp(0.0, 0.6) / 0.6;
            let share = up * up * (3.0 - 2.0 * up);
            let aside = at.x - self.middle.x;
            at.y += aside * drop * share;
            at.x -= 0.32 * by * self.crown * share;
            // As steep as the slope this makes.
            let slope = Vec2::new(-drop * share, 1.0).normalize();
            let (n, turned) = (*normal, normal.xy());
            normal.x = turned.x * slope.y + turned.y * slope.x;
            normal.y = turned.y * slope.y - turned.x * slope.x;
            normal.z = n.z;
        }
    }
}

/// The hat line of a figure's points, by the height of the eyes and the head's
/// joint.
pub(super) fn find(points: &[Vec3], eyes: f32, joint: Vec3) -> Option<HatLine> {
    let template = Template::get();
    let head = |&at: &usize| {
        let place = &template.places[at];
        place.head && !place.inside && place.ear < 0.5
    };
    let crown = (0..points.len())
        .filter(head)
        .map(|at| points[at].y)
        .fold(eyes, f32::max);
    let low = eyes + FOREHEAD * (crown - eyes);
    // The cap over the last tenth only gets smaller.
    let step = 0.9 * (crown - low) / STEPS as f32;
    let mut cuts = vec![Vec::new(); STEPS + 1];
    for triangle in &template.triangles {
        let corners = triangle.map(|corner| template.corners[corner as usize].point as usize);
        if !corners.iter().all(head) {
            continue;
        }
        for side in 0..3 {
            let (from, to) = (points[corners[side]], points[corners[(side + 1) % 3]]);
            for (at, cut) in cuts.iter_mut().enumerate() {
                let high = low + step * at as f32;
                if (from.y < high) != (to.y < high) {
                    let on = from.lerp(to, (high - from.y) / (to.y - from.y));
                    // A head is the same on both sides of the body's middle.
                    cut.push(Vec2::new(on.x - joint.x, on.z - joint.z));
                }
            }
        }
    }
    let (at, (middle, half)) = cuts
        .iter()
        .map(|cut| oval(cut))
        .enumerate()
        .filter_map(|(at, oval)| Some((at, oval?)))
        .max_by(|(_, (_, a)), (_, (_, b))| (a.x * a.y).total_cmp(&(b.x * b.y)))?;
    Some(HatLine {
        head: HEAD,
        height: low + step * at as f32 - joint.y,
        middle: [0.0, middle],
        size: (half * 2.0 * (1.0 + ROOM)).to_array(),
    })
}

/// The oval that goes round an outline which is the same on both sides: how far
/// ahead its middle lies, and half its breadth and its length.
fn oval(outline: &[Vec2]) -> Option<(f32, Vec2)> {
    let (low, high) = outline
        .iter()
        .fold((Vec2::MAX, Vec2::MIN), |(low, high), &at| {
            (low.min(at), high.max(at))
        });
    let half = Vec2::new(high.x.max(-low.x), 0.5 * (high.y - low.y));
    if half.min_element().is_nan() || half.min_element() <= 0.0 {
        return None;
    }
    let middle = 0.5 * (high.y + low.y);
    let out = outline
        .iter()
        .map(|&at| ((at - Vec2::new(0.0, middle)) / half).length())
        .fold(1.0, f32::max);
    Some((middle, half * (1.0 + (out - 1.0) * CORNERS)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::AvatarConfig;
    use crate::plan::Archetype;
    use crate::record::AvatarRecord;

    #[test]
    fn an_oval_goes_round_an_outline_and_half_way_to_its_corners() {
        let corners = [
            Vec2::new(-1.0, 1.0),
            Vec2::new(1.0, 1.0),
            Vec2::new(1.0, 5.0),
            Vec2::new(-1.0, 5.0),
        ];
        let (middle, half) = oval(&corners).expect("an outline");
        assert_eq!(middle, 3.0);
        assert!(half.distance(Vec2::new(1.0, 2.0) * 0.5 * (1.0 + 2.0_f32.sqrt())) < 1.0e-6);
        assert_eq!(oval(&[]), None);
        assert_eq!(oval(&[Vec2::Y]), None);
    }

    fn rolled(seed: i64, archetype: Archetype) -> AvatarRecord {
        AvatarRecord::rolled("Hatted", archetype, seed)
    }

    #[test]
    fn a_hat_sits_over_the_eyes_and_is_a_hats_size() {
        let config = AvatarConfig {
            atlas: 64,
            ..AvatarConfig::default()
        };
        for seed in 0..8 {
            let avatar = Avatar::build_with(&rolled(seed, Archetype::default()), &config).unwrap();
            let Some(eyes) = &avatar.parts.eyes else {
                panic!("seed {seed} has no eyes");
            };
            let line = avatar.hat_line().expect("a person has a head");
            let over = line.height - eyes.left.pivot.y;
            assert!(
                (0.012..0.09).contains(&over),
                "seed {seed}: {over} over the eyes"
            );
            let [across, along] = line.size;
            assert!(
                (0.13..0.21).contains(&across) && (0.17..0.27).contains(&along) && across < along,
                "seed {seed}: {across} m across, {along} m along"
            );
            let [x, z] = line.middle;
            assert!(
                x == 0.0 && z < eyes.left.pivot.z && z.abs() < 0.05,
                "seed {seed}: the band's middle is {x} aside, {z} ahead of the joint"
            );
        }
        for other in [
            Archetype::Animal(crate::animal::named("wolf")),
            Archetype::Animal(crate::animal::named("raven")),
        ] {
            let other = Avatar::build_with(&rolled(1, other), &config).unwrap();
            assert_eq!(other.hat_line(), None);
        }
    }
}
