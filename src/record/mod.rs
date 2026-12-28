//! The records an avatar lives in.
//!
//! These are the Rust side of the `network.symbios.avatar.*` lexicons. An
//! avatar is a small parametric record in the owner's AT Protocol repository —
//! the source of truth — and geometry is derived from it on demand rather than
//! stored. Identity owns the avatar, not any one application.
//!
//! ## Wardrobe, not a single avatar
//!
//! Each avatar is its own record under its own record key, and a separate
//! [`ProfileRecord`] names which one is the default. Pinning an identity to
//! exactly one avatar is a limitation people notice quickly.
//!
//! ## Schema evolution
//!
//! Records only ever grow, and every rule here exists because the alternative
//! was reproduced and found to corrupt bodies.
//!
//! * **`#[serde(default)]` goes on the container, not on the field.** This is
//!   the opposite of what this module used to say, and the old advice was wrong.
//!   A field-level default on a scalar yields the *type's* zero, not the
//!   struct's default: `{"skin":{"melanin":600}}` parsed to `blush: 0.0` where
//!   the default is `0.45`, giving pale, shut-eyed, black-haired avatars from
//!   any partial object — which is exactly what a field-eliding encoder writes.
//!   A container-level default fills only the fields that are *absent*; it does
//!   not touch siblings that are present.
//! * **Integers are read wide, then clamped.** An axis that arrives out of
//!   `i32` range must be clamped by [`AvatarRecord::sanitize`], not rejected by
//!   the parser before sanitising can run.
//! * **Unknown fields are kept, not ignored.** [`AvatarRecord::extra`] holds
//!   them, so an older client editing a newer client's record writes back what
//!   it did not understand instead of deleting it.
//! * **Unknown `$type`s and unknown tokens degrade rather than fail.** See
//!   [`crate::plan::Archetype`], [`crate::dress::SurfaceConfig`] — a garment
//!   texture naming a surface this build does not know is kept and drawn as
//!   plain cloth — and, since 0.9.0, the hair styles: [`HairRecord`] reads a
//!   style name it does not know as that region's `None` and writes it back.
//!   Before 0.9.0 an unknown hair style name failed the whole record (#351).
//! * **A block whose shape changed is read in both shapes.** The outfit was
//!   hue, shade and cut names until 0.10 and is two garments of colour,
//!   length and texture since; [`crate::dress::OutfitParams`] reads a record
//!   written either way and writes only the new shape.
//!
//! ## Budget
//!
//! The protocol caps a record at one megabyte; this crate holds itself to
//! [`RECORD_BUDGET_BYTES`], well inside it. A small record is not just polite —
//! it forces the parameterisation to stay high-level, which is what keeps the
//! creator comprehensible.

mod code;
mod lock;
mod renew;

use serde::{Deserialize, Serialize};

use crate::dress::OutfitParams;
use crate::face::{EyeParams, FaceParams};
use crate::hair::{HairRecord, ScalpStyle};
use crate::plan::{Archetype, Category, Composites, Rolls};
use crate::skeleton::Skeleton;
use crate::texture::SkinParams;

#[cfg(test)]
pub(crate) use code::decode;
pub use code::{SHARE_CODE_VERSION, ShareCodeError};
pub use lock::LockSet;

/// The lexicon this crate's avatar records belong to.
pub const AVATAR_NSID: &str = "network.symbios.avatar.avatar";

/// The lexicon naming an identity's default avatar.
pub const PROFILE_NSID: &str = "network.symbios.avatar.profile";

/// Self-imposed ceiling on a serialised avatar record, in bytes.
///
/// The protocol's hard limit is 1 MB; staying far under it leaves room for the
/// record to grow through hair, outfits, and accessories without ever
/// approaching a wall.
pub const RECORD_BUDGET_BYTES: usize = 100 * 1024;

/// Longest accepted avatar name, in characters.
pub const MAX_NAME_CHARS: usize = 64;

/// Which generation of the re-roll this build implements.
///
/// A seed is stored so a look can be reproduced, and that promise only holds
/// against the generator that drew it. Per-axis streams (see
/// [`crate::plan::Rolls`]) mean adding or removing an axis no longer disturbs
/// the others, so this should move rarely — but when it does, a reader carrying
/// an older number knows the body it rebuilds is not the body that was rolled.
///
/// **13** - people are rolled anew (#571, owner call: "starting from very good
/// looking seeded defaults"), with the figure that draws them (#565). A roll is
/// somebody good to look at, and what lies further out is what the sliders are
/// for:
///
/// - the frame's and the mass's rarest draws stop at 1.7, and the mass's bell is
///   0.7 wide where it was 1. Age is 34 with a sigma of 13. A grown person is
///   between 1.45 and 2.08 m, and a body's offsets reach 1.4 at most.
/// - the face and the eyes draw the figure's own axes, each a bell round the
///   middle.
/// - hair, brows and beards draw from the new cuts, and clothes are a whole
///   outfit of one palette (#568). Now and then somebody has an extra or a few
///   that go together, on NEW streams (#573).
///
/// Every person seed is a different person. **A beast and a winged body are
/// what they were**: their own axes, eyes and colouring draw as in generation
/// 12, and the clothes and the face in their records dress nothing. No
/// migration: a saved person keeps every axis it stored, and looks other than
/// it did because the figure under them is another.
///
/// **12** - a person's roll is drawn as a population of people (#486,
/// Overlands #1953, owner calls). Six changes, batched, every one on the
/// stream it always drew from:
///
/// - the frame axis (`composites.femininity`) is two equal bells of sigma 0.4
///   on the references at -1 and +1 ([`crate::plan::Rolls::bimodal`]), where
///   it was one bell of sigma 1 on the androgynous middle; the wildcard is
///   kept. About one body in twenty-five lands inside |f| < 0.3, where a
///   quarter did.
/// - stature (`humanoid.height`) centres on the measured adult means, 1.757 m
///   and 1.618 m (NHANES 2011-2016), between the references, with each sex's
///   measured deviation (7.6 and 6.4 cm) less what the frame axis carries,
///   where it was a ratio on the plan's 1.75 m with a 0.12 m sigma.
/// - facial hair is one in a hundred from neutral to feminine and rises along
///   a smoothstep to 60% at the masculine reference, superseding #203's
///   quarter at neutral; and the painted shadow of a shaved jaw is on a face
///   that grows no beard only as far as it is masculine, where every face
///   under a femininity of 0.4 carried it.
/// - the scalp's card pick leans gently on the frame axis, superseding #203's
///   uncoupled table: Bob, Long and TiedBack weigh up to double toward the
///   feminine reference, Crop toward the masculine one. A neutral body draws
///   the table it drew.
/// - the body traits are bells on their old ranges' middles, the wildcard
///   uniform over the old range: hair and brow density and thickness, beard
///   fullness and coarseness, greying's rate, and a person's blush.
/// - skin tone stays uniform (#160), as do every style axis, the hairline, the
///   hair's length and droop, the shades and hues, and the outfit.
///
/// Every person seed is a different person. **A beast and a winged body
/// build to the byte and keep their share codes**: none of them draws a
/// frame axis, a stature on the humanoid plan, a haircut or a beard, and a
/// body that paints no skin keeps blush's old uniform draw. Its record moves
/// by its stamp alone: one rolled now writes `generator` 12 where generation
/// 11 wrote 11. No
/// migration, for generation 7's reason: nothing re-rolls a record that is
/// only being read, so a saved person keeps the body it was saved with and
/// its stamp.
///
/// **11** - a re-rolled winged body draws its surface (#423): a bird-led roll
/// draws its plumage, one of a short list of palettes for the kind of bird its
/// head is drawn as, a little lighter or darker, and a layout for its marks, on
/// NEW streams (`winged.plumage`, `winged.plumageShade`, `winged.plumageMarks`);
/// a bat- or glider-led roll draws a coat from its families' loci on the
/// beast's coat streams (`coat.*`), which no winged roll drew before. No
/// existing stream moved and no draw changed, and neither a person nor a beast
/// draws anything new, so both rebuild to the byte; every winged seed keeps
/// every axis and describes a body in other colours, which is what this number
/// exists to say. No migration, for generation 7's reason: a saved winged body
/// keeps what it stored, which is no surface, and an absent one reads as its
/// family's default - the default owl's plumage on a bird, its family's own
/// coat on a bat or a glider. **That is not the stand-in 0.21 painted for
/// every family**: a bat's default is the near-black 0.21 showed (black,
/// solid), but a glider's is blue-grey (black, diluted) where 0.21's was a
/// dark grizzle (black, wild agouti), and a bird is painted in its plumage
/// where 0.21 painted a brown stand-in coat (liver, wild agouti). A saved
/// glider or bird looks other than it did.
///
/// **10** - a re-rolled bird draws its head (#422): a bird-led winged roll draws
/// its beak's length and hook and its facial disc, on NEW streams
/// (`winged.beakLength`, `winged.beakHook`, `winged.facialDisc`), where 0.20.0 drew
/// every bird an owl's. No existing stream moved and no draw changed, and neither a
/// person, a beast, a bat nor a glider draws them, so all of those rebuild to the
/// byte; a bird-led seed keeps every other axis and describes a different head,
/// which is what this number exists to say. No migration, for generation 7's
/// reason.
///
/// **9** - a small share of re-rolled beasts wear what a creator gives one (#403,
/// the owner's call, overturning "never rolled"). Two coins on NEW streams:
///
/// - `quadruped.ornament`, about one roll in twelve under the head's lock, puts one
///   look on, off a short list (`quadruped.ornamentLook`), a long face drawing no
///   sabre fangs. Over a creator's own, as before: a re-roll of an unlocked head puts what its seed draws in their place.
/// - `coat.colours`, about one in twenty under the colouring's, picks free colours,
///   a pair off a short list (`coat.coloursPair`) and sometimes its accent
///   (`coat.coloursAccent`).
///
/// No existing stream moved and no draw changed, and a person draws neither, so every
/// seed either coin misses rebuilds to the byte, and a seed one lands on keeps every
/// other axis. No migration, for generation 7's reason: nothing re-rolls a record that
/// is only being read, so a saved beast keeps what it was saved with and its stamp, and
/// only a host that derives a body from a seed afresh sees the new draw.
///
/// **8** - a re-rolled quadruped is a dog, a cat or a horse (#366, owner
/// call), and the composites are drawn in the order their docs always gave
/// (#178). Two changes, batched:
///
/// - a quadruped's family is drawn first, evenly on `quadruped.family`, and
///   fifteen in a hundred are a cross with a second (`quadruped.hybrid`,
///   `quadruped.hybridFamily`) blended between the two (`quadruped.blend`).
///   Every axis it then draws is centred on its family's anchor rather than
///   on the plan's neutral, six new axes draw on streams of their own -
///   `quadruped.appeal` among them, centred well toward cute - its
///   `build` and `muscle` are gone into `mass` and `bodyFat`, and those and
///   age are centred on its family too ([`crate::plan::CompositePriors`]);
///   it draws no frame axis. Every quadruped seed is a different animal.
/// - `Age` is drawn before `Build`. Drawn after it, as through generation 7,
///   an unlocked roll's body fat read the age of the roll BEFORE it, so one
///   seed drew a different body fat on a record that had been old than on a
///   fresh one, and a fresh roll's never read its own age at all. A person's
///   body fat moves on every seed whose age is past `plan::AGE_PIVOT`; no
///   other draw of a person's moved, and no stream name.
///
/// No migration: a stored record keeps the composites and the axes it was
/// saved with, and a quadruped saved before the families reads as a dog.
///
/// **7** - a re-roll dresses the body (#358, owner call). The outfit had been
/// the one block a roll never touched, so every body a seed described wore
/// the same top over the same trousers; it is a category of its own now,
/// [`Category::Outfit`], drawn from streams named `outfit.*`. No existing
/// stream moved and no existing draw changed, so a stored seed rebuilds its
/// body, face, skin and hair bit-identically - what it describes differently
/// is its clothes, on every seed, which is what this number exists to say.
/// No migration: a stored record keeps the outfit it was saved with, because
/// nothing re-rolls a record that is only being read.
///
/// **6** - a tenth of re-rolled scalps wear a helmet (#351, owner call). A
/// coin on a NEW stream, `hair.helmet`, is drawn before the card table, and
/// where it lands the scalp is one of the seven helmet styles (`hair.helmet.style`,
/// even) with a uniform axis (`hair.helmet.axis`). No existing stream moved and
/// no existing stream's draw changed: a seed the coin misses - nine in ten,
/// and every one of seeds 0, 1, 7, 23, 29, 42 and 99 - rebuilds its hair and
/// everything else bit-identically, and a seed it lands on keeps every axis
/// but its scalp style. That is still a different head of hair for one stored
/// seed in ten, which is what this number exists to say, and generation 5 was
/// bumped for a change of the same kind. No migration: see `HAIR_GENERATION`.
///
/// **5** — the hair priors. Every axis a re-roll draws for hair changed
/// distribution at once, and none of them changed name:
///
/// - the scalp draws a STYLE, where it had been `Crop` on every body since the
///   catalogue landed. Deliberately uncoupled from the frame axis — the
///   couplings this crate makes are anatomy, and a haircut is culture.
/// - the natural shade is dark-dominant rather than uniform. A uniform draw put
///   as many blondes on the street as black-haired people.
/// - hair GREYS with age, which no draw could say before the record carried
///   free colours: the melanin ramp's light end is a warm blonde, and grey is
///   hair with the pigment gone.
/// - one rolled head in fifty is dyed instead.
/// - facial hair is a quarter at neutral where it was a twentieth, and
///   symmetric about the frame axis rather than flat below it; and
///   a bearded face draws a coherent CONFIGURATION rather than three
///   independent coins.
///
/// Only the distributions moved. Stream names are untouched again, so a record
/// carrying an older number rebuilds every non-hair axis bit-identically — and
/// `HAIR_GENERATION` (private, below) deliberately does NOT follow this bump,
/// because a generation-4 record's hair is valid in the current schema and
/// re-rolling it would silently restyle avatars that are fine.
///
/// **3** — the two-tier draw, and the one bump every rename and removal was
/// batched into. Three things moved at once and each
/// would have moved every seed on its own:
///
/// - the order. Composites are drawn first and everything else is drawn
///   against them, so a body can be coherent — stature follows the frame axis,
///   and `bodyFat`'s centre follows `mass`, `femininity` and age.
/// - the width. Every per-region axis is an OFFSET on what a composite derives
///   now, so it draws at a third of its old sigma. Drawn at the old width the
///   offset out-swung the composite it was correcting, which is the
///   tall-heavy-gaunt incoherence this generation exists to remove.
/// - the priors. Age was centred at 28 with sigma 10, which put six of the
///   first eight seeds under `plan::AGE_PIVOT` where the age axis does nothing
///   at all; it is 38 with sigma 15. The hairline's window follows age and the
///   frame axis.
///
/// `humanoid.build` and `humanoid.muscle` are gone for good with it, their
/// share-code slots removed in the version-6 payload. Stream NAMES are
/// otherwise untouched, so axis independence survives the bump exactly as it
/// did the last one.
///
/// **2** — the exploration distributions. Every shape axis moved from
/// a uniform draw inside a conservative fence to [`crate::plan::Rolls::shape`]:
/// a Gaussian on the axis's own default with the old fence as its width, plus
/// a rare wildcard over the whole widened envelope. Stream names are
/// untouched, so axis independence survives — but the same seed maps its
/// stream to a different value now, which is exactly what this number exists
/// to say. Complexion and hair kept their uniform draws and reproduce.
///
/// **1** — the first numbered generation. Everything before it drew whole
/// categories in sequence from one stream, so any seed rolled by an earlier
/// build reproduces a different person here. That break is taken deliberately
/// and once, while the lexicon is unpublished and nothing depends on it.
pub const GENERATOR_VERSION: u32 = 13;

/// The generation whose hair a record has to be re-rolled to reach.
///
/// **The hair rewrite is the only migration this crate has needed, and it
/// needed one because the old axes cannot be mapped.** The superseded schema
/// described one object — a sculpted mass with locks cut into its rim, at one
/// length, one volume and one colour — and the record describes five
/// regions in two layers with a style and two colours each. There is no
/// function from the first to the second: a body with `length` 0.4 has no
/// answer for whether it has a beard.
///
/// So a record older than this has its hair **re-drawn from its own seed**,
/// deliberately, rather than mapped to a nearest look. It is
/// deterministic, it is what the same seed would produce today, and it is
/// honest about the break rather than inventing a beard nobody chose. Every
/// other axis is untouched: hair draws from streams named for itself, so the
/// rest of the body a seed describes is bit-identical across the bump.
///
/// **It stays at 4 while [`GENERATOR_VERSION`] is 5**, and the distinction is
/// the whole reason this constant is separate. That
/// bump changed what a FRESH roll produces; it did not make any stored record
/// unreadable. A generation-4 record describes five regions with styles and
/// colours the current build understands perfectly, and re-drawing its hair
/// because the priors behind it have improved would restyle somebody's avatar
/// to fix nothing. This moves only when a record's hair cannot be read at all.
/// It stayed at 4 for generation 6 (#351) for the same reason: a helmet is a
/// style this build reads on a record of any generation from 4 on.
const HAIR_GENERATION: u32 = 4;

/// A field the lexicon requires that this record does not carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotPublishable {
    /// The record has no creation timestamp.
    ///
    /// This crate is deliberately clock-free — `std::time` panics on wasm — so
    /// the application supplies it. Nothing else can.
    #[error("createdAt is required by the lexicon and this record has none")]
    MissingCreatedAt,
    /// The avatar has no name.
    #[error("name is required by the lexicon and this record's is empty")]
    MissingName,
}

/// A seed, on the wire as a string. See [`AvatarRecord::seed`].
///
/// Writes a string always; reads either a string or the bare number older
/// records carry, so nothing already published becomes undecodable.
mod seed_as_string {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &i64, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&value.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Either {
            Text(String),
            Number(i64),
        }
        match Either::deserialize(d)? {
            Either::Text(s) => s.parse::<i64>().map_err(serde::de::Error::custom),
            Either::Number(n) => Ok(n),
        }
    }
}

/// One avatar: a parametric body plus the state its creator needs.
///
/// **An old four-legged body is read as the nearest animal of a species**
/// (#581), off a record and off a share code alike: see `renew`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", remote = "Self")]
pub struct AvatarRecord {
    /// Display name, as shown in a wardrobe.
    #[serde(default)]
    pub name: String,
    /// The body this avatar describes.
    #[serde(default)]
    pub archetype: Archetype,
    /// How the body is described at the level a person is described at.
    ///
    /// The high tier of the two-tier parameterisation: these fan out
    /// through formulas to many quantities at once, and the per-region axes on
    /// [`Self::archetype`] and the face blocks apply as offsets on top. Kept
    /// here rather than inside the archetype because the cage, the skull and
    /// the skin all read them, and none of those should have to know which body
    /// plan is in use to do it.
    #[serde(default)]
    pub composites: Composites,
    /// The complexion painted onto it.
    #[serde(default)]
    pub skin: SkinParams,
    /// How its eyes are shaped and set.
    #[serde(default)]
    pub eyes: EyeParams,
    /// How prominent its nose, brow, mouth and ears are.
    #[serde(default)]
    pub face: FaceParams,
    /// The hair grown on its head.
    ///
    /// **Style names are additive, and a reader older than a name does not
    /// draw it.** A region naming a style this build does not know draws
    /// nothing and keeps the name for the rewrite (see [`HairRecord`]). A 0.8
    /// client does not do even that: it refuses the whole record, so an avatar
    /// wearing any style new in 0.9.0 - the helmet family and the sculpted
    /// facial styles - does not load on one (#351, measured on 0.8.1).
    #[serde(default)]
    pub hair: HairRecord,
    /// What it is wearing.
    #[serde(default)]
    pub outfit: OutfitParams,
    /// What it wears that no body grows: horns, wings, a halo (#573).
    ///
    /// Drawn on people. A piece whose kind or style this build does not know
    /// draws nothing and is kept for the rewrite, as a hair style is. An entry
    /// that is no piece at all is left out: it does not cost somebody the
    /// whole avatar.
    #[serde(
        default,
        deserialize_with = "crate::extras::legible",
        skip_serializing_if = "Vec::is_empty"
    )]
    pub extras: Vec<crate::extras::Extra>,
    /// Seed of the last re-roll, kept so a look can be reproduced.
    ///
    /// Signed because AT Protocol integers are signed 64-bit — but **written
    /// as a string**, because 64-bit is not the range that survives the wire.
    ///
    /// The AT Protocol data model describes integers as signed 64-bit, and
    /// every implementation in the ecosystem parses records with JavaScript's
    /// `JSON.parse`, where a number is an IEEE-754 double. Past 2^53 the parse
    /// is lossy, and the reference encoder refuses to store the result rather
    /// than write a value it cannot round-trip:
    ///
    /// ```text
    /// Non-integer numbers (8399497595966615000) are not supported by the AT Data Model
    /// ```
    ///
    /// That throw escapes the PDS's request handler, so a client sees a bare
    /// `500 Internal Server Error` naming nothing. A re-roll seed is drawn
    /// full width and clears 2^53 with probability 1 - 2^-11, so in practice
    /// this record was **never publishable** — which is how it went unnoticed:
    /// the failure looked like the server having a bad day, not like a record
    /// this crate could not represent.
    ///
    /// A string carries all 64 bits intact, so no look changes. That is also
    /// the convention the consuming app already uses for its own seeds
    /// (`u64_as_string` in symbios-overlands), so this brings the wardrobe
    /// record into line with the records beside it rather than inventing
    /// anything.
    ///
    /// Reading accepts a bare number too — records written before this change
    /// are small enough to have survived, and refusing them would strand the
    /// bodies that did publish.
    #[serde(default, with = "seed_as_string")]
    pub seed: i64,
    /// Categories a re-roll must leave alone.
    #[serde(default)]
    pub locks: LockSet,
    /// Which build of the generator last re-rolled this record.
    ///
    /// A seed only reproduces a look against the generator that drew it. Every
    /// care is taken that it keeps doing so — each axis draws from its own named
    /// stream, so adding an axis cannot shift another — but a deliberate change
    /// to how an axis is drawn is still possible, and a reader has to be able to
    /// tell. See [`GENERATOR_VERSION`].
    #[serde(default)]
    pub generator: u32,
    /// When the record was created, as an ISO-8601 timestamp.
    ///
    /// Supplied by the application: this crate stays clock-free so it can build
    /// bodies anywhere, including on wasm where the system clock will panic.
    /// The lexicon marks it required, so a record without one is not
    /// publishable — see [`AvatarRecord::publishable`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// Fields this build does not know about, kept verbatim.
    ///
    /// Without this, an older client reading and re-writing a record silently
    /// deletes every field a newer client added — the read-modify-write cycle
    /// that quietly destroys data across a whole network of readers.
    #[serde(flatten)]
    pub extra: std::collections::BTreeMap<String, serde_json::Value>,
}

impl Default for AvatarRecord {
    fn default() -> Self {
        Self {
            name: String::from("Unnamed"),
            archetype: Archetype::default(),
            composites: Composites::default(),
            skin: SkinParams::default(),
            eyes: EyeParams::default(),
            face: FaceParams::default(),
            hair: HairRecord::default(),
            outfit: OutfitParams::default(),
            extras: Vec::new(),
            seed: 0,
            locks: LockSet::NONE,
            generator: GENERATOR_VERSION,
            created_at: None,
            extra: std::collections::BTreeMap::new(),
        }
    }
}

impl Serialize for AvatarRecord {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for AvatarRecord {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut record = Self::deserialize(deserializer)?;
        record.renew();
        Ok(record)
    }
}

impl AvatarRecord {
    /// A named avatar with the given body.
    ///
    /// **A winged body wears its family's eyes** (#423): an owl's gold, a bat's
    /// and a glider's dark brown, the plan's own iris a third of the way along its ramp,
    /// where every other body keeps the person's blue it always had - a
    /// winged record's eyes were painted only by a roll, and an unrolled bird
    /// looked out of a person's. Persons and beasts are untouched.
    #[must_use]
    pub fn new(name: impl Into<String>, archetype: Archetype) -> Self {
        let mut record = Self {
            name: name.into(),
            archetype,
            ..Self::default()
        };
        if matches!(record.archetype, Archetype::Winged(_)) {
            paint_iris(
                &mut record.eyes,
                &record.archetype,
                WINGED_EYE_SHADE,
                WINGED_EYE_FADE,
            );
        }
        record.sanitize();
        record
    }

    /// The avatar a seed names: [`Self::new`] plus a full [`Self::reroll`],
    /// in one call.
    ///
    /// This is the entry point for a host that has no stored record and must
    /// invent one — hash something stable about an identity into a seed, and
    /// every reader that does the same derives the same person. What makes
    /// that a promise rather than a hope is the [`crate::plan::Rolls`]
    /// contract: each axis draws from its own named stream, so the result
    /// depends on `seed`, on this build's generation (stamped into
    /// [`Self::generator`]), and on nothing else. The
    /// `a_stored_seed_reproduces_its_person` test pins the draws for the
    /// current generation; a change that moves them must bump
    /// [`GENERATOR_VERSION`].
    ///
    /// The archetype is a parameter, not a draw. Which body plan an identity
    /// gets is the host's decision — a re-roll varies a body, it does not
    /// pick one — and drawing it here would burn that choice into every
    /// derived default.
    #[must_use]
    pub fn rolled(name: impl Into<String>, archetype: Archetype, seed: i64) -> Self {
        let mut record = Self::new(name, archetype);
        record.reroll(seed);
        record
    }

    /// Clamps every field into range.
    ///
    /// Idempotent: sanitising a sanitised record changes nothing. Call it after
    /// reading a record from the network, where nothing about the contents can
    /// be assumed.
    pub fn sanitize(&mut self) {
        if self.name.chars().count() > MAX_NAME_CHARS {
            self.name = self.name.chars().take(MAX_NAME_CHARS).collect();
        }
        self.name = self.name.trim().to_string();
        self.archetype.sanitize();
        self.composites.sanitize();
        self.skin.sanitize();
        self.eyes.sanitize();
        self.face.sanitize();
        self.hair.sanitize();
        self.outfit.sanitize();
        self.extras.truncate(crate::extras::MOST);
        for extra in &mut self.extras {
            extra.sanitize();
        }
        self.migrate();
    }

    /// Brings a record forward from an older generation of the generator.
    ///
    /// **Run from [`Self::sanitize`], which is the one thing every path that
    /// takes a record from outside already calls.** A migration a caller has to
    /// remember is a migration that gets forgotten, and the failure would be
    /// silent: a record whose hair fields did not parse deserialises to a
    /// default head of hair rather than to an error.
    ///
    /// Idempotent, because it stamps the generation it brought the record to
    /// and does nothing when there is nothing to do.
    ///
    /// Stamping [`GENERATOR_VERSION`] afterwards was exact when this was
    /// written: generation 4 changed how hair is drawn and nothing else, so a
    /// generation-3 record with its hair re-drawn by 4 was what 4 would have
    /// drawn from that seed. Later generations moved other draws too -
    /// generation 12 the frame, the stature and how the hair reads the frame
    /// (#486) - so a migrated record is its stored body with the current
    /// generation's hair drawn on its stored composites, not what a fresh roll
    /// of its seed draws now; the stamp says which generation drew its hair.
    fn migrate(&mut self) {
        if self.generator >= HAIR_GENERATION {
            return;
        }
        // Deliberately ignores the hair lock. A lock is a promise that a
        // category will not change, and this crate cannot keep it here: the
        // hair the lock was protecting is not representable any more. Breaking
        // it loudly in one place beats keeping a default head of hair that
        // nobody chose and calling it the locked one.
        reroll_hair(
            &mut self.hair,
            &Rolls::new(self.seed),
            &self.composites,
            self.skin.melanin,
        );
        self.hair.sanitize();
        self.generator = GENERATOR_VERSION;
    }

    /// Builds the capsule graph for this avatar's body.
    ///
    /// Sanitise first if the record came from outside; a sanitised record always
    /// produces a skeleton [`crate::cage::build_cage`] can mesh.
    #[must_use]
    pub fn skeleton(&self) -> Skeleton {
        self.archetype.skeleton(&self.composites)
    }

    /// Draws new values for every unlocked category.
    ///
    /// Each category draws from its own stream derived from `seed`, so locking
    /// one category never reshuffles another — a lock is a promise about what
    /// stays, and it would be broken if unlocking changed unrelated axes.
    ///
    /// **Two passes, and the order is the design.**
    /// The composites are drawn first, in full, and everything else is drawn
    /// afterwards against the result — which is what lets a body be coherent:
    /// stature can follow the frame axis, the offsets can be small because the
    /// composites carry the shape, and no draw has to guess at a value that
    /// another draw is about to make.
    ///
    /// **A locked composite still shapes what the second pass draws**, which
    /// falls out of reading `self.composites` rather than the pass-one result:
    /// a creator who locks a feminine frame and re-rolls gets bodies drawn
    /// around that frame rather than around a neutral one. That is what a lock
    /// should mean and it is the reason the two passes read the record instead
    /// of passing values between themselves.
    pub fn reroll(&mut self, seed: i64) {
        self.seed = seed;
        self.generator = GENERATOR_VERSION;
        let rolls = Rolls::new(seed);

        // Pass zero: what kind of body this is within its plan - a
        // quadruped's family and its cross (#366) - which every draw after it
        // is centred on, the composites included (#178). Under the frame's
        // lock: a creator who keeps a frame keeps the animal it is, and rolls
        // its details.
        if !self.locks.is_locked(Category::Frame) {
            self.archetype.reroll_kind(&rolls);
        }
        let priors = self.archetype.composite_priors();

        // Pass one: the composites, in an order of their own. `Category::ALL`
        // puts `Build` before `Frame` and `Age`, and `body_fat`'s draw reads
        // both - the same fraction is a different body on a masculine and a
        // feminine frame, and at forty and at seventy - so the dependency is
        // written out here rather than left to the order a bitmask happens to
        // declare its variants in. **`Age` before `Build`, since generation 8**
        // (#178): drawn after it, as it was through generation 7, an unlocked
        // roll's body fat read the age of the roll BEFORE it, so one seed drew
        // a different body on a record that had been old than on a fresh one.
        for category in [Category::Frame, Category::Age, Category::Build] {
            if self.locks.is_locked(category) {
                continue;
            }
            self.composites.reroll(category, &rolls, &priors);
        }

        // Pass two: everything that reads them.
        //
        // **Only what the body has** (#365): a face, a haircut and an outfit
        // are a human head's and a human trunk's, so a beast keeps whatever it
        // was carrying rather than drawing ones nothing will build. Every
        // stream is named, so skipping one moves no other draw on any seed.
        let anatomy = self.archetype.anatomy();
        // Eyes and hair are coloured to go with the skin, which is drawn after
        // the eyes: this is the depth it will have, or has under its lock.
        let melanin = if self.locks.is_locked(Category::Colouring) {
            self.skin.melanin
        } else {
            rolled_melanin(&rolls)
        };
        for category in Category::ALL {
            if self.locks.is_locked(category) {
                continue;
            }
            self.archetype.reroll(category, &rolls, &self.composites);
            // The three groups #53 split out of the old `Features` bit. Each
            // draws from the streams it always drew from, so no seed names a
            // different person for this; what changed is that a creator who
            // has found a face can now roll a complexion without losing it.
            match category {
                Category::Head => {
                    // Every head has eyes; only a human skull has this face.
                    if anatomy.human_head() {
                        reroll_face(&mut self.face, &rolls);
                    }
                    let depth = anatomy.human_trunk().then_some(melanin);
                    reroll_eyes(&mut self.eyes, &rolls, &self.archetype, depth);
                }
                Category::Colouring => {
                    reroll_skin(&mut self.skin, &rolls, anatomy.human_trunk());
                }
                Category::Hair if anatomy.human_head() => {
                    reroll_hair(&mut self.hair, &rolls, &self.composites, melanin);
                }
                // Last in `Category::ALL`, so the complexion it keeps clear
                // of is the one this roll just drew — or the locked one.
                Category::Outfit if anatomy.human_trunk() => {
                    // Horns and wings ask for clothes that go with them: the
                    // extras this roll is about to give, or the locked ones.
                    let extras = if self.locks.is_locked(Category::Extras) {
                        self.extras.clone()
                    } else {
                        crate::extras::kin::roll(&rolls, self.hair.scalp.roots)
                    };
                    crate::dress::roll::reroll_outfit(
                        &mut self.outfit,
                        &rolls,
                        &self.skin,
                        self.composites.femininity,
                        &extras,
                    );
                }
                // A human figure is the only one they are made for.
                Category::Extras if anatomy.human_trunk() => {
                    self.extras = crate::extras::kin::roll(&rolls, self.hair.scalp.roots);
                }
                // One born with horns or wings has those.
                Category::Extras => {
                    if let Archetype::Animal(params) = &self.archetype {
                        self.extras = if params.kind().is_adorned() {
                            Vec::new()
                        } else {
                            crate::extras::kin::fable(&rolls)
                        };
                    }
                }
                _ => {}
            }
        }
        self.sanitize();
    }

    /// Whether this record carries everything the lexicon marks required.
    ///
    /// The crate can write a partial record — that is what an in-progress
    /// creator holds — but a PDS that resolves the lexicon rejects one, and
    /// finding that out at the point of publication is too late. Call this
    /// before writing.
    ///
    /// # Errors
    ///
    /// Returns the first required field that is missing.
    pub fn publishable(&self) -> Result<(), NotPublishable> {
        if self.name.trim().is_empty() {
            return Err(NotPublishable::MissingName);
        }
        if self
            .created_at
            .as_ref()
            .is_none_or(|at| at.trim().is_empty())
        {
            return Err(NotPublishable::MissingCreatedAt);
        }
        Ok(())
    }

    /// Stamps the record with the time its owner created it.
    ///
    /// The one required field this crate cannot supply for itself.
    #[must_use]
    pub fn created(mut self, timestamp: impl Into<String>) -> Self {
        self.created_at = Some(timestamp.into());
        self
    }

    /// Renames the avatar.
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Renders this avatar's look as a compact share code.
    #[must_use]
    pub fn share_code(&self) -> String {
        code::encode(&self.archetype, &self.composites, &self.skin)
    }

    /// Replaces this avatar's body with the look a share code describes,
    /// keeping its name, locks, and seed.
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError`] if the code is malformed or unsupported.
    pub fn apply_share_code(&mut self, share_code: &str) -> Result<(), ShareCodeError> {
        let (archetype, composites, skin) = code::decode(share_code)?;
        self.archetype = archetype;
        self.composites = composites;
        self.skin = skin;
        self.renew();
        self.sanitize();
        Ok(())
    }

    /// Builds an avatar from a share code alone.
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError`] if the code is malformed or unsupported.
    pub fn from_share_code(
        name: impl Into<String>,
        share_code: &str,
    ) -> Result<Self, ShareCodeError> {
        let (archetype, composites, skin) = code::decode(share_code)?;
        let mut record = Self::new(name, archetype);
        record.composites = composites;
        record.skin = skin;
        record.renew();
        record.sanitize();
        Ok(record)
    }

    /// Size of this record once serialised, in bytes.
    ///
    /// # Errors
    ///
    /// Returns the underlying `serde_json` error if the record cannot be
    /// serialised.
    pub fn serialized_size(&self) -> Result<usize, serde_json::Error> {
        serde_json::to_vec(self).map(|bytes| bytes.len())
    }

    /// Whether this record fits [`RECORD_BUDGET_BYTES`].
    #[must_use]
    pub fn fits_budget(&self) -> bool {
        self.serialized_size()
            .is_ok_and(|size| size <= RECORD_BUDGET_BYTES)
    }
}

/// An identity's avatar preferences.
///
/// Avatars live under their own record keys; this record says which one to wear
/// by default. Keeping the pointer separate means renaming or replacing the
/// default avatar does not disturb the avatars themselves.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRecord {
    /// Record key of the wardrobe's default avatar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_avatar: Option<String>,
    /// When the record was created, as an ISO-8601 timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
}

impl ProfileRecord {
    /// A profile pointing at one avatar record key.
    ///
    /// `created_at` is taken here rather than left to be filled in later,
    /// because the lexicon marks it required and the version of this
    /// constructor that did not take one produced a record every conformant PDS
    /// rejects — with nothing in the type system, and nothing in the tests, to
    /// say so.
    #[must_use]
    pub fn pointing_at(record_key: impl Into<String>, created_at: impl Into<String>) -> Self {
        Self {
            default_avatar: Some(record_key.into()),
            created_at: Some(created_at.into()),
        }
    }

    /// Clamps every field into what the lexicon allows.
    ///
    /// Idempotent, like every `sanitize` in this crate: call it after reading
    /// a record from the network, where nothing about the contents can be
    /// assumed.
    ///
    /// **An invalid pointer is dropped, never repaired.** This is the
    /// one field consumers dereference into an AT-URI. Repairing is the
    /// wrong shape for a POINTER: stripping the offending characters from a
    /// record key yields a syntactically valid key that names some *other*
    /// record, which turns a malformed profile into a working reference to a
    /// document nobody chose. A profile whose pointer was invalid simply has
    /// no default avatar, exactly as if the optional field were absent.
    pub fn sanitize(&mut self) {
        if self
            .default_avatar
            .as_deref()
            .is_some_and(|key| !is_record_key(key))
        {
            self.default_avatar = None;
        }
    }

    /// Whether this record carries everything the lexicon marks required.
    ///
    /// # Errors
    ///
    /// Returns the first required field that is missing.
    pub fn publishable(&self) -> Result<(), NotPublishable> {
        if self
            .created_at
            .as_ref()
            .is_none_or(|at| at.trim().is_empty())
        {
            return Err(NotPublishable::MissingCreatedAt);
        }
        Ok(())
    }
}

/// Whether `key` is a syntactically valid atproto record key.
///
/// The specification's rule, verbatim: one to 512 characters drawn from
/// `A-Z a-z 0-9 . _ : ~ -`, and not the two path-traversal spellings `.` and
/// `..`, which are reserved. `self` — the key this crate's own profile lives
/// under — is an ordinary word under this rule and needs no case.
///
/// The charset is the whole of the safety argument: every character in it is
/// unreserved in a URI path segment, so a key that passes cannot terminate,
/// escape or re-route the AT-URI a consumer builds around it.
fn is_record_key(key: &str) -> bool {
    (1..=512).contains(&key.len())
        && key != "."
        && key != ".."
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'~' | b'-'))
}

/// Draws a new face: what is carved around the eyes, which [`reroll_eyes`]
/// draws (#365).
///
/// **Shape only.** The complexion and the hair have locks of their own. The
/// argument for grouping all three — "a creator with one lock per slider ends
/// up with more locks than anyone reads" — answers the wrong question. The
/// right one is what somebody would keep on purpose, and a face is kept while
/// its colouring is rolled all the time.
fn reroll_face(face: &mut FaceParams, rolls: &Rolls) {
    // **A roll is somebody good to look at, and the sliders go everywhere
    // else** (#571, owner call). Each axis is a bell on its own default that
    // stays inside what faces do: the rare wide draw ends at `FACE_REACH`
    // rather than at the end of the slider, where a face is a caricature
    // somebody should have asked for. With fourteen axes on a face, a draw in
    // thirty from the whole slider made one of every two or three.
    //
    // Provenance: **chosen by render**, over sheets of 24 rolled people.
    let share = |axis: &str| rolls.shape(axis, 0.5, 0.19, (-0.2, 1.2));
    face.nose = share("face.nose");
    face.brow = share("face.brow");
    face.mouth = rolls.shape("face.mouth", 0.55, 0.19, (0.0, 1.2));
    face.ears = rolls.shape("face.ears", 0.4, 0.17, (-0.2, 1.0));
    face.nose_width = share("face.noseWidth");
    face.mouth_width = share("face.mouthWidth");
    let offset = |axis: &str| rolls.shape(axis, 0.0, 0.40, (-FACE_REACH, FACE_REACH));
    face.nose_length = offset("face.noseLength");
    face.brow_height = offset("face.browHeight");
    face.jaw = offset("face.jaw");
    face.chin = offset("face.chin");
    face.chin_length = offset("face.chinLength");
    face.cheekbones = offset("face.cheekbones");
    face.cheeks = offset("face.cheeks");
    face.style = rolls.shape("face.style", 0.0, 0.25, (-0.6, 1.0));
    face.likeness = rolls.shape("face.likeness", 1.0, 0.2, (0.5, 1.5));
}

/// How far from a face's middle its rarest rolled shape lies, on the axes
/// that run `-3` to `3`.
const FACE_REACH: f32 = 1.4;

/// Draws a fresh pair of eyes: their shape axes and their colour.
///
/// Split from [`reroll_face`] by #365 because every head has eyes and only
/// a human skull has that face. The streams are the ones both always drew
/// from, so a person's roll is what it was.
///
/// `melanin` is a person's, whose iris is as a rule the darker the deeper the
/// skin round it; a beast's eyes are its kind's.
fn reroll_eyes(eyes: &mut EyeParams, rolls: &Rolls, plan: &Archetype, melanin: Option<f32>) {
    // Bells inside what eyes do, as a face's axes are and tighter: an eye is
    // the feature whose extremes read as broken first. The sliders still reach
    // the envelope; a strange eye should be a choice somebody made.
    if melanin.is_some() {
        eyes.size = rolls.shape("eyes.size", 0.5, 0.16, (0.15, 1.1));
        eyes.spacing = rolls.shape("eyes.spacing", 0.0, 0.30, (-1.0, 1.0));
        eyes.depth = rolls.shape("eyes.depth", 0.0, 0.35, (-1.0, 1.0));
        eyes.aperture = rolls.shape("eyes.aperture", 0.8, 0.10, (0.45, 1.0));
        eyes.tilt = rolls.shape("eyes.tilt", 0.1, 0.40, (-1.3, 1.3));
    } else {
        // A beast's are drawn as they always were: its kinds differ more.
        eyes.size = rolls.shape("eyes.size", 0.5, 0.3, (0.0, 1.0));
        eyes.spacing = rolls.shape("eyes.spacing", 0.0, 0.6, (-1.0, 1.0));
        eyes.depth = rolls.shape("eyes.depth", 0.0, 0.6, (-1.0, 1.0));
        eyes.aperture = rolls.shape("eyes.aperture", 0.8, 0.225, (0.0, 1.0));
    }

    // Colour, on named streams like hair's, drawn on every roll whatever the
    // branches do (#203's rule) so adding it moved no other axis on any seed.
    // The square bias makes brown the population's home; the periphery is the same pigment darkened — life's
    // irises run darker at the rim — and the ring is the periphery well down
    // in value, which is exactly what the old constant ring was to the old
    // constant iris (#229).
    let shade = rolls.range("eyes.shade", 0.0, 1.0).powi(2);
    let shade = match melanin {
        Some(depth) if !rolls.chance("eyes.unusual", PALE_ON_DEEP) => {
            shade * (1.0 - 0.9 * crate::plan::ramp(0.25, 0.60, depth))
        }
        _ => shade,
    };
    let fade = rolls.range("eyes.fade", 0.10, 0.35);
    paint_iris(eyes, plan, shade, fade);
}

/// Paints an iris of `shade` on `plan`'s ramp, its rim darkened by `fade`: the
/// colour half of [`reroll_eyes`], which [`AvatarRecord::new`] gives a winged
/// body too (#423).
fn paint_iris(eyes: &mut EyeParams, plan: &Archetype, shade: f32, fade: f32) {
    // Through the plan's own palette (#368): a person's ramp, or a beast's
    // family's eyes.
    let centre = plan.iris(shade);
    eyes.inner = centre;
    eyes.outer = centre.map(|channel| channel * (1.0 - fade));
    eyes.ring = eyes.outer.map(|channel| channel * 0.41);
}

/// Where on its plan's ramp an unrolled winged body's iris stands (#423):
/// about a roll's mean (`eyes.shade` draws the square of a uniform, a third on
/// average), an owl's gold on the bird's ramp and a dark brown on a bat's and a
/// glider's. Provenance: **chosen by render**.
const WINGED_EYE_SHADE: f32 = 0.33;

/// How much darker an unrolled winged body's iris is at its rim: the middle
/// of what a roll draws (`eyes.fade`, 0.10 to 0.35).
const WINGED_EYE_FADE: f32 = 0.22;

/// Draws a fresh head of hair.
///
/// Its own category. Hair is the loudest thing about a head and the
/// one most often kept while everything under it changes, which is the whole
/// argument for a lock of its own.
///
/// **Five regions**, drawn from the streams their own names give
/// them. The composites keep their say: a beard is strongly sexed, a haircut
/// leans gently with the frame axis (#486), and a hairline recedes with age.
fn reroll_hair(hair: &mut HairRecord, rolls: &Rolls, composites: &crate::Composites, melanin: f32) {
    // **A style is drawn uniformly and a body trait as a bell** (#486,
    // Overlands #1953, owner call). Through generation 11 every hair axis kept
    // a uniform draw, on the argument that hair is a style and not a shape, as
    // complexion is not an extreme of anything. That holds for what a person
    // CHOOSES - the style, its axis, the length, the hairline's window - and
    // they stay uniform. It does not hold for what a body GROWS: how dense and
    // how coarse the hair, the brows and the beard are is a trait with a
    // typical value and a rare end, so those six axes (and greying's rate, in
    // `rolled_colour`) are [`Rolls::shape`] draws on their old ranges' middles
    // with a fifth of the range as sigma. The wildcard still draws uniformly
    // over the old range, so its ends stay a roll away.
    let masculinity = -composites.femininity.clamp(-1.0, 1.0);
    let ageing = composites.ageing();

    // **The hairline is the one thing on a head that age and the frame axis
    // both have a claim on** (#169). Recession is age-related and strongly
    // masculine, so the composites shift where the uniform window SITS rather
    // than adding a term anywhere. At the top of the age ramp on a fully
    // masculine frame the window is 0.55 lower than at neutral; on a fully
    // feminine one age moves it a third as far, which is the direction and the
    // ratio the pattern-baldness literature reports rather than a measured
    // pair.
    //
    // Provenance: **looked up for the direction and the sex ratio, sized to
    // the axis** (#169).
    let recession = ageing * (0.4 + 0.15 * masculinity);
    hair.regions.scalp.line = rolls.range("hair.line", -0.5 - recession, 0.5 - recession);
    // The temples go back on their own, which is what recession IS — see the
    // axis's own docstring for why one number cannot draw both.
    hair.regions.scalp.temples =
        (rolls.range("hair.temples", 0.0, 0.5) + recession).clamp(0.0, 1.0);
    hair.regions.scalp.nape = rolls.range("hair.nape", -1.0, 1.0);

    let RolledColour { own, roots, tips } = rolled_colour(rolls, ageing, melanin);

    // **The scalp draws its style from the whole catalogue, with a gentle lean
    // on the frame axis** (#486, Overlands #1953, owner call): a lean and not a
    // rule, so that every style stays possible on every body.
    hair.scalp.style = rolled_scalp(rolls, composites.femininity);
    // Bells close about the cut as it is drawn, which is where every design is
    // at its best; the far ends of the sliders are a person's own to find.
    hair.scalp.cut.length = rolls.shape("hair.length", 0.36, 0.08, (0.18, 0.62));
    hair.scalp.cut.density = rolls.shape("hair.density", 0.62, 0.09, (0.42, 0.90));
    hair.scalp.cut.thickness = rolls.shape("hair.thickness", 0.50, 0.09, (0.28, 0.78));
    hair.scalp.cut.droop = rolls.shape("hair.droop", 0.51, 0.04, (0.42, 0.66));
    hair.scalp.roots = roots;
    hair.scalp.tips = tips;
    // Painted under the grown layer, always: it is what stops a thin crop
    // reading as a bald head, and it costs nothing.
    hair.scalp.skin = crate::hair::Paint {
        density: 0.85,
        colour: roots,
    };

    // Brows are near-universal and nearly always grown, so they are drawn as a
    // shape rather than as a coin. Which of the two, though, is a coin — and it
    // is the one place besides the beard where the frame axis has a say on hair
    // that is not on the scalp, for the same reason: brow density answers to
    // androgens as facial hair does. It is a mild lean rather than a rule,
    // because plenty of masculine faces have fine brows and the axis is a
    // description of a body rather than a promise about one.
    hair.brows.style = if rolls.chance("brow.thick", f64::from(0.22 + 0.24 * masculinity.max(0.0)))
    {
        crate::hair::BrowStyle::Thick
    } else {
        crate::hair::BrowStyle::Natural
    };
    hair.brows.cut.density = rolls.shape("brow.density", 0.75, 0.10, (0.5, 1.0));
    hair.brows.cut.thickness = rolls.shape("brow.thickness", 0.65, 0.14, (0.3, 1.0));
    hair.brows.cut.length = rolls.range("brow.length", 0.4, 0.9);
    // Brows and beards keep the hair's own colour under a dye.
    hair.brows.roots = own;
    hair.brows.tips = own;
    hair.brows.skin = crate::hair::Paint {
        density: 0.9,
        colour: own,
    };

    // **Facial hair is gated on the composites, as the stubble coin was**
    // (#169's reading of it, carried to three regions). The coin and the amount
    // draw from separate streams, so changing how full a beard is cannot change
    // who has one.
    //
    // **One in a hundred on every body from neutral to feminine, and 60% at
    // the masculine reference** (#486, Overlands #1953, owner call: "a
    // feminine avatar should only have a very small probability for having
    // facial hair"). The rate rises along a smoothstep of masculinity, so it
    // leaves the floor and arrives at the masculine rate without a corner.
    //
    // This supersedes #203's "a quarter at neutral" (owner call, generation 5),
    // `0.25 + 0.35 * masculinity`: with the frame axis one bell on the middle
    // that put a beard on a quarter of the commonest body and, nonzero up to a
    // femininity of 0.71, on a visible share of feminine ones. #203 itself
    // replaced #202's `0.05 + 0.45 * masculinity.max(0)`, which had left the
    // whole feminine half of the axis at the neutral rate. The masculine end
    // is where both left it, at 60%.
    let rise = {
        let t = masculinity.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let bearded = 0.01 + 0.59 * rise;
    let grows = rolls.chance("beard.grows", f64::from(bearded));
    // **Age's claim on facial hair is the FULLNESS, not the presence** — a
    // beard fills out through the twenties and a nineteen-year-old's is patchy
    // whether or not he has one. This is the brief's "gated on femininity/age"
    // read the way the anatomy actually runs, and it is drawn on the amount so
    // that the coin above stays a coin.
    //
    // It reads the raw age rather than `Composites::ageing`, which is the only
    // term in this file that does. That ramp is deliberately zero below
    // `plan::AGE_PIVOT` because it exists for the changes that come after
    // thirty; every year this term cares about is under it, so through the ramp
    // an eighteen-year-old and a thirty-year-old grow the same beard.
    let grown_in = ((f32::from(u16::try_from(composites.age).unwrap_or(u16::MAX)) - 18.0) / 12.0)
        .clamp(0.0, 1.0);
    let full = rolls.shape("beard.full", 0.5, 0.22, (0.0, 1.0)) * (0.55 + 0.45 * grown_in);
    let coarse = rolls.shape("beard.thickness", 0.6, 0.12, (0.3, 0.9));
    for cut in [
        &mut hair.moustache.cut,
        &mut hair.chin.cut,
        &mut hair.flanks.cut,
    ] {
        cut.density = 0.40 + 0.40 * full;
        cut.length = 0.15 + 0.40 * full;
        cut.thickness = coarse;
    }
    // **The shadow of a shaved jaw, painted only where a beard could be**
    // (#486, Overlands #1953, owner call). A face whose coin grew a beard
    // carries its paint as before - painted even where the fullness guard
    // grows nothing, since that is what a shaved jaw is. A face that grows
    // none is painted only as far as it is masculine, along the same
    // smoothstep the coin rises on: full stubble at the masculine reference,
    // none from neutral to feminine. Through generation 11 every face under a
    // femininity of 0.4 was painted, bearded or not, which put a stubble
    // shadow on bodies the owner wants clean-faced.
    //
    // **A shaved jaw is a shade, and stubble a day or two of it** (#571): what
    // is painted under a grown beard is its ground and nearly covers, and what
    // is painted where none grows stays well short of that.
    let density = if grows && full > 0.25 {
        0.35 + 0.65 * full
    } else {
        (0.12 + 0.30 * full) * if grows { 1.0 } else { rise }
    };
    let beard = crate::hair::Paint {
        density,
        colour: own,
    };
    for tress in [
        &mut hair.moustache.skin,
        &mut hair.chin.skin,
        &mut hair.flanks.skin,
    ] {
        *tress = beard;
    }
    for (start, end) in [
        (&mut hair.moustache.roots, &mut hair.moustache.tips),
        (&mut hair.chin.roots, &mut hair.chin.tips),
        (&mut hair.flanks.roots, &mut hair.flanks.tips),
    ] {
        // A beard is short enough that its tips are the same age as its roots,
        // so it only lightens a little toward them.
        *start = own;
        *end = own.map(|channel| (channel * 1.25).min(1.0));
    }
    let (moustache, chin, flanks) = if grows && full > 0.25 {
        rolled_beard(rolls)
    } else {
        (
            crate::hair::MoustacheStyle::None,
            crate::hair::ChinStyle::None,
            crate::hair::FlankStyle::None,
        )
    };
    hair.moustache.style = moustache;
    hair.chin.style = chin;
    hair.flanks.style = flanks;
}

/// The style a rolled head wears: by weight, the ones people wear most the
/// heaviest.
///
/// The second number is which way a style leans, one toward a feminine frame
/// and less than nothing toward a masculine one: at the reference body a
/// style leaning its way weighs a little over double, and one leaning the
/// other way a little under half.
fn rolled_scalp(rolls: &Rolls, femininity: f32) -> ScalpStyle {
    const WORN: [(f32, f32); 21] = [
        (12.0, -1.0), // crop
        (12.0, -1.0), // side part
        (8.0, -0.4),  // tousled
        (5.0, -0.8),  // undercut
        (5.0, -0.8),  // slicked back
        (6.0, -0.2),  // coily
        (5.0, 0.8),   // pixie
        (8.0, 1.0),   // bob
        (11.0, 1.0),  // tucked
        (8.0, 0.8),   // long
        (5.0, 1.0),   // fringe
        (4.0, 1.0),   // bell
        (8.0, 0.8),   // tied back
        (5.0, 0.8),   // bun
        (3.0, 0.0),   // top knot
        (8.0, 0.5),   // curly
        (4.0, 0.2),   // afro
        (4.0, 0.0),   // locs
        (4.0, 0.0),   // braids
        (1.5, -0.2),  // crest
        (1.5, 0.0),   // cap
    ];
    let frame = femininity.clamp(-1.0, 1.0);
    let weights = WORN.map(|(weight, lean)| {
        let own = frame * lean;
        weight
            * if own > 0.0 {
                1.0 + 1.2 * own
            } else {
                1.0 + 0.6 * own
            }
    });
    let axis = |name: &str, low: f32, high: f32| rolls.range(name, low, high);
    match rolls.pick("hair.style", &weights) {
        1 => ScalpStyle::SidePart,
        2 => ScalpStyle::Tousled,
        3 => ScalpStyle::Undercut,
        4 => ScalpStyle::SlickBack {
            volume: axis("hair.volume", 0.05, 0.85),
        },
        5 => ScalpStyle::Coily,
        6 => ScalpStyle::Pixie,
        7 => ScalpStyle::Bob {
            fringe: axis("hair.fringe", 0.0, 0.9),
        },
        8 => ScalpStyle::Tucked,
        9 => ScalpStyle::Long {
            weight: axis("hair.weight", 0.1, 0.9),
        },
        10 => ScalpStyle::Fringe,
        11 => ScalpStyle::Bell {
            length: axis("hair.bell", 0.1, 1.0),
        },
        12 => ScalpStyle::TiedBack {
            tail: axis("hair.tail", 0.1, 1.0),
        },
        13 => ScalpStyle::Bun {
            height: axis("hair.bun", 0.1, 1.0),
        },
        14 => ScalpStyle::TopKnot,
        15 => ScalpStyle::Curly {
            curl: axis("hair.curl", 0.1, 1.0),
        },
        16 => ScalpStyle::Afro {
            size: axis("hair.afro", 0.1, 0.8),
        },
        17 => ScalpStyle::Locs,
        18 => ScalpStyle::Braids {
            rows: axis("hair.rows", 0.0, 1.0),
        },
        19 => ScalpStyle::Crest {
            height: axis("hair.crest", 0.2, 0.9),
        },
        20 => ScalpStyle::Cap {
            fringe: axis("hair.cap", 0.3, 1.0),
        },
        _ => ScalpStyle::Crop,
    }
}

/// The colours a head of hair grows in, sRGB at the roots, and how often:
/// mostly dark, and kinder to the light end than any real population is, so
/// that somebody leafing through rolls meets every one of them.
const GROWN: [([f32; 3], f32); 9] = [
    ([0.125, 0.100, 0.090], 22.0), // black
    ([0.200, 0.140, 0.110], 24.0), // darkest brown
    ([0.300, 0.190, 0.130], 18.0), // brown
    ([0.400, 0.250, 0.160], 10.0), // chestnut
    ([0.440, 0.330, 0.230], 6.0),  // ash brown
    ([0.420, 0.170, 0.100], 5.0),  // auburn
    ([0.610, 0.310, 0.140], 5.0),  // ginger
    ([0.620, 0.450, 0.260], 6.0),  // honey
    ([0.740, 0.610, 0.420], 4.0),  // pale blond
];

/// The dyes a roll may pick, roots and tips.
const BOLD: [[[f32; 3]; 2]; 8] = [
    [[0.560, 0.180, 0.330], [0.860, 0.450, 0.560]], // rose
    [[0.080, 0.300, 0.340], [0.200, 0.600, 0.600]], // teal
    [[0.270, 0.160, 0.430], [0.560, 0.400, 0.720]], // violet
    [[0.090, 0.150, 0.380], [0.220, 0.400, 0.720]], // blue
    [[0.480, 0.060, 0.080], [0.740, 0.170, 0.130]], // crimson
    [[0.620, 0.600, 0.660], [0.840, 0.820, 0.880]], // silver
    [[0.260, 0.420, 0.300], [0.540, 0.740, 0.560]], // moss
    [[0.760, 0.350, 0.240], [0.930, 0.620, 0.420]], // peach
];

/// How often a rolled head is dyed rather than grown: about one in sixteen, so
/// that a street has one and not a parade.
const DYED: f64 = 0.06;

/// How often pale eyes or pale hair are drawn whatever the skin is.
///
/// Provenance: **chosen**: rare, and never impossible.
const PALE_ON_DEEP: f64 = 0.03;

/// How often hair is bleached toward its tips.
const LIGHTENED: f64 = 0.14;

/// The colours of one rolled head of hair.
struct RolledColour {
    /// What grows, under any dye: the brows' and the beard's.
    own: [f32; 3],
    roots: [f32; 3],
    tips: [f32; 3],
}

/// Every draw here has a stream of its own name, so a draw that is skipped
/// costs nothing and one that is added moves no other axis on any seed.
///
/// `melanin` is the skin's: pale hair grows on pale skin as a rule, and the
/// deeper the skin the darker the hair (#571).
fn rolled_colour(rolls: &Rolls, ageing: f32, melanin: f32) -> RolledColour {
    let mix = |a: [f32; 3], b: [f32; 3], share: f32| {
        std::array::from_fn::<f32, 3, _>(|at| a[at] + (b[at] - a[at]) * share)
    };
    // Light hair is rarer the darker the skin, and never impossible.
    let deep = if rolls.chance("hair.unusual", PALE_ON_DEEP) {
        0.0
    } else {
        crate::plan::ramp(0.30, 0.65, melanin)
    };
    let mut weights = GROWN.map(|(_, weight)| weight);
    // Chestnut belongs to them: in daylight, on deep skin, it reads as red.
    for (weight, kept) in weights.iter_mut().zip([1.0, 1.0, 0.45, 0.08]) {
        *weight *= 1.0 - (1.0 - kept) * deep;
    }
    for weight in &mut weights[4..] {
        *weight *= 1.0 - 0.97 * deep;
    }
    let shade = rolls.shape("hair.shade", 1.0, 0.09, (0.75, 1.30));
    let own = GROWN[rolls.pick("hair.colour", &weights)]
        .0
        .map(|channel| (channel * shade).min(1.0));
    // Tips are the same hair further from the scalp: lighter, and now and then
    // bleached by a summer or a brush.
    let fade = rolls.range("hair.fade", 1.15, 1.45);
    let mut tips = own.map(|channel| (channel * fade).min(1.0));
    if rolls.chance("hair.lightened", LIGHTENED) {
        tips = mix(
            tips,
            [0.800, 0.620, 0.400],
            rolls.range("hair.bleach", 0.35, 0.75),
        );
    }

    // **Greying is age-coupled.** Grey is hair with the pigment gone. How fast
    // a head greys is its own draw, and it takes the square root of the shared
    // age ramp: greying is among the first signs of age to show, and shows
    // gradually. It is still zero below `plan::AGE_PIVOT`.
    let grey = (ageing.sqrt() * greying_rate(rolls)).clamp(0.0, 1.0);
    let own = crate::hair::style::greyed(own, grey);
    let tips = crate::hair::style::greyed(tips, grey);

    if rolls.chance("hair.dyed", DYED) {
        // A dye covers what is under it, grey included.
        let [roots, tips] = BOLD[rolls.pick("hair.dye", &[1.0; 8])];
        return RolledColour { own, roots, tips };
    }
    RolledColour {
        own,
        roots: own,
        tips,
    }
}

/// How fast a rolled head greys: the factor on the root of the age ramp that
/// `rolled_colour` turns into grey.
///
/// **A body trait, so a bell** (#486, Overlands #1953, owner call): most heads
/// grey at about the typical rate and a few run fast or slow, where through
/// generation 11 the rate was uniform over the same range. Centred at 0.85,
/// sigma 0.30, about a fifth of the range; the range's own middle is 0.875,
/// and the owner's figure is the rounder one below it. The wildcard draws
/// uniformly over the old 0.15..1.6, so a head that is white at sixty or barely
/// salted at eighty is still a roll away.
///
/// Its own function so a test can read the draw that a colour hides.
fn greying_rate(rolls: &Rolls) -> f32 {
    rolls.shape("hair.greying", 0.85, 0.30, (0.15, 1.6))
}

/// What a bearded face grows, as a coherent set rather than three coins.
///
/// **Three independent draws are not three regions of a beard.** The moustache,
/// the chin and the flanks are one thing on a face, and rolling each on its own
/// produces the combinations nobody wears far more often than the ones everybody
/// does — a chin and flanks with a bare lip, most of the time. So a named
/// configuration is drawn first and the regions follow from it, which is the
/// same reason the scalp draws a style rather than five separate parameters.
///
/// The variant axes inside a configuration are still drawn independently, since
/// how far a handlebar sweeps says nothing about how pointed a chin is.
///
/// Provenance: **derived** from what a beard is, **weighted by eye**.
fn rolled_beard(
    rolls: &Rolls,
) -> (
    crate::hair::MoustacheStyle,
    crate::hair::ChinStyle,
    crate::hair::FlankStyle,
) {
    use crate::hair::{ChinStyle, FlankStyle, MoustacheStyle};
    let moustache = match rolls.pick("beard.lip", &[60.0, 25.0, 15.0]) {
        1 => MoustacheStyle::Handlebar {
            sweep: rolls.range("beard.sweep", 0.0, 1.0),
        },
        2 => MoustacheStyle::Pencil {
            ride: rolls.range("beard.ride", 0.0, 1.0),
        },
        _ => MoustacheStyle::Chevron,
    };
    let goatee = ChinStyle::Goatee {
        point: rolls.range("beard.point", 0.0, 1.0),
    };
    // A braid is the show-off style and it belongs to a full beard: there is
    // nothing to gather on a chin that only grows a tuft.
    let heavy = if rolls.chance("beard.braided", 0.12) {
        ChinStyle::Braided {
            twist: rolls.range("beard.twist", 0.0, 1.0),
        }
    } else {
        ChinStyle::Full
    };
    let connected = FlankStyle::FullConnect {
        reach: rolls.range("beard.reach", 0.0, 1.0),
    };
    let sideburns = FlankStyle::Sideburns {
        drop: rolls.range("beard.drop", 0.0, 1.0),
    };
    match rolls.pick("beard.shape", &[34.0, 18.0, 16.0, 12.0, 12.0, 8.0]) {
        // A goatee: the lip and the chin, and a clean cheek.
        1 => (moustache, goatee, FlankStyle::None),
        // The lip on its own.
        2 => (moustache, ChinStyle::None, FlankStyle::None),
        // The chin on its own, which is the goatee without its moustache.
        3 => (MoustacheStyle::None, goatee, FlankStyle::None),
        // Sideburns and nothing else.
        4 => (MoustacheStyle::None, ChinStyle::None, sideburns),
        // Chops: the flanks carried forward with a bare chin under them.
        5 => (moustache, ChinStyle::None, connected),
        // The whole face, which is the commonest beard there is.
        _ => (moustache, heavy, connected),
    }
}

/// Draws a fresh complexion: tone, blush and freckles.
///
/// Every body draws one - a beast keeps the complexion its seed draws, the
/// same tone a person on that seed would have - but only a body that paints
/// a skin from it reads it: `painted`, a human trunk's. A beast wears a coat
/// (#368) and a winged body a coat or plumage (#423), and nothing they build
/// reads this block.
fn reroll_skin(skin: &mut SkinParams, rolls: &Rolls, painted: bool) {
    // Complexion stays UNIFORM while the shape axes went Gaussian (#160, an
    // owner call worth restating): a Gaussian centred on the default would
    // make every complexion far from it a "rare extreme", and a skin tone is
    // not an extreme of anything.
    skin.melanin = rolled_melanin(rolls);
    skin.undertone = rolls.range("skin.undertone", -1.0, 1.0);
    // **Blush is not a complexion and is a bell on a person** (#486,
    // Overlands #1953, owner call): how readily a face flushes is a trait with
    // a typical value, where melanin and undertone above are the tone itself
    // and stay uniform for #160's reason. Centred at 0.45, sigma 0.13 (a fifth
    // of the range), just under the range's middle of 0.475: the owner's
    // rounder figure. The wildcard draws uniformly over the old 0.15..0.8.
    //
    // **A body that paints no skin keeps the old uniform draw**, on the same
    // stream: #486 changes a person's roll, and a beast's or a winged body's
    // blush is a number nothing it builds reads. Drawn as a bell there too, it
    // would build every such body to the byte and still change every one of
    // their stored records and share codes for nothing anybody can see.
    skin.blush = if painted {
        rolls.shape("skin.blush", 0.45, 0.13, (0.15, 0.8))
    } else {
        rolls.range("skin.blush", 0.15, 0.8)
    };
    // Most people have none, so it stays off more often than not. The coin and
    // the amount draw from separate streams, so changing how many freckles a
    // freckled face has cannot change which faces have any.
    //
    // **Stubble used to be drawn here too and is not a complexion axis any
    // more** (#212). The painted hair layer replaced what it drew at #200 and
    // the record grew a density and a colour per region at #202; the axis was
    // left behind, still written, still rolled, and read by nothing.
    skin.freckles = if rolls.chance("skin.freckled", 0.3) {
        rolls.range("skin.freckles", 0.2, 1.0)
    } else {
        0.0
    };
}

/// How deep a rolled skin is: even from the palest to the deepest.
fn rolled_melanin(rolls: &Rolls) -> f32 {
    rolls.range("skin.melanin", 0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hair::Style as _;
    use crate::plan::HumanoidParams;

    #[test]
    fn a_new_record_is_sane_and_tiny() {
        let record = AvatarRecord::new("Ari", Archetype::default());
        assert_eq!(record.name, "Ari");
        assert!(record.fits_budget());
        // The bound is a ratchet on a record that should stay small, not a
        // budget — [`RECORD_BUDGET_BYTES`] is that, and it is still sixty times
        // further away. Raised 700 -> 800 when the composites block landed
        // (#162), and 800 -> 1900 when hair became five regions in two layers
        // (#202): measured, a fresh record went 745 -> 1720 bytes.
        //
        // **That is the largest single jump this record has taken, and it is
        // what the owner's model costs.** Five regions each carry a style, four
        // cut axes, two sRGB colours and a painted colour and density — about
        // 190 bytes apiece — against eight scalars and one colour for the whole
        // head before. The alternative was fewer colours, which is the one
        // thing the model is for.
        //
        // Report the size when it fires, because the question a reader has is
        // "by how much".
        let size = record.serialized_size().expect("serialises");
        assert!(
            size < 2400,
            "a fresh record is {size} bytes; a body is a couple of kilobytes, not tens"
        );
    }

    #[test]
    fn rerolling_respects_locks() {
        let mut record = AvatarRecord::new("Test", Archetype::default());
        record.reroll(1);
        let Archetype::Humanoid(first) = record.archetype else {
            panic!("archetype changed");
        };

        record.locks = LockSet::NONE.with(Category::Stature);
        record.reroll(2);
        let Archetype::Humanoid(second) = record.archetype else {
            panic!("archetype changed");
        };

        assert_eq!(second.height, first.height, "locked stature is preserved");
        assert_ne!(
            second.shoulder_width, first.shoulder_width,
            "an unlocked shape axis changed"
        );
    }

    #[test]
    fn locking_one_category_does_not_reshuffle_another() {
        // The point of per-category streams: what a lock protects is exactly
        // what it says, and unlocking it leaves everything else alone.
        let mut free = AvatarRecord::new("A", Archetype::default());
        free.reroll(7);

        let mut locked = AvatarRecord::new("B", Archetype::default());
        locked.locks = LockSet::NONE.with(Category::Stature);
        locked.reroll(7);

        let (Archetype::Humanoid(free), Archetype::Humanoid(locked)) =
            (free.archetype, locked.archetype)
        else {
            panic!("archetype changed");
        };
        assert_eq!(free.shoulder_width, locked.shoulder_width);
        assert_eq!(free.head_size, locked.head_size);
        assert_ne!(free.height, locked.height, "only stature differed");
    }

    #[test]
    fn rerolling_is_deterministic() {
        let mut first = AvatarRecord::new("A", Archetype::default());
        let mut second = AvatarRecord::new("B", Archetype::default());
        first.reroll(42);
        second.reroll(42);
        assert_eq!(first.archetype, second.archetype);
    }

    #[test]
    fn a_stored_seed_reproduces_its_person() {
        // The promise behind every stored seed, pinned to concrete draws. The
        // determinism test above proves two rolls in one process agree; this
        // one catches the drift that test cannot see: a `rand`/`rand_pcg`
        // upgrade or an edited distribution moves these values on every seed
        // at once, silently, and every stored record's look with them. If
        // this fails and the change was deliberate, bump `GENERATOR_VERSION`
        // and re-pin; if it was not, the dependency or edit that moved it is
        // the bug.
        //
        // Pinned axes only, never the whole record: the independence contract
        // means adding an axis moves none of these, so growth does not pay a
        // re-pinning tax here.
        let record = AvatarRecord::rolled("Pinned", Archetype::default(), 42);
        assert_eq!(record.generator, GENERATOR_VERSION);
        assert_eq!(record.seed, 42);
        let Archetype::Humanoid(params) = &record.archetype else {
            panic!("archetype changed");
        };
        let drawn = format!(
            "femininity {:.6} mass {:.6} fat {:.6} age {} height {:.6} melanin {:.6}",
            record.composites.femininity,
            record.composites.mass,
            record.composites.body_fat,
            record.composites.age,
            params.height,
            record.skin.melanin,
        );
        assert_eq!(
            drawn,
            "femininity -1.325000 mass -0.209000 fat 0.087000 age 27 height 1.675000 melanin 0.933000"
        );
        // Re-pinned at generation 12 (#486): the frame axis is two bells on the
        // references, so seed 42's frame went from 1.340 to -1.325; its body fat
        // follows the frame (0.212 -> 0.079) and its stature the frame and the
        // measured means (1.482 -> 1.675). Mass, age and melanin draw as they
        // did and hold to the digit.
        //
        // Again at generation 13 (#571): mass is a bell 0.7 wide where it was
        // 1, so -0.298 is -0.209, and age 34 with 13 where it was 38 with 15,
        // so 30 is 27; the body fat follows both. The rest holds.
    }

    #[test]
    fn a_fully_locked_record_does_not_move() {
        let mut record = AvatarRecord::new("Fixed", Archetype::default());
        record.reroll(3);
        let before = record.archetype.clone();

        for category in Category::ALL {
            record.locks = record.locks.with(category);
        }
        assert!(record.locks.is_everything());
        record.reroll(999);
        assert_eq!(record.archetype, before);
    }

    #[test]
    fn sanitize_trims_names_and_is_idempotent() {
        let mut record = AvatarRecord {
            name: format!("  {}  ", "x".repeat(200)),
            ..Default::default()
        };
        record.sanitize();
        assert!(record.name.chars().count() <= MAX_NAME_CHARS);

        let once = record.clone();
        record.sanitize();
        assert_eq!(once, record, "sanitize must reach a fixpoint");
    }

    #[test]
    fn missing_fields_fall_back_without_disturbing_siblings() {
        // The field-level-default rule: a record that omits `locks` and
        // `createdAt` must keep the archetype it does specify.
        let json = r#"{"name":"Partial","archetype":{"$type":"network.symbios.avatar.defs#humanoid","height":2000}}"#;
        let record: AvatarRecord = serde_json::from_str(json).expect("deserialises");
        assert_eq!(record.name, "Partial");
        assert_eq!(record.locks, LockSet::NONE);
        assert_eq!(record.created_at, None);
        let Archetype::Humanoid(params) = record.archetype else {
            panic!("archetype changed");
        };
        assert_eq!(params.height, 2.0);
        assert_eq!(
            params.shoulder_width, 0.0,
            "unspecified axes take their defaults"
        );
    }

    #[test]
    fn a_partial_object_keeps_the_defaults_of_the_fields_it_omits() {
        // Reproduced defect: a field-level serde(default) on a scalar yields the
        // TYPE's zero, not the struct's default, so one specified axis dragged
        // every sibling to zero — pale, shut-eyed, black-haired avatars out of
        // any field-eliding encoder. Omitting the object entirely was always
        // fine; the partial object was the bug, and it is what a JS client
        // writes.
        let json = r#"{"name":"Partial","skin":{"melanin":600},"eyes":{"size":700}}"#;
        let record: AvatarRecord = serde_json::from_str(json).expect("deserialises");

        assert_eq!(record.skin.melanin, 0.6, "the specified axis is honoured");
        assert_eq!(
            record.skin.blush,
            SkinParams::default().blush,
            "an omitted sibling keeps the default, not zero"
        );
        assert_eq!(record.eyes.size, 0.7);
        assert_eq!(record.eyes.aperture, EyeParams::default().aperture);
        // The hair record's own default survives a partial read the same way,
        // now that it is five regions rather than eight scalars.
        assert_eq!(
            record.hair.scalp.cut.density,
            HairRecord::default().scalp.cut.density
        );
    }

    #[test]
    fn a_record_written_before_composites_existed_reads_as_the_neutral_body() {
        // Every avatar already stored was written without this block, and the
        // whole two-tier design rests on those records still meaning what they
        // meant: the composites default to the description whose formulas
        // reproduce the body the archetype builds on its own (#161, #162).
        //
        // This is also the axis pair that would have caught the #19-25 defect
        // on its own. `bodyFat` and `age` have NON-ZERO defaults, so a
        // field-level default here would give a record a bodyless 0.0 fraction
        // and a newborn's age rather than the neutral adult.
        let json = r#"{"name":"Older","composites":{"femininity":250}}"#;
        let record: AvatarRecord = serde_json::from_str(json).expect("deserialises");
        assert_eq!(record.composites.femininity, 0.25, "the stated axis holds");
        assert_eq!(
            record.composites.body_fat,
            Composites::default().body_fat,
            "an omitted composite keeps its default, not zero"
        );
        assert_eq!(record.composites.age, Composites::default().age);

        let absent: AvatarRecord = serde_json::from_str(r#"{"name":"Old"}"#).expect("deserialises");
        assert_eq!(absent.composites, Composites::default());
    }

    #[test]
    fn a_face_can_be_kept_while_its_colouring_is_rolled() {
        // The whole of #53 in one assertion. Under the old single `Features`
        // bit this was impossible: keeping a skull meant keeping the
        // complexion, the hair, the hands and the eyes with it, and the axes
        // people most want to hold separately were the ones fused together.
        let mut record = AvatarRecord::new("Kept", Archetype::default());
        record.reroll(31);
        let face = record.face;
        let eyes = record.eyes;
        let Archetype::Humanoid(before) = record.archetype else {
            panic!("archetype changed");
        };

        record.locks = LockSet::NONE.with(Category::Head);
        record.reroll(32);
        let Archetype::Humanoid(after) = record.archetype else {
            panic!("archetype changed");
        };

        assert_eq!(
            record.face, face,
            "a locked head keeps what is carved on it"
        );
        assert_eq!(record.eyes, eyes, "and keeps its eyes");
        assert_eq!(after.head_size, before.head_size);
        assert_eq!(after.head_breadth, before.head_breadth);
        assert_eq!(after.face_length, before.face_length);
        assert_ne!(
            record.skin.melanin, 0.0,
            "the complexion rolled, which is the point"
        );
    }

    /// One rolled population, at a frame and an age the caller names.
    ///
    /// **A prior is a statement about a POPULATION and cannot be tested on a
    /// body.** Every claim the priors make - dark-dominant, greying with
    /// age, one in a hundred bearded from neutral to feminine - is false of
    /// some individual seed and has to be, or it would not be a distribution. So the tests below roll
    /// several hundred and count.
    ///
    /// Six hundred is enough that a rate of a quarter lands within about three
    /// points of itself at two sigma, which is what the bounds are set from; the
    /// bounds are still written wide, because a test that fails when a
    /// well-behaved change moves a rate by two points is a test nobody will keep.
    fn population(count: i64, femininity: f32, age: u32) -> Vec<AvatarRecord> {
        (0..count)
            .map(|seed| {
                let mut record = AvatarRecord::new("Rolled", Archetype::default());
                record.reroll(seed);
                record.composites.femininity = femininity;
                record.composites.age = age;
                // Re-rolled AFTER the composites are set, because every hair
                // prior that couples to a body reads them at draw time — the
                // first cut of these tests set them afterwards and measured a
                // population of neutral thirty-year-olds five times over.
                record.locks = LockSet::NONE;
                reroll_hair(
                    &mut record.hair,
                    &Rolls::new(seed),
                    &record.composites,
                    record.skin.melanin,
                );
                record
            })
            .collect()
    }

    #[test]
    fn a_rolled_population_wears_the_whole_scalp_catalogue() {
        let mut worn = std::collections::BTreeMap::<String, usize>::new();
        for record in population(1_500, 0.0, 30) {
            let style = serde_json::to_value(record.hair.scalp.style).expect("a style writes");
            *worn
                .entry(style["name"].as_str().expect("a name").to_owned())
                .or_default() += 1;
        }
        assert!(!worn.contains_key("none"), "a re-roll shaved a head");
        for name in ScalpStyle::NAMES.iter().filter(|name| **name != "none") {
            assert!(
                worn.get(*name).is_some_and(|count| *count > 3),
                "{name} is as good as never rolled: {worn:?}"
            );
        }
    }

    #[test]
    fn a_rolled_population_draws_no_sculpted_facial_hair() {
        // **A re-roll draws no sculpted facial style yet** (#349), for the
        // reason it draws no helmet: the four names are on the wire, and what
        // share of a rolled population should wear one is the owner's decision
        // at the release slice (#351). Every variant of the four facial
        // catalogues is written out rather than caught by a wildcard, so the
        // next one added has to answer here. Rolled across the composites,
        // because a beard is gated on them and a neutral population rolls few.
        use crate::hair::{BrowStyle, ChinStyle, FlankStyle, MoustacheStyle};
        let mut bearded = 0usize;
        for (femininity, age) in [(-1.0, 45), (-0.6, 60), (0.0, 30), (0.8, 25)] {
            for record in population(300, femininity, age) {
                match record.hair.brows.style {
                    BrowStyle::None | BrowStyle::Natural | BrowStyle::Thick => {}
                    BrowStyle::Sculpted => {
                        panic!("a re-roll drew a sculpted brow, which is #351's decision")
                    }
                }
                match record.hair.moustache.style {
                    MoustacheStyle::None => {}
                    MoustacheStyle::Chevron
                    | MoustacheStyle::Handlebar { .. }
                    | MoustacheStyle::Pencil { .. } => bearded += 1,
                    MoustacheStyle::Sculpted { .. } => {
                        panic!("a re-roll drew a sculpted moustache, which is #351's decision")
                    }
                }
                match record.hair.chin.style {
                    ChinStyle::None => {}
                    ChinStyle::Goatee { .. } | ChinStyle::Full | ChinStyle::Braided { .. } => {
                        bearded += 1;
                    }
                    ChinStyle::Sculpted { .. } => {
                        panic!("a re-roll drew a sculpted chin, which is #351's decision")
                    }
                }
                match record.hair.flanks.style {
                    FlankStyle::None => {}
                    FlankStyle::Sideburns { .. } | FlankStyle::FullConnect { .. } => bearded += 1,
                    FlankStyle::Sculpted => {
                        panic!("a re-roll drew sculpted flanks, which is #351's decision")
                    }
                }
            }
        }
        // And that it looked at beards at all: a population that rolled none
        // asserts nothing about what a beard may be.
        assert!(
            bearded > 100,
            "only {bearded} facial regions grew in 1200 rolls"
        );
    }

    #[test]
    fn a_rolled_style_carries_a_rolled_axis() {
        // Every parametric variant in every catalogue has an axis, all of them
        // were sanitized and quantised from the day they shipped, and until this
        // issue not one was ever drawn. A style picked from a catalogue with its
        // axis left at a default is five silhouettes rather than a catalogue.
        let mut seen: Vec<i32> = Vec::new();
        for record in population(400, 0.0, 30) {
            let axis = match record.hair.scalp.style {
                ScalpStyle::Bob { fringe } => fringe,
                ScalpStyle::Long { weight } => weight,
                ScalpStyle::TiedBack { tail } => tail,
                ScalpStyle::Curly { curl } => curl,
                ScalpStyle::Cap { fringe } => fringe,
                ScalpStyle::SlickBack { volume } => volume,
                ScalpStyle::Bell { length } => length,
                ScalpStyle::Bun { height } | ScalpStyle::Crest { height } => height,
                ScalpStyle::Afro { size } => size,
                ScalpStyle::Braids { rows } => rows,
                _ => continue,
            };
            seen.push((axis * 1000.0).round() as i32);
        }
        seen.sort_unstable();
        seen.dedup();
        assert!(
            seen.len() > 100,
            "the rolled style axes took only {} distinct values",
            seen.len()
        );
    }

    #[test]
    fn rolled_hair_is_mostly_dark() {
        // A uniform shade puts as many blondes on the street as black-haired
        // people, which is what the draw did until this issue and what nowhere
        // on earth has ever looked like. Measured on the ROOT colour's own
        // luminance rather than on the shade that drew it, because the ramp is
        // not linear in shade and the claim is about what a head looks like.
        let mut dark = 0;
        let mut pale = 0;
        for record in population(600, 0.0, 30) {
            let [r, g, b] = record.hair.scalp.roots;
            let luminance = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            if luminance < 0.24 {
                dark += 1;
            }
            if luminance > 0.45 {
                pale += 1;
            }
        }
        assert!(
            dark > 300,
            "only {dark} of 600 rolled heads are dark-haired"
        );
        // And not so dark that the light end never turns up: a generator that
        // produced one blonde in fifty rolls would read as broken rather than
        // as accurate, which is the deliberate departure from a real
        // population [`GROWN`] documents.
        assert!(
            pale > 15,
            "only {pale} of 600 rolled heads are fair-haired, which is fewer \
             than GROWN claims"
        );
    }

    #[test]
    fn hair_greys_with_age_and_bodies_grey_at_their_own_rates() {
        // Greying is the one hair axis that could not exist before the record
        // carried free colours (#169 left it open): the melanin ramp's light end
        // is a warm blonde, which is pale hair WITH pigment in it.
        //
        // Measured as how far a head's own colour has moved toward the white
        // `greyed` mixes in, rather than as lightness — a natural blonde is
        // light and is not grey, and the first cut of this test could not tell
        // the two apart.
        let greyness = |record: &AvatarRecord| {
            let [r, g, b] = record.hair.scalp.roots;
            // Grey is the neutral axis: a head that has gone white is bright
            // AND unsaturated, and a blonde is bright and warm.
            let high = r.max(g).max(b);
            let low = r.min(g).min(b);
            let saturation = if high > 0.0 { (high - low) / high } else { 0.0 };
            high * (1.0 - saturation)
        };
        let young: Vec<f32> = population(200, 0.0, 22).iter().map(greyness).collect();
        let old: Vec<f32> = population(200, 0.0, 78).iter().map(greyness).collect();
        let mean = |all: &[f32]| all.iter().sum::<f32>() / all.len() as f32;
        assert!(
            mean(&old) > mean(&young) * 2.0,
            "an old population is {:.3} grey against a young one's {:.3}",
            mean(&old),
            mean(&young)
        );
        // Nobody is grey at twenty-two, which is the half of the claim a mean
        // alone cannot make: `ageing` is zero below the pivot, so this is the
        // coupling being real rather than merely correlated.
        assert!(
            young.iter().all(|grey| *grey < 0.62),
            "somebody went grey at twenty-two"
        );
        // And an old population is not uniformly grey, which is what a draw
        // that used age alone would give: people at seventy-eight run from
        // salted to white.
        let spread =
            old.iter().cloned().fold(0.0f32, f32::max) - old.iter().cloned().fold(1.0f32, f32::min);
        assert!(
            spread > 0.3,
            "every seventy-eight-year-old greyed by the same amount ({spread:.3} spread)"
        );
    }

    #[test]
    fn one_rolled_head_in_fifty_is_dyed() {
        // Rare, and not never. The epic's decision is that DELIBERATE fantasy
        // lives in the editor's colour pickers and that a roll owes the
        // occasional surprise; a rate that rounds to zero would mean the
        // surprise never arrives, and this test would pass on a branch that had
        // been deleted.
        //
        // A dye is recognised by being a colour the melanin ramp cannot make:
        // the ramp is warm all the way along, so red is never below green.
        let dyed = population(600, 0.0, 30)
            .iter()
            .filter(|record| {
                let [r, g, b] = record.hair.scalp.roots;
                r < g || b > g
            })
            .count();
        assert!(
            (4..40).contains(&dyed),
            "{dyed} of 600 rolled heads are dyed, against a one-in-fifty rate"
        );
    }

    #[test]
    fn facial_hair_is_rare_on_feminine_bodies_and_rises_to_the_masculine_rate() {
        // **#486's owner call** (Overlands #1953: "a feminine avatar should only
        // have a very small probability for having facial hair"), superseding
        // #203's quarter at neutral: one in a hundred from neutral to feminine,
        // rising along a smoothstep to 60% at the masculine reference. The
        // fullness guard takes about an eighth off the coin at thirty-five.
        let bearded = |femininity: f32| {
            population(800, femininity, 35)
                .iter()
                .filter(|record| {
                    record.hair.chin.style.grows()
                        || record.hair.flanks.style.grows()
                        || record.hair.moustache.style.grows()
                })
                .count()
        };
        let (feminine, neutral, between, masculine) =
            (bearded(1.0), bearded(0.0), bearded(-0.5), bearded(-1.0));
        assert!(
            feminine <= 16 && neutral <= 16,
            "{feminine} feminine and {neutral} neutral bodies of 800 grew facial hair, \
             against one in a hundred"
        );
        assert!(
            (300..=480).contains(&masculine),
            "{masculine} of 800 masculine bodies grew facial hair, against 60% less the \
             fullness guard"
        );
        // Halfway along the smoothstep the coin is 0.305: between the two, and
        // well clear of either.
        assert!(
            neutral + 100 < between && between + 100 < masculine,
            "neutral {neutral}, halfway {between}, masculine {masculine} of 800"
        );
    }

    /// Several thousand persons rolled whole, as a host rolls them: the
    /// population #486's priors describe, every composite drawn.
    fn rolled_persons(count: i64) -> Vec<AvatarRecord> {
        (0..count)
            .map(|seed| AvatarRecord::rolled("Rolled", Archetype::default(), seed))
            .collect()
    }

    /// The mean and standard deviation of some values.
    fn spread(values: &[f32]) -> (f32, f32) {
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / values.len() as f32;
        (mean, variance.sqrt())
    }

    #[test]
    fn a_rolled_population_is_two_frames_at_their_measured_statures() {
        // #486 (Overlands #1953, owner calls): the frame axis is two bells of
        // sigma 0.4 on the references, and stature centres on the measured
        // means with each sex's measured spread. Read on a population rolled
        // whole, since that is what a host shows.
        let persons = rolled_persons(4_000);
        let frames: Vec<f32> = persons.iter().map(|p| p.composites.femininity).collect();
        let share = |keep: &dyn Fn(f32) -> bool| {
            frames.iter().filter(|f| keep(**f)).count() as f32 / frames.len() as f32
        };
        let middle = share(&|f| f.abs() < 0.3);
        let (masculine, feminine) = (share(&|f| f < 0.0), share(&|f| f > 0.0));
        println!("frame: middle {middle:.3}, masculine {masculine:.3}, feminine {feminine:.3}");
        assert!((0.02..0.07).contains(&middle), "{middle} inside |f| < 0.3");
        assert!((0.45..0.55).contains(&masculine), "{masculine} masculine");
        assert!((0.45..0.55).contains(&feminine), "{feminine} feminine");

        // Each mode's core, so the frame's wildcard does not drown it, and
        // stature's own wildcard trimmed at 0.3 m (four sigma) from the
        // measured mean. A Monte Carlo of this exact draw (the bimodal frame
        // and its wildcard, the centre on `between`, the clamped sigma, the
        // trim) puts the core's deviation at 7.70 and 6.37 cm. That is some
        // 4 mm more than in generation 12, whose wildcard was spread over the
        // whole envelope and lay mostly outside the trim. Drawn at the
        // whole-mode sigmas with the frame's share not subtracted, the core
        // would read 8.17 and 6.90 cm, which the 2.5 mm window refuses (#486's
        // critic).
        for (side, mean, deviation) in [(-1.0f32, 1.757f32, 0.0770f32), (1.0, 1.618, 0.0637)] {
            let heights: Vec<f32> = persons
                .iter()
                .filter(|p| (p.composites.femininity - side).abs() < 0.4)
                .map(|p| match &p.archetype {
                    Archetype::Humanoid(params) => params.height,
                    _ => unreachable!("a person"),
                })
                .filter(|h| (h - mean).abs() < 0.3)
                .collect();
            let (got, sd) = spread(&heights);
            println!(
                "stature at {side:+}: mean {got:.4} m, sd {sd:.4} m over {}",
                heights.len()
            );
            assert!(
                heights.len() > 1_000,
                "{} in the core at {side}",
                heights.len()
            );
            assert!(
                (got - mean).abs() < 0.01,
                "mean {got} at {side}, against {mean}"
            );
            assert!(
                (sd - deviation).abs() < 0.0025,
                "sd {sd} at {side}, against {deviation}"
            );
        }
    }

    #[test]
    fn a_rolled_population_grows_facial_hair_on_masculine_bodies() {
        // #486: among rolled bodies from neutral to feminine a grown beard is
        // about one in a hundred, and a face whose coin grew none carries no
        // beard paint; among the masculine core, a third to a half are bearded.
        let persons = rolled_persons(4_000);
        let grows = |record: &AvatarRecord| {
            record.hair.chin.style.grows()
                || record.hair.flanks.style.grows()
                || record.hair.moustache.style.grows()
        };
        let feminine: Vec<(i64, &AvatarRecord)> = (0..)
            .zip(&persons)
            .filter(|(_, p)| p.composites.femininity >= 0.0)
            .collect();
        let bearded = feminine.iter().filter(|(_, p)| grows(p)).count();
        let share = bearded as f32 / feminine.len() as f32;
        // The coin is `0.01 + 0.59 * smoothstep(masculinity)`, exactly 0.01 at
        // every femininity from zero up, so the coin is replayed here.
        let mut painted_without = 0;
        for (seed, record) in &feminine {
            let coin = Rolls::new(*seed).chance("beard.grows", f64::from(0.01f32));
            let hair = &record.hair;
            let paint = hair
                .moustache
                .skin
                .density
                .max(hair.chin.skin.density)
                .max(hair.flanks.skin.density);
            if !coin && paint > 0.0 {
                painted_without += 1;
            }
        }
        let core: Vec<&AvatarRecord> = persons
            .iter()
            .filter(|p| (p.composites.femininity + 1.0).abs() < 0.4)
            .collect();
        let masculine = core.iter().filter(|p| grows(p)).count() as f32 / core.len() as f32;
        println!(
            "beards: {share:.4} of {} from neutral to feminine, {masculine:.3} of {} in the \
             masculine core; {painted_without} painted without the coin",
            feminine.len(),
            core.len()
        );
        assert!(share <= 0.02, "{share} of feminine bodies grew a beard");
        assert_eq!(
            painted_without, 0,
            "a face that grows no beard carries its paint"
        );
        assert!(
            (0.30..0.60).contains(&masculine),
            "{masculine} of the masculine core bearded"
        );
    }

    #[test]
    fn a_haircut_leans_gently_on_the_frame_axis() {
        // #486, on the whole catalogue: long styles are worn more on a feminine
        // frame and short ones on a masculine one, and neither ever only there.
        let shares = |femininity: f32| {
            let (mut short, mut long) = (0usize, 0usize);
            for record in population(3_000, femininity, 30) {
                match record.hair.scalp.style {
                    ScalpStyle::Crop
                    | ScalpStyle::SidePart
                    | ScalpStyle::Undercut
                    | ScalpStyle::SlickBack { .. } => short += 1,
                    ScalpStyle::Bob { .. }
                    | ScalpStyle::Tucked
                    | ScalpStyle::Long { .. }
                    | ScalpStyle::TiedBack { .. }
                    | ScalpStyle::Fringe => long += 1,
                    _ => {}
                }
            }
            (short as f32 / 3_000.0, long as f32 / 3_000.0)
        };
        let [her, neither, his] = [1.0, 0.0, -1.0].map(shares);
        println!("short and long at +1 {her:?}, at 0 {neither:?}, at -1 {his:?}");
        assert!(his.0 > neither.0 * 1.3 && neither.0 > her.0 * 1.5);
        assert!(her.1 > neither.1 * 1.3 && neither.1 > his.1 * 1.5);
        assert!(her.0 > 0.04 && his.1 > 0.04);
    }

    #[test]
    fn a_body_trait_is_a_bell_on_its_old_range() {
        // #486: the hair, brow and beard amounts a body grows, blush and the
        // rate of greying are bells on their old ranges' middles with a fifth of
        // the range as sigma, where they were uniform. A uniform draw puts half
        // its values in the middle half of its range; this puts about 78%
        // there, and the bell itself still reaches both outer tenths, each of
        // which starts two sigma out. `shape`'s wildcard is not what this
        // checks: `a_shape_draw_is_what_it_always_was` pins it.
        let persons = rolled_persons(4_000);
        let traits: [(&str, (f32, f32), Vec<f32>); 8] = [
            (
                "hair.density",
                (0.42, 0.90),
                persons.iter().map(|p| p.hair.scalp.cut.density).collect(),
            ),
            (
                "hair.thickness",
                (0.28, 0.78),
                persons.iter().map(|p| p.hair.scalp.cut.thickness).collect(),
            ),
            (
                "brow.density",
                (0.5, 1.0),
                persons.iter().map(|p| p.hair.brows.cut.density).collect(),
            ),
            (
                "brow.thickness",
                (0.3, 1.0),
                persons.iter().map(|p| p.hair.brows.cut.thickness).collect(),
            ),
            // Before its grown-in factor, which is one from thirty.
            (
                "beard.full",
                (0.40, 0.80),
                persons
                    .iter()
                    .filter(|p| p.composites.age >= 30)
                    .map(|p| p.hair.chin.cut.density)
                    .collect(),
            ),
            (
                "beard.thickness",
                (0.3, 0.9),
                persons.iter().map(|p| p.hair.chin.cut.thickness).collect(),
            ),
            (
                "skin.blush",
                (0.15, 0.8),
                persons.iter().map(|p| p.skin.blush).collect(),
            ),
            // A colour hides the rate it was greyed at, so read the draw.
            (
                "hair.greying",
                (0.15, 1.6),
                (0..4_000)
                    .map(|seed| greying_rate(&Rolls::new(seed)))
                    .collect(),
            ),
        ];
        for (name, (low, high), values) in traits {
            let width = high - low;
            let inside = |from: f32, to: f32| {
                values.iter().filter(|v| (from..=to).contains(*v)).count() as f32
                    / values.len() as f32
            };
            let middle = inside(low + 0.25 * width, high - 0.25 * width);
            let (bottom, top) = (
                inside(low, low + 0.1 * width),
                inside(high - 0.1 * width, high),
            );
            let (mean, sd) = spread(&values);
            println!(
                "{name}: mean {mean:.3}, sd {sd:.3}, middle half {middle:.3}, outer tenths \
                 {bottom:.3} and {top:.3}, over {}",
                values.len()
            );
            assert!(
                middle > 0.7,
                "{name}: {middle} in the middle half of its range"
            );
            assert!(
                bottom > 0.0 && top > 0.0,
                "{name}: an outer tenth is never drawn"
            );
            assert!(
                values.iter().all(|v| (low..=high).contains(v)),
                "{name}: a draw left the old range"
            );
        }
    }

    #[test]
    fn a_young_beard_is_thinner_than_a_grown_one() {
        // The age half of this issue's gate, and it is on the FULLNESS rather
        // than on the coin: a beard fills out through the twenties, and a
        // nineteen-year-old's is patchy whether or not he has one.
        //
        // It is the one term in `reroll_hair` that reads the raw age instead of
        // `Composites::ageing`, because that ramp is zero below `AGE_PIVOT` and
        // every year this cares about is under it — so this test would pass on a
        // term that did nothing if it compared thirty against fifty.
        let fullness = |age: u32| {
            let all = population(300, -1.0, age);
            all.iter()
                .map(|record| (record.hair.chin.cut.density - 0.40) / 0.40)
                .sum::<f32>()
                / all.len() as f32
        };
        let (young, grown) = (fullness(18), fullness(35));
        assert!(
            grown > young * 1.5,
            "a beard at eighteen is {young:.3} full against thirty-five's {grown:.3}"
        );
        // And fewer of them clear the threshold at which anything is grown at
        // all, which is what the thinner draw does to the population.
        let bearded = |age: u32| {
            population(300, -1.0, age)
                .iter()
                .filter(|record| record.hair.chin.style.grows() || record.hair.flanks.style.grows())
                .count()
        };
        assert!(
            bearded(18) < bearded(35),
            "as many eighteen-year-olds grew a beard as thirty-five-year-olds: \
             {} against {}",
            bearded(18),
            bearded(35)
        );
    }

    #[test]
    fn a_bearded_face_grows_a_beard_somebody_would_wear() {
        // Three independent coins produce the combinations nobody wears far
        // more often than the ones everybody does. A configuration is drawn
        // instead, so what has to hold is that every bearded face is one of
        // them — and in particular that nothing grows a chin and a pair of
        // flanks with a bare lip between them, which is the one combination
        // that reads as a mistake rather than as a choice.
        let mut bearded = 0;
        for record in population(600, -1.0, 35) {
            let (lip, chin, flanks) = (
                record.hair.moustache.style.grows(),
                record.hair.chin.style.grows(),
                record.hair.flanks.style.grows(),
            );
            if !(lip || chin || flanks) {
                continue;
            }
            bearded += 1;
            assert!(
                !(chin && flanks && !lip),
                "a face grew a full beard with a shaved upper lip"
            );
        }
        assert!(
            bearded > 100,
            "only {bearded} of 600 masculine bodies are bearded"
        );
    }

    #[test]
    fn colouring_and_hair_lock_apart_from_each_other() {
        let mut record = AvatarRecord::new("Apart", Archetype::default());
        record.reroll(41);
        let hair = record.hair.clone();
        let skin = record.skin;

        record.locks = LockSet::NONE.with(Category::Hair);
        record.reroll(42);
        assert_eq!(record.hair, hair, "locked hair survives");
        assert_ne!(record.skin, skin, "unlocked colouring does not");

        record.locks = LockSet::NONE.with(Category::Colouring);
        let held = record.skin;
        record.reroll(43);
        assert_eq!(record.skin, held, "and the reverse holds too");
    }

    #[test]
    fn a_coat_s_picked_colours_are_the_colouring_s_and_nothing_else_s() {
        // #401, the way an iris's colour goes with what it was rolled by: a roll of
        // anything else leaves them where they were, and so does a new family; a
        // roll of the colouring takes them, unless it is locked.
        let picked = crate::CoatColours {
            dark: Some([0.1, 0.2, 0.3]),
            mane: Some([0.4, 0.5, 0.6]),
            tail: Some([0.7, 0.8, 0.9]),
            ..crate::CoatColours::default()
        };
        let colours = |record: &AvatarRecord| match &record.archetype {
            Archetype::Quadruped(params) => params.coat.colours,
            _ => panic!("a beast"),
        };
        let mut record = AvatarRecord::new("Picks", Archetype::Quadruped(Default::default()));
        record.reroll(5);
        let Archetype::Quadruped(params) = &mut record.archetype else {
            panic!("a beast");
        };
        params.coat.colours = picked;
        let coat = params.coat;
        record.locks = LockSet::NONE.with(Category::Colouring);
        for seed in 6..12 {
            record.reroll(seed);
            assert_eq!(colours(&record), picked, "seed {seed}");
        }
        let Archetype::Quadruped(params) = &mut record.archetype else {
            panic!("a beast");
        };
        assert_eq!(params.coat, coat, "the whole coat held");
        params.set_kind(crate::Family::Horse, Some(crate::Family::Cat), 0.4);
        assert_eq!(colours(&record), picked, "and through a new family");
        record.locks = LockSet::NONE;
        record.reroll(40);
        assert!(
            colours(&record).is_empty(),
            "a roll of the colouring takes them"
        );
    }

    #[test]
    fn extremity_size_is_held_by_the_proportions_it_belongs_with() {
        // Moved out of `Features` in #53: a hand is a proportion of the arm it
        // ends, and nobody locks a face to hold a hand.
        let mut record = AvatarRecord::new("Hands", Archetype::default());
        record.reroll(51);
        let Archetype::Humanoid(before) = record.archetype else {
            panic!("archetype changed");
        };

        record.locks = LockSet::NONE.with(Category::Proportions);
        record.reroll(52);
        let Archetype::Humanoid(after) = record.archetype else {
            panic!("archetype changed");
        };
        assert_eq!(after.extremity_size, before.extremity_size);
        assert_eq!(after.limb_length, before.limb_length);
    }

    #[test]
    fn age_locks_on_its_own() {
        let mut record = AvatarRecord::new("Aged", Archetype::default());
        record.reroll(61);
        let age = record.composites.age;

        record.locks = LockSet::NONE.with(Category::Age);
        record.reroll(62);
        assert_eq!(record.composites.age, age, "a locked age is kept");
        assert_ne!(
            record.composites.mass, 0.0,
            "and holding it does not hold the body"
        );
    }

    #[test]
    fn locks_reach_the_composites_they_own() {
        // A lock is a promise about what stays, and it would be a lie if it
        // held the archetype's `build` while re-rolling the `mass` that is
        // going to replace it (#164). Mass and body fat belong to Build, the
        // frame axis to Frame.
        let mut record = AvatarRecord::new("Locked", Archetype::default());
        record.reroll(11);
        let first = record.composites;

        record.locks = LockSet::NONE.with(Category::Build);
        record.reroll(12);
        assert_eq!(record.composites.mass, first.mass, "locked mass is kept");
        assert_eq!(
            record.composites.body_fat, first.body_fat,
            "locked body fat is kept"
        );
        assert_ne!(
            record.composites.femininity, first.femininity,
            "an unlocked composite still moves"
        );
    }

    #[test]
    fn an_out_of_range_number_is_clamped_rather_than_failing_the_parse() {
        // Sanitising cannot run on a record that would not load, so the reader
        // has to be wide enough to accept the value first.
        // **Carries a current `generator`, and has to.** A record without one
        // predates every generation, so `sanitize` re-draws its hair from its
        // own seed (see `AvatarRecord::migrate`) — which would replace the wild
        // value this test exists to watch being clamped.
        let json = r#"{"name":"Wide","generator":4,"skin":{"melanin":3000000000},
            "hair":{"scalp":{"cut":{"length":4000000000}}}}"#;
        let mut record: AvatarRecord = serde_json::from_str(json).expect("loads a wild value");
        record.sanitize();
        assert_eq!(record.skin.melanin, 1.0);
        assert_eq!(record.hair.scalp.cut.length, 1.0);
    }

    #[test]
    fn unknown_fields_are_kept_so_an_old_client_cannot_delete_them() {
        // The read-modify-write that quietly destroys data: an older build reads
        // a newer build's record, writes it back, and every field it did not
        // understand is gone.
        let json = r#"{"name":"Future","hairstyle":{"kind":"bob"},"$type":"network.symbios.avatar.avatar"}"#;
        let record: AvatarRecord = serde_json::from_str(json).expect("tolerates new fields");
        assert_eq!(record.name, "Future");

        let back = serde_json::to_value(&record).expect("serialises");
        assert_eq!(back["hairstyle"]["kind"], "bob", "a new field was dropped");
        assert_eq!(back["$type"], AVATAR_NSID, "the record type was dropped");
    }

    #[test]
    fn an_unknown_archetype_still_loads_and_survives_a_rewrite() {
        // WS6 adds creature archetypes by design. On the day the first one
        // exists, every deployed client must still render a placeholder rather
        // than lose the name, the seed and the locks along with the body.
        let json = r#"{"name":"Hexapod","seed":42,"archetype":{"$type":"network.symbios.avatar.defs#hexapod","height":900,"legs":6}}"#;
        let mut record: AvatarRecord = serde_json::from_str(json).expect("loads an unknown body");
        assert_eq!(record.name, "Hexapod");
        assert_eq!(record.seed, 42);
        assert!(!record.archetype.is_understood());
        assert_eq!(
            record.archetype.name(),
            "network.symbios.avatar.defs#hexapod"
        );

        // Something renders.
        assert!(!record.skeleton().nodes.is_empty());
        // And nothing this build does to it loses what it could not read.
        record.sanitize();
        record.reroll(7);
        let back = serde_json::to_value(&record).expect("serialises");
        assert_eq!(back["archetype"]["legs"], 6);
        assert_eq!(back["archetype"]["height"], 900);
        assert_eq!(
            back["archetype"]["$type"],
            "network.symbios.avatar.defs#hexapod"
        );
    }

    #[test]
    fn a_winged_record_is_an_older_build_s_honest_stand_in() {
        // #420: a build from before the winged plan reads its `$type` as one
        // it does not know. Read here by a name this build does not know
        // either - the arm 0.19.7 takes - it is the stand-in, it builds the
        // person every unknown body builds, it survives the re-roll and the
        // rewrite an older client puts it through, and written back under its
        // own name it is the winged body it was. (The same was read with the
        // published 0.19.7 itself: docs/winged-anatomy.md, "The wire".)
        let params = crate::WingedParams {
            family: crate::WingedFamily::Bat,
            hybrid: Some(crate::WingedFamily::Glider),
            blend: 0.4,
            tail_length: -0.7,
            ..Default::default()
        };
        let mut record = AvatarRecord::new("Fox", Archetype::Winged(params));
        record.reroll(9);
        let written = serde_json::to_value(&record).expect("writes");
        assert_eq!(written["archetype"]["$type"], crate::plan::WINGED_TYPE);
        let mut renamed = written.clone();
        renamed["archetype"]["$type"] = "network.symbios.avatar.defs#older".into();
        let mut older: AvatarRecord =
            serde_json::from_value(renamed).expect("an older build reads it");
        assert!(!older.archetype.is_understood());
        assert_eq!(older.archetype.anatomy(), crate::Anatomy::HUMAN);
        assert!(!older.skeleton().nodes.is_empty());
        older.sanitize();
        older.reroll(10);
        let mut back = serde_json::to_value(&older).expect("rewrites");
        assert_eq!(
            back["archetype"].as_object().map(|o| o.len()),
            written["archetype"].as_object().map(|o| o.len())
        );
        back["archetype"]["$type"] = crate::plan::WINGED_TYPE.into();
        assert_eq!(back["archetype"], written["archetype"]);
        let read: AvatarRecord = serde_json::from_value(back).expect("this build reads it back");
        assert_eq!(read.archetype, record.archetype);
        // And nothing on it is a float: atproto has none.
        for (field, value) in written["archetype"].as_object().expect("an object") {
            assert!(!value.is_f64(), "{field} was written as a float");
        }
    }

    #[test]
    fn an_outfit_written_before_0_10_loads_with_its_colours_and_cuts() {
        // The record-level half of `dress::params`'s migration: a published
        // avatar in the old outfit shape loads, keeps its dyed colours, reads
        // its cuts as lengths — and an old cut name this build never knew,
        // which the old reader wore as its default, is worn as the default.
        let json = r#"{"name":"Dressed","outfit":{"sleeve":"cape","leg":"calf","topHue":250}}"#;
        let record: AvatarRecord = serde_json::from_str(json).expect("loads the old shape");
        let defaults = crate::dress::OutfitParams::default();
        assert_eq!(record.outfit.top.length, defaults.top.length);
        assert_eq!(record.outfit.trousers.length, crate::dress::CALF);
        assert_eq!(
            record.outfit.top.colour,
            crate::dress::dye(0.25, 0.62).map(crate::plan::scaled::quantize)
        );

        // And it is written back in the new shape only.
        let back = serde_json::to_value(&record).expect("serialises");
        assert!(back["outfit"].get("sleeve").is_none());
        assert_eq!(back["outfit"]["trousers"]["length"], 775);
    }

    #[test]
    fn a_reroll_dresses_the_body_and_a_lock_keeps_the_outfit() {
        let mut record = AvatarRecord::new("Dressed", Archetype::default());
        record.reroll(5);
        let dressed = record.outfit.clone();
        assert_ne!(
            dressed,
            crate::dress::OutfitParams::default(),
            "a rolled body wears a rolled outfit"
        );

        record.locks = LockSet::NONE.with(Category::Outfit);
        record.reroll(6);
        assert_eq!(record.outfit, dressed, "a locked outfit stays on");

        record.locks = LockSet::NONE;
        record.reroll(6);
        assert_ne!(record.outfit, dressed, "an unlocked one does not");
    }

    #[test]
    fn a_record_says_when_it_cannot_be_published() {
        // Both lexicons mark createdAt required, and this crate is clock-free by
        // design, so the one thing it can do is refuse to pretend.
        let record = AvatarRecord::new("Unstamped", Archetype::default());
        assert_eq!(record.publishable(), Err(NotPublishable::MissingCreatedAt));

        let stamped = record.created("2026-08-02T09:00:00Z");
        assert_eq!(stamped.publishable(), Ok(()));

        let nameless = AvatarRecord::default()
            .created("2026-08-02T09:00:00Z")
            .named("");
        assert_eq!(nameless.publishable(), Err(NotPublishable::MissingName));

        assert_eq!(
            ProfileRecord::default().publishable(),
            Err(NotPublishable::MissingCreatedAt)
        );
        assert_eq!(
            ProfileRecord::pointing_at("3lm2k4x", "2026-08-02T09:00:00Z").publishable(),
            Ok(())
        );
    }

    #[test]
    fn adding_an_axis_does_not_move_the_axes_beside_it() {
        // The property the whole per-axis-stream design exists for. Drawing in
        // sequence, inserting one axis shifts every later draw and seed 42
        // becomes a different person; keyed by name, only the new axis appears.
        let rolls = Rolls::new(42);
        let before: Vec<f32> = ["skin.melanin", "hair.length", "eyes.size"]
            .iter()
            .map(|axis| rolls.range(axis, 0.0, 1.0))
            .collect();

        // Whatever a future build inserts, it draws from its own stream.
        let _inserted = rolls.range("skin.freckleSize", 0.0, 1.0);

        let after: Vec<f32> = ["skin.melanin", "hair.length", "eyes.size"]
            .iter()
            .map(|axis| rolls.range(axis, 0.0, 1.0))
            .collect();
        assert_eq!(before, after);
        // And two axes do not secretly share a stream.
        assert_ne!(before[0], before[1]);
    }

    #[test]
    fn a_seed_reproduces_the_same_person() {
        // A golden table. It exists to make a change to the draw LOUD: if this
        // fails, every stored seed now names a different avatar, and
        // GENERATOR_VERSION has to move with it.
        assert_eq!(
            GENERATOR_VERSION, 13,
            "bump the table below with the version"
        );
        let quantised = |seed: i64| {
            let mut record = AvatarRecord::new("Golden", Archetype::default());
            record.reroll(seed);
            let Archetype::Humanoid(params) = record.archetype else {
                panic!("archetype changed");
            };
            (
                (params.height * 1000.0).round() as i32,
                (params.shoulder_width * 1000.0).round() as i32,
                (record.skin.melanin * 1000.0).round() as i32,
                (record.hair.scalp.cut.length * 1000.0).round() as i32,
            )
        };
        // Generation 3 (#169): the two-tier draw. Both body columns moved and
        // both moved for a reason this table can show.
        //
        // `height` came in on all three seeds — 2353 → 1799, 1012 → 1482,
        // 2186 → 1902 — and both halves of that are generation 3: the centre
        // follows the frame axis now rather than sitting on a bare 1.75, and
        // `STATURE_SIGMA` narrowed the draw from half a metre to 0.12, which
        // is why all three land inside a human range where two of them were
        // 2.35 m and 1.01 m. `shoulder_width` came in much harder,
        // −40 → −13 and 147 → 49 and 258 → 86, which is very nearly the third
        // `OFFSET_SIGMA` names: the axis is an offset on what `femininity` and
        // `mass` derive, and it is drawn as one.
        //
        // **Melanin and hair length are IDENTICAL to generation 2's table on
        // all three seeds, which is the other half of the contract** and is
        // the third generation running that it has held: a stream is keyed by
        // its axis's name, so re-ordering the draw, re-centring it, and
        // retiring `humanoid.build` and `humanoid.muscle` for good cannot
        // move what an unrelated axis rolls. Colouring and hair keep their
        // uniform draws and reproduce across the bump.
        //
        // Generation 5 (#203) is the hair priors, and this table is the
        // cheapest possible statement of what that did and did not touch: the
        // hair-length column is `hair.length`, whose stream name and range are
        // both unchanged, so all three seeds hold it to the digit while the
        // scalp STYLE above it went from `Crop` on every body to a draw from
        // the catalogue, the shade went dark-dominant, and greying arrived.
        // Four new axes and a changed distribution on two old ones, and the one
        // axis that did not move did not move.
        //
        // If a future change to hair moves this column, that is not a bug in
        // this table — it is the table saying that whatever moved was not
        // confined to the axes it was supposed to be.
        //
        // Generation 7 (#358) dresses the body, and the table is unchanged
        // by it on every seed: the outfit draws from `outfit.*` streams alone.
        // Generation 8 (#366, #178) is the quadruped's families and the
        // composites' order: a person's body fat now reads the age this roll
        // drew, and none of these columns reads body fat. Unchanged again.
        //
        // Generation 2 (#160) was the exploration distributions; generation 1
        // the first numbered draw.
        //
        // Generation 12 (#486) is a person's roll drawn as a population of
        // people, and the table moves only in the column it should: `height`,
        // 1799 -> 1804, 1482 -> 1675 and 1902 -> 1783, because stature reads
        // the frame axis - now two bells on the references - and centres on
        // the measured means with each sex's measured spread. Shoulders,
        // melanin and hair length hold to the digit on all three seeds: the
        // shoulders are an offset whose own draw did not change, the tone
        // stays uniform (#160), and `hair.length` is still a uniform draw.
        //
        // Generation 13 (#571) moves the last column alone: a hair's length is a
        // bell round the cut as it is drawn, no longer a uniform draw.
        assert_eq!(quantised(1), (1804, -13, 594, 209));
        assert_eq!(quantised(42), (1675, 49, 933, 333));
        assert_eq!(quantised(-7), (1783, 86, 513, 354));
    }

    #[test]
    fn a_reroll_stamps_the_generation_that_drew_it() {
        let mut record = AvatarRecord::new("Stamped", Archetype::default());
        record.generator = 0;
        record.reroll(3);
        assert_eq!(record.generator, GENERATOR_VERSION);
    }

    #[test]
    fn records_round_trip_through_json() {
        let mut record = AvatarRecord::new("Round", Archetype::default());
        record.reroll(11);
        record.locks = LockSet::NONE.with(Category::Frame);
        record.created_at = Some("2026-08-01T10:00:00Z".into());

        let json = serde_json::to_string(&record).expect("serialises");
        let back: AvatarRecord = serde_json::from_str(&json).expect("deserialises");
        assert_eq!(record, back);
    }

    #[test]
    fn share_codes_move_a_look_between_records() {
        let mut source = AvatarRecord::new("Source", Archetype::default());
        source.reroll(5);
        let code = source.share_code();

        let mut target = AvatarRecord::new("Target", Archetype::default());
        target.locks = LockSet::NONE.with(Category::Build);
        target.apply_share_code(&code).expect("applies");

        assert_eq!(
            target.name, "Target",
            "the look moves, the identity does not"
        );
        assert_eq!(target.locks, LockSet::NONE.with(Category::Build));

        // The composites travel with the look, and this is the assertion that
        // says why the code went to version 5 the moment they existed (#162):
        // a description that stays behind is a look that changes when it is
        // passed between people, which is the one thing a code is for.
        assert!((target.composites.femininity - source.composites.femininity).abs() < 0.03);
        assert!((target.composites.body_fat - source.composites.body_fat).abs() < 0.01);
        assert!(target.composites.age.abs_diff(source.composites.age) <= 1);

        let (Archetype::Humanoid(from), Archetype::Humanoid(to)) =
            (source.archetype, target.archetype)
        else {
            panic!("archetype changed");
        };
        assert!((from.height - to.height).abs() < 0.002);
    }

    #[test]
    fn a_profile_names_the_default_avatar() {
        // Written WITH its timestamp: the lexicon marks createdAt required, and
        // the version of this test that asserted `{"defaultAvatar":"3lm2k4x"}`
        // was enshrining a record every conformant PDS rejects.
        let profile = ProfileRecord::pointing_at("3lm2k4x", "2026-08-01T00:00:00Z");
        let json = serde_json::to_string(&profile).expect("serialises");
        assert_eq!(
            json,
            r#"{"defaultAvatar":"3lm2k4x","createdAt":"2026-08-01T00:00:00Z"}"#
        );
        assert_eq!(profile.publishable(), Ok(()));
        let back: ProfileRecord = serde_json::from_str(&json).expect("deserialises");
        assert_eq!(back, profile);
    }

    #[test]
    fn a_profile_pointer_that_is_not_a_record_key_is_dropped_not_repaired() {
        // **#51.** `defaultAvatar` is the one field consumers dereference into
        // an AT-URI and was the one field with no sanitization. The rule is
        // the record-key spec's own; the design decision under test is that an
        // invalid pointer is DROPPED — repairing one by stripping characters
        // yields a valid key that names some other record, which is worse than
        // no default at all.
        let profile = |key: &str| ProfileRecord {
            default_avatar: Some(key.into()),
            created_at: Some("2026-08-16T00:00:00Z".into()),
        };

        // Keys the spec allows, including the odd-looking ones: every
        // character class, `self` (this record's own key), and a 512-char key
        // at the length limit exactly.
        let longest = "a".repeat(512);
        for key in [
            "3lm2k4x",
            "self",
            "a.b:c~d_e-f",
            "A-Za-z0-9",
            longest.as_str(),
        ] {
            let mut kept = profile(key);
            kept.sanitize();
            assert_eq!(
                kept.default_avatar.as_deref(),
                Some(key),
                "{key:?} is a valid record key and must survive"
            );
        }

        // The hostile and the malformed: URI metacharacters that would
        // terminate or re-route the AT-URI built around the key, the two
        // reserved traversal spellings, the empty string, and one past the
        // length limit.
        let overlong = "a".repeat(513);
        for key in [
            "",
            ".",
            "..",
            "a/b",
            "a?b=c",
            "a#b",
            "a b",
            "a%2Fb",
            "key\u{9}tab",
            "\u{fc}mlaut",
            overlong.as_str(),
        ] {
            let mut dropped = profile(key);
            dropped.sanitize();
            assert_eq!(
                dropped.default_avatar, None,
                "{key:?} is not a record key and the pointer must be dropped"
            );
        }

        // Idempotent, like every sanitize in the crate: a second pass changes
        // nothing, on a kept pointer and on a dropped one.
        let mut twice = profile("3lm2k4x");
        twice.sanitize();
        let once = twice.clone();
        twice.sanitize();
        assert_eq!(twice, once);

        // And the lexicon says the same thing the code does, in the spec's own
        // vocabulary: the field is format record-key. A rule enforced in code
        // and absent from the schema is one every other consumer of the
        // lexicon re-discovers by incident (#211's three-directions lesson,
        // pointed the other way).
        let lexicon: serde_json::Value = serde_json::from_str(include_str!(
            "../../lexicons/network/symbios/avatar/profile.json"
        ))
        .expect("the profile lexicon parses");
        assert_eq!(
            lexicon["defs"]["main"]["record"]["properties"]["defaultAvatar"]["format"],
            "record-key",
            "the lexicon must name the constraint the code enforces"
        );
    }

    #[test]
    fn a_beast_rolls_its_eyes_but_no_face_hair_or_outfit() {
        // #365: a face, a haircut and an outfit are a human head's and a human
        // trunk's, so a beast keeps whatever it carried rather than drawing
        // ones nothing will build - and every other draw stays where it was,
        // because the streams are named.
        let mut beast = AvatarRecord::new(
            "Beast",
            Archetype::Quadruped(crate::plan::QuadrupedParams::default()),
        );
        let untouched = beast.clone();
        beast.reroll(11);
        assert_eq!(beast.face, untouched.face, "a beast drew a face");
        assert_eq!(beast.hair, untouched.hair, "a beast drew a haircut");
        assert_eq!(beast.outfit, untouched.outfit, "a beast drew an outfit");
        assert_ne!(beast.eyes, untouched.eyes, "a beast's eyes were not rolled");

        // The eyes are drawn from the streams a person's are, in the wide bells
        // both had until generation 13 (#571) gave a person narrower ones, and
        // painted from the beast's own palette (#368), not a person's ramp. A
        // person still draws everything.
        let mut person = AvatarRecord::new("Person", Archetype::default());
        let blank = person.clone();
        person.reroll(11);
        let off = |eyes: &EyeParams| (eyes.size - 0.5, eyes.depth);
        let ((size, depth), (own_size, own_depth)) = (off(&beast.eyes), off(&person.eyes));
        assert!(
            size * own_size > 0.0 && size.abs() > own_size.abs(),
            "sizes {size} and {own_size} off the middle"
        );
        assert!(
            depth * own_depth > 0.0 && depth.abs() > own_depth.abs(),
            "depths {depth} and {own_depth}"
        );
        assert_ne!(
            beast.eyes.inner, person.eyes.inner,
            "a beast's iris is its family's"
        );
        // The tone is every body's. Blush is too, but drawn as a bell only on
        // a body that paints a skin (#486): a beast keeps the uniform draw it
        // always made, on the same stream, so the two differ there alone.
        let tone = |skin: &SkinParams| (skin.melanin, skin.undertone, skin.freckles);
        assert_eq!(
            tone(&beast.skin),
            tone(&person.skin),
            "the complexion is every body's"
        );
        let mut uniform = beast.skin;
        uniform.blush = Rolls::new(11).range("skin.blush", 0.15, 0.8);
        uniform.sanitize();
        assert_eq!(
            beast.skin.blush, uniform.blush,
            "a beast's blush is the uniform draw it always was"
        );
        assert_ne!(person.face, blank.face);
        assert_ne!(person.hair, blank.hair);
    }

    #[test]
    fn a_roll_depends_on_its_seed_and_nothing_the_record_held() {
        // #178: through generation 7 the composites drew `Build` before `Age`,
        // so an unlocked roll's body fat read the age of the roll BEFORE it -
        // one seed drew a different body fat on a record that had been old in
        // 194 seeds of 200. A record whose every unlocked category is drawn
        // must come out the same whatever it held, the stored values a plan
        // never draws (a beast's frame axis) aside.
        for archetype in [
            Archetype::default(),
            Archetype::Quadruped(crate::plan::QuadrupedParams::default()),
        ] {
            for seed in 0..60i64 {
                let fresh = AvatarRecord::rolled("Fresh", archetype.clone(), seed);
                let mut worn = AvatarRecord::rolled("Worn", archetype.clone(), seed + 1000);
                worn.composites.age = 80;
                worn.composites.mass = -2.5;
                worn.composites.body_fat = 0.55;
                worn.reroll(seed);
                assert_eq!(worn.archetype, fresh.archetype, "seed {seed}");
                let body = |record: &AvatarRecord| {
                    let composites = record.composites;
                    (composites.mass, composites.body_fat, composites.age)
                };
                assert_eq!(body(&worn), body(&fresh), "seed {seed}");
                if archetype.composite_priors().frame {
                    assert_eq!(worn.composites.femininity, fresh.composites.femininity);
                }
            }
        }
    }

    /// A rolled beast with what generation 9's two coins draw taken off it, and its
    /// stamp.
    fn untouched_by_the_coins(seed: i64) -> AvatarRecord {
        let mut record = AvatarRecord::rolled(
            "Golden",
            Archetype::Quadruped(crate::plan::QuadrupedParams::default()),
            seed,
        );
        record.generator = 0;
        let Archetype::Quadruped(params) = &mut record.archetype else {
            panic!("archetype changed");
        };
        params.ornaments = crate::plan::Ornaments::default();
        params.coat.colours = crate::plan::CoatColours::default();
        record
    }

    /// A record's text with each number read to the nearest 50 thousandths, which a
    /// last bit of libm cannot tip over an edge: `Rolls::shape` reads `ln` and `cos`,
    /// and the fingerprint below has to hold on CI's glibc as well as on this one.
    fn coarse(value: &serde_json::Value, out: &mut String) {
        use serde_json::Value;
        match value {
            Value::Number(number) => {
                let bucket = number.as_f64().map_or(0, |n| (n / 50.0).floor() as i64);
                out.push_str(&bucket.to_string());
            }
            Value::Array(items) => items.iter().for_each(|item| coarse(item, out)),
            Value::Object(map) => map.iter().for_each(|(key, item)| {
                out.push_str(key);
                coarse(item, out);
            }),
            other => out.push_str(&other.to_string()),
        }
        out.push(',');
    }

    #[test]
    fn the_coins_of_generation_9_move_nothing_else_on_any_seed() {
        // The fingerprint is of generation 12's tree (#571), whose whole record
        // gave generation 8's, taken before the coins: a coin that shares a
        // stream, or a draw that touches anything else on the seeds it lands on,
        // moves it. Read off what a beast is made of; the face, the hair and the
        // clothes in its record are a person's and dress nothing.
        let mut text = String::new();
        for seed in 0..400 {
            let mut record = serde_json::to_value(untouched_by_the_coins(seed)).expect("writes");
            let parts = record.as_object_mut().expect("a record is a map");
            parts.retain(|key, _| {
                ["archetype", "composites", "skin", "eyes"].contains(&key.as_str())
            });
            if let Some(eyes) = parts.get_mut("eyes").and_then(|eyes| eyes.as_object_mut()) {
                // A person's axis, which no beast draws.
                eyes.remove("tilt");
            }
            coarse(&record, &mut text);
        }
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in text.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        assert_eq!(hash, 0x6339_a877_941a_b667, "over {} bytes", text.len());
    }

    #[test]
    fn a_roll_that_draws_nothing_says_nothing_of_either() {
        let mut bare = 0;
        for seed in 0..120 {
            let record = AvatarRecord::rolled(
                "Bare",
                Archetype::Quadruped(crate::plan::QuadrupedParams::default()),
                seed,
            );
            let Archetype::Quadruped(params) = &record.archetype else {
                panic!("archetype changed");
            };
            if !params.ornaments.is_empty() || !params.coat.colours.is_empty() {
                continue;
            }
            bare += 1;
            let text = serde_json::to_string(&record).expect("writes");
            for key in ["\"ornaments\"", "\"horn\"", "\"colours\""] {
                assert!(!text.contains(key), "seed {seed} writes {key}: {text}");
            }
            assert_eq!(
                record.share_code(),
                {
                    let mut stripped = untouched_by_the_coins(seed);
                    stripped.generator = record.generator;
                    stripped.share_code()
                },
                "seed {seed}"
            );
        }
        assert!(bare > 80, "{bare} rolls of 120 drew nothing");
    }

    #[test]
    fn a_person_rolls_neither_and_a_saved_beast_keeps_its_stamp_and_its_look() {
        // What a person is drawn on is not touched: the streams are a beast's own.
        let person = AvatarRecord::rolled("Person", Archetype::default(), 7);
        let text = serde_json::to_string(&person).expect("writes");
        assert!(
            !text.contains("\"ornaments\"") && !text.contains("\"coat\":"),
            "{text}"
        );
        // A stored beast rolled by generation 8 keeps its stamp when it is read as an
        // animal of a species, and nothing draws anything for it until somebody asks
        // for a re-roll.
        let mut saved = AvatarRecord::rolled(
            "Saved",
            Archetype::Quadruped(crate::plan::QuadrupedParams::default()),
            (0..)
                .find(|&seed| !crate::plan::Ornaments::rolled(&Rolls::new(seed), 0.0).is_empty())
                .expect("in reach"),
        );
        let Archetype::Quadruped(params) = &mut saved.archetype else {
            panic!("archetype changed");
        };
        params.ornaments = crate::plan::Ornaments::default();
        saved.generator = 8;
        let text = serde_json::to_string(&saved).expect("writes");
        let mut read: AvatarRecord = serde_json::from_str(&text).expect("reads");
        read.sanitize();
        assert!(matches!(read.archetype, Archetype::Animal(_)));
        assert!(read.extras.is_empty());
        assert_eq!((read.seed, read.generator), (saved.seed, 8));
    }

    #[test]
    fn a_seed_reproduces_the_same_animal() {
        // `a_seed_reproduces_the_same_person`'s table for the other plan, from
        // generation 8 (#366), the first in which a seed names a family: if
        // this fails, every stored quadruped seed now names a different
        // animal, and GENERATOR_VERSION has to move with it.
        assert_eq!(
            GENERATOR_VERSION, 13,
            "bump the table below with the version"
        );
        let rolled = |seed: i64| {
            let mut record = AvatarRecord::new(
                "Golden",
                Archetype::Quadruped(crate::plan::QuadrupedParams::default()),
            );
            record.reroll(seed);
            let Archetype::Quadruped(params) = record.archetype else {
                panic!("archetype changed");
            };
            (
                params.family.name(),
                params.hybrid.map(crate::plan::Family::name),
                (params.height * 1000.0).round() as i32,
                (params.muzzle_length * 1000.0).round() as i32,
            )
        };
        // One of each family and a cross. Seed 2's muzzle is its wildcard
        // (`Rolls::shape`): a cat with a dog's length of face, which the table
        // keeps as the reminder that a family is a centre and not a fence.
        assert_eq!(rolled(1), ("dog", None, 750, -69));
        assert_eq!(rolled(2), ("cat", None, 368, 340));
        assert_eq!(rolled(6), ("horse", None, 1410, 814));
        assert_eq!(rolled(22), ("dog", Some("cat"), 809, 951));
    }

    #[test]
    fn quadruped_records_work_the_same_way() {
        use crate::plan::QuadrupedParams;
        let mut record =
            AvatarRecord::new("Hound", Archetype::Quadruped(QuadrupedParams::default()));
        record.reroll(21);
        assert!(record.fits_budget());
        let back = AvatarRecord::from_share_code("Copy", &record.share_code()).expect("decodes");
        assert!(matches!(back.archetype, Archetype::Animal(_)));
    }

    #[test]
    fn a_record_with_a_humanoid_body_names_its_archetype() {
        let record = AvatarRecord::new("Named", Archetype::Humanoid(HumanoidParams::default()));
        assert_eq!(record.archetype.name(), "humanoid");
    }
}

#[cfg(test)]
mod seed_wire_tests {
    use super::*;

    /// **A full-width seed has to survive the wire, and until now it could
    /// not** (symbios-overlands #1186).
    ///
    /// The AT Protocol data model calls integers signed 64-bit, but every
    /// implementation parses records with JavaScript's `JSON.parse`, where a
    /// number is a double. Past 2^53 the value is silently changed by the
    /// parse, and the reference encoder then refuses to store it — a throw
    /// that escapes as a bare `500 Internal Server Error`. A re-roll seed is
    /// drawn full width, so this record was in practice never publishable.
    ///
    /// The seed below is the one behind the reported failure, recovered from
    /// the record key its save tried to create.
    #[test]
    fn a_seed_past_two_to_the_fifty_three_round_trips_as_a_string() {
        // Past 2^53 - 1, or this test proves nothing.
        const UNSAFE: i64 = 8_399_497_595_966_614_310;
        const _: () = assert!(UNSAFE > 9_007_199_254_740_991);

        let record = AvatarRecord {
            seed: UNSAFE,
            ..Default::default()
        };
        let json = serde_json::to_string(&record).expect("serialises");
        assert!(
            json.contains(&format!("\"seed\":\"{UNSAFE}\"")),
            "the seed must go out as a string, got: {json}"
        );

        let back: AvatarRecord = serde_json::from_str(&json).expect("deserialises");
        assert_eq!(back.seed, UNSAFE, "every bit has to come back");
    }

    /// Records written before the change carry a bare number. Refusing them
    /// would strand the bodies that were small enough to publish.
    #[test]
    fn a_seed_written_as_a_bare_number_still_reads() {
        let legacy = r#"{"name":"Wanderer","seed":4500000}"#;
        let record: AvatarRecord = serde_json::from_str(legacy).expect("legacy record decodes");
        assert_eq!(record.seed, 4_500_000);
    }

    /// Negative seeds are legal and must not become unparseable strings.
    #[test]
    fn a_negative_seed_round_trips() {
        let record = AvatarRecord {
            seed: -8_399_497_595_966_614_310,
            ..Default::default()
        };
        let json = serde_json::to_string(&record).expect("serialises");
        let back: AvatarRecord = serde_json::from_str(&json).expect("deserialises");
        assert_eq!(back.seed, record.seed);
    }
}
