//! Wings of skin and veins: their outlines, and how they lie at rest.

use glam::{Quat, Vec2, Vec3};

use super::page::{Cut, Wing};
use super::shape::through;
use crate::det::{DetMath, Rot};

/// How far out a wing's second joint is.
pub(super) const MIDDLE: f32 = 0.42;
/// How far out a wing is folded that is, and how far under the inner half the outer
/// one lies then, in wings' lengths.
const FOLD: f32 = 0.5;
const UNDER: f32 = 0.012;

/// An outline: its hinge at nought and as long as one to the side, up its leading
/// edge, round its margin, and out along its trailing edge.
struct Outline {
    lead: &'static [[f32; 2]],
    margin: &'static [[f32; 2]],
    trail: &'static [[f32; 2]],
}

const BEE: Outline = Outline {
    lead: &[[0.0, 0.0], [0.30, 0.055], [0.62, 0.085], [0.90, 0.045]],
    margin: &[
        [0.90, 0.045],
        [1.0, -0.05],
        [0.95, -0.17],
        [0.78, -0.255],
        [0.56, -0.245],
    ],
    trail: &[[0.0, 0.0], [0.16, -0.075], [0.34, -0.165], [0.56, -0.245]],
};
const BEE_HIND: Outline = Outline {
    lead: &[[0.0, 0.0], [0.30, 0.06], [0.64, 0.07], [0.90, 0.01]],
    margin: &[
        [0.90, 0.01],
        [1.0, -0.10],
        [0.90, -0.22],
        [0.70, -0.29],
        [0.46, -0.27],
    ],
    trail: &[[0.0, 0.0], [0.10, -0.10], [0.26, -0.20], [0.46, -0.27]],
};
const DRAGONFLY: Outline = Outline {
    lead: &[[0.0, 0.0], [0.30, 0.035], [0.65, 0.045], [0.94, 0.045]],
    margin: &[
        [0.94, 0.045],
        [1.0, 0.005],
        [0.94, -0.055],
        [0.82, -0.09],
        [0.66, -0.112],
    ],
    trail: &[[0.0, 0.0], [0.13, -0.055], [0.38, -0.105], [0.66, -0.112]],
};
const DRAGONFLY_HIND: Outline = Outline {
    lead: &[[0.0, 0.0], [0.30, 0.035], [0.65, 0.04], [0.93, 0.025]],
    margin: &[
        [0.93, 0.025],
        [1.0, -0.03],
        [0.90, -0.11],
        [0.72, -0.155],
        [0.50, -0.175],
    ],
    trail: &[[0.0, 0.0], [0.07, -0.11], [0.24, -0.185], [0.50, -0.175]],
};
const BUTTERFLY: Outline = Outline {
    lead: &[[0.0, 0.0], [0.28, 0.15], [0.62, 0.25], [0.92, 0.25]],
    margin: &[
        [0.92, 0.25],
        [1.0, 0.14],
        [0.90, -0.02],
        [0.84, -0.18],
        [0.72, -0.34],
    ],
    trail: &[[0.0, 0.0], [0.20, -0.13], [0.46, -0.27], [0.72, -0.34]],
};
const BUTTERFLY_HIND: Outline = Outline {
    lead: &[[0.0, 0.0], [0.22, 0.19], [0.52, 0.30], [0.78, 0.27]],
    margin: &[
        [0.78, 0.27],
        [0.97, 0.09],
        [1.0, -0.13],
        [0.82, -0.30],
        [0.55, -0.36],
    ],
    trail: &[[0.0, 0.0], [0.10, -0.15], [0.30, -0.30], [0.55, -0.36]],
};
const MOTH: Outline = Outline {
    lead: &[[0.0, 0.0], [0.28, 0.13], [0.62, 0.23], [0.90, 0.20]],
    margin: &[
        [0.90, 0.20],
        [1.0, 0.04],
        [0.86, -0.10],
        [0.78, -0.26],
        [0.66, -0.40],
    ],
    trail: &[[0.0, 0.0], [0.18, -0.16], [0.42, -0.33], [0.66, -0.40]],
};
const MOTH_HIND: Outline = Outline {
    lead: &[[0.0, 0.0], [0.24, 0.22], [0.54, 0.32], [0.82, 0.24]],
    margin: &[
        [0.82, 0.24],
        [0.98, 0.06],
        [0.97, -0.16],
        [0.78, -0.33],
        [0.48, -0.38],
    ],
    trail: &[[0.0, 0.0], [0.08, -0.17], [0.26, -0.33], [0.48, -0.38]],
};
const LEAF: Outline = Outline {
    lead: &[[0.0, 0.0], [0.25, 0.075], [0.60, 0.085], [0.92, 0.04]],
    margin: &[
        [0.92, 0.04],
        [0.985, 0.0],
        [1.0, -0.04],
        [0.97, -0.08],
        [0.88, -0.105],
    ],
    trail: &[[0.0, 0.0], [0.20, -0.070], [0.55, -0.105], [0.88, -0.105]],
};
const FAN: Outline = Outline {
    lead: &[[0.0, 0.0], [0.30, 0.05], [0.65, 0.07], [0.94, 0.03]],
    margin: &[
        [0.94, 0.03],
        [1.0, -0.10],
        [0.92, -0.30],
        [0.72, -0.46],
        [0.46, -0.52],
    ],
    trail: &[[0.0, 0.0], [0.08, -0.17], [0.24, -0.38], [0.46, -0.52]],
};

impl Cut {
    fn outline(self) -> &'static Outline {
        match self {
            Self::Bee => &BEE,
            Self::BeeHind => &BEE_HIND,
            Self::Dragonfly => &DRAGONFLY,
            Self::DragonflyHind => &DRAGONFLY_HIND,
            Self::Butterfly => &BUTTERFLY,
            Self::ButterflyHind => &BUTTERFLY_HIND,
            Self::Moth => &MOTH,
            Self::MothHind => &MOTH_HIND,
            Self::Leaf => &LEAF,
            Self::Fan => &FAN,
        }
    }

    /// How many veins reach its margin, and how deep that is drawn in between them.
    fn veins(self) -> (usize, f32) {
        match self {
            Self::Butterfly | Self::ButterflyHind => (6, 0.030),
            Self::Moth | Self::MothHind => (6, 0.014),
            Self::Fan => (7, 0.030),
            Self::Leaf => (4, 0.0),
            _ => (5, 0.010),
        }
    }
}

/// How a wing is turned: swept back, raised and rolled, in turns of a circle.
pub(super) fn turned([back, up, roll]: [f32; 3]) -> Quat {
    const TURN: f32 = std::f32::consts::TAU;
    Rot::y(back * TURN) * Rot::z(up * TURN) * Rot::x(roll * TURN)
}

/// The left wing as it lies at rest.
pub(super) struct Sail<'a> {
    own: &'a Wing,
    turn: Quat,
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let share = ((at - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

impl<'a> Sail<'a> {
    pub fn of(own: &'a Wing) -> Self {
        Self {
            own,
            turn: turned(own.rest),
        }
    }

    /// The same place laid flat, a wing's length to one.
    fn flat(&self, across: f32, out: f32) -> Vec2 {
        let of = self.own.cut.outline();
        let (apex, corner) = (
            Vec2::from(of.margin[0]),
            Vec2::from(of.margin[of.margin.len() - 1]),
        );
        let end = Vec2::from(through(of.margin, across));
        let lead = Vec2::from(through(of.lead, out)) - apex * out;
        let trail = Vec2::from(through(of.trail, out)) - corner * out;
        let bow = lead * (1.0 - across) * (1.0 - across) + trail * across * across;
        let (veins, wave) = self.own.cut.veins();
        let between = (across * veins as f32 * std::f32::consts::PI).det_sin();
        (end * out + bow) * (1.0 - wave * between * between * smooth(0.55, 1.0, out))
    }

    /// The same in the wing's own space, before it is turned: to its tip, up from
    /// its upper side, and toward its leading edge.
    fn laid(&self, across: f32, out: f32) -> Vec3 {
        let [long, broad] = self.own.size;
        let flat = self.flat(across, out);
        // A little full between its edges, and lower toward its tip.
        let full = 0.10 * across * (1.0 - across) * out - 0.02 * out * out;
        let at = Vec3::new(flat.x, full, flat.y * broad);
        if self.own.folded && at.x > FOLD {
            Vec3::new(2.0 * FOLD - at.x, -UNDER - at.y, at.z) * long
        } else {
            at * long
        }
    }

    /// Whether what is there is held by the joint in its middle, on a wing that is
    /// folded at it.
    pub fn is_folded(&self, across: f32, out: f32) -> Option<bool> {
        self.own.folded.then(|| self.flat(across, out).x > FOLD)
    }

    /// Where the joint in its middle is.
    pub fn middle(&self) -> Vec3 {
        if self.own.folded {
            let at = Vec3::new(FOLD, -0.5 * UNDER, -0.06) * self.own.size[0];
            Vec3::from(self.own.hinge) + self.turn * at
        } else {
            self.at(0.5, MIDDLE)
        }
    }

    /// Where it lies, `across` it from the leading edge to the trailing one and
    /// `out` from the hinge to the margin.
    pub fn at(&self, across: f32, out: f32) -> Vec3 {
        Vec3::from(self.own.hinge) + self.turn * self.laid(across, out)
    }

    /// Which way its upper side faces at rest.
    pub fn up(&self) -> Vec3 {
        self.turn * Vec3::Y
    }

    /// How many corners it has across: one on each vein, and some between.
    pub fn columns(&self) -> usize {
        self.own.cut.veins().0 * 3 + 1
    }

    /// How many veins reach the margin.
    pub fn veins(&self) -> usize {
        self.own.cut.veins().0
    }
}
