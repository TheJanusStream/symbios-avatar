//! The engine every hair style compiles to.
//!
//! One mechanism, five regions, any number of styles: a style says where a
//! clump goes and what curve it follows, and this turns that into triangles
//! with a root-to-tip gradient on them. Nothing here knows what a bob is.
//!
//! # The shape of the thing
//!
//! ```text
//!   Follicles  ──►  scatter  ──►  roots  ──►  Shape::at  ──►  loft  ──►  mesh
//!   (where hair          (on the built        (the style's        (one ribbon
//!    may grow)            surface)             own curve)          per clump)
//! ```
//!
//! [`Shape`] is the seam a style plugs into. It is asked three things per clump
//! — how long, what curve, how thick — and everything else is this module's
//! business: how finely to sample, which way the ribbon's width lies, where the
//! colours go, what it all cost.
//!
//! # Two decisions worth stating
//!
//! - **Roots are scattered over the surface's own faces**, so a clump is on the
//!   head by construction rather than by a clearance pass. See [`scatter`].
//! - **A clump is sampled by how much it bends**, so a straight lock costs two
//!   stations and only a curl pays for more. Measured on the reference head,
//!   that is 87,168 triangles against 25,998 for geometry within a millimetre
//!   of identical.
//!
//! # What it costs
//!
//! [`Growth::grown`] carries a per-region count of clumps and triangles, because
//! hair can quietly become most of a triangle budget, and the way that
//! happens is nobody being able to say which part of it is expensive. A
//! region's closed solids - a helmet's shell, a sculpted face, a knot's lump -
//! are drawn here beside its cards and counted on the same line, the shell on
//! a line of its own (#345). [`grow_head`] tiers the whole head under
//! [`MAX_TRIANGLES`] by thinning cards; [`grow_tiers`] grows the far tier as
//! well, from the same root stream (#350).

pub mod loft;
pub mod scatter;

use glam::Vec3;
use rand::SeedableRng;
use rand_pcg::Pcg64Mcg;

use super::follicle::{Follicle, Follicles};
use crate::mesh::PolyMesh;
use crate::plan::Zone;
use crate::rig::Rig;

pub use loft::LEAST;
pub use scatter::Root;

/// What one style has to be able to say about one clump.
///
/// **The whole surface between a catalogue of styles and the machinery that
/// draws them.** A style implements this and gets sampling, the ribbon's frame,
/// the gradient and the accounting for free; the engine never learns what the
/// style is called.
///
/// All three are asked per clump rather than per region, because a clump rooted
/// in the soft edge of a hairline should be shorter and finer than one rooted in
/// the middle of the scalp — that difference is what makes an edge read as hair
/// thinning rather than as hair stopping, and it can only be said here.
pub trait Shape {
    /// How long this clump is, in metres.
    ///
    /// Zero grows nothing, which is how a style declines a root it does not
    /// want without the scatterer having to know why.
    fn length(&self, root: &Root) -> f32;

    /// A point on this clump's spine, `0` at the root and `1` at the tip, in
    /// head-local metres.
    ///
    /// Asked at whatever fractions the curve's own bending earns, so this has
    /// to be a function of the fraction rather than a list of points: a style
    /// that returns a polyline has decided its own cost, and cost is not a
    /// style's to decide. Anything smooth is cheap here and only a curl is
    /// dear, which is the right way round.
    fn at(&self, root: &Root, along: f32) -> Vec3;

    /// Half the clump's width at its root and at its tip, in metres.
    ///
    /// **A width and not a section, because a clump is one flat card.**
    /// There is no thickness to give: a swept volume spends two
    /// thirds of its triangles closing a shape nobody sees the inside of, and a
    /// lock at this budget is a sheet.
    fn width(&self, root: &Root) -> (f32, f32);

    /// Half its width a share of the way along it.
    ///
    /// **Because a lock's width comes and goes, and only the tapered case can be
    /// written as two ends.** The default runs [`Self::width`]'s two ends
    /// into each other, which is a wedge: full at the root, a point at the tip,
    /// and a blunt squared-off end where it began. That is right for a hanging
    /// lock, whose root is hidden in the hair above it, and wrong for anything
    /// that has to overlap its neighbours — a row of wedges reads as a row of
    /// objects because every one of them visibly ends.
    ///
    /// A style that overrides this can be a leaf instead: thin, full, thin. It
    /// costs nothing — the same stations, the same triangles.
    ///
    /// Asked at the same fractions [`Self::at`] is, so a width follows the curve
    /// rather than the sampling.
    fn width_at(&self, root: &Root, along: f32) -> f32 {
        let (base, tip) = self.width(root);
        base + (tip - base) * along.clamp(0.0, 1.0)
    }

    /// Which way the clump's wide axis lies, in head-local space.
    ///
    /// **A lock is a ribbon, so which way round the ribbon faces is half of
    /// whether it reads as hair** — and only the style knows, because the answer
    /// is "across the way this clump runs" and the engine does not know which way
    /// that is. The default is across a clump that falls: tangent to the head and
    /// level, which is the sheet a hanging lock lies in.
    ///
    /// A brow is what proves it has to be asked. Its clumps run sideways
    /// along the ridge, and the falling default is parallel to that — a ribbon
    /// whose width lies along its own spine has no width at all, and
    /// [`crate::prim::sweep_outline`] quietly substitutes an arbitrary frame,
    /// which is the edge-on strand the ribbon note warns about.
    ///
    /// Need not be perpendicular to the spine: the loft squares it against the
    /// path's own direction at every station. It must not be parallel to it.
    fn across(&self, root: &Root) -> Vec3 {
        root.out
            .cross(Vec3::Y)
            .normalize_or(root.out.cross(Vec3::X).normalize_or(Vec3::X))
    }

    /// Which way the clump's wide axis lies a share of the way along it.
    ///
    /// **The default is one axis for the whole clump, and that is enough for
    /// a clump that goes one way** (#316). A lock combed round the head turns
    /// up to half a circle from where it started, and an axis that was across
    /// it at the root is along it at the nape — squared against the local
    /// tangent, what is left of it points out of the skull, and the card
    /// stands off the head like a fin. Measured on a tied-back head: every
    /// card a fin by the time it had turned ninety degrees, and the sheet
    /// showed a spiked crown where the comb turned fastest. A style whose
    /// clumps turn answers with the axis at THIS station; everything else
    /// leaves the default.
    fn across_at(&self, root: &Root, along: f32) -> Vec3 {
        let _ = along;
        self.across(root)
    }

    /// How this style's clumps want to be rooted over the region.
    ///
    /// **Asked of the style because only the style knows what a root IS to
    /// it.** To a brow or a beard a root is a point: the clump grows from
    /// where it sits, and a clump every so many square millimetres is what
    /// density means there. To a scalp card — which starts at the crown
    /// whatever its root and uses the root only to pick a MERIDIAN — a root
    /// is an azimuth, and scattering it by area puts the azimuths wherever the
    /// faces happen to fall (#316). Measured on a tied-back head of 28 cards:
    /// gaps of 46° and 39° on one side of the head, and a bald side on the
    /// sheet; and on a crop of 75, about seven gaps over 11° at the crown,
    /// which is the radial star of bare scalp at the whorl.
    fn seating(&self) -> Seating {
        Seating::Surface
    }

    /// How much of the record's colour this clump keeps a share of the way
    /// along it, as a factor on the sRGB shade the loft lerps from roots to
    /// tips.
    ///
    /// **Where a mass of flat cards gets an interior, and the default gives
    /// none** (#339). Two colours and a fade are what somebody picked; they
    /// cannot say that one lock sits a shade apart from the lock beside it, or
    /// that the part of a card lying under the cards that cross it is in their
    /// shadow and the part hanging free of them is not. Only the style knows
    /// which part of its card is which, so it is asked here. A style that says
    /// nothing is drawn in exactly the colours the record asked for, which is
    /// what every region but the scalp still is.
    fn shade_at(&self, root: &Root, along: f32) -> f32 {
        let _ = (root, along);
        1.0
    }

    /// A closed solid this style draws once beside its clumps, if it has one.
    ///
    /// **For the one place a style's clumps meet**, which no card can draw
    /// (#342): every lock of a tail is gathered to one knot, and a knot seen
    /// from anywhere is a lump, not the edges of the cards passing through it.
    /// Drawn in the roots' colour and counted with the region's own triangles,
    /// so the tier and every ledger pay for it as they pay for a card. The
    /// default is none, which is every style but a tied-back one.
    fn lump(&self) -> Option<Lump> {
        None
    }

    /// Whether the card keeps the way round its root faced, all along it, however
    /// far its face swings from its root's. Off by default, which turns each
    /// station to face the way the skin does; a card whose width is already
    /// continuous and whose face goes past a right angle, as a mane's does when
    /// it rises off a crest and falls back (#389), would be turned over at every
    /// such swing, each a bow-tie.
    fn keeps_its_way_round(&self) -> bool {
        false
    }

    /// Whether a card whose face turns past the skin's side part-way along
    /// it is seamed there, rather than flipped between two stations.
    ///
    /// **A card is turned to face out of the skin at every station** (see the
    /// loft), and a card whose face keeps turning - a ringlet's, which goes
    /// round with its coil - turns past the skin's side part-way along. Flipped
    /// between two stations, the quad joining them has its two edges crossed:
    /// a bow-tie, which on the sheet is a sheet of crumpled paper (#343).
    /// Seamed, the station is drawn twice, once each way round, and the quad
    /// between the two has no area. The default is no seam, which costs
    /// nothing and is right for every card that does not turn over.
    fn seamed(&self) -> bool {
        false
    }

    /// Whether the card's width turns fast enough that the sampler has to
    /// follow the turn as well as the spine.
    ///
    /// **The sampler earns stations by how far a spine strays from its chord,
    /// and a width that turns about a nearly straight spine earns none** (#344):
    /// a rope's strand still close to its axis turned a third of a circle across
    /// one segment and drew a bow-tie there. Asked, the loft also splits any
    /// segment across which [`Self::across_at`] turns more than a set angle. The
    /// default is no, which samples exactly as before.
    fn turns(&self) -> bool {
        false
    }

    /// How far a clump's drawn spine may stray from its curve, in metres.
    ///
    /// The default is a millimetre, under what the render resolves at the
    /// framing a head is judged at. A beast's fur answers by its body's size
    /// (#369): a horse's tail is judged at the framing a horse is, where a
    /// millimetre is a third of a pixel and a long hanging card spent thirty
    /// triangles drawing what eight would.
    fn flatness(&self) -> f32 {
        loft::FLATNESS
    }

    /// A closed sculpted solid this style draws once beside its clumps, if it
    /// has one.
    ///
    /// **The helmet family's foundation** (#345), and the one thing a flat card
    /// cannot be: a card is a tangent plane, so a layer of cards cannot lie
    /// under another layer of them (#339). A shell is lofted on the follicle
    /// envelope by [`crate::hair::shell`] and counted with the region's own
    /// triangles as a lump is, so the tier and every ledger pay for it. The
    /// default is none, which is every card style there is.
    fn shell(&self) -> Option<crate::hair::shell::Shell> {
        None
    }

    /// A sculpted solid over one FACIAL region this style draws, if it has one.
    ///
    /// **Not a [`Self::shell`]**, because a facial region is not a cap over a
    /// pole (#349): it is a patch walked as sections of the built body, which
    /// is why it is drawn with the whole [`Bed`] in hand rather than the regions
    /// alone. Counted with the region's own triangles and on the ledger's shell
    /// line, as a scalp shell is. The default is none, which is every style but
    /// the four sculpted facial ones.
    fn sculpt(&self) -> Option<crate::hair::shell::face::Sculpt> {
        None
    }

    /// This style keyed to one seated card, if it keys its cards at all:
    /// plumbing for [`Growth::grow`] (#532).
    ///
    /// **A card's own numbers come from its seat, not from its root's
    /// position.** A style that staggers its cards or deals them roles
    /// answers with a copy of itself that draws those from the seat - the
    /// region's key and the card's stratum or sector - so a change to the
    /// skin that moves a root by a hair does not re-draw the card. Asked
    /// directly, without a seat, such a style falls back to its root's
    /// position as before. The default is `None`: the style as it is, which
    /// is right for every style that draws nothing per card.
    #[doc(hidden)]
    fn seated(&self, seat: scatter::Seat) -> Option<Box<dyn Shape + '_>> {
        let _ = seat;
        None
    }

    /// This style fitted to the body it is grown on, if it reads the body at
    /// all: plumbing for [`Growth::grow`] (#543).
    ///
    /// **Asked once a region, with the whole [`Bed`] and the region's own
    /// seated roots in hand**, before any card is drawn: a style whose
    /// numbers have to answer to the body rather than to the head alone
    /// answers with a copy of itself sized to it - a long beard shortened on
    /// a body whose chest stands where its cards would end. The default is
    /// `None`: the style as it is, which is right for every style that reads
    /// nothing below the head.
    #[doc(hidden)]
    fn fitted(&self, bed: &Bed, roots: &[(Root, scatter::Seat)]) -> Option<Box<dyn Shape + '_>> {
        let _ = (bed, roots);
        None
    }

    /// How far a share `along` of the way the clump from `root` has left the
    /// skin, `0` to `1`: plumbing for the binding a head's cards take (#549).
    ///
    /// **A card is bound like the skin at its root and handed over to the
    /// head as it leaves the skin**, so a beard hangs rather than swinging
    /// rigidly with the jaw. The default is `along`, which is right for every
    /// clump that leaves the skin over its length. A card that lies on the
    /// skin all the way answers `0`, and stays bound like its root: one
    /// along the chin's border, on skin the jaw carries, opens with it rather
    /// than staying where the closed jaw was.
    #[doc(hidden)]
    fn left_skin(&self, root: &Root, along: f32) -> f32 {
        let _ = root;
        along
    }

    /// Whether the clump from `root` is laid along the jaw's skin, away from
    /// its root, and so bound vertex by vertex like the skin under it:
    /// plumbing for the binding a head's cards take (#549's critic).
    ///
    /// **A card that lies somewhere other than its root cannot take its
    /// root's binding.** The flanks' jaw row is placed along the jaw whatever
    /// its roots are (#549), so a jaw card bound like its root, a seat
    /// anywhere on the cheek, was bound like skin it does not lie on, and
    /// where it overlapped the chin's border row the two came apart as the
    /// jaw opened. Bound like the skin under each vertex, as the moustache
    /// is, it opens with the jaw it lies on. The default is `false`: the
    /// root's binding, handed over to the head as the clump leaves the skin
    /// ([`Self::left_skin`]).
    #[doc(hidden)]
    fn lies_on_skin(&self, root: &Root) -> bool {
        let _ = root;
        false
    }
}

/// A small closed solid a style asks for beside its clumps. See [`Shape::lump`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lump {
    /// Where its middle is, head-local.
    pub centre: Vec3,
    /// Its half-extents along the head's own axes, in metres.
    pub radii: Vec3,
    /// How much of the roots' colour it keeps.
    pub shade: f32,
}

/// How a region's roots are distributed over it. See [`Shape::seating`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seating {
    /// A root every so many square millimetres of the region's own surface.
    #[default]
    Surface,
    /// A root every so many degrees round the head, seated on the region
    /// wherever its mask is strongest in that sector.
    Meridians,
}

/// One region's hair, grown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grown {
    /// Which region it belongs to.
    pub follicle: Follicle,
    /// How many clumps were rooted.
    pub clumps: usize,
    /// What they cost, in triangles.
    pub tris: usize,
    /// How many of those triangles its shell spent, if it drew one.
    ///
    /// **Its own line in every ledger** (#345): a shell is most of what a
    /// helmet style costs, and a region's total cannot say whether its
    /// triangles went on the solid or on the cards that break its rim.
    pub shell: usize,
}

/// Every region's hair, in one mesh.
///
/// **One mesh for all five, because a draw call is a draw call.** The regions
/// differ in colour, and colour is per vertex here, so nothing about them needs
/// a material of its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Growth {
    /// The hair, in head-local space, ready to be parented to the head joint.
    pub mesh: PolyMesh,
    /// What each region contributed.
    pub grown: Vec<Grown>,
    /// The joint whose space the mesh is in, and which it binds to.
    ///
    /// Carried here rather than beside it, because a mesh in one joint's space
    /// and a joint index passed separately are two things a caller can get out
    /// of step — and the symptom is hair growing out of a shoulder.
    pub head: usize,
}

/// The head one crop of hair is grown on.
///
/// The three things every region needs and none of them owns: the built
/// surface roots are scattered over, the rig that says which part of it is a
/// head, and the regions themselves. Bundled because they travel together —
/// every caller holds all three and passes all three.
#[derive(Clone, Copy, Debug)]
pub struct Bed<'a> {
    /// The built body, whose faces the roots are scattered over.
    pub body: &'a PolyMesh,
    /// The rig it was built against.
    pub rig: &'a Rig,
    /// How that rig holds each of the body's own vertices.
    ///
    /// **Carried so that hair can be bound like the skin it grows out of**:
    /// a root takes the binding of the seat it landed on, and every
    /// vertex of its clump takes the root's. See [`scatter::Root::skin`].
    pub weights: &'a crate::rig::SkinWeights,
    /// Where each kind of hair may grow on it.
    pub follicles: &'a Follicles,
}

/// One region's worth of hair to grow, and what it should look like.
///
/// The record carries one of these per region. Split from [`Bed`] because a
/// head is grown five times, once per region, and only this half changes
/// between them.
///
/// Not `Debug`: a style is a trait object here, and requiring every style in
/// every catalogue to be printable to make one struct derivable is the tail
/// wagging the dog.
#[derive(Clone, Copy)]
pub struct Sowing<'a> {
    /// Which region to grow.
    pub follicle: Follicle,
    /// How many clumps to root in it.
    pub count: usize,
    /// What each clump becomes.
    pub shape: &'a dyn Shape,
    /// The colour at the roots, in sRGB.
    pub roots: Vec3,
    /// The colour at the tips, likewise.
    pub tips: Vec3,
}

/// What a whole head of hair may cost, in triangles.
///
/// **A hard ceiling, because a budget test alone cannot police the whole
/// catalogue.** A budget test wears one style at a time, and the styles are
/// not one cost. A tied-back tail is 42 triangles
/// a card against a crop's 15 and a ringlet is 65, because both spend their cost
/// on path and curvature rather than on count — so without this the dearest
/// legal record is
/// 32,448 triangles against a 30,000 target while every budget test passes. Two
/// and a half thousand over, on a corner nothing visits.
///
/// A ceiling is the right answer rather than smaller counts, and the difference
/// matters: every scalp style's count and width are tuned by render,
/// and cutting them to fit the corner would pay for one unreachable record
/// with every reachable one. A record that asks for maximum length AND maximum
/// thickness AND maximum density AND a tail is asking for more than the budget
/// holds, and the crate's answer to that has always been that the count is a
/// REQUEST. Everything under the corner is untouched, bit for bit.
///
/// Provenance: **derived** from the budget. The dearest body the sweep in
/// `tests/budget.rs` reaches costs 25,994 triangles without any hair on it, and
/// the WebGL2 target is 30,000, so this is what is left over with a little kept
/// back — and `the_hair_ceiling_is_what_the_budget_actually_leaves` re-measures
/// the leftover rather than trusting this docstring: a leftover-defined
/// ceiling taken on faith goes stale the moment the body's own cost moves.
///
/// **Raised from 3,200 under #116** (2026-08-18), which is that test doing the
/// job it was written for. Angle-weighted vertex normals carve a marginally
/// different surface, which puts different vertices in each refinement band, so
/// the dearest bald body fell from 26,670 to 25,994 and the leftover rose to
/// 4,006.
///
/// **The rise was evidenced rather than taken**, because a body that got
/// cheaper by losing detail would be a regression wearing a saving's clothes
/// and this constant would lock it in. What the sweep actually shows is the
/// SPREAD collapsing — seed 42 was the outlier at 10,512 faces against seed 1's
/// 10,159, and afterwards they are 10,075 and 10,153 — so a body that had been
/// refining against a tessellation artefact came back to the pack. Angle
/// weighting is invariant to how a quad is split and area weighting is not,
/// which is the mechanism. Judged by render on that same seed 42: the
/// difference is a diffuse shading shift brightest at the eye rims, nostrils,
/// lips and jawline, about a hundred pixels in a million past a channel delta
/// of 40, and no feature moved.
/// **And DOWN to 2,938 when the trunk was refined** (#285, 2026-08-19), which
/// is the same test doing the same job in the other direction — and it is the
/// largest single move this constant has made. `torso::refine_chest` gives the
/// front of the trunk two passes, and the dearest bald body in the sweep went
/// from 26,026 to 27,062, and the leftover is 2,938.
///
/// **This constant has a FLOOR as well as a definition, and finding it is what
/// decided the size of that refinement.** The leftover says what hair MAY have;
/// #209's `the_tier_bites_only_where_a_record_asks_for_more_than_the_budget_holds`
/// says what it MUST have, because nothing a re-roll can produce may ever be
/// trimmed — and the dearest re-rollable head costs about 2,750. Bisected
/// 2026-08-19: the tier test passes at 2,750 and fails at 2,278, reporting a
/// crop at density 1 on seed 0 that costs 2,732. So there were never more than
/// about 550 triangles here to spend, whatever the leftover said.
///
/// That is what refused `refine_chest` its second, tighter pass: with it in,
/// the leftover demands at most 2,278 and the floor demands at least 2,750, and
/// no number is both. One pass fits, with 188 triangles between this and the
/// floor.
///
/// **And DOWN again to 2,830 when that pass's band reached its proper floor**
/// (#292, 2026-08-19). The pass is still one; what moved is where it stops,
/// 0.05 → −0.10 of the waist-to-girdle span, which is the value #285 measured
/// and could not afford. The dearest bald body went 27,032 → 27,140 and the
/// leftover with it, 2,968 → 2,860. **80 triangles between this and the floor
/// now, where there were 188**, and that is the whole of the room left: the
/// second pass was retaken at #292 with its render in hand and declined again,
/// and anything the trunk wants next comes out of `TRIANGLE_TARGET` rather than
/// out of here.
///
/// The premise that made the whole question necessary was wrong for a while and
/// is worth recording: #283's research put the dearest hair-bearing body at
/// 27,624 and concluded there were ~2,350 triangles spare, where the real
/// binding corner is the PRODUCT of the dearest head and the greediest hair at
/// 29,078 — 922 free.
///
/// What the 11% buys is that a chest is a shape rather than a shelf, and what
/// it costs is borne ONLY at the corner this constant describes, because a
/// clump count is a REQUEST and everything under the corner is untouched bit
/// for bit; a record has to ask for maximum length AND thickness AND density
/// AND a tail to feel it, and the test above proves no re-roll does.
///
/// **Then the body got cheaper** (#310): `refine_chest` stopped refining
/// skin within a limb's own radius of its bone — the inner armpit and the
/// groin, which nothing carves — and the dearest bald body went 29,508 →
/// 28,438, leaving 3,562 against `TRIANGLE_TARGET`. The budget test's upper
/// rail fired, as it is meant to when room opens. This took the smallest
/// step that satisfies it, 2,830 → 2,850; the other ~700 triangles are the
/// owner's to spend at #307/#308, on the face, on the hair, or on nothing.
/// (#311 spent them on the swelled chest's own refinement pass; #312 made
/// that pass select by relief and gave most of them back, and the target
/// came down to meet it. This stays at 2,850.)
///
/// **RECONCILED AT THE RELEASE SLICE, 2,850 -> 3,300** (#351, 2026-09-16,
/// owner call on measurement). The hair overhaul (#338) relaxed nothing here,
/// per the #308 rule that a rail moves once at the end, and what it did to the
/// FLOOR is the reason this moved. Three things were re-measured rather than
/// quoted:
///
/// - **The floor had crept to 18 triangles under the constant.** A helmet's
///   shell is a fixed grid no tier can thin (#347), so the dearest head #209's
///   tier test grows is now a nape bun under the full beard set at 2,832 (seed
///   0, density 0, where a density cannot reach the shell).
/// - **The test's fixed face is not the dearest a re-roll makes.** Over 300
///   rolled seeds, a helmet on a seed's OWN rolled cut and beard reaches 3,276
///   (seed 102 as rolled, a bun) - and since #351 a tenth of re-rolls draw a
///   helmet. At 2,850 the tier would have thinned 108 of 6,300 such heads and
///   at 3,200 24 on two bodies; card styles on the same faces never pass
///   3,148. 3,300 clears the dearest measured by 24, and the tier test now
///   grows seed 102's own face beside its fixed one.
/// - **The leftover is 3,492** (dearest bald body 28,708 at seed 1 long broad,
///   unchanged since #347), so this is inside it and inside the upper rail's
///   four fifths. The dearest legal hair is 3,474 untiered (seed 29 long broad;
///   the 3,390 quoted since #347 was seed 42's, the head the test prints), and
///   the product corner under this ceiling is 31,962 against a 32,200 target.
///
/// **RE-MEASURED AT #353 and left at 3,300** (2026-11-06). That leftover was
/// taken over six seeds, and the dearest bodies a re-roll makes were none of
/// them: lean, thin, tall bodies whose top's collar fill climbed over the jaw
/// (fixed in `dress::garment::close`). The budget sweeps now pin those
/// composites' corners on twenty seeds, and against what they read with the
/// collar fixed the target rose to 33,500 by the owner's call: the dearest
/// bald body is 30,142 (seed 2 long broad, lean thin tall at frame 0), so the
/// leftover is **3,358** - this ceiling fits it by 58, and the floor under it
/// is still the 3,276 a helmet on seed 102's own face costs. The product
/// corner, the greediest legal hair on that body, is 33,440.
///
/// **RE-ARGUED AT #489 and left at 3,300** (2026-11-21). The product corner
/// was read off one fixed record, and that record was the dearest legal hair
/// on two bodies only: on the dearest one a crop at droop 0 asks 4,738
/// triangles of hair where it asked 3,304. This ceiling is why that never
/// moved the corner - the tier grows about this much of any head and no more,
/// a card head by rooting fewer clumps and a solid one by fitting whole (the
/// most of a head it cannot thin is 2,934 over the swept bodies) - so the
/// product is now argued as what it is: the dearest bald body plus this
/// constant, 30,126 + 3,300 = 33,426 (seed 2 long broad, lean thin tall at
/// frame 0, since generation 12's #486), against a leftover of 3,374. "About":
/// `tiered` stops after `TIER_PASSES` with no final clamp, and under CI's
/// libm that head's derived hair is tiered to 3,306, so the budget's product
/// test carries a slack of 33 on this constant (`TIER_SLACK`, #492). The
/// floor is what it was, 3,276: it is measured on rolled heads at their own
/// cut, which #489 does not touch.
///
/// **LEFT AT 3,300 at milestone #16, by the owner's call** (2026-11-22).
/// Round B took 9,002 triangles off the dearest bald body - 21,124 now, seed
/// 2 as rolled, lean thin tall at frame 0 - and the owner banked them rather
/// than give them to hair: the budget's target came down to 25,000 instead,
/// leaving 3,876, which this ceiling spends 85 percent of. The product is
/// 21,124 + 3,300 = 24,424.
///
/// **RAISED TO 3,340 during milestone #25's re-mesh** (#514, 2026-12-06), by
/// the owner's standing rule for a re-mesh: a limit hit mid-re-mesh is raised
/// with a note pointing at the de-densify pass (#525), which re-tightens it to
/// what the finished body measures. The floor moved, not the leftover: the
/// shelf `face::shape_submental` cuts under the chin turns the ramp from the
/// chin to the throat into a shelf and a corner, a longer surface for a beard
/// to root on. Re-measured over the same 300 rolled seeds, every catalogue
/// style on each seed's own face: the dearest is still a bun on seed 114, at
/// 3,312 with the shelf against 3,206 without it, the only face past 3,300,
/// and the next is seed 85 at 3,134. 3,340 clears it by 28, about the 24 the
/// old ceiling kept.
///
/// **Kept at 3,340 by the de-densify pass** (#525, 2026-12-08): the shelf it
/// rose for stays, and halving the back of the neck's tall cells moves seed
/// 114's bun by 8 triangles (3,274 to 3,266, read by
/// `examples/render --budget`).
pub const MAX_TRIANGLES: usize = 3_340;

/// How many times a head of hair is regrown to get under [`MAX_TRIANGLES`].
///
/// Scaling the counts by the ratio a measurement asks for lands close but not
/// exactly, because a card's cost is its own path and not the average — so one
/// pass can still come in over. Three is what the dearest corner in the
/// catalogue needs plus one; a fourth has never changed an answer.
const TIER_PASSES: usize = 3;

/// How far under the ceiling a tier aims.
///
/// A ratio computed from a measurement lands ON the ceiling if it lands
/// perfectly, and the pass after it has nothing to correct with. Aiming a couple
/// of percent low converges from below instead of oscillating on the line.
const TIER_AIM: f32 = 0.98;

/// Grows a whole head of hair, tiered to fit [`MAX_TRIANGLES`].
///
/// **The one place the five regions are grown**, shared by `Avatar::build` and
/// by `tests/budget.rs`, which costs a catalogue without building a body forty
/// times. Two copies of a loop whose
/// whole content is "one shared stream, in `Follicle::ALL` order" would be two
/// opinions about the one thing that has to match.
///
/// Every region is grown from one stream seeded from the record's own seed, so a
/// body grows the same hair every time it is built. If the result is over the
/// ceiling, a moustache first gives up the clumps its outline adds to its
/// style's count (see `tiered`), and then every region's count is scaled by
/// what the measurement asks for and the lot is regrown from a fresh stream -
/// regrown rather than trimmed, because dropping the last clumps of a scatter
/// takes the hair off whichever part of the head the stream happened to visit
/// last.
#[must_use]
pub fn grow_head(bed: &Bed, sowings: &[Sowing], seed: i64, ceiling: usize) -> Growth {
    tiered(bed, sowings, seed, ceiling, &mut Fits::default()).0
}

/// What each region's style answered when it was fitted to the body, held
/// for one build so that a region grown again from the very same roots is
/// not fitted again (#555).
///
/// **[`Shape::fitted`] can cost more than the whole of the rest of a
/// region's growth**: a long braid's chest fit lofts, binds and poses the
/// region's own cards at rest and talking, over a hundred milliseconds on a
/// body whose chest it shortens. And a build asks it of the same region
/// more than once: `tiered`'s moustache passes regrow every other region
/// from the roots it grew the first time, and [`grow_tiers`]' replay regrows
/// every region at the count the tier settled on.
///
/// **Held on everything the answer depends on, and asked again on any
/// difference.** A fit is a function of the style, the bed and the roots
/// alone. A region's roots depend only on the bed, its key and its count,
/// but they are compared whole rather than trusted to that: a held answer
/// is handed back only for the same style (by address) and the same roots
/// with the same seats, so it is the very answer asking again would give.
/// The holder is made by the call that grows one build's hair, on one bed,
/// and dropped when that call returns: nothing outlives it.
#[derive(Default)]
struct Fits<'a> {
    held: Vec<Fit<'a>>,
}

/// One region's fit, held: what was asked, and what came back.
struct Fit<'a> {
    style: &'a dyn Shape,
    roots: Vec<(Root, scatter::Seat)>,
    fitted: Option<Box<dyn Shape + 'a>>,
}

impl<'a> Fits<'a> {
    /// `style` fitted to `bed` for `roots`: the held answer if this exact
    /// question was asked before, or asked now and held.
    fn of(
        &mut self,
        bed: &Bed,
        style: &'a dyn Shape,
        roots: &[(Root, scatter::Seat)],
    ) -> &(dyn Shape + 'a) {
        let held = self
            .held
            .iter()
            .position(|fit| std::ptr::addr_eq(fit.style, style) && fit.roots == roots);
        let at = held.unwrap_or_else(|| {
            self.held.push(Fit {
                style,
                roots: roots.to_vec(),
                fitted: style.fitted(bed, roots),
            });
            self.held.len() - 1
        });
        let fit = &self.held[at];
        fit.fitted.as_deref().unwrap_or(fit.style)
    }
}

/// Grows a whole head of hair twice: the near tier exactly as [`grow_head`]
/// grows it, and a FAR tier in which each region `far` names is drawn by its
/// stand-in instead (#350).
///
/// **Every region `far` does not name is grown from the very roots the near
/// tier grew it from**, so its geometry is the near tier's to the bit - the
/// owner's decision that a far tier carries the facial cards unchanged. Each
/// region's roots are keyed by one number its scatter draws off one stream,
/// in region order (#532). So the stream is advanced over a stand-in's region
/// exactly as the near tier's scatter advanced it, and the stand-in is grown
/// aside from it, on a stream of its own: every region after it draws the
/// key it drew in the near tier.
///
/// **And a stand-in that would cost MORE triangles than the region it stands
/// for is not used** (#350, the owner's rule that a far tier is never dearer
/// than what it replaces): that region keeps its near cards, grown from the
/// same roots. A far scalp shell is a fixed grid and a short curl is cheaper
/// than it - measured, 310 to 356 triangles of cards against 468 of shell.
///
/// The far tier is not tiered again: its stand-ins are what a far tier is for
/// spending less on, and every other region is already at the count the near
/// tier was granted.
#[must_use]
pub fn grow_tiers(
    bed: &Bed,
    sowings: &[Sowing],
    far: &[Sowing],
    seed: i64,
    ceiling: usize,
) -> (Growth, Growth) {
    // One holder for the tier and the replay: the replay regrows each region
    // at the count the tier settled on, from the same roots (#555).
    let mut fits = Fits::default();
    let (near, counts) = tiered(bed, sowings, seed, ceiling, &mut fits);
    let mut stream = Pcg64Mcg::seed_from_u64(seed as u64);
    let mut growth = Growth::on(bed.follicles.head);
    for (sowing, &count) in sowings.iter().zip(&counts) {
        let near_tris = near
            .grown
            .iter()
            .find(|grown| grown.follicle == sowing.follicle)
            .map_or(0, |grown| grown.tris);
        let cheaper = far
            .iter()
            .find(|stand_in| stand_in.follicle == sowing.follicle)
            .filter(|stand_in| {
                let mut trial = Growth::on(growth.head);
                trial.grow(bed, stand_in, &mut Pcg64Mcg::seed_from_u64(seed as u64));
                trial.tris() <= near_tris
            });
        match cheaper {
            Some(stand_in) => {
                let _ = scatter::roots(
                    bed,
                    sowing.follicle,
                    sowing.shape.seating(),
                    count,
                    &mut stream,
                );
                growth.grow(bed, stand_in, &mut Pcg64Mcg::seed_from_u64(seed as u64));
            }
            None => growth.grow_fitted(
                bed,
                &Sowing { count, ..*sowing },
                &mut stream,
                Some(&mut fits),
            ),
        }
    }
    (near, growth)
}

/// [`grow_head`]'s loop, handing back every region's count the tier settled
/// on as well, so [`grow_tiers`] can replay it.
///
/// **A moustache's ends are given up first** (#475's second fixer). The
/// moustache's count is its style's times the outline's multiplier
/// (`moustache::Outline::spread_on`): the lip keeps its clumps and the ends
/// that run down beside the mouth are paid for on top. Paid for out of the
/// scalp's, brows' and chin's own hair by a tier that scales every region
/// alike, a wide handlebar under a long, dense scalp cost the scalp a fifth
/// of its clumps. So over the ceiling the moustache sheds its extra first,
/// down to its style's own count, and only then is every region scaled - from
/// the very counts a moustache with no extra would have asked for, so no
/// other region is thinner for the ends than it would be without them.
///
/// Every pass is grown through one [`Fits`] the caller holds, so a region
/// regrown from the roots it grew from before is not fitted again (#555).
fn tiered<'a>(
    bed: &Bed,
    sowings: &[Sowing<'a>],
    seed: i64,
    ceiling: usize,
    fits: &mut Fits<'a>,
) -> (Growth, Vec<usize>) {
    let mut counts: Vec<usize> = sowings.iter().map(|sowing| sowing.count).collect();
    let mut grown = sow(bed, sowings, seed, &counts, fits);
    let moustache = sowings
        .iter()
        .position(|sowing| sowing.follicle == Follicle::Moustache);
    if let Some(at) = moustache {
        // The style's own count, before the multiplier the sowing carries.
        let spread = bed.follicles.outline().spread.max(f32::EPSILON);
        let paid = (((counts[at] as f32) / spread).round() as usize).clamp(1, counts[at].max(1));
        for _ in 0..=TIER_PASSES {
            let tris = grown.tris();
            if tris <= ceiling || counts[at] <= paid {
                break;
            }
            let cards = grown
                .grown
                .iter()
                .find(|grown| grown.follicle == Follicle::Moustache)
                .map_or(0, |grown| grown.tris - grown.shell);
            let each = (cards as f32 / counts[at].max(1) as f32).max(1.0);
            let shed = ((tris - ceiling) as f32 / each / TIER_AIM).ceil() as usize;
            counts[at] = counts[at].saturating_sub(shed.max(1)).max(paid);
            grown = sow(bed, sowings, seed, &counts, fits);
        }
    }
    let asked = counts.clone();
    let mut share = 1.0;
    for _ in 0..TIER_PASSES {
        let tris = grown.tris();
        if tris <= ceiling || tris == 0 {
            break;
        }
        share *= (ceiling as f32 / tris as f32) * TIER_AIM;
        counts = asked.iter().map(|&count| counted(count, share)).collect();
        grown = sow(bed, sowings, seed, &counts, fits);
    }
    (grown, counts)
}

/// How many clumps a region asking for `count` roots once the tier has
/// granted `share`.
///
/// A region that grows keeps growing, however hard the tier bites: a ceiling
/// that can shave a region out of existence is a second way of saying `None`
/// that no reader of the record would see coming.
fn counted(count: usize, share: f32) -> usize {
    if count == 0 {
        0
    } else {
        ((count as f32) * share).round().max(1.0) as usize
    }
}

/// Grows every region once, each at its count in `counts`, fitted through
/// `fits`.
fn sow<'a>(
    bed: &Bed,
    sowings: &[Sowing<'a>],
    seed: i64,
    counts: &[usize],
    fits: &mut Fits<'a>,
) -> Growth {
    let mut stream = Pcg64Mcg::seed_from_u64(seed as u64);
    let mut growth = Growth::on(bed.follicles.head);
    for (sowing, &count) in sowings.iter().zip(counts) {
        growth.grow_fitted(bed, &Sowing { count, ..*sowing }, &mut stream, Some(fits));
    }
    growth
}

impl Growth {
    /// An empty head of hair, to be grown in one joint's space.
    #[must_use]
    pub fn on(head: usize) -> Self {
        Self {
            head,
            ..Self::default()
        }
    }

    /// What the whole head of hair costs, in triangles.
    #[must_use]
    pub fn tris(&self) -> usize {
        self.grown.iter().map(|grown| grown.tris).sum()
    }

    /// How many clumps it is made of.
    #[must_use]
    pub fn clumps(&self) -> usize {
        self.grown.iter().map(|grown| grown.clumps).sum()
    }

    /// Grows one region into this mesh.
    ///
    /// The mask decides where the clumps land and how densely, and the sowing's
    /// own shape decides what each becomes. `stream` is drawn from the record's
    /// own seed, so a body grows the same hair every time it is built.
    pub fn grow(&mut self, bed: &Bed, sowing: &Sowing, stream: &mut Pcg64Mcg) {
        self.grow_fitted(bed, sowing, stream, None);
    }

    /// [`Self::grow`], its fit taken from `fits` where one is held for the
    /// very same roots, and held there for the next pass if not (#555).
    fn grow_fitted<'a>(
        &mut self,
        bed: &Bed,
        sowing: &Sowing<'a>,
        stream: &mut Pcg64Mcg,
        fits: Option<&mut Fits<'a>>,
    ) {
        // The very roots `scatter::roots` seats, each with the seat its card
        // is keyed by (#532).
        let roots = scatter::seats(
            bed,
            sowing.follicle,
            sowing.shape.seating(),
            sowing.count,
            stream,
        );
        let before = self.mesh.face_count();
        let mut clumps = 0;
        // **A moustache lies along the skin and is bound as the skin under
        // it** (#475): its ends run down beside the mouth onto skin the jaw
        // carries, so a clump bound like its root and handed to the head would
        // hang where the closed mouth was when the jaw opens. Every other
        // region keeps the root's binding handed over to the head.
        let under = (sowing.follicle == Follicle::Moustache && !roots.is_empty())
            .then(|| SkinUnder::of(bed));
        let lookup = |at: Vec3| under.as_ref().map_or_else(Default::default, |u| u.at(at));
        let binding = match under {
            Some(_) => loft::Binding::Under(&lookup),
            None => loft::Binding::Over(self.head as u16),
        };
        // Sized to this body first, if the style answers to it (#543), and
        // keyed to each card's seat from that.
        let asked;
        let style = match fits {
            Some(fits) => fits.of(bed, sowing.shape, &roots),
            None => {
                asked = sowing.shape.fitted(bed, &roots);
                asked.as_deref().unwrap_or(sowing.shape)
            }
        };
        // The jaw's skin, gathered the first time a card asks to lie on it
        // (see [`Shape::lies_on_skin`]).
        let mut jaw: Option<SkinUnder> = None;
        for (root, seat) in &roots {
            let keyed = style.seated(*seat);
            let shape = keyed.as_deref().unwrap_or(style);
            let lies = shape.lies_on_skin(root);
            if lies && jaw.is_none() {
                jaw = Some(SkinUnder::along_jaw(bed));
            }
            let on_jaw = |at: Vec3| jaw.as_ref().map_or_else(Default::default, |u| u.at(at));
            let laid = loft::Binding::Under(&on_jaw);
            if loft::loft_bound(
                &mut self.mesh,
                root,
                shape,
                if lies { &laid } else { &binding },
                seat.lane(),
                sowing.roots,
                sowing.tips,
            ) > 0
            {
                clumps += 1;
            }
        }
        // **A shell is drawn wherever its region was asked for at all**, grown
        // clumps or none: the solid IS the hair and the cards only break its
        // edge, so a rim whose every card was declined is still a head of hair
        // (#345). Before the count below, so it is paid for as the cards are.
        let shell = match sowing.shape.shell() {
            // **However many cards it asked for, including none** (#346): a
            // slicked head grows no rim at all, and the count that would have
            // stood for "this region was asked for" is zero on the one style
            // whose edge is the solid's own. A shape that answers `shell` wants
            // one drawn.
            Some(shell) => super::shell::loft(
                &mut self.mesh,
                bed.follicles,
                &shell,
                self.head as u16,
                sowing.roots,
                sowing.tips,
            ),
            _ => 0,
        };
        // **And a sculpted FACIAL solid the same way** (#349): the solid is the
        // hair, drawn because the region was asked for, and on the same ledger
        // line. After the shell so a scalp region's bytes are what they were.
        let shell = shell
            + match sowing.shape.sculpt() {
                Some(sculpt) => super::shell::face::loft(
                    &mut self.mesh,
                    bed,
                    &sculpt,
                    sowing.roots,
                    sowing.tips,
                ),
                None => 0,
            };
        // **A style's lump is drawn wherever its region drew any hair at all**,
        // cards or a shell, and before the count below so it is paid for as
        // they are.
        //
        // Gated on the CARDS alone this was #346's bug over again: a region
        // asking for no clumps never reached the engine, and a slicked head
        // drew no shell (#346, found because a lever changed nothing). A bun is
        // a shell plus a sphere whose rim may grow no cards on a head that
        // seats none, and gated on clumps it would draw no bun (#347). A shape
        // that ANSWERS `lump` wants one drawn - the same sentence `shell` above
        // is drawn by - and the gate is only there so a region with no hair in
        // it at all has no lone knot floating behind the head.
        //
        // Drawn after the shell so `shell` is known here, which is also why
        // every style that existed before is byte-identical under it: no style
        // has both a lump and a shell until this one, so nothing reorders.
        if (clumps > 0 || shell > 0)
            && let Some(lump) = sowing.shape.lump()
        {
            loft::lump(&mut self.mesh, &lump, self.head as u16, sowing.roots);
        }
        // Counted from the mesh rather than predicted from the stations,
        // because the two have disagreed before: a sweep drops a degenerate
        // ring silently, and an accounting that trusts its own arithmetic
        // reports hair that is not there.
        let tris: usize = (before..self.mesh.face_count())
            .map(|face| self.mesh.faces[face].len().saturating_sub(2))
            .sum();
        if clumps > 0 || shell > 0 {
            self.grown.push(Grown {
                follicle: sowing.follicle,
                clumps,
                tris,
                shell,
            });
        }
    }
}

/// The body's skin round a moustache, to bind its clumps by (#475).
///
/// The triangles of the head's own surface inside the moustache's outline
/// and a margin round it, head-local, with the vertices each was cut from: a
/// station takes the binding of the skin nearest it, **blended across the
/// nearest triangle by where on it the nearest point falls** (#475's fixer).
///
/// Bound to the one nearest VERTEX, as this first was, a station took that
/// vertex's weights whole, and two stations of one card a millimetre apart
/// could take two vertices whose hold by the jaw differed by a fifth: beside
/// the mouth the jaw's hold fades across the skin, and the jaw carries the
/// skin there 30 mm and more, so as it opened the card tore - a 0.5 mm edge
/// stretched to 11 mm on a wide chevron, whisker segments dragged down the
/// cheek. Blended over the triangle, the binding is as continuous as the
/// skin's own, and the card stretches no more than the skin under it does.
///
/// A few thousand triangles on a refined face and a grid over them, about
/// 200 KB, held for one region's growth and dropped after it.
pub(in crate::hair) struct SkinUnder<'a> {
    /// Each triangle: its corners, head-local, and the body's vertices there.
    triangles: Vec<([Vec3; 3], [u32; 3])>,
    /// Which triangles reach into each cell of a grid [`UNDER_CELL`] on a
    /// side, by index.
    cells: std::collections::HashMap<[i32; 3], Vec<u32>>,
    weights: &'a crate::rig::SkinWeights,
}

/// How far round the moustache's outline its binding skin is gathered, in
/// metres: past the farthest a clump stands off the skin or runs past the
/// patch.
const UNDER_MARGIN: f32 = 0.012;

/// How many points of the jawline [`SkinUnder::along_jaw`] reads for how
/// high and low the jaw runs, from the angle (facing `0`) to the menton.
const JAW_SAMPLES: usize = 20;

/// The side of one cell of [`SkinUnder`]'s grid, in metres.
///
/// About the size of the refined face's own triangles, so a cell holds a
/// handful and the three cells round a station's own each way hold the skin
/// nearest it: a station stands a few millimetres off the skin at most.
const UNDER_CELL: f32 = 0.004;

impl<'a> SkinUnder<'a> {
    pub(in crate::hair) fn of(bed: &Bed<'a>) -> Self {
        let outline = bed.follicles.outline();
        let reach = outline.lip.half * 1.6 + UNDER_MARGIN;
        let (low, high) = (
            outline.bottom - UNDER_MARGIN,
            outline.lip.nostrils + UNDER_MARGIN,
        );
        let held = |local: Vec3| {
            local.z > 0.0 && local.x.abs() <= reach && local.y >= low && local.y <= high
        };
        Self::within(bed, held)
    }

    /// The skin along the jaw, from either angle round the chin: what a card
    /// laid along the jaw (`Shape::lies_on_skin`) is bound to (#549's
    /// critic). From [`UNDER_MARGIN`] under the lowest point of the jawline
    /// to the same over its highest, in front of the ears.
    pub(in crate::hair) fn along_jaw(bed: &Bed<'a>) -> Self {
        let follicles = bed.follicles;
        let (low, high) = (0..=JAW_SAMPLES).fold((f32::MAX, f32::MIN), |(low, high), step| {
            let line = follicles.jawline(step as f32 / JAW_SAMPLES as f32);
            (low.min(line), high.max(line))
        });
        let (low, high) = (low - UNDER_MARGIN, high + UNDER_MARGIN);
        Self::within(bed, |local: Vec3| {
            local.z > -UNDER_MARGIN && local.y >= low && local.y <= high
        })
    }

    /// The skin of every face of the body with a corner `held`, head-local.
    fn within(bed: &Bed<'a>, held: impl Fn(Vec3) -> bool) -> Self {
        let origin = bed.follicles.origin();
        let body = bed.body;
        let mut triangles = Vec::new();
        for corners in &body.faces {
            if corners.len() < 3
                || !corners
                    .iter()
                    .any(|corner| held(body.positions[*corner as usize] - origin))
            {
                continue;
            }
            for fan in 1..corners.len() - 1 {
                let vertices = [corners[0], corners[fan], corners[fan + 1]];
                triangles.push((
                    vertices.map(|vertex| body.positions[vertex as usize] - origin),
                    vertices,
                ));
            }
        }
        let mut cells: std::collections::HashMap<[i32; 3], Vec<u32>> =
            std::collections::HashMap::new();
        for (index, (corners, _)) in triangles.iter().enumerate() {
            let (least, most) = corners.iter().fold(
                (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
                |(lo, hi), at| (lo.min(*at), hi.max(*at)),
            );
            let (least, most) = (cell_of(least), cell_of(most));
            for x in least[0]..=most[0] {
                for y in least[1]..=most[1] {
                    for z in least[2]..=most[2] {
                        cells.entry([x, y, z]).or_default().push(index as u32);
                    }
                }
            }
        }
        Self {
            triangles,
            cells,
            weights: bed.weights,
        }
    }

    /// How the skin nearest a head-local point is bound: its three corners'
    /// bindings, mixed by where on the nearest triangle the nearest point
    /// falls.
    pub(in crate::hair) fn at(&self, at: Vec3) -> crate::mesh::VertexSkin {
        let nearest = |index: u32| {
            let (corners, _) = &self.triangles[index as usize];
            let on =
                crate::dress::garment::nearest_on_triangle(at, corners[0], corners[1], corners[2]);
            (on.distance_squared(at), index, on)
        };
        let home = cell_of(at);
        let mut best: Option<(f32, u32, Vec3)> = None;
        // The cells round the station's own, ring by ring; past two rings, or
        // with nothing found that near, every triangle.
        for ring in 1..=2i32 {
            for x in -ring..=ring {
                for y in -ring..=ring {
                    for z in -ring..=ring {
                        let Some(held) = self.cells.get(&[home[0] + x, home[1] + y, home[2] + z])
                        else {
                            continue;
                        };
                        for &index in held {
                            let found = nearest(index);
                            if best.is_none_or(|best| found.0 < best.0) {
                                best = Some(found);
                            }
                        }
                    }
                }
            }
            let within = ring as f32 * UNDER_CELL;
            if best.is_some_and(|(distance, _, _)| distance <= within * within) {
                break;
            }
            best = None;
        }
        let best = best.or_else(|| {
            (0..self.triangles.len() as u32)
                .map(nearest)
                .min_by(|one, two| one.0.total_cmp(&two.0))
        });
        let Some((_, index, on)) = best else {
            return Default::default();
        };
        let (corners, vertices) = &self.triangles[index as usize];
        let shares = barycentric(on, corners);
        mixed(
            vertices.map(|vertex| &self.weights.vertices[vertex as usize]),
            shares,
        )
    }
}

/// The cell of [`SkinUnder`]'s grid a head-local point falls in.
fn cell_of(at: Vec3) -> [i32; 3] {
    (at / UNDER_CELL).floor().to_array().map(|part| part as i32)
}

/// Where a point on a triangle falls, as its three corners' shares.
///
/// The point is on the triangle (the nearest point to a station), so the
/// shares are each in `0..=1`; a triangle with no area answers its first
/// corner.
pub(in crate::hair) fn barycentric(on: Vec3, [a, b, c]: &[Vec3; 3]) -> [f32; 3] {
    let (ab, ac, ap) = (*b - *a, *c - *a, on - *a);
    let (d00, d01, d11) = (ab.dot(ab), ab.dot(ac), ac.dot(ac));
    let (d20, d21) = (ap.dot(ab), ap.dot(ac));
    let det = d00 * d11 - d01 * d01;
    if det <= f32::EPSILON * d00.max(d11).max(f32::MIN_POSITIVE) {
        return [1.0, 0.0, 0.0];
    }
    let v = ((d11 * d20 - d01 * d21) / det).clamp(0.0, 1.0);
    let w = ((d00 * d21 - d01 * d20) / det).clamp(0.0, 1.0 - v);
    [1.0 - v - w, v, w]
}

/// Three bindings mixed by `shares`: each joint's weight in each, summed, and
/// the strongest a vertex may carry kept, summing to one.
fn mixed(skins: [&crate::mesh::VertexSkin; 3], shares: [f32; 3]) -> crate::mesh::VertexSkin {
    let mut held = [(0u16, 0.0f32); 3 * crate::rig::skin::MAX_INFLUENCES];
    let mut count = 0usize;
    for (skin, share) in skins.into_iter().zip(shares) {
        for influence in skin.iter().filter(|influence| influence.weight > 0.0) {
            let weight = influence.weight * share;
            match held[..count]
                .iter_mut()
                .find(|(joint, _)| *joint == influence.joint)
            {
                Some((_, sum)) => *sum += weight,
                None => {
                    held[count] = (influence.joint, weight);
                    count += 1;
                }
            }
        }
    }
    let held = &mut held[..count];
    held.sort_by(|one, two| two.1.total_cmp(&one.1).then(one.0.cmp(&two.0)));
    let kept = &held[..count.min(crate::rig::skin::MAX_INFLUENCES)];
    let total: f32 = kept.iter().map(|(_, weight)| weight).sum();
    let mut skin = crate::mesh::VertexSkin::default();
    if total <= f32::EPSILON {
        return skin;
    }
    for (slot, (joint, weight)) in kept.iter().enumerate() {
        skin[slot] = crate::rig::Influence {
            joint: *joint,
            weight: weight / total,
        };
    }
    skin
}

/// How far a clump stands its root off the skin, in metres.
///
/// Hair grows out of skin, so a clump lying exactly on the surface is partly
/// buried in it — which reads as hair sunk into the scalp wherever the surface
/// curves away.
///
/// **Sized by the SAMPLER, not by the geometry.** A card
/// is a polyline of chords, and a chord may sag [`loft`]'s own flatness tolerance
/// below the curve it stands for: a whole millimetre. At half of that the cards
/// crossing the crown dip under the scalp between their stations and the
/// contact sheet shows a bare star-shaped hole at the whorl — the one part of a
/// head no other card covers.
///
/// Provenance: **derived** from the loft's flatness tolerance, which is what a
/// chord can sag.
pub const LIFT: f32 = 0.0015;

/// A clump that lies along the surface and falls away from it.
///
/// **The reference implementation of [`Shape`], and a real one rather than a
/// stub**: it is what a short crop, a brow and a stubbled chin all are, and the
/// region catalogues are this with their own curves.
///
/// **It leaves at a shallow angle to the skin, and it has to.**
/// Straight out along the normal is what a hair follicle looks
/// like in a diagram and what a hedgehog looks like in a render: on a head,
/// every normal is radial, so a thousand clumps drawn that way are a thousand
/// spines. A lock follows the skull down to the hairline before falling free,
/// and [`Self::lie`] is that sentence as a parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fall {
    /// How long a clump is at full mask weight, in metres.
    pub length: f32,
    /// How wide one is at the root, in metres.
    pub width: f32,
    /// What share of that is left at the tip.
    pub taper: f32,
    /// How far the clump bends toward the ground over its length, `0` straight
    /// out and `1` hanging.
    pub droop: f32,
    /// How much the clump lies along the skin where it leaves it, `0` standing
    /// straight out and `1` flat against the surface.
    ///
    /// The direction it lies in is downhill: the ground, projected onto the
    /// skin's own tangent plane. That is what combs a scalp from the crown
    /// outward, a brow from its root along the ridge, and a beard down the jaw,
    /// without any of the three needing to know where it is.
    pub lie: f32,
}

impl Default for Fall {
    fn default() -> Self {
        Self {
            length: 0.02,
            width: 0.006,
            taper: 0.35,
            droop: 0.5,
            // Mostly lying down: hair leaves skin at a shallow angle, and the
            // render is unambiguous about what the alternative looks like.
            lie: 0.85,
        }
    }
}

impl Shape for Fall {
    fn length(&self, root: &Root) -> f32 {
        // Shorter where the mask is weaker, which is what makes a hairline
        // thin out rather than stop. Square-rooted so the edge keeps some
        // length rather than collapsing to nothing over the last tenth.
        self.length * root.weight.clamp(0.0, 1.0).sqrt()
    }

    fn at(&self, root: &Root, along: f32) -> Vec3 {
        let length = self.length(root);
        // Downhill along the skin: the ground with the surface's own component
        // taken out of it. On the crown, where the skin faces the sky and there
        // is no downhill, it falls back to the normal — which is the one place
        // standing straight out is right.
        let down = Vec3::NEG_Y;
        let flow = (down - root.out * down.dot(root.out)).normalize_or(root.out);
        let leaves = root
            .out
            .lerp(flow, self.lie.clamp(0.0, 1.0))
            .normalize_or(root.out);
        // Then increasingly toward the ground: the bend is quadratic in the
        // distance travelled, which is what a hanging thing does and what a
        // linear blend of two directions does not.
        let fall = down * (self.droop * along * along);
        let heading = (leaves + fall).normalize_or(leaves);
        root.at + root.out * LIFT + heading * (length * along)
    }

    fn width(&self, root: &Root) -> (f32, f32) {
        let thin = root.weight.clamp(0.0, 1.0).sqrt();
        let base = self.width * 0.5 * thin;
        (base, base * self.taper.clamp(0.0, 1.0))
    }
}

/// Everything a head needs before any of this can be asked of it.
///
/// A convenience for callers that hold an [`crate::Avatar`]'s parts: the body
/// mesh and rig are what [`Growth::grow`] wants, and the head's own zone is what
/// says whether there is anything to grow on.
#[must_use]
pub fn has_head(rig: &Rig) -> bool {
    !rig.in_zone(Zone::Head).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::{Canon, Skull};
    use crate::hair::follicle::FollicleParams;
    use crate::{Archetype, Avatar, AvatarRecord};
    use rand::SeedableRng;

    /// A built body and its regions, owned so a [`Bed`] can borrow them.
    struct Grounds {
        body: PolyMesh,
        rig: Rig,
        weights: crate::rig::SkinWeights,
        follicles: Follicles,
    }

    impl Grounds {
        fn bed(&self) -> Bed<'_> {
            Bed {
                body: &self.body,
                rig: &self.rig,
                weights: &self.weights,
                follicles: &self.follicles,
            }
        }
    }

    fn bed(seed: i64) -> Grounds {
        let mut record = AvatarRecord::new("Clumps", Archetype::default());
        record.reroll(seed);
        let avatar = Avatar::build(&record).expect("a biped builds");
        let skull = Skull::measure(&avatar.parts.body, &avatar.rig).expect("a head measures");
        let canon = Canon::measure(&avatar.rig, &skull, &record.eyes);
        let follicles = Follicles::of(&avatar.rig, &skull, &canon, &FollicleParams::default());
        Grounds {
            body: avatar.parts.body.clone(),
            rig: avatar.rig.clone(),
            weights: avatar.parts.weights.clone(),
            follicles,
        }
    }

    fn stream() -> Pcg64Mcg {
        Pcg64Mcg::seed_from_u64(7)
    }

    /// How far either side of a root the surface is probed, in metres.
    ///
    /// Comfortably outside the sliver where a containment test on a flat face
    /// is ambiguous, and well inside the thinnest part of a head.
    const PROBE: f32 = 0.001;

    #[test]
    fn every_root_lands_on_the_surface_it_was_scattered_over() {
        // The whole reason roots are scattered over faces rather than over a
        // profile: a point inside a face is ON the head, so the floating hair
        // and sunken hair this crate has shipped twice cannot happen by
        // construction. Measured as the distance from each root to the nearest
        // point of the body, which for a point in a face is zero up to the
        // tolerance of the search.
        let bed = bed(0);
        let mut stream = stream();
        for follicle in Follicle::ALL {
            let roots = scatter::scatter(
                &bed.body,
                &bed.rig,
                &bed.weights,
                &bed.follicles,
                follicle,
                40,
                &mut stream,
            );
            assert!(
                !roots.is_empty(),
                "the {} region scattered no roots at all",
                follicle.name()
            );
            for root in &roots {
                let at = root.at + bed.follicles.origin();
                // **Asserted as sitting ON the boundary with its normal facing
                // out**, which is the property that matters and the one a
                // distance cannot state. The first cut of this measured how far
                // a root was from the nearest VERTEX and bounded it at 25 mm —
                // which is a fact about the vault's face size (they run past
                // 28 mm at the crown) and not about the root, and it failed on
                // a root that was exactly where it should be. Straddling the
                // surface catches sunken hair, floating hair and an inverted
                // normal all at once, and needs no tolerance picked by hand.
                let out = at + root.out * PROBE;
                let inn = at - root.out * PROBE;
                assert!(
                    !bed.body.contains(out) && bed.body.contains(inn),
                    "a {} root at {at:?} does not straddle the surface: a millimetre out is \
                     {} the body and a millimetre in is {} it",
                    follicle.name(),
                    if bed.body.contains(out) {
                        "inside"
                    } else {
                        "outside"
                    },
                    if bed.body.contains(inn) {
                        "inside"
                    } else {
                        "outside"
                    },
                );
                assert!(
                    (root.out.length() - 1.0).abs() < 1e-3,
                    "a {} root's normal is not unit length",
                    follicle.name()
                );
                assert!(
                    root.weight > 0.0,
                    "a {} root landed where its own mask is zero",
                    follicle.name()
                );
            }
        }
    }

    #[test]
    fn every_card_faces_out_of_the_skin_it_grew_on() {
        // **A card lit from behind is a black card, and three of the five
        // regions were** (#206). [`Shape::across`] names an AXIS, and an axis
        // has two directions; the one a style happens to write decides which way
        // the card's face points, and the scalp, the brows and the moustache
        // each wrote the one that points into the head. Measured before it was
        // fixed: 100% of every one of those three regions' vertices, on a
        // two-sided rasteriser that drew them anyway — which is why hair the
        // record said was brown rendered as black slabs, and why a brow read as
        // a dark dash however it was tuned.
        //
        // Asserted per REGION rather than over the whole head, because the
        // failure is per style and an average over five regions hides three of
        // them. And per clump against its own root's normal rather than against
        // any outward proxy, so a lock hanging past the head — where "outward"
        // means nothing — is still measured against the skin it grew from.
        let grounds = bed(0);
        let mut record = AvatarRecord::new("Facing", Archetype::default());
        record.hair.moustache.style = crate::hair::MoustacheStyle::Chevron;
        record.hair.chin.style = crate::hair::ChinStyle::Full;
        record.hair.flanks.style = crate::hair::FlankStyle::FullConnect { reach: 0.5 };
        for follicle in Follicle::ALL {
            let Some(sown) = record.hair.sowing(follicle, &grounds.follicles) else {
                panic!("{} grew nothing to face anywhere", follicle.name());
            };
            let roots = scatter::scatter(
                &grounds.body,
                &grounds.rig,
                &grounds.weights,
                &grounds.follicles,
                follicle,
                sown.clumps,
                &mut stream(),
            );
            let (mut total, mut away, mut vertices) = (0.0f32, 0usize, 0usize);
            for root in &roots {
                let mut one = PolyMesh::new();
                if loft::loft(
                    &mut one,
                    root,
                    sown.shape.as_ref(),
                    Some(grounds.follicles.head as u16),
                    Vec3::ONE,
                    Vec3::ONE,
                ) == 0
                {
                    continue;
                }
                // **The card's FACE, which is the pair's mean** (#316): each
                // edge's normal is bevelled outward about the spine so a flat
                // card shades as a round lock, and an edge alone is fifty
                // degrees off the face by design. Which way the card faces is
                // what this test is about, and that is what the two edges
                // agree on.
                for pair in one.normals.as_chunks::<2>().0 {
                    let facing = (pair[0] + pair[1]).normalize_or(Vec3::ZERO).dot(root.out);
                    total += facing;
                    away += usize::from(facing < 0.0);
                    vertices += 1;
                }
            }
            assert!(vertices > 0, "{} lofted no cards at all", follicle.name());
            let mean = total / vertices as f32;
            let share = away as f32 / vertices as f32;
            assert!(
                mean > 0.0 && share < 0.05,
                "{}'s cards face {mean:+.2} against the skin they grew on, {:.0}% of them turned \
                 away from it",
                follicle.name(),
                share * 100.0
            );
        }
    }

    #[test]
    fn density_follows_the_mask_rather_than_the_mesh() {
        // `refine_face` splits the front of the face ten times and leaves the
        // vault at base subdivision. Scattering per vertex — the obvious way —
        // would put hundreds of scalp roots around the hairline where the face
        // begins and a handful on the whole crown. Asserted as the spread of
        // roots over the region's own height band: the top half of the scalp
        // must carry a real share of them.
        let bed = bed(0);
        let mut stream = stream();
        let roots = scatter::scatter(
            &bed.body,
            &bed.rig,
            &bed.weights,
            &bed.follicles,
            Follicle::Scalp,
            400,
            &mut stream,
        );
        let (low, high) = roots.iter().fold((f32::MAX, f32::MIN), |span, root| {
            (span.0.min(root.at.y), span.1.max(root.at.y))
        });
        let middle = (low + high) * 0.5;
        let above = roots.iter().filter(|root| root.at.y > middle).count();
        let share = above as f32 / roots.len() as f32;
        assert!(
            share > 0.20,
            "only {:.0}% of scalp roots landed in the top half of the scalp's own band, which \
             is a scatter following the refinement schedule rather than the surface",
            share * 100.0
        );
    }

    #[test]
    fn the_same_seed_grows_the_same_hair() {
        // A record has to reproduce its body exactly, and hair is the loudest
        // part of one. Two scatters from equal streams must agree vertex for
        // vertex — not approximately, since the record's whole promise is that
        // a body is a function of its seed.
        let bed = bed(3);
        let grow = || {
            let mut growth = Growth::default();
            let mut stream = stream();
            growth.grow(
                &bed.bed(),
                &Sowing {
                    follicle: Follicle::Scalp,
                    count: 50,
                    shape: &Fall::default(),
                    roots: Vec3::new(0.2, 0.1, 0.05),
                    tips: Vec3::new(0.6, 0.4, 0.2),
                },
                &mut stream,
            );
            growth
        };
        let (one, two) = (grow(), grow());
        assert_eq!(
            one.mesh.positions, two.mesh.positions,
            "the same seed grew two different heads of hair"
        );
        assert_eq!(one.tris(), two.tris(), "and they cost different amounts");
    }

    /// A style that counts how often it is fitted, and is otherwise the
    /// style it wraps (#555).
    struct Counted<'a> {
        inner: &'a dyn Shape,
        asked: &'a std::cell::Cell<usize>,
    }

    impl Shape for Counted<'_> {
        fn length(&self, root: &Root) -> f32 {
            self.inner.length(root)
        }
        fn at(&self, root: &Root, along: f32) -> Vec3 {
            self.inner.at(root, along)
        }
        fn width(&self, root: &Root) -> (f32, f32) {
            self.inner.width(root)
        }
        fn width_at(&self, root: &Root, along: f32) -> f32 {
            self.inner.width_at(root, along)
        }
        fn across(&self, root: &Root) -> Vec3 {
            self.inner.across(root)
        }
        fn across_at(&self, root: &Root, along: f32) -> Vec3 {
            self.inner.across_at(root, along)
        }
        fn seating(&self) -> Seating {
            self.inner.seating()
        }
        fn shade_at(&self, root: &Root, along: f32) -> f32 {
            self.inner.shade_at(root, along)
        }
        fn lump(&self) -> Option<Lump> {
            self.inner.lump()
        }
        fn keeps_its_way_round(&self) -> bool {
            self.inner.keeps_its_way_round()
        }
        fn seamed(&self) -> bool {
            self.inner.seamed()
        }
        fn turns(&self) -> bool {
            self.inner.turns()
        }
        fn flatness(&self) -> f32 {
            self.inner.flatness()
        }
        fn shell(&self) -> Option<crate::hair::shell::Shell> {
            self.inner.shell()
        }
        fn sculpt(&self) -> Option<crate::hair::shell::face::Sculpt> {
            self.inner.sculpt()
        }
        fn seated(&self, seat: scatter::Seat) -> Option<Box<dyn Shape + '_>> {
            self.inner.seated(seat)
        }
        fn fitted(
            &self,
            bed: &Bed,
            roots: &[(Root, scatter::Seat)],
        ) -> Option<Box<dyn Shape + '_>> {
            self.asked.set(self.asked.get() + 1);
            self.inner.fitted(bed, roots)
        }
        fn left_skin(&self, root: &Root, along: f32) -> f32 {
            self.inner.left_skin(root, along)
        }
        fn lies_on_skin(&self, root: &Root) -> bool {
            self.inner.lies_on_skin(root)
        }
    }

    #[test]
    fn a_build_fits_a_region_once_for_the_same_roots_and_grows_the_same_bytes() {
        // **#555.** A long braid's chest fit lofts, binds and poses the
        // region's own cards before any is drawn, and a build asked it of
        // the same roots twice: once in the tier and again in `grow_tiers`'
        // replay, which regrows every region at the count the tier settled
        // on. Held for the build, it is asked once - and what is grown is
        // the very bytes an unheld grow draws, at rest under the ceiling and
        // through tier passes that change the count.
        //
        // Rolled seed 9, whose chest stops the cut's full braid: the fit
        // shortens it, so the answer held is a fitted style, not `None`.
        let grounds = bed(9);
        let bed = grounds.bed();
        let hair = crate::hair::HairRecord {
            chin: crate::hair::Tress {
                style: crate::hair::ChinStyle::Braided { twist: 0.6 },
                cut: crate::hair::Cut {
                    length: 1.0,
                    droop: 1.0,
                    density: 1.0,
                    thickness: 1.0,
                },
                ..Default::default()
            },
            ..crate::hair::HairRecord::bald()
        };
        let sown = hair
            .sowing(Follicle::Chin, &grounds.follicles)
            .expect("a braid sows");
        let asked = std::cell::Cell::new(0usize);
        let counted = Counted {
            inner: sown.shape.as_ref(),
            asked: &asked,
        };
        let sowing = Sowing {
            follicle: Follicle::Chin,
            count: sown.clumps,
            shape: &counted,
            roots: Vec3::from_array(sown.roots),
            tips: Vec3::from_array(sown.tips),
        };
        // What an unheld grow draws: the one region, from the record's
        // stream, fitted afresh.
        let plain = |count: usize| {
            let mut growth = Growth::on(bed.follicles.head);
            growth.grow(
                &bed,
                &Sowing { count, ..sowing },
                &mut Pcg64Mcg::seed_from_u64(7),
            );
            growth
        };
        let unheld = plain(sown.clumps);
        asked.set(0);
        let (near, far) = grow_tiers(&bed, &[sowing], &[], 7, usize::MAX);
        assert_eq!(
            asked.get(),
            1,
            "a build with a far tier fitted the braid {} times for the same roots",
            asked.get()
        );
        assert!(
            near == unheld && far == unheld,
            "a held fit grew different bytes from an unheld one"
        );
        // And the braid is fitted here, so the bytes compared are a fitted
        // braid's.
        let roots = scatter::seats(
            &bed,
            Follicle::Chin,
            sowing.shape.seating(),
            sown.clumps,
            &mut Pcg64Mcg::seed_from_u64(7),
        );
        assert!(
            sown.shape.fitted(&bed, &roots).is_some(),
            "seed 9's chest no longer stops the braid: this compares an unfitted one"
        );
        // Through tier passes, each at a count of its own: the ceiling at
        // half of what the braid asks for.
        let ceiling = unheld.tris() / 2;
        let (tiered, counts) = tiered(&bed, &[sowing], 7, ceiling, &mut Fits::default());
        assert!(
            counts[0] < sown.clumps,
            "a ceiling of {ceiling} triangles did not tier the braid"
        );
        assert!(
            tiered == plain(counts[0]),
            "a held fit grew different bytes from an unheld one through the tier"
        );
    }

    #[test]
    fn a_hair_s_breadth_of_skin_does_not_re_draw_the_cards() {
        // **#532.** A card's stagger, its role and its strand-mask lane were
        // hashed from the exact bits of its root's position, and every seat
        // was drawn from one stream whose draws a rejection more or less
        // anywhere before it shifted, so any change to the skin re-drew
        // every card: a guard read on one record reported which build drew
        // the luckiest layout. Here the whole body is moved a micrometre
        // against its rig - a change nothing should care about - and every
        // card of every keyed style must come back where it was: the same
        // cards, cut from the same lanes, and within a quarter of a
        // millimetre of where they were. Before, the tied
        // tail's risers, the bob's fringe tips and the beard's jaw row all
        // re-drew, millimetres apart.
        let grounds = bed(0);
        let mut hair = crate::hair::HairRecord::default();
        hair.scalp.style = crate::hair::ScalpStyle::TiedBack { tail: 0.8 };
        hair.brows.style = crate::hair::BrowStyle::Thick;
        hair.moustache.style = crate::hair::MoustacheStyle::Handlebar { sweep: 0.9 };
        hair.chin.style = crate::hair::ChinStyle::Braided { twist: 0.5 };
        hair.flanks.style = crate::hair::FlankStyle::FullConnect { reach: 0.7 };
        let grow = |body: &PolyMesh, hair: &crate::hair::HairRecord| {
            let sown: Vec<_> = Follicle::ALL
                .iter()
                .filter_map(|follicle| {
                    Some((*follicle, hair.sowing(*follicle, &grounds.follicles)?))
                })
                .collect();
            let sowings: Vec<Sowing> = sown
                .iter()
                .map(|(follicle, sown)| Sowing {
                    follicle: *follicle,
                    count: sown.clumps,
                    shape: sown.shape.as_ref(),
                    roots: Vec3::from_array(sown.roots),
                    tips: Vec3::from_array(sown.tips),
                })
                .collect();
            let bed = Bed {
                body,
                ..grounds.bed()
            };
            grow_head(&bed, &sowings, 7, MAX_TRIANGLES)
        };
        let mut moved = grounds.body.clone();
        for at in &mut moved.positions {
            *at += Vec3::new(1e-6, -1e-6, 1e-6);
        }
        for scalp in [
            crate::hair::ScalpStyle::TiedBack { tail: 0.8 },
            crate::hair::ScalpStyle::Bob { fringe: 0.8 },
        ] {
            hair.scalp.style = scalp;
            let (before, after) = (grow(&grounds.body, &hair), grow(&moved, &hair));
            let clumps = |growth: &Growth| -> Vec<(Follicle, usize)> {
                growth
                    .grown
                    .iter()
                    .map(|grown| (grown.follicle, grown.clumps))
                    .collect()
            };
            assert_eq!(
                clumps(&before),
                clumps(&after),
                "{scalp:?}: the skin moved a micrometre and the hair grew other cards"
            );
            // Card by card, each matched to the card rooted nearest it, then
            // read at its tip and by its lane: the sampler may spend a
            // station more or less on a curve that moved a micrometre, and a
            // seat on the very edge of its region may land or be dropped,
            // which moves the cards after it in the mesh but re-draws none.
            // Measured on this body: 4 of 225 cards rooted more than 0.05 mm
            // from where they were (a surface seat whose stratum's face
            // changed: a seat by area still shifts where the mask's own
            // claim on a face moves), and the furthest tip of the rest 0.17
            // mm. Before #532: every card's numbers re-drawn.
            let mid =
                |mesh: &PolyMesh, at: usize| (mesh.positions[at] + mesh.positions[at + 1]) * 0.5;
            let (one, two) = (cards(&before.mesh), cards(&after.mesh));
            let (mut unmatched, mut worst, mut lanes) = (0usize, 0.0f32, 0usize);
            for a in &one {
                let root = mid(&before.mesh, a.start);
                let Some(b) = two
                    .iter()
                    .filter(|b| mid(&after.mesh, b.start).distance(root) < 5e-5)
                    .min_by(|x, y| {
                        mid(&after.mesh, x.start)
                            .distance(root)
                            .total_cmp(&mid(&after.mesh, y.start).distance(root))
                    })
                else {
                    unmatched += 1;
                    continue;
                };
                worst =
                    worst.max(mid(&before.mesh, a.end - 2).distance(mid(&after.mesh, b.end - 2)));
                if (before.mesh.uvs[a.start].x - after.mesh.uvs[b.start].x).abs() > 1e-5 {
                    lanes += 1;
                }
            }
            println!(
                "{scalp:?}: {} cards, {unmatched} unmatched, the furthest tip moved {:.3} mm, \
                 {lanes} changed lane",
                one.len(),
                worst * 1000.0
            );
            assert!(
                unmatched * 50 <= one.len(),
                "{scalp:?}: the skin moved a micrometre and {unmatched} of {} cards were rooted \
                 elsewhere",
                one.len()
            );
            assert!(
                worst < 2.5e-4,
                "{scalp:?}: the skin moved a micrometre and a card's tip moved {:.2} mm",
                worst * 1000.0
            );
            assert_eq!(
                lanes, 0,
                "{scalp:?}: the skin moved a micrometre and {lanes} cards changed lane"
            );
        }
    }

    /// Each card's run of vertices, as `tests/hair.rs` splits them: quads
    /// `[s, s+1, s+3, s+2]` with `s` stepping by two, anything else passed
    /// over.
    fn cards(mesh: &PolyMesh) -> Vec<std::ops::Range<usize>> {
        let mut cards = Vec::new();
        let mut start: Option<u32> = None;
        let mut last = 0u32;
        for face in &mesh.faces {
            let card = face.len() == 4
                && face[1] == face[0] + 1
                && face[2] == face[0] + 3
                && face[3] == face[0] + 2;
            if !card {
                continue;
            }
            match start {
                None => start = Some(face[0]),
                Some(_) if face[0] == last + 2 => {}
                Some(begun) => {
                    cards.push(begun as usize..(last + 4) as usize);
                    start = Some(face[0]);
                }
            }
            last = face[0];
        }
        if let Some(begun) = start {
            cards.push(begun as usize..(last + 4) as usize);
        }
        cards
    }

    #[test]
    fn the_gradient_runs_from_the_roots_colour_to_the_tips() {
        // The owner's two-colour model, asserted where it is cheapest to break:
        // one vertex colour per station, lerped by travel. A gradient that ran
        // by height instead would reverse on any style that curls back up, and
        // nothing else in the pipeline would notice.
        let bed = bed(0);
        let mut growth = Growth::default();
        let mut stream = stream();
        let (roots_colour, tips_colour) = (Vec3::new(0.1, 0.05, 0.02), Vec3::new(0.9, 0.8, 0.5));
        growth.grow(
            &bed.bed(),
            &Sowing {
                follicle: Follicle::Scalp,
                count: 30,
                shape: &Fall::default(),
                roots: roots_colour,
                tips: tips_colour,
            },
            &mut stream,
        );
        assert_eq!(
            growth.mesh.colours.len(),
            growth.mesh.positions.len(),
            "every vertex of the hair needs a colour, or the renderer reads past the end"
        );
        let near = growth
            .mesh
            .colours
            .iter()
            .filter(|colour| colour.distance(roots_colour) < 1e-3)
            .count();
        let far = growth
            .mesh
            .colours
            .iter()
            .filter(|colour| colour.distance(tips_colour) < 1e-3)
            .count();
        assert!(
            near > 0 && far > 0,
            "the gradient reaches neither end: {near} vertices at the roots' colour and {far} \
             at the tips'"
        );
        // And nothing outside the two, which is what a lerp promises.
        for colour in &growth.mesh.colours {
            let along = (*colour - roots_colour).dot(tips_colour - roots_colour)
                / (tips_colour - roots_colour).length_squared();
            assert!(
                (-0.01..=1.01).contains(&along),
                "a hair vertex is coloured outside the two the record asked for"
            );
        }
    }

    #[test]
    fn a_clump_is_sampled_by_how_much_it_bends() {
        // The cost model, as a guard rather than a docstring. #40's lesson was
        // that a fixed station count is wrong; #201's is that sampling by
        // TRAVEL is still wrong, because it spends the same on a straight lock
        // as on a curled one — measured, 87,168 triangles against 25,998 for
        // geometry within a millimetre of identical.
        //
        // So the contract is: at one length, a straight clump is cheap and a
        // bent one pays for its bend. Asserted the way round that matters,
        // since the failure this replaces was cost scaling with the wrong
        // thing entirely.
        let bed = bed(0);
        let cost = |droop: f32| -> (usize, usize) {
            let mut growth = Growth::default();
            let mut stream = stream();
            growth.grow(
                &bed.bed(),
                &Sowing {
                    follicle: Follicle::Scalp,
                    count: 20,
                    shape: &Fall {
                        length: 0.08,
                        droop,
                        ..Fall::default()
                    },
                    roots: Vec3::ZERO,
                    tips: Vec3::ONE,
                },
                &mut stream,
            );
            (growth.tris(), growth.clumps())
        };
        let ((straight, clumps), (bent, _)) = (cost(0.0), cost(1.4));
        assert!(
            bent > straight,
            "a clump that bends cost {bent} triangles against a straight one\'s {straight}, so \
             curvature is not what is being paid for"
        );
        // And a straight one is at the floor, whatever its length: the fewest
        // stations allowed, and nothing spent subdividing a line.
        //
        // **The floor is a CARD, which is two triangles a segment and no caps**
        // (owner call, #204). It was a swept tube closed at both ends — a
        // three-station three-sided clump being fourteen triangles rather than
        // twelve, measured when a predicted 240 came to 280 — and a card of the
        // same three stations is four. That is the whole reason a scalp can afford
        // to walk a skull.
        let floor = clumps * (LEAST - 1) * 2;
        assert!(
            straight <= floor,
            "{clumps} straight clumps cost {straight} triangles against a floor of {floor}, so \
             they are being subdivided for a curve they do not have"
        );
    }

    #[test]
    fn a_section_asked_for_per_station_costs_what_a_tapered_one_does() {
        // The contract of [`Shape::section_at`] (#205): a style may be a leaf
        // rather than a wedge, and it pays nothing for it. Asserted as the
        // triangle count against the same style with the default two-ended
        // taper — the same clumps, the same stations, the same cost — and as the
        // meshes differing, since a profile that changed nothing would pass the
        // first half on its own.
        //
        // A leaf is what makes a row of overlapping clumps read as one mass: a
        // wedge ends in a blunt face at the root and the eye finds every one of
        // them.
        struct Leaf(Fall);

        impl Shape for Leaf {
            fn length(&self, root: &Root) -> f32 {
                self.0.length(root)
            }
            fn at(&self, root: &Root, along: f32) -> Vec3 {
                self.0.at(root, along)
            }
            fn width(&self, root: &Root) -> (f32, f32) {
                self.0.width(root)
            }
            fn width_at(&self, root: &Root, along: f32) -> f32 {
                let (base, _) = self.width(root);
                // Thin at both ends, fullest in the middle.
                base * (0.3 + 0.7 * (1.0 - (along * 2.0 - 1.0).abs()))
            }
        }

        let bed = bed(0);
        let grow = |shape: &dyn Shape| {
            let mut growth = Growth::default();
            let mut stream = stream();
            growth.grow(
                &bed.bed(),
                &Sowing {
                    follicle: Follicle::Brows,
                    count: 30,
                    shape,
                    roots: Vec3::ZERO,
                    tips: Vec3::ONE,
                },
                &mut stream,
            );
            growth
        };
        let (wedge, leaf) = (grow(&Fall::default()), grow(&Leaf(Fall::default())));
        assert_eq!(
            wedge.tris(),
            leaf.tris(),
            "a section asked for per station changed what the clump cost"
        );
        assert_eq!(
            wedge.mesh.positions.len(),
            leaf.mesh.positions.len(),
            "and it changed how many vertices there are"
        );
        assert_ne!(
            wedge.mesh.positions, leaf.mesh.positions,
            "the leaf profile drew the same geometry as the wedge, so nothing was asked of it"
        );
        // And the default really is the wedge: widest at the root, narrowest at
        // the tip, which is what every style that does not override this gets.
        let root = Root {
            at: Vec3::new(0.0, 0.0, 0.1),
            out: Vec3::Z,
            weight: 1.0,
            skin: Default::default(),
        };
        let fall = Fall::default();
        let (base, tip) = fall.width(&root);
        assert!((fall.width_at(&root, 0.0) - base).abs() < 1e-6);
        assert!((fall.width_at(&root, 1.0) - tip).abs() < 1e-6);
        assert!(fall.width_at(&root, 0.5) < base && fall.width_at(&root, 0.5) > tip);
    }

    #[test]
    fn a_style_may_not_lay_its_width_along_its_own_spine() {
        // What [`Shape::across`] is for, guarded at the engine rather than in one
        // style: a ribbon whose wide axis is parallel to its spine has no width,
        // and `prim::sweep_outline` does not complain — it substitutes an
        // arbitrary frame, and the clump turns edge-on. A style that names such
        // an axis must still get a ribbon.
        struct Parallel;

        impl Shape for Parallel {
            fn length(&self, _root: &Root) -> f32 {
                0.02
            }
            fn at(&self, root: &Root, along: f32) -> Vec3 {
                root.at + Vec3::X * (0.02 * along)
            }
            fn width(&self, _root: &Root) -> (f32, f32) {
                (0.002, 0.001)
            }
            fn across(&self, _root: &Root) -> Vec3 {
                // Straight along the spine, which is the one thing forbidden.
                Vec3::X
            }
        }

        let bed = bed(0);
        let mut growth = Growth::default();
        let mut stream = stream();
        growth.grow(
            &bed.bed(),
            &Sowing {
                follicle: Follicle::Brows,
                count: 12,
                shape: &Parallel,
                roots: Vec3::ZERO,
                tips: Vec3::ONE,
            },
            &mut stream,
        );
        assert!(
            growth.clumps() > 0,
            "no clump survived a degenerate wide axis"
        );
        // Measured as the clumps having real volume: a collapsed frame draws a
        // sliver, and the widest span across the spine is what says so.
        let (lo, hi) = growth
            .mesh
            .positions
            .iter()
            .fold((f32::MAX, f32::MIN), |span, at| {
                (span.0.min(at.y), span.1.max(at.y))
            });
        assert!(
            hi - lo > 0.001,
            "the clumps are {:.3} mm tall, so the ribbon collapsed edge-on",
            (hi - lo) * 1000.0
        );
    }

    #[test]
    fn what_it_costs_is_counted_from_the_mesh() {
        // An accounting that predicts its own answer reports hair that is not
        // there. Asserted against the mesh's own faces, which is the only thing
        // a renderer will actually draw.
        let bed = bed(0);
        let mut growth = Growth::default();
        let mut stream = stream();
        for follicle in Follicle::ALL {
            growth.grow(
                &bed.bed(),
                &Sowing {
                    follicle,
                    count: 25,
                    shape: &Fall::default(),
                    roots: Vec3::ZERO,
                    tips: Vec3::ONE,
                },
                &mut stream,
            );
        }
        let drawn: usize = (0..growth.mesh.face_count())
            .map(|face| growth.mesh.faces[face].len().saturating_sub(2))
            .sum();
        assert_eq!(
            growth.tris(),
            drawn,
            "the accounting and the mesh disagree about what was grown"
        );
        assert_eq!(
            growth.grown.len(),
            Follicle::ALL.len(),
            "not every region grew: {:?}",
            growth
                .grown
                .iter()
                .map(|grown| grown.follicle.name())
                .collect::<Vec<_>>()
        );
    }
    #[test]
    fn a_moustache_s_ends_are_given_up_before_any_other_region_is_thinned() {
        // **The tier thinned the whole head for a wide moustache's ends**
        // (#475's second fixer). A grown moustache's count is its style's
        // times the outline's multiplier, which pays for the ends that run
        // down beside the mouth on top of the lip (`moustache::Outline::
        // spread_on`); scaling every region alike, a tier over the ceiling
        // took those ends out of the scalp, the brows and the chin. So under
        // a dense, long scalp, a full chin and full flanks - a head the tier
        // bites on - a horseshoe handlebar and the same head with the
        // moustache at its style's own count grow the same scalp and brows,
        // clump for clump, and the moustache keeps at least its style's count.
        //
        // Measured: on the default face 63 scalp and 37 brow clumps both ways,
        // the moustache 107 clumps against its style's 78, the head 3,282
        // triangles tiered against 3,586 asked for. Before, the tier took the
        // scalp to 54 clumps and the brows to 30 (3,834 triangles asked).
        use crate::hair::{
            ChinStyle, Cut, FlankStyle, HairRecord, MoustacheStyle, ScalpStyle, Tress,
        };
        let full = Cut {
            length: 1.0,
            droop: 1.0,
            density: 1.0,
            thickness: 1.0,
        };
        let mut record = AvatarRecord::new("Tiered", Archetype::default());
        record.sanitize();
        let avatar = Avatar::build_for_shape(&record).expect("a biped builds");
        let skull = Skull::measure(&avatar.parts.body, &avatar.rig).expect("a head measures");
        let canon = Canon::measure(&avatar.rig, &skull, &record.eyes);
        let mut hair = HairRecord::bald();
        hair.regions.moustache.width = 1.0;
        hair.scalp = Tress {
            style: ScalpStyle::Long { weight: 0.5 },
            cut: full,
            ..Default::default()
        };
        hair.brows = record.hair.brows;
        hair.brows.cut = full;
        hair.chin = Tress {
            style: ChinStyle::Full,
            cut: full,
            ..Default::default()
        };
        hair.flanks = Tress {
            style: FlankStyle::FullConnect { reach: 1.0 },
            cut: full,
            ..Default::default()
        };
        hair.moustache = Tress {
            style: MoustacheStyle::Handlebar { sweep: 0.6 },
            cut: full,
            ..Default::default()
        };
        let follicles = Follicles::of(&avatar.rig, &skull, &canon, &hair.regions);
        let bed = Bed {
            body: &avatar.parts.body,
            rig: &avatar.rig,
            weights: &avatar.parts.weights,
            follicles: &follicles,
        };
        let sown: Vec<_> = Follicle::ALL
            .into_iter()
            .filter_map(|follicle| {
                hair.sowing(follicle, &follicles)
                    .map(|sown| (follicle, sown))
            })
            .collect();
        let spread = follicles.outline().spread;
        let style_count =
            |sown: &crate::hair::style::Sown| ((sown.clumps as f32) / spread).round() as usize;
        let sowings = |paid: bool| -> Vec<Sowing> {
            sown.iter()
                .map(|(follicle, sown)| Sowing {
                    follicle: *follicle,
                    count: if paid && *follicle == Follicle::Moustache {
                        style_count(sown)
                    } else {
                        sown.clumps
                    },
                    shape: sown.shape.as_ref(),
                    roots: Vec3::from_array(sown.roots),
                    tips: Vec3::from_array(sown.tips),
                })
                .collect()
        };
        let asked = grow_head(&bed, &sowings(false), record.seed, usize::MAX);
        let tiered = grow_head(&bed, &sowings(false), record.seed, MAX_TRIANGLES);
        let plain = grow_head(&bed, &sowings(true), record.seed, MAX_TRIANGLES);
        let clumps = |growth: &Growth, follicle: Follicle| {
            growth
                .grown
                .iter()
                .find(|grown| grown.follicle == follicle)
                .map_or(0, |grown| grown.clumps)
        };
        let paid = sown
            .iter()
            .find(|(follicle, _)| *follicle == Follicle::Moustache)
            .map_or(0, |(_, sown)| style_count(sown));
        println!(
            "asked {} triangles, tiered {}: scalp {} / {}, brows {} / {}, moustache {} of its \
             style's {paid}",
            asked.tris(),
            tiered.tris(),
            clumps(&tiered, Follicle::Scalp),
            clumps(&plain, Follicle::Scalp),
            clumps(&tiered, Follicle::Brows),
            clumps(&plain, Follicle::Brows),
            clumps(&tiered, Follicle::Moustache),
        );
        assert!(
            asked.tris() > MAX_TRIANGLES && spread > 1.5,
            "this head no longer asks for more than the ceiling ({} triangles, a multiplier of \
             {spread:.2}): it tests nothing",
            asked.tris()
        );
        for follicle in [Follicle::Scalp, Follicle::Brows] {
            assert_eq!(
                clumps(&tiered, follicle),
                clumps(&plain, follicle),
                "the tier thinned the {follicle:?} for a moustache's ends"
            );
        }
        assert!(
            clumps(&tiered, Follicle::Moustache) >= paid,
            "the tier took the moustache under its style's own count"
        );
    }
}
