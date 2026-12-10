//! What a record says about hair, region by region.
//!
//! Five regions, two layers, one entry each. A [`Tress`] is everything about
//! what grows in one region: which base style, how it is cut, the two colours it
//! fades between, and the paint under it.
//!
//! # Why the styles are five types and not one
//!
//! A bob is not a thing a chin can have. One `Style` enum covering every region
//! would make that representable, and every reader would then carry a match arm
//! for a case that cannot happen — which is how a match arm ends up doing
//! something arbitrary instead of nothing. Each region gets its own enum, and
//! [`Tress`] is generic over it so there is still only one shape of entry.
//!
//! # Every style is real
//!
//! Every variant in every catalogue besides `None` is implemented and rendered
//! with a curve of its own: crop, bob, long, tied-back and curly on
//! the scalp; natural and thick brows; chevron, handlebar and pencil
//! moustaches; goatee, full and braided chins; sideburns and full-connect
//! flanks. And the helmet family draws closed solids rather than cards: cap,
//! slick-back, bell, bun, crest, afro and braids on the scalp (`hair::shell`), and a
//! sculpted brow, moustache, chin and flanks (`hair::shell::face`, #349).
//! Nothing is declared ahead of its curve and mapped to something else
//! in the meantime — a variant that exists and does not do what it says is
//! worse than one that does not exist.
//!
//! # A name from a newer build draws nothing
//!
//! The catalogues grow additively on the wire, so a record can name a style
//! this build has never heard of. It reads as that region's `None` and the name
//! is written back unchanged ([`HairRecord`], `wire`, #351) - where 0.8.1
//! refused the whole avatar.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use super::clump::Shape;
use super::follicle::{Follicle, FollicleParams, Follicles};
use super::painted::Paint;

pub mod brows;
pub mod chin;
pub mod flanks;
pub mod moustache;
pub mod scalp;
mod wire;

pub use brows::BrowStyle;
pub use chin::ChinStyle;
pub use flanks::FlankStyle;
pub use moustache::MoustacheStyle;
pub use scalp::ScalpStyle;
pub use wire::Unrecognised;

/// How the clumps of one region are cut.
///
/// Normalised rather than metric: `0` to `1` on every axis, turned into
/// millimetres by whichever style reads them. A length in metres would mean a
/// different haircut on a child and an adult, and a record that stores metres
/// has to be migrated every time a head changes size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Cut {
    /// How long the clumps are.
    #[serde(with = "crate::plan::scaled")]
    pub length: f32,
    /// How thick each clump is, `0` fine and `1` coarse.
    #[serde(with = "crate::plan::scaled")]
    pub thickness: f32,
    /// How many of them there are.
    #[serde(with = "crate::plan::scaled")]
    pub density: f32,
    /// How far they hang, `0` standing off the head and `1` falling with the
    /// ground.
    #[serde(with = "crate::plan::scaled")]
    pub droop: f32,
}

impl Default for Cut {
    fn default() -> Self {
        Self {
            length: 0.35,
            thickness: 0.5,
            density: 0.6,
            droop: 0.5,
        }
    }
}

impl Cut {
    /// Clamps and quantises every axis. Idempotent.
    pub fn sanitize(&mut self) {
        use crate::plan::scaled::quantize;
        self.length = quantize(self.length.clamp(0.0, 1.0));
        self.thickness = quantize(self.thickness.clamp(0.0, 1.0));
        self.density = quantize(self.density.clamp(0.0, 1.0));
        self.droop = quantize(self.droop.clamp(0.0, 1.0));
    }
}

/// What one region grows, both layers of it.
///
/// Generic over the region's own style enum, so the five entries are one type
/// with five parameters rather than five near-identical structs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tress<S> {
    /// Which base style, if any geometry grows here at all.
    pub style: S,
    /// How its clumps are cut.
    pub cut: Cut,
    /// The colour at the roots, in sRGB.
    #[serde(with = "crate::plan::scaled::triple")]
    pub roots: [f32; 3],
    /// The colour at the tips, likewise.
    ///
    /// **Two colours with a fade between them is the whole colour model**, and
    /// it is what makes hair read as hair at this triangle count: a single
    /// colour on a low-poly clump is a plastic wig, and the fade costs nothing
    /// because it is vertex colour.
    #[serde(with = "crate::plan::scaled::triple")]
    pub tips: [f32; 3],
    /// The hair painted into the skin of this region.
    pub skin: Paint,
}

impl<S: Style> Tress<S> {
    /// Clamps and quantises everything. Idempotent.
    pub fn sanitize(&mut self) {
        use crate::plan::scaled::quantize;
        self.style.sanitize();
        self.cut.sanitize();
        for channel in self.roots.iter_mut().chain(self.tips.iter_mut()) {
            *channel = quantize(channel.clamp(0.0, 1.0));
        }
        self.skin.sanitize();
    }

    /// The paint this tress lays down, raised to its style's own floor.
    ///
    /// The roots' colour where the floor bites, not the record's paint colour:
    /// where the paint was not asked for at all its colour is whatever a default
    /// left there, and a shave or a beard's underpaint is the same hair as the
    /// geometry above it (#347, #349).
    #[must_use]
    pub fn floored(&self) -> Paint {
        let mut paint = self.skin;
        if let Some(floor) = self.style.paint_floor()
            && paint.density < floor
        {
            paint.density = floor;
            paint.colour = self.roots;
        }
        paint
    }

    /// The clump shape this tress grows, if it grows any.
    #[must_use]
    pub fn shape(&self, follicle: Follicle, head: &Follicles) -> Option<Box<dyn Shape>> {
        self.style.shape(&self.cut, follicle, head)
    }

    /// How many clumps to root, given how much surface the region has.
    #[must_use]
    pub fn clumps(&self, follicle: Follicle) -> usize {
        if self.style.grows() {
            self.style.clumps(&self.cut, follicle)
        } else {
            0
        }
    }
}

/// What a region's style enum has to be able to say.
///
/// The dispatch seam between a catalogue and the engine, and the reason a new
/// style is one file and one match arm: everything else here reads a style
/// through this and never learns its name.
pub trait Style: Copy + Default {
    /// Whether this style grows any geometry at all.
    ///
    /// `None` variants answer `false`, which is how a record asks for a region
    /// that is painted and not grown — a shaved jaw, a drawn-on brow.
    fn grows(&self) -> bool;

    /// The clump shape it grows, or `None` if it grows none.
    fn shape(&self, cut: &Cut, follicle: Follicle, head: &Follicles) -> Option<Box<dyn Shape>>;

    /// How many clumps it wants at this cut.
    fn clumps(&self, cut: &Cut, follicle: Follicle) -> usize;

    /// Clamps and quantises whatever axes the style itself carries. Idempotent.
    ///
    /// **Because a variant may carry its own axis**, which is how a tail height
    /// exists without every other style having one. Most styles carry
    /// none, so this does nothing by default — but a record off the network can
    /// put anything in the ones that do, and every other number in a record is
    /// clamped and snapped to the wire's precision before it is used.
    fn sanitize(&mut self) {}

    /// The least painted density this style guarantees on its region, if it
    /// guarantees one.
    ///
    /// **A style may raise the floor under its own paint and may not lower it**
    /// (#347's crest, and #349's sculpted facial styles): see
    /// [`HairRecord::painted`]. `None` for every style that leaves the paint to
    /// the record.
    fn paint_floor(&self) -> Option<f32> {
        None
    }
}

/// The painted density a sculpted facial style floors its region at.
///
/// **Full, so no skin shows at a solid's rim** (#349's brief): the rim sits at
/// the mask's one half, and at full density the painted fade from there to
/// nothing is outside the solid, carrying its edge onto the face.
///
/// Provenance: **from the issue**.
pub(super) const SCULPTED_PAINT: f32 = 1.0;

/// How many clumps a region gets at full density.
///
/// **The single most expensive number in the hair system, and it is a budget
/// rather than a taste.** A card costs four triangles at the sampler's floor
/// and about twenty where it walks a skull, and the whole avatar's target is
/// 30,000 of which the body already spends about 28,000 — so a full head of
/// hair has a few thousand to live in, not tens of thousands. An unbudgeted
/// reference head used 883 scalp clumps and cost 15,932 triangles for that
/// region alone.
///
/// Ordered as [`Follicle::ALL`].
///
/// **Set by the budget test rather than by eye**, and the element is what makes
/// the counts affordable. A swept tube pays `sides x 2` triangles a segment
/// plus two caps — 59 for the walk over a skull that a flat card does for 19 —
/// and at that price a budget starves a scalp down to a hundred and fifty
/// bristles standing off bare skin, which reads STRINGY. One flat card buys
/// coverage with width, which is free, so the counts can simply be paid for.
///
/// The two facial-hair entries are sized in the card's own currency: at the
/// counts a swept tube could afford, a moustache is twenty-five tiles as tall
/// as the lip they sit on and a beard is a fringe of separate blades. Both
/// read as hair at roughly twice that, and the extra cards cost
/// about what one swept lock did.
///
/// The sparseness these buy is still what the painted layer is for: skin the
/// colour of hair between the cards reads as hair, and bare skin between them
/// reads as balding.
///
/// Provenance: **derived** from the triangle budget and the measured cost of a
/// card.
const FULL: [usize; 5] = [104, 40, 78, 84, 116];

/// A number in `[0, 1)` drawn from where one root sits, one per `lane`: what
/// a card asked about without a seat draws (#532).
///
/// **So a style can give a share of its roots a role without a second
/// stream** (#344), and two lanes of one root are independent. It was the only
/// draw, on the premise that a root's position is fixed by the record's own
/// seed; it is fixed only while the skin is, and a root moved by one ulp drew
/// new numbers in every lane. A card grown by `Growth::grow` draws from its
/// seat instead (`scatter::Seat`), and this is the fallback for a style asked
/// directly, as it always answered.
pub(super) fn salt(root: &super::clump::Root, lane: u32) -> f32 {
    let mut hash = lane.wrapping_mul(0x9E37_79B9);
    for part in [root.at.x, root.at.y, root.at.z] {
        hash ^= part.to_bits();
        hash = hash.wrapping_mul(0x85EB_CA6B);
        hash ^= hash >> 13;
    }
    hash = hash.wrapping_mul(0xC2B2_AE35);
    hash ^= hash >> 16;
    (hash >> 8) as f32 / (1u32 << 24) as f32
}

/// How many clumps one region grows at a given density.
///
/// Shared by every style, because how many clumps a region can afford is a
/// property of the budget and the region's own size rather than of the haircut.
fn clumps_for(cut: &Cut, follicle: Follicle) -> usize {
    let full = FULL[Follicle::ALL
        .iter()
        .position(|other| *other == follicle)
        .unwrap_or(0)];
    // A third of the count at zero density rather than none: a record asking
    // for thin hair wants thin hair, and a region that empties at one end of an
    // axis is a second way of saying `None` that nothing else reads as one.
    let share = 0.34 + 0.66 * cut.density.clamp(0.0, 1.0);
    ((full as f32) * share).round() as usize
}

/// A natural hair colour, along a melanin ramp.
///
/// Dark hair is very dark — the common mistake is a
/// mid-brown that reads as dusty — and the ramp reddens through the middle
/// before it lightens, because that is the order melanin actually gives up.
///
/// The ramp is not the only colour a record can
/// ask for. A record stores two sRGB colours per region and this is one
/// convenient way to pick a plausible pair, used by `reroll` and by any editor
/// preset that wants a natural head; nothing is confined to it. Its light end is
/// a warm blonde, so it cannot say grey — which is exactly why grey takes the
/// free colours rather than another point on this line.
///
/// Provenance: **carried**, unchanged, from the single colour axis this crate's
/// hair once was.
#[must_use]
pub fn melanin(shade: f32) -> [f32; 3] {
    const RAMP: [[f32; 3]; 5] = [
        [0.021, 0.017, 0.014],
        [0.098, 0.055, 0.036],
        [0.275, 0.148, 0.070],
        [0.545, 0.355, 0.140],
        [0.820, 0.660, 0.350],
    ];
    let along = shade.clamp(0.0, 1.0) * (RAMP.len() - 1) as f32;
    let stop = (along.floor() as usize).min(RAMP.len() - 2);
    let blend = along - stop as f32;
    let (low, high) = (RAMP[stop], RAMP[stop + 1]);
    [
        low[0] + (high[0] - low[0]) * blend,
        low[1] + (high[1] - low[1]) * blend,
        low[2] + (high[2] - low[2]) * blend,
    ]
}

/// Hair the melanin ramp cannot reach: a dye, from a hue and a lightness.
///
/// **The ramp is a ramp of one pigment and that is its whole virtue** — it goes
/// black, brown, red, blonde because that is the order melanin gives up, and no
/// point on it is green. A record stores free sRGB precisely so a head can be,
/// and this is the one convenient way to ask for it, as [`melanin`] is for the
/// natural end.
///
/// A cosine wheel, like `dress::dye`, and deliberately NOT that function: cloth
/// is held short of full saturation because a saturated garment reads as plastic
/// beside skin that never is, and dyed hair is the opposite case. Somebody who
/// has dyed their hair green has dyed it green. The ceiling here is high enough
/// to say so and still short of the corner of the gamut, which nothing lit
/// stays inside.
///
/// Provenance: **derived** from `dress::dye`'s wheel, **loosened** for a dye
/// rather than a cloth.
#[must_use]
pub fn dyed(hue: f32, shade: f32) -> [f32; 3] {
    let turn = hue.clamp(0.0, 1.0) * TAU;
    let level = 0.16 + 0.52 * shade.clamp(0.0, 1.0);
    let spread = 0.62 * (1.0 - (level - 0.42).abs());
    let wheel = |offset: f32| level + spread * (turn + offset).cos();
    [
        wheel(0.0).clamp(0.0, 1.0),
        wheel(2.094).clamp(0.0, 1.0),
        wheel(4.189).clamp(0.0, 1.0),
    ]
}

/// What grey the hair has gone, mixed into a colour.
///
/// **Grey is not a point on the melanin ramp and it never could be** — the
/// ramp's light end is a warm blonde, which is what pale hair with pigment in it
/// looks like, and grey hair is hair with the pigment gone; the free colours
/// are what let a record say so at all.
///
/// A straight mix toward a warm white rather than a desaturation, because that
/// is physically what is being drawn: a greying head is a MIXTURE of white
/// hairs and pigmented ones, and at any distance a person is judged from, a
/// mixture is what a mix reads as. Salt and pepper averages to grey without
/// anything having to be grey.
///
/// Warm rather than neutral: white hair keratin is faintly yellow, and a
/// neutral grey beside skin reads as blue.
///
/// Provenance: **looked up** for the direction, **tuned by render**.
#[must_use]
pub fn greyed(colour: [f32; 3], grey: f32) -> [f32; 3] {
    const WHITE: [f32; 3] = [0.760, 0.748, 0.716];
    let grey = grey.clamp(0.0, 1.0);
    [
        colour[0] + (WHITE[0] - colour[0]) * grey,
        colour[1] + (WHITE[1] - colour[1]) * grey,
        colour[2] + (WHITE[2] - colour[2]) * grey,
    ]
}

/// Everything a record says about one head of hair.
///
/// **Per region, because one set of scalars cannot describe a head of hair.**
/// A single sculpted mass with locks cut into its rim cannot say
/// that a face has eyebrows.
///
/// **A style name this build does not know draws nothing, and survives a
/// rewrite** (#351). The catalogues grow additively - #346 to #349 added eleven
/// names without a generation bump - so a record written by a newer build can
/// name a style this one has never heard of. It is read as that region's
/// `None`, which is what the lexicon asks of a reader ("draw nothing rather
/// than substitute another style"), with the region's cut, colours and paint
/// kept, and the style object is held verbatim in [`Self::unrecognised`] and
/// written back in its place for as long as the region still wears `None`. So
/// an older client editing somebody's avatar neither refuses it nor deletes a
/// haircut it could not draw.
///
/// **Builds before 0.9.0 do not do this.** A 0.8 reader REFUSES THE WHOLE
/// RECORD when any region names a style it does not know (measured on the
/// published 0.8.1: serde reports an unknown variant, and the avatar fails to
/// load). Every helmet and sculpted name is new in 0.9.0, so a record wearing
/// one does not load on a 0.8 client at all.
///
/// Not `Copy` since #351, because the kept style objects are not.
#[derive(Clone, Debug, PartialEq)]
pub struct HairRecord {
    /// Where each kind of hair may grow, which both layers obey.
    ///
    /// Kept beside the five rather than inside them because it is not a style:
    /// a hairline is a property of the head, and it stays where it is when
    /// somebody changes their haircut.
    pub regions: FollicleParams,
    /// The hair of the head.
    pub scalp: Tress<ScalpStyle>,
    /// The eyebrows.
    pub brows: Tress<BrowStyle>,
    /// The upper lip.
    pub moustache: Tress<MoustacheStyle>,
    /// The chin.
    pub chin: Tress<ChinStyle>,
    /// The jaw's flanks.
    pub flanks: Tress<FlankStyle>,
    /// The style objects this record named that this build does not know, by
    /// region, each read as that region's `None`.
    ///
    /// Never written as a field of its own: serialising puts each back as its
    /// region's style while that region's style is still `None`, and drops it
    /// once somebody has chosen a style there. Empty on every record this
    /// build wrote itself.
    pub unrecognised: Unrecognised,
}

impl Default for HairRecord {
    /// A person with hair on their head and eyebrows, and no facial hair.
    ///
    /// **Not the all-`None` record the derive would give**, which is a bald
    /// mannequin — and a default that has to be edited before it looks like
    /// anybody is a default in name only. This is also what a record with no
    /// `hair` block at all reads as, so an old or partial record arrives as a
    /// person rather than as a cue ball.
    ///
    /// Facial hair stays off, because it is the one part of this a body should
    /// not be given without asking: `reroll` gates it on the composites and a
    /// creator picks it deliberately.
    fn default() -> Self {
        // Generic over the style so the two grown regions are written once; a
        // closure cannot be, since each region's style is its own type.
        fn hair<S>(style: S) -> Tress<S> {
            Tress {
                style,
                cut: Cut::default(),
                roots: melanin(0.3),
                tips: melanin(0.3),
                skin: Paint {
                    density: 0.85,
                    colour: melanin(0.3),
                },
            }
        }
        Self {
            regions: FollicleParams::default(),
            scalp: hair(ScalpStyle::Crop),
            // **A full brow rather than a shared default one** (#205). `Cut`'s own
            // default density is six tenths, which is a reasonable haircut and a
            // thin brow: measured, thirteen clumps over BOTH brows where the
            // budget allows eighteen. Nobody's brows are at 60% and the region is
            // the cheapest on the head — five clumps is seventy triangles — so the
            // default record wears the full one it can afford.
            brows: Tress {
                cut: Cut {
                    density: 1.0,
                    ..Cut::default()
                },
                ..hair(BrowStyle::Natural)
            },
            moustache: Tress::default(),
            chin: Tress::default(),
            flanks: Tress::default(),
            unrecognised: Unrecognised::default(),
        }
    }
}

impl HairRecord {
    /// A head with nothing grown or painted anywhere: the record's way of
    /// saying bald.
    ///
    /// Every style `None` and every paint at zero. What
    /// [`ScalpStyle::None`] and its siblings are for, in one call, because
    /// "bald" is asked for often enough — a judgement render, a helmet, a
    /// record that means it — that five assignments at each call site is how
    /// one of them gets forgotten.
    #[must_use]
    pub fn bald() -> Self {
        Self {
            regions: FollicleParams::default(),
            scalp: Tress::default(),
            brows: Tress::default(),
            moustache: Tress::default(),
            chin: Tress::default(),
            flanks: Tress::default(),
            unrecognised: Unrecognised::default(),
        }
    }

    /// Clamps and quantises everything. Idempotent.
    pub fn sanitize(&mut self) {
        self.regions.sanitize();
        self.scalp.sanitize();
        self.brows.sanitize();
        self.moustache.sanitize();
        self.chin.sanitize();
        self.flanks.sanitize();
    }

    /// The painted layer this record describes.
    ///
    /// **A style may raise the floor under its own region's paint, and may not
    /// lower it** (#347). A crest is shaved at the sides: the shell ends at the
    /// midline and what is left of the scalp is stubble, not bare skin - so the
    /// style says so, through [`ScalpStyle::shaved`], rather than leaning on a
    /// record having asked for stubble. The floor is in the tress's own roots
    /// colour, and a record already painting denser keeps exactly what it
    /// asked for: a style may describe its own shave and may not overrule an
    /// owner who wanted more.
    ///
    /// Nothing on the wire changes - the record still carries the paint it
    /// carried, and this is read on the way to the painter.
    #[must_use]
    pub fn painted(&self) -> super::painted::PaintedHair {
        super::painted::PaintedHair {
            scalp: self.scalp.floored(),
            brows: self.brows.floored(),
            moustache: self.moustache.floored(),
            chin: self.chin.floored(),
            flanks: self.flanks.floored(),
        }
    }

    /// The regions this record's hair is grown and painted on: its own
    /// [`Self::regions`], with the moustache's `width` held to what its style
    /// is drawn at (see [`MoustacheStyle::widest`]).
    ///
    /// Read on the way to the regions, as [`Self::painted`] is on the way to
    /// the painter, so the solid and the paint under it share one outline;
    /// nothing on the wire changes.
    #[must_use]
    pub(crate) fn grown_regions(&self) -> FollicleParams {
        let mut regions = self.regions;
        regions.moustache.width = regions.moustache.width.min(self.moustache.style.widest());
        regions
    }

    /// What one region grows: its shape, how many clumps, and its two colours.
    ///
    /// `None` where the region grows no geometry, which is what a painted-only
    /// region answers and what the builder skips on.
    ///
    /// Takes the head's own regions, because a style may need to be fitted to
    /// the face it grows on rather than only to the cut it was asked for: a brow
    /// combs along the ridge the mask was centred on, and a scalp lock walks
    /// the very skull it was measured from. The one every caller already holds — the
    /// masks the roots are about to be scattered through — rather than a second
    /// measurement of it.
    #[must_use]
    pub fn sowing(&self, follicle: Follicle, head: &Follicles) -> Option<Sown> {
        let (shape, clumps, roots, tips) = match follicle {
            Follicle::Scalp => (
                self.scalp.shape(follicle, head),
                self.scalp.clumps(follicle),
                self.scalp.roots,
                self.scalp.tips,
            ),
            Follicle::Brows => (
                self.brows.shape(follicle, head),
                self.brows.clumps(follicle),
                self.brows.roots,
                self.brows.tips,
            ),
            // **The moustache's count furnishes its lip, and its ends are paid
            // for on top** (#475): see `Outline::spread_on`. The ends that turn
            // down past the corners would otherwise take their roots from the
            // lip, a region's count being fixed whatever its area.
            Follicle::Moustache => (
                self.moustache.shape(follicle, head),
                ((self.moustache.clumps(follicle) as f32) * head.outline().spread).round() as usize,
                self.moustache.roots,
                self.moustache.tips,
            ),
            Follicle::Chin => (
                self.chin.shape(follicle, head),
                self.chin.clumps(follicle),
                self.chin.roots,
                self.chin.tips,
            ),
            Follicle::Flanks => (
                self.flanks.shape(follicle, head),
                self.flanks.clumps(follicle),
                self.flanks.roots,
                self.flanks.tips,
            ),
        };
        let shape = shape?;
        // **A shell with no rim is still a head of hair** (#346). The count
        // that stands for "this region grows something" is a count of CARDS,
        // and the slicked-back helmet grows none at all - its whole point is an
        // edge that is the solid's own. Asked of the shape rather than of the
        // style, so it is the same question the clump engine draws the solid by.
        (clumps > 0 || shape.shell().is_some() || shape.sculpt().is_some()).then_some(Sown {
            shape,
            clumps,
            roots,
            tips,
        })
    }

    /// What one region grows in the FAR tier, if it grows something other than
    /// its near tier there (#350).
    ///
    /// **Only the scalp does, by the owner's decision.** A scalp style grows
    /// its [`ScalpStyle::twin`]'s solid on the far grid with no rim cards
    /// ([`Cap::far`](super::shell::Cap::far)); a helmet style is its own twin.
    /// Every facial region answers `None` - the far tier carries its near
    /// cards unchanged - because measured, a sculpted twin saves nothing at an
    /// ordinary cut, and sideburns, a goatee and a pencil line each become a
    /// different face as one. `None` too for a scalp that grows nothing.
    #[must_use]
    pub fn far_sowing(&self, follicle: Follicle, head: &Follicles) -> Option<Sown> {
        match follicle {
            Follicle::Scalp => {
                let twin = self.scalp.style.twin(&self.scalp.cut);
                let cap = twin.helmet(head)?.far();
                Some(cap.sowing(
                    &Tress {
                        style: twin,
                        ..self.scalp
                    },
                    head,
                ))
            }
            Follicle::Brows | Follicle::Moustache | Follicle::Chin | Follicle::Flanks => None,
        }
    }
}

/// What one region of a record turns into, ready for the clump engine.
///
/// A named type rather than a tuple: four fields of which two are the same
/// `[f32; 3]` is exactly the shape a caller swaps by accident, and the symptom
/// would be a head of hair with its gradient upside down.
pub struct Sown {
    /// The curve every clump of this region follows.
    pub shape: Box<dyn Shape>,
    /// How many to root.
    pub clumps: usize,
    /// The colour at the roots, in sRGB.
    pub roots: [f32; 3],
    /// The colour at the tips, likewise.
    pub tips: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::{Canon, Skull};
    use crate::{Archetype, Avatar, AvatarRecord};

    /// The regions of one built head, which a style is fitted against.
    ///
    /// Built rather than faked, because a brow style takes its length from the
    /// ridge the mask measured and a hand-made [`Follicles`] would be a second
    /// opinion about where a brow is. The catalogue's own numbers are unit-tested
    /// in each style's file; this is what a record asks for on a real face.
    fn head() -> Follicles {
        let record = AvatarRecord::new("Styles", Archetype::default());
        let avatar = Avatar::build(&record).expect("a biped builds");
        let skull = Skull::measure(&avatar.parts.body, &avatar.rig).expect("a head measures");
        let canon = Canon::measure(&avatar.rig, &skull, &record.eyes);
        Follicles::of(&avatar.rig, &skull, &canon, &FollicleParams::default())
    }

    #[test]
    fn sanitize_clamps_and_is_idempotent() {
        let mut record = HairRecord {
            scalp: Tress {
                style: ScalpStyle::Crop,
                cut: Cut {
                    length: 9.0,
                    thickness: -3.0,
                    density: 0.5,
                    droop: 0.5,
                },
                roots: [2.0, -1.0, 0.5],
                tips: [0.5, 0.5, 0.5],
                skin: Paint {
                    density: 4.0,
                    colour: [0.1, 0.1, 0.1],
                },
            },
            ..HairRecord::default()
        };
        record.sanitize();
        let once = record.clone();
        record.sanitize();
        assert_eq!(
            once, record,
            "sanitize moved a record it had already cleaned"
        );
        assert_eq!(record.scalp.cut.length, 1.0);
        assert_eq!(record.scalp.cut.thickness, 0.0);
        assert_eq!(record.scalp.roots[0], 1.0);
        assert_eq!(record.scalp.roots[1], 0.0);
        assert_eq!(record.scalp.skin.density, 1.0);
    }

    #[test]
    fn a_region_that_grows_nothing_says_so() {
        // The `None` variants are how a record asks for a painted region and no
        // geometry — a shaved jaw, a drawn-on brow — and every reader downstream
        // keys off this rather than off a zero count, which a thin cut also has.
        let head = head();
        let bare = HairRecord::bald();
        for follicle in Follicle::ALL {
            assert!(
                bare.sowing(follicle, &head).is_none(),
                "a bald record grows {} it was never asked for",
                follicle.name()
            );
        }
        // And the default is a person rather than a mannequin: hair on the head
        // and brows, no beard.
        let usual = HairRecord::default();
        assert!(usual.sowing(Follicle::Scalp, &head).is_some());
        assert!(usual.sowing(Follicle::Brows, &head).is_some());
        assert!(usual.sowing(Follicle::Chin, &head).is_none());
    }

    #[test]
    fn a_thin_cut_still_grows_hair() {
        // A density of zero is thin hair, not no hair: `None` is how a record
        // says none, and two ways of saying it is how a reader ends up handling
        // only one of them.
        let mut record = HairRecord::default();
        record.scalp.cut.density = 0.0;
        let sown = record
            .sowing(Follicle::Scalp, &head())
            .expect("a crop at zero density is still a crop");
        assert!(sown.clumps > 0, "a thin crop grew no clumps at all");
    }

    #[test]
    fn every_region_can_be_grown_and_costs_what_it_should() {
        // The counts are a budget (see `FULL`), so they are asserted as one: a
        // whole head at full density has to stay in the low hundreds of clumps,
        // because a clump is 14 to 45 triangles and the body already spends
        // most of the avatar's own 30,000.
        let mut record = HairRecord::default();
        record.scalp.style = ScalpStyle::Crop;
        record.brows.style = BrowStyle::Natural;
        record.moustache.style = MoustacheStyle::Chevron;
        record.chin.style = ChinStyle::Full;
        record.flanks.style = FlankStyle::FullConnect { reach: 0.5 };
        for tress in [
            &mut record.scalp.cut,
            &mut record.brows.cut,
            &mut record.moustache.cut,
            &mut record.chin.cut,
            &mut record.flanks.cut,
        ] {
            tress.density = 1.0;
        }
        let head = head();
        let total: usize = Follicle::ALL
            .into_iter()
            .filter_map(|follicle| record.sowing(follicle, &head))
            .map(|sown| sown.clumps)
            .sum();
        // **The band moved twice, and the second time the CURRENCY changed.**
        // It came down at #204 because a scalp of sheets is 60 cards where a
        // scalp of strings was 150 and the sheets covered a head the strings left
        // bare: coverage came from width, which is free, rather than from count,
        // which was then 14 to 45 triangles a time.
        //
        // It goes back up at #206, and the explanation the comment above asked
        // for is that a clump is no longer 14 triangles — it is FOUR, being one
        // flat card at the sampler's floor, and up to about twenty where it
        // curves. A moustache drawn with the count a swept tube could afford is
        // twenty-five tiles as tall as the lip they sit on, which is what the
        // sheet showed; drawn with three times as many it is hair, for 228
        // triangles instead of 96. So this is stated in the triangles it is
        // really about rather than in a count whose price has changed under it,
        // and `tests/budget.rs` remains the gate that actually holds the line.
        let floor = total * crate::hair::clump::LEAST.saturating_sub(1) * 2;
        assert!(
            (120..=520).contains(&total) && floor < 2_500,
            "a full head is {total} clumps and {floor} triangles at the card's own floor, which \
             is not a budget the body leaves room for"
        );
    }
}
