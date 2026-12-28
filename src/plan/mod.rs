//! Body plans: the parameters a record carries, and the skeletons they build.
//!
//! An [`Archetype`] is an open union of per-variant parameter structs, each
//! implementing [`BodyPlan`]. Adding a body plan means adding one variant and
//! one module, not editing a chain of `match` ladders scattered through the
//! crate.
//!
//! ## Semantic axes, not principal components
//!
//! Every axis here is hand-designed and named for what it means — `build`,
//! `shoulder_width`, `limb_length` — and each drives *several* skeleton
//! quantities at once. That is deliberate. Fitting a shape space to scan data
//! yields principal components nobody can steer by hand; authored axes with
//! their correlations written down are what make a slider feel like a slider.
//!
//! ## Meshability is an invariant, not a hope
//!
//! [`crate::cage::build_cage`] rejects joints whose sockets cannot clear each
//! other, and those limits are *geometric*: a chest of radius `r` needs its
//! clavicle to reach roughly `1.5 r` before an arm can attach. Rather than let a
//! slider wander into that wall, the derived quantities here are expressed as
//! multiples of the joint radius they must clear. The parameter sweep in
//! `tests/plan.rs` walks the whole space and asserts every combination meshes.

/// What every choice a plan stores by name shares (#366, #367, #368): its
/// list, its name both ways, its share-code byte both ways, and its serde as
/// the name. Each is a fieldless enum whose default is the plan's own, and a
/// name or byte this build does not know reads as that default, so a record
/// from a newer build keeps everything else whole.
macro_rules! named {
    ($kind:ident: $($variant:ident => $name:literal),+ $(,)?) => {
        impl $kind {
            /// Every choice, in the order their share-code bytes run.
            pub const ALL: [$kind; named!(@count $($variant)+)] = [$($kind::$variant),+];

            /// Its name, as written in a record.
            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $($kind::$variant => $name),+
                }
            }

            /// The choice a record's name says, or the default for one this
            /// build does not know.
            #[must_use]
            pub fn named(name: &str) -> Self {
                Self::ALL
                    .into_iter()
                    .find(|choice| choice.name() == name)
                    .unwrap_or_default()
            }

            /// Its byte on a share code.
            fn code(self) -> u8 {
                Self::ALL
                    .iter()
                    .position(|&choice| choice == self)
                    .unwrap_or(0) as u8
            }

            /// The choice a share-code byte names, or the default for one
            /// this build does not know.
            fn from_code(code: u8) -> Self {
                Self::ALL.get(code as usize).copied().unwrap_or_default()
            }
        }

        impl Serialize for $kind {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.name())
            }
        }

        impl<'de> Deserialize<'de> for $kind {
            fn deserialize<D: serde::Deserializer<'de>>(
                deserializer: D,
            ) -> Result<Self, D::Error> {
                let name = String::deserialize(deserializer)?;
                Ok(Self::named(&name))
            }
        }
    };
    (@count $($variant:ident)+) => { 0 $(+ named!(@one $variant))+ };
    (@one $variant:ident) => { 1 };
}

mod anatomy;
mod animal;
pub(crate) mod beast_foot;
pub(crate) mod beast_head;
mod coat;
mod composites;
pub(crate) mod derive;
mod fur;
mod humanoid;
pub mod kin;
mod ornament;
mod plumage;
mod quadruped;
mod winged;
pub(crate) mod winged_foot;
mod winged_fur;
mod zone;

use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;
use serde::{Deserialize, Serialize};

use crate::skeleton::Skeleton;

pub use anatomy::{Anatomy, FootKind, HeadKind, Legs, TrunkKind};
pub use animal::{AnimalParams, Cross, OwnColours};
pub use beast_foot::BeastFeet;
pub use beast_head::BeastHead;
pub use coat::{Agouti, Coat, CoatChannel, CoatColours, Fantasy, Pattern, Pigment, White};
pub use composites::{
    AGE_PIVOT, AGE_RANGE, BODY_FAT_RANGE, CompositePriors, Composites, DEFAULT_AGE,
    DEFAULT_BODY_FAT,
};
pub use fur::Fur;
pub use humanoid::HumanoidParams;
pub use kin::{Blended, Kin, Lineage};
pub use ornament::{
    Antlers, CURVE_RANGE, FLUTES_RANGE, FORK_RANGE, Horn, LENGTH_RANGE, ORNAMENT_SWATCHES,
    Ornament, OrnamentKind, Ornaments, POINTS_RANGE, TAPER_RANGE, THICKNESS_RANGE, TWIST_RANGE,
};
pub use plumage::{Plumage, PlumagePattern};
pub use quadruped::{Family, Feet, Nose, Pupil, QuadrupedParams};
pub use winged::{WingedFamily, WingedParams};
pub use winged_foot::{Toes, WingedFoot};
pub(crate) use winged_fur::WingedMarks;
pub use zone::{Limb, Zone};

/// Smallest and largest biped stature accepted, in metres.
#[must_use]
pub fn humanoid_height_range() -> (f32, f32) {
    humanoid::HEIGHT_RANGE
}

/// Smallest and largest quadruped back height accepted, in metres.
#[must_use]
pub fn quadruped_height_range() -> (f32, f32) {
    quadruped::HEIGHT_RANGE
}

/// Smallest and largest winged head-and-body length in the plan's
/// conservative range, in metres (#420): a cat's to a dog's at a game's scale.
#[must_use]
pub fn winged_size_range() -> (f32, f32) {
    winged::SIZE_RANGE
}

/// A group of axes that can be locked or re-rolled together.
///
/// Categories are what a creator's lock toggles act on: re-rolling with
/// `Category::Build` locked keeps the body's mass while everything else
/// changes. Each category draws from its own seed stream, so locking one group
/// never reshuffles another.
///
/// ## What a category is for
///
/// **A lock answers "what do I want to keep while I roll again", and the
/// grouping is only right if it can answer that.** A single category covering
/// head size, extremity size, skull breadth, face length, skin, eyes, face
/// and hair all at once — eight kinds of thing, including the two that most
/// decide whether two seeds read as two people — cannot answer it: somebody
/// who has found a skull they like and wants a different complexion could not
/// say so.
///
/// So the head's shape, its colouring and its hair are [`Category::Head`],
/// [`Category::Colouring`] and [`Category::Hair`], extremity size sits with
/// the proportions it belongs with, and the composite that fits nowhere else
/// gets its own bit. The line drawn: **a category is a thing a creator would
/// keep on purpose**, which is why colouring and hair are separate from the
/// shape they sit on, and why one axis on its own can still earn a bit if
/// nothing else is like it.
///
/// ## The bitmask is open
///
/// Unknown bits round-trip untouched, so a newer client's locks survive a
/// round trip through an older one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Category {
    /// Overall size — how tall or long the body is.
    Stature,
    /// Mass and how it is carried: the `mass` and `bodyFat` composites, the
    /// `build` and `muscle` axes they replaced, and the chest.
    ///
    /// **The chest is here rather than in [`Self::Frame`], and the choice is a
    /// promise to a creator with a lock set** (#273). Frame is the skeleton —
    /// the frame axis, the shoulders, the hips — and a chest is soft tissue
    /// carried on it: what fills it is `mass` and `bodyFat`, which are this
    /// category's own composites. Someone who locks Build to keep a heavy body
    /// heavy expects its chest to stay with it; someone who locks Frame to hold
    /// a silhouette expects the skeleton and not the flesh.
    Build,
    /// Skeletal frame: the `femininity` composite, shoulder and hip width.
    ///
    /// On a quadruped, which has no frame axis, it holds what kind of animal
    /// the body is - its family, its cross and the blend, drawn first of all
    /// (#366) - and its body length.
    Frame,
    /// Relative lengths of limbs, neck and tail, and the size of hands and feet.
    ///
    /// Extremity size belongs here rather than with the head: a hand is a
    /// proportion of the arm it ends, and nobody locks a face to hold a hand.
    Proportions,
    /// The shape of the head: its size, breadth and face length, the eyes, and
    /// the nose, brow, mouth and ears carved into it.
    ///
    /// On a beast it holds what the head wears too (#403), a creator's or a rare
    /// roll's: a re-roll of an unlocked head puts what its seed draws in their place.
    ///
    /// Shape only. What colour any of it is belongs to [`Category::Colouring`],
    /// and what grows on top belongs to [`Category::Hair`] — the split this
    /// category exists for.
    Head,
    /// Complexion: tone, undertone, blush, freckles and stubble.
    ///
    /// On a beast, its coat, and with it the free colours over the coat (#403), a
    /// creator's or a rare roll's: a re-roll of an unlocked colouring puts what its
    /// seed draws in their place.
    Colouring,
    /// Hair: its length, volume, hairline, part, wave, curl and shade.
    Hair,
    /// How old the body is.
    ///
    /// Its own bit because it belongs to no other group and reaches all of
    /// them — age moves the body, the skull and the skin together — so folding
    /// it into any one of them would make that lock a lie about the other two.
    Age,
    /// What it is wearing: each garment's colour, length and texture.
    ///
    /// Its own bit, and the plainest case of the rule this enum is drawn by: an
    /// outfit is the thing on a body most often kept while the body under it
    /// is re-rolled, and the thing most often re-rolled on a body somebody has
    /// finished (#358).
    Outfit,
    /// What nobody is born with: horns, wings, scales, glowing eyes.
    ///
    /// Its own bit, because a creator who has given somebody wings keeps them
    /// whatever else is rolled, and most rolls carry none (#573). Last in the
    /// list, so every bit before it keeps its place in a stored lock set.
    Extras,
}

impl Category {
    /// Every category, in creator-panel order.
    pub const ALL: [Category; 10] = [
        Category::Stature,
        Category::Build,
        Category::Frame,
        Category::Proportions,
        Category::Head,
        Category::Colouring,
        Category::Hair,
        Category::Age,
        Category::Outfit,
        Category::Extras,
    ];

    /// The bit this category occupies in a lock set.
    #[must_use]
    pub fn bit(self) -> u32 {
        1 << (self as u32)
    }
}

/// One re-roll's random draws, with an independent stream per named axis.
///
/// Drawing every axis in sequence from one stream is reproducible but not
/// *stable*: inserting an axis shifts every draw after it, so the same seed
/// yields a different person than it did before the insertion. A record keeps
/// its seed precisely so a look can be reproduced, and there is no way for a
/// reader to notice that the promise has been broken.
///
/// Keying each stream on the axis's own name removes the coupling entirely.
/// Adding, removing or reordering an axis changes that axis and nothing else,
/// which is what makes the seed worth storing. The cost is that axis names are
/// now part of the wire contract in the same way field names are: renaming one
/// re-rolls it.
///
/// Names are namespaced by the struct they belong to — `humanoid.height`,
/// `skin.melanin` — because two axes called `height` on different plans must not
/// share a stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rolls {
    seed: i64,
}

impl Rolls {
    /// The draws for one seed.
    #[must_use]
    pub fn new(seed: i64) -> Self {
        Self { seed }
    }

    /// The stream one named axis draws from.
    ///
    /// FNV-1a over the name, mixed into the seed. Any decent hash would do; what
    /// matters is that it depends on the name and on nothing else about where
    /// the axis sits.
    #[must_use]
    pub fn stream(&self, axis: &str) -> Pcg64Mcg {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in axis.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        Pcg64Mcg::seed_from_u64((self.seed as u64) ^ hash)
    }

    /// A value drawn uniformly from `low..=high`.
    #[must_use]
    pub fn range(&self, axis: &str, low: f32, high: f32) -> f32 {
        use rand::Rng;
        self.stream(axis).random_range(low..=high)
    }

    /// Whether a one-in-`probability` event happened.
    #[must_use]
    pub fn chance(&self, axis: &str, probability: f64) -> bool {
        use rand::Rng;
        self.stream(axis).random_bool(probability)
    }

    /// One of several outcomes, drawn against their relative weights.
    ///
    /// **Because a catalogue is not an axis.** Every hair region carries a
    /// catalogue of base styles, and a style is not a number between two
    /// ends — picking one with a `range` and a stack of thresholds would put the
    /// distribution in the caller and spell it differently at each of the five
    /// call sites.
    ///
    /// Weights are relative and need not sum to anything; a zero weight is never
    /// drawn. One draw from the axis's own stream, so the independence contract
    /// above holds: re-weighting a catalogue moves that catalogue and nothing
    /// else on any seed.
    ///
    /// Returns `0` for an empty table or one that sums to nothing, because the
    /// alternative is a panic in a re-roll — and every caller here has a first
    /// entry that is a reasonable answer.
    #[must_use]
    pub fn pick(&self, axis: &str, weights: &[f32]) -> usize {
        let total: f32 = weights.iter().filter(|weight| **weight > 0.0).sum();
        if total <= 0.0 {
            return 0;
        }
        let mut at = self.range(axis, 0.0, total);
        for (index, weight) in weights.iter().enumerate() {
            if *weight <= 0.0 {
                continue;
            }
            at -= weight;
            if at <= 0.0 {
                return index;
            }
        }
        // Only reachable if the draw landed exactly on the total, which
        // `random_range` includes.
        weights
            .iter()
            .rposition(|weight| *weight > 0.0)
            .unwrap_or(0)
    }

    /// A shape axis drawn as a person first and an extreme rarely.
    ///
    /// A uniform draw inside a fence encodes a judgement — "a re-roll that
    /// reaches the bounds makes every third seed a caricature" — as a wall.
    /// This keeps the judgement while removing the wall: the bulk is a
    /// Gaussian centred on the axis's own
    /// **default** with `sigma` half the old fence's width, so a typical draw
    /// lands where it always did, and the tail is a `WILDCARD` chance of a
    /// uniform draw over the whole exploration `range`, because a clamped
    /// Gaussian at four sigma never lands and "rare" must not mean "never".
    ///
    /// Out-of-range bulk draws are **reflected** at the bounds rather than
    /// clamped. An axis whose default sits on its own range edge — `muscle`
    /// defaults to `0.0` at the bottom of `0..` — would otherwise put half its
    /// mass in an atom exactly on the edge; folding the distribution keeps the
    /// mass near the default without the spike.
    ///
    /// All draws come from the axis's own named stream, in a fixed order, so
    /// the independence contract [`Rolls`] documents survives: adding an axis
    /// moves no other axis on any seed. The *distribution* change is what
    /// `GENERATOR_VERSION` moves for.
    #[must_use]
    pub fn shape(&self, axis: &str, default: f32, sigma: f32, range: (f32, f32)) -> f32 {
        use rand::Rng;
        let mut stream = self.stream(axis);
        if stream.random_bool(WILDCARD) {
            return stream.random_range(range.0..=range.1);
        }
        bell(&mut stream, default, sigma, range)
    }

    /// An axis whose population has two peaks, drawn as [`Self::shape`] draws
    /// one: the same wildcard first, then a fair coin for which peak, then the
    /// same Gaussian on it.
    ///
    /// **Because one bell cannot describe a population made of two.** The frame
    /// axis is the case (#486, Overlands #1953, owner call): its two references
    /// are the measured male and female bodies at `-1` and `+1`, and a single
    /// bell centred between them made the androgynous middle the commonest body
    /// a re-roll drew - the one body the references say is rarest. Two equal
    /// bells, one on each reference, put the bulk where people are and leave the
    /// middle reachable rather than typical; the wildcard keeps every point of
    /// the envelope a roll away, as it does for every shape axis.
    ///
    /// **The draw order is the contract**, as `shape`'s is: the wildcard coin,
    /// the mode coin, then the Box-Muller pair, all from the axis's own named
    /// stream, so axis independence holds and the same seed draws the same
    /// value on every build. The Gaussian is `shape`'s own, shared rather than
    /// copied, so every `shape` axis draws what it always drew to the bit.
    ///
    /// `modes.0` is taken when the coin comes up false, `modes.1` when it comes
    /// up true. Reflected at the bounds and clamped, as `shape` is.
    ///
    /// Provenance: **owner call** for the shape of the population (#1953),
    /// written to keep `shape`'s stream contract.
    #[must_use]
    pub fn bimodal(&self, axis: &str, modes: (f32, f32), sigma: f32, range: (f32, f32)) -> f32 {
        use rand::Rng;
        let mut stream = self.stream(axis);
        if stream.random_bool(WILDCARD) {
            return stream.random_range(range.0..=range.1);
        }
        let centre = if stream.random_bool(0.5) {
            modes.1
        } else {
            modes.0
        };
        bell(&mut stream, centre, sigma, range)
    }
}

/// How far `at` has come from `from` to `to`, `0` to `1`, without a corner at
/// either end.
pub(crate) fn ramp(from: f32, to: f32, at: f32) -> f32 {
    let along = ((at - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}

/// The Gaussian [`Rolls::shape`] and [`Rolls::bimodal`] draw their bulk from:
/// `centre + sigma * N(0, 1)` off the stream's next two uniforms, reflected at
/// the bounds and clamped into them.
///
/// Box-Muller from two uniforms: exact, allocation-free, and stable - this pair
/// of draws is the wire contract for every stored seed, so it lives in one
/// place for both callers.
fn bell(stream: &mut Pcg64Mcg, centre: f32, sigma: f32, range: (f32, f32)) -> f32 {
    use rand::Rng;
    let (a, b): (f32, f32) = (
        stream.random_range(f32::EPSILON..=1.0),
        stream.random_range(0.0..1.0),
    );
    let normal = (-2.0 * a.ln()).sqrt() * (std::f32::consts::TAU * b).cos();
    let mut value = centre + sigma * normal;
    if value < range.0 {
        value = range.0 + (range.0 - value);
    }
    if value > range.1 {
        value = range.1 - (value - range.1);
    }
    value.clamp(range.0, range.1)
}

/// How often [`Rolls::shape`] ignores the Gaussian and draws anywhere.
///
/// With about twenty shape axes on a body, one in thirty per axis means most
/// bodies carry no wild axis and every third or so carries one — exploration
/// without every seed being a caricature.
/// Provenance: **tuned by render**, over reroll contact sheets.
const WILDCARD: f64 = 1.0 / 30.0;

/// How far past its conservative range an axis may be pushed, as a factor on
/// each bound's distance from the axis's own default.
///
/// The conservative ranges were chosen so no slider could distort a body;
/// *exploration* is deliberately not so limited, and the records already
/// carry the values (scaled i64, no format ceiling at ±1).
/// The stored unit's MEANING does not change — a stored `0.7` nose is the nose
/// it always was — the envelope just continues past the old ends. Extremes are
/// bounded by the one contract that cannot bend: a sanitised record must
/// always mesh, so any axis whose tripled end breaks the cage is pulled in at
/// its own `sanitize`, with the wall recorded beside it.
pub const EXPLORE: f32 = 3.0;

/// The exploration envelope of an axis: its conservative range, stretched
/// [`EXPLORE`]× about the axis's own default.
#[must_use]
pub fn explore_range(default: f32, conservative: (f32, f32)) -> (f32, f32) {
    (
        default + EXPLORE * (conservative.0 - default),
        default + EXPLORE * (conservative.1 - default),
    )
}

/// Behaviour every body plan provides.
pub trait BodyPlan: Sized {
    /// Clamps every axis into its valid range.
    ///
    /// Must be idempotent: sanitising twice equals sanitising once, and a
    /// sanitised record must always mesh. A non-finite axis — which the public
    /// Rust API can be handed, and which is what a creator UI produces when a
    /// slider is fed a division that blew up — takes that axis's documented
    /// default. Build each axis with `plan::sanitize_axis` and both hold by
    /// construction; do the clamping by hand and the `NaN` guard is silently
    /// lost — `sanitize_axis`'s docs walk through why.
    fn sanitize(&mut self);

    /// What the parts of the body this plan builds are (#365).
    ///
    /// Stamped on the skeleton [`Self::skeleton`] returns, so every pass
    /// downstream reads it off the rig rather than guessing it from how many
    /// feet the body stands on.
    fn anatomy(&self) -> Anatomy;

    /// Where a re-roll centres the composites this plan reads (#178), and
    /// whether it reads the frame axis at all. See [`CompositePriors`].
    fn composite_priors(&self) -> CompositePriors;

    /// The iris a re-roll paints at `shade`, a draw in `0..=1` (#368): a
    /// person's pigment ramp unless the plan's own eyes are other - a cat's
    /// amber and green, a horse's dark brown.
    #[must_use]
    fn iris(&self, shade: f32) -> [f32; 3] {
        crate::face::eye::iris_pigment(shade)
    }

    /// Builds the capsule graph this plan describes.
    ///
    /// The result is always meshable by [`crate::cage::build_cage`] for any
    /// sanitised parameters, and carries [`Self::anatomy`].
    fn skeleton(&self, composites: &Composites) -> Skeleton;

    /// Draws fresh values for the axes belonging to `category`.
    ///
    /// Each axis draws from its own named stream — see [`Rolls`] — so adding one
    /// never changes what the others produce for a given seed.
    ///
    /// **`composites` are already drawn when this is called, and that ordering
    /// is the whole of the reroll design.** A plan's axes are OFFSETS on what
    /// the composites derive, so they are drawn second and drawn small; a plan
    /// that wants to correlate — stature with the frame axis, say — reads them
    /// here rather than rolling a quantity the composites have already decided.
    /// What may NOT move is which stream an axis draws from: correlation shifts
    /// a draw's mean and width, never its stream, so adding an axis still
    /// disturbs nothing.
    fn reroll(&mut self, category: Category, rolls: &Rolls, composites: &Composites);

    /// Appends this plan's quantised parameters to a share code.
    fn encode(&self, out: &mut Vec<u8>);

    /// Reads parameters back from a share code.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError::Truncated`] if the payload ends early.
    fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError>;

    /// Reads parameters from a **version-9** share code.
    ///
    /// Version 10 reshaped the quadruped's payload alone: its `build` and
    /// `muscle` came out of the middle of it, retired into the composites
    /// (#178), and its family, its cross and the six axes that came with them
    /// were appended (#366). A quadruped's version-9 payload is the eight axes
    /// it carried from version 4 - the two retired ones read and dropped - and a
    /// code minted before the families meant the plan's neutral dog. **Identical
    /// to [`Self::decode`] on every plan version 10 did not touch**, which
    /// today is the humanoid.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError::Truncated`] if the payload ends early.
    fn decode_pre_families(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError>;

    /// Reads parameters from a **version-8** share code.
    ///
    /// Version 9 appended `chestSpacing` and `chestFullness` — where a chest's
    /// volume sits, across the ribcage and up it. Version 8 carries the
    /// humanoid's layout without them, and a code written before an axis
    /// existed means that axis's neutral rather than a gap to be guessed at. A
    /// quadruped's payload did not move from version 4 to 9, so its version-8
    /// codes read through [`Self::decode_pre_families`].
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError::Truncated`] if the payload ends early.
    fn decode_pre_distribution(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError>;

    /// Reads parameters from a **version-6 or version-7** share code.
    ///
    /// Version 8 appended the chest axes; those two versions carry the
    /// humanoid's layout without them, and a code written before an axis
    /// existed means that axis's neutral rather than a gap to be guessed at. A
    /// quadruped's read through [`Self::decode_pre_families`], for
    /// [`Self::decode_pre_distribution`]'s reason.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError::Truncated`] if the payload ends early.
    fn decode_pre_chest(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError>;

    /// Reads parameters from a **version-3** share code.
    ///
    /// Version 4 widened each byte's span to the exploration envelope; the
    /// old codes map ±1 and `0..1` and must go on meaning the body they named
    /// when they were written down.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError::Truncated`] if the payload ends early.
    fn decode_legacy(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError>;

    /// Reads parameters from a **version-4 or version-5** share code.
    ///
    /// Between them, those two versions carried a humanoid payload with two
    /// dead bytes in the middle of it: `build` and `muscle` retired into
    /// `mass` and `bodyFat`, and their slots were held rather than removed so
    /// that codes minted before the retirement went on decoding at the right
    /// offsets. Version 6 removes the slots, so the older layout needs a path
    /// of its own — this one.
    ///
    /// **Identical to the version-6 reader on every plan whose axes did not
    /// retire then**, which is why it is a plain method rather than a flag: the
    /// quadruped's `build` and `muscle` were live axes until version 10 retired
    /// them in turn (#178), so its version-4 to version-9 layouts are the same
    /// bytes, all read through [`Self::decode_pre_families`].
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError::Truncated`] if the payload ends early.
    fn decode_reserved(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError>;
}

/// Why a body plan could not be read from a share code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PlanDecodeError {
    /// The payload ran out before every axis was read.
    #[error("share code payload ended early")]
    Truncated,
    /// The archetype tag is not one this build knows.
    #[error("unknown archetype tag {0}")]
    UnknownArchetype(u8),
}

/// Type name of the humanoid variant, in the shared definitions lexicon.
pub const HUMANOID_TYPE: &str = "network.symbios.avatar.defs#humanoid";
/// Type name of the quadruped variant.
pub const QUADRUPED_TYPE: &str = "network.symbios.avatar.defs#quadruped";
/// Type name of the winged variant (#420): a bird, a bat, a glider.
pub const WINGED_TYPE: &str = "network.symbios.avatar.defs#winged";
/// Type name of the animal variant, in the shared definitions lexicon.
pub const ANIMAL_TYPE: &str = "network.symbios.avatar.defs#animal";

/// Which kind of body a record describes.
///
/// An open union discriminated by `$type`, as AT Protocol lexicons require:
/// each variant names a definition in `network.symbios.avatar.defs`, so a reader
/// that does not know a variant can recognise that fact rather than mis-render
/// the body. New archetypes are added as variants without disturbing old ones.
///
/// **Open means a reader must survive a `$type` it has never heard of.** More
/// creature archetypes are coming by design, so the day one exists every
/// deployed client would otherwise lose the ability to render even a
/// placeholder — a derived `Deserialize` fails the whole record on an unknown
/// variant, taking the name, the seed and the locks down with the body. The
/// [`Archetype::Unknown`] variant keeps the type name and every field verbatim
/// so a read-modify-write cannot destroy a body this build does not understand,
/// and [`Archetype::is_understood`] lets a client say so rather than pretend.
// A beast's plan is the largest by what it can wear (#402). A record holds one per
// body and it is cloned about as often as a record is, so a box would save nothing
// and take `Copy` off a plan every editor matches by value.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq)]
pub enum Archetype {
    /// An upright biped.
    Humanoid(HumanoidParams),
    /// A four-legged creature.
    Quadruped(QuadrupedParams),
    /// A winged creature (#420): a bird, a bat, a sugar glider or a cross.
    ///
    /// **A build from before it reads it as [`Self::Unknown`]**, and builds
    /// the honest stand-in: nothing about the plan is on a field an older
    /// reader knows, so its record survives that reader's rewrite whole.
    Winged(WingedParams),
    /// An animal of a species, real or fabled (#577): see [`crate::animal`].
    ///
    /// A build from before it reads it as [`Self::Unknown`], as it does a
    /// winged one.
    Animal(AnimalParams),
    /// A body this build does not know about, preserved as written.
    Unknown {
        /// The `$type` that was read.
        type_name: String,
        /// Every other field, kept so writing the record back loses nothing.
        fields: serde_json::Map<String, serde_json::Value>,
    },
}

impl Serialize for Archetype {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let (type_name, body) = match self {
            Archetype::Humanoid(params) => (HUMANOID_TYPE, serde_json::to_value(params)),
            Archetype::Quadruped(params) => (QUADRUPED_TYPE, serde_json::to_value(params)),
            Archetype::Winged(params) => (WINGED_TYPE, serde_json::to_value(params)),
            Archetype::Animal(params) => (ANIMAL_TYPE, serde_json::to_value(params)),
            Archetype::Unknown { type_name, fields } => {
                let mut map = serializer.serialize_map(Some(fields.len() + 1))?;
                map.serialize_entry("$type", type_name)?;
                for (key, value) in fields {
                    map.serialize_entry(key, value)?;
                }
                return map.end();
            }
        };
        let body = body.map_err(serde::ser::Error::custom)?;
        let body = body
            .as_object()
            .ok_or_else(|| serde::ser::Error::custom("a body plan must serialise to an object"))?;
        let mut map = serializer.serialize_map(Some(body.len() + 1))?;
        map.serialize_entry("$type", type_name)?;
        for (key, value) in body {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Archetype {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error as _;
        // Read the object first, then dispatch on its `$type`. A derived
        // internally-tagged enum cannot express "and otherwise keep what you
        // were given", which is the whole requirement here.
        let mut value = serde_json::Map::deserialize(deserializer)?;
        let type_name = match value.remove("$type") {
            Some(serde_json::Value::String(name)) => name,
            // No discriminator at all: an older writer, or a hand-written
            // record. Treat it as the default body rather than as a loss.
            None => HUMANOID_TYPE.to_string(),
            Some(other) => {
                return Err(D::Error::custom(format!(
                    "$type must be a string, got {other}"
                )));
            }
        };
        let body = serde_json::Value::Object(value);
        match type_name.as_str() {
            HUMANOID_TYPE => serde_json::from_value(body)
                .map(Archetype::Humanoid)
                .map_err(D::Error::custom),
            QUADRUPED_TYPE => serde_json::from_value(body)
                .map(Archetype::Quadruped)
                .map_err(D::Error::custom),
            WINGED_TYPE => serde_json::from_value(body)
                .map(Archetype::Winged)
                .map_err(D::Error::custom),
            ANIMAL_TYPE => serde_json::from_value(body)
                .map(Archetype::Animal)
                .map_err(D::Error::custom),
            _ => Ok(Archetype::Unknown {
                type_name,
                fields: match body {
                    serde_json::Value::Object(fields) => fields,
                    _ => serde_json::Map::new(),
                },
            }),
        }
    }
}

impl Default for Archetype {
    fn default() -> Self {
        Archetype::Humanoid(HumanoidParams::default())
    }
}

impl Archetype {
    /// Tag byte identifying the variant inside a share code.
    ///
    /// Zero for a body this build does not understand: a share code carries
    /// quantised axes, and there are none to quantise for a plan whose axes are
    /// unknown.
    #[must_use]
    pub fn tag(&self) -> u8 {
        match self {
            Archetype::Humanoid(_) => 1,
            Archetype::Quadruped(_) => 2,
            Archetype::Winged(_) => winged::WINGED_TAG,
            Archetype::Animal(_) => animal::ANIMAL_TAG,
            Archetype::Unknown { .. } => 0,
        }
    }

    /// Human-readable name, for creator panels and diagnostics.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Archetype::Humanoid(_) => "humanoid",
            Archetype::Quadruped(_) => "quadruped",
            Archetype::Winged(_) => "winged",
            Archetype::Animal(_) => "animal",
            Archetype::Unknown { type_name, .. } => type_name,
        }
    }

    /// Whether this build knows what kind of body this is.
    ///
    /// A client showing an avatar it cannot render should say so — "this body
    /// needs a newer version" — rather than silently show the stand-in
    /// [`Archetype::skeleton`] hands back.
    #[must_use]
    pub fn is_understood(&self) -> bool {
        match self {
            Archetype::Humanoid(_) | Archetype::Quadruped(_) | Archetype::Winged(_) => true,
            Archetype::Animal(params) => params.is_understood(),
            Archetype::Unknown { .. } => false,
        }
    }

    /// Clamps the wrapped parameters into range.
    ///
    /// An unknown body is left exactly as it was read. Nothing here knows what
    /// its axes mean, so clamping them would be guessing, and guessing wrong
    /// destroys the record on the next write.
    pub fn sanitize(&mut self) {
        match self {
            Archetype::Humanoid(params) => params.sanitize(),
            Archetype::Quadruped(params) => params.sanitize(),
            Archetype::Winged(params) => params.sanitize(),
            Archetype::Animal(params) => params.sanitize(),
            Archetype::Unknown { .. } => {}
        }
    }

    /// What the parts of this body are (#365): its plan's
    /// [`BodyPlan::anatomy`].
    ///
    /// An unknown body is a person's, because the stand-in
    /// [`Archetype::skeleton`] builds for it is the default humanoid, and the
    /// anatomy has to describe the body that is actually built.
    #[must_use]
    pub fn anatomy(&self) -> Anatomy {
        match self {
            Archetype::Humanoid(params) => params.anatomy(),
            Archetype::Quadruped(params) => params.anatomy(),
            Archetype::Winged(params) => params.anatomy(),
            Archetype::Animal(params) => params.anatomy(),
            Archetype::Unknown { .. } => Anatomy::HUMAN,
        }
    }

    /// Where a re-roll centres this body's composites: its plan's
    /// [`BodyPlan::composite_priors`]. An unknown body is a person's, for
    /// [`Self::anatomy`]'s reason.
    #[must_use]
    pub fn composite_priors(&self) -> CompositePriors {
        match self {
            Archetype::Humanoid(params) => params.composite_priors(),
            Archetype::Quadruped(params) => params.composite_priors(),
            Archetype::Winged(params) => params.composite_priors(),
            Archetype::Animal(params) => params.composite_priors(),
            Archetype::Unknown { .. } => CompositePriors::PERSON,
        }
    }

    /// The iris a re-roll paints at `shade`: see [`BodyPlan::iris`].
    #[must_use]
    pub fn iris(&self, shade: f32) -> [f32; 3] {
        match self {
            Archetype::Humanoid(params) => params.iris(shade),
            Archetype::Quadruped(params) => params.iris(shade),
            Archetype::Winged(params) => params.iris(shade),
            Archetype::Animal(params) => params.iris(shade),
            Archetype::Unknown { .. } => crate::face::eye::iris_pigment(shade),
        }
    }

    /// Builds the capsule graph for these parameters.
    ///
    /// An unknown body gets the default humanoid, so a client renders a
    /// stand-in rather than nothing. Pair it with [`Archetype::is_understood`]:
    /// showing the stand-in *and* saying it is one is the honest behaviour;
    /// showing it silently is the substitution the lexicon warns against.
    #[must_use]
    pub fn skeleton(&self, composites: &Composites) -> Skeleton {
        match self {
            Archetype::Humanoid(params) => params.skeleton(composites),
            Archetype::Quadruped(params) => params.skeleton(composites),
            Archetype::Winged(params) => params.skeleton(composites),
            Archetype::Animal(params) => params.skeleton(composites),
            Archetype::Unknown { .. } => HumanoidParams::default().skeleton(composites),
        }
    }

    /// Draws what kind of body this is within its plan, before any of its
    /// axes are drawn (#366): a quadruped's family and whether it is a cross,
    /// which every axis it then draws is centred on. A person has no such
    /// draw, and an unknown body is left alone for [`Self::reroll`]'s reason.
    pub fn reroll_kind(&mut self, rolls: &Rolls) {
        match self {
            Archetype::Quadruped(params) => params.reroll_family(rolls),
            Archetype::Winged(params) => params.reroll_family(rolls),
            Archetype::Animal(params) => params.reroll_kind(rolls, None),
            Archetype::Humanoid(_) | Archetype::Unknown { .. } => {}
        }
    }

    /// Re-rolls one category of axes.
    ///
    /// An unknown body is left alone: re-rolling axes whose meaning is unknown
    /// would be inventing a body, not re-rolling one.
    pub fn reroll(&mut self, category: Category, rolls: &Rolls, composites: &Composites) {
        match self {
            Archetype::Humanoid(params) => params.reroll(category, rolls, composites),
            Archetype::Quadruped(params) => params.reroll(category, rolls, composites),
            Archetype::Winged(params) => params.reroll(category, rolls, composites),
            Archetype::Animal(params) => params.reroll(category, rolls, composites),
            Archetype::Unknown { .. } => {}
        }
    }

    /// Appends the tag and quantised parameters to a share code.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.push(self.tag());
        match self {
            Archetype::Humanoid(params) => params.encode(out),
            Archetype::Quadruped(params) => params.encode(out),
            Archetype::Winged(params) => params.encode(out),
            Archetype::Animal(params) => params.encode(out),
            Archetype::Unknown { .. } => {}
        }
    }

    /// Reads an archetype back from a share code payload.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError`] if the tag is unknown or the payload is short.
    pub fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let (&tag, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
        *bytes = rest;
        match tag {
            1 => Ok(Archetype::Humanoid(HumanoidParams::decode(bytes)?)),
            2 => Ok(Archetype::Quadruped(QuadrupedParams::decode(bytes)?)),
            winged::WINGED_TAG => Ok(Archetype::Winged(WingedParams::decode(bytes)?)),
            animal::ANIMAL_TAG => Ok(Archetype::Animal(AnimalParams::decode(bytes)?)),
            other => Err(PlanDecodeError::UnknownArchetype(other)),
        }
    }

    /// Reads an archetype from a **version-9** payload.
    ///
    /// See [`BodyPlan::decode_pre_families`]: the humanoid's payload as it is
    /// today, and the quadruped's with its retired `build` and `muscle` in it
    /// and none of the family, the cross or the six axes after it.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError`] if the tag is unknown or the payload is short.
    pub fn decode_pre_families(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let (&tag, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
        *bytes = rest;
        match tag {
            1 => Ok(Archetype::Humanoid(HumanoidParams::decode_pre_families(
                bytes,
            )?)),
            2 => Ok(Archetype::Quadruped(QuadrupedParams::decode_pre_families(
                bytes,
            )?)),
            winged::WINGED_TAG => Ok(Archetype::Winged(WingedParams::decode_pre_families(bytes)?)),
            other => Err(PlanDecodeError::UnknownArchetype(other)),
        }
    }

    /// Reads an archetype from a **version-3** share code payload.
    ///
    /// See [`BodyPlan::decode_legacy`]: same layout, narrower byte spans.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError`] if the tag is unknown or the payload is short.
    pub fn decode_legacy(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let (&tag, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
        *bytes = rest;
        match tag {
            1 => Ok(Archetype::Humanoid(HumanoidParams::decode_legacy(bytes)?)),
            2 => Ok(Archetype::Quadruped(QuadrupedParams::decode_legacy(bytes)?)),
            winged::WINGED_TAG => Ok(Archetype::Winged(WingedParams::decode_legacy(bytes)?)),
            other => Err(PlanDecodeError::UnknownArchetype(other)),
        }
    }

    /// Reads an archetype from a **version-8** payload.
    ///
    /// See [`BodyPlan::decode_pre_distribution`]: today's layout without
    /// `chestSpacing` and `chestFullness` on the end of the humanoid's.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError`] if the tag is unknown or the payload is short.
    pub fn decode_pre_distribution(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let (&tag, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
        *bytes = rest;
        match tag {
            1 => Ok(Archetype::Humanoid(
                HumanoidParams::decode_pre_distribution(bytes)?,
            )),
            2 => Ok(Archetype::Quadruped(
                QuadrupedParams::decode_pre_distribution(bytes)?,
            )),
            winged::WINGED_TAG => Ok(Archetype::Winged(WingedParams::decode_pre_distribution(
                bytes,
            )?)),
            other => Err(PlanDecodeError::UnknownArchetype(other)),
        }
    }

    /// Reads an archetype from a **version-6 or version-7** payload.
    ///
    /// See [`BodyPlan::decode_pre_chest`]: today's layout without the three
    /// chest axes on the end of the humanoid's.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError`] if the tag is unknown or the payload is short.
    pub fn decode_pre_chest(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let (&tag, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
        *bytes = rest;
        match tag {
            1 => Ok(Archetype::Humanoid(HumanoidParams::decode_pre_chest(
                bytes,
            )?)),
            2 => Ok(Archetype::Quadruped(QuadrupedParams::decode_pre_chest(
                bytes,
            )?)),
            winged::WINGED_TAG => Ok(Archetype::Winged(WingedParams::decode_pre_chest(bytes)?)),
            other => Err(PlanDecodeError::UnknownArchetype(other)),
        }
    }

    /// Reads an archetype from a **version-4 or version-5** payload.
    ///
    /// See [`BodyPlan::decode_reserved`]: the same spans, with the two slots
    /// `build` and `muscle` left behind them still on the wire.
    ///
    /// # Errors
    ///
    /// Returns [`PlanDecodeError`] if the tag is unknown or the payload is short.
    pub fn decode_reserved(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let (&tag, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
        *bytes = rest;
        match tag {
            1 => Ok(Archetype::Humanoid(HumanoidParams::decode_reserved(bytes)?)),
            2 => Ok(Archetype::Quadruped(QuadrupedParams::decode_reserved(
                bytes,
            )?)),
            winged::WINGED_TAG => Ok(Archetype::Winged(WingedParams::decode_reserved(bytes)?)),
            other => Err(PlanDecodeError::UnknownArchetype(other)),
        }
    }
}

/// Serialises axes as scaled integers.
///
/// The AT Protocol data model has **no floating-point type** — it was left out
/// so that records have one canonical binary encoding. Axes are therefore stored
/// as thousandths and lengths as millimetres, and the conversion lives here so
/// every parameter struct gets it right by construction.
pub(crate) mod scaled {
    use serde::{Deserialize, Deserializer, Serializer};

    /// One unit of the wire representation, in axis units.
    const SCALE: f32 = 1000.0;

    /// Writes a float as its scaled integer.
    ///
    /// **Written wide deliberately: narrowing to `i16` here would be a silent
    /// ceiling of 32.767 IN AXIS UNITS.** Nothing about the wire format asks
    /// for it: the value is emitted as an `i32` and read back as an `i64`, and
    /// [`deserialize`] says in as many words why it reads wide — an
    /// out-of-range value is bad data for `sanitize` to clamp, never a reason
    /// to lose a record. A writer that quietly truncates is the same defect
    /// from the other end, and it is worse, because the truncation is what
    /// gets stored.
    ///
    /// No shipped axis comes near that ceiling — every shape axis is inside
    /// the ±3 exploration envelope and every length is a stature in metres —
    /// but an axis with a large natural unit walks straight into it: forty
    /// years of age through this encoder is 40000 thousandths, which a narrow
    /// writer would store as 32.767. Age is a count instead, which is the
    /// honest representation anyway, and the test
    /// `an_axis_with_a_large_natural_unit_survives_the_thousandths_encoder`
    /// holds the door open for the next physical quantity.
    ///
    /// What bounds it is the `as` cast, which saturates: an axis would have
    /// to reach 2_147_483 in its own units to lose anything here, and a value
    /// that large is a caller that never sanitized. The principle — read wide,
    /// write wide, clamp in `sanitize` — is the module's throughout.
    ///
    /// # Errors
    ///
    /// Propagates the serialiser's own failure.
    pub fn serialize<S: Serializer>(value: &f32, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(scale(*value))
    }

    /// Reads a scaled integer back into a float.
    ///
    /// Read as `i64` — the widest AT Protocol integer — rather than as the `i32`
    /// the writer produces. A value outside the axis's range is bad *data* and
    /// belongs to `sanitize`, which clamps it; reading it narrowly makes it a
    /// bad *parse* instead, and the whole record is lost over one field being
    /// out of bounds. Sanitising cannot run on a record that would not load.
    ///
    /// # Errors
    ///
    /// Propagates the deserialiser's own failure.
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
        Ok(unscale(i64::deserialize(deserializer)?))
    }

    /// Reads a count that must survive being out of range.
    ///
    /// The same argument as [`deserialize`]: a hair group count of four billion
    /// is a value for `sanitize` to clamp, not a reason to lose the avatar.
    ///
    /// # Errors
    ///
    /// Propagates the deserialiser's own failure.
    pub fn deserialize_count<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u32, D::Error> {
        Ok(i64::deserialize(deserializer)?.clamp(0, i64::from(u32::MAX)) as u32)
    }

    /// Writes a count.
    ///
    /// # Errors
    ///
    /// Propagates the serialiser's own failure.
    pub fn serialize_count<S: Serializer>(value: &u32, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(i64::from(*value))
    }

    /// Snaps a value to the precision the wire format can carry.
    ///
    /// Sanitising applies this so a record in memory is exactly the record that
    /// will be written: without it, a value round-trips to something slightly
    /// different and nothing downstream can be compared for equality.
    /// The same encoding for a colour, which is three of them.
    ///
    /// **Colours are axes too, and it is an easy thing to miss.** A record
    /// carries two sRGB triples per hair region, and `#[serde(with = "scaled")]`
    /// is written for one value and says nothing about an array of them — so
    /// plain floats are the path of least resistance, and the guard that
    /// exists for exactly this
    /// (`axes_are_written_as_integers_because_atproto_has_no_float_type`)
    /// is what catches the slip. The AT Protocol data model omits floats
    /// deliberately, so a record carrying one is a record other software
    /// on the network cannot represent.
    pub mod triple {
        use serde::{Deserialize, Deserializer, Serializer, ser::SerializeSeq};

        /// Writes three floats as their scaled integers.
        pub fn serialize<S: Serializer>(
            value: &[f32; 3],
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            let mut seq = serializer.serialize_seq(Some(value.len()))?;
            for channel in value {
                seq.serialize_element(&super::scale(*channel))?;
            }
            seq.end()
        }

        /// Reads them back, wide for the same reason the single value is: an
        /// out-of-range channel is bad data for `sanitize` to clamp, never a
        /// reason to lose a record.
        pub fn deserialize<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<[f32; 3], D::Error> {
            let raw = <[i64; 3]>::deserialize(deserializer)?;
            Ok(raw.map(super::unscale))
        }
    }

    /// The same for a colour that may not be there (#401): `null` and an absent
    /// key both read as `None`, and a writer leaves `None` off.
    pub mod chosen {
        use serde::{Deserialize, Deserializer, Serialize, Serializer};

        /// Writes the colour, if there is one, as [`super::triple`] does.
        // serde's `with` hands a field by reference, whatever its size.
        #[allow(clippy::ref_option)]
        pub fn serialize<S: Serializer>(
            value: &Option<[f32; 3]>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            value
                .map(|parts| parts.map(super::scale))
                .serialize(serializer)
        }

        /// Reads it back, wide for [`super::triple`]'s reason.
        pub fn deserialize<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<Option<[f32; 3]>, D::Error> {
            let raw = Option::<[i64; 3]>::deserialize(deserializer)?;
            Ok(raw.map(|parts| parts.map(super::unscale)))
        }
    }

    /// The same for an axis that may not be there.
    pub mod chosen_one {
        use serde::{Deserialize, Deserializer, Serialize, Serializer};

        /// Writes the axis, if there is one, as [`super::serialize`] does.
        // serde's `with` hands a field by reference, whatever its size.
        #[allow(clippy::ref_option)]
        pub fn serialize<S: Serializer>(
            value: &Option<f32>,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            value.map(super::scale).serialize(serializer)
        }

        /// Reads it back, wide for [`super::deserialize`]'s reason.
        pub fn deserialize<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<Option<f32>, D::Error> {
            Ok(Option::<i64>::deserialize(deserializer)?.map(super::unscale))
        }
    }

    /// One channel or axis, as the integer that goes on the wire.
    ///
    /// Shared by [`serialize`] and [`triple::serialize`] so the two encodings
    /// cannot drift: a colour that round-trips differently from an axis is a
    /// record whose two halves were written by different rules.
    fn scale(value: f32) -> i32 {
        let scaled = if value.is_finite() {
            (value * SCALE).round()
        } else {
            0.0
        };
        scaled as i32
    }

    /// And back again.
    fn unscale(raw: i64) -> f32 {
        raw as f32 / SCALE
    }

    #[must_use]
    pub fn quantize(value: f32) -> f32 {
        if value.is_finite() {
            (value * SCALE).round() / SCALE
        } else {
            0.0
        }
    }
}

/// Brings one axis into range: substitute, then clamp, then quantise.
///
/// **The order is the whole point, and getting it wrong is silent.**
/// `f32::clamp` propagates `NaN` rather than choosing a bound, and
/// [`scaled::quantize`] maps every non-finite value to `0.0` — so a guard
/// placed *after* those two can never fire, and the axis lands on zero
/// whatever its range says. The failure is only visible on an axis whose
/// range excludes zero, like `height`; every axis whose neutral IS zero
/// agrees with it by coincidence rather than by construction, which is what
/// lets the wrong order sit unnoticed.
///
/// So the fallback is passed in rather than assumed: callers hand over the
/// axis's own value from `Default::default()`, which cannot drift from the
/// documented default because it *is* the documented default. An axis added
/// later whose neutral is not zero is then correct for free — which is the
/// case this helper exists to serve, since nothing would have caught it.
///
/// Infinities take the fallback too, not the near bound. A slider cannot
/// produce one; an arithmetic accident upstream can, and answering it with a
/// 2.2 m body is a worse guess than answering with the default. This matches
/// `EyeParams::sanitize` and the hair and skin params, which already
/// substitute before clamping.
#[must_use]
pub(crate) fn sanitize_axis(value: f32, fallback: f32, range: (f32, f32)) -> f32 {
    let value = if value.is_finite() { value } else { fallback };
    scaled::quantize(value.clamp(range.0, range.1))
}

/// Quantises an axis to one byte over an explicit span.
///
/// The share code's byte has always mapped a fixed range; with the
/// exploration envelope the range is per-axis, so the span is a parameter and
/// the same constants `sanitize` clamps with are the ones the code writes
/// with — one authority, two consumers. Codes are deliberately lossy and a
/// wider span is coarser per step: a ±3 axis moves in ~0.024 steps against
/// the old ±1's 0.008, which is still below what a slider shows.
pub(crate) fn put_span(out: &mut Vec<u8>, value: f32, span: (f32, f32)) {
    let width = (span.1 - span.0).max(f32::EPSILON);
    let unit = ((value - span.0) / width).clamp(0.0, 1.0);
    out.push((unit * 255.0).round() as u8);
}

/// Reads a one-byte axis back over the same span it was written with.
pub(crate) fn take_span(bytes: &mut &[u8], span: (f32, f32)) -> Result<f32, PlanDecodeError> {
    let unit = f32::from(take_byte(bytes)?) / 255.0;
    Ok(span.0 + unit * (span.1 - span.0))
}

/// Quantises a `-1..=1` axis to one byte.
pub(crate) fn put_signed(out: &mut Vec<u8>, value: f32) {
    let unit = (value.clamp(-1.0, 1.0) + 1.0) * 0.5;
    out.push((unit * 255.0).round() as u8);
}

/// Reads a `-1..=1` axis from one byte.
pub(crate) fn take_signed(bytes: &mut &[u8]) -> Result<f32, PlanDecodeError> {
    Ok(f32::from(take_byte(bytes)?) / 255.0 * 2.0 - 1.0)
}

/// Quantises a `0..=1` axis to one byte.
pub(crate) fn put_unit(out: &mut Vec<u8>, value: f32) {
    out.push((value.clamp(0.0, 1.0) * 255.0).round() as u8);
}

/// Reads a `0..=1` axis from one byte.
pub(crate) fn take_unit(bytes: &mut &[u8]) -> Result<f32, PlanDecodeError> {
    Ok(f32::from(take_byte(bytes)?) / 255.0)
}

/// Quantises a length in metres to two bytes of millimetres.
pub(crate) fn put_length(out: &mut Vec<u8>, metres: f32) {
    let millimetres = (metres.max(0.0) * 1000.0).round().min(f32::from(u16::MAX)) as u16;
    out.extend_from_slice(&millimetres.to_le_bytes());
}

/// Reads a length in metres from two bytes of millimetres.
pub(crate) fn take_length(bytes: &mut &[u8]) -> Result<f32, PlanDecodeError> {
    let low = take_byte(bytes)?;
    let high = take_byte(bytes)?;
    Ok(f32::from(u16::from_le_bytes([low, high])) / 1000.0)
}

/// Pops one byte from the payload.
fn take_byte(bytes: &mut &[u8]) -> Result<u8, PlanDecodeError> {
    let (&first, rest) = bytes.split_first().ok_or(PlanDecodeError::Truncated)?;
    *bytes = rest;
    Ok(first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_draw_is_what_it_always_was() {
        // `shape`'s draw order - the wildcard coin, then the Box-Muller pair - is
        // the wire contract for every stored seed of every plan, beasts and
        // winged bodies included (#486). `bimodal` shares its Gaussian, and this
        // pins that factoring it out moved no draw: the values were read off the
        // tree before the factoring. Seeds and axes chosen so both arms are
        // crossed: seed 16 on `composites.mass` lands its wildcard.
        //
        // **Within a relative 1e-5, not to the bit, for the Gaussian arm**:
        // Box-Muller reads `ln` and `cos`, and a pinned bit pattern is one
        // glibc's. Under the gate's libm nudge the four Gaussian draws move up
        // to 12 last places (a relative 1.4e-6, `scripts/gate.sh --libm`), and
        // CI's libm is not this machine's. A changed draw order or a moved
        // stream gives a wholly different value, so a relative 1e-5 still
        // catches what this test is for. The wildcard draw is a uniform
        // `random_range` that reads no libm, and is held to the bit.
        let pinned = [
            (42, "composites.mass", 0.0, 1.0, (-3.0, 3.0), 3_197_666_373),
            (7, "humanoid.height", 1.75, 0.12, (0.1, 3.1), 1_072_911_421),
            (-3, "face.nose", 0.5, 0.375, (-1.0, 2.0), 3_195_739_968),
            (1, "quadruped.appeal", 0.6, 0.3, (0.0, 1.0), 1_057_155_154),
            (16, "composites.mass", 0.0, 1.0, (-3.0, 3.0), 1_074_469_052),
        ];
        for (seed, axis, default, sigma, range, bits) in pinned {
            let drawn = Rolls::new(seed).shape(axis, default, sigma, range);
            let want = f32::from_bits(bits);
            if seed == 16 {
                assert_eq!(
                    drawn.to_bits(),
                    bits,
                    "seed {seed} {axis}: the wildcard moved"
                );
            } else {
                assert!(
                    (drawn - want).abs() <= 1e-5 * want.abs(),
                    "seed {seed} {axis}: drew {drawn}, pinned {want}"
                );
            }
        }
    }

    #[test]
    fn a_bimodal_draw_has_two_peaks_and_a_trough() {
        // The frame axis's draw (#486): two equal bells at the references and
        // the wildcard over the envelope. Deterministic per seed and per axis
        // first, since a seed is worth storing only if it is.
        let draw =
            |seed: i64, axis: &str| Rolls::new(seed).bimodal(axis, (-1.0, 1.0), 0.4, (-3.0, 3.0));
        assert_eq!(draw(42, "axis.a").to_bits(), draw(42, "axis.a").to_bits());
        assert_ne!(draw(42, "axis.a"), draw(42, "axis.b"));
        assert_ne!(draw(42, "axis.a"), draw(43, "axis.a"));

        let count = 20_000;
        let all: Vec<f32> = (0..count).map(|seed| draw(seed, "axis.a")).collect();
        let share = |keep: &dyn Fn(f32) -> bool| {
            all.iter().filter(|value| keep(**value)).count() as f32 / count as f32
        };
        // Each side about half: the mode coin is fair.
        let (low, high) = (share(&|v| v < 0.0), share(&|v| v > 0.0));
        assert!(
            (0.47..0.53).contains(&low) && (0.47..0.53).contains(&high),
            "{low} {high}"
        );
        // A trough between: two bells of sigma 0.4 put 4% inside |x| < 0.3,
        // and the wildcard adds a third of a percent. One bell of sigma 1 on the
        // middle, the draw this replaced, put 23% there.
        let middle = share(&|v| v.abs() < 0.3);
        assert!((0.025..0.06).contains(&middle), "{middle} inside |x| < 0.3");
        // Two peaks near the modes: the densest 0.2-wide bin on each side
        // straddles its reference, and holds several times the middle's bin.
        let bins: Vec<f32> = (-15..15)
            .map(|bin| {
                let at = bin as f32 * 0.2;
                share(&|v| v >= at && v < at + 0.2)
            })
            .collect();
        let peak = |side: std::ops::Range<usize>| {
            side.max_by(|a, b| bins[*a].total_cmp(&bins[*b]))
                .map(|bin| (bin as f32 - 15.0) * 0.2 + 0.1)
                .expect("bins")
        };
        let (left, right) = (peak(0..15), peak(15..30));
        assert!(
            (left + 1.0).abs() < 0.25 && (right - 1.0).abs() < 0.25,
            "peaks at {left} {right}"
        );
        assert!(
            bins[15] < bins[19] / 4.0 && bins[14] < bins[10] / 4.0,
            "{bins:?}"
        );
        // And the wildcard still reaches past the bells: a bell of sigma 0.4
        // never lands at 2.5, a uniform draw over the envelope does.
        assert!(share(&|v| v.abs() > 2.5) > 0.001);
    }

    #[test]
    fn an_axis_with_a_large_natural_unit_survives_the_thousandths_encoder() {
        // #170, and the reason it is a test rather than a comment: `scaled`
        // used to narrow to `i16` before writing, which is a ceiling of 32.767
        // in AXIS UNITS and fires on nothing this crate ships. An axis whose
        // natural unit is large — a duration in seconds, a mass in kilograms,
        // the age in years #162 nearly stored — walked into it and was
        // truncated in silence rather than refused.
        #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
        struct Big {
            #[serde(with = "super::scaled")]
            axis: f32,
        }

        for value in [40.0f32, 1_000.0, -1_000.0] {
            let json = serde_json::to_string(&Big { axis: value }).expect("serialises");
            let thousandths = (value * 1000.0) as i64;
            assert!(
                json.contains(&thousandths.to_string()),
                "{value} was written as {json}, which is not {thousandths} thousandths"
            );
            let back: Big = serde_json::from_str(&json).expect("reads back");
            assert_eq!(back.axis, value);
        }
    }

    /// How far a zone's nodes reach along an axis, least and greatest.
    fn span(skeleton: &Skeleton, zone: Zone, axis: fn(glam::Vec3) -> f32) -> (f32, f32) {
        skeleton.nodes.iter().filter(|node| node.zone == zone).fold(
            (f32::MAX, f32::MIN),
            |(lo, hi), node| {
                let at = axis(node.position);
                (lo.min(at), hi.max(at))
            },
        )
    }

    /// **A body's left limbs are the ones at `+X`.**
    ///
    /// Stated as a coordinate convention rather than as a comparison between the
    /// two sides, because that is the difference between this and the test that
    /// let the body wear two right hands for as long as that code existed:
    /// a comparison of bounds is satisfied by a HALF TURN just as well as by a
    /// reflection, so it cannot tell a mirrored body from a correct one. Only an
    /// absolute statement can, and the absolute statement is glTF's: right-handed,
    /// `+Y` up, front at `+Z`, so right is `Z × Y` which is `−X`.
    ///
    /// The caller has to have shown its body faces `+Z` first, off the body's own
    /// geometry — that is the other half of the convention and it is measured
    /// per plan below, not assumed here.
    fn assert_left_limbs_are_at_positive_x(skeleton: &Skeleton, what: &str) {
        for limb in Limb::ALL {
            let mut nodes = 0;
            for node in &skeleton.nodes {
                if node.zone.limb() != Some(limb) {
                    continue;
                }
                nodes += 1;
                assert!(
                    (node.position.x > 0.0) == limb.is_left(),
                    "{what}: a node of {limb:?} sits at x {:+.1} mm, and a limb \
                     named Left belongs at +X on a body facing +Z",
                    node.position.x * 1000.0
                );
            }
            assert!(nodes > 0, "{what}: {limb:?} has no nodes to place");
        }
    }

    #[test]
    fn each_plan_stamps_its_anatomy_on_the_skeleton_and_the_rig_keeps_it() {
        // #365: the build's rules ask the anatomy, never the feet - so the
        // anatomy has to reach every pass that holds only a rig.
        let composites = crate::Composites::default();
        for (archetype, anatomy) in [
            (
                Archetype::Humanoid(HumanoidParams::default()),
                Anatomy::HUMAN,
            ),
            (
                Archetype::Quadruped(QuadrupedParams::default()),
                Anatomy::BEAST,
            ),
            // #420: a bird stands on its hind pair, a bat and a glider on all
            // four, and the rig keeps whichever its plan declared.
            (
                Archetype::Winged(WingedParams::default()),
                Anatomy {
                    legs: Some(Legs::HIND),
                    ..Anatomy::BEAST
                },
            ),
            (
                Archetype::Winged(WingedParams {
                    family: WingedFamily::Bat,
                    ..Default::default()
                }),
                Anatomy::BEAST,
            ),
            (
                Archetype::Winged(WingedParams {
                    family: WingedFamily::Glider,
                    ..Default::default()
                }),
                Anatomy::BEAST,
            ),
        ] {
            assert_eq!(archetype.anatomy(), anatomy);
            let skeleton = archetype.skeleton(&composites);
            assert_eq!(skeleton.anatomy, anatomy);
            let rig = crate::Rig::from_skeleton(&skeleton).expect("rigs");
            assert_eq!(rig.anatomy, anatomy);
        }
        // A skeleton assembled by hand is a person's, as every one was taken
        // to be before the anatomy existed.
        assert_eq!(Skeleton::new().anatomy, Anatomy::HUMAN);
    }

    #[test]
    fn a_humanoid_faces_forward_and_puts_its_left_at_positive_x() {
        let skeleton =
            Archetype::Humanoid(HumanoidParams::default()).skeleton(&crate::Composites::default());

        // Facing, measured off the feet exactly as #139 measured it: a foot
        // reaches much further ahead of its ankle than behind it, so the sign of
        // the longer reach is the sign of forward.
        let (heel, toe) = span(&skeleton, Zone::Extremity(Limb::HindLeft), |at| at.z);
        assert!(
            toe > -heel,
            "the foot reaches {:.1} mm forward and {:.1} mm back, so this body \
             does not face +Z and the whole convention below is void",
            toe * 1000.0,
            -heel * 1000.0
        );

        assert_left_limbs_are_at_positive_x(&skeleton, "the humanoid");
    }

    #[test]
    fn a_quadruped_faces_forward_and_puts_its_left_at_positive_x() {
        let skeleton = Archetype::Quadruped(QuadrupedParams::default())
            .skeleton(&crate::Composites::default());

        // No foot to measure on this plan — its extremities are single nodes —
        // so facing is read off the two ends of the body instead: a head is
        // ahead of a tail.
        let (_, head) = span(&skeleton, Zone::Head, |at| at.z);
        let (tail, _) = span(&skeleton, Zone::Tail, |at| at.z);
        assert!(
            head > tail,
            "the head is at {:.1} mm and the tail at {:.1} mm, so this body does \
             not face +Z",
            head * 1000.0,
            tail * 1000.0
        );

        assert_left_limbs_are_at_positive_x(&skeleton, "the quadruped");
    }

    #[test]
    fn a_winged_body_faces_forward_and_puts_its_left_at_positive_x() {
        // #420, the quadruped's test on every family and a cross across the
        // two postures: a head ahead of a tail, and each limb named Left at +X.
        for (family, hybrid) in [
            (WingedFamily::Bird, None),
            (WingedFamily::Bat, None),
            (WingedFamily::Glider, None),
            (WingedFamily::Bird, Some(WingedFamily::Bat)),
            (WingedFamily::Bat, Some(WingedFamily::Glider)),
        ] {
            let params = WingedParams {
                family,
                hybrid,
                blend: if hybrid.is_some() { 0.5 } else { 0.0 },
                ..Default::default()
            };
            let skeleton = Archetype::Winged(params).skeleton(&crate::Composites::default());
            let (_, head) = span(&skeleton, Zone::Head, |at| at.z);
            let (tail, _) = span(&skeleton, Zone::Tail, |at| at.z);
            assert!(
                head > tail,
                "{family:?} x {hybrid:?}: the head is at {:.1} mm and the tail at {:.1} mm",
                head * 1000.0,
                tail * 1000.0
            );
            assert_left_limbs_are_at_positive_x(&skeleton, &format!("{family:?} x {hybrid:?}"));
        }
    }

    #[test]
    fn a_winged_share_code_payload_has_its_own_tag_and_no_older_layout() {
        // #420: tag 3, read back whole; a layout older than version 10 never
        // carried one, and an older build refuses the tag as unknown.
        let winged = Archetype::Winged(WingedParams {
            family: WingedFamily::Glider,
            ..Default::default()
        });
        assert_eq!(winged.tag(), 3);
        let mut payload = Vec::new();
        winged.encode(&mut payload);
        let mut read = payload.as_slice();
        let Ok(Archetype::Winged(back)) = Archetype::decode(&mut read) else {
            panic!("a winged payload reads back");
        };
        assert_eq!(back.family, WingedFamily::Glider);
        assert!(read.is_empty());
        for older in [
            Archetype::decode_pre_families,
            Archetype::decode_pre_distribution,
            Archetype::decode_pre_chest,
            Archetype::decode_reserved,
            Archetype::decode_legacy,
        ] {
            let mut read = payload.as_slice();
            assert_eq!(older(&mut read), Err(PlanDecodeError::UnknownArchetype(3)));
        }
    }

    #[test]
    fn categories_occupy_distinct_bits() {
        let mut seen = 0u32;
        for category in Category::ALL {
            assert_eq!(seen & category.bit(), 0, "{category:?} collides");
            seen |= category.bit();
        }
    }

    #[test]
    fn quantisation_round_trips_within_tolerance() {
        for value in [-1.0f32, -0.5, 0.0, 0.25, 1.0] {
            let mut buffer = Vec::new();
            put_signed(&mut buffer, value);
            let mut slice = buffer.as_slice();
            let back = take_signed(&mut slice).expect("reads back");
            assert!((back - value).abs() < 0.01, "{value} -> {back}");
        }

        let mut buffer = Vec::new();
        put_length(&mut buffer, 1.752);
        let mut slice = buffer.as_slice();
        assert!((take_length(&mut slice).expect("reads back") - 1.752).abs() < 0.001);
    }

    #[test]
    fn truncated_payloads_are_rejected() {
        let mut empty: &[u8] = &[];
        assert_eq!(take_signed(&mut empty), Err(PlanDecodeError::Truncated));
        assert_eq!(
            Archetype::decode(&mut empty),
            Err(PlanDecodeError::Truncated)
        );

        let mut unknown: &[u8] = &[99];
        assert_eq!(
            Archetype::decode(&mut unknown),
            Err(PlanDecodeError::UnknownArchetype(99))
        );
    }
}
