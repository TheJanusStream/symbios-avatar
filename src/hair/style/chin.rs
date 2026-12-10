//! The chin's own catalogue.
//!
//! # The one region whose hair leaves the head
//!
//! A brow lies on a ridge, a moustache runs along a lip, a scalp lock walks a
//! skull. A beard does none of those: it grows on a patch the size of a thumb
//! and then hangs off the bottom of the face into the air, and everything hard
//! about it is what happens after it leaves.
//!
//! Two things follow, and both are constructions rather than corrections.
//!
//! **It hangs from the MENTON, wherever it grew.** A clump is pulled toward the
//! line under the chin's own tip as it falls — see
//! [`Pad::hangs_from`](super::super::follicle::chin::Pad::hangs_from) — so a
//! hair rooted well back on the submental plane moves FORWARD as it descends
//! rather than straight down into the throat. That is what a beard does, and it
//! is also the throat clearance: there is no separate check keeping hair off the
//! neck, because there is no way for it to get there.
//!
//! **It moves with the JAW.** Hair binds like the skin it grows out of now
//!, and the skin of a chin is held by the mandible — so a beard opens
//! with the mouth. It used to bind rigidly to the head joint with everything
//! else: measured at twenty-five degrees of jaw, the chin's own skin moves
//! 44.7 mm and the hair on it moved zero, which is a beard hanging in the air
//! where the closed mouth used to be.
//!
//! # The three styles
//!
//! [`ChinStyle::Goatee`] is the patch alone, rounded or pointed by its own axis.
//! [`ChinStyle::Full`] carries on down the submental band and hangs. And
//! [`ChinStyle::Braided`] gathers the whole hang into one rope and turns it,
//! which is the style that proves a twist can be a record axis at all.
//!
//! [`ChinStyle::Sculpted`] is a fourth that grows no clump: a closed mass over
//! the patch hanging from the menton to its length, drawn by the helmet
//! family's facial walk (`hair::shell::face`, #349). Its hang is not handed over
//! to the head as a clump's is - measured posed, every way of doing that sheared
//! the solid - so it moves with the mandible, and its underside slopes up to the
//! back of the patch so nothing swings into the throat.

use glam::{Mat4, Vec3};
use serde::{Deserialize, Serialize};

use super::super::clump::loft::{Binding, loft_bound};
use super::super::clump::scatter::{Seat, Sequence};
use super::super::clump::{Bed, LIFT, Root, Shape};
use super::super::follicle::{Follicle, Follicles, chin::Pad};
use super::super::shell::face::{Sculpt, Sculpted};
use super::{Cut, SCULPTED_PAINT, Style, clumps_for};
use crate::anim::Pose;
use crate::mesh::PolyMesh;
use crate::plan::scaled;

/// The base styles of the chin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", rename_all = "snake_case")]
pub enum ChinStyle {
    /// Nothing is grown here: the chin is painted, or shaved.
    #[default]
    None,
    /// Hair on the chin's own pad and barely past it.
    Goatee {
        /// How the hang ends, `0` a rounded tuft and `1` drawn to a point.
        #[serde(with = "crate::plan::scaled")]
        point: f32,
    },
    /// The pad and the plane under it, hanging clear of the jaw.
    Full,
    /// The whole hang gathered into one turning rope.
    Braided {
        /// How tightly the rope turns, `0` a loose rope and `1` a hard twist.
        #[serde(with = "crate::plan::scaled")]
        twist: f32,
    },
    /// A closed sculpted mass over the patch, hanging from the menton (#349):
    /// the helmet family's low-poly beard.
    Sculpted {
        /// How far the mass hangs, `0` a short boxed beard and `1` a long spade.
        #[serde(with = "crate::plan::scaled")]
        length: f32,
    },
}

impl ChinStyle {
    /// Every name this build writes, in declaration order.
    ///
    /// **What a reader checks a name against before it trusts one** (#351). A
    /// record from a newer build can name a style this one has never heard
    /// of, and [`crate::hair::HairRecord`] reads such a name as `none` and
    /// keeps it for the rewrite rather than refusing the whole avatar.
    /// `tests/lexicon.rs` holds this list to the lexicon's knownValues.
    pub const NAMES: &'static [&'static str] = &["none", "goatee", "full", "braided", "sculpted"];
}

/// How far a clump hangs past its root at full length, in metres.
///
/// One entry per style, in the order the enum declares them.
///
/// **In metres rather than in the patch's own share, and the chin is the one
/// region where that is right.** Every other length in this milestone is a
/// share of something measured, because a brow's streak means nothing except
/// against the brow. A beard's hang is against the CHEST — a hand's breadth of
/// beard is a hand's breadth on any head — and the patch it grew from has no
/// opinion about how far down a rope reaches.
///
/// Provenance: **tuned by render**, against the anatomy each is named
/// for: a goatee stops on the jaw, a full beard reaches the throat's own hollow,
/// a braid hangs past it.
const REACH: [f32; 3] = [0.030, 0.075, 0.130];

/// How wide one is at the root at the coarsest cut, in metres.
///
/// Coarser than a moustache's, a beard being the coarsest hair on a face, and
/// the braid coarsest of all because its whole mass is a few ropes rather than
/// many hairs.
///
/// Provenance: **tuned by render**.
const WIDTH: [f32; 3] = [0.0115, 0.0135, 0.0155];

/// What share of that is left at the tip.
///
/// Provenance: **tuned by render**.
const TAPER: [f32; 3] = [0.26, 0.22, 0.55];

/// How much wider a full beard's clumps are than [`WIDTH`] says.
///
/// **A full beard at its old width was a fringe of separate blades** (#344):
/// a clump hangs free below the menton, where a card's width costs nothing, and
/// the strand mask cuts whatever end it has into points. Costed against the
/// chin before it was rendered: a card is a tangent plane, so its edges stand
/// off a curve of radius `R` by `w^2 / 2R`, and the part of a clump still on the
/// chin is under half its width (see [`ENDS`]) - at this factor about 8 mm a
/// side on a chin whose front is some 40 mm round, under a millimetre off, inside
/// the [`STAND`] it already keeps.
///
/// Provenance: **tuned by render** (#344).
const WIDEN: f32 = 1.6;

/// What share of a full beard's width is left at its tip, where [`TAPER`]'s
/// own entry says a fifth.
///
/// Provenance: **tuned by render** (#344), with the strand mask cutting the end.
const FULL_TAPER: f32 = 0.45;

/// How much of the way to the hanging line a clump is drawn over its own fall.
///
/// **The throat clearance and the beard's own silhouette are the same number.**
/// A clump pulled toward the line under the menton is a clump moving away from
/// the neck, so a beard that comes to a point below the chin cannot reach the
/// throat — and one that did not converge would hang straight off the submental
/// plane and into it.
///
/// The braid takes nearly all of it, being one rope; the goatee takes less,
/// being a tuft that keeps the pad's own width.
///
/// Provenance: **derived** from the clearance, **tuned by render**.
const GATHER: [f32; 3] = [0.0, 0.0, 0.75];

/// How far the clump bends toward the ground over its length.
///
/// `0` is straight out along the skin and `1` is hanging. A beard hangs, and the
/// record's own droop moves it either side of this.
///
/// Provenance: **tuned by render**.
const DROOP: [f32; 3] = [0.85, 1.05, 1.20];

/// How much a clump lies along the skin where it leaves it.
///
/// Carried from [`Fall::lie`](super::super::clump::Fall::lie), whose render
/// settled it: hair leaves skin at a shallow angle, and the alternative is a
/// hedgehog.
///
/// Provenance: **carried**.
const LIE: f32 = 0.85;

/// How many clumps each style asks for at full density, as a share of the shared
/// count.
///
/// **The braid asks for a third, and that is the style rather than a saving**:
/// a braid is a few heavy ropes, and drawing it with a full beard's worth of
/// clumps would be drawing a full beard that happens to turn. It is also what
/// pays for the stations a turning clump costs.
///
/// Provenance: **derived** from what each style is, **sized by the budget**
///.
const CROWD: [f32; 3] = [1.0, 1.0, 0.34];

/// How far a rope turns about the hanging line over a metre of fall, in radians.
///
/// **A rope and not a corkscrew, and the budget is what decided that**, exactly
/// as it decided the scalp's ringlet. Cost here is curvature: the sampler
/// holds a drawn spine within a millimetre of its curve, so a turn of `k` radians
/// a metre at a radius `r` needs a station every `sqrt(8 x 0.001 / (k² r))`
/// metres. At this rate and the eight millimetres a braid's clumps sit out from
/// its axis, that is a station every 13 mm — six over a braid's whole hang, which
/// is affordable. Twice the rate would be four times the stations.
///
/// Provenance: **derived** from the sampler's own tolerance, **tuned by render**.
const TWIST: [f32; 2] = [6.0, 16.0];

/// Whether a braid is a rope of three strands wound round one axis.
///
/// **A braid was one flat ribbon per clump, knotted on itself** (#344): each
/// clump converged three quarters of the way to the hanging line and turned
/// about it whole, so the hang was a few ribbons crossing and turning edge-on.
/// A rope gathers every clump onto the line, deals it to one of three strands a
/// third of a turn apart, and winds the strands round the line, each card lying
/// on the rope's own surface.
///
/// Provenance: **the owner's brief** for #344.
const ROPE: bool = true;

/// How far a strand's middle sits off the rope's axis, in metres.
///
/// **What a rope's stations cost is decided here and not by how fast it
/// winds.** The sampler holds a drawn spine within a millimetre of its curve,
/// and a helix of radius `r` earns a station every `sqrt(8 x 0.001 x r)` of its
/// own arc turn - about eighty degrees of winding a station at four
/// millimetres, whatever the rate.
///
/// Provenance: **derived** from the sampler's tolerance, **tuned by render**
/// (#344).
const ROPE_RADIUS: f32 = 0.006;

/// How fast the strands wind round the axis over a metre of fall, in radians,
/// at each end of the braid's own axis.
///
/// Provenance: **tuned by render** (#344).
const ROPE_TURN: [f32; 2] = [30.0, 70.0];

/// How wide a strand is once it is on the rope, half-width in metres, before
/// the cut's own coarseness.
///
/// A third of the rope's girth and a little over, so the three overlap.
///
/// Provenance: **derived** from [`ROPE_RADIUS`], **tuned by render** (#344).
const ROPE_WIDTH: f32 = 0.006;

/// The salt lane a clump's strand is drawn from.
///
/// Provenance: **derived**: any lane no other draw in this file uses.
const STRAND_SALT: u32 = 7;

/// How much shorter the outer clumps are than the middle at a `point` of one.
///
/// What turns a rounded tuft into a pointed one: the outline is the length
/// profile across the patch, and a beard drawn to a point is one whose edges
/// stop short while its middle carries on.
///
/// Provenance: **tuned by render**.
const POINT: f32 = 0.55;

/// How far a clump stands off the chin once it has left it, in metres.
///
/// Four millimetres, which is what clears the chin's own forward bulge for a
/// straight card crossing it, and is also about how far a beard stands off a
/// face. See [`Beard::at`].
///
/// Provenance: **derived** from the chord across the chin, measured.
const STAND: f32 = 0.004;

/// Over what share of a clump that standoff is taken up.
///
/// Early: the clump is against the skin at its root and clear of it by the time
/// it is crossing anything.
///
/// Provenance: **tuned by render**.
const LEAVE: f32 = 0.35;

/// How much forward lean the leaving direction carries, against straight down.
///
/// The direction is aimed at the line the beard hangs from as well as at the
/// ground, and this is how much of the aim the first of those gets. Enough that
/// a hair leaving the underside of a jaw is heading out from under it and not
/// along it; not so much that a beard reads as swept forward.
///
/// Provenance: **derived** from the neck's own measured profile — it recedes
/// 58 mm over the four centimetres below the menton — **tuned by render**
///.
const FORWARD: f32 = 0.85;

/// How much of a style's hang a clump rooted at the very back of the submental
/// plane gets.
///
/// A fifth: enough that the plane carries hair rather than reading as shaved,
/// and little enough that the hair there is lying on it rather than hanging off
/// it into the throat. See [`Beard::hangs`].
///
/// Provenance: **derived** from the clearance, **tuned by render**.
const BACK: f32 = 0.2;

/// How much of its hang the patch's own outer corner gives up.
///
/// Most of it. The corner of a submental patch is the jaw's ANGLE, and three
/// things are true there at once: there is no chin under it to hang over, the
/// flanks' own hair takes over, and the neck bulges forward below it — so
/// a clump given a hang there falls straight into the throat, because at the
/// side of a jaw the skin's normal points sideways and the forward lean has
/// almost nothing left after it is projected onto the surface.
///
/// Measured: at a third, one vertex of a braid was inside the neck at rest, and
/// no width or schedule moved it, because what was wrong was that there was hair
/// hanging there at all. At 0.78 the roots this reads nearly nothing of (out
/// 0.82 to 0.90 across the patch, a fifth to a third of the way forward) still
/// put their last station into the throat on a full beard on rolled body 26
/// and a braid on 48, at rest and talking (#552); at 0.9, over 100 rolled
/// bodies, one such contact is left (a braid on 41 at rest, one vertex at
/// 2 mm), and what else the throat guard's reading still finds is the patch's
/// inner roots swinging with the open jaw at their first station. At 1 that
/// braid is clear and another (53) newly is not.
///
/// Provenance: **derived** from where the region ends, **measured** against the
/// body over 100 rolled bodies.
const CORNER: f32 = 0.9;

/// Over how much of its own reach, below the menton, a clump finishes closing on
/// the line it hangs from.
///
/// Half: the convergence is done well before the tip, so the bottom half of a
/// beard is one mass hanging from one place rather than a fan still drawing
/// itself in. Shorter and the hairs kink where they arrive; longer and a full
/// beard is still spreading at its own ends.
///
/// Provenance: **tuned by render**.
const FALLEN: f32 = 0.5;

/// The shortest clump worth growing, as a share of the style's full reach.
///
/// Provenance: **carried** from [`brows`](super::brows), whose render settled it
///.
const LEAST_WORTH: f32 = 0.08;

/// What share of its width a clump keeps at the root.
///
/// **Thin, full, thin again — a leaf**. A beard's clumps overlap heavily
/// on a patch this small, and a wedge ending in a blunt face at every root is
/// what makes a row of them read as a row of objects.
///
/// **Thinner at the root than the brows chose, and a chin is why**. A
/// beard's cards are the widest in the catalogue — width is what makes a mass
/// read as a mass — and their width here lies ACROSS the fall, level with the
/// ground. A chin is round, so a wide card centred on its front has its own
/// edges inside it: measured, a full-width root put two vertices five
/// millimetres into the chin. By the middle of a clump the hair has left the
/// skin and the width costs nothing.
///
/// Provenance: **carried** from [`brows`](super::brows), **cut by the
/// chin's own curvature**.
const ENDS: f32 = 0.16;

/// How far inside the body a vertex has to be before it is in it, in metres.
///
/// Two millimetres, which is over the millimetre the surface's own
/// containment answer is trustworthy to (`clump`'s own root test straddles
/// at one) and well under anything a person would call hair in a neck. The
/// throat guard reads hair with it, and so does [`Beard::clear_of_chest`].
///
/// Provenance: **measured**, the containment test's own resolution.
const DEEP: f32 = 0.002;

/// How much longer than it is drawn a hang has to stay clear of the body, in
/// metres (#543).
///
/// A hang is shortened when, drawn this much longer, some of its lower half
/// would be inside the body, and then to the longest reach at which, drawn
/// this much longer, none of it is: one reading for whether and for how far,
/// so a longer cut never draws a shorter hang. A hang that only just touches
/// the body ends on its surface, where containment answers by a coin (see
/// [`DEEP`]); held this far short of touching, it ends clear.
///
/// Provenance: **derived** from [`DEEP`].
const CLEAR: f32 = DEEP;

/// How many of a full beard's cards lie along the chin's lower border rather
/// than hanging (#549): a number, not a share, so a thin beard keeps its
/// border as a dense one does.
///
/// **The menton was the chin's draw.** A clump leaving the chin stands off it
/// by [`STAND`] once it has left, so over the chin's own tip the border under
/// a full beard was covered only where a root happened to be seated within a
/// few millimetres of it, and the chin's seats are by area: on 12 of 48 hair
/// seeds the border at the midline stood more than 4 mm from any card, up to
/// 6.7, and the flanks' jaw row stops short of it at `JAW_FRONT`. A card laid
/// along the border, as the jaw row lies along the mandible's, covers it
/// whatever the seats are.
///
/// Provenance: **derived** from [`MENTON_RUN`] against the border's length
/// (about 57 mm on the default head), so the widest gap the even sequence
/// leaves between five cards is under a card's run; **measured** over 48
/// hair seeds: with the row, the border at the midline stands at most 2.6 mm
/// from a card on every one of them.
const MENTON_CARDS: f32 = 5.0;

/// The most of a full beard's cards the border may take, however few the
/// beard has.
///
/// Provenance: **derived**: a quarter, so the hang keeps three in four.
const MENTON_MOST: f32 = 0.25;

/// How far round either side of the midline the border row runs, in the
/// azimuth's cosine.
///
/// Past where the flanks' jaw row stops (its `JAW_FRONT`, 0.97), so the two
/// rows overlap and a full beard with full flanks has no stretch of jaw that
/// neither draws.
///
/// Provenance: **derived** from the flanks' `JAW_FRONT`.
const MENTON_FRONT: f32 = 0.95;

/// How far one of the border row's cards runs along the border, in metres.
///
/// Provenance: **derived** from the border's length and [`MENTON_CARDS`]
/// (see there); the flanks' jaw cards run 30 mm at the default cut.
const MENTON_RUN: f32 = 0.030;

/// How wide one of them is, in metres, before the cut's own coarseness.
///
/// The flanks' jaw card's width, for its reason: it lies across the chin's
/// lower edge, and a card is a tangent plane, so its edges stand off a curve
/// of radius `R` by `w^2 / 2R`.
///
/// Provenance: **carried** from the flanks' `JAW_WIDTH`.
const MENTON_WIDTH: f32 = 0.012;

/// How thin one of them is at each end, as a share of its middle.
///
/// Provenance: **carried** from the flanks' own `ENDS`, a card that tiles
/// rather than rows.
const MENTON_ENDS: f32 = 0.58;

/// How far past either end of the border the row's places are spread, as a
/// share of the border they are placed along.
///
/// Cards placed past an end are folded back just inside it (see
/// [`MENTON_FOLD`]), so each end has a card close by on every draw.
/// Provenance: **derived**, as the flanks' `JAW_SPILL` is.
const MENTON_SPILL: f32 = 0.2;

/// How far back inside an end a card spilled past it is drawn, as a share of
/// how far past it was placed: near the end, and no two on one plane.
///
/// Provenance: **carried** from the flanks' `JAW_FOLD`.
const MENTON_FOLD: f32 = 0.25;

/// How many points of the border a full beard carries to lay its row on.
///
/// Provenance: **derived**: a point every two and a quarter degrees, a chord
/// of under 4 mm, which a card's own sampling then follows.
const MENTON_POINTS: usize = 17;

/// The salt lane the border row is drawn from.
///
/// Provenance: **derived**: any lane no other draw in this file uses.
const MENTON_SALT: u32 = 8;

/// The shortest reach a hang is sized down to, in metres (#543).
///
/// [`REACH`]'s full beard, which ends at the throat's own hollow: a hang that
/// still meets the body that short is meeting the throat or the chin, not a
/// chest in the way of its end, and shortening it further would only grow a
/// stub. It is left as it is, which is the throat guard's business.
///
/// Provenance: **derived** from [`REACH`].
const FLOOR: f32 = REACH[1];

impl ChinStyle {
    /// The carded beard this style grows at `cut` on `head`, or `None` for a
    /// sculpted chin or none: [`Style::shape`]'s, unboxed.
    fn beard(&self, cut: &Cut, head: &Follicles) -> Option<Beard> {
        let slot = self.slot()?;
        let pad = head.pad();
        let length = 0.35 + 0.9 * cut.length.clamp(0.0, 1.0);
        let coarse = 0.7 + 0.6 * cut.thickness.clamp(0.0, 1.0);
        let point = match self {
            Self::Goatee { point } => point.clamp(0.0, 1.0),
            _ => 0.0,
        };
        let twist = match self {
            Self::Braided { twist } => TWIST[0] + (TWIST[1] - TWIST[0]) * twist.clamp(0.0, 1.0),
            _ => 0.0,
        };
        Some(Beard {
            pad,
            reach: REACH[slot] * length,
            width: WIDTH[slot] * coarse * if slot == 1 { WIDEN } else { 1.0 },
            taper: if slot == 1 { FULL_TAPER } else { TAPER[slot] },
            gather: GATHER[slot],
            // Either side of the style's own hang, so a record can ask for a
            // beard held out or one combed flat without either end reading as a
            // different style.
            droop: DROOP[slot] * (0.6 + 0.8 * cut.droop.clamp(0.0, 1.0)),
            point,
            twist,
            rope: ROPE && matches!(self, Self::Braided { .. }),
            turn: match self {
                Self::Braided { twist } => {
                    ROPE_TURN[0] + (ROPE_TURN[1] - ROPE_TURN[0]) * twist.clamp(0.0, 1.0)
                }
                _ => 0.0,
            },
            coarse,
            seat: None,
            border: (slot == 1).then(|| Border::of(head)),
        })
    }
}

/// The chin's lower border either side of the midline, as a full beard's
/// border row lies along it (#549): points just off the skin, from one side
/// to the other, with the skin's own normal and the length walked to each.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Border {
    /// Each point, head-local, [`LIFT`] off the skull's surface.
    at: [Vec3; MENTON_POINTS],
    /// Which way the surface faces there, out of the head.
    out: [Vec3; MENTON_POINTS],
    /// How far along the border each point is from the first, in metres.
    walked: [f32; MENTON_POINTS],
}

impl Border {
    /// The border on `head`: the mandible's own lower line, the one the
    /// flanks' jaw row rides and the jawline is read on, at azimuths either
    /// side of the midline out to [`MENTON_FRONT`].
    fn of(head: &Follicles) -> Self {
        const STEP: f32 = 0.001;
        let skull = head.skull();
        let reach = MENTON_FRONT.clamp(-1.0, 1.0).acos();
        let mut border = Self {
            at: [Vec3::ZERO; MENTON_POINTS],
            out: [Vec3::Z; MENTON_POINTS],
            walked: [0.0; MENTON_POINTS],
        };
        for point in 0..MENTON_POINTS {
            let azimuth = reach * (2.0 * point as f32 / (MENTON_POINTS - 1) as f32 - 1.0);
            let height = head.jawline(azimuth.cos());
            let on = skull.surface_at(height, azimuth);
            // Across the surface's two directions, round and up, which is
            // outward by the order they are taken in: the flanks' own normal.
            let round =
                skull.surface_at(height, azimuth + STEP) - skull.surface_at(height, azimuth - STEP);
            let up =
                skull.surface_at(height + STEP, azimuth) - skull.surface_at(height - STEP, azimuth);
            let out = round
                .cross(up)
                .normalize_or(Vec3::new(on.x, 0.0, on.z).normalize_or(Vec3::Z));
            border.at[point] = on + out * LIFT;
            border.out[point] = out;
            if point > 0 {
                border.walked[point] =
                    border.walked[point - 1] + border.at[point].distance(border.at[point - 1]);
            }
        }
        border
    }

    /// How long the border is, in metres.
    fn length(&self) -> f32 {
        self.walked[MENTON_POINTS - 1]
    }

    /// The point `walked` metres along the border, the skin's normal there and
    /// the way the border runs.
    fn along(&self, walked: f32) -> (Vec3, Vec3, Vec3) {
        let walked = walked.clamp(0.0, self.length());
        let segment = (1..MENTON_POINTS)
            .find(|&point| self.walked[point] >= walked)
            .unwrap_or(MENTON_POINTS - 1);
        let (from, to) = (segment - 1, segment);
        let span = (self.walked[to] - self.walked[from]).max(f32::EPSILON);
        let share = ((walked - self.walked[from]) / span).clamp(0.0, 1.0);
        let at = self.at[from].lerp(self.at[to], share);
        let out = self.out[from]
            .lerp(self.out[to], share)
            .normalize_or(self.out[from]);
        let runs = (self.at[to] - self.at[from]).normalize_or(Vec3::X);
        (at, out, runs)
    }
}

impl Style for ChinStyle {
    fn grows(&self) -> bool {
        !matches!(self, Self::None)
    }

    fn shape(&self, cut: &Cut, _follicle: Follicle, head: &Follicles) -> Option<Box<dyn Shape>> {
        if let Self::Sculpted { length } = self {
            return Some(Box::new(Sculpted(Sculpt::Chin { length: *length })));
        }
        Some(Box::new(self.beard(cut, head)?))
    }

    fn clumps(&self, cut: &Cut, follicle: Follicle) -> usize {
        let Some(slot) = self.slot() else {
            return 0;
        };
        ((clumps_for(cut, follicle) as f32) * CROWD[slot]).round() as usize
    }

    fn sanitize(&mut self) {
        match self {
            Self::None | Self::Full => {}
            Self::Goatee { point } => *point = scaled::quantize(point.clamp(0.0, 1.0)),
            Self::Braided { twist } => *twist = scaled::quantize(twist.clamp(0.0, 1.0)),
            Self::Sculpted { length } => *length = scaled::quantize(length.clamp(0.0, 1.0)),
        }
    }

    fn paint_floor(&self) -> Option<f32> {
        matches!(self, Self::Sculpted { .. }).then_some(SCULPTED_PAINT)
    }
}

impl ChinStyle {
    /// Where this style's numbers sit in the tables above, or `None` if it grows
    /// nothing - or grows a sculpted solid, which has no cards to size.
    fn slot(self) -> Option<usize> {
        match self {
            Self::None | Self::Sculpted { .. } => None,
            Self::Goatee { .. } => Some(0),
            Self::Full => Some(1),
            Self::Braided { .. } => Some(2),
        }
    }
}

/// One clump of beard: it leaves the chin along the skin, falls, and is drawn
/// toward the line the whole beard hangs from.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Beard {
    /// The patch this grew on, and the line it hangs from.
    pad: Pad,
    /// How far one clump hangs past its root at full length, in metres.
    reach: f32,
    /// How wide one is at the root, in metres.
    width: f32,
    /// What share of the section is left at the tip.
    taper: f32,
    /// How much of the way to the hanging line it is drawn over its fall.
    gather: f32,
    /// How far it bends toward the ground over its length.
    droop: f32,
    /// How much shorter the outer clumps are than the middle.
    point: f32,
    /// How far it turns about the hanging line over a metre, in radians.
    twist: f32,
    /// Whether it is a strand of a rope. See [`ROPE`].
    rope: bool,
    /// How fast a rope's strands wind round its axis, in radians a metre.
    turn: f32,
    /// The cut's own coarseness, which a strand's width scales by.
    coarse: f32,
    /// The seat of the one clump this beard is being asked about, if it was
    /// grown through `Growth::grow`: where its strand comes from (#532).
    /// `None` on the style itself, which draws from the root.
    seat: Option<Seat>,
    /// The chin's lower border, which a full beard lays its border row along
    /// (#549). `None` on every other style.
    border: Option<Border>,
}

impl Beard {
    /// Where along the chin's border this card lies, in metres from the
    /// border's first point, if it is one of a full beard's border row
    /// (#549).
    ///
    /// **A number of the region's seats, placed by the one value that picks
    /// them**, as the flanks' jaw row is: `Seat::even` takes the row in
    /// proportion over the seats, and a card's value within the row's share
    /// places it along the border, spilled past either end and folded back in
    /// so each end has a card near it whatever the count. The root is the one the card was seated on,
    /// on the chin's own patch: it gives the card its binding, which is the
    /// jaw's on all of the patch and all of the border, and nothing else.
    /// Asked without a seat, as this file's own tests ask the style, every
    /// root hangs, as it always did.
    fn bordering(&self) -> Option<f32> {
        let (border, seat) = (self.border.as_ref()?, self.seat?);
        let share = (MENTON_CARDS / seat.count().max(1) as f32).min(MENTON_MOST);
        let even = seat.even(MENTON_SALT, 0.0, Sequence::Golden);
        if even >= share {
            return None;
        }
        let place = even / share;
        let span = (border.length() - MENTON_RUN).max(0.0);
        let spilled = place * span * (1.0 + 2.0 * MENTON_SPILL) - MENTON_SPILL * span;
        let folded = if spilled > span {
            span - (spilled - span) * MENTON_FOLD
        } else if spilled < 0.0 {
            -spilled * MENTON_FOLD
        } else {
            spilled
        };
        Some(folded.clamp(0.0, span))
    }

    /// How far one of the border row's cards runs: its own run, or the whole
    /// border on a chin too small to hold it.
    fn border_run(&self) -> f32 {
        self.border
            .as_ref()
            .map_or(0.0, |border| MENTON_RUN.min(border.length()))
    }

    /// How much of the full length this root gets.
    ///
    /// The mask's own weight, square-rooted as everywhere, times the outline the
    /// style's own `point` draws across the patch.
    fn share(&self, root: &Root) -> f32 {
        let out = self.pad.along(root.at.x).clamp(0.0, 1.0);
        let outline = 1.0 - self.point * POINT * out * out;
        root.weight.clamp(0.0, 1.0).sqrt() * outline * self.hangs(root)
    }

    /// How much of the style's hang this root is allowed, `0` to `1`.
    ///
    /// **A beard's mass hangs from the front of the jaw and lies flat behind
    /// it, and that is anatomy before it is arithmetic**. The submental
    /// plane runs backward and meets the neck in a crease; hair rooted just in
    /// front of that crease, given a full hang, goes straight through the neck
    /// under it — which is what the body's own containment test caught, and what
    /// no schedule of the convergence could fix, because the problem was never
    /// where the hair was GOING but how much of it there was back there.
    ///
    /// So the hang follows how far forward the root is: full at the chin's own
    /// tip, and a short lie-down well back under the jaw. See [`BACK`].
    fn hangs(&self, root: &Root) -> f32 {
        let forward = (root.at.z / self.pad.front.max(f32::EPSILON)).clamp(0.0, 1.0);
        // And less again toward the corners, where the patch has run back along
        // the jaw and there is nothing under it to hang over: that corner is
        // where a beard's mass STOPS and the flanks' begins. Hair given a hang
        // there swings into the jaw's own angle when the mandible turns, which
        // is the last two vertices the containment test found.
        let out = self.pad.along(root.at.x).clamp(0.0, 1.0);
        (BACK + (1.0 - BACK) * crate::face::smooth(forward)) * (1.0 - CORNER * out * out)
    }

    /// Which way the clump leaves the skin.
    ///
    /// **Down and FORWARD, and the engine's own downhill is exactly wrong here**
    ///. [`Fall`](super::super::clump::Fall) combs downhill — the ground
    /// projected onto the tangent plane — which is right on a scalp and on a
    /// brow and is the direction into somebody's throat on the underside of a
    /// jaw: that surface slopes BACKWARD as it descends, so downhill along it
    /// points back at the neck.
    ///
    /// Measured, that is the whole of why a beard kept ending up inside the
    /// body. The neck's own front runs from +98 mm at the menton to +40 at its
    /// narrowest four centimetres lower and then bulges out again, so a clump
    /// leaving backward crosses it however its length or its convergence is
    /// scheduled — and three different schedules each fixed one case by
    /// breaking another.
    ///
    /// Aimed instead: down, plus a share of the way toward the line the beard
    /// hangs from, projected onto the skin so it still LEAVES along the surface
    /// rather than standing off it. The path is then a straight line down and
    /// forward from a point on the surface, and a surface that is receding
    /// cannot be re-entered by one.
    fn leaves(&self, root: &Root) -> Vec3 {
        let hang = self.pad.hangs_from();
        let toward = Vec3::new(hang.x - root.at.x, 0.0, hang.z - root.at.z).normalize_or(Vec3::Z);
        let aim = (Vec3::NEG_Y + toward * FORWARD).normalize_or(Vec3::NEG_Y);
        let flow = (aim - root.out * aim.dot(root.out)).normalize_or(root.out);
        let leaves = root.out.lerp(flow, LIE).normalize_or(root.out);
        // **And never backward, which is a clamp on one DIRECTION rather than
        // on a path.** Both terms above can carry a little backward lean — the
        // skin's own normal does under the jaw, and the aim's tangential part
        // does where the surface is turned away from it — and a clump is a
        // straight line plus a fall, so a millimetre of backward lean at the
        // root is a millimetre of neck at the tip. Taken out here, once per
        // clump, it puts no kink in anything: the line is simply aimed level
        // instead of back.
        Vec3::new(leaves.x, leaves.y, leaves.z.max(0.0)).normalize_or(Vec3::NEG_Y)
    }

    /// Which of a rope's three strands this clump is dealt to, as the angle
    /// round the axis it starts at.
    fn strand(&self, root: &Root) -> f32 {
        let salt = match self.seat {
            Some(seat) => seat.salt(STRAND_SALT),
            None => super::salt(root, STRAND_SALT),
        };
        (salt * 3.0).floor().min(2.0) * std::f32::consts::TAU / 3.0
    }

    /// How much of a rope the clump is a share of the way along it, `0` to `1`:
    /// the square of how far below the patch it has fallen, as [`Self::placed`]
    /// schedules the gather.
    fn roped(&self, root: &Root, along: f32) -> f32 {
        let along = along.clamp(0.0, 1.0);
        let travel = self.length(root) * along;
        let heading = (self.leaves(root) + Vec3::NEG_Y * (self.droop * along * along))
            .normalize_or(self.leaves(root));
        let off = Vec3::new(root.out.x, root.out.y, root.out.z.max(0.0)).normalize_or(root.out);
        let height = root.at.y
            + off.y * (LIFT + STAND * crate::face::smooth(along / LEAVE))
            + heading.y * travel;
        let below =
            ((self.pad.under - height) / (self.reach * FALLEN).max(f32::EPSILON)).clamp(0.0, 1.0);
        below * below
    }

    /// How far a strand has wound by a share of the way along it, in metres of
    /// rope: the travel, counted only as far as the clump is a rope.
    ///
    /// **An integral and not a product** (#344, the lesson #343's ringlet paid
    /// for). Travel times how much of a rope the clump is jumps by the whole of
    /// the travel so far as the rope comes on, which turned a strand a third of
    /// a circle across one segment.
    fn wound(&self, root: &Root, along: f32) -> f32 {
        const STEPS: usize = 24;
        let along = along.clamp(0.0, 1.0);
        let step = self.length(root) * along / STEPS as f32;
        let mut last = self.roped(root, 0.0);
        let mut wound = 0.0;
        for index in 1..=STEPS {
            let here = self.roped(root, along * index as f32 / STEPS as f32);
            wound += (last + here) * 0.5 * step;
            last = here;
        }
        wound
    }

    /// A point on the clump, how far it has fallen and how much of a rope it is
    /// there (`0` still a clump, `1` a strand), and the strand's angle round
    /// the rope's axis.
    fn placed(&self, root: &Root, along: f32) -> (Vec3, f32, f32) {
        let along = along.clamp(0.0, 1.0);
        let travel = self.length(root) * along;
        // Out of the skin, then increasingly toward the ground: the bend is
        // quadratic in the distance travelled, which is what a hanging thing
        // does and what a lerp between two directions does not.
        let heading = (self.leaves(root) + Vec3::NEG_Y * (self.droop * along * along))
            .normalize_or(self.leaves(root));
        // Standing off the skin as it leaves, over the first part of the clump.
        //
        // **A chin is convex and a card is straight, so the chord cuts the
        // bulge** (#207). A clump leaving a root above the menton heading down
        // and forward passes INSIDE the chin's own front, which juts further
        // forward than either end of the chord: measured, four millimetres at
        // the worst. It is the scalp's chord problem (#204) on a much smaller
        // surface, and a beard has the answer a scalp does not — hair on a chin
        // genuinely stands off it, so the clearance is a real property of the
        // hair rather than a correction to the path.
        // **Never backward, for the same reason the leaving direction is not**:
        // the skin under a jaw faces down and BACK, so a standoff along its own
        // normal is a standoff into the neck.
        let off = Vec3::new(root.out.x, root.out.y, root.out.z.max(0.0)).normalize_or(root.out);
        let stand = off * (LIFT + STAND * crate::face::smooth(along / LEAVE));
        let mut at = root.at + stand + heading * travel;
        // **And drawn toward the line the beard hangs from, in the plane only.**
        // Height is the fall's own business; what this closes is the horizontal
        // distance from the chin's tip, which is what makes a beard a shape
        // rather than a fringe hanging off a jaw — and what keeps it off the
        // throat, since every root on the submental plane is BEHIND this line.
        //
        // **Scheduled on how far below the MENTON the clump has fallen, and
        // neither of the two obvious schedules works** (#207). On the clump's
        // own square it does nothing over the first half — exactly where it is
        // needed, since the underside of a jaw runs backward while the neck's
        // surface is forward of it a centimetre lower, and thirty-one vertices
        // of a goatee were inside the throat at rest. Linear in the clump was no
        // better and failed the other way: it pulls a hair sideways ACROSS the
        // chin while the hair is still on it, and a chin is round, so the same
        // thirty-one vertices went inside the chin instead.
        //
        // What separates the two cases is not how far the clump has gone but
        // WHERE IT IS. Above the menton there is still face under the hair and
        // it must not move sideways at all; below it there is nothing but throat
        // and it must move at once. So the schedule is the height, and a clump
        // rooted under the jaw — already below the menton — converges from its
        // first station, which is the case the throat cares about.
        let hang = self.pad.hangs_from();
        let below =
            ((self.pad.under - at.y) / (self.reach * FALLEN).max(f32::EPSILON)).clamp(0.0, 1.0);
        // Squared in the descent, so nothing moves sideways until the clump is
        // well clear. A gather already scheduled below the patch's own edge
        // still had a seventh of itself applied a centimetre under it, which on
        // the outer jaw is enough to walk a rope back into the neck: the surface
        // there comes forward four millimetres for every three the hair moves in.
        let rope = below * below;
        // **A rope closes all the way** (#344): every clump comes onto the
        // line and the strands are what stand off it.
        let closed = if self.rope {
            rope
        } else {
            self.gather * below * below
        };
        at.x += (hang.x - at.x) * closed;
        at.z += (hang.z - at.z) * closed;
        let phase = if self.rope {
            self.strand(root) - self.turn * self.wound(root, along)
        } else {
            0.0
        };
        if self.rope {
            // Wound round the line on the same schedule it closed on, so a
            // strand is lying against the chin where it grew and on the rope
            // by the time it is one.
            at.x += ROPE_RADIUS * rope * phase.sin();
            at.z += ROPE_RADIUS * rope * phase.cos();
        } else if self.twist > 0.0 {
            // And turned about that line, if this style is a rope. A turn and
            // not a helix: the radius is whatever the gather has left, so the
            // rope closes and winds at once, which is what a braid does.
            // **Turning only once it is a rope**, on the same schedule the
            // convergence runs on. A twist applied from the root turns the clump
            // about the hanging line while it is still lying against the jaw,
            // and a jaw is not a cylinder: eleven vertices of a braid were
            // inside the chin's own underside at rest, all of them within a
            // centimetre of where they grew.
            let (sin, cos) = (self.twist * travel * below * below).sin_cos();
            let from = Vec3::new(at.x - hang.x, 0.0, at.z - hang.z);
            at.x = hang.x + from.x * cos - from.z * sin;
            at.z = hang.z + from.x * sin + from.z * cos;
        }
        (at, rope, phase)
    }

    /// The reach, at most this beard's own, at which the cards grown from
    /// `roots` end clear of the chest at rest and with the jaw open by Talk's
    /// own angle - or `None` where they already do, which is every body whose
    /// chest is not in their way (#543).
    ///
    /// **[`REACH`] is in metres because a beard hangs against the chest, and
    /// on a short neck the chest is nearer.** The hang is aimed and sized off
    /// the chin, so on a body whose neck is short the lower half of a long
    /// braid fell where the chest stands: measured on rolled seed 9, whose
    /// head spans 126 mm below its joint, 81 of the full braid's vertices were
    /// inside the chest, 24.9 mm deep at most. The owner's decision (2026-12-09) is to size a
    /// long hang to what clears the chest on such a body, keep every other
    /// body's as it is, and take a shorter braid at the top of the cut's
    /// length as the cost. Laying the lower part over the chest was not
    /// chosen: a beard bound to the jaw would swing into it.
    ///
    /// **Measured on the cards themselves, as the throat guard measures
    /// them.** The region's own cards are lofted from its own roots, bound as
    /// the region binds them, and posed at rest and talking. Only the hang's
    /// lower half is asked about, below the chin's underside by [`FALLEN`] of
    /// the reach, where it has left the chin and falls clear of the throat:
    /// one rope on a braid, the ends of its spread on a full beard. Above that
    /// it is still closing on its line, which is what keeps it off the throat
    /// (see [`Self::leaves`]), and the few vertices a rolled body's throat
    /// holds there, a few millimetres to 17 under the chin, would not move
    /// for any length.
    ///
    /// **One reading decides whether and how far.** A hang is clear when,
    /// drawn [`CLEAR`] longer, none of its lower half is inside the posed body
    /// at all. A body on which the cut's own hang is clear keeps it exactly,
    /// not to within a tolerance: the answer is `None` and the style is grown
    /// as it always was. Otherwise the reach is the longest that reads clear,
    /// found by halving to a third of a millimetre, and the whole hang is
    /// drawn at it, as a shorter cut draws it, the rope gathering a little
    /// sooner, rather than the same hang cut off. So a body wears the shorter
    /// of the cut's hang and its own limit, and a longer cut never draws a
    /// shorter one: the first cut of this shortened only what the guard's
    /// coarser reading called buried and sized by containment, and on seed 9
    /// a cut of 0.5 drew 7 mm less braid than one of 0.475. A hang the
    /// guard's own reading ([`DEEP`]) still finds buried at [`FLOOR`] is not
    /// meeting a chest, and is left alone; where nothing above the floor reads
    /// clear, the answer is the floor, which that reading clears.
    ///
    /// The halving takes a shorter hang, which lies higher on the body, to
    /// read clear wherever a longer one does. That is not exact: the half
    /// asked about rises as the reach shortens, and a vertex within a
    /// millimetre of the skin reads inside or out by a coin. The answer is
    /// always a reach that read clear, or the floor.
    fn clear_of_chest(&self, bed: &Bed, roots: &[(Root, Seat)]) -> Option<f32> {
        // Halvings of the reach: 2^-8 of the 87.5 mm a braid at the cut's
        // full length reaches past the floor is a third of a millimetre.
        const HALVINGS: usize = 8;
        if self.reach <= FLOOR
            || roots.is_empty()
            || bed.weights.vertices.len() != bed.body.positions.len()
        {
            return None;
        }
        let rig = bed.rig;
        let head = bed.follicles.head;
        let to_body = Mat4::from_translation(rig.joints[head].position);
        let mut skinned = bed.body.clone();
        skinned.skin.clone_from(&bed.weights.vertices);
        // At rest, and with the jaw open by Talk's own angle: the widest
        // Talk drives it (#539), and the pose the throat guard reads.
        let mut poses = vec![Pose::rest(rig)];
        if let Some(pivot) = crate::rig::skin::jaw_pivot(rig) {
            let mut open = Pose::rest(rig);
            // Through the crate's own sine, so the answer is the same bits on
            // every target (`crate::det`).
            open.rotations[pivot] = crate::det::Rot::x(crate::face::TalkConfig::default().open);
            poses.push(open);
        }
        let posed: Vec<_> = poses
            .iter()
            .map(|pose| {
                let posed = pose.forward(rig);
                let body = posed.deform_mesh(rig, &skinned);
                (posed, body)
            })
            .collect();
        let buried = |body: &PolyMesh, at: Vec3| {
            body.contains(at)
                && [
                    Vec3::X,
                    Vec3::NEG_X,
                    Vec3::Y,
                    Vec3::NEG_Y,
                    Vec3::Z,
                    Vec3::NEG_Z,
                ]
                .into_iter()
                .all(|step| body.contains(at + step * DEEP))
        };
        // Whether the cards at `reach` meet the body: by the guard's own
        // reading, or by containment alone where `strict`.
        let meets = |reach: f32, strict: bool| {
            let beard = Self { reach, ..*self };
            let mut cards = PolyMesh::default();
            for (root, seat) in roots {
                loft_bound(
                    &mut cards,
                    root,
                    &Self {
                        seat: Some(*seat),
                        ..beard
                    },
                    &Binding::Over(head as u16),
                    seat.lane(),
                    Vec3::ONE,
                    Vec3::ONE,
                );
            }
            // Only the lower half of the hang, where it has left the chin (see
            // [`FALLEN`]): above it the hang is still closing on its line,
            // which is what keeps it off the throat, and no length moves what
            // is near the throat there.
            let bottom = self.pad.under - FALLEN * reach;
            let low: Vec<bool> = cards.positions.iter().map(|at| at.y < bottom).collect();
            let cards = cards.transformed(to_body);
            posed.iter().any(|(posed, body)| {
                posed
                    .deform_mesh(rig, &cards)
                    .positions
                    .iter()
                    .zip(&low)
                    .any(|(&at, &low)| {
                        low && if strict {
                            body.contains(at)
                        } else {
                            buried(body, at)
                        }
                    })
            })
        };
        // Clear at `reach`: drawn CLEAR longer, none of the lower half is
        // inside the body at all. The one reading for whether and for how far.
        let clear = |reach: f32| !meets(reach + CLEAR, true);
        if clear(self.reach) || meets(FLOOR, false) {
            return None;
        }
        let (mut fits, mut meets_it) = (FLOOR, self.reach);
        for _ in 0..HALVINGS {
            let middle = 0.5 * (fits + meets_it);
            if clear(middle) {
                fits = middle;
            } else {
                meets_it = middle;
            }
        }
        Some(fits)
    }
}

impl Shape for Beard {
    fn length(&self, root: &Root) -> f32 {
        if self.bordering().is_some() {
            return self.border_run();
        }
        let length = self.reach * self.share(root);
        if length < self.reach * LEAST_WORTH {
            return 0.0;
        }
        length
    }

    fn at(&self, root: &Root, along: f32) -> Vec3 {
        if let (Some(start), Some(border)) = (self.bordering(), self.border.as_ref()) {
            return border
                .along(start + self.border_run() * along.clamp(0.0, 1.0))
                .0;
        }
        self.placed(root, along).0
    }

    fn width_at(&self, root: &Root, along: f32) -> f32 {
        if self.bordering().is_some() {
            // Thin, full, thin, as the flanks' cards that tile a skin are.
            let (base, _) = self.width(root);
            let from_middle = ((along.clamp(0.0, 1.0) - 0.5) / 0.5).abs().min(1.0);
            return base * (1.0 - (1.0 - MENTON_ENDS) * from_middle * from_middle);
        }
        // Thin, full, thin — see [`ENDS`], and fullest a little past the middle
        // so the ragged end of the mass is at the bottom where a beard's is.
        let (base, tip) = self.width(root);
        let along = along.clamp(0.0, 1.0);
        let leaf = if along < 0.45 {
            base * (ENDS + (1.0 - ENDS) * (along / 0.45))
        } else {
            base + (tip - base) * ((along - 0.45) / 0.55)
        };
        if !self.rope {
            return leaf;
        }
        // A strand once it is on the rope, the clump's own leaf before.
        let (_, rope, _) = self.placed(root, along);
        leaf + (ROPE_WIDTH * self.coarse * self.share(root).sqrt() - leaf) * rope
    }

    fn across_at(&self, root: &Root, along: f32) -> Vec3 {
        if let (Some(start), Some(border)) = (self.bordering(), self.border.as_ref()) {
            // In the plane of the skin, across the border it runs along: over
            // the chin's lower edge that is up and round the crease, as the
            // flanks' jaw card's is.
            let (_, out, runs) = border.along(start + self.border_run() * along.clamp(0.0, 1.0));
            return out.cross(runs);
        }
        let leaving = self.across(root);
        if !self.rope {
            return leaving;
        }
        // **On the rope's own surface, as one continuous angle** (#344, the
        // lesson #343 paid for: two axes lerped into one another jump where
        // they are square). Both are level, so each is an angle round the
        // vertical. The strand's axis is square to where it sits round the rope,
        // a quarter turn on from its phase; the clump comes onto that axis by
        // the shortest way round as it becomes a rope, and turns with the strand
        // from there, so the angle never jumps.
        use std::f32::consts::{FRAC_PI_2, PI};
        let (_, rope, phase) = self.placed(root, along);
        let start = self.strand(root);
        let leaving = leaving.x.atan2(leaving.z);
        let departure = (start + FRAC_PI_2 - leaving + FRAC_PI_2).rem_euclid(PI) - FRAC_PI_2;
        let angle = leaving + departure * rope + (phase - start);
        Vec3::new(angle.sin(), 0.0, angle.cos())
    }

    fn seamed(&self) -> bool {
        // A strand's face goes round the rope with it, and past the skin's side
        // twice a turn.
        self.rope
    }

    fn turns(&self) -> bool {
        self.rope
    }

    fn width(&self, root: &Root) -> (f32, f32) {
        if self.bordering().is_some() {
            let base = MENTON_WIDTH * self.coarse * 0.5;
            return (base, base);
        }
        // As thick as it is long, so a clump the outline cut short is the fine
        // hair a beard's edge ends in rather than a lozenge (#205).
        let base = self.width * 0.5 * self.share(root);
        (base, base * self.taper.clamp(0.0, 1.0))
    }

    fn across(&self, root: &Root) -> Vec3 {
        // Across the fall and level with the ground, which for a hanging clump
        // is the sheet it lies in — the engine's own default, and right here
        // because a beard genuinely does hang. Named rather than inherited so
        // that the one region whose hair leaves the head says what its cards do.
        let heading = self.leaves(root);
        heading
            .cross(Vec3::Y)
            .normalize_or(heading.cross(Vec3::X).normalize_or(Vec3::X))
    }

    fn seated(&self, seat: Seat) -> Option<Box<dyn Shape + '_>> {
        Some(Box::new(Self {
            seat: Some(seat),
            ..*self
        }))
    }

    fn fitted(&self, bed: &Bed, roots: &[(Root, Seat)]) -> Option<Box<dyn Shape + '_>> {
        let reach = self.clear_of_chest(bed, roots)?;
        Some(Box::new(Self { reach, ..*self }))
    }

    fn left_skin(&self, root: &Root, along: f32) -> f32 {
        // A border card lies on skin the jaw carries the whole way, so it is
        // bound like its root the whole way and opens with the mouth (#549).
        let _ = root;
        if self.bordering().is_some() {
            0.0
        } else {
            along
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::face::{Canon, Skull};
    use crate::hair::follicle::FollicleParams;
    use crate::{Archetype, Avatar, AvatarRecord};

    /// The regions of one built head, which a style is fitted against.
    fn head() -> Follicles {
        let record = AvatarRecord::new("Beard", Archetype::default());
        let avatar = Avatar::build_for_shape(&record).expect("a biped builds");
        let skull = Skull::measure(&avatar.parts.body, &avatar.rig).expect("a head measures");
        let canon = Canon::measure(&avatar.rig, &skull, &record.eyes);
        Follicles::of(&avatar.rig, &skull, &canon, &FollicleParams::default())
    }

    /// A root on the patch, a share of the way back under it and out across it.
    fn root(pad: &Pad, back: f32, out: f32) -> Root {
        let height = pad.lip + (pad.under - pad.lip) * back;
        Root {
            at: Vec3::new(pad.half * out, height, pad.front * (1.0 - 0.5 * back)),
            // Facing forward on the pad and turning under it, which is what the
            // skin of a chin does.
            out: Vec3::new(0.35 * out, -back, 1.0 - back * 0.6).normalize(),
            weight: 1.0,
            skin: Default::default(),
        }
    }

    /// Every style, at a middling axis.
    fn every_style() -> [ChinStyle; 3] {
        [
            ChinStyle::Goatee { point: 0.6 },
            ChinStyle::Full,
            ChinStyle::Braided { twist: 0.6 },
        ]
    }

    #[test]
    fn no_clump_of_a_beard_ever_falls_backward() {
        // **The construction the throat clearance rests on, stated as the
        // inequality it is** (#207). The neck's own front recedes 58 mm over the
        // four centimetres below the menton, so a clump that never moves
        // backward from where it grew cannot cross it — and one that does will,
        // whatever its length or its shape.
        //
        // This replaces a test that asked whether the tips CONVERGE on the
        // chin's tip, which was a claim about the design that preceded this one:
        // three schedules of a lateral gather each fixed one case by burying
        // another, and what actually fixed it was aiming the clump when it
        // leaves rather than correcting it afterwards. Convergence was never the
        // property that mattered; not going backward is.
        let head = head();
        let pad = head.pad();
        let mut measured = 0usize;
        for style in every_style() {
            let shape = style
                .shape(&Cut::default(), Follicle::Chin, &head)
                .expect("a grown style has a shape");
            for back in [0.2f32, 0.5, 0.8, 1.0] {
                for out in [0.0f32, 0.4, 0.8] {
                    let root = root(&pad, back, out);
                    if shape.length(&root) <= 0.0 {
                        continue;
                    }
                    measured += 1;
                    for step in 0..=16 {
                        let at = shape.at(&root, step as f32 / 16.0);
                        assert!(
                            at.z >= root.at.z - 0.0005,
                            "a {style:?} clump rooted {back} back and {out} out reaches {:.1} mm \
                             behind its own root, which on a head is into the throat",
                            (root.at.z - at.z) * 1000.0
                        );
                    }
                }
            }
        }
        assert!(measured > 20, "only {measured} clumps grew to measure");
    }

    #[test]
    fn a_beard_keeps_off_the_throat_at_rest_and_with_the_jaw_open() {
        // **The issue's own requirement, measured against the body rather than
        // against this file's arithmetic** (#207). The construction above says
        // a clump converges on the chin's tip; this says what that is FOR — no
        // part of a beard may be inside the neck it hangs in front of.
        //
        // And with the jaw open, because that is the pose where it could go
        // wrong in a way rest cannot show. Hair binds like the skin it grows out
        // of now, so a beard swings forward and down with the mandible while the
        // throat stays where it is — which moves the beard AWAY from the neck,
        // and this is what checks that it does rather than assuming it.
        use crate::anim::Pose;
        use glam::Quat;

        // The default body, and the masculine end (#539), whose larynx stands
        // 6.2 mm on the larynx line where the default's stands 3.1. And three
        // rolled bodies whose chest stands where a long braid's hang would
        // end (#543): seed 9's head spans 125.9 mm below its joint and its
        // full braid had 81 vertices in the chest, 24.9 mm deep at most, and
        // seed 78's 17; seed 11, 141.9 mm, buried one on an earlier draw of
        // its seats and clears by 4.2 mm on this one. And seeds 26 and 48,
        // where a full beard and a braid each put one vertex into the throat
        // a little under the chin, at rest and talking, from a root at the
        // patch's outer corner that still hung there (#552): `CORNER` is what
        // keeps them clear. Each carries every carded style clear.
        //
        // **And the sculpted chin at its full length** (#556), a shell rather
        // than cards, read the same way: over rolled seeds 0 to 99, at rest and
        // talking, none of its vertices is inside the body.
        //
        // What this reading still finds over rolled seeds 0 to 99 is one to
        // three vertices at 2 to 6 mm on 8 full beards and 5 braids, all but
        // two of them talking: roots in the middle of the patch at their first
        // or second station as the open jaw swings them back, and one corner
        // root of a braid on 41 at rest (#552); and the most
        // extreme slider bodies bury whole beards, the chin against the chest
        // (#553).
        let wearers = [
            ("the default body", None, None),
            ("femininity -1", Some(-1.0), None),
            ("rolled seed 9", None, Some(9)),
            ("rolled seed 11", None, Some(11)),
            ("rolled seed 26", None, Some(26)),
            ("rolled seed 48", None, Some(48)),
            ("rolled seed 78", None, Some(78)),
        ];
        let styles = every_style()
            .into_iter()
            .chain([ChinStyle::Sculpted { length: 1.0 }]);
        for ((wearer, femininity, seed), style) in wearers
            .into_iter()
            .flat_map(|wearer| styles.clone().map(move |style| (wearer, style)))
        {
            let mut record = AvatarRecord::new("Throat", Archetype::default());
            if let Some(seed) = seed {
                record.reroll(seed);
            }
            if let Some(femininity) = femininity {
                record.composites.femininity = femininity;
                record.composites.sanitize();
            }
            record.hair = crate::hair::HairRecord {
                chin: crate::hair::Tress {
                    style,
                    cut: Cut {
                        length: 1.0,
                        droop: 1.0,
                        density: 1.0,
                        thickness: 1.0,
                    },
                    ..Default::default()
                },
                ..crate::hair::HairRecord::bald()
            };
            let avatar = Avatar::build_for_shape(&record).expect("a biped builds");
            let rig = &avatar.rig;
            let tip = (0..rig.len())
                .find(|&tip| {
                    rig.joints[tip].marker
                        && rig.joints[tip]
                            .parent
                            .is_some_and(|at| rig.joints[at].marker)
                })
                .expect("a humanoid has a jaw");
            let pivot = rig.joints[tip].parent.expect("the tip hangs off the pivot");
            // **Talk's own angle, read from Talk rather than picked** (#207).
            // The first cut of this opened the jaw twenty-five degrees, which is
            // a yawn: `TalkConfig::open` is twelve, and its syllables reach
            // between 0.45 and 1.0 of that. A test at twice the angle the system
            // can produce is a test of a pose nothing renders — and it fails,
            // because hair binds rigidly to the jaw and a mandible swinging that
            // far carries a hanging beard back into the neck. That limit is
            // real and named on the issue; what this asserts is the range Talk
            // actually drives.
            let mut open = Pose::rest(rig);
            open.rotations[pivot] = Quat::from_rotation_x(crate::face::TalkConfig::default().open);
            for (name, pose) in [("at rest", Pose::rest(rig)), ("talking", open)] {
                let posed = pose.forward(rig);
                // The closed solid, posed: `parts.body` is the un-charted one,
                // which is the only version `contains` can be asked about.
                let mut body = avatar.parts.body.clone();
                body.skin = avatar.parts.weights.vertices.clone();
                let body = posed.deform_mesh(rig, &body);
                let drawn = avatar.posed(&pose, 0.0);
                let hair = drawn
                    .iter()
                    .find(|mesh| mesh.kind == crate::MeshKind::Hair)
                    .unwrap_or_else(|| panic!("a {style:?} grew no hair to check"));
                assert!(
                    hair.mesh.positions.len() > 50,
                    "a {style:?} grew {} vertices, which is not a beard",
                    hair.mesh.positions.len()
                );
                let skull = Skull::measure(&avatar.parts.body, rig).expect("a head measures");
                let canon = Canon::measure(rig, &skull, &record.eyes);
                let follicles = Follicles::of(rig, &skull, &canon, &record.hair.regions);
                let pad = follicles.pad();
                let origin = rig.joints[follicles.head].position;
                // **Buried rather than touching, and the difference is the
                // instrument** (#207). `PolyMesh::contains` casts a ray, and on
                // a surface with a face's worth of detail it answers about a
                // point within a millimetre of the skin by a coin: measured, six
                // of 266 of the BODY'S OWN vertices read inside when lifted a
                // millimetre and a half off themselves. A test on containment
                // alone reads that 2% as a beard in the throat.
                //
                // So a vertex counts only if it is inside AND still inside two
                // millimetres away in every direction — which is what being in
                // somebody's neck means, and what hair grazing a jaw does not.
                let buried = |at: Vec3| {
                    body.contains(at)
                        && [
                            Vec3::X,
                            Vec3::NEG_X,
                            Vec3::Y,
                            Vec3::NEG_Y,
                            Vec3::Z,
                            Vec3::NEG_Z,
                        ]
                        .into_iter()
                        .all(|step| body.contains(at + step * DEEP))
                };
                let mut inside = 0usize;
                let mut worst = Vec3::ZERO;
                for at in &hair.mesh.positions {
                    if buried(*at) {
                        inside += 1;
                        worst = *at - origin;
                    }
                }
                // **None inside, talking or not** (#539). Since #521 the
                // default body's larynx stands on the larynx line, and with the
                // jaw open by Talk's angle the long braid's lowest vertex sat
                // 2.5 mm deep in it at c176ebb, so one such vertex was allowed
                // until #539. It read 1.4 mm deep at 5e06e87 and 0.9 mm at
                // 5a03105, and since #528 none is inside: talking, the braid's
                // nearest vertex in front of the throat stands 0.3 mm off it. On
                // the masculine end the deepest read 1.0 mm at c176ebb and reads
                // 0.1 mm now, at the chin.
                assert!(
                    inside == 0,
                    "a {style:?} {name} on {wearer} has {inside} vertices inside the body, one at \
                     head-local {:+.1}, {:+.1}, {:+.1} mm - the pad runs {:+.1} to {:+.1} with \
                     its menton at {:+.1} and its front at {:+.1}",
                    worst.x * 1000.0,
                    worst.y * 1000.0,
                    worst.z * 1000.0,
                    pad.under * 1000.0,
                    pad.lip * 1000.0,
                    pad.menton * 1000.0,
                    pad.front * 1000.0
                );
            }
        }
    }

    /// A built body and the regions its chin is fitted against (#543).
    struct Wearer {
        seed: i64,
        avatar: Avatar,
        follicles: Follicles,
    }

    impl Wearer {
        fn of(record: &AvatarRecord) -> Self {
            let avatar = Avatar::build_for_shape(record).expect("a biped builds");
            let skull = Skull::measure(&avatar.parts.body, &avatar.rig).expect("a head measures");
            let canon = Canon::measure(&avatar.rig, &skull, &record.eyes);
            let follicles = Follicles::of(&avatar.rig, &skull, &canon, &record.hair.regions);
            Self {
                seed: record.seed,
                avatar,
                follicles,
            }
        }

        /// What the fit answers for `style` at `cut` worn alone on this body,
        /// and the reach the cut asks for: seated as `Growth::grow` seats it.
        fn fit(&self, style: ChinStyle, cut: Cut) -> (Option<f32>, f32) {
            use rand::SeedableRng;
            let hair = crate::hair::HairRecord {
                chin: crate::hair::Tress {
                    style,
                    cut,
                    ..Default::default()
                },
                ..crate::hair::HairRecord::bald()
            };
            let sown = hair
                .sowing(Follicle::Chin, &self.follicles)
                .expect("a grown style sows");
            let bed = Bed {
                body: &self.avatar.parts.body,
                rig: &self.avatar.rig,
                weights: &self.avatar.parts.weights,
                follicles: &self.follicles,
            };
            // Worn alone, the chin is the one region sown, so its key is the
            // record's stream's first draw.
            let seats = crate::hair::clump::scatter::seats(
                &bed,
                Follicle::Chin,
                sown.shape.seating(),
                sown.clumps,
                &mut rand_pcg::Pcg64Mcg::seed_from_u64(self.seed as u64),
            );
            let beard = style.beard(&cut, &self.follicles).expect("a carded style");
            (beard.clear_of_chest(&bed, &seats), beard.reach)
        }
    }

    /// The throat guard's cut at `length`: droop, density and thickness 1.
    fn long(length: f32) -> Cut {
        Cut {
            length,
            droop: 1.0,
            density: 1.0,
            thickness: 1.0,
        }
    }

    #[test]
    fn a_body_whose_chest_is_not_in_its_way_keeps_its_beard() {
        // **The owner's decision on #543: every other body keeps its beard as
        // it is.** On a body whose chest the hang does not meet the fit
        // answers `None`, and `Growth::grow` grows the very style it was
        // handed, to the byte. Read on the default body and the masculine end,
        // every style at a middling cut and at the full one.
        for (wearer, femininity) in [("the default body", None), ("femininity -1", Some(-1.0))] {
            let mut record = AvatarRecord::new("Fit", Archetype::default());
            if let Some(femininity) = femininity {
                record.composites.femininity = femininity;
                record.composites.sanitize();
            }
            let body = Wearer::of(&record);
            for style in every_style() {
                for length in [0.5, 1.0] {
                    let (fit, asked) = body.fit(style, long(length));
                    assert!(
                        fit.is_none(),
                        "a {style:?} cut at {length} on {wearer} is drawn at {:.1} mm where \
                         the cut asks {:.1}",
                        fit.unwrap_or(asked) * 1000.0,
                        asked * 1000.0
                    );
                }
            }
        }
    }

    #[test]
    fn a_longer_cut_never_draws_a_shorter_hang() {
        // **#543's critic.** The first cut of the fit shortened a hang only
        // where the throat guard's reading found some of it buried, and sized
        // it by containment alone, the stricter reading: on rolled seed 9 a
        // braid cut at 0.475 was drawn unfitted at 101.1 mm with four of its
        // vertices a millimetre inside the chest, and one cut at 0.5 was
        // fitted to 94.1. One reading now decides both, so a body wears the
        // shorter of the cut's hang and its own limit, and drawing the length
        // up never takes braid away.
        let mut record = AvatarRecord::new("Fit", Archetype::default());
        record.reroll(9);
        let body = Wearer::of(&record);
        let style = ChinStyle::Braided { twist: 0.6 };
        let (mut longest, mut fitted) = (0.0f32, 0usize);
        let mut drawn = Vec::new();
        for step in 0..=12 {
            let length = 0.4 + 0.05 * step as f32;
            let (fit, asked) = body.fit(style, long(length));
            let reach = fit.unwrap_or(asked);
            drawn.push(format!(
                "{length:.2} {:.1}/{:.1}",
                reach * 1000.0,
                asked * 1000.0
            ));
            fitted += usize::from(fit.is_some());
            // Within the halving's own resolution, a third of a millimetre.
            assert!(
                reach + 4e-4 >= longest,
                "seed 9's braid cut at {length:.2} is drawn at {:.1} mm, where a shorter cut \
                 drew {:.1}: {}",
                reach * 1000.0,
                longest * 1000.0,
                drawn.join(", ")
            );
            longest = longest.max(reach);
        }
        println!(
            "seed 9's braid by cut, drawn/asked mm: {}",
            drawn.join(", ")
        );
        // And the fit is what this reads: seed 9's chest stops every cut past
        // about 0.45.
        assert!(
            fitted >= 8,
            "the fit shortened seed 9's braid on {fitted} of 13 cuts: {}",
            drawn.join(", ")
        );
    }

    #[test]
    fn the_goatees_point_axis_draws_its_edges_in() {
        // A variant carrying an axis owes a test that the axis does what its
        // name says, in order.
        let head = head();
        let pad = head.pad();
        let edge = root(&pad, 0.4, 0.85);
        let reach = |point: f32| {
            ChinStyle::Goatee { point }
                .shape(&Cut::default(), Follicle::Chin, &head)
                .expect("a goatee has a shape")
                .length(&edge)
        };
        assert!(
            reach(0.0) > reach(0.5) && reach(0.5) > reach(1.0),
            "the point axis does not order a goatee's edge: {:.1}, {:.1}, {:.1} mm",
            reach(0.0) * 1000.0,
            reach(0.5) * 1000.0,
            reach(1.0) * 1000.0
        );
        // And that it is the EDGE it draws in rather than the whole beard: a
        // pointed goatee is not a short one.
        let middle = root(&pad, 0.4, 0.0);
        let long = |point: f32| {
            ChinStyle::Goatee { point }
                .shape(&Cut::default(), Follicle::Chin, &head)
                .expect("a goatee has a shape")
                .length(&middle)
        };
        assert!(
            (long(1.0) - long(0.0)).abs() < 1e-6,
            "the point axis shortened the middle of a goatee as well as its edge"
        );
    }

    #[test]
    fn the_braids_twist_axis_turns_the_rope() {
        // Measured as the arc the clump sweeps about the hanging line, summed
        // station by station rather than taken between its two ends: an angle
        // read off `atan2` wraps, and the first cut of this reported a hard
        // twist and no twist at all as the same seventeen degrees.
        //
        // SIGNED, and the second cut of it was not. A rope's own convergence
        // moves it about that line as well as the twist does, and unsigned that
        // wandering swamped the axis — 24, 23 and 26 degrees for none, half and
        // all of it. A twist turns one way; a path that merely wanders does not.
        let head = head();
        let pad = head.pad();
        let hang = pad.hangs_from();
        // Rooted 0.4 of the way out, where the axis reaches. It was rooted 0.7
        // out until #515, and a clump that far toward the patch's corner hangs
        // short, 44 mm on this head against 63 here, so its tip is still 13 mm
        // off the line where a rope's strands lie 6 mm off it, and the twist
        // barely turns it: a quarter of a degree a step, which the 1.4 and 2 mm
        // the chin's pad (#515) brought the root and the line forward turned
        // into six tenths of a degree the other way. Here a step of the axis
        // moves the total 11 degrees. On the agreed shape (#523) it moves it
        // 14, and rooted 0.7 out the totals read 24.1, 24.7 and 25.3 degrees,
        // still under one a step and still the wrong way, so the root stays.
        let root = root(&pad, 0.6, 0.4);
        let swept = |twist: f32| {
            let shape = ChinStyle::Braided { twist }
                .shape(&Cut::default(), Follicle::Chin, &head)
                .expect("a braid has a shape");
            let angle = |at: Vec3| (at.x - hang.x).atan2(at.z - hang.z);
            let mut total = 0.0f32;
            let mut last = angle(root.at);
            for step in 1..=32 {
                let here = angle(shape.at(&root, step as f32 / 32.0));
                let mut step = here - last;
                while step > std::f32::consts::PI {
                    step -= std::f32::consts::TAU;
                }
                while step < -std::f32::consts::PI {
                    step += std::f32::consts::TAU;
                }
                total += step;
                last = here;
            }
            total
        };
        // Monotone rather than growing in size: the rope's own convergence
        // sweeps it one way about the line and the twist sweeps it the other, so
        // the total SHRINKS as the twist grows: 63, 52 and 41 degrees for none,
        // half and all of it on #515's pad, 172, 158 and 144 on the agreed
        // shape. What the axis has to do is move the total one way, every step
        // of the way, which is what an axis means.
        assert!(
            swept(1.0) < swept(0.5) && swept(0.5) < swept(0.0),
            "the twist axis does not order a braid: {:.0}, {:.0}, {:.0} degrees",
            swept(1.0).to_degrees(),
            swept(0.5).to_degrees(),
            swept(0.0).to_degrees()
        );
    }

    #[test]
    fn a_beard_hangs_below_the_chin_it_grew_on() {
        // The other half of what a beard is, and the half a converging test
        // cannot see: it has to go DOWN. A style whose gather was the whole of
        // its motion would draw a beard that shrank into the menton.
        let head = head();
        let pad = head.pad();
        // At a full length, because what this asks is whether the style hangs
        // at all — a goatee at the shortest cut the record allows is a stubble
        // patch, and reading that as "it does not hang" is reading the fixture.
        let cut = Cut {
            length: 1.0,
            ..Cut::default()
        };
        for style in every_style() {
            let shape = style
                .shape(&cut, Follicle::Chin, &head)
                .expect("a grown style has a shape");
            let root = root(&pad, 0.6, 0.2);
            let tip = shape.at(&root, 1.0);
            assert!(
                tip.y < pad.under,
                "a {style:?} ends at {:+.1} mm, above the patch's own back edge at {:+.1} — it is \
                 not hanging at all",
                tip.y * 1000.0,
                pad.under * 1000.0
            );
        }
    }
}
