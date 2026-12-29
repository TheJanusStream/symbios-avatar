//! Long hair, which hangs from the head and lies on the back.
//!
//! A head turns and nods over shoulders that lean and twist under it, and hair
//! that went with either of them alone would sink into the other. So it has
//! joints of its own: strands round the neck, each a chain of two hung from the
//! head, and [`Rig::drape`] turns them after everything else is posed. Like the
//! cloth it hangs, it reads the pose and nothing else, no time and no frame
//! before.
//!
//! A strand knows where on the body it lay when it was grown. It hangs straight
//! down as the head tilts, but never behind that place: the back that comes up
//! toward it pushes it out. In the wind of a flight it streams out behind.

use glam::{Quat, Vec3};

use super::Rig;
use crate::anim::Pose;
use crate::anim::pose::Posed;
use crate::det::{from_rotation_arc, sin_cos, slerp};
use crate::mesh::VertexSkin;

/// The long hair of a body: which joints carry it, and where it lies.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Tress {
    /// The joint the strands hang from.
    pub from: usize,
    /// The strands.
    pub strands: Vec<Strand>,
}

/// One strand of long hair.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Strand {
    /// The joint at the nape and the one at the shoulders.
    pub joints: [usize; 2],
    /// Where it ends, at rest.
    pub end: Vec3,
    /// What it lies on: at three places on the way to the shoulders, and at
    /// three from there to its end.
    pub lies: [[Lies; 3]; 2],
}

/// How far along a link those places are.
pub(crate) const ALONG: [f32; 3] = [0.40, 0.70, 1.0];

/// A place on the body that hair lies on.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Lies {
    /// The joints that carry the skin there.
    pub skin: VertexSkin,
    /// Which way is out of the body there, at rest.
    pub out: Vec3,
}

/// The larger of `at` and nothing, without a corner between the two; where `at`
/// is nothing it is exactly that.
fn lift(at: f32) -> f32 {
    /// How near nothing that matters, in metres.
    const NEAR: f32 = 0.006;
    (at + at * at / (at * at + NEAR * NEAR).sqrt()) * 0.5
}

/// Which way strand `own` hangs in this wind: down, and the more it blows the
/// more out behind, each strand waving out of step with the next.
fn falls([streams, seconds]: [f32; 2], own: usize) -> Vec3 {
    /// How far it streams at most: hair weighs something.
    const MOST: f32 = 0.88;
    /// How often it waves, a second, and how far.
    const OFTEN: f32 = 1.7;
    const WAVES: Vec3 = Vec3::new(0.07, 0.11, 0.0);
    if streams <= 0.0 {
        return Vec3::NEG_Y;
    }
    let round = (seconds * OFTEN + own as f32 * 0.29).rem_euclid(1.0) * std::f32::consts::TAU;
    let (sin, cos) = sin_cos(round);
    let behind = MOST * streams;
    let way = Vec3::NEG_Y * (1.0 - behind) + Vec3::NEG_Z * behind;
    (way + WAVES * Vec3::new(cos, sin, 0.0) * streams).normalize_or(Vec3::NEG_Y)
}

impl Lies {
    /// Where a place that lay here at rest is now, and which way is out.
    fn now(&self, rig: &Rig, posed: &Posed, rest: Vec3) -> (Vec3, Vec3) {
        let (mut at, mut out) = (Vec3::ZERO, Vec3::ZERO);
        for own in self.skin.iter().filter(|own| own.weight > 0.0) {
            let joint = usize::from(own.joint);
            let (Some(from), Some(&to), Some(&turned)) = (
                rig.joints.get(joint),
                posed.positions.get(joint),
                posed.rotations.get(joint),
            ) else {
                continue;
            };
            at += (to + turned * (rest - from.position)) * own.weight;
            out += turned * self.out * own.weight;
        }
        (at, out.normalize_or(Vec3::Y))
    }
}

impl Tress {
    /// Turns the strands as they hang on this pose, or fly in the wind of a
    /// flight: how far they stream, `0..1`, and its clock in seconds.
    pub(super) fn hang(&self, rig: &Rig, posed: &Posed, pose: &mut Pose, wind: [f32; 2]) {
        /// How much of the head's tilt hair hangs free of: the rest it is stiff.
        const FREE: [f32; 2] = [0.80, 0.94];
        /// How far over the ground it lies on it, in metres.
        const GROUND: f32 = 0.012;
        /// How often a strand is pushed out and brought back to its length.
        const TIMES: usize = 3;
        /// How much further out than it has to a strand is pushed, and how far
        /// at most, in metres: what lies beside it comes up as well.
        const MORE: f32 = 0.5;
        const MOST: f32 = 0.012;
        let (Some(&top), Some(&head)) = (
            posed.positions.get(self.from),
            posed.rotations.get(self.from),
        ) else {
            return;
        };
        let down = head * Vec3::NEG_Y;
        let rest = |joint: usize| rig.joints.get(joint).map_or(Vec3::ZERO, |j| j.position);
        for (own, strand) in self.strands.iter().enumerate() {
            // The turn that takes the head's tilt back, so that down is down. Of a
            // head that stands on its crown nobody knows which way that is.
            let falls = falls(wind, own);
            let sure = ((0.9 + down.dot(falls)) / 0.6).clamp(0.0, 1.0);
            let level = from_rotation_arc(down, falls);
            let hangs = FREE.map(|free| slerp(Quat::IDENTITY, level, free * sure) * head);
            let [one, two] = strand.joints;
            if one.max(two) >= pose.rotations.len() {
                continue;
            }
            let ends = [rest(one), rest(two), strand.end];
            let mut from = top + head * (ends[0] - rest(self.from));
            let mut before = head;
            for link in 0..2 {
                let way = ends[link + 1] - ends[link];
                let long = way.length();
                let mut to = from + hangs[link] * way;
                let lies: [_; 3] = std::array::from_fn(|k| {
                    strand.lies[link][k].now(rig, posed, ends[link] + way * ALONG[k])
                });
                for _ in 0..TIMES {
                    for ((lay, out), along) in lies.into_iter().zip(ALONG) {
                        let deep = lift((lay - from.lerp(to, along)).dot(out));
                        to += out * ((deep + (deep * MORE).min(MOST)) / along);
                    }
                    to.y = to.y.max(GROUND.min(ends[link + 1].y));
                    to = from + (to - from).normalize_or(hangs[link] * Vec3::NEG_Y) * long;
                }
                let turned = from_rotation_arc(
                    (head * way).normalize_or(Vec3::NEG_Y),
                    (to - from).normalize_or(Vec3::NEG_Y),
                ) * head;
                pose.rotations[strand.joints[link]] = (before.conjugate() * turned).normalize();
                (from, before) = (to, turned);
            }
        }
    }
}
