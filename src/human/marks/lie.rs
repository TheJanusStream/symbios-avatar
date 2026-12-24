//! How a place lies on the body: how high, how far round to the back, on which
//! limb.

use glam::Vec3;

use super::smooth;
use crate::det::DetMath;

/// The resting figure's left shoulder, and the way its arm runs from there.
pub(super) const SHOULDER: Vec3 = Vec3::new(0.172, 1.370, -0.035);
pub(super) const ARM: Vec3 = Vec3::new(0.682, -0.716, 0.149);
/// Square to the arm, out and up: the side that faces away when it hangs.
pub(super) const OUTER: Vec3 = Vec3::new(0.724, 0.690, 0.0);

/// The middle between the eyes, and an eye's own middle.
pub(crate) const EYE: Vec3 = Vec3::new(0.0311, 1.6037, 0.125);

/// How a place lies on the body.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lie {
    /// Its height, as if the arms hung: stripes laid by it go round every limb.
    pub height: f32,
    /// From `0` in the middle of the face and the belly to `1` along the spine
    /// and the outer side of a limb, where an animal is darkest.
    pub cloak: f32,
    /// `1` on the head, `0` from the collar down.
    pub head: f32,
    /// From `0` on the trunk to `1` at the tips of fingers and toes.
    pub tipward: f32,
    /// How far along the arm, for an arm: `0` elsewhere, `1` from the shoulder
    /// on.
    pub arm: f32,
}

impl Lie {
    /// How a place on the figure's left half lies.
    #[must_use]
    pub fn of(at: Vec3) -> Self {
        let from = at - SHOULDER;
        let along = from.dot(ARM);
        let off = from - ARM * along;
        let arm = smooth(0.0, 0.08, along) * (1.0 - smooth(0.075, 0.100, off.length()));
        let arm = arm.max(smooth(0.27, 0.31, at.x));
        let head = smooth(1.455, 1.515, at.y);
        let leg = 1.0 - smooth(0.80, 0.90, at.y);
        let mut cloak =
            0.5 - 0.5 * ((at.z - 0.025) / 0.10).clamp(-1.0, 1.0) + 0.25 * smooth(0.09, 0.16, at.x);
        // The figure stands a little astride and leans its shins back.
        let bone = Vec3::new(
            0.115 + 0.070 * (0.8 - at.y),
            0.0,
            -0.068 + 0.085 * smooth(0.10, 0.70, at.y),
        );
        cloak += (0.5 + 4.0 * (at.x - bone.x) - 6.5 * (at.z - bone.z) - cloak) * leg;
        cloak += (0.58 + 7.0 * off.dot(OUTER) - 5.0 * off.z - cloak) * arm;
        if head > 0.0 {
            let round = at.x.det_atan2(at.z - 0.045) * std::f32::consts::FRAC_1_PI;
            let brow = 0.55 * smooth(1.640, 1.715, at.y);
            let under = 0.25 * (1.0 - smooth(1.475, 1.500, at.y));
            cloak += (1.15 * round + brow + under - cloak) * head;
        }
        let tipward = (along / 0.68 * arm).max((0.86 - at.y) / 0.86 * leg);
        Self {
            height: at.y + (SHOULDER.y - along - at.y) * arm,
            cloak: cloak.clamp(0.0, 1.0),
            head,
            tipward: tipward.clamp(0.0, 1.0),
            arm,
        }
    }

    /// How many stripes lie below this place, `body` apart on the body and
    /// `face` apart on the head: counted through the neck, where the one
    /// passes into the other.
    #[must_use]
    pub fn stripes(self, body: f32, face: f32) -> f32 {
        const NECK: (f32, f32) = (1.475, 1.545);
        let t = ((self.height - NECK.0) / (NECK.1 - NECK.0)).clamp(0.0, 1.0);
        let through =
            (NECK.1 - NECK.0) * t * t * t * (1.0 - 0.5 * t) + (self.height - NECK.1).max(0.0);
        self.height / body + through * (1.0 / face - 1.0 / body)
    }

    /// The way down the body here: along the arm, down the leg, and from the
    /// face back over the skull.
    #[must_use]
    pub fn down(self, at: Vec3) -> Vec3 {
        let back = Vec3::new(0.35, -0.55 + 2.0 * (at.y - EYE.y).max(0.0), -0.8);
        (Vec3::NEG_Y.lerp(back, self.head))
            .lerp(ARM, self.arm)
            .normalize_or(Vec3::NEG_Y)
    }
}

/// How much of a marking a place leaves room for: none on an open eye's rim,
/// little on the lips.
#[must_use]
pub(crate) fn room(at: Vec3, lips: f32) -> f32 {
    let mut room = 1.0 - 0.75 * lips;
    if at.z > 0.06 && (at.y - EYE.y).abs() < 0.02 {
        let from = (at - EYE) / Vec3::new(0.0165, 0.0072, 1.0);
        room *= smooth(0.80, 1.25, (from.x * from.x + from.y * from.y).sqrt());
    }
    room
}
