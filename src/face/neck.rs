//! The column between the jaw and the shoulders, carved rather than swept.
//!
//! **Left to the cage alone, the head sits on a stump — the cage's stump.** A
//! neck arrives from [`crate::cage`] as a swept ring of its own radius, and that
//! radius is a fraction of STATURE times girth times the frame axis, while the
//! skull above it is a fraction of stature times `head_size`. The two share
//! stature and nothing else, so a body could carry either on the other:
//! measured over an ordinary grid with no carve, the built column ran from
//! 0.65 of the skull's own width to 1.21 of it — at `head_size` −1 the neck
//! WIDER than the head, which reads as a knob on a post.
//!
//! So the column's width stops being the cage's business. What the sweep
//! provides is surface; what this decides is how much of it there is, in HEAD
//! RADII, which is what makes a mismatch impossible rather than unlikely.
//!
//! **And in the shoulders' growth** (#520). A body that has built its girdle
//! builds its neck with it, so the most this lets a column keep is the
//! skull's share grown by the girdle's own growth ([`HeadTraits::bulk`]),
//! never past one skull wide. On most such bodies the column the cage built,
//! whose radius grows with the shoulders in the plan, stands inside that and
//! is left as built.
//!
//! **It spans the junction deliberately, and that is the whole trick.** The
//! visible neck is not one region: measured on the default body, 46 mm of it is
//! head-owned surface hanging below the chin, 13 mm is the gap down to the neck
//! joint and 47 mm is the neck's own bone. `face::skull` shapes the first and
//! lets go before the rest — see `SETTLE`, which leaves a band of head
//! deliberately unshaped so it matches whatever cylinder the cage put under it.
//! A carve that started at the head's floor would therefore start BELOW the
//! neck's own narrowest point and could never put a waist where a waist goes.
//! This one is bounded by two landmarks instead — the mandible's border above
//! and the girdle's crown below — and reaches identity at both, so it composes
//! with the skull's profiles rather than fighting them.
//!
//! **And then the whole band is faired** ([`fair`]). Three systems shared
//! the mandible-to-throat skin when it was: `CHIN`'s tail, the submental
//! construction's chords (retired by #540) and [`shape`]'s narrowing. Their
//! raw seams rendered as a hanging tab, a crevasse and shelf-breaks. The
//! region is shaped by render, with the instruments re-fit after, and the
//! shape that survives that judgement is: every seam smoothed out of the
//! finished surface, one femininity-scaled laryngeal prominence raised on the
//! result.

use crate::mesh::PolyMesh;
use crate::plan::derive::humanoid::NECK_FAT;
use crate::rig::Rig;
use crate::{Vec3, Zone};

use super::skull::{HeadTraits, LARYNX, border, border_raise};
use super::smooth;

/// What a neck is worth against the skull it carries, as a fraction of the
/// built skull's own widest half-width.
///
/// **Sourced from one mannequin and corroborated from outside it, and the
/// caveat travels with the number.** The obvious derivation — measure
/// both CC0 references, as `HeadTraits`'s whole set is measured — does not
/// work here, and that was established by instrument, not assumed: the
/// male is 7,399 vertices so a fine band holds one ring or none; a ray from the
/// skull's axis is not a half-width once it leaves the skull, because a neck
/// stands behind that axis; a swept section at neck height contains the
/// trapezius as well as the neck. An instrument clear of all three reads 0.716
/// on the male, and the female's `neck_01` weights own so much shoulder that
/// her column measures WIDER below the jaw than at it. No threshold makes the
/// two files the same selection.
///
/// 0.716 is corroborated from anthropometry rather than from the other
/// mannequin: neck breadth against head breadth is about 110 mm against 152,
/// which is 0.72. Two independent routes to the same figure on a quantity where
/// the uncarved neutral body reads 0.90 is enough to author against.
///
/// Provenance: **measured on the male reference mannequin, corroborated by
/// anthropometry; the female mannequin cannot carry the measurement**.
const NECK_SKULL: f32 = 0.72;

/// What the built skull's widest half-width is worth against its own node.
///
/// [`NECK_SKULL`] is a fraction of the SURFACE's width and this converts it to
/// the rig's, so the target costs nothing to compute: measuring the built skull
/// would mean another `Skull::measure`, about 4.5 ms of a build on its own
/// (#89).
///
/// **Measured rather than assumed, and it is stable because the head's carve is
/// a set of factors on its own node.** Over a grid of `head_size`, `mass` and
/// `femininity`, the built skull's widest against `radius * scale.x` reads:
///
/// ```text
///   head_size    -1.0    0.0    +1.0
///   widest/node  0.782  0.780   0.781
/// ```
///
/// Eleven of the twelve cells land in 0.780–0.790. The twelfth is 0.823, at
/// `head_size` −1 with `mass` +1 — which is the one body in the grid whose neck
/// was WIDER than its head, so the instrument's "skull's widest" was reading
/// neck. That cell is the defect this module exists to remove.
///
/// Provenance: **measured over the parameter grid**.
const SKULL_OF_NODE: f32 = 0.781;

/// The widest the girdle's growth may let the column keep, as a fraction of
/// the built skull's widest half-width: [`NECK_SKULL`] grown by
/// [`HeadTraits::bulk`] stops here (#520).
///
/// **The skull's share is the floor, and the shoulders stand on it.**
/// [`NECK_SKULL`] is what a neck is worth against its skull on the neutral
/// body, but a body that builds its girdle builds its neck with it: review 512
/// reads ANSUR II's men at 0.77 to 0.78 of neck girth over shoulder breadth
/// in every build group, where HEAD 2d7781e read the mass-1 body at 0.69 and
/// the mass-2 body at 0.66. So the target is the skull's share grown by the
/// girdle's growth, and the carve, which only ever narrows, leaves most built
/// columns as the cage made them: the mass-1 body asks 64.9 mm of half-width,
/// stands 59.0 at its waist, and is not narrowed. On every body that has not
/// grown its girdle the target is the skull's share, as it was.
///
/// **One skull wide at most**, because a column wider than the head it carries
/// is this module's knob on a post, come back from the other side. It binds
/// from a girdle grown by 1.39, which is every mass-2 body measured. Of those
/// only the masculine corner at femininity −1.5 stands wider at its waist than
/// its skull, 75.8 mm against 72.3, and is narrowed, by 4.5%.
///
/// **Wider on a fat body** (#526). The cap grows by `1 + NECK_FAT * padding`
/// ([`NECK_FAT`], [`HeadTraits::padding`]), as the plan's neck radius does, so
/// a fat neck may stand wider than its bare skull, under a jaw that fattens
/// with it. On a body no fatter than the default it is one skull.
///
/// Provenance: **derived**: the cap is a column no wider than its skull, and
/// the growth is the plan's own girdle factor.
const NECK_CAP: f32 = 1.0;

/// How much of the run the carve takes to arrive, below each point's own
/// border, as a fraction of the whole column.
///
/// **A share of the run and not a fixed depth**, so a long neck eases in over a
/// longer distance and a short one does not take the carve as a step. Measured
/// on the uncarved column, the narrowest section sits 80 mm
/// below the head joint against a border at 55 and a girdle crown at 210, so
/// the waist is about a sixth of the way down and the ramp has to be shorter
/// than that or the neck is at its narrowest nowhere.
///
/// Provenance: **measured on the built column**.
const RAMP: f32 = 0.16;

/// Where the shoulders take the column back, in the same fractions.
///
/// The neck holds its own width from the end of [`RAMP`] down to here and then
/// lets go, so the surface between them cannot swell — which is what an unheld
/// column does: `neckaudit` counts three turns down one, swell then pinch then
/// swell, where a neck narrows into its shoulder and stops. Held, it counts
/// one.
///
/// It is also the floor of [`refine`]'s size-graded passes, for the collar's
/// sake: see the comment there.
///
/// Provenance: **tuned by render**.
const RELEASE: f32 = 0.72;

/// How much of the carve still reaches the throat, dead ahead.
///
/// **Zero would be a neck that narrows sideways and nowhere else, and one tears
/// the jaw off.** Scaling the whole section about the
/// column's axis draws the throat back with the sides while the chin in
/// front of it stays exactly where the skull's own profiles put it — so
/// the submental surface has to bridge a gap grown by about twenty
/// millimetres over the same three rows of vertices, and it folds. In the
/// normal buffer that is a cliff with a torn edge; in the lit render it is the
/// jaw shattering.
///
/// A third of it, because a throat does come in a little under a narrower neck
/// and holding it rigid leaves a flat plate where the submental hollow should
/// keep curving.
///
/// Provenance: **tuned by render, against a fold**.
const THROAT_HOLD: f32 = 0.33;

/// How much of the carve's fore-and-aft pull still reaches the nape, dead
/// behind: [`THROAT_HOLD`]'s twin at the back of the column.
///
/// **The whole pull drew the nape in under the skull as a ledge** (#517).
/// Taken in fore and aft as far as the sides are taken in laterally, the back
/// of the re-meshed column stepped in under the occiput, and on rows 19 mm
/// apart the step rendered as a row of dark teeth across the back of the neck.
/// No split of the rows took it out and a height-only split drew it sharper:
/// the step was in the shape, not the mesh. Eased in over half the run instead
/// of [`RAMP`] it was a slope, but a slope that still moved the nape forward
/// of the agreed tree. Held at three tenths behind, the back's line stays 2.6
/// to 6.1 mm RMS from the agreed tree's on five bodies, from a third of a head
/// radius below the joint to 1.6, the hollow under the skull sits 0.80 to 1.15
/// radii down where the agreed tree has it at 0.75 to 1.35, and
/// `the_nape_has_no_ledge` reads at most
/// 1.1 mm of overhang and 11.6 degrees of bend where the agreed tree read
/// 1.1 mm and 13. Blended by the square of the aft cosine, as the throat's
/// hold is by the fore, so the sides keep the whole pull.
///
/// Provenance: **tuned by render**, against 0.4 and 0.5, **measured** against
/// the agreed tree's profile.
const NAPE_HOLD: f32 = 0.3;

/// Where the shoulders take the column back dead behind, in [`RELEASE`]'s
/// fractions: the fore-and-aft pull lets go from here down.
///
/// **The back of the column is where the trapezius rises into it** (#517), and
/// a pull held down to [`RELEASE`] has to let go over the last quarter of the
/// run, which on the re-meshed rows turned the collar into a ledge. Letting go
/// from a third of the way down spreads it over the rest of the run. Blended by
/// the square of the aft cosine, so the sides and the throat keep [`RELEASE`],
/// which is where the lateral narrowing has to hold.
///
/// Provenance: **tuned by render**, against 0.40 and 0.45.
const NAPE_RELEASE: f32 = 0.35;

/// How far the nape cuts in under the occiput, as a fraction of the column's
/// own radius at that height.
///
/// **The other half of what reads as a stump, and it is the BACK.** With no
/// undercut at all the occiput runs straight down into the column and the
/// silhouette from behind is one tube from crown to shoulders — the head has no
/// bottom. Nothing else cuts it: `OCCIPUT` ends at zero below the head joint
/// (#517), so this draws the whole hollow, on the head's surface and the
/// neck's alike, arriving over [`RAMP`] as the carve does.
///
/// **A fifth, where it was a seventh** (#517): with the back held at
/// [`NAPE_HOLD`] the carve no longer takes the nape in, and this is what is
/// left to draw the hollow.
///
/// Provenance: **tuned by render**, against 0.14.
const NAPE_CUT: f32 = 0.20;

/// How far down the column the nape's cut has faded out, in the same fractions.
///
/// A nape is a hollow under the skull, not a groove down the whole neck: it has
/// to be gone well before the shoulders or the column reads pinched from behind
/// rather than undercut.
///
/// Provenance: **tuned by render**.
const NAPE_FADE: f32 = 0.55;

/// Where the column is measured, as a fraction of the way from the mandible's
/// border down to the girdle's crown.
///
/// The waist: far enough below the border that the jaw's own mass is out of the
/// section, and well above the shoulders. [`RAMP`] has the carve at full
/// strength by here, so this is the height whose width the carve actually sets
/// and the honest place to read what it has to work with.
///
/// Provenance: **measured on the built column** — the narrowest section
/// sits 80 mm below the head joint against a border at 55 and a girdle crown at
/// 210, which is about a sixth of the way down.
const WAIST: f32 = 0.18;

/// How far either side of the waist a vertex still counts, in the same
/// fractions.
///
/// Wide enough that a ring always lands inside it — the constraint any
/// height-window here must respect: the column's rings are about 8 mm apart before
/// refinement and a window narrower than that reports the tessellation. A tenth
/// of a run about 90 mm long is 9 mm either side.
const WINDOW: f32 = 0.10;

/// How much wider than the carved waist the column may stand by the release,
/// as a share of the waist's width, before the carve takes a section in.
///
/// **One factor narrows the column evenly, and the column is not even**
/// (#517). The waist reading sets how far the whole column comes in, but
/// below the waist the section steps out where the skull's shaping hands the
/// surface over to the neck, at a depth the rig fixes in head radii, and an
/// even narrowing carries the step down with it: on the refined column it
/// rendered as a soft shoulder down the side of the neck, plainest on the long
/// necks. A second reading at the release helped only where the release fell
/// at the hand-over. So below the waist every section is read for itself, and
/// one that stands wider than a smooth taper is taken in to it. The taper
/// grows from the carved waist by this share, in the square of the way down so
/// it leaves the waist level, and never stands wider than the straight line to
/// the release's own carved width. A column already inside it is left as the
/// waist reading leaves it.
///
/// Provenance: **tuned by render**, against 0.05.
const SECTION_TAPER: f32 = 0.10;

/// How far apart the sections [`SECTION_TAPER`] reads are, in head radii.
///
/// Each one is exact, read where the column's edges cross its depth, so the
/// step only has to resolve the taper and the step it takes in: a fiftieth of
/// the head's radius is several times finer than the refined rows.
const SECTION_STEP: f32 = 0.02;

/// How many of [`PASSES`] split the neck's own faces whatever their size.
///
/// **A carve cannot draw a curve on a surface with no rows to hold it.**
/// `refine_face` rejects every face whose nearest
/// bone is not the head's, so without this pass the column arrives at the base
/// subdivision: the
/// midline throat measures as a POLYLINE with runs of exactly zero turn eleven
/// millimetres long, and the waist and the nape this module authors would be
/// drawn between rows that far apart — read on screen as the sides of the
/// neck and the throat simply not being smooth, which is what it is.
///
/// Runs BEFORE the carve and before `shape_skull`, for the reason `refine_face`
/// runs before shaping: splitting first samples the shape finely, and splitting
/// after subdivides the facets of a shape already drawn.
const REFINEMENT: usize = 1;

/// How far past the column's own span the refinement reaches, as a share of it.
///
/// A resolution boundary is a curvature spike wherever the surface is curved,
/// so the split has to finish somewhere the carve is not working.
/// Below, that is inside the shoulder, where the release has already returned
/// the surface to the cage's own; above, it is inside the head, whose faces
/// the split takes only while they are coarser than [`CELL`], so where
/// `refine_face` has been it adds nothing.
const MARGIN: f32 = 0.05;

/// How many passes the column's split makes in all: [`REFINEMENT`]'s over
/// the neck's own faces, then as many more as a face still coarser than
/// [`CELL`] needs.
///
/// **The column arrives at three resolutions, and one pass kept all three**
/// (#517). Under the jaw the face's own passes end two splits finer than the
/// neck below them, the neck's bone got [`REFINEMENT`], and the head-owned
/// surface at the sides and the nape, which neither took, came down at the
/// base subdivision: crude cells behind the ear, a valence-16 pole where the
/// flank's passes end, and one straight edge 67 mm long down the nape. Two
/// passes bring the coarse side of every step down to [`CELL`].
///
/// **The passes after [`REFINEMENT`]'s halve the back's tall cells instead of
/// quartering them** (#525): see [`HALVE_BEHIND`].
///
/// Provenance: **tuned by render**.
const PASSES: usize = 2;

/// The largest a cell of the column may stay, as its longest edge in head
/// radii: a face in the split's window still longer than this is split again,
/// up to [`PASSES`].
///
/// **By size, because the steps between the column's resolutions are what
/// render** (#517). A uniform pass keeps every step and doubles the cost of
/// the fine side; a size test splits only the coarse side, and
/// [`PolyMesh::refine_curved_graded`] meets the finer neighbour corner for
/// corner instead of fanning slivers out of the corners it fed.
///
/// Provenance: **tuned by render**.
const CELL: f32 = 0.15;

/// How far behind the neck's axis a face of the head must stand for the split
/// to take it above the head joint, as the cosine of its azimuth aft.
///
/// **The back of the head is the nape's ceiling, and it arrived coarse**
/// (#517). Above the window the head is `refine_face`'s, and its passes are
/// drawn for the face: the occiput came down to the nape coarser than the
/// column under it, and the nape's cut drew pleats on it. Coarse head
/// faces behind this cosine are split once wherever they stand, and a second
/// time below the head joint, which is where the nape's hollow is drawn: one
/// pass left a zigzag band across seed 42's nape, two give an even grid from
/// the scalp to the neck, and higher up the scalp a second pass only buys
/// triangles under the hair. Widened, the band made seed 42 worse.
///
/// **Below the joint the split takes the head's coarse faces whatever their
/// azimuth.** Ahead of this cosine the side of the head under the ear came
/// down as faces of six to twelve corners and 34 mm across, half to
/// four-fifths of a head radius below the joint, and fanned into triangles
/// they creased 86 to 97 degrees: a row of teeth down the side of the neck on
/// the heavy body. Split, the heavy body's skin costs 452 triangles more and
/// the default body's 332.
///
/// Provenance: **tuned by render**.
const BEHIND: f32 = 0.30;

/// How far ahead of the neck's axis a face of the head may stand and still be
/// split in the window, as the cosine of its azimuth ahead.
///
/// **Under the chin the head's faces are the face's** (#517). The window reaches
/// up under the jaw, where `refine_face` has drawn the face's own rows and the
/// face's chart is laid, and on the slider body whose neck zone reaches the
/// lower lip (rc8) splitting the head's coarse faces there put a chin face
/// outside the face's chart. Ahead of this cosine the window leaves the head's
/// faces as they came; the sides and the nape, which are what the split is for,
/// stand behind it.
///
/// Provenance: **measured** against `a_person_s_face_is_one_island_laid_once`.
const AHEAD: f32 = 0.7;

/// How far behind the neck's axis a cell must stand for the passes after
/// [`REFINEMENT`]'s to halve it down its length instead of quartering it, as
/// the cosine of its azimuth aft (#525).
///
/// **Two quarterings gave the back of the neck more columns than it turns
/// through.** The back arrives in cells about three times as tall as they are
/// wide, and a quartering keeps that: after both passes the default body's back
/// ran 6.5 mm across by 19 mm down, and the dearest bald body's (seed 2 lean
/// thin tall at frame 0) 12 mm by 44, each column turning about 6 degrees round
/// the neck, where the trunk and the limbs turn 8 to 21 an edge. Halved down
/// its length in the second pass instead
/// ([`PolyMesh::refine_curved_graded_along`]), a cell keeps its rows and gives
/// back half its columns. The nape renders as it did, lit and bald, on the
/// default body, both ends of the frame axis, seeds 3 and 21 and both of the
/// sweep's dearest corners, and the zigzag row where the back of the column met
/// the shoulders' coarser cells is gone.
///
/// **Behind this cosine and no further round.** Toward the sides the halving
/// moved the corner a many-cornered face on the side of the dearest body's neck
/// is fanned from (a face the column already had, #499's slivers), and the fan
/// read as a wedge in the wireframe and in the shading. It still showed at
/// 0.3, and not at this cosine.
///
/// It takes 144 triangles off the default body's skin, and 176 off the dearest
/// bald body's and the dearest corner's (the same seed, long broad).
///
/// Provenance: **tuned by render**, against 0.3 and every azimuth.
const HALVE_BEHIND: f32 = 0.6;

/// Gives the column enough surface to carry the shape [`shape`] draws on it.
///
/// Does nothing to a body with no head or no neck, or to one whose plan does not
/// call its head human (#365) — the same three cases the carve itself declines.
#[must_use]
pub fn refine(mesh: &PolyMesh, rig: &Rig, traits: &HeadTraits) -> PolyMesh {
    let Some(bounds) = span(rig, traits) else {
        return mesh.clone();
    };
    let (top, bottom, joint, radius) = bounds;
    let reach = (bottom - top) * MARGIN;
    // **No size-graded split below the release, for the collar's sake**
    // (#517). There the carve has handed the surface back to the cage, and
    // `dress::garment::close` fills any face that shares two edges with the
    // claim: a face that took a finer neighbour's midpoints meets a straight
    // hem on two edges, so each resolution step near the collar let the fill
    // climb a row (#353), and the top rose onto the head on lean bodies.
    let floor = top + (bottom - top) * RELEASE;
    // How far round the neck's own axis a face stands, as the cosine of its
    // azimuth aft: "behind" as `shape` reads it.
    let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
        return mesh.clone();
    };
    let axis = rig.joints[neck].position;
    let aft = |at: Vec3| {
        let across = Vec3::new(at.x - axis.x, 0.0, at.z - axis.z);
        let far = across.length();
        if far > f32::EPSILON {
            -across.z / far
        } else {
            0.0
        }
    };
    let mut refined = mesh.clone();
    for pass in 0..PASSES {
        let selected: Vec<bool> = (0..refined.face_count())
            .map(|face| {
                let at = refined.face_centroid(face);
                let depth = (joint - at.y) / radius;
                let zone = rig.joints[rig.nearest_bone(at).joint].zone;
                let coarse = || longest_edge(&refined, face) > CELL * radius;
                // Above the window, the head alone: its back once wherever
                // it stands, and all of it below the head joint. See
                // `BEHIND`.
                if depth <= top - reach {
                    return zone == Zone::Head
                        && (depth > 0.0 || (pass == 0 && aft(at) > BEHIND))
                        && coarse();
                }
                // Not the head's faces under the chin: see `AHEAD`.
                if zone == Zone::Head && -aft(at) > AHEAD {
                    return false;
                }
                if depth >= bottom + reach {
                    return false;
                }
                // **By size, and the head's faces too** (#517). This pass was
                // first written to go by depth and not by zone, so that the
                // throat under the jaw, which is head-owned, would not keep
                // its eleven-millimetre facets (#176), and then it skipped
                // every head-owned face anyway: the band below the jaw at the
                // sides and the nape came down at the base subdivision. Now
                // the neck's own faces are split `REFINEMENT` times whatever
                // their size, and any face in the window while it is coarser
                // than `CELL`: where `refine_face` has been, the head's faces
                // are finer than that already, which keeps this from the
                // uniform pass over the head that #176 measured at more than
                // twice the body.
                //
                // The chest stays out: the shoulder's own mass is the
                // girdle's business, and the band below samples it.
                let graded = depth < floor && coarse();
                match zone {
                    Zone::Chest => false,
                    Zone::Head => graded,
                    _ => pass < REFINEMENT || graded,
                }
            })
            .collect();
        // The passes after the neck's own halve the back's tall cells: see
        // `HALVE_BEHIND`. Down the column is the world's up at rest, the axis
        // the window's depths are read along.
        refined = if pass < REFINEMENT {
            refined.refine_curved_graded(&selected)
        } else {
            let halve: Vec<bool> = (0..refined.face_count())
                .map(|face| aft(refined.face_centroid(face)) > HALVE_BEHIND)
                .collect();
            refined.refine_curved_graded_along(&selected, &halve, Vec3::Y)
        };
    }

    // **The shoulder band, split LINEARLY, and the distinction is a streak
    // across the chest** (#302). The trapezius is drawn on chest-zone surface
    // the column's own pass excludes, and at the base subdivision the
    // shoulder's top is facets two to three centimetres wide — a slope drawn
    // across those is a polygon. But `refine_curved` lifts its new vertices
    // onto the tangent planes of the corners they come from, and along the
    // edge of a selection those lifted midpoints bulge out of the unrefined
    // neighbour's plane: the band's lower edge crossed the curved chest front
    // and rendered as a pair of diagonal creases under the throat. The fill
    // is the curvature this band is for, so the split only has to add
    // sampling, and a linear split's boundary is invisible by construction —
    // a midpoint on the chord is on the neighbour's edge already.
    if let Some(band) = shoulder_band(rig) {
        for _ in 0..REFINEMENT {
            let selected: Vec<bool> = (0..refined.face_count())
                .map(|face| {
                    let at = refined.face_centroid(face);
                    rig.joints[rig.nearest_bone(at).joint].zone == Zone::Chest && band(at)
                })
                .collect();
            refined = refined.refine(&selected);
        }
    }
    refined
}

/// The column's span, its head joint's height and the head's radius.
///
/// One definition, read by both [`refine`] and [`shape`], because a split that
/// covered a different run from the carve would put a resolution boundary in
/// the middle of the carve's own curvature — the one place it must not go.
fn span(rig: &Rig, traits: &HeadTraits) -> Option<(f32, f32, f32, f32)> {
    if !rig.anatomy.human_head() {
        return None;
    }
    let &head = rig.in_zone(Zone::Head).first()?;
    let &neck = rig.in_zone(Zone::Neck).first()?;
    let parent = rig.joints[neck].parent?;
    let radius = rig.joints[head].radius;
    if radius <= f32::EPSILON {
        return None;
    }
    let joint = rig.joints[head].position.y;
    let top = -border(rig, head, traits, 1.0) / radius;
    let bottom = (joint - rig.joints[parent].position.y - rig.joints[parent].radius) / radius;
    (bottom - top > f32::EPSILON).then_some((top, bottom, joint, radius))
}

/// How far under the head joint the mandible's border runs over `point`, in
/// head radii: `skull::border` at the point's own azimuth about the HEAD
/// joint.
///
/// **The head joint's azimuth, not the column's** (#516). `skull::jaw` draws
/// the border about the head joint, and the neck joint the column is carved
/// about stands 19 to 30 mm straight behind it on every body probed. Read
/// about the neck joint, a point at the side of the jaw faces further forward
/// than it does on the skull, so the border came out as much as 16 to 26 mm
/// lower there (under a millimetre dead ahead, and none behind the ear), and
/// the strip between the two lines got neither [`fair`] nor [`shape`]: on
/// each of ten rolled bodies, 48 to 110 column vertices within 15 mm under
/// the jawline's sides kept a fairing weight of zero, and the strip rendered
/// as a band of lumps under the jaw. The column's own shaping, the narrowing
/// and its holds at the throat and the nape, stays about the column's axis:
/// only where the face's shaping ends is read in the face's frame.
///
/// Dead on the head's axis counts as dead ahead, which keeps the border at
/// the menton there.
fn border_depth(rig: &Rig, head: usize, traits: &HeadTraits, point: Vec3) -> f32 {
    let joint = rig.joints[head].position;
    let across = Vec3::new(point.x - joint.x, 0.0, point.z - joint.z);
    let reach = across.length();
    let facing = if reach <= f32::EPSILON {
        1.0
    } else {
        across.z / reach
    };
    -border(rig, head, traits, border_raise(facing)) / rig.joints[head].radius
}

/// The longest edge of one face of `mesh`, in metres.
fn longest_edge(mesh: &PolyMesh, face: usize) -> f32 {
    let corners = &mesh.faces[face];
    (0..corners.len())
        .map(|at| {
            let from = mesh.positions[corners[at] as usize];
            let to = mesh.positions[corners[(at + 1) % corners.len()] as usize];
            from.distance(to)
        })
        .fold(0.0, f32::max)
}

/// The column's widest half-width off `axis`, at depths [`SECTION_STEP`]
/// apart from `waist` down to `bottom`, read where its edges cross each depth;
/// zero at a depth no edge crosses.
///
/// **Edges and not vertices**: a maximum over a band of vertices reports
/// where the rings fall, which is why the waist is read through one wide
/// window (#176), while an edge that crosses a depth is the surface at that
/// depth on any tessellation. The column is the surface the head and the neck
/// own, without the chest's, whose shoulder is wider than any neck.
fn sections(
    mesh: &PolyMesh,
    rig: &Rig,
    axis: f32,
    depth: impl Fn(Vec3) -> f32,
    waist: f32,
    bottom: f32,
) -> Vec<f32> {
    let samples = ((bottom - waist) / SECTION_STEP).ceil().max(1.0) as usize + 1;
    let mut widths = vec![0.0f32; samples];
    let column: Vec<bool> = mesh
        .positions
        .iter()
        .map(|&point| {
            matches!(
                rig.joints[rig.nearest_bone(point).joint].zone,
                Zone::Head | Zone::Neck
            )
        })
        .collect();
    for face in &mesh.faces {
        for corner in 0..face.len() {
            let (a, b) = (
                face[corner] as usize,
                face[(corner + 1) % face.len()] as usize,
            );
            if !(column[a] && column[b]) {
                continue;
            }
            let (from, to) = (mesh.positions[a], mesh.positions[b]);
            let (start, end) = (depth(from), depth(to));
            let (shallow, deep) = (start.min(end), start.max(end));
            if deep < waist || shallow > bottom || deep - shallow <= f32::EPSILON {
                continue;
            }
            let first = ((shallow - waist) / SECTION_STEP).ceil().max(0.0) as usize;
            let last = (((deep - waist) / SECTION_STEP).floor() as usize).min(samples - 1);
            for (sample, widest) in widths.iter_mut().enumerate().take(last + 1).skip(first) {
                let at = waist + sample as f32 * SECTION_STEP;
                let along = (at - start) / (end - start);
                let x = from.x + (to.x - from.x) * along;
                *widest = widest.max((x - axis).abs());
            }
        }
    }
    widths
}

/// Narrows the column between the jaw and the shoulders, in place.
///
/// Runs after [`super::shape_skull`], on the same mesh, and does nothing to a
/// body with no head or no neck — or to one whose plan does not call its head
/// human (#365), for the reason the skull's own shaping bails: this is a human
/// column and a creature's is its own shape.
pub fn shape(mesh: &mut PolyMesh, rig: &Rig, traits: &HeadTraits) {
    if !rig.anatomy.human_head() {
        return;
    }
    let Some(&head) = rig.in_zone(Zone::Head).first() else {
        return;
    };
    let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
        return;
    };
    let Some(parent) = rig.joints[neck].parent else {
        return;
    };
    let radius = rig.joints[head].radius * rig.joints[head].scale.x;
    if radius <= f32::EPSILON {
        return;
    }

    // The column's own axis. A neck leans back, so the section it is carved
    // about is not the head's — measured off the neck joint, which is where the
    // plan put the lean. The mandible's border that bounds the carve above is
    // the head's, and is read about the head joint: see `border_depth`.
    let axis = rig.joints[neck].position;
    let joint = rig.joints[head].position;

    // The frame every depth below is measured in: head radii under the head
    // joint, with no remap. It has to be azimuth-free, because the ceiling this
    // carve is bounded by is NOT — see [`super::skull::border`] — and a band
    // table indexed by a moving landmark is a table whose rows mean different
    // things at different azimuths.
    let depth = |point: Vec3| (joint.y - point.y) / rig.joints[head].radius;
    // Where the carve has finished: the girdle's crown, which is where the
    // shoulder mass starts and where this must already be identity.
    let bottom = depth(Vec3::new(
        0.0,
        rig.joints[parent].position.y + rig.joints[parent].radius,
        0.0,
    ));
    // Where it can begin: the HIGHEST the mandible's border ever gets, which is
    // out at the angle of the jaw. Nothing above this is ever touched at any
    // azimuth, so the band table can start here.
    let top = depth(Vec3::new(
        0.0,
        joint.y + border(rig, head, traits, 1.0),
        0.0,
    ));
    if bottom - top <= f32::EPSILON {
        return;
    }

    // How far round the column a point is, about the column's own axis.
    let round = |point: Vec3| {
        let across = Vec3::new(point.x - axis.x, 0.0, point.z - axis.z);
        let reach = across.length();
        if reach <= f32::EPSILON {
            return (0.0, 0.0, 0.0);
        }
        (
            across.z / reach,
            (across.x / reach).abs(),
            (-across.z / reach).max(0.0),
        )
    };

    // What the sweep produced, band by band: the widest the section gets, taken
    // as the largest lateral offset in the band. A maximum over a band is the
    // right statistic for an envelope and the wrong one for a profile — see
    // `Skull::measure`, which bins the same way and says so — and the carve
    // wants the envelope.
    let mine = owned(mesh, rig);
    // What the skull alone allows, and what the shoulders let the column keep
    // on top of it (#520): the skull's share grown by the girdle's own growth,
    // never less than the skull's share and never wider than the skull, or on
    // a fat body than the skull grown by its fat (#526). See `NECK_CAP`.
    let held = NECK_SKULL * SKULL_OF_NODE * radius;
    let cap = NECK_CAP * (1.0 + NECK_FAT * traits.padding);
    let want = (NECK_SKULL * traits.bulk.max(1.0)).min(cap) * SKULL_OF_NODE * radius;
    let run = bottom - top;

    // **How much this column has to come in, as ONE number** (#176). The first
    // version measured a band table — the widest lateral offset in each of
    // twenty-four slices — and scaled every height toward the target by its own
    // band. It read as noise, because a maximum over a band of a coarse quad
    // tube reports where the RINGS fall and not where the surface is: measured
    // on the default body, adjacent 3.7 mm bands came back 52, 60, 43, 53, 57,
    // 59 mm and two of the twenty-four held no vertex at all. `Skull::measure`
    // and `examples/headaudit` both carry the same warning in their own words,
    // and this divided by it, so every one of those swings became a step in the
    // surface.
    //
    // One window, one number, no table. The column's width varies slowly enough
    // over the waist that a single reading describes it, and a factor built
    // from one number is smooth in height by construction rather than by being
    // filtered afterwards.
    let waist = top + run * WAIST;
    let at_waist = mesh
        .positions
        .iter()
        .zip(&mine)
        .filter(|(point, mine)| **mine && (depth(**point) - waist).abs() < run * WINDOW)
        .fold(0.0f32, |wide, (point, _)| {
            wide.max((point.x - axis.x).abs())
        });
    // Only ever narrower. A column already inside the target is a small head on
    // a slender neck, and inflating it to meet a ratio would be this module
    // causing the defect it exists to remove.
    let narrow = 1.0 - (want / at_waist.max(f32::EPSILON)).min(1.0);

    // **Below the waist, every section read for itself** (#517): see
    // `SECTION_TAPER`. The lateral narrowing at each depth is the waist's, or
    // more where the section stands wider than the taper allows. That applies
    // to a column the waist reading leaves alone too, which is why nothing
    // returns early here any more: a slender neck can still carry the step.
    let root = top + run * RELEASE;
    let widths = sections(mesh, rig, axis.x, depth, waist, bottom);
    let width_at = |at: f32| {
        let last = widths.len() - 1;
        let place = ((at - waist) / SECTION_STEP).clamp(0.0, last as f32);
        let below = (place.floor() as usize).min(last.saturating_sub(1));
        let (upper, lower) = (widths[below], widths[(below + 1).min(last)]);
        // A depth no edge of the column crosses has no width to correct.
        if upper <= 0.0 || lower <= 0.0 {
            return 0.0;
        }
        upper + (lower - upper) * (place - below as f32).clamp(0.0, 1.0)
    };
    let achieved = at_waist * (1.0 - narrow);
    let root_width = width_at(root) * (1.0 - narrow);
    let target = |at: f32| {
        let down = (at - waist) / (root - waist).max(f32::EPSILON);
        let taper = achieved * (1.0 + SECTION_TAPER * down * down);
        if root_width <= f32::EPSILON {
            return taper;
        }
        taper.min(achieved + (root_width - achieved) * down)
    };
    let narrow_at = |at: f32| {
        let have = width_at(at);
        if at <= waist || have <= f32::EPSILON {
            return narrow;
        }
        narrow.max(1.0 - target(at) / have)
    };
    // The nape's cut belongs to a column the carve narrows: a slender one had
    // none before the sections were read, and keeps none. Slender against the
    // SKULL's share, not against the shoulders' (#520): a column the shoulders
    // let stand wider is still one the skull would narrow. Keyed to what the
    // carve takes in, the default body's hollow under the occiput went between
    // mass 0 and mass 1, all at once, where the carve stopped narrowing.
    let nape = if at_waist > held { NAPE_CUT } else { 0.0 };

    for (point, mine) in mesh.positions.iter_mut().zip(&mine) {
        if !*mine {
            continue;
        }
        let at = depth(*point);
        if at < top || at > bottom {
            continue;
        }
        let (facing, _, behind) = round(*point);
        // Below this point's OWN border, and nothing above it moves. The ramp
        // is a share of the whole run rather than a fixed depth, so a long neck
        // eases in over a longer distance and a short one does not have the
        // carve arrive as a step.
        let under = at - border_depth(rig, head, traits, *point);
        // In below its own border, held through the waist, and out again into
        // the shoulders. Both edges are smoothsteps, so the carve arrives and
        // leaves with zero slope and puts no curvature spike at either end.
        let release = smooth((bottom - at) / (run * (1.0 - RELEASE)));
        let arrive = smooth(under / (run * RAMP));
        let hold = arrive * release;
        // Behind, the fore-aft pull lets go higher up the column: see
        // `NAPE_RELEASE`.
        let let_go = RELEASE + (NAPE_RELEASE - RELEASE) * behind * behind;
        let hold_back = arrive * smooth((bottom - at) / (run * (1.0 - let_go)));
        if hold <= 0.0 && hold_back <= 0.0 {
            continue;
        }
        let factor = 1.0 - narrow_at(at) * hold;
        let factor_back = 1.0 - narrow * hold_back;

        // **The narrowing is LATERAL, and the throat is nearly held** (#175).
        // Scaling the whole section about the column's axis drew the throat
        // back with the sides while the chin in front of it did not move, and
        // the submental surface had to bridge a gap that had grown by twenty
        // millimetres over the same three rows: it folded, and rendered as a
        // cliff with a torn edge under the jaw. That is also the honest reading
        // of what `have` measured, which is a lateral half-width and not a
        // radius. A throat's fore-aft line is the larynx's and the jaw's
        // business; what is wrong with this column is how WIDE it is.
        let ahead = facing.max(0.0);
        let across = point.x - axis.x;
        let fore = point.z - axis.z;
        // The nape, which is the same carve asked of the back alone. Squared in
        // the aft cosine, so it is nothing at the throat and full behind - a
        // hollow under the skull rather than a groove down the neck.
        let cut =
            nape * behind * behind * arrive * smooth((run * NAPE_FADE - under) / (run * NAPE_FADE));
        point.x = axis.x + across * factor * (1.0 - cut);
        // Fore and aft the carve is held back at the throat and at the nape,
        // and the sides take it whole: `THROAT_HOLD` is what is left of it dead
        // ahead and `NAPE_HOLD` dead behind. It is the waist's narrowing alone:
        // the sections are lateral half-widths, which is all `SECTION_TAPER`
        // corrects. The nape's cut takes the point in whole.
        let keep = 1.0 - (1.0 - THROAT_HOLD) * ahead * ahead - (1.0 - NAPE_HOLD) * behind * behind;
        point.z = axis.z + fore * (1.0 + (factor_back - 1.0) * keep) * (1.0 - cut);
    }
}

/// How many fairing sweeps the column gets, and the pair each sweep is.
///
/// Taubin's smooth-then-unshrink pair, the same one `dress::garment` fairs a
/// hem with: the positive pass pulls each vertex toward its neighbours' mean
/// and the larger negative one restores the low frequencies, so what dies is
/// the crease and not the column's own girth.
const FAIR_PASSES: usize = 48;
const FAIR_SMOOTH: f32 = 0.5;
const FAIR_UNSHRINK: f32 = -0.53;

/// How much of the run the fairing takes to arrive below the border, and to
/// leave above the girdle, as shares of the whole column.
///
/// Tighter above than the carve's own [`RAMP`], because the fairing must not
/// reach the chin: the border is the boundary of the FACE's identity, and a
/// fairing weight that is still nonzero there planes the chin button flat.
const FAIR_IN: f32 = 0.14;

/// How far ABOVE its own border a point may still be faired, as a share of the
/// run — see the weight's comment: the border is a seam between two shaping
/// systems, and the seam is the thing being removed.
///
/// **A fiftieth, and the difference between a fiftieth and a twentieth is a
/// POINTED CHIN.** At 0.05 the fairing's unshrinking pass reaches the
/// chin's own crest and pushes it forward: measured on `examples/column`, the
/// midline crest stands 105.3 mm against the untouched body's 102.3, and the
/// render reads as a chin gone too pointy. At 0.02 the crest is
/// 102.3 again — bit for bit the untouched shape — and the jawline
/// streaks this constant exists to remove stay gone, which is the whole reason
/// it survives at all rather than going to zero.
const FAIR_OVER: f32 = 0.02;

/// [`FAIR_IN`], dead ahead of the column — see the weight's comment: under the
/// chin there is no edge for a gentle ramp to protect, and the gentleness is
/// what lets a wattle's drip survive.
const FAIR_IN_AHEAD: f32 = 0.03;

/// How far BELOW the girdle's crown the fairing still holds, dead ahead, as a
/// share of the run — see the weight's comment: the crown is a height, the
/// shoulder mass it protects is at the sides, and the drip hangs under it.
const FAIR_BELOW: f32 = 0.30;

/// The wattle pocket's shrinking passes, and how far below the border the
/// pocket reaches — see the melt's comment: a smooth prow sits inside Taubin's
/// pass-band, and only a pass that shrinks can take it down.
const MELT_PASSES: usize = 10;
const MELT_REACH: f32 = 0.30;

/// How far ABOVE the menton the melt still reaches, dead ahead, as a share of
/// the run. The chin's underside comes to a midline point — visible as a drip
/// once the wattle around it is faired away, and present under the wattle all
/// along — and the point's tip is the few millimetres of surface just above
/// the border. The chin's forward crest sits two to three centimetres higher
/// and the melt's weight is long dead there, which is what keeps this from
/// being a chin re-shape in disguise; the render across the sweep and the
/// chin's own test battery both hold it to that.
const MELT_OVER: f32 = 0.03;
const FAIR_OUT: f32 = 0.20;

/// How far the laryngeal prominence spreads up and down the throat from the
/// larynx line, as a fraction of the border-to-girdle run.
///
/// **The prominence sits on the engine's own larynx line** (#521),
/// [`LARYNX`] of the head's reach below its joint, where the jaw region lets
/// go of the throat and the head's binding hands the front of the column to
/// the neck. It sat at a tuned 0.36 of the run, which on nine bodies probed
/// is 99 to 105 mm under the head joint, on the chin's underside (the chin's
/// crest stands 84 to 92 mm under the joint, and the throat runs plumb from
/// about 120 mm down to 160), and inside the shelf `skull::shape_submental`
/// cuts there (#514), which took it off again: raised or not, the midline
/// there moved by at most 1.3 mm on femininity −2 and 0.1 mm on the seven
/// others that carry one. The larynx line is 136 to 139 mm under the joint on
/// the same bodies, and 0.66 to 0.76 of the run on them and on seed 2, whose
/// neck joint hangs 309 mm under its head's, so no one share of the run could
/// hold it.
///
/// Provenance of the spread: **tuned by render** at the old centre, and
/// judged again by render at this one on eight bodies, where it stands
/// mid-throat with the hollow under the chin's corner kept above it.
const LARYNX_SPREAD: f32 = 0.12;

/// How far across the throat the prominence reaches, in head radii.
const LARYNX_WIDTH: f32 = 0.09;

/// Fairs the column into one smooth surface.
///
/// **This is where the mandible-to-throat skin gets its shape, and it is a
/// fairing rather than another term.** Three
/// systems shared this band when it was faired: `CHIN`'s tail, the submental
/// construction's six column-chords (retired by #540) and [`shape`]'s lateral
/// narrowing. Each was individually defensible while their seams were not:
/// rendered unfaired, the region carried a hanging tab under the chin, a
/// crevasse up one side of the throat and shelf-breaks in profile, every one
/// of them a boundary between two of those systems. Tuning three systems into
/// agreement knot by
/// knot fails by moving each seam rather
/// than closing it — so the seams are faired out of the finished surface, which
/// is the operation "smooth, nicely curved" actually names.
///
/// The larynx is not raised here but on the finished throat, by [`larynx`]
/// (#521), so neither this smoothing nor the shelf under the chin can take it.
///
/// Each Taubin pair is followed by taking back what it slid every vertex that
/// hangs alone on a side of a quad, at the column's sides, across that side:
/// the pull that left three of them as a row of teeth on seed 42 (#517). Faces
/// with more corners are not held (#533), nor the vertices ahead and behind.
/// See `Hang`.
///
/// Runs before [`shape`], which narrows the faired column, does nothing to the
/// bodies [`shape`] declines, and moves vertices without adding any: the
/// budget cannot see it.
pub fn fair(mesh: &mut PolyMesh, rig: &Rig, traits: &HeadTraits) {
    if !rig.anatomy.human_head() {
        return;
    }
    let Some(&head) = rig.in_zone(Zone::Head).first() else {
        return;
    };
    let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
        return;
    };
    let Some(parent) = rig.joints[neck].parent else {
        return;
    };
    let radius = rig.joints[head].radius;
    if radius <= f32::EPSILON {
        return;
    }
    let joint = rig.joints[head].position;
    let axis = rig.joints[neck].position;
    let depth = |point: Vec3| (joint.y - point.y) / radius;
    let bottom = depth(Vec3::new(
        0.0,
        rig.joints[parent].position.y + rig.joints[parent].radius,
        0.0,
    ));
    let top = depth(Vec3::new(
        0.0,
        joint.y + border(rig, head, traits, 1.0),
        0.0,
    ));
    let run = bottom - top;
    if run <= f32::EPSILON {
        return;
    }

    // Each vertex's weight: zero at its own border and at the girdle, one
    // through the column. Computed once — the weights are a property of where
    // a vertex STARTED, and re-deriving them from positions the fairing is
    // itself moving would let the band creep.
    let mine = owned(mesh, rig);
    let weight: Vec<f32> = mesh
        .positions
        .iter()
        .zip(&mine)
        .map(|(&point, &mine)| {
            if !mine {
                return 0.0;
            }
            let at = depth(point);
            // The clip matches the widened window below, not the raw span — a
            // clip at `bottom` silently zeroed everything the front's lowered
            // release was written to reach, which is exactly where the drip
            // hung (the probe read the smoothsteps at 1.000 and the stored
            // weight at 0.000, and this line was the difference).
            if at < top - run * FAIR_OVER || at > bottom + run * FAIR_BELOW {
                return 0.0;
            }
            let across = Vec3::new(point.x - axis.x, 0.0, point.z - axis.z);
            let reach = across.length();
            let under = at - border_depth(rig, head, traits, point);
            // The ramp starts a little ABOVE each point's own border, because
            // the border itself is a seam: `shape_skull` owns the surface up
            // to it and this band below, and a weight that is exactly zero
            // there preserves every artefact the two systems disagree by,
            // which rendered as streaks along the jawline. The head above the
            // ramp's start is untouched, and the weight where the chin's own
            // curvature lives is a few percent — shading noise dies, the
            // jawline's large-scale shape cannot.
            //
            // **And it arrives fastest dead ahead.** The gentle ramp exists to
            // protect an edge — the mandible line the profile view is judged
            // by — and dead ahead under the chin there is no edge to protect:
            // the chin's crest is above the border, and what lives just below
            // it on the midline was the hanging wattle's last remnant, a
            // pointed drip that survived every pass at ramp-zone weight. The
            // ahead cosine collapses the ramp there and leaves it whole at the
            // sides.
            let ahead = if reach <= f32::EPSILON {
                0.0
            } else {
                (across.z / reach).max(0.0)
            };
            let arrive = FAIR_IN - (FAIR_IN - FAIR_IN_AHEAD) * ahead * ahead;
            // And the release lets go LOWER dead ahead, for the mirrored
            // reason: the release protects the girdle's own mass, which is the
            // shoulders — at the sides. Dead ahead at the crown's height there
            // is only the pit of the throat, and the wattle's drip hung BELOW
            // the crown on a short masculine neck, which put it in this fade's
            // dead zone: probed at weight 0.000 while every knob above it read
            // 0.3 to 0.8, which is why it survived forty-eight passes intact.
            let release = bottom + run * FAIR_BELOW * ahead * ahead;
            smooth((under + run * FAIR_OVER) / (run * (arrive + FAIR_OVER)))
                * smooth((release - at) / (run * FAIR_OUT))
        })
        .collect();
    if weight.iter().all(|&w| w <= 0.0) {
        return;
    }

    let around = neighbours(mesh);
    // Each Taubin pair, then every vertex hanging alone on a side held to it,
    // at the column's sides: see `Hang` and `HOLD_AHEAD`. Found before
    // anything moves them, while each still lies on its side.
    let hangs = hangs(mesh, axis);
    for _ in 0..FAIR_PASSES {
        taubin(mesh, &around, &weight, 1);
        hold(mesh, &hangs, &weight);
    }

    // **The wattle's pocket, melted rather than faired** — and the distinction
    // is the whole finding. The drip under the chin survived forty-eight
    // Taubin passes AT FULL WEIGHT (probed: weight 0.998–1.000 on its own
    // vertices), because it is not a crease: it is a smooth rounded prow, and
    // smooth-then-unshrink preserves smooth shapes by construction — that is
    // its pass-band, and the reason it is safe to run over the whole column.
    // Removing a smooth protrusion needs the shrinking Laplacian that Taubin
    // exists to avoid, so the pocket dead ahead and just below the border gets
    // a few passes of it, confined by the same azimuth logic as everything
    // else here: `ahead²` keeps it off the jawline, the ramp keeps it off the
    // chin above and the throat below.
    let pocket: Vec<f32> = mesh
        .positions
        .iter()
        .zip(&mine)
        .map(|(&point, &mine)| {
            if !mine {
                return 0.0;
            }
            let at = depth(point);
            let across = Vec3::new(point.x - axis.x, 0.0, point.z - axis.z);
            let reach = across.length();
            if reach <= f32::EPSILON {
                return 0.0;
            }
            let ahead = (across.z / reach).max(0.0);
            let under = at - border_depth(rig, head, traits, point);
            ahead
                * ahead
                * smooth((under + run * MELT_OVER) / (run * (0.04 + MELT_OVER)))
                * smooth((run * MELT_REACH - under) / (run * 0.12))
        })
        .collect();
    if pocket.iter().any(|&w| w > 0.0) {
        for _ in 0..MELT_PASSES {
            relax(mesh, &around, &pocket, FAIR_SMOOTH);
            hold(mesh, &hangs, &pocket);
        }
    }
}

/// How far from the larynx line the prominence is still raised, as the sum of
/// the squared distances in [`LARYNX_SPREAD`]s and [`LARYNX_WIDTH`]s that the
/// bump's exponent reads: past it the bump has fallen to a nine-millionth of
/// its height (e^−16), and the vertex's bone is not even looked up.
const LARYNX_REACH: f32 = 16.0;

/// Raises the laryngeal prominence on the finished throat (#521).
///
/// A bump in height and in breadth, pushed dead forward: the throat's own
/// normal leans with the column, and pushing along it would smear the
/// prominence up the underside of the jaw. Its amplitude is
/// [`HeadTraits::larynx`], the frame axis's: prominent at the masculine end,
/// absent at the feminine. It stands on the engine's own larynx line (see
/// `LARYNX_SPREAD`).
///
/// **Last on the throat, after the shelf under the chin, and that order is the
/// fix.** `skull::shape_submental` lets the skin fall from the chin's crest to
/// the throat's reach at the shelf's floor, and on a person that floor IS the
/// larynx line: the floor stands `SETTLED · SETTLE` = 0.837 of the head's
/// reach below its joint, the line 0.84, under a millimetre apart. Raised in
/// [`fair`], before the shelf, the prominence lifted the shelf's floor by its
/// own height, and the throat of a femininity −2 body stood 5 to 6 mm forward
/// all the way from the corner under the chin, 116 mm below the head joint,
/// down to the prominence at 139, where the bump itself had fallen to a
/// twentieth 19 mm above its centre: a thick throat, not a prominence. Below
/// the centre, where the shelf does not reach, it fell as written.
///
/// After [`fair`] too, so the smoothing cannot eat it: the same ordering
/// reason the hem smooths before the rim is built. And after
/// `skull::shape_chin_pad`, so neither search for the chin walks up over it.
///
/// Does nothing to a head that is not a person's, nor to a body with no neck,
/// and moves vertices without adding any: the budget cannot see it.
pub fn larynx(mesh: &mut PolyMesh, rig: &Rig, traits: &HeadTraits) {
    if !rig.anatomy.human_head() {
        return;
    }
    let Some(&head) = rig.in_zone(Zone::Head).first() else {
        return;
    };
    let Some(&neck) = rig.in_zone(Zone::Neck).first() else {
        return;
    };
    let Some(parent) = rig.joints[neck].parent else {
        return;
    };
    let radius = rig.joints[head].radius;
    let stand = traits.larynx * radius;
    if radius <= f32::EPSILON || stand <= 0.0 {
        return;
    }
    // The column's run as [`fair`] measures it, from the mandible's border
    // dead ahead down to the girdle's crown, in head radii below the joint.
    let joint = rig.joints[head].position;
    let axis = rig.joints[neck].position;
    let depth = |point: Vec3| (joint.y - point.y) / radius;
    let bottom = depth(Vec3::new(
        0.0,
        rig.joints[parent].position.y + rig.joints[parent].radius,
        0.0,
    ));
    let top = depth(Vec3::new(
        0.0,
        joint.y + border(rig, head, traits, 1.0),
        0.0,
    ));
    let run = bottom - top;
    if run <= f32::EPSILON {
        return;
    }
    // Centred on the larynx line, in the run's own fractions: see
    // `LARYNX_SPREAD`.
    let larynx = (LARYNX * (joint.y - axis.y) / radius - top) / run;
    for point in &mut mesh.positions {
        let at = depth(*point);
        // The window `fair` faired, ahead of the column's axis.
        if point.z <= axis.z || at < top - run * FAIR_OVER || at > bottom + run * FAIR_BELOW {
            continue;
        }
        let tall = (((at - top) / run - larynx) / LARYNX_SPREAD).powi(2);
        let wide = ((point.x - axis.x) / (LARYNX_WIDTH * radius)).powi(2);
        // And on the column's own surface, as `fair` gates it (`owned`).
        if tall + wide > LARYNX_REACH || !on_column(rig, *point) {
            continue;
        }
        point.z += stand * (-(tall + wide)).exp();
    }
}

/// How far C7 stands over the acromion's top, in HEAD radii, on the neutral
/// frame: the height of the neck's root behind (#518).
///
/// **The column ended in a level ring** (review 512, finding 3: 70 mm under
/// the chin in front, 76 at the side, 86 behind), where C7 stands about level
/// with the chin's underside, 78.7 mm over the suprasternal notch in men and
/// 66.0 in women (ANSUR II), and the nape ran 6 degrees off plumb into the
/// back. So the root tilts ([`Root`]): it is highest at C7 behind and at the
/// girdle's crown in front, and the shoulder's slope and the upper back hang
/// from it.
///
/// **Over the acromion, in head radii**: the acromion is where the slope ends,
/// and the head's radius is the ruler this module already speaks (see
/// [`NECK_SKULL`]). [`HeadTraits::trapezius`] moves it through
/// [`FRAME_SHARE`].
///
/// **0.85, above the data's 0.665.** ANSUR II puts C7 76.6 mm over the
/// acromion in men and 60.6 in women, 0.665 head radii at the neutral frame,
/// and there the slope seen from behind only began to flare 55 to 60 mm under
/// the chin, where in life it flares from about the chin. At 0.85 C7 lands 3
/// to 31 mm under the chin on every sweep body but roll 0's narrow girdle (46
/// mm). Our acromion stands further under the chin than ANSUR's, 101 mm on the
/// default body against about 78, so no single ruler holds both ends; the
/// render chose this end.
///
/// **And grown with mass** by [`HeadTraits::brawn`] (#519), which holds the
/// chord from C7 to the acromion across the mass axis, as far as the cap a
/// tenth of the head's radius under the jaw's border. On a sweep of 245
/// corners and 60 rolled bodies, 42 reach it: the masculine bodies at mass 2
/// and nearly every body at mass 3, the masculine extremes at mass 1 and the
/// lean end, and seed 48, whose cap stands only 99 mm over its acromion. C7
/// clears the girdle's crown on all of them, by 18 mm at the least (seed 30,
/// at mass −2.3).
///
/// Provenance: **tuned by render** (#518), from behind, side on and three
/// quarters on thirteen bodies, starting from ANSUR II.
const C7_RISE: f32 = 0.85;

/// How much of [`HeadTraits::trapezius`]'s departure from 1 moves
/// [`C7_RISE`].
///
/// At femininity +1 and −1 the trait is 0.85 and 1.15, and this makes the
/// rise 0.89 and 1.11 of the neutral body's. Their ratio, 0.80, is ANSUR II's
/// 60.6 mm over 76.6.
///
/// Provenance: **ANSUR II**, the two sexes' C7 over the acromion.
const FRAME_SHARE: f32 = 0.75;

/// How high the root stands at the column's sides, as a share of C7's height
/// over the girdle's crown.
///
/// The root runs from the crown in front to C7 behind as a power of how far
/// round a point faces (see [`Root`]), and the power is chosen so that the
/// side, square across, stands at this share. At 0.6 the side stood 47 mm
/// under the chin on the default body, and the slope from behind began below
/// the crescent fill it replaced.
///
/// Provenance: **tuned by render** (#518), together with [`C7_RISE`].
const SIDE_RISE: f32 = 0.85;

/// [`SIDE_RISE`] on a whole heroic body ([`HeadTraits::heroic`]), which
/// blends to it from the plain value (#519).
///
/// **The heroic trapezius is the slope standing high up the column's sides,
/// not C7 standing higher behind.** C7 is already as high as the jaw lets it
/// on the masculine bodies at mass 2: [`HeadTraits::brawn`] asks 151 to 159
/// mm over the acromion there, and the cap under the jaw's border allows 138
/// to 152 across the range of body fat. Lifting C7 a quarter further where
/// there was room took the feminine mass-2 body's chord to 34 degrees and
/// folded the back diagonals into a lump that cast a shadow; carrying the
/// upper back half as deep again grooved the spine. Raised at the sides
/// instead, the root stands about 10 mm higher there on the mass-2 bodies,
/// and the slope leaves the column that much higher.
///
/// Near the front the root climbs faster too, since one power carries it
/// from the crown dead ahead to C7 behind (see [`Root`]), but the front fade
/// keeps the fill off the throat ([`FORE_FADE`]).
///
/// Provenance: **tuned by render** (#519), against 0.95 and 1.0: 1.0 ran the
/// slope up to the angle of the jaw and the neck read as gone.
const HEROIC_SIDE_RISE: f32 = 0.97;

/// How far back the upper back is carried below C7, at most, in HEAD radii,
/// and the drop over which it gets there and the drop over which it lets go.
///
/// Behind, the root is where the back of the neck turns into the upper back.
/// Under it the surface is carried back onto `r0 + depth × (1 − (1 − u/drop)²)`,
/// where `r0` is the column's own reach at the root and `u` the height under
/// the root. That line leaves the column on a slope, turns plumb a drop below
/// and lets go into the back over the fade. The reference sweeps back 34 mm
/// over the 80 mm under C7. This carries the default body back 21 mm over the
/// same drop, where the column alone ran 10.
///
/// **And never further back than the body's own back** (#518). `depth` is
/// capped, bin by bin round the column, at how far the surface already
/// reaches over three heights from a drop under the root down two fades
/// further: the upper back is carried to the back the body has and no
/// further. With a fixed depth, a torso whose back stands no deeper than its
/// column grew a hump that came forward again under it: 20 mm on the slim
/// body, and 49 mm on roll 0, whose neck is broader than its girdle. Capped,
/// both keep their own back, and the heavy and muscular bodies, whose backs
/// stand well behind, get the whole depth. This is #302's "nothing dead
/// behind", re-opened by the owner's decision on 512. The hump #302 removed
/// was mass pushed out at one level, dropping to the upper back in a step;
/// this is the column ending at C7 and the body's own back rising to meet it.
///
/// Provenance: **tuned by render** (#518), with the reference's sweep for
/// scale.
const BACK_DEPTH: f32 = 0.30;
const BACK_DROP: f32 = 1.2;
const BACK_FADE: f32 = 1.0;

/// How far the back's carry eases in, in HEAD radii of push, and over how much
/// of the girdle's growth that ease arrives (#520): under `b` the move starts
/// at no slope rather than at full slope.
///
/// **The carry was a clamp, and a clamp has a kink where it starts.** Each
/// vertex under the root behind is carried out onto the line above if it
/// stands inside it and left alone if it stands outside, so where a column
/// reaches that line part of the way round, the start of the carry runs
/// across the faces as a crease. #520's wider column took the mass-1 body's
/// reach behind from about 53 to 60 mm with the depth still capped at 31,
/// which put that crease on the junction's coarse faces: a wedge of shadow
/// where the neck meets the trapezius, in the three-quarter view from behind.
///
/// So a push `p` under `b`, this many head radii, is carried as
/// `p² (2b − p) / b²`: nothing with no slope where the carry starts, the
/// whole push with the whole slope at `b`, and never more than the clamp, so
/// no back moves out past the line.
/// The mass-1 body's wedge is gone; the masculine lean mass-1 body keeps the
/// notch it had before #520. A blend centred on the kink pushed some vertices
/// past the line instead and moved the approved bodies' backs out: the
/// default's narrowest section went from 129 to 133 mm deep.
///
/// **And only on a girdle that has grown.** `b` comes in with
/// [`HeadTraits::bulk`] over `BLEND_GROWTH`: the whole of it from a quarter's
/// growth (bulk 1.25, the mass-1 body) and none on a body whose girdle has not
/// grown, so every body below mass 0, and at mass 0 every one no fatter than
/// the default, keeps #518's clamp exactly; the muscular mass-1 body (bulk
/// 1.16) takes 64% of it. Applied on every body, the blend took about two
/// degrees off the lean behind of the approved mass-0 bodies, and the
/// default's narrowest section from 129 to 126 mm deep.
///
/// Provenance: **tuned by render** (#520).
const BACK_BLEND: f32 = 0.25;
const BLEND_GROWTH: f32 = 0.25;

/// How concave the shoulder's slope is. From the root to the acromion's top
/// it falls `1 − (1 − s)^k` of the way, `s` being the share of the way out,
/// so it leaves the column steep and arrives at the acromion level.
///
/// Provenance: **tuned by render** (#518).
const SLOPE_POWER: f32 = 2.0;

/// [`SLOPE_POWER`] on a whole heroic body ([`HeadTraits::heroic`]), which
/// blends to it from the plain value (#519).
///
/// **Fuller, and still concave.** Halfway out, the plain slope has fallen 75
/// percent of the way to the acromion and this one 59, so the trapezius
/// stands as a mass between the column and the acromion rather than a flare
/// at the column's foot: on the mass-2 bodies the slope halfway out stands
/// about 20 mm higher for this alone.
///
/// Provenance: **tuned by render** (#519), against 1.4 and 1.15: 1.15 is all
/// but straight and, with the side at 1.0, read as no neck at all.
const HEROIC_SLOPE_POWER: f32 = 1.3;

/// How wide the turn from the slope into the shoulder's own top is rounded on
/// a whole heroic body ([`HeadTraits::heroic`]), in girdle radii (#519).
///
/// Above the shoulder's top a vertex climbs onto the slope; under it, it
/// rides with the top (see [`TRAPEZIUS_DOWN`]). Where the two meet the
/// fill's field has a kink, and the slope met the hull in a crease that read
/// from behind, lit, as a notch in the outline: mild on the plain body,
/// sharp on the heroic one, whose slope stands furthest over the top. The
/// vertex's start is a smooth maximum of its own height and the top's
/// instead, `(y + top + √((y − top)² + w²)) / 2`. That lowers the fill by up
/// to half the width, at the top line itself, which is why it grows with the
/// heroic weight: on a plain body the crease is #518's shape, which the owner
/// passed, and the rounding would have lowered its slope's outline about 5
/// mm from behind.
///
/// Provenance: **tuned by render** (#519), against 0.1, which left the notch
/// half there.
const HEROIC_ROUNDING: f32 = 0.2;

/// The diagonal the shoulder moves along onto its slope, in degrees above the
/// horizontal, outward and up.
///
/// One direction for the whole field, because one direction cannot fold
/// while the field is smooth: moved along its normals, #302's first fill
/// crossed itself at the concave crease, the wall's normal outward and the
/// top's up. **Outward is radial about the column's axis**, not lateral: a
/// lateral push flips sign at the spine and pushed the two sides of the nape
/// apart into a pair of lumps (#302).
///
/// Provenance: **tuned by render** (#518).
const SLOPE_ANGLE: f32 = 55.0;

/// How far UNDER the shoulder's top the slope's lift still reaches, in
/// girdle radii. The same depth bounds the settle under the root and the
/// band [`refine`] fines for the fill.
///
/// **A vertex under the top rides with the top above it**, fading out over
/// this depth, rather than climbing its own gap onto the slope. Climbing, the
/// chest and back walls under the top collapsed onto the slope, and on the
/// mass-2 body the upper back came up with them as a slab 25 mm behind the
/// spine with a ledge at its top (#518). Down: the chest and the back a
/// girdle radius under the shoulder's top are not the fill's.
const TRAPEZIUS_DOWN: f32 = 0.6;

/// How far the shoulder's top stands under the straight line from the
/// girdle's crown to the acromion's top before the fill, in girdle radii: the
/// line a vertex's depth for the ride is measured from (see
/// [`TRAPEZIUS_DOWN`]).
///
/// The hull leaves a rounder shoulder than that line, 6 to 22 mm under it on
/// the eight bodies measured (#518), the most of it near the column. Measured
/// from the line itself, the top counted as already under the top and rode
/// short of its slope: the default body's outline from behind stood 10 to 14
/// mm inside the profile.
///
/// Provenance: **measured** (#518), the line against the surface before the
/// fill on eight bodies.
const TOP_MARGIN: f32 = 0.12;

/// The share of the slope over which its lift fades out toward the acromion.
///
/// Provenance: **tuned by render** (#518).
const LATERAL_FADE: f32 = 0.35;

/// The fill's front fade, in column depths: whole on the trapezius's front
/// edge, which runs from the side of the column out to the acromion, and gone
/// this far ahead of it, so the pit of the throat and the clavicles keep their
/// hollow.
///
/// **Whole on the edge, not half.** Faded about the edge over 1.5 depths, as
/// the crescent fill it replaced was, the shoulder's ridge got about 0.7 of
/// the lift and the default body's outline from behind fell 10 to 14 mm short
/// of its slope. Gone by 0.75 depths, the fade still ends short of the
/// column's front.
///
/// Provenance: **tuned by render** (#518), on the front close-up as well as
/// from behind.
const FORE_FADE: f32 = 0.75;

/// How far UP the column from the root the settle reaches, as a share of the
/// column's run from the mandible's border to the girdle's crown.
///
/// Provenance: **tuned by render** (#518).
const SETTLE_UP: f32 = 0.25;

/// How many bins the fill reads the surface in round the column's axis, by
/// azimuth: 5 degrees each.
const BINS: usize = 72;

/// The band of shoulder the trapezius fill reaches, as a test on a point,
/// read by [`refine`] so the fill lands on surface fine enough to hold it.
///
/// The upper back's slope reaches below it, onto the back's coarser faces.
/// The slope is broad enough for them, and their hanging vertices ride their
/// sides (see [`ride_hanging`]).
///
/// `None` on a body with no girdle or no acromion, which is a body the fill
/// itself declines.
fn shoulder_band(rig: &Rig) -> Option<impl Fn(Vec3) -> bool> {
    let (column, girdle, arm) = shoulder(rig)?;
    let reach = arm.position.x.abs();
    let crown = girdle.position.y + girdle.radius;
    let floor = crown - girdle.radius * TRAPEZIUS_DOWN;
    let aft = girdle.position.z - girdle.radius * girdle.scale.y;
    let fore = column.position.z + column.radius * column.scale.y;
    Some(move |at: Vec3| at.y > floor && at.x.abs() < reach && at.z > aft && at.z < fore)
}

/// The column, the girdle it stands on, and the arm's root at the acromion:
/// the landmarks the trapezius fill is drawn between.
///
/// The acromion is the girdle's lateral child, which is where the shoulder's
/// top surface ends and the arm begins: its reach is the joint's `x` and its
/// top the joint's height plus its radius. A body with no such child has no
/// shoulder to slope, and gets `None`, and so does one whose head or trunk
/// its plan does not call human (#365): the trapezius runs from a human neck
/// to a human shoulder.
fn shoulder(rig: &Rig) -> Option<(&crate::rig::Joint, &crate::rig::Joint, &crate::rig::Joint)> {
    if !(rig.anatomy.human_head() && rig.anatomy.human_trunk()) {
        return None;
    }
    let &neck = rig.in_zone(Zone::Neck).first()?;
    let parent = rig.joints[neck].parent?;
    let girdle = &rig.joints[parent];
    let arm = rig
        .joints
        .iter()
        .enumerate()
        .filter(|(index, joint)| *index != neck && joint.parent == Some(parent))
        .map(|(_, joint)| joint)
        .filter(|joint| joint.position.x.abs() > girdle.radius * 0.5)
        .max_by(|a, b| a.position.x.abs().total_cmp(&b.position.x.abs()))?;
    Some((&rig.joints[neck], girdle, arm))
}

/// The neck's root: where the column ends, round its axis (#518).
///
/// At the girdle's crown dead ahead, at C7 dead behind, and between them as a
/// power of how far round a point faces, `behind^γ` with
/// `behind = (1 − facing) / 2`, `γ` set so that the side stands at the share
/// of the way up it is given: [`SIDE_RISE`], blended toward
/// [`HEROIC_SIDE_RISE`] on a heroic body.
struct Root {
    crown: f32,
    c7: f32,
    power: f32,
}

impl Root {
    fn new(crown: f32, c7: f32, side: f32) -> Self {
        Self {
            crown,
            c7,
            power: side.ln() / 0.5f32.ln(),
        }
    }

    /// The root's height at a point facing `facing`, the cosine of its
    /// azimuth about the column's axis: 1 dead ahead, −1 dead behind.
    fn at(&self, facing: f32) -> f32 {
        let behind = ((1.0 - facing) * 0.5).clamp(0.0, 1.0);
        self.crown + (self.c7 - self.crown) * behind.powf(self.power)
    }
}

/// The bin an offset from the column's axis falls in, by its azimuth; `None`
/// on the axis itself.
fn bin_of(across: Vec3) -> Option<usize> {
    if across.x.hypot(across.z) <= f32::EPSILON {
        return None;
    }
    let turn = across.x.atan2(across.z) / std::f32::consts::TAU + 0.5;
    Some(((turn * BINS as f32) as usize).min(BINS - 1))
}

/// The cosine of the azimuth at a bin's middle: 1 dead ahead, −1 dead behind.
fn facing_of(bin: usize) -> f32 {
    (((bin as f32 + 0.5) / BINS as f32 - 0.5) * std::f32::consts::TAU).cos()
}

/// The surface's reach off `axis` where the mesh's edges cross the heights
/// `height(bin) − drop`, for each of `drops`, read into the bins round the
/// axis: `keep` chooses between two crossings in one bin, and a crossing
/// nearer the axis than `floor` is not the surface wanted.
///
/// A bin no edge crosses in takes the line between its nearest filled
/// neighbours: below the band [`refine`] fines, the back is coarse enough to
/// leave one bin in four empty, and an empty bin read as zero drew the upper
/// back in to the column straight behind it (#518). `None` when no edge
/// crosses at all.
fn ring(
    mesh: &PolyMesh,
    axis: Vec3,
    height: impl Fn(usize) -> f32,
    drops: &[f32],
    keep: fn(f32, f32) -> f32,
    floor: f32,
) -> Option<[f32; BINS]> {
    let mut ring = [f32::NAN; BINS];
    for face in &mesh.faces {
        for corner in 0..face.len() {
            let a = mesh.positions[face[corner] as usize];
            let b = mesh.positions[face[(corner + 1) % face.len()] as usize];
            if (a.y - b.y).abs() <= f32::EPSILON {
                continue;
            }
            let Some(bin) = bin_of((a + b) * 0.5 - axis) else {
                continue;
            };
            for &drop in drops {
                let level = height(bin) - drop;
                if (a.y - level) * (b.y - level) > 0.0 {
                    continue;
                }
                let at = a + (b - a) * ((level - a.y) / (b.y - a.y)) - axis;
                let reach = at.x.hypot(at.z);
                let Some(bin) = bin_of(at) else {
                    continue;
                };
                if reach > floor {
                    ring[bin] = if ring[bin].is_nan() {
                        reach
                    } else {
                        keep(ring[bin], reach)
                    };
                }
            }
        }
    }
    if ring.iter().all(|reach| reach.is_nan()) {
        return None;
    }
    let was = ring;
    for bin in 0..BINS {
        if !was[bin].is_nan() {
            continue;
        }
        let back = (1..BINS).find(|&d| !was[(bin + BINS - d) % BINS].is_nan())?;
        let ahead = (1..BINS).find(|&d| !was[(bin + d) % BINS].is_nan())?;
        let (before, after) = (was[(bin + BINS - back) % BINS], was[(bin + ahead) % BINS]);
        ring[bin] = before + (after - before) * back as f32 / (back + ahead) as f32;
    }
    Some(ring)
}

/// Two passes of a [1 2 1] average round a ring of bins.
fn smoothed(mut ring: [f32; BINS]) -> [f32; BINS] {
    for _ in 0..2 {
        let was = ring;
        for bin in 0..BINS {
            ring[bin] =
                (was[(bin + BINS - 1) % BINS] + 2.0 * was[bin] + was[(bin + 1) % BINS]) * 0.25;
        }
    }
    ring
}

/// Tilts the neck's root and hangs the shoulder's slope and the upper back
/// from it: the trapezius (#302, #518).
///
/// **The shoulder line ran nearly horizontal and met the column at a hard
/// crease on every body** (#302), and the column ended in a level ring a few
/// millimetres above it, front, side and back alike (review 512, finding 3).
/// A trapezius is the slope from the root of the neck out to the acromion,
/// and nothing in the cage can say it: the module docs on
/// `plan::derive::humanoid` record six refuted constructions (the girdle
/// cannot carry a fifth socket and the neck cannot carry two), so the mass
/// has to be a carve on the surface, like the chest's and the jaw's.
///
/// **It lives here and not in `torso`, and that is the ownership decision.**
/// The trapezius band is chest-zone surface, but `owned` already claims the
/// chest for the column's release, the frame every junction measurement is
/// taken in (the column's axis, the girdle's crown) is this module's, and
/// #301 had just closed a seam between two systems that shared one band of
/// skin. A `carve_shoulders` beside `carve_chest` would have been the next
/// one.
///
/// The column now ends at a root that tilts (`Root`): at the girdle's crown
/// in front, so the pit of the throat keeps its place, and at C7 behind,
/// `C7_RISE` head radii over the acromion on the neutral body. That height
/// grows with mass by [`HeadTraits::brawn`], as the girdle's lean part does
/// and without its fat (#519), and on a heroic body ([`HeadTraits::heroic`]) the root stands
/// higher at the column's sides and the slope is fuller (`HEROIC_SIDE_RISE`,
/// `HEROIC_SLOPE_POWER`). Two moves hang from it, blended by how far behind a
/// point faces, squared:
///
/// * **At the sides, the slope.** From the root at the column's side out to
///   the acromion's top falls a concave profile (`SLOPE_POWER`), and the
///   shoulder moves onto it along one diagonal (`SLOPE_ANGLE`). A vertex
///   above the shoulder's own top, on the column's wall, climbs to the slope
///   and flares the column into it. A vertex under the top rides with the
///   top above it and fades with depth (`TRAPEZIUS_DOWN`, `TOP_MARGIN`).
/// * **Behind, the upper back.** Under C7 the back is carried back and down
///   onto a slope that turns plumb and lets go into the body's own back, and
///   never further back than that back (`BACK_DEPTH`).
///
/// Both fade out ahead of the trapezius's front edge (`FORE_FADE`), which
/// runs from the side of the column to the acromion.
///
/// Runs after [`shape`], and last of the column's passes but [`landmarks`],
/// which draws on what it leaves: the fill is smooth by construction and the
/// fairing before it would only relax it. Moves vertices without adding any.
pub fn trapezius(mesh: &mut PolyMesh, rig: &Rig, traits: &HeadTraits) {
    let Some(&head) = rig.in_zone(Zone::Head).first() else {
        return;
    };
    let Some((column, girdle, arm)) = shoulder(rig) else {
        return;
    };
    let axis = column.position;
    let crown = girdle.position.y + girdle.radius;
    let (reach_x, acromion) = (arm.position.x.abs(), arm.position.y + arm.radius);
    // The column's run, border to crown, in metres: the ruler the settle's
    // reach up the column is a share of.
    let border_y = rig.joints[head].position.y + border(rig, head, traits, 1.0);
    let run = border_y - crown;
    if run <= f32::EPSILON {
        return;
    }
    let base = column.radius * column.scale.x;
    if reach_x - base <= f32::EPSILON {
        return;
    }
    let r_head = rig.joints[head].radius;
    // C7, and never up into the head's own floor: a tenth of the head's
    // radius under the jaw's border.
    let frame = 1.0 + FRAME_SHARE * (traits.trapezius - 1.0);
    let wanted = acromion + C7_RISE * r_head * frame * traits.brawn;
    let c7 = wanted.min(border_y - 0.1 * r_head);
    if c7 <= crown {
        return;
    }
    // The heroic trapezius (#519): the root higher at the column's sides, the
    // slope fuller, and the turn into the shoulder's top rounded.
    let heroic = traits.heroic.clamp(0.0, 1.0);
    let side_rise = SIDE_RISE + (HEROIC_SIDE_RISE - SIDE_RISE) * heroic;
    let slope_power = SLOPE_POWER + (HEROIC_SLOPE_POWER - SLOPE_POWER) * heroic;
    let rounding = HEROIC_ROUNDING * heroic * girdle.radius;
    let root = Root::new(crown, c7, side_rise);
    let level = |bin: usize| root.at(facing_of(bin));

    // The column's own reach at the root, all round: the nearest crossing,
    // clear of anything inside the column.
    let Some(column_reach) = ring(mesh, axis, level, &[0.0], f32::min, 0.3 * column.radius) else {
        return;
    };
    let column_reach = smoothed(column_reach);
    // How deep the upper back may go, bin by bin: to the body's own back over
    // a band under the drop, and no deeper than BACK_DEPTH.
    let (drop, fade) = (BACK_DROP * r_head, BACK_FADE * r_head);
    // The blend is the widened column's (see `BACK_BLEND`): none on a body
    // whose girdle has not grown, the whole of it from a quarter's growth.
    let blend = BACK_BLEND * r_head * ((traits.bulk - 1.0) / BLEND_GROWTH).clamp(0.0, 1.0);
    let Some(own_back) = ring(
        mesh,
        axis,
        |bin| level(bin) - drop,
        &[0.0, fade, 2.0 * fade],
        f32::max,
        0.0,
    ) else {
        return;
    };
    let mut depth = [0.0f32; BINS];
    for bin in 0..BINS {
        depth[bin] = (own_back[bin] - column_reach[bin]).min(BACK_DEPTH * r_head);
    }
    let depth = smoothed(depth);

    let mine = owned(mesh, rig);
    let front = column.radius * column.scale.y;
    let fore_fade = FORE_FADE * front;
    let (rise, out) = SLOPE_ANGLE.to_radians().sin_cos();
    let margin = TOP_MARGIN * girdle.radius;
    let down = TRAPEZIUS_DOWN * girdle.radius;
    let mut moved = vec![Vec3::ZERO; mesh.vertex_count()];
    for (vertex, point) in mesh.positions.iter().enumerate() {
        if !mine[vertex] {
            continue;
        }
        let across = Vec3::new(point.x - axis.x, 0.0, point.z - axis.z);
        let Some(bin) = bin_of(across) else {
            continue;
        };
        let reach = across.length();
        let outward = across / reach;
        let behind = (-outward.z).max(0.0);
        let back_share = behind * behind;
        // Out along the shoulder: 0 at the column's side, 1 at the acromion.
        let t = ((across.x.abs() - base) / (reach_x - base)).clamp(0.0, 1.0);
        let edge = axis.z + (arm.position.z - axis.z) * t;
        let fore = smooth((edge + fore_fade - point.z) / fore_fade);
        if fore <= 0.0 {
            continue;
        }
        let y_root = root.at(outward.z);
        let r0 = column_reach[bin];

        // At the sides: up and out along the diagonal onto the slope.
        let lateral = outward.x.abs();
        let x0 = r0 * lateral;
        let span = reach_x - x0;
        let mut side = Vec3::ZERO;
        if back_share < 1.0 && lateral > 0.05 && span > f32::EPSILON {
            let share = |r: f32| (r * lateral - x0) / span;
            let slope = |s: f32| {
                y_root - (y_root - acromion) * (1.0 - (1.0 - s.clamp(0.0, 1.0)).powf(slope_power))
            };
            // The shoulder's top before the fill, and how far under it the
            // vertex stands: under it, it rides from the top. On a heroic
            // body the turn between the two is rounded (`HEROIC_ROUNDING`).
            let top = crown + (acromion - crown) * t - margin;
            let under = top - point.y;
            let start = if rounding > 0.0 {
                0.5 * (point.y + top + (point.y - top).hypot(rounding))
            } else {
                point.y.max(top)
            };
            let here = share(reach);
            let gap = slope(here) - start;
            if gap > 0.0 && here < 1.0 {
                // How far along the diagonal the start meets the slope. The
                // slope only falls going out, so a climb of the whole gap
                // already stands on or over it.
                let (mut low, mut high) = (0.0f32, gap / rise);
                for _ in 0..24 {
                    let along = 0.5 * (low + high);
                    if start + along * rise < slope(share(reach + along * out)) {
                        low = along;
                    } else {
                        high = along;
                    }
                }
                let along = 0.5 * (low + high);
                let arrive = share(reach + along * out);
                let weight = smooth((1.0 - arrive) / LATERAL_FADE) * smooth((down - under) / down);
                side = (outward * out + Vec3::Y * rise) * (along * weight);
            }
        }

        // Behind: under the root, back onto the upper back's slope, which
        // turns plumb a drop below and lets go over the fade.
        let mut back = Vec3::ZERO;
        let below = y_root - point.y;
        if back_share > 0.0 && below > 0.0 {
            let v = (below / drop).min(1.0);
            let target = r0 + depth[bin] * (1.0 - (1.0 - v) * (1.0 - v));
            let let_go = smooth((drop + fade - below) / fade);
            // Blended into the body's own surface rather than clamped onto
            // it: see `BACK_BLEND`.
            let push = target - reach;
            let push = if push > 0.0 && push < blend {
                push * push * (2.0 * blend - push) / (blend * blend)
            } else {
                push.max(0.0)
            };
            back = outward * (push * let_go);
        }
        moved[vertex] = (side * (1.0 - back_share) + back * back_share) * fore;
    }
    ride_hanging(mesh, &mut moved);
    for (point, by) in mesh.positions.iter_mut().zip(&moved) {
        *point += *by;
    }

    // **And then the junction is faired, because the fill is mass and the
    // stump is a seam** (#302, the owner's second read). The girdle hull's
    // facets leave the column at a ring, and a fill that stops at it sharpens
    // it, so a band about the new root, from up the column down into the
    // shoulder and the upper back, is faired all the way round but the
    // throat. Taubin keeps the fill's mass, which is low frequency, and takes
    // the ring, which is not.
    let up = SETTLE_UP * run;
    let settle: Vec<f32> = mesh
        .positions
        .iter()
        .zip(&mine)
        .map(|(&point, &mine)| {
            if !mine {
                return 0.0;
            }
            let across = Vec3::new(point.x - axis.x, 0.0, point.z - axis.z);
            let reach = across.length();
            if reach <= f32::EPSILON {
                return 0.0;
            }
            let facing = across.z / reach;
            let ahead = facing.max(0.0);
            let t = ((across.x.abs() - base) / (reach_x - base)).clamp(0.0, 1.0);
            let y_root = root.at(facing);
            let rise = point.y - (y_root + (acromion - y_root) * t);
            let band = if rise >= 0.0 {
                smooth((up - rise) / (up * 0.5))
            } else {
                smooth((down + rise) / (down * 0.5))
            };
            band * (1.0 - ahead * ahead) * (1.0 - t)
        })
        .collect();
    if settle.iter().any(|&w| w > 0.0) {
        let around = neighbours(mesh);
        // Not held as the column's fairing holds its hanging vertices (see
        // `Hang`): held here too, a top's collar fill climbed past
        // `COLLAR_RISE` in `tests/budget.rs` on eight lean bodies, 21 to 27 mm
        // over the claim against 20, and unheld it reads 9 to 18 there (#517).
        for _ in 0..SETTLE_PASSES {
            taubin(mesh, &around, &settle, 1);
        }
    }
}

/// Gives every vertex hanging on a side of a bigger face its side's move,
/// interpolated between the side's corners.
///
/// Moved on its own, a vertex hanging where the fill's field turns moved
/// unlike its side, and the bigger face creased where the band's resolution
/// steps down: a mark on the upper back of the first build (#518).
fn ride_hanging(mesh: &PolyMesh, moved: &mut [Vec3]) {
    for face in &mesh.faces {
        if face.len() <= 4 {
            continue;
        }
        let Some(corners) = mesh.quad_corners(face) else {
            continue;
        };
        for side in 0..4 {
            let (from, to) = (corners[side], corners[(side + 1) % 4]);
            let (a, b) = (face[from] as usize, face[to] as usize);
            let (start, end) = (mesh.positions[a], mesh.positions[b]);
            let length = start.distance_squared(end);
            if length <= f32::EPSILON {
                continue;
            }
            let mut at = (from + 1) % face.len();
            while at != to {
                let hanging = face[at] as usize;
                let along =
                    ((mesh.positions[hanging] - start).dot(end - start) / length).clamp(0.0, 1.0);
                moved[hanging] = moved[a] + (moved[b] - moved[a]) * along;
                at = (at + 1) % face.len();
            }
        }
    }
}

/// How many Taubin pairs the junction band gets after the fill.
///
/// Fewer than the column's [`FAIR_PASSES`]: the ring at the column's foot is
/// two or three rows of mesh, and a pass count that would plane a chin is
/// more than a ring needs.
const SETTLE_PASSES: usize = 24;

/// The neighbour graph, from the faces.
///
/// Every vertex takes part, banded or not: vertices outside a fairing band
/// serve as anchors, and a mean over neighbours that ignored the fixed
/// surface beside a band would let the band's edge drift away from the
/// surface it must meet.
pub(super) fn neighbours(mesh: &PolyMesh) -> Vec<Vec<u32>> {
    let mut around: Vec<Vec<u32>> = vec![Vec::new(); mesh.vertex_count()];
    for face in &mesh.faces {
        for at in 0..face.len() {
            let (a, b) = (face[at], face[(at + 1) % face.len()]);
            around[a as usize].push(b);
            around[b as usize].push(a);
        }
    }
    around
}

/// A vertex that hangs alone on a side of a quad: the face it hangs on, and
/// the two corners of that side.
///
/// **A fairing slid them off their sides, and the carve turned the slide into
/// teeth** (#517, measured). [`refine`]'s graded split leaves a quad beside a
/// finer neighbour with the neighbour's midpoint on its side, on the chord.
/// [`neighbours`] lists that midpoint's two neighbours along the side and its
/// one neighbour in the finer face twice each, so the mean [`relax`] draws it
/// toward lies a third of the way from the side to that one neighbour. On seed
/// 42, under the ear, the passes of [`fair`] left three of them 3.2 to 3.4 mm
/// off their sides; [`shape`], which narrows the column steeply with depth
/// there, carved each less than the corners of its side and left it 3 mm
/// proud, and the row rendered as three dark teeth.
///
/// **Quads alone, because the bigger faces folded.** Held on every face with
/// extra corners, a fan triangle of a big face folded into a dark wedge on the
/// masculine body and on seed 42, and held in the plane of the faces beside
/// each vertex rather than its own face's, the wedges got worse. Held on quads
/// alone, the ten bodies of the render sweep are as they were but for seed
/// 42's teeth.
///
/// **And at the column's sides alone, because ahead the hold unsettled the
/// face's UV chart**: see [`HOLD_AHEAD`].
///
/// **Everything else still slides** (#533). After [`fair`], on eight bodies, no
/// vertex it holds has slid more than 0.6 mm across its side; ahead and behind,
/// 8 to 36 hanging alone on quads have slid more than 2 mm, the worst 7.5 mm,
/// and 18 to 64 on bigger faces, the worst 11 mm on the side of the neck about
/// 1.4 head radii below the head's joint. The trapezius pass slides more, its
/// settle unheld for the collar's sake (see [`trapezius`]), and so does the
/// shelf `skull::shape_submental` fairs under the chin. The render shows
/// nothing at any of them, and before #517 the finished column had about as
/// many, as far off.
///
/// Provenance: **measured** (#517), the quads by
/// `the_fairing_keeps_a_lone_hanging_vertex_on_its_side`, the rest by a probe
/// and against the render.
struct Hang {
    vertex: u32,
    from: u32,
    to: u32,
    face: usize,
}

/// How near dead ahead or dead behind [`fair`] still holds a vertex hanging
/// alone on a quad's side, as the cosine of its azimuth about the column's
/// axis: the column's sides, where [`shape`]'s narrowing moves the surface at
/// least half as far as it does square to the side (the sine's square at least
/// a half).
///
/// **Held all round, the face's UV chart came apart** (#517, measured). With
/// every quad's hanging vertex held, roll 0 laid 6 of its face's texels twice
/// in `uv::a_person_s_face_is_one_island_laid_once`, which allows 4, and 3 to 6
/// under a nudge of libm, and slider corner rc10 turned 11.4 texels over at the
/// corners of its mouth under one; without the hold none of the twenty bodies
/// laid a texel twice or turned one over, plain or nudged. A vertex held on its
/// side leaves a needle in a fan from a corner of that side, which is how
/// `uv::unfold` fans a face, and the face's chart reaches down the column: that
/// is the likely way in. Held only inside 0.3, 0.5 or 0.7, none of the twenty
/// lays a texel twice or turns one over, plain or under the gate's four nudges.
///
/// **Ahead and behind, nothing needs it.** There the carve is held back
/// ([`THROAT_HOLD`], [`NAPE_HOLD`]), and the render sweep before the hold drew
/// teeth only at the side of seed 42's neck, at 85 to 105 degrees, inside 0.26
/// of this.
///
/// Provenance: **measured** (#517): the chart by that test, plain and nudged,
/// and the teeth against the render.
const HOLD_AHEAD: f32 = 0.7;

/// Every vertex hanging alone on a side of a quad, by the corners
/// [`PolyMesh::refine_curved_graded`] reads in the face, whose azimuth about
/// `axis` is inside [`HOLD_AHEAD`]. See [`Hang`].
fn hangs(mesh: &PolyMesh, axis: Vec3) -> Vec<Hang> {
    let mut found = Vec::new();
    for (index, face) in mesh.faces.iter().enumerate() {
        if face.len() != 5 {
            continue;
        }
        let Some(corners) = mesh.quad_corners(face) else {
            continue;
        };
        for side in 0..4 {
            let (from, to) = (corners[side], corners[(side + 1) % 4]);
            let mut at = (from + 1) % face.len();
            while at != to {
                let point = mesh.positions[face[at] as usize];
                let across = Vec3::new(point.x - axis.x, 0.0, point.z - axis.z);
                let reach = across.length();
                if reach > f32::EPSILON && (across.z / reach).abs() < HOLD_AHEAD {
                    found.push(Hang {
                        vertex: face[at],
                        from: face[from],
                        to: face[to],
                        face: index,
                    });
                }
                at = (at + 1) % face.len();
            }
        }
    }
    found
}

/// Takes back what a fairing step slid each weighted vertex of `hangs` across
/// its side, in the plane of the face it hangs on. It still moves along the
/// side, and off the face's plane with the surface's own curvature. See
/// [`Hang`].
fn hold(mesh: &mut PolyMesh, hangs: &[Hang], weight: &[f32]) {
    for hang in hangs {
        if weight[hang.vertex as usize] <= 0.0 {
            continue;
        }
        let from = mesh.positions[hang.from as usize];
        let along = (mesh.positions[hang.to as usize] - from).normalize_or_zero();
        let ring = &mesh.faces[hang.face];
        let mut facing = Vec3::ZERO;
        for (at, &corner) in ring.iter().enumerate() {
            let here = mesh.positions[corner as usize] - from;
            let next = mesh.positions[ring[(at + 1) % ring.len()] as usize] - from;
            facing += (here - next).cross(here + next);
        }
        let across = facing.cross(along).normalize_or_zero();
        let point = &mut mesh.positions[hang.vertex as usize];
        *point -= across * (*point - from).dot(across);
    }
}

/// One Laplacian step: each weighted vertex moves toward its neighbours'
/// mean by `step` times its weight. Positive shrinks, negative unshrinks.
fn relax(mesh: &mut PolyMesh, around: &[Vec<u32>], weight: &[f32], step: f32) {
    let was = mesh.positions.clone();
    for (vertex, point) in mesh.positions.iter_mut().enumerate() {
        let w = weight[vertex];
        if w <= 0.0 || around[vertex].is_empty() {
            continue;
        }
        let mean = around[vertex]
            .iter()
            .fold(Vec3::ZERO, |sum, &other| sum + was[other as usize])
            / around[vertex].len() as f32;
        *point += (mean - *point) * (step * w);
    }
}

/// Taubin's smooth-then-unshrink pairs, `passes` of them, over a weighted band.
///
/// Shared with `skull::shape_submental`, which fairs the shelf it cuts under the
/// chin with the same pair the column is faired with.
pub(super) fn taubin(mesh: &mut PolyMesh, around: &[Vec<u32>], weight: &[f32], passes: usize) {
    for _ in 0..passes {
        relax(mesh, around, weight, FAIR_SMOOTH);
        relax(mesh, around, weight, FAIR_UNSHRINK);
    }
}

/// How far the suprasternal notch sinks the throat's midline at the girdle's
/// crown, in head radii, on a body with no padding (#527).
///
/// **The throat ran into the chest with nothing to say where** (review 512: no
/// suprasternal notch, no clavicles' relief and no sternocleidomastoid, the
/// upper chest one fan from a single vertex). [`landmarks`] draws all three on
/// the finished column. The notch is a hollow pushed dead back, centred on the
/// crown, which is the girdle's top and the root's front ([`Root`]): a
/// Gaussian [`NOTCH_WIDTH`] across, [`NOTCH_ABOVE`] up the throat and
/// [`NOTCH_BELOW`] down onto the sternum. 4.6 mm on the default body.
///
/// Provenance: **tuned by render** (#527), with every landmark below, front,
/// three quarters and in profile, on the default body, femininity −1 and 1.5,
/// mass −1 and the lean muscular mass-2 body, and checked on 40% fat, seed 9
/// and the heavy masculine body.
const NOTCH_DEPTH: f32 = 0.045;

/// How far across the midline the notch reaches, in head radii, where it has
/// fallen to a third (e^−1).
///
/// Provenance: **tuned by render** (#527).
const NOTCH_WIDTH: f32 = 0.11;

/// How far up the throat the notch reaches over the crown, in head radii,
/// where it has fallen to a third.
///
/// **Taller above than below** ([`NOTCH_BELOW`]): the hollow runs up between
/// the sternocleidomastoids' sternal heads, where the trachea stands behind
/// them.
///
/// **Its tail lowers the larynx's lower flank.** The larynx stands 20 to
/// 30 mm over the crown on the frame axis's stations (`LARYNX`), where the
/// notch still sinks the midline by 1.6 to 2.5 mm: the larynx stands 1 to
/// 1.6 mm less proud of the throat above it and 1.6 to 2.2 mm more of the
/// throat below it. In profile it reads more clearly, not less, with the hollow under
/// it, on femininity −1.5 and −1; 0.20 rendered the same.
///
/// Provenance: **tuned by render** (#527).
const NOTCH_ABOVE: f32 = 0.28;

/// How far down onto the sternum the notch reaches under the crown, in head
/// radii, where it has fallen to a third.
///
/// **Short, because the manubrium stands forward of the trachea**, and long
/// enough not to cut a ledge: at 0.10 the chest rose from the notch as a step in
/// profile, and at this length the sternum's edge is a small step forward
/// still, which is the manubrium's.
///
/// Provenance: **tuned by render** (#527).
const NOTCH_BELOW: f32 = 0.22;

/// How far each clavicle stands out of the chest along its line, in head
/// radii, on a neutral body with no padding (#527).
///
/// The bone runs from its sternal end beside the notch, [`CLAVICLE_HEAD`] off
/// the midline and [`CLAVICLE_DROP`] under the crown, straight out to the
/// acromion's top, and stands out as a ridge [`CLAVICLE_WIDTH`] tall, pushed
/// away from a point inside the chest ([`PUSH_FROM`]). It fades in over the
/// half of [`CLAVICLE_HEAD`] nearest its sternal end and out over the fifth of
/// the run before [`CLAVICLE_END`], where the shoulder's top takes over.
///
/// **Less on a muscular body and more on a slight one**: divided by
/// [`HeadTraits::brawn`] and scaled by two less [`HeadTraits::trapezius`], so
/// the muscle that grows over the shoulder buries the bone, as it does in life.
/// 3.6 mm on the default body, 1.8 on the heavy masculine one.
///
/// Provenance: **tuned by render** (#527).
const CLAVICLE_RIDGE: f32 = 0.035;

/// How far off the midline each clavicle's sternal end stands, in head radii.
///
/// Provenance: **tuned by render** (#527).
const CLAVICLE_HEAD: f32 = 0.22;

/// How far under the girdle's crown each clavicle's sternal end stands, in
/// head radii.
///
/// Provenance: **tuned by render** (#527).
const CLAVICLE_DROP: f32 = 0.12;

/// How tall the clavicle's ridge is, in head radii, where it has fallen to a
/// third either side of its line.
///
/// Provenance: **tuned by render** (#527).
const CLAVICLE_WIDTH: f32 = 0.14;

/// How far out along its run, from the sternal end to the acromion, the
/// clavicle's ridge is gone.
///
/// Provenance: **tuned by render** (#527).
const CLAVICLE_END: f32 = 0.85;

/// How deep the hollow over each clavicle sinks, in head radii, on a body with
/// no padding (#527): the supraclavicular fossa, between the
/// sternocleidomastoid, the trapezius and the bone.
///
/// [`FOSSA_ABOVE`] over the clavicle's line and [`FOSSA_WIDTH`] tall, pushed
/// in toward [`PUSH_FROM`]'s point. Whole from 0.15 of the way out along the
/// bone to 0.6, faded in from the sternal end and out by 0.8. 3.6 mm on the
/// default body.
///
/// Provenance: **tuned by render** (#527).
const FOSSA_DEPTH: f32 = 0.035;

/// How far over the clavicle's line the fossa's floor stands, in head radii.
///
/// Provenance: **tuned by render** (#527).
const FOSSA_ABOVE: f32 = 0.16;

/// How tall the fossa is, in head radii, where it has fallen to a third either
/// side of its floor.
///
/// Provenance: **tuned by render** (#527).
const FOSSA_WIDTH: f32 = 0.09;

/// How far below the girdle's crown the point the clavicles and the fossae are
/// pushed away from stands, in head radii, at the girdle's own depth (#527).
///
/// **Away from a point inside the chest, not along the surface's normal.**
/// Pushed along the vertex normals, the relief left a dark fleck where the
/// normals of the chest's coarse fan disagree; pushed away from one point,
/// neighbouring vertices move nearly in parallel whatever cells they stand on.
/// The facing the push takes (its forward share) fades the relief out toward
/// the shoulder's top and the column's sides.
///
/// Provenance: **tuned by render** (#527).
const PUSH_FROM: f32 = 0.6;

/// How far each sternocleidomastoid stands out of the column, in head radii,
/// on a neutral body with no padding (#527).
///
/// The muscle runs from behind the ear, [`SCM_ORIGIN`] under the head joint and
/// [`SCM_TOP`] round from dead ahead, down and forward to its sternal head
/// beside the notch at [`SCM_FOOT`], as a ridge [`SCM_SPREAD`] wide round the
/// column that narrows toward the sternum ([`SCM_TAPER`]), pushed straight out
/// from the neck's axis. It rises in over [`SCM_RISE`] of its run and settles
/// into the crown over the last [`SCM_SETTLE`].
///
/// **More on a muscular body and a masculine frame**: scaled by
/// [`HeadTraits::brawn`] and [`HeadTraits::trapezius`]. 4.6 mm on the default
/// body, where a level ring 44 mm over the crown reads 4.6 mm more at 50
/// degrees round, and 8.8 on the heavy masculine one.
///
/// Provenance: **tuned by render** (#527).
const SCM_HEIGHT: f32 = 0.045;

/// How far under the head joint the sternocleidomastoid's run starts, in head
/// radii: behind the ear, at the mastoid.
///
/// Provenance: **tuned by render** (#527).
const SCM_ORIGIN: f32 = 0.55;

/// How far round from dead ahead the sternocleidomastoid stands at the top of
/// its run, in degrees: past the column's side, behind the ear.
///
/// Provenance: **tuned by render** (#527).
const SCM_TOP: f32 = 105.0;

/// How far round from dead ahead the sternocleidomastoid's sternal head stands
/// at the crown, in degrees: beside the notch.
///
/// Provenance: **tuned by render** (#527).
const SCM_FOOT: f32 = 14.0;

/// How wide round the column the sternocleidomastoid is at the top of its run,
/// in degrees, where it has fallen to a third either side.
///
/// Provenance: **tuned by render** (#527).
const SCM_SPREAD: f32 = 18.0;

/// How much narrower the sternocleidomastoid is at the crown than at the top
/// of its run, as a share of [`SCM_SPREAD`], narrowing as the square of the way
/// down.
///
/// Provenance: **tuned by render** (#527).
const SCM_TAPER: f32 = 0.4;

/// Over how much of its run, from the top, the sternocleidomastoid rises in.
///
/// Provenance: **tuned by render** (#527).
const SCM_RISE: f32 = 0.25;

/// Over how much of its run, at the crown, the sternocleidomastoid settles
/// into the chest.
///
/// Provenance: **tuned by render** (#527).
const SCM_SETTLE: f32 = 0.12;

/// How much padding takes the landmarks away: they fade as it grows and are
/// gone at this much (#527).
///
/// **Fat buries the notch, the bones and the muscle's edge.** Nothing fades on
/// a body no fatter than the default, whatever its mass, since
/// [`HeadTraits::padding`] is nothing there; at 40% fat a third of each is left
/// at mass 0, a fifth at mass 1 and none at mass 2.
///
/// **A lean body is not drawn sharper.** Every body at the default fat or
/// leaner carries the same landmarks, scaled only by its build: a temporary
/// limit, since padding reads no leaner than the default.
///
/// Provenance: **tuned by render** (#527), on 40% fat at mass 0 and seed 9.
const LANDMARK_FAT: f32 = 0.45;

/// Draws the throat's landmarks on the finished column (#527): the
/// suprasternal notch, the clavicles' relief with the hollow over each, and the
/// sternocleidomastoids.
///
/// **Last of the column's passes, after the trapezius fill**, which is smooth
/// by construction and fills the shoulder's top: the relief is drawn on what
/// the fill leaves, so no fairing, shelf or fill takes it. It moves vertices
/// and adds none, so the budget cannot see it.
///
/// **On the surface the column already has.** Review 512 read the upper chest
/// as one fan from a single vertex, and the fan is still there: a pole 40 mm
/// under the crown on the default body. The landmarks stand above it, on the
/// rows the column's refinement and the shoulder band lay at the neck's root.
/// A band splitting the coarse faces round the notch was tried (#527): split
/// linearly it cost 600 to 750 triangles a body, and 70 to 390 split by size,
/// and rendered the same as no band on the bare body, while the shirt over it
/// creased along the band's edge on the lean muscular body and seed 42.
///
/// Every term fades with padding (`LANDMARK_FAT`). Does nothing to a body with
/// no girdle or acromion, nor to one whose head or trunk its plan does not call
/// human (#365).
pub fn landmarks(mesh: &mut PolyMesh, rig: &Rig, traits: &HeadTraits) {
    let Some(relief) = Relief::of(rig, traits) else {
        return;
    };
    for point in &mut mesh.positions {
        if relief.reaches(*point) && on_column(rig, *point) {
            *point += relief.push(*point);
        }
    }
}

/// The landmarks' frame on one body, their sizes already scaled to its build
/// and faded with its padding: see [`landmarks`].
struct Relief {
    /// The head's radius, the ruler every landmark is drawn in.
    radius: f32,
    /// The neck joint: the column's axis.
    axis: Vec3,
    /// The neck joint's radius.
    column: f32,
    /// The girdle's crown: the notch's height.
    crown: f32,
    /// How far out the acromion stands: where each clavicle ends.
    reach: f32,
    /// How high the acromion's top stands.
    acromion: f32,
    /// What the clavicles and the fossae are pushed away from: see
    /// [`PUSH_FROM`].
    centre: Vec3,
    /// Where the sternocleidomastoid's run starts: see [`SCM_ORIGIN`].
    origin: f32,
    /// The notch's depth, in metres: [`NOTCH_DEPTH`], faded.
    notch: f32,
    /// The clavicle's height, in metres: [`CLAVICLE_RIDGE`], built and faded.
    ridge: f32,
    /// The fossa's depth, in metres: [`FOSSA_DEPTH`], faded.
    fossa: f32,
    /// The sternocleidomastoid's height, in metres: [`SCM_HEIGHT`], built and
    /// faded.
    muscle: f32,
}

impl Relief {
    /// The relief `rig` and `traits` call for, or `None` where [`landmarks`]
    /// draws nothing.
    fn of(rig: &Rig, traits: &HeadTraits) -> Option<Self> {
        let (column, girdle, arm) = shoulder(rig)?;
        let &head = rig.in_zone(Zone::Head).first()?;
        let radius = rig.joints[head].radius;
        let lean = 1.0 - traits.padding / LANDMARK_FAT;
        if radius <= f32::EPSILON || lean <= 0.0 {
            return None;
        }
        let crown = girdle.position.y + girdle.radius;
        let frame = traits.trapezius;
        Some(Self {
            radius,
            axis: column.position,
            column: column.radius,
            crown,
            reach: arm.position.x.abs(),
            acromion: arm.position.y + arm.radius,
            centre: Vec3::new(
                column.position.x,
                crown - PUSH_FROM * radius,
                girdle.position.z,
            ),
            origin: rig.joints[head].position.y - SCM_ORIGIN * radius,
            notch: NOTCH_DEPTH * radius * lean,
            ridge: CLAVICLE_RIDGE * radius * lean * (2.0 - frame).max(0.1) / traits.brawn,
            fossa: FOSSA_DEPTH * radius * lean,
            muscle: SCM_HEIGHT * radius * lean * traits.brawn * frame,
        })
    }

    /// Whether any landmark can reach `point`: a box round all of them, read
    /// before the bone lookup `on_column` makes. Each fall is taken four of its
    /// lengths out, where a Gaussian is down to a nine-millionth (e^−16).
    fn reaches(&self, point: Vec3) -> bool {
        let radius = self.radius;
        let top = self.origin.max(self.crown + 4.0 * NOTCH_ABOVE * radius);
        let bottom = (self.acromion.min(self.crown - CLAVICLE_DROP * radius)
            - 4.0 * CLAVICLE_WIDTH * radius)
            .min(self.crown - 4.0 * NOTCH_BELOW * radius);
        point.y < top && point.y > bottom && (point.x - self.axis.x).abs() < self.reach
    }

    /// How far the landmarks move `point`.
    fn push(&self, point: Vec3) -> Vec3 {
        let radius = self.radius;
        let across = point.x - self.axis.x;
        let mut push = Vec3::ZERO;

        // The notch, dead back, on the column's front.
        if point.z > self.axis.z {
            let rise = point.y - self.crown;
            let tall = radius * if rise > 0.0 { NOTCH_ABOVE } else { NOTCH_BELOW };
            let spread = (across / (NOTCH_WIDTH * radius)).powi(2) + (rise / tall).powi(2);
            push.z -= self.notch * (-spread).exp();
        }

        // The clavicle and the fossa over it, on the front of the root.
        let out = (point - self.centre).normalize_or_zero();
        let side = across.abs();
        let head = CLAVICLE_HEAD * radius;
        if out.z > 0.0
            && point.z > self.axis.z - self.column
            && side > 0.5 * head
            && side < self.reach
            && self.reach > head
        {
            let along = ((side - head) / (self.reach - head)).clamp(0.0, 1.0);
            let start = self.crown - CLAVICLE_DROP * radius;
            let line = start + (self.acromion - start) * along;
            let ridge = self.ridge
                * (-((point.y - line) / (CLAVICLE_WIDTH * radius)).powi(2)).exp()
                * smooth((side - 0.5 * head) / (0.5 * head))
                * smooth((CLAVICLE_END - along) / 0.2);
            let fossa = self.fossa
                * (-((point.y - line - FOSSA_ABOVE * radius) / (FOSSA_WIDTH * radius)).powi(2))
                    .exp()
                * smooth(along / 0.15)
                * smooth((0.8 - along) / 0.2);
            push += out * ((ridge - fossa) * smooth(out.z / 0.5));
        }

        // The sternocleidomastoid, straight out from the axis, down the
        // column's side from behind the ear to beside the notch.
        let flat = Vec3::new(across, 0.0, point.z - self.axis.z);
        let far = flat.length();
        if point.y < self.origin && point.y > self.crown && far > f32::EPSILON {
            let down = (self.origin - point.y) / (self.origin - self.crown);
            let round = flat.x.atan2(flat.z).abs();
            let centre = (SCM_TOP + (SCM_FOOT - SCM_TOP) * down).to_radians();
            let wide = SCM_SPREAD.to_radians() * (1.0 - SCM_TAPER * down * down);
            let rise = smooth(down / SCM_RISE) * smooth((1.0 - down) / SCM_SETTLE);
            push += flat / far * (self.muscle * (-((round - centre) / wide).powi(2)).exp() * rise);
        }
        push
    }
}

/// Which vertices the column may move.
///
/// Zone rather than height, and then height on top of it: an arm crosses these
/// heights on a T-posed body and a shoulder is not a neck. The chest is in the
/// set because the girdle's own crown is chest-owned and the release has to
/// reach it, and it is safe because [`RELEASE`] has already returned the carve
/// to identity by the time the surface gets there.
fn owned(mesh: &PolyMesh, rig: &Rig) -> Vec<bool> {
    mesh.positions
        .iter()
        .map(|&point| on_column(rig, point))
        .collect()
}

/// Whether the column may move one point: see [`owned`].
fn on_column(rig: &Rig, point: Vec3) -> bool {
    matches!(
        rig.joints[rig.nearest_bone(point).joint].zone,
        Zone::Head | Zone::Neck | Zone::Chest
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Archetype, AvatarRecord, BODY_SUBDIVISIONS, CageConfig};

    /// A rolled body's surface as `build_body` hands it to [`fair`].
    fn before_the_fairing(seed: i64) -> (PolyMesh, Rig, HeadTraits) {
        let mut record = AvatarRecord::new("Hold", Archetype::default());
        record.reroll(seed);
        record.sanitize();
        let skeleton = record.skeleton();
        let traits = HeadTraits::of(&record.composites);
        let rig = Rig::from_skeleton(&skeleton).expect("a rolled body rigs");
        let cage = crate::cage::build_cage(&skeleton, &CageConfig::default())
            .expect("a rolled body cages");
        let mut mesh = crate::subdiv::catmull_clark(&cage, BODY_SUBDIVISIONS);
        mesh = super::super::skull::refine_face(&mesh, &rig, crate::FACE_REFINEMENT);
        mesh = refine(&mesh, &rig, &traits);
        mesh = crate::torso::refine_chest(&mesh, &rig, crate::CHEST_REFINEMENT);
        super::super::skull::shape(&mut mesh, &rig, &traits);
        (mesh, rig, traits)
    }

    /// How far a hanging vertex stands across its side, in the plane of the
    /// face it hangs on.
    fn slid(mesh: &PolyMesh, hang: &Hang) -> f32 {
        let from = mesh.positions[hang.from as usize];
        let along = (mesh.positions[hang.to as usize] - from).normalize_or_zero();
        let ring = &mesh.faces[hang.face];
        let mut facing = Vec3::ZERO;
        for (at, &corner) in ring.iter().enumerate() {
            let here = mesh.positions[corner as usize] - from;
            let next = mesh.positions[ring[(at + 1) % ring.len()] as usize] - from;
            facing += (here - next).cross(here + next);
        }
        let across = facing.cross(along).normalize_or_zero();
        (mesh.positions[hang.vertex as usize] - from)
            .dot(across)
            .abs()
    }

    /// How far under the head joint `skull::jaw` draws the mandible's border
    /// over `point`, in head radii: at the point's own azimuth about the head
    /// joint, as the skull reads it.
    fn jawline(rig: &Rig, head: usize, traits: &HeadTraits, point: Vec3) -> f32 {
        let local = point - rig.joints[head].position;
        let reach = local.x.hypot(local.z);
        let facing = if reach <= f32::EPSILON {
            1.0
        } else {
            local.z / reach
        };
        -border(rig, head, traits, border_raise(facing)) / rig.joints[head].radius
    }

    #[test]
    fn the_fairing_and_the_carve_reach_the_skull_s_jawline() {
        // The defect (#516): both read the mandible's border at a vertex's
        // azimuth about the neck joint, which stands 19 to 30 mm straight
        // behind the head joint the skull draws the border about, so at the
        // jaw's sides their border ran as much as 16 to 26 mm under the
        // skull's and the strip between got neither pass. Read on the
        // column's vertices from the skull's border down to 15 mm under it,
        // 45 to 105 degrees round from dead ahead about the head joint.
        // Before the fix the fairing left 60, 72 and 60 of them exactly where
        // they were on these seeds, and the carve 54, 60 and 36 of the ones
        // 5 mm or more under the border. The carve narrows only a column
        // wider than the skull's share, and these three are bodies it
        // narrows there.
        for seed in [7, 3, 42] {
            let (mut mesh, rig, traits) = before_the_fairing(seed);
            let head = *rig.in_zone(Zone::Head).first().expect("a head");
            let radius = rig.joints[head].radius;
            let joint = rig.joints[head].position;
            // Metres under the skull's border, positive below it.
            let under =
                |point: Vec3| (joint.y - point.y) - jawline(&rig, head, &traits, point) * radius;
            let mine = owned(&mesh, &rig);
            let band: Vec<usize> = (0..mesh.vertex_count())
                .filter(|&vertex| {
                    let point = mesh.positions[vertex];
                    let degrees = (point.x - joint.x)
                        .abs()
                        .atan2(point.z - joint.z)
                        .to_degrees();
                    mine[vertex]
                        && (45.0..=105.0).contains(&degrees)
                        && (0.0..=0.015).contains(&under(point))
                })
                .collect();
            assert!(
                band.len() > 50,
                "seed {seed}: only {} column vertices stand under the jawline's sides; the band is misread",
                band.len()
            );
            let deep: Vec<usize> = band
                .iter()
                .copied()
                .filter(|&vertex| under(mesh.positions[vertex]) >= 0.005)
                .collect();
            let before = mesh.clone();
            fair(&mut mesh, &rig, &traits);
            let unfaired = band
                .iter()
                .filter(|&&vertex| mesh.positions[vertex] == before.positions[vertex])
                .count();
            let faired = mesh.clone();
            shape(&mut mesh, &rig, &traits);
            let uncarved = deep
                .iter()
                .filter(|&&vertex| mesh.positions[vertex] == faired.positions[vertex])
                .count();
            println!(
                "seed {seed}: {} vertices under the jawline's sides, {unfaired} left out of the fairing; {} of them 5 mm or more under it, {uncarved} left out of the carve",
                band.len(),
                deep.len()
            );
            assert_eq!(
                unfaired,
                0,
                "seed {seed}: the fairing left {unfaired} of {} vertices under the jawline's sides where they were",
                band.len()
            );
            assert_eq!(
                uncarved,
                0,
                "seed {seed}: the carve left {uncarved} of {} vertices 5 mm or more under the jawline's sides where they were",
                deep.len()
            );
        }
    }

    #[test]
    fn the_fairing_keeps_a_lone_hanging_vertex_on_its_side() {
        // The defect (#517): the neck's graded split leaves quads with one
        // midpoint of a finer neighbour on a side, and the fairing's umbrella
        // pulled that midpoint a third of the way toward the finer side every
        // pass. On seed 42 three of them, under the ear, stood 3.2 to 3.4 mm
        // off their sides after the fairing, the carve turned that into a
        // bump 3 mm out, and the render drew a row of teeth. Read on the ones
        // the fairing holds, at the column's sides (`HOLD_AHEAD`).
        for seed in [42, 3, 0] {
            let (mut mesh, rig, traits) = before_the_fairing(seed);
            let neck = *rig.in_zone(Zone::Neck).first().expect("a neck");
            let lone = hangs(&mesh, rig.joints[neck].position);
            assert!(
                lone.len() > 20,
                "seed {seed}: only {} vertices hang alone on a side; the reading of a face's corners has changed",
                lone.len()
            );
            let was = mesh.clone();
            fair(&mut mesh, &rig, &traits);
            // What the fairing slid, not where a vertex stood: the skull's
            // own shaping leaves a few a fraction of a millimetre off. Half a
            // millimetre is a tenth of the defect: where the melt under the
            // chin moves a corner more than the vertex hanging beside it, a
            // few tenths stay.
            let worst = lone
                .iter()
                .map(|hang| slid(&mesh, hang) - slid(&was, hang))
                .fold(0.0f32, f32::max);
            println!(
                "seed {seed}: {} lone hanging vertices, the most slid {:.3} mm",
                lone.len(),
                worst * 1000.0
            );
            assert!(
                worst < 0.5e-3,
                "seed {seed}: the fairing slid a lone hanging vertex {:.2} mm across its side",
                worst * 1000.0
            );
        }
    }

    /// The default body's rig and head traits.
    fn default_frame() -> (Rig, HeadTraits) {
        let mut record = AvatarRecord::new("Landmarks", Archetype::default());
        record.sanitize();
        let rig = Rig::from_skeleton(&record.skeleton()).expect("the default body rigs");
        (rig, HeadTraits::of(&record.composites))
    }

    #[test]
    fn each_landmark_moves_the_surface_its_own_way() {
        // #527, read on the relief rather than on the built surface, where the
        // clavicle cannot be told from the chest's own bend: the bend IS the
        // shoulder line, and on the bodies judged the ridge added 1.6 to 4.9 mm
        // to a second difference down the chest that read −6.3 to 9.3 mm
        // without it.
        // The notch and the sternocleidomastoid have guards on the built body
        // in `tests/throat.rs`.
        let (rig, traits) = default_frame();
        let relief = Relief::of(&rig, &traits).expect("a person's throat has landmarks");
        let radius = relief.radius;
        let axis = relief.axis;
        let ahead = axis.z + relief.column;

        // The notch: its whole depth, dead back, on the midline at the crown.
        let notch = relief.push(Vec3::new(axis.x, relief.crown, ahead));
        assert!(
            (notch - Vec3::new(0.0, 0.0, -NOTCH_DEPTH * radius)).length() < 1e-6,
            "the notch moves the midline at the crown by {notch:?}"
        );

        // The clavicle: forward on its line, a third of the way out, and the
        // fossa back over it.
        let head = CLAVICLE_HEAD * radius;
        let side = axis.x + head + 0.3 * (relief.reach - head);
        let start = relief.crown - CLAVICLE_DROP * radius;
        let line = start + (relief.acromion - start) * 0.3;
        for (rise, raised) in [(0.0, true), (FOSSA_ABOVE * radius, false)] {
            let point = Vec3::new(side, line + rise, ahead);
            let out = (point - relief.centre).normalize_or_zero();
            let moved = relief.push(point).dot(out);
            let (named, outward) = if raised {
                ("clavicle", 1.0)
            } else {
                ("fossa", -1.0)
            };
            println!("the {named}: {:.2} mm out", moved * 1000.0);
            assert!(
                moved * outward > 0.001,
                "the {named} moves {:.2} mm out",
                moved * 1000.0
            );
        }

        // The sternocleidomastoid: its whole height, straight out, halfway
        // down its run at its own azimuth.
        let y = 0.5 * (relief.origin + relief.crown);
        let (sin, cos) = (0.5 * (SCM_TOP + SCM_FOOT)).to_radians().sin_cos();
        let flat = Vec3::new(sin, 0.0, cos);
        let moved = relief.push(Vec3::new(axis.x, y, axis.z) + flat * relief.column);
        let height = SCM_HEIGHT * radius * traits.brawn * traits.trapezius;
        assert!(
            (moved.dot(flat) - height).abs() < 0.02 * height && moved.y.abs() < 1e-6,
            "the sternocleidomastoid moves its line by {moved:?}, not {:.2} mm out",
            height * 1000.0
        );
    }

    #[test]
    fn the_landmarks_fade_with_padding_and_decline_a_beast() {
        let (rig, mut traits) = default_frame();
        let whole = Relief::of(&rig, &traits).expect("a person's throat has landmarks");
        traits.padding = 0.5 * LANDMARK_FAT;
        let half = Relief::of(&rig, &traits).expect("a half-padded throat keeps half");
        for (half, whole, named) in [
            (half.notch, whole.notch, "notch"),
            (half.ridge, whole.ridge, "clavicle"),
            (half.fossa, whole.fossa, "fossa"),
            (half.muscle, whole.muscle, "sternocleidomastoid"),
        ] {
            assert!(
                (half - 0.5 * whole).abs() < 1e-6 && whole > 0.0,
                "half the padding leaves the {named} {half} of {whole}"
            );
        }
        traits.padding = LANDMARK_FAT;
        assert!(
            Relief::of(&rig, &traits).is_none(),
            "a throat padded to `LANDMARK_FAT` keeps its landmarks"
        );
        // A quadruped's head and trunk are not a person's (#365).
        let beast = AvatarRecord::new(
            "Beast",
            Archetype::Quadruped(crate::QuadrupedParams::default()),
        );
        let rig = Rig::from_skeleton(&beast.skeleton()).expect("a quadruped rigs");
        assert!(
            Relief::of(&rig, &HeadTraits::of(&beast.composites)).is_none(),
            "a quadruped's throat has a person's landmarks"
        );
    }
}
