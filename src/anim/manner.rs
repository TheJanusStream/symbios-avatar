//! How a kind of animal goes: one row of numbers a family.
//!
//! An animal of [`crate::animal`] is any of many families on the same joints,
//! and a cat does not walk as a cow does. What tells them apart is here and
//! nowhere else: when each breaks into its next gait, how long its feet stay
//! down, how much it springs, how its head, its shoulders, its back and its
//! tail go with the step. The motion itself ([`super::quadruped::animal`]) reads the row
//! and the bones and never asks what the animal is.
//!
//! Every row is written for the withers at one, so a foal and a corgi move as
//! what they are at their own size.

mod wilds;

use super::{Gait, Lead, Pattern, Phase};
use crate::det::DetMath;
use crate::plan::Limb;

/// Whose way of going an animal has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub enum Manner {
    /// A wolf's, a house dog's: springy, the head steady, the back bending.
    Dog,
    /// A cat's: low and smooth, the shoulder blades working.
    Cat,
    /// A bear's: an amble with the head low.
    Bear,
    /// A horse's: a nod at a walk, a spring at a trot, and a canter.
    Horse,
    /// A deer's: light at a walk, and away in bounds.
    Deer,
    /// A cow's, a goat's, a sheep's: it plods.
    Cattle,
    /// A pig's: it patters.
    Pig,
    /// A lizard's: legs out to the side, and the whole of it in waves from side to
    /// side.
    Lizard,
    /// A crocodile's high walk: the belly off the ground, the tail behind.
    Crocodile,
    /// A tortoise's: slow, under a shell that does not bend.
    Tortoise,
    /// A dragon's: a great cat's, its long claws set down flatter.
    Dragon,
    /// One as long as a snake: a dragon's steps, and the whole of it winding.
    Serpent,
    /// A hare's: it hops at every speed.
    Hare,
    /// A squirrel's: a few quick steps, and then in bounds.
    Squirrel,
    /// A marten's: winding, and then in bounds with the back in an arch.
    Weasel,
    /// A mouse's or an otter's: the same with less of an arch, for a belly near
    /// the ground.
    Scamper,
    /// A badger's: broad and near the ground, it bustles.
    Badger,
    /// A hedgehog's: nearer yet, its back straight.
    Trundle,
    /// An elephant's: a walk at every speed.
    Elephant,
    /// A rhinoceros's: heavy, the head low.
    Rhino,
    /// A hippopotamus's: the same with its belly near the ground.
    Hippo,
    /// A camel's: both legs of a side together.
    Camel,
    /// A giraffe's: from its walk straight into a rocking gallop.
    Giraffe,
    /// A tyrannosaurus's: on two legs, heavy, its feet hardly leaving the ground.
    Strider,
    /// A raptor's: on two legs, light and quick.
    Runner,
}

/// How an animal goes at its fastest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fast {
    /// Round the body, as a dog and a cat do.
    Rotary,
    /// Both leads on a side, as a horse does.
    Transverse,
    /// The hinds together and then the fores, with a long flight.
    Bound,
    /// So at every speed, the slowest too, as a hare does.
    Hop,
    /// So from the end of the walk on, with no trot between, as a squirrel does.
    Leap,
    /// It never does anything but walk, as an elephant.
    Amble,
    /// Both leads on a side, and before that a pace instead of a trot, as a
    /// camel does.
    Pacing,
    /// Both leads on a side from the end of the walk on, as a giraffe does.
    Rocking,
    /// One foot after the other at every speed, on the two it has.
    Run,
}

/// One row. A triple is a value at a walk, at a trot and at a gallop, and what
/// lies between two gaits lies between their values: see [`Beat`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct Terms {
    /// The Froude numbers it breaks into a trot, a canter and a gallop at.
    up: [f32; 3],
    /// What it gallops as.
    fast: Fast,
    /// How far a stride carries it at a Froude number of one, in hip heights.
    stride: f32,
    /// How much of a stride a foot is down at the slowest and at the fastest
    /// walk.
    walk: [f32; 2],
    /// How long after a hind the fore of its side lands at a walk, in strides: a
    /// quarter is four even beats, and less an amble, the two of a side all but
    /// together.
    pair: f32,
    /// How far the body goes over a foot that is down, in hip heights, at a
    /// trot, a canter and a gallop. **This and not the duty is what a leg
    /// limits**: what a faster stride is longer by, it is longer by in the air.
    ground: [f32; 3],
    /// How much lower than it stands it carries itself, in withers' heights.
    pub low: [f32; 3],
    /// How far the hips and the withers rise and fall in all.
    pub hips: [f32; 3],
    pub withers: [f32; 3],
    /// How far a foot has rolled up over its toes when it leaves the ground, in
    /// radians.
    pub peel: [f32; 3],
    /// How high a fore foot is lifted, against the lift every beast has.
    pub lift: [f32; 3],
    /// How far a fore foot folds under its wrist, and the wrist under the arm,
    /// against a dog's.
    pub fold: [f32; 3],
    /// How far the back bends to each side with the step, in radians.
    pub sway: f32,
    /// How far the back folds and stretches at a gallop, in radians.
    pub flex: f32,
    /// How far the shoulders tip toward the foot in the air at a walk, in
    /// radians: over a cat's back the blade of the leg that bears stands up.
    pub shoulders: f32,
    /// And the hips.
    pub pelvis: f32,
    /// How far the blade swings with the arm, as a share of it.
    pub blade: f32,
    /// How far the neck nods as each fore comes to bear, in radians.
    pub nod: [f32; 3],
    /// How far the neck is carried lower than it stands, in radians.
    pub neck: [f32; 3],
    /// How much of that the head takes back, to look where it goes.
    pub level: f32,
    /// How much of the trunk's rise and fall the neck takes back, for the head to
    /// go along at one height.
    pub steady: [f32; 3],
    /// How far each joint of the tail sways, in radians.
    pub tail: [f32; 3],
    /// How far a hanging tail is lifted off the legs, in radians.
    pub stream: [f32; 3],
}

const DOG: Terms = Terms {
    up: [0.45, 2.6, 4.0],
    fast: Fast::Rotary,
    stride: 2.05,
    walk: [0.68, 0.58],
    pair: 0.23,
    ground: [0.80, 0.84, 0.90],
    low: [0.008, 0.012, 0.030],
    hips: [0.030, 0.040, 0.050],
    withers: [0.020, 0.036, 0.060],
    peel: [0.55, 0.85, 0.95],
    lift: [1.0, 1.0, 1.0],
    fold: [0.75, 0.90, 1.0],
    sway: 0.10,
    flex: 0.50,
    shoulders: 0.05,
    pelvis: 0.04,
    blade: 0.45,
    nod: [0.04, 0.008, 0.0],
    neck: [0.10, 0.16, 0.34],
    level: 0.7,
    steady: [0.5, 0.6, 0.6],
    tail: [0.07, 0.05, 0.02],
    stream: [0.10, 0.35, 0.70],
};

const CAT: Terms = Terms {
    up: [0.50, 2.2, 3.4],
    fast: Fast::Rotary,
    stride: 2.05,
    walk: [0.70, 0.60],
    pair: 0.24,
    ground: [0.80, 0.86, 0.90],
    low: [0.022, 0.024, 0.034],
    hips: [0.014, 0.022, 0.055],
    withers: [0.010, 0.020, 0.070],
    peel: [0.60, 0.85, 1.0],
    lift: [0.85, 0.85, 1.0],
    fold: [0.80, 0.90, 0.95],
    sway: 0.14,
    flex: 0.62,
    shoulders: 0.18,
    pelvis: 0.07,
    blade: 0.55,
    nod: [0.02, 0.0, 0.0],
    neck: [0.26, 0.24, 0.36],
    level: 0.85,
    steady: [0.9, 0.9, 0.8],
    tail: [0.09, 0.06, 0.03],
    stream: [0.12, 0.30, 0.65],
};

const BEAR: Terms = Terms {
    up: [0.50, 1.9, 3.4],
    fast: Fast::Rotary,
    stride: 1.95,
    walk: [0.70, 0.60],
    pair: 0.17,
    ground: [0.78, 0.82, 0.88],
    low: [0.010, 0.014, 0.030],
    hips: [0.030, 0.034, 0.055],
    withers: [0.026, 0.034, 0.070],
    peel: [0.45, 0.70, 0.80],
    lift: [0.9, 0.9, 0.9],
    fold: [0.75, 0.80, 0.85],
    sway: 0.12,
    flex: 0.36,
    shoulders: 0.10,
    pelvis: 0.09,
    blade: 0.48,
    nod: [0.05, 0.02, 0.0],
    neck: [0.48, 0.42, 0.34],
    level: 0.50,
    steady: [0.2, 0.3, 0.5],
    tail: [0.02, 0.02, 0.01],
    stream: [0.0, 0.0, 0.0],
};

const HORSE: Terms = Terms {
    up: [0.45, 1.9, 4.2],
    fast: Fast::Transverse,
    stride: 2.05,
    walk: [0.66, 0.58],
    pair: 0.25,
    ground: [0.80, 0.86, 0.92],
    low: [0.004, 0.004, 0.022],
    hips: [0.036, 0.052, 0.058],
    withers: [0.020, 0.050, 0.062],
    peel: [0.55, 0.85, 0.95],
    lift: [1.0, 1.35, 1.2],
    fold: [0.62, 0.90, 1.0],
    sway: 0.03,
    flex: 0.12,
    shoulders: 0.02,
    pelvis: 0.05,
    blade: 0.45,
    nod: [0.12, 0.0, 0.0],
    neck: [0.10, -0.04, 0.22],
    level: 0.8,
    steady: [0.3, 0.85, 0.4],
    tail: [0.05, 0.04, 0.02],
    stream: [0.05, 0.35, 0.75],
};

const DEER: Terms = Terms {
    up: [0.45, 2.2, 2.2],
    fast: Fast::Bound,
    stride: 2.10,
    walk: [0.67, 0.58],
    pair: 0.25,
    ground: [0.80, 0.86, 0.86],
    low: [0.004, 0.004, 0.0],
    hips: [0.028, 0.046, 0.13],
    withers: [0.018, 0.044, 0.15],
    peel: [0.55, 0.85, 1.0],
    lift: [1.15, 1.25, 1.35],
    fold: [0.70, 0.95, 1.1],
    sway: 0.04,
    flex: 0.26,
    shoulders: 0.02,
    pelvis: 0.03,
    blade: 0.45,
    nod: [0.10, 0.0, 0.0],
    neck: [0.04, -0.06, -0.02],
    level: 0.85,
    steady: [0.4, 0.85, 0.6],
    tail: [0.03, 0.02, 0.0],
    stream: [0.0, 0.2, 0.5],
};

const CATTLE: Terms = Terms {
    up: [0.50, 2.4, 4.0],
    fast: Fast::Transverse,
    stride: 1.92,
    walk: [0.71, 0.61],
    pair: 0.24,
    ground: [0.78, 0.82, 0.88],
    low: [0.008, 0.012, 0.026],
    hips: [0.030, 0.034, 0.055],
    withers: [0.020, 0.032, 0.065],
    peel: [0.45, 0.75, 0.90],
    lift: [0.9, 0.95, 1.0],
    fold: [0.60, 0.75, 0.85],
    sway: 0.04,
    flex: 0.14,
    shoulders: 0.05,
    pelvis: 0.07,
    blade: 0.45,
    nod: [0.06, 0.01, 0.0],
    neck: [0.16, 0.10, 0.10],
    level: 0.6,
    steady: [0.3, 0.5, 0.4],
    tail: [0.05, 0.05, 0.03],
    stream: [0.0, 0.2, 0.6],
};

const PIG: Terms = Terms {
    up: [0.42, 2.6, 4.2],
    fast: Fast::Transverse,
    stride: 1.80,
    walk: [0.68, 0.58],
    pair: 0.25,
    ground: [0.72, 0.78, 0.84],
    low: [0.006, 0.010, 0.024],
    hips: [0.018, 0.024, 0.050],
    withers: [0.014, 0.024, 0.055],
    peel: [0.45, 0.70, 0.85],
    lift: [0.9, 0.9, 1.0],
    fold: [0.65, 0.75, 0.80],
    sway: 0.04,
    flex: 0.16,
    shoulders: 0.03,
    pelvis: 0.05,
    blade: 0.42,
    nod: [0.04, 0.015, 0.0],
    neck: [0.06, 0.04, 0.06],
    level: 0.4,
    steady: [0.5, 0.5, 0.5],
    tail: [0.05, 0.05, 0.04],
    stream: [0.0, 0.0, 0.0],
};

const DRAGON: Terms = Terms {
    stride: 1.95,
    peel: [0.66, 0.98, 1.10],
    lift: [1.05, 1.35, 1.45],
    sway: 0.18,
    neck: [0.14, 0.18, 0.30],
    tail: [0.10, 0.08, 0.05],
    stream: [0.08, 0.16, 0.24],
    ..CAT
};

const SERPENT: Terms = Terms {
    sway: 0.55,
    // Its paws are long for its legs: folded under as far as a cat's, their
    // claws pointed down into the ground.
    fold: [0.75, 0.75, 0.75],
    neck: [0.10, 0.14, 0.24],
    tail: [0.17, 0.15, 0.12],
    ..DRAGON
};

/// The legs of a diagonal go all but together, at a walk as at a run, and it
/// never gallops: it runs.
const LIZARD: Terms = Terms {
    up: [0.55, 9.0, 14.0],
    fast: Fast::Rotary,
    stride: 1.75,
    walk: [0.72, 0.60],
    pair: 0.40,
    ground: [0.80, 0.84, 0.86],
    low: [0.0, 0.0, 0.010],
    hips: [0.010, 0.016, 0.030],
    withers: [0.010, 0.016, 0.030],
    peel: [0.40, 0.60, 0.70],
    lift: [0.70, 0.80, 0.90],
    fold: [0.40, 0.50, 0.55],
    sway: 0.42,
    flex: 0.06,
    shoulders: 0.04,
    pelvis: 0.04,
    blade: 0.30,
    nod: [0.0, 0.0, 0.0],
    neck: [0.0, 0.0, 0.0],
    level: 0.8,
    steady: [0.6, 0.6, 0.6],
    tail: [0.16, 0.18, 0.18],
    stream: [0.0, 0.0, 0.0],
};

const CROCODILE: Terms = Terms {
    up: [0.55, 6.0, 9.0],
    stride: 1.65,
    walk: [0.74, 0.62],
    pair: 0.36,
    sway: 0.24,
    lift: [0.60, 0.70, 0.80],
    hips: [0.014, 0.020, 0.034],
    withers: [0.012, 0.018, 0.034],
    tail: [0.12, 0.12, 0.12],
    ..LIZARD
};

/// Its back is one piece of bone and does not bend.
const TORTOISE: Terms = Terms {
    up: [0.60, 6.0, 9.0],
    stride: 1.45,
    walk: [0.78, 0.66],
    pair: 0.30,
    sway: 0.0,
    flex: 0.0,
    ground: [0.70, 0.72, 0.74],
    lift: [0.55, 0.60, 0.70],
    fold: [0.30, 0.35, 0.40],
    shoulders: 0.05,
    pelvis: 0.05,
    hips: [0.012, 0.014, 0.020],
    withers: [0.012, 0.014, 0.020],
    nod: [0.05, 0.03, 0.0],
    tail: [0.04, 0.04, 0.04],
    ..LIZARD
};

/// The least and the most a foot is down at a trot and faster. A trot at half a
/// stride is a shuffle.
const ALOFT: [f32; 2] = [0.14, 0.455];

/// The least a foot is down of one that never does anything but walk: with one
/// landing after another, a foot is always on the ground.
const ONE_DOWN: f32 = 0.28;

/// The Froude number such a one goes over its feet as little at as it ever does.
const HURRIES: f32 = 3.0;

/// How far below a change's own speed a body slows before it changes back:
/// [`super::pattern`]'s share.
const DOWN: f32 = 0.8;

impl Manner {
    /// Whether it is one of the long ones, which have a head and a tail further from
    /// their feet than a dog has and so nearer the ground when they bow.
    pub(crate) fn is_long(self) -> bool {
        matches!(
            self,
            Self::Lizard | Self::Crocodile | Self::Tortoise | Self::Dragon | Self::Serpent
        )
    }

    /// Whether it is a wild mammal's, whose forearms are thicker against its height
    /// than a dog's or lie nearer the ground.
    pub(crate) fn is_stout(self) -> bool {
        matches!(
            self,
            Self::Weasel
                | Self::Scamper
                | Self::Badger
                | Self::Trundle
                | Self::Rhino
                | Self::Hippo
                | Self::Elephant
        )
    }

    /// Its row.
    pub(crate) fn terms(self) -> &'static Terms {
        match self {
            Self::Dog => &DOG,
            Self::Cat => &CAT,
            Self::Bear => &BEAR,
            Self::Horse => &HORSE,
            Self::Deer => &DEER,
            Self::Cattle => &CATTLE,
            Self::Pig => &PIG,
            Self::Lizard => &LIZARD,
            Self::Crocodile => &CROCODILE,
            Self::Tortoise => &TORTOISE,
            Self::Dragon => &DRAGON,
            Self::Serpent => &SERPENT,
            Self::Hare => &wilds::HARE,
            Self::Squirrel => &wilds::SQUIRREL,
            Self::Weasel => &wilds::WEASEL,
            Self::Scamper => &wilds::SCAMPER,
            Self::Badger => &wilds::BADGER,
            Self::Trundle => &wilds::TRUNDLE,
            Self::Elephant => &wilds::ELEPHANT,
            Self::Rhino => &wilds::RHINO,
            Self::Hippo => &wilds::HIPPO,
            Self::Camel => &wilds::CAMEL,
            Self::Giraffe => &wilds::GIRAFFE,
            Self::Strider => &wilds::STRIDER,
            Self::Runner => &wilds::RUNNER,
        }
    }

    /// When in its stride `limb` lands in `pattern`: [`Pattern::offset`], and a
    /// fore at a walk as soon after its hind as this kind sets it down.
    pub(crate) fn offset(self, pattern: Pattern, limb: Limb) -> f32 {
        let early = match pattern {
            Pattern::Walk if limb.is_fore() => 0.25 - self.terms().pair,
            _ => 0.0,
        };
        pattern.offset(limb) - early
    }

    /// The gait it takes up at `froude`.
    pub(crate) fn pattern(self, froude: f32, lead: Lead) -> Pattern {
        let terms = self.terms();
        self.ranked(terms.up.iter().filter(|&&up| froude >= up).count(), lead)
    }

    /// The gait it goes on in at `froude`, going in `before`: up at once and
    /// down late, its lead kept, as [`Pattern::held`] has it.
    pub(crate) fn held(self, froude: f32, before: Pattern, lead: Lead) -> Pattern {
        let lead = before.lead().unwrap_or(lead);
        let up = self.terms().up;
        let was = self.rank(before);
        let now = up.iter().filter(|&&up| froude >= up).count();
        if now >= was {
            return if now == was && was == 1 {
                before
            } else {
                self.ranked(now, lead)
            };
        }
        let kept = up.iter().filter(|&&up| froude >= up * DOWN).count();
        self.ranked(kept.min(was), lead)
    }

    fn rank(self, pattern: Pattern) -> usize {
        match pattern {
            Pattern::Walk => 0,
            Pattern::Trot | Pattern::Pace => 1,
            Pattern::Canter(_) => 2,
            Pattern::Gallop(_) | Pattern::RotaryGallop(_) | Pattern::Bound(_) => 3,
        }
    }

    fn ranked(self, rank: usize, lead: Lead) -> Pattern {
        match (rank, self.terms().fast) {
            (_, Fast::Hop) => Pattern::Bound(lead),
            (_, Fast::Amble) | (0, _) => Pattern::Walk,
            (_, Fast::Leap) => Pattern::Bound(lead),
            (_, Fast::Rocking) => Pattern::Gallop(lead),
            (1, Fast::Pacing) => Pattern::Pace,
            (1, _) | (_, Fast::Run) => Pattern::Trot,
            (2, _) => Pattern::Canter(lead),
            (_, Fast::Rotary) => Pattern::RotaryGallop(lead),
            (_, Fast::Transverse | Fast::Pacing) => Pattern::Gallop(lead),
            (_, Fast::Bound) => Pattern::Bound(lead),
        }
    }
}

/// How one animal goes: its kind's way, and how much of it its own legs take.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Way {
    /// Its kind's.
    pub manner: Manner,
    /// How much of its kind's step it takes at a walk and at anything faster.
    /// Long legs stand nearly straight and have the less to spare: at a full
    /// step they would let the trunk down, so they take a shorter one.
    pub(crate) room: [f32; 2],
    /// How far ahead of the last joint of its toes a hind foot and a fore one
    /// roll over, in metres: the tips of its claws, the edge of its hooves.
    pub(crate) toes: [f32; 2],
}

impl Way {
    /// A kind's way, its steps whole.
    #[must_use]
    pub const fn new(manner: Manner) -> Self {
        Self {
            manner,
            room: [1.0; 2],
            toes: [0.0; 2],
        }
    }

    pub(crate) fn terms(self) -> &'static Terms {
        self.manner.terms()
    }

    /// The Froude numbers its steps are longest at: at the end of its walk, and
    /// in each of its faster gaits.
    pub(crate) fn longest(self) -> [(f32, Pattern); 4] {
        let up = self.terms().up;
        [0.9999 * up[0], up[1] * 0.9999, up[2] * 0.9999, up[2] * 1.5]
            .map(|froude| (froude, self.manner.pattern(froude, Lead::Right)))
    }

    /// How far a stride goes at `froude`, in hip heights.
    pub(crate) fn stride(self, froude: f32) -> f32 {
        let whole = self.terms().stride * froude.det_powf(super::speed::QUADRUPED_STRIDE_POWER);
        whole * self.shorter(froude)
    }

    /// What a stride is shortened to at `froude`: the same through the walk, and
    /// back to a whole one by the canter, whose steps are kept short by the time
    /// a foot is down and not by the stride. Shortened by more and more toward
    /// the end of the walk, long legs took a shorter step the faster they went,
    /// and one stride belonged to two speeds.
    fn shorter(self, froude: f32) -> f32 {
        let up = self.terms().up;
        let share = 1.0 - ((froude - up[0]) / (up[1] - up[0])).clamp(0.0, 1.0);
        1.0 + (self.room[0] - 1.0) * share
    }

    /// The Froude number a stride of `length` hip heights is taken at.
    pub(crate) fn froude(self, length: f32) -> f32 {
        let up = self.terms().up;
        let taken = |whole: f32| {
            (whole / self.terms().stride).det_powf(1.0 / super::speed::QUADRUPED_STRIDE_POWER)
        };
        let mut least = taken(length);
        if self.room[0] >= 1.0 || least >= up[1] {
            return least;
        }
        let mut most = taken(length / self.room[0]);
        if most <= up[0] {
            return most;
        }
        // Over the trot the shortening runs out and has no inverse to write down,
        // but a stride grows with speed all through it.
        for _ in 0..18 {
            let half = 0.5 * (least + most);
            if self.stride(half) < length {
                least = half;
            } else {
                most = half;
            }
        }
        0.5 * (least + most)
    }

    /// The share of a stride each foot is down at `froude` in `pattern`.
    pub(crate) fn duty(self, pattern: Pattern, froude: f32) -> f32 {
        let terms = self.terms();
        let rank = self.manner.rank(pattern);
        if rank == 0 {
            let along = (froude / terms.up[0]).clamp(0.0, 1.0);
            let down = terms.walk[0] + (terms.walk[1] - terms.walk[0]) * along;
            if terms.fast != Fast::Amble {
                return down;
            }
            // One that never does anything but walk is held to what its legs
            // limit all the same, or it goes lower the faster it goes.
            let hurry = (froude / HURRIES).min(1.0);
            let far = terms.ground[0] + (terms.ground[2] - terms.ground[0]) * hurry;
            let stride = self.stride(froude).max(f32::EPSILON);
            return down.min(far / stride).max(ONE_DOWN);
        }
        let stride = self.stride(froude).max(f32::EPSILON);
        (terms.ground[rank - 1] * self.room[1] / stride).clamp(ALOFT[0], ALOFT[1])
    }
}

/// Where between a walk, a trot and a gallop a gait is, off its footfalls.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beat {
    /// One at a walk, nought once every foot is up longer than it is down.
    pub walk: f32,
    /// One where the hinds land together, nought where they land in turn.
    pub gallop: f32,
}

impl Beat {
    pub fn of(gait: &Gait) -> Self {
        let mut hinds = glam::Vec2::ZERO;
        for (limb, &offset) in gait.limbs.iter().zip(&gait.offsets) {
            if !limb.is_fore() {
                let (sin, cos) = crate::det::sin_cos(offset * std::f32::consts::TAU);
                hinds += glam::Vec2::new(cos, sin);
            }
        }
        Self {
            walk: ((gait.duty - 0.46) / 0.08).clamp(0.0, 1.0),
            gallop: (hinds.length() * 0.5).clamp(0.0, 1.0),
        }
    }

    /// The value of a triple of a row at this gait.
    pub fn read(self, [walk, trot, gallop]: [f32; 3]) -> f32 {
        let fast = trot + (gallop - trot) * self.gallop;
        fast + (walk - fast) * self.walk
    }
}

/// How far along its roll over the toes a foot is, `0..=1`: flat until it has
/// passed under the leg, up as it leaves, and flat again before it lands.
pub(crate) fn peeled(phase: Phase) -> f32 {
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    match phase {
        Phase::Stance(t) => ease((t - 0.6) / 0.4),
        Phase::Swing(t) => 1.0 - ease(t / 0.6),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Manner; 25] = [
        Manner::Dog,
        Manner::Cat,
        Manner::Bear,
        Manner::Horse,
        Manner::Deer,
        Manner::Cattle,
        Manner::Pig,
        Manner::Lizard,
        Manner::Crocodile,
        Manner::Tortoise,
        Manner::Dragon,
        Manner::Serpent,
        Manner::Hare,
        Manner::Squirrel,
        Manner::Weasel,
        Manner::Scamper,
        Manner::Badger,
        Manner::Trundle,
        Manner::Elephant,
        Manner::Rhino,
        Manner::Hippo,
        Manner::Camel,
        Manner::Giraffe,
        Manner::Strider,
        Manner::Runner,
    ];

    #[test]
    fn a_stride_is_read_back_at_the_speed_it_was_taken_at() {
        // Shortened for long legs as well: the walk's shortening runs out over
        // the trot, and a stride that did not grow with speed through it would
        // belong to two speeds.
        for manner in ALL {
            for room in [1.0, 0.75, 0.5] {
                let way = Way {
                    room: [room; 2],
                    ..Way::new(manner)
                };
                let mut before = 0.0;
                for step in 1..200u8 {
                    let froude = f32::from(step) * 0.04;
                    let stride = way.stride(froude);
                    assert!(
                        stride > before,
                        "{manner:?} at {froude}, {room} of its step"
                    );
                    before = stride;
                    let back = way.froude(stride);
                    assert!(
                        (back - froude).abs() < 0.001 * froude,
                        "{manner:?} at {froude}, {room} of its step, read back as {back}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_kind_leaves_the_ground_faster_than_a_walk_and_never_at_one() {
        for manner in ALL {
            let way = Way::new(manner);
            for step in 1..200u8 {
                let froude = f32::from(step) * 0.05;
                let pattern = manner.pattern(froude, Lead::Right);
                let duty = way.duty(pattern, froude);
                // An elephant has two feet up at a time when it hurries, and
                // still never all four.
                let least = if manner == Manner::Elephant {
                    0.5 - manner.terms().pair.min(0.5 - manner.terms().pair)
                } else {
                    0.5
                };
                assert_eq!(
                    duty >= least,
                    pattern == Pattern::Walk,
                    "{manner:?} at {froude}: {pattern:?}, a foot down {duty}"
                );
                assert_eq!(
                    manner.held(froude, pattern, Lead::Right),
                    pattern,
                    "{manner:?} at {froude} does not hold what it takes up"
                );
            }
        }
    }

    #[test]
    fn a_foot_is_flat_where_it_bears_and_where_it_lands() {
        for still in [
            Phase::Stance(0.0),
            Phase::Stance(0.6),
            Phase::Swing(0.6),
            Phase::Swing(1.0),
        ] {
            assert!(peeled(still) < 1.0e-6, "rolled at {still:?}");
        }
        let lifts = (peeled(Phase::Stance(1.0)), peeled(Phase::Swing(0.0)));
        assert!((lifts.0 - lifts.1).abs() < 1.0e-6, "{lifts:?}");
    }
}
