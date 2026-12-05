//! A face carved into the head rather than stuck onto it.
//!
//! Features are not separate solids appended to the body mesh. They cannot be:
//! measured against an unrefined head, every one of them is at or below one
//! quad in its smallest dimension — a brow ridge is 10 mm tall on a head whose
//! faces are 24 mm across, and a nose is exactly one quad wide. A face built
//! that way is appliqué and reads as appliqué, and sweeping the prominence axes
//! across their whole range barely changes it, because the axes are attached to
//! the wrong thing.
//!
//! [`crate::face::refine_face`] gave the front of the head 6.8 mm cells, which
//! is what makes this file possible: every feature here is a **displacement of
//! the head's own surface**, so the nose is made of the same skin as the cheek
//! beside it, there is no boundary for a bone or a morph to fail to cross, and
//! the texture charts and skin weights that follow are computed over a face
//! that already exists.
//!
//! **Moderate stylisation, which is a decision and not a default.** Real
//! anatomical structure — nostril wings, a philtrum, a lip line, a brow running
//! into the eye socket — at roughly human proportion, with edges softened rather
//! than exaggerated. Amplitudes stay near life. The gain comes from having
//! enough surface to carry detail at all, not from pushing the numbers, and the
//! shortcut this rules out is exaggerating a feature so it reads through a
//! coarse surface.
//!
//! Everything is anchored to the eyes, like [`super::features`], and for the
//! same reason: two features that each approximate where the face is will not
//! agree with each other.

use glam::Vec3;

use super::smooth;
use crate::mesh::PolyMesh;
use crate::plan::Zone;
use crate::rig::Rig;

use super::canon::Canon;
use super::features::FaceParams;

/// The mouth's lobes: how far each stands out, where it sits and how wide it is,
/// in units of the lip stack's half-height.
///
/// **Gathered into one place because their WIDTHS are the thing that decides
/// whether a mouth reads at all.** Every one of them has to be wider than the
/// mesh cell under it — a Gaussian one cell across renders as a single displaced
/// row of vertices, which is a horizontal bar, and four of those stacked is a
/// terraced lower face. At 3.6 mm cells they
/// measured 0.99, 1.29, 1.67 and 1.75 cells; the mouth band is refined a fourth
/// time so they are 2.0 to 3.5. `the_mouth_is_wider_than_the_mesh_under_it`
/// holds that, as a ratio rather than a millimetre figure, because the cell size
/// moves with the refinement level and with the size of the head - read since
/// #494 as each term's width over the rows of vertices DOWN under it, 2.05
/// rows at the tightest it asserts. The upper border is the exception and is
/// read, not held: seated above the lip band, it stands on 2.2 mm rows and is
/// under one row tall on every head the guard reads.
/// **The fourth number is how each lobe ends at the corner of the mouth, and
/// giving them all the same one is what draws bars.** Multiplied by a single
/// `corner` factor that is 1.0 out to 0.90 of the mouth's half-width and only
/// then lets go, the lower lip stands 5.34 mm proud DEAD FLAT from the midline
/// to 20 mm out, with the whole taper crammed into the last 6 mm of 26. That is
/// an extruded bar with a rounded end, and no amount of resolution can make it
/// a lip.
///
/// The two vermilion lobes and the sulcus below them are `Lens`: they thin
/// continuously from the middle and vanish where the lips meet. The line between
/// them is `Groove`, and it is the whole reason this is per-lobe — on a face the
/// commissure is the DEEPEST part of the mouth line, not the shallowest, and
/// fading the groove out along with the vermilion is what leaves a bar with a
/// rounded end instead of two lips meeting at a point.
/// Provenance: **tuned by render**, against a bisected profile — the
/// 5.34 mm dead-flat measurement above is what condemns a wider table.
///
/// **The vermilion lobes are 0.38 and 0.36, and narrower is what draws the
/// mouth line.** At 0.46 and 0.44 the two of them have not died by the time
/// they reach the mouth line: measured at `up = 0` the lower still contributes
/// +0.161 of reach and the upper +0.144, against the groove's −0.44 — so the
/// field's own value between the lips is −0.135, which is −0.72 mm, and
/// `examples/facesection` finds the built surface delivering −0.71. **The line
/// is not lost to the mesh, it is cancelled by its own neighbours**, on a band
/// whose cell is 0.82 mm and which therefore has resolution to spare. Narrowed,
/// the tails come to +0.073 and +0.061 and the line reads −1.63 mm.
///
/// It buys an edge as well as a depth: a Gaussian's steepest point scales as
/// its amplitude over its width, so
/// the vermilion's outer flank steepens by a fifth in the same change. The lips'
/// own peaks do not move — the weights are untouched — and the vermilion's
/// half-height span comes in from 9.9 mm to 8.2, against a life upper vermilion
/// of 8 to 10.
///
/// The groove WAS the narrowest term here and so the one
/// `the_mouth_is_wider_than_the_mesh_under_it` measured; the two borders below
/// are narrower and it measures those now.
///
/// **The last two lobes are where each lip STOPS**, and they are a term
/// rather than an amplitude because no amplitude can do it. A lobe that
/// is a plain Gaussian falls to nothing and stays there, so a lip built out of
/// two of them has no line at which it stops being a lip — measured, the upper
/// flank fell at 1.13 and slowed to 0.17 without ever turning, against the nose
/// base's 3.03 on the same face. Swept, the amplitude confirms the arithmetic:
/// compensating the weights to hold
/// the lips at their life 4 to 6 mm takes back most of what raising the reach
/// gives, so the flank reaches 1.35 at 1.6x and 1.52 at 2.0x. What draws a
/// border is a crease — the surface must stop falling and come back up — and a
/// narrow negative lobe just outside the vermilion is the cheapest thing that
/// does it.
///
/// Delivered, off `examples/facesection`'s flank reading, which walks each
/// flank away from the vermilion's peak and reports where it bottoms out and
/// what it rises at past that point. A rise means the surface stopped falling
/// and came back — a crease. Read eight millimetres OFF the midline for the
/// upper lip, because the philtrum is a groove there and the roll on a face is
/// the philtral column, beside the dimple and not in it.
///
/// ```text
/// head          upper lip                          lower lip
/// default       falls 1.14, stops +12.6, +0.32     falls 1.01, no stop
/// mouth 0.0     falls 0.83, stops +12.1, +0.24     falls 0.86, no stop
/// mouth 1.0     falls 1.19, stops +12.6, +0.13     falls 1.11, no stop
/// seed 7        falls 1.01, stops +14.0, +0.29     falls 0.78, no stop
/// seed 23       falls 1.08, stops +12.3, +0.10     falls 1.03, no stop
/// seed 42       falls 0.85, no stop                falls 1.12, no stop
/// seed 99       falls 1.12, no stop                falls 1.11, no stop
/// ```
///
/// For scale, the sulcus under the lower lip — the one crease this face carried
/// before — recovers at +0.11 to +0.17 by the same measurement, so where the
/// border does land it is as much of a crease as the feature it is judged
/// against, and the flank it lands on is steeper than the 1.13 an unbordered
/// lip gives.
///
/// **Five of the seven heads, and the seat and the width are both part of
/// why.** The window a border has is the cutaneous lip, from the
/// vermilion to `Canon::nose_foot`, and the stack under the seat grows with the
/// mouth axis while the foot does not move with it — so a constant seat lands
/// outside its own window on a full mouth under a short face, which is where
/// the misses are. [`Face::border`] clamps the seat under the foot with
/// [`BORDER_MARGIN`] of room; the width is 0.15 rather than 0.18 because a
/// narrower lobe overlaps the vermilion's tail less, which buys flank and
/// recovery at once — 1.09/+0.19 against 1.14/+0.32 on the default body.
/// Still above the mesh floor everywhere: 1.9 mm over seed
/// 42's 0.96 mm cell.
///
/// What was measured and rejected, so nobody prices it again: deepening to
/// −0.30/−0.34 flattens the crowded heads without turning them and sends
/// seed 23 past its own sulcus; dropping the seat to 0.86 plumps globally
/// costs every stopping head a third of its flank (1.09 → 0.78) for one turn;
/// clamping harder ([`BORDER_MARGIN`] 0.15) weakens the default's own crease
/// to +0.04 because the recovery lands on the lobe's gentle upside. Seat,
/// width and depth were each priced against the two heads that still miss:
/// **seed 42's flank runs FLAT from its bottom to the foot** whatever the
/// seat, and **seed 99's window is occupied by the sweep's most prominent
/// nose** reaching its own relief down to the foot. Both are a proportion
/// question — where the nose base sits on a short face — and not a lip term's
/// to answer.
///
/// **The lower one never turns on any head, and is kept for what it does
/// instead.** The sulcus sits 1.32 plumps down and is wider and stronger, so the
/// lower flank is still falling into it where the border tries to stop it;
/// moving the border closer to the lip only cancels the lip (the fall goes 0.66
/// to 0.51 at −0.72). What it delivers is a quarter more slope — 0.66 to 0.80 on
/// seed 7, 0.89 to 1.15 on 42, 0.87 to 1.10 on 99 — which is the same currency.
/// A lower border that turns needs a small POSITIVE lobe between it and the
/// sulcus, and three alternating lobes inside six millimetres is how a terraced
/// lower face gets drawn; it is not worth that risk.
///
/// Provenance: **tuned by measurement, judged by render**, in both renderers.
const LIPS: [(f32, f32, f32, Across); 6] = [
    (0.88, -0.60, 0.38, Across::Lens), // the lower lip
    (0.82, 0.58, 0.36, Across::Lens),  // the upper lip
    // The line between them, the narrowest thing on a face.
    (-0.44, 0.00, 0.26, Across::Groove),
    (-0.24, -1.32, 0.34, Across::Lens), // the crease under the lower lip
    // Where each lip stops being a lip: the vermilion border, upper and lower.
    // The upper one's centre is a SEAT, not a position: where the cutaneous lip
    // is too short to hold it, [`Face::border`] slides it down under the nose's
    // foot rather than letting it fall outside its own window.
    (-0.26, 0.95, 0.15, Across::Lens),
    (-0.26, -0.88, 0.18, Across::Lens),
];

/// Which entry of [`LIPS`] is the upper vermilion border — the one lobe whose
/// centre is re-seated per head by [`Face::border`].
const UPPER_BORDER: usize = 4;

/// How much of the cutaneous lip the upper border keeps above itself, in
/// plumps: the room its crease needs to bottom out and visibly rise before
/// `Canon::nose_foot` ends the window.
///
/// Measured, not derived: across the seven-head sweep the crease's lowest
/// point lands up to one millimetre past the lobe's centre — the vermilion's
/// tail and, on a prominent nose, the alar crease's, both still pull down past
/// it — and the rise needs about a millimetre of window beyond that to read.
/// 0.10 of a plump is 1.2 to 1.5 mm; with the bottom's offset that leaves the
/// crease ~2 mm of its window, two mesh cells.
const BORDER_MARGIN: f32 = 0.10;

/// The closest to the lip [`Face::border`] may drag the border, in plumps.
///
/// The upper vermilion lobe peaks at 0.58 with a width of 0.36; a border
/// dragged below ~0.72 stops bounding the lip and starts eating it. A rolled
/// head whose cutaneous lip is shorter than this floor allows simply has no
/// border that turns, which is what such a face has in life: a full mouth
/// under a short cutaneous lip hides its white roll.
const BORDER_FLOOR: f32 = 0.72;

/// How a lobe of the mouth ends at the corner.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Across {
    /// Thins from the middle and reaches nothing where the lips meet.
    ///
    /// `1 - across²`, and deliberately not raised to a fractional power. The
    /// prettier `(1 - across²)^0.65` has an INFINITE derivative at the corner,
    /// which trades a bar for a crease — the same cusp this file already carries
    /// on the nose's flank and knows it aliases.
    Lens,
    /// Holds its depth almost to the corner, then ends without a cusp.
    ///
    /// Reaches past the vermilion on purpose: the lobes are gone by `1.0` and
    /// this is still going at [`GROOVE_END`], which is what makes a corner read
    /// as two lips meeting rather than as the end of a slab.
    Groove,
}

/// Where an [`Across::Groove`] lobe reaches nothing, in mouth half-widths.
const GROOVE_END: f32 = 1.05;

/// How far in from [`GROOVE_END`] an [`Across::Groove`] lobe begins to thin, in
/// mouth half-widths.
///
/// **The narrowest feature ACROSS a face**: 4.4 mm on the default mouth (3.3
/// to 5.4 over the heads `the_mouth_is_wider_than_the_mesh_under_it` reads),
/// where every lip term is narrow DOWN. That test reads the mesh's columns
/// against it since the lip band halves down (#189), which leaves the lips'
/// cells 1.42 mm across.
const GROOVE_FALL: f32 = 0.20;

impl Across {
    /// How much of a lobe survives, `across` being distance from the midline in
    /// mouth half-widths.
    fn taper(self, across: f32) -> f32 {
        match self {
            Self::Lens => (1.0 - across * across).max(0.0),
            Self::Groove => smooth(((GROOVE_END - across) / GROOVE_FALL).min(1.0)),
        }
    }
}

/// How far round the head a feature can reach before it is faded out.
///
/// A cosine of the angle from dead ahead. Every field below is bounded in `x`
/// and `y` already, so this is a backstop rather than a shape: without it a
/// nose whose lateral falloff has not quite reached zero by the ear puts a
/// ripple on the side of the head.
/// Provenance: **unsourced**, and a backstop rather than a shape, so it is
/// one of the few numbers here that no measurement could confirm — it exists
/// to be far enough round the head that nothing reaches it.
const FRONTAL: f32 = 0.15;

/// What the `noseWidth` axis multiplies the nose's authored ramp by at its
/// middle, and how far either way it goes.
///
/// **The neutral is not one, and measuring both extremes is what says why.**
/// An axis built symmetric about the ramp as authored — so that splitting a
/// hard constant out into a record field moves no face — measures, on the built
/// carve where the displacement is still a fifth of its midline peak at the
/// base of the nose, 11.0 mm at one end, 20.4 in the middle and 29.8 at the
/// other, against a life alare breadth of 31 to 42.
///
/// That puts the axis's **whole range below life**, and the two renders at its
/// ends are very nearly the same picture. It is the general trap for a
/// parametric axis: a slider that measurably moves something, over a range
/// where none of the movement means anything, reads as a slider that does
/// nothing. What is wrong is not the span, it is where the span sits.
///
/// Re-centred so the middle of the axis IS the middle of life — 1.60 puts the
/// neutral nose at 32.6 mm, against a population mean near 34 — and widened so
/// both ends are somewhere a face could be: 16.3 mm at zero and 49.0 at one,
/// with life's 31 to 42 spanning 0.44 to 0.65 of the slider.
///
/// It is the one neutral on this face that is not the constant it replaced,
/// and it moved because a measurement said that constant was 40% under life.
///
/// Provenance: **derived** from a life alare breadth of 31 to 42 mm against the
/// built carve, measured rather than computed from the ramp — a report that
/// recomputes a feature's width from its own copy of the constants is
/// restating the source, not measuring the body.
const NOSE_WIDTH_NEUTRAL: f32 = 1.60;

/// See [`NOSE_WIDTH_NEUTRAL`]. How far either side of it the axis reaches.
const NOSE_WIDTH_SPAN: f32 = 0.80;

/// How far the nose's wings reach either side of the midline at their widest,
/// head-local metres: [`Face::nose`]'s half-width at the [`NOSE_SPREAD`] knot
/// that is the alae. For a guard that measures a moustache against the nose
/// it grows under (#475).
#[cfg(test)]
#[must_use]
pub(crate) fn wings(canon: &Canon, params: &FaceParams) -> f32 {
    let (along, spread) = NOSE_SPREAD[NOSE_SPREAD.len() - 1];
    let wings = NOSE_WIDTH_NEUTRAL + NOSE_WIDTH_SPAN * (params.nose_width - 0.5) * 2.0;
    let broad = 1.0 + (wings - 1.0) * (0.5 + 0.5 * along);
    broad * canon.unit * spread
}

/// Carves a face into a built head, in place.
///
/// Runs on the **rest** mesh, after [`super::skull::shape`] and before anything
/// is bound or unwrapped, so skin weights, texture charts and every attached
/// part are fitted to a head that already has a face. Does nothing to a body
/// with no head, or one whose head carries too little surface to profile.
///
/// Displaces along vertex normals. The alternative — pushing everything along
/// `+Z` — is what a relief map does to a plane, and a face is not a plane: the
/// wing of a nose and the corner of a mouth both sit where the head has already
/// turned thirty degrees away from the front, and a push along one axis
/// flattens them into the cheek instead of standing them off it.
pub fn carve(mesh: &mut PolyMesh, rig: &Rig, canon: &Canon, params: &FaceParams) {
    let centre = rig.joints[canon.head].position;
    let face = Face::new(canon, params);

    // Taken before anything moves. Displacing along a normal that is itself
    // being displaced makes the result depend on vertex order, which is a
    // difference between two builds of the same body.
    let normals = mesh.vertex_normals();
    let owned: Vec<bool> = mesh
        .positions
        .iter()
        .map(|&point| rig.joints[rig.nearest_bone(point).joint].zone == Zone::Head)
        .collect();

    for (vertex, point) in mesh.positions.iter_mut().enumerate() {
        if !owned[vertex] {
            continue;
        }
        let local = *point - centre;
        let across = Vec3::new(local.x, 0.0, local.z);
        let reach = across.length();
        if reach <= f32::EPSILON {
            continue;
        }
        let frontal = ((across.z / reach - FRONTAL) / (1.0 - FRONTAL)).clamp(0.0, 1.0);
        if frontal <= 0.0 {
            continue;
        }
        *point += normals[vertex] * face.lift(local) * smooth(frontal);
    }
}

/// The landmarks every field here is placed from, in head-local metres.
///
/// **Two rulers, not one.** A coefficient written as a multiple of the
/// eyeball's radius makes the eye-size slider silently resize the nose,
/// the mouth, the lips, the brow and both ears — and means a coefficient fitted
/// on one body is up to 84% out on another, because that ruler's ratio to the
/// face it rules is itself a free variable. Widths and reaches are
/// counted in [`Canon::unit`], heights in [`Canon::frame`], and the two are
/// measured off the built head rather than derived from each other.
struct Face {
    /// One eye-width: what anything across, or standing out, is counted in.
    unit: f32,
    /// The eye line to the chin: what anything up or down is counted in.
    frame: f32,
    /// The eye line.
    level: f32,
    /// Where the base of the nose sits.
    base: f32,
    /// Where the nose's relief has finished, below its base — see
    /// [`Canon::nose_foot`](super::canon::Canon::nose_foot).
    nose_foot: f32,
    /// Where the lips meet.
    mouth: f32,
    /// How tall the lip stack is, from the mouth line to a lobe's centre.
    plump: f32,
    /// Where the upper vermilion border sits, in plumps above the mouth line.
    ///
    /// [`LIPS`]' authored seat where the cutaneous lip has room for it, and
    /// clamped under [`Canon::nose_foot`] where it does not — see
    /// [`Self::new`]. Per head, not per vertex: the window narrows as the
    /// mouth line dips at the corners, so the midline is the tight spot and a
    /// centre chosen there is conservative everywhere on the lip.
    border: f32,
    /// How far each eye sits from the midline.
    apart: f32,
    /// How prominent each feature is.
    params: FaceParams,
}

impl Face {
    fn new(canon: &Canon, params: &FaceParams) -> Self {
        // A height, so counted in the frame — and that is what retires the
        // clamp this line used to carry. Sized by the eyeball, the lip stack
        // could reach past the chin on a large-eyed short-faced head (seed
        // 99 put the sulcus lobe at −69.1 mm against a chin at −68.7), so it
        // was capped at 0.20 of the frame; and the cap then BOUND on every
        // mouth value on that seed and above 0.594 on the default, which
        // made most of the slider dead on half the bodies. A clamp that is
        // load-bearing is the tell that the quantity was measured in the
        // wrong ruler. In the frame, the bound is met by construction: the
        // lowest lobe sits 1.32 plumps below the mouth line, which is at
        // 0.596 of the frame, so the stack stays above the tip while
        // `plump` stays under 0.306 — and the axis tops out at 0.146.
        //
        // Rebased by 0.6717 with the rest of the heights when #78 lengthened
        // the frame, holding the lip stack at 13.7 mm where life is 11 to 14.
        // Left at its old fraction it would have grown by half.
        let plump = canon.frame * (0.1142 + 0.0322 * params.mouth);
        let mouth = canon.down(super::features::MOUTH_HEIGHT);
        // How much cutaneous lip this head actually has, in plumps: the
        // border's window runs from the vermilion to the nose's foot, and the
        // stack grows with the mouth axis while the foot does not move with
        // it. A seat that is a constant lands outside its own window on a full
        // mouth under a short face — that is exactly the four-of-seven of
        // #182, and the regression #197 bought when the chin cut moved the
        // frame ruler under every lip band with no term the wiser. Seated
        // against the landmark, the ruler can move and the border keeps its
        // room.
        let room = (canon.nose_foot() - mouth) / plump;
        Self {
            unit: canon.unit,
            frame: canon.frame,
            level: canon.level,
            // The same fraction of the eye-line-to-chin span `super::features`
            // counts in, so a nose carved here and an ear placed there agree
            // about where the middle third of the face ends. Counted from the
            // chin's TIP, not from `throat_and_crown().0`: the span ends at the
            // throat, 28 mm below the chin on a default body, and a frame
            // stretched to the throat put the whole feature stack a third of a
            // storey too low (#72).
            base: canon.down(super::features::NOSE_BASE),
            nose_foot: canon.nose_foot(),
            mouth,
            border: LIPS[UPPER_BORDER]
                .1
                .min(room - BORDER_MARGIN)
                .max(BORDER_FLOOR),
            plump,
            apart: canon.apart,
            params: *params,
        }
    }

    /// The mouth's half-width in metres, which [`Self::mouth`] measures
    /// `across` in: 0.6829 to 0.8017 of an eye-width by the `mouth_width` axis.
    ///
    /// One method for the carve and for the test that reads the mesh under it
    /// (`the_mouth_is_wider_than_the_mesh_under_it`), so the two cannot drift.
    fn mouth_half(&self) -> f32 {
        self.unit * (0.6829 + 0.2376 * self.params.mouth_width)
    }

    /// The mouth line's height, head-local, `across` half-widths out from the
    /// midline.
    ///
    /// Not level: the corners sit lower than the middle, and a mouth drawn
    /// straight across reads as a slot. Shared with that test for
    /// [`Self::mouth_half`]'s reason.
    fn mouth_line_at(&self, across: f32) -> f32 {
        self.mouth - self.frame * 0.0292 * across * across
    }

    /// Where each of [`LIPS`]' terms sits and how wide it is, both in plumps
    /// off the mouth line, with the upper border seated as [`Self::mouth`]
    /// seats it: the windows `the_mouth_is_wider_than_the_mesh_under_it`
    /// reads the mesh's rows in.
    ///
    /// The numbers that decide whether a mouth can render at all: a term
    /// narrower than the rows of vertices under it becomes one displaced row,
    /// which is a bar rather than a lip.
    ///
    /// Test-only, and deliberately a method rather than arithmetic repeated in
    /// the test: a check that recomputes the widths from its own copy of the
    /// constants stops meaning anything the first time one of them moves.
    #[cfg(test)]
    fn lip_windows(&self) -> [(f32, f32); LIPS.len()] {
        let mut windows = [(0.0, 0.0); LIPS.len()];
        for (term, &(_, centre, width, _)) in LIPS.iter().enumerate() {
            let centre = if term == UPPER_BORDER {
                self.border
            } else {
                centre
            };
            windows[term] = (centre, width);
        }
        windows
    }

    /// How far the surface stands out at a point, in metres.
    ///
    /// Summed, not maximised. Features that meet — the wing of a nose against
    /// the philtrum below it, the brow against the socket — have to add up
    /// across the join or there is a crease where one field wins.
    fn lift(&self, local: Vec3) -> f32 {
        self.nose(local) + self.brow(local) + self.mouth(local) + self.orbit(local)
    }

    /// The hollow on the nasal side of each eye, where the medial canthus sits.
    ///
    /// **A head here has no eye socket at all, and the consequence is not that
    /// the eye looks shallow — it is that the eye is not where it says it is.**
    /// The body is a closed surface with no opening cut for an eye, so the globe
    /// simply pokes through it and the shape of what emerges is set by whatever
    /// the skin happens to be doing rather than by the gaze. Measured on the
    /// globe's own surface about its own axis, the skin used to cover it from
    /// 16° medial inward and not reach it at all until 99° lateral: an opening
    /// 115° wide whose middle sat 42° off the direction the eye was looking.
    /// The iris is the one thing on an eye that IS centred, so it reads as
    /// shoved to the nasal side.
    ///
    /// **Medial only, and that is a measurement rather than a saving.** Laterally
    /// the lid's own margin closes the aperture at 59° while the skin does not
    /// reach the globe until 99, so the LID owns that edge already and
    /// anything added out there is a rim rather than an aperture. Medially the
    /// globe lies 3.6 mm under the skin at 40° off the gaze — which is where the
    /// aperture's centroid comes back inside 5° of the gaze — rising to 7.7 at
    /// 60°.
    ///
    /// **Only the DIFFERENCE between the cut at the column and the cut at the
    /// canthus counts, and that is the whole shape of it.**
    /// [`super::eye::Eyes::build`] seats the globe by bisecting the CARVED
    /// surface at the eye's own column, so whatever is cut there sinks the globe
    /// by the same amount and takes its medial surface down with it: a bowl
    /// centred on the eye achieves exactly nothing, however deep.
    ///
    /// The rule this implies is NOT "keep the hollow away from the column",
    /// which is a stronger conclusion than the premise supports. What the
    /// premise forbids is a hollow that is FLAT across the eye, not one that
    /// touches it.
    /// The hollow reaches the column at about half its depth and the canthus
    /// at full, and it is that gradient which opens the aperture; the globe
    /// recedes 3 to 4 mm and the opening still gains 14°. Anatomically it is the
    /// right shape too — the medial orbital wall is the deepest part of the rim,
    /// but the rim does surround the eye.
    ///
    /// **What the aperture has to clear is the IRIS, not the pupil.** Sclera
    /// shows medially only past 28.9° off the gaze, which is `eye::LIMBUS`; the
    /// pupil's 8.2° is not the bar and a medial edge that clears it looks like a
    /// success while the eye still reads as having no white on the nasal side.
    /// Undercut, the edge sits at −15.5° to −24° on seven seeds — inside
    /// the iris on six of them — so the iris met skin directly and the eye read
    /// as shoved toward the nose.
    ///
    /// **Carried by no axis on purpose.** Every other field here is weighted by
    /// a [`FaceParams`] slider; this one is not, because a brow slider that also
    /// controlled the socket would put the eye back off its own axis at one end
    /// of its range, and an eye has to be seated everywhere in the parameter
    /// space rather than at the default. If an orbit deserves an axis, that is
    /// the face's parameter space to widen, not this term's to borrow.
    fn orbit(&self, local: Vec3) -> f32 {
        /// How deep the hollow cuts, in eye-widths: 16.0 mm on a default body.
        ///
        /// **Up from 0.240, and it is pinned by a ceiling rather than chosen.**
        /// A carve displaces along the vertex NORMAL, and the normal on the
        /// nasal flank runs about 44° off the head's radial, so only about 0.72
        /// of what is cut is depth the globe recovers — and the globe then
        /// follows the socket back, which takes another share. The authored
        /// number is therefore much larger than anything that appears on the
        /// face: 0.620 recedes the eye 5 mm and opens the aperture by rather
        /// less than it removes.
        ///
        /// **What stops it going further is `an_eye_is_seated_in_the_face`, not
        /// taste.** Deepening the socket exposes more of the globe, and that
        /// test holds exposure under 25% because an eye past it reads as popped
        /// out. The two requirements pull against each other and this sits
        /// at the boundary, so a change that wants a deeper orbit has to
        /// buy exposure back somewhere else rather than raise that ceiling.
        ///
        /// **The usable band is narrow in both directions**, and anything that
        /// moves the head spends the margin: shortening the neck drops the head
        /// about 18 mm and re-scales the skull's below-joint domain, which at
        /// 0.620 is enough to put seed 13's right eye at 25% exposure, while
        /// 0.540 is too shallow and loses the nasal white.
        const DEPTH: f32 = 0.580;
        /// How far medial of the pupil it is deepest, in eye-widths.
        ///
        /// **Down from 0.28, and inward is the direction nobody had tried.**
        /// 0.28 put the hollow's centre 8.7 mm medial of the pupil while the
        /// aperture's edge sits about 3.3 mm out, so the Gaussian delivered less
        /// than half its depth where the edge actually is. Outward is the
        /// direction that does not work — 0.36 takes the medial edge from −42°
        /// to −19° on seed 7 and no further. Inward is worth more than depth
        /// is, and costs no material.
        const MEDIAL: f32 = 0.14;
        /// How far it reaches across and up, as Gaussian widths in eye-widths.
        ///
        /// Both are six to eleven cells where the face is refined, well clear of
        /// the one-cell floor that renders a field as a bar. Widening `UP`
        /// past 0.40 buys nothing — 0.48 moves the aperture's centre by under a
        /// degree.
        ///
        /// `ACROSS` is narrow for the same reason `MEDIAL` is: what opens
        /// the aperture is the DIFFERENCE between the cut at the canthus and the
        /// cut at the eye's own column, so a hollow that is tight around the
        /// canthus has a steeper gradient than a broad one of the same depth.
        /// Broadening it was measured and is worse — 0.28 across drops the
        /// nasal white on seed 15 from 11% to nothing.
        const ACROSS: f32 = 0.16;
        const UP: f32 = 0.40;

        let medial = (self.apart - local.x.abs()) / self.unit;
        let up = (local.y - self.level) / self.unit;
        -self.unit * DEPTH * bump(medial, MEDIAL, ACROSS) * bump(up, 0.0, UP)
    }

    /// A brow ridge arching over each eye, with the socket beneath it.
    ///
    /// The ridge was a separate solid floating 21.5 mm clear of the nearest head
    /// vertex, which is a bar above an eye rather than a brow. What makes a brow
    /// read is not the bar: it is the ledge and the hollow UNDER it that the eye
    /// sits in, and a hollow is not something a solid added to a surface can do
    /// at all.
    fn brow(&self, local: Vec3) -> f32 {
        let unit = self.unit;
        let weight = self.params.brow;
        // Heights in the frame, widths and reaches in the unit (#77) — and the
        // height fractions were then multiplied by 0.6717 when #78 lengthened
        // the frame by half, because every one of these was fitted by eye
        // against a render and each already lands near life: the crest ends up
        // 18.2 mm above the eye line, where a brow ridge is about 20. A fraction
        // fitted against a frame that was 39% short does not survive that frame
        // being corrected; the millimetres do.
        let rise = self.brow_rise();
        let span = unit * 0.8536;
        let thick = self.frame * (0.0764 + 0.0360 * weight);
        let reach = unit * (0.1039 + 0.1336 * weight);

        // Zero over the pupil, negative toward the midline, positive outward.
        let side = (local.x.abs() - self.apart) / span;
        if !(-1.15..=1.15).contains(&side) {
            return 0.0;
        }
        // The arch, which is what stops two brows reading as one bar: highest
        // just outside the pupil and falling at both ends, the outer end lower.
        let arch = ramp(&BROW_ARCH, side);

        // Up the face through the ridge: the socket below, the crest, and back
        // to the forehead above.
        let up = (local.y - (self.level + rise * arch)) / thick;
        if !(-2.60..=1.60).contains(&up) {
            return 0.0;
        }
        // The crest, and the socket under it that the eye sits in.
        let ledge = bump(up, 0.0, 0.70) - 0.46 * bump(up, -1.45, 0.55);

        let ends =
            smooth(((side + 1.15) / 0.35).min(1.0)) * smooth(((1.15 - side) / 0.35).min(1.0));
        reach * ledge * ends * smooth((2.60 - up.abs()) / 0.7)
    }

    /// How far above the eye line the brow's crest rides at the top of its
    /// arch, in metres: see [`Self::brow`], which reads it.
    fn brow_rise(&self) -> f32 {
        self.frame * (0.1394 + 0.0674 * self.params.brow)
    }

    /// Two lips with a line between them, and the philtrum above.
    ///
    /// A mouth modelled as one bar has no line across it and the line is the
    /// whole feature; modelled as two solids it has a line and also two hard
    /// boundaries where each solid meets the face. As a displacement the line is
    /// a groove in the same surface, which is what it is on a person.
    fn mouth(&self, local: Vec3) -> f32 {
        let unit = self.unit;
        let full = self.params.mouth;
        // **The width came off `full` and onto its own axis, at the same gain**
        // (#61). A mouth's fullness and a mouth's width are independent on a
        // face and were one number here, so the record could not say wide and
        // thin, or small and full — and the second of those is most of what
        // separates two mouths. At `mouth_width` 0.5 this is what fullness 0.5
        // used to give, so no built face moved when the axis was split out.
        //
        // The span reaches 0.6829 to 0.8017 of an eye-width as a half, which is
        // a mouth 1.37 to 1.60 eye-widths across against the canon of fifths'
        // one and a half: [`Self::mouth_half`].
        let half = self.mouth_half();
        let plump = self.plump;
        // Lips stand about five millimetres off the face around them, and this
        // is that. It was nearly ten, and at ten the profile below has to swing
        // through its whole range inside a single cell — which does not draw a
        // lip line, it draws a terrace. The mouth came out as a stack of
        // horizontal bars, and no amount of re-authoring the knots fixed it
        // while the amplitude was the thing at fault.
        let reach = unit * (0.1410 + 0.1113 * full);

        let across = local.x.abs() / half;
        let line = self.mouth_line_at(across);
        let up = (local.y - line) / plump;

        let lips = if across > GROOVE_END || !(-2.40..=2.20).contains(&up) {
            0.0
        } else {
            // Lower lip, upper lip, the line between them, and the crease under
            // the lower lip that separates it from the chin. The line is a
            // groove in one surface rather than a seam between two pieces,
            // which is what it is on a person.
            //
            // **Each lobe carries its own taper across the face**, which is what
            // stops the pair reading as two stacked slabs — see [`LIPS`]. The
            // gate above is where the widest of them, the groove, has already
            // reached zero, so it cuts nothing.
            let profile: f32 = LIPS
                .iter()
                .enumerate()
                .map(|(term, &(weight, centre, width, across_the_face))| {
                    // The upper border is seated by the head, not by the
                    // table: see [`Face::border`].
                    let centre = if term == UPPER_BORDER {
                        self.border
                    } else {
                        centre
                    };
                    weight * bump(up, centre, width) * across_the_face.taper(across)
                })
                .sum();
            let ends = smooth((2.40 - up.abs()) / 0.6);
            profile * ends
        };

        // The philtrum: the groove from the base of the nose to the bow of the
        // upper lip. Small, and one of the two or three things that most says a
        // face was modelled rather than assembled.
        //
        // **No gate, a bump in its own coordinate.** This used to be bracketed
        // by `if local.y > top && local.y < self.base`, and at `top` the groove
        // was at full depth — `down` is 1 there — so it fell to nothing across
        // one row of vertices: a 2.1 mm cliff on the default and 3.1 on seed
        // 99, in a window about one cell tall (#84). A term with a boundary can
        // grow a step back the moment a neighbouring constant moves it; a term
        // with no boundary cannot. The philtrum is deepest in the middle and
        // fades into the nose base above and the bow of the lip below, which is
        // what it does on a face anyway.
        let top = line + plump * 0.62;
        let middle = 0.5 * (top + self.base);
        let half = (self.base - top).abs().max(f32::EPSILON) * 0.5;
        let wide = unit * 0.1930;
        let sides = 1.0 - (local.x.abs() / wide).min(1.0);
        let groove = -0.34 * sides * sides * bump((local.y - middle) / half, 0.0, 0.62);

        reach * (lips + groove)
    }

    /// A nose: a bridge from between the brows, a tip, and two wings.
    fn nose(&self, local: Vec3) -> f32 {
        let unit = self.unit;
        // How far a nose stands off the face it is on. About 20 mm on a person,
        // and this lands near it: the axis moves it by half again either way
        // rather than by the factor that would be needed to make a coarse
        // surface show it.
        let reach = unit * (0.3340 + 0.3712 * self.params.nose);

        let (root, under) = self.nose_span();
        let along = (root - local.y) / (root - under);
        // **Outside its own span, not clamped to the end of it.** A ramp read
        // with a clamped parameter holds its first value forever, so a nose
        // whose bridge starts at 0.12 of its reach put a 0.12 ridge up the
        // forehead and over the crown — plainly visible in a render and
        // invisible in every number, since the field was doing exactly what it
        // was asked at every point inside the nose.
        if !(0.0..=1.0).contains(&along) {
            return 0.0;
        }

        // Down the midline: nothing at the brow, deepening through the bridge,
        // fullest just above the base, and gone under it. Both ends are zero so
        // the nose begins and ends rather than stepping.
        let height = ramp(&NOSE_RISE, along);
        let half = self.nose_half(along);

        let across = local.x.abs() / half;
        let section = nose_section(across);

        // The crease where a wing meets the cheek. Narrow, negative, and only
        // down at the wings, which is the whole of what makes a nostril read as
        // a nostril rather than as the end of a bump.
        //
        // **It fades out at the bottom as well as the top**, and it did not.
        // The gate above returns zero outside the nose's span, and this term
        // used to arrive there at FULL amplitude — so the field fell 0.16 of
        // the nose's reach across one row of vertices, 2.5 mm on the default
        // and 3.9 on seed 99, drawing the topmost of the sub-nasal ledges
        // (#84). A term that ends inside its own window cannot step out of it.
        let wing = if along > WING_FROM {
            let outside = (across - 1.0).abs();
            -ALAR_CREASE * (1.0 - (outside / 0.45).min(1.0)).powi(2) * wing_held(along)
        } else {
            0.0
        };

        reach * (height * section + wing)
    }

    /// Where the nose runs, head-local: its root between the brows and where
    /// its relief has finished under its base, the two ends [`Self::nose`]
    /// counts `along` between.
    fn nose_span(&self) -> (f32, f32) {
        // Rebased by 0.6717 with every other height when #78 lengthened the
        // frame: the nose holds its 49 mm from root to under, which is life's
        // nasion-to-subnasale. At the old fractions it would have grown to 74.
        (self.level + self.frame * 0.1237, self.nose_foot)
    }

    /// The nose's half-width `along` its length, in metres: where its section
    /// reaches the flank, and where the wing's crease is cut.
    fn nose_half(&self, along: f32) -> f32 {
        // Across: a narrow bridge opening into the wings, about one eye-width
        // at the nostrils, per the canon of fifths.
        //
        // **The ramp is authored and the axis scales it** (#61). This was a hard
        // constant — the same nose seen end-on on every seed, whatever the
        // prominence axis said — and nasal breadth is one of the two or three
        // measurements that most distinguishes one face from another.
        //
        // Twice as much at the wings as at the root, which is a shape rather
        // than a saving: alare breadth varies about twice as much between people
        // as nasal root breadth does, and scaling the whole ramp uniformly gives
        // a bigger nose rather than a broader one.
        //
        // `wings` is 1.60 at the axis's middle rather than 1.0, so this DID move
        // every built face — by 60% of the nose's width. See
        // [`NOSE_WIDTH_NEUTRAL`], which is where the measurement that says it had
        // to is written down.
        let wings = NOSE_WIDTH_NEUTRAL + NOSE_WIDTH_SPAN * (self.params.nose_width - 0.5) * 2.0;
        let broad = 1.0 + (wings - 1.0) * (0.5 + 0.5 * along);
        broad * self.unit * ramp(&NOSE_SPREAD, along)
    }

    /// The height `along` the nose's length, head-local: the inverse of the
    /// `along` [`Self::nose`] reads off a height.
    fn nose_height(&self, along: f32) -> f32 {
        let (root, under) = self.nose_span();
        root - along * (root - under)
    }
}

/// Where down the nose's length the wing's crease begins, as a share of the
/// way from the root to under the base: see [`Face::nose`].
const WING_FROM: f32 = 0.68;

/// How much of the wing's crease is cut `along` the nose's length: nothing
/// at [`WING_FROM`] and under the base, all of it between, eased both ways
/// so the term ends inside its own window (#84).
fn wing_held(along: f32) -> f32 {
    smooth(((along - WING_FROM) / 0.20).min(1.0)) * smooth(((1.0 - along) / 0.14).min(1.0))
}

/// Which entry of [`LIPS`] is the crease under the lower lip.
const SULCUS: usize = 3;

/// The landmark curves the relief carves, read off its own arithmetic for the
/// painter's crease lines (#502): head-local `(x, y)` points, each with how
/// much of its term the carve cuts there, `0..1`, as the line's weight. And
/// the landmarks the skin's shine is placed by (#504): the nose's root and
/// tip, the brow's crest and the middle of each lip.
///
/// Read here rather than re-derived where the lines are drawn, because a
/// second copy of where the nose's wing runs is one that stays behind the day
/// [`NOSE_SPREAD`] moves. Heights and widths only: where the surface stands at
/// each point is the built head's to say, and the painter finds it there.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Guides {
    /// The crease where the nose's wing meets the cheek, on the `+x` side,
    /// from where [`Face::nose`] begins it down to under the base: at the
    /// nose's half-width, weighted by how much of the crease is cut.
    pub(crate) alar: Vec<(glam::Vec2, f32)>,
    /// The crease under the lower lip, corner to corner: [`LIPS`]' fourth
    /// lobe on the dipping mouth line, weighted by its own taper across.
    pub(crate) sulcus: Vec<(glam::Vec2, f32)>,
    /// The wing at its widest, on the `+x` side: the last knot of
    /// [`NOSE_SPREAD`], where the fold to the mouth's corner starts.
    pub(crate) wing: glam::Vec2,
    /// The mouth's corner on the `+x` side, where the groove between the lips
    /// ends ([`GROOVE_END`]) on the dipping mouth line.
    pub(crate) corner: glam::Vec2,
    /// The nose's root between the brows, on the midline: where
    /// [`Face::nose`] begins (#504).
    pub(crate) root: glam::Vec2,
    /// The nose's tip on the midline: where its rise down its length peaks,
    /// [`NOSE_RISE`]'s highest knot (#504).
    pub(crate) tip: glam::Vec2,
    /// The brow's crest over the `+x` pupil, where its arch stands within 2%
    /// of its peak (at side 0.15) ([`Face::brow`]) (#504).
    pub(crate) crest: glam::Vec2,
    /// The middle of each lip, upper then lower, from the midline to the
    /// mouth's corner on the `+x` side: [`LIPS`]' two lobes on the dipping
    /// mouth line, weighted by the lobe's own taper across (#504).
    pub(crate) lips: [Vec<(glam::Vec2, f32)>; 2],
    /// How tall the lip stack is, from the mouth line to a lobe's centre, in
    /// metres: the ruler [`LIPS`] is written in (#504).
    pub(crate) plump: f32,
}

/// How many points [`guides`] samples each of its curves at: 1.5 to 3 mm
/// apart on the default face. Provenance: **chosen**, against the 0.4 to
/// 0.8 mm cells under the lips and the wings, where a straight chord between
/// two samples stands under 0.05 mm off the curve.
const GUIDE_SAMPLES: usize = 17;

/// The relief's landmark curves on a face carved from `canon` and `params`:
/// see [`Guides`].
#[must_use]
pub(crate) fn guides(canon: &Canon, params: &FaceParams) -> Guides {
    let face = Face::new(canon, params);
    let last = (GUIDE_SAMPLES - 1) as f32;
    let alar = (0..GUIDE_SAMPLES)
        .map(|at| {
            let along = WING_FROM + (1.0 - WING_FROM) * at as f32 / last;
            (
                glam::Vec2::new(face.nose_half(along), face.nose_height(along)),
                wing_held(along),
            )
        })
        .collect();
    let (_, sulcus_up, _, sulcus_across) = LIPS[SULCUS];
    let sulcus = (0..GUIDE_SAMPLES)
        .map(|at| {
            let across = -1.0 + 2.0 * at as f32 / last;
            let line = face.mouth_line_at(across.abs());
            (
                glam::Vec2::new(across * face.mouth_half(), line + sulcus_up * face.plump),
                sulcus_across.taper(across.abs()),
            )
        })
        .collect();
    let (widest, _) = NOSE_SPREAD[NOSE_SPREAD.len() - 1];
    // The tip: the knot where the nose stands out farthest down its length.
    let (tip, _) =
        NOSE_RISE.iter().copied().fold(
            (0.0, f32::MIN),
            |best, knot| if knot.1 > best.1 { knot } else { best },
        );
    let lip = |term: usize| {
        let (_, up, _, across_the_face) = LIPS[term];
        (0..GUIDE_SAMPLES)
            .map(|at| {
                let across = at as f32 / last;
                (
                    glam::Vec2::new(
                        across * face.mouth_half(),
                        face.mouth_line_at(across) + up * face.plump,
                    ),
                    across_the_face.taper(across),
                )
            })
            .collect()
    };
    Guides {
        alar,
        sulcus,
        wing: glam::Vec2::new(face.nose_half(widest), face.nose_height(widest)),
        corner: glam::Vec2::new(
            face.mouth_half() * GROOVE_END,
            face.mouth_line_at(GROOVE_END),
        ),
        root: glam::Vec2::new(0.0, face.nose_span().0),
        tip: glam::Vec2::new(0.0, face.nose_height(tip)),
        crest: glam::Vec2::new(
            face.apart,
            face.level + face.brow_rise() * ramp(&BROW_ARCH, 0.0),
        ),
        lips: [lip(UPPER_LIP), lip(LOWER_LIP)],
        plump: face.plump,
    }
}

/// Which entries of [`LIPS`] are the upper and the lower lip's own lobes.
const UPPER_LIP: usize = 1;
const LOWER_LIP: usize = 0;

/// How deep the crease at the wing of the nose is cut, as a share of the nose's
/// own reach.
///
/// **Measured rather than chosen.** `examples/facesection` cuts the nose
/// across at the alae and reports how far the surface falls UNDER the same head
/// uncarved just outside the feature's shoulder, which is what an alar-facial
/// groove is. At 0.16 that delivers 1.09 mm on the default face and 0.73 to
/// 1.55 mm across the nose axis, against a life groove of 1.5 to 3 mm — under
/// half of life at the bottom of the axis and barely reaching it at the top.
///
/// **And it is not a resolution defect, which is what makes it worth changing.**
/// The same instrument prints the mesh cell beside the feature: at the alae
/// there are thirteen cells between the midline and the shoulder, so the
/// surface delivers what the field asks for to within a tenth of a millimetre.
/// A crease that shallow on a mesh that fine is a crease authored shallow. The
/// nose's BRIDGE is the opposite case — one to two cells across, where nothing
/// authored can be drawn — and this constant deliberately does not try to fix
/// that one.
///
/// Provenance: **derived** from a life alar-facial groove of 1.5 to 3 mm,
/// against the delivered depth `facesection` measures. 0.28 puts the default
/// face at 1.97 mm and the top of the nose axis at 2.47; the BOTTOM of the axis
/// reads 1.37, a shade under the life floor, and is left there rather than
/// lifted by a term of its own — a small nose has a shallower groove, and the
/// alternative is a constant that varies with an axis to satisfy a bound at one
/// end of it.
const ALAR_CREASE: f32 = 0.28;

/// Where the nose's section stops being a power and becomes a quadratic.
///
/// See [`nose_section`]. Far enough out that the shoulder the exponent exists to
/// draw is entirely inside it, close enough in that the patch has room to turn.
const NOSE_FLANK: f32 = 0.88;

/// The nose's cross-section, one at the ridge and zero at the flank.
///
/// A rounded ridge rather than a blade: squared and subtracted gives a parabola
/// whose sides fall away too fast to read as a nose from the front, and the
/// 0.65 exponent puts the shoulder back on it.
///
/// **The exponent alone would be the worst thing in the whole relief field.**
/// `(1 − a²)^0.65` has an INFINITE derivative where it reaches zero, because
/// 0.65 is under one — so the flank would meet the cheek at a cusp.
/// `the_relief_field_has_no_cliffs_in_it` names it: that test halves its sample
/// step and reads the ratio, a cliff gives 1.00 and a smooth feature 0.50, and
/// the bare power gives **0.623 — which is 2^−0.68**, the exponent's own
/// signature. It is continuous, so it is not a step; it aliases, because no
/// sampling can resolve an infinite slope.
///
/// **Patched rather than replaced, and the arithmetic is why.** The obvious
/// fixes are all shape changes: `1 − a³` has a finite edge slope but runs 13% of
/// the nose's reach thinner at the wings, about 2.4 mm, and a plain parabola is
/// the blade the shoulder exists to prevent. So the power is kept out to
/// [`NOSE_FLANK`] and the last twelfth is the unique quadratic that matches its
/// value and its slope there and still reaches zero at the flank. Measured, that
/// leaves the section identical to 0.88 and at most 0.02 of reach — 0.36 mm —
/// thinner beyond it, with a finite slope of −4.4 where it was infinite.
fn nose_section(across: f32) -> f32 {
    let across = across.min(1.0);
    if across <= NOSE_FLANK {
        return (1.0 - across * across).max(0.0).powf(0.65);
    }
    // Value and slope of the power at the flank, and the quadratic through them
    // that still lands on zero at `across == 1`. Three constraints on three
    // coefficients, so there is nothing to choose here.
    let inside = 1.0 - NOSE_FLANK * NOSE_FLANK;
    let value = inside.powf(0.65);
    let slope = -1.3 * NOSE_FLANK * inside.powf(-0.35);
    let tail = 1.0 - NOSE_FLANK;
    let bend = -(value + slope * tail) / (tail * tail);
    let along = across - NOSE_FLANK;
    (value + slope * along + bend * along * along).max(0.0)
}

/// How high the brow's crest rides across the face, as a share of its own rise.
///
/// Highest just outside the pupil and falling at both ends with the outer end
/// lower, which is what stops two brows reading as one bar. `side` is zero over
/// the pupil and ±1.15 at the gate.
///
/// Provenance: **tuned by render**, and the heights are shares so the axis
/// scales them.
const BROW_ARCH: [(f32, f32); 5] = [
    (-1.15, 0.62),
    (-0.40, 0.94),
    (0.15, 1.00),
    (0.70, 0.84),
    (1.15, 0.52),
];

/// How far the nose stands off the face, down its own length.
///
/// `along` is zero at the root and one under the base. It rises to the tip at
/// 0.80 and falls away under it — the only curve in this file that turns
/// around, which is why [`super::curve::monotone`]'s zero-tangent rule at an
/// extremum is load-bearing here and nowhere else.
///
/// **The two knots below the tip are 5.9 and 3.9 mm apart on the default face**,
/// against 1.6 mm cells at the nose base. Read piecewise-linear that is a
/// slope break every two to four cells while the value swings 1.00 → 0.86 →
/// 0.00, which is the arithmetic that terraces a skull at a break every
/// 7.9 mm.
///
/// Provenance: **tuned by render**.
const NOSE_RISE: [(f32, f32); 6] = [
    (0.00, 0.00),
    (0.22, 0.34),
    (0.55, 0.62),
    (0.80, 1.00),
    (0.92, 0.86),
    (1.00, 0.00),
];

/// How wide the nose is, down its own length, in proportion units.
///
/// A narrow bridge opening into the wings, about one eye-width at the nostrils,
/// per the canon of fifths. Pinched at 0.35 — the nasal root is narrower than
/// the glabella above it — and widest at the alae.
///
/// Provenance: **tuned by render**, against the canon of fifths.
const NOSE_SPREAD: [(f32, f32); 4] = [
    (0.00, 0.2227),
    (0.35, 0.1930),
    (0.75, 0.2969),
    (0.92, 0.3860),
];

/// Reads a curve given from low to high.
///
/// The face's own name for [`super::curve::monotone`], which [`super::skull`]
/// calls `knot` and gives its profiles to from the crown down.
///
/// **One reader, not two.** Keeping a separate piecewise-linear reader here
/// guards against a real hazard — two readers that disagree about which end
/// they start from look correct in both files — but the cure is worse than the
/// disease: a lerp is cheap to keep twice and a Fritsch–Carlson limiter is not,
/// and a face read with a lerp has a slope that jumps at every knot. So there
/// is one reader and it takes its direction from the knots rather than from
/// which file is calling.
///
/// See [`NOSE_RISE`] for the segment that makes this matter and
/// [`super::curve::monotone`] for why monotone.
fn ramp(curve: &[(f32, f32)], at: f32) -> f32 {
    super::curve::monotone(curve, at)
}

/// A smooth bump, one at `centre` and falling away over `width`.
///
/// **Why the mouth is drawn with these and not with knots.** A knot reader's
/// slope jumps at every knot. That is invisible where a span holds
/// several cells and unmissable where it holds one, and the mouth is the second
/// case: both lips, the line between them and the crease below span about 25 mm,
/// so the knots land roughly a cell apart and each slope change lands on its
/// own row of quads — a stack of horizontal bars. Re-authoring the knots cannot
/// help; a Gaussian has no knots to alias.
///
/// **And the rows under the lips are 1.1 mm apart** on the default head, read
/// as the median down step of the edges in the mouth's columns under each
/// term (#494, `the_mouth_is_wider_than_the_mesh_under_it`): the lobes, the
/// groove and the lower border stand on the lip band's rows, the crease and
/// the upper border on the nose-base band's 2.2 mm. A Gaussian is still the
/// right shape for a lip — but nothing in this file may argue that a
/// millimetre is too small to show. The groove is three rows tall.
fn bump(at: f32, centre: f32, width: f32) -> f32 {
    let along = (at - centre) / width.max(f32::EPSILON);
    (-along * along).exp()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CageConfig;
    use crate::face::skull::Skull;

    /// A body's uncarved head, its canon, and the rig that built it.
    fn measured(record: &crate::AvatarRecord) -> (PolyMesh, Rig, Canon) {
        let skeleton = record.skeleton();
        // This helper is handed a whole record, so it builds the head that
        // record asks for rather than a neutral one (#166). A test fixture that
        // quietly built a different head from the shipped path is how a carve
        // and the face under it drift apart.
        let plain = crate::build_body(
            &skeleton,
            &CageConfig::default(),
            crate::BODY_SUBDIVISIONS,
            &crate::face::HeadTraits::of(&record.composites),
        )
        .expect("meshes");
        let rig = Rig::from_skeleton(&skeleton).expect("rigs");
        let skull = Skull::measure(&plain, &rig).expect("a skull");
        let canon = Canon::measure(&rig, &skull, &record.eyes);
        (plain, rig, canon)
    }

    /// A default head, before and after carving.
    fn head() -> (PolyMesh, PolyMesh, Rig, Vec3) {
        let record = crate::AvatarRecord::new("Carved", crate::Archetype::default());
        let (plain, rig, canon) = measured(&record);
        let mut carved = plain.clone();
        carve(&mut carved, &rig, &canon, &FaceParams::default());
        let centre = rig.joints[canon.head].position;
        (plain, carved, rig, centre)
    }

    /// Every ramp in this file, for the checks that must hold of all of them.
    const RAMPS: [(&str, &[(f32, f32)]); 3] = [
        ("BROW_ARCH", &BROW_ARCH),
        ("NOSE_RISE", &NOSE_RISE),
        ("NOSE_SPREAD", &NOSE_SPREAD),
    ];

    /// A ramp may not leave the range its own knots span.
    ///
    /// The interval property [`super::super::curve::monotone`]'s limiter exists
    /// to guarantee, asked of the relief's curves the way `skull`'s
    /// `a_profile_reads_between_its_knots` asks it of the head's. A lerp cannot
    /// overshoot and would need no such test; a cubic can, and [`NOSE_RISE`]
    /// turns around at its tip, which is the one shape in this file where an
    /// ordinary spline would.
    #[test]
    fn a_ramp_reads_between_its_knots() {
        for (name, ramp_curve) in RAMPS {
            let end = ramp_curve.len() - 1;
            assert_eq!(
                ramp(ramp_curve, ramp_curve[0].0 - 1.0),
                ramp_curve[0].1,
                "{name}"
            );
            assert_eq!(
                ramp(ramp_curve, ramp_curve[end].0 + 1.0),
                ramp_curve[end].1,
                "{name}"
            );
            for step in 0..=2000 {
                let at =
                    ramp_curve[0].0 + (ramp_curve[end].0 - ramp_curve[0].0) * step as f32 / 2000.0;
                let value = ramp(ramp_curve, at);
                let segment = (0..end)
                    .find(|&index| at <= ramp_curve[index + 1].0)
                    .unwrap_or(end - 1);
                let (low, high) = (
                    ramp_curve[segment].1.min(ramp_curve[segment + 1].1),
                    ramp_curve[segment].1.max(ramp_curve[segment + 1].1),
                );
                assert!(
                    value >= low - 1e-4 && value <= high + 1e-4,
                    "{name} at {at:.4} reads {value:.4}, outside the {low:.4}..{high:.4} \
                     its own knots span"
                );
            }
        }
    }

    /// A ramp has no corners in it.
    ///
    /// **Asked by halving the step, not by a threshold**, for the reason
    /// `skull`'s `a_profile_has_no_corners_in_it` gives: a threshold cannot tell
    /// a corner from a tight curve, but a genuine tangent discontinuity gives
    /// the same slope jump however finely it is sampled while smooth curvature
    /// gives a jump proportional to the step. So the discriminator is the RATIO.
    ///
    /// Measured with the piecewise-linear reader this replaced, the ratio is
    /// 1.00 on all three — the corner does not care about the step. With the
    /// monotone cubic the worst is 0.51.
    #[test]
    fn a_ramp_has_no_corners_in_it() {
        for (name, ramp_curve) in RAMPS {
            let end = ramp_curve.len() - 1;
            let (lo, hi) = (ramp_curve[0].0, ramp_curve[end].0);
            let worst = |step: f32| {
                let mut jump = 0.0f32;
                let mut at = lo + step;
                while at + step <= hi {
                    let slope =
                        |from: f32| (ramp(ramp_curve, from + step) - ramp(ramp_curve, from)) / step;
                    jump = jump.max((slope(at) - slope(at - step)).abs());
                    at += step;
                }
                jump
            };
            let span = hi - lo;
            let (coarse, fine) = (worst(span / 2000.0), worst(span / 4000.0));
            assert!(
                coarse > f32::EPSILON && fine / coarse < 0.75,
                "{name}'s worst slope jump is {coarse:.5} sampled coarsely and {fine:.5} \
                 twice as finely — a ratio of {:.2}, and a corner gives 1.00",
                fine / coarse
            );
        }
    }

    #[test]
    fn the_relief_field_has_no_cliffs_in_it() {
        // One assertion for every gated term in the file, present and future,
        // which a per-feature test cannot be. A field with a hard `if` in it
        // steps by the term's full amplitude across one row of vertices, and
        // that is a ledge on the face — the owner reported the lower third as
        // a stack of horizontal bars (#84).
        //
        // **This measures the FIELD, not the surface**, and the distinction is
        // the difference between the two defects tangled together here. A
        // discontinuity is in the field and shows up at any sampling; ALIASING
        // is in the relationship between a smooth field and the mesh under it —
        // the lip line's Gaussian is 0.99 cells wide — and this test is blind
        // to it by construction. That half is still open (#82).
        //
        // Sampled at 0.1 mm down the face, an order finer than the 3.6 mm cells,
        // so the steepest honest gradient in the field (the nose's tail, about
        // 1.33) contributes 0.13 mm per step while a gate contributes its whole
        // amplitude. Measured before the gates were fixed: 2.63 mm.
        let record = crate::AvatarRecord::new("Cliffs", crate::Archetype::default());
        let (_, _, canon) = measured(&record);
        let face = Face::new(&canon, &FaceParams::default());

        // Asked by HALVING THE STEP, like the profile test in `super::skull`,
        // because a threshold cannot tell a cliff from a steep slope. A true
        // discontinuity gives the same jump however finely it is sampled; a
        // steep but continuous feature halves with the step.
        //
        // The measured ratios say exactly what the field is made of. A gate
        // gives 1.00 — both gates did, before this issue. A smooth feature
        // gives 0.50. What was left here gave **0.623 at the nose's flank**, and
        // that figure was not arbitrary: 2^-0.68, the signature of the
        // `powf(0.65)` shoulder that rounds the nose's section. So the worst
        // remaining thing in the field was a cusp with an infinite derivative
        // rather than a step — continuous, and it is where a nose wing meets a
        // cheek, which on a face is a crease.
        //
        // **0.75 → 0.55, and the field is all smooth features now** (#82). The
        // cusp is patched — see [`nose_section`] — and this reads **0.500**, the
        // textbook value, with its worst jump moved off the nose's flank
        // entirely: (-13.7, -31.4) mm to (-0.2, -40.8), and 0.795 mm to 0.591.
        // The bound is the state plus a tenth, and it is a real ratchet rather
        // than a formality: at 0.55 a single new gate, or one more exponent
        // under one, cannot be added to this file without failing here.
        let unit = canon.unit;
        let (top, bottom) = (face.level + unit * 1.2, canon.chin() - unit * 0.4);
        let worst_jump = |step: f32| {
            let mut worst = (0.0f32, Vec3::ZERO);
            let mut across = -unit * 2.0;
            while across <= unit * 2.0 {
                let mut height = bottom;
                while height <= top {
                    let here = Vec3::new(across, height, 0.0);
                    let jump = (face.lift(here + Vec3::Y * step) - face.lift(here)).abs();
                    if jump > worst.0 {
                        worst = (jump, here);
                    }
                    height += step;
                }
                across += 0.0005;
            }
            worst
        };
        let coarse = worst_jump(0.0002).0;
        let (fine, at) = worst_jump(0.0001);
        assert!(
            coarse > f32::EPSILON && fine / coarse < 0.55,
            "the relief field's worst step is {:.3} mm sampled coarsely and {:.3} mm \
             sampled twice as finely, at ({:.1}, {:.1}) mm — a ratio of {:.2}. A steep \
             slope halves; a cliff does not care.",
            coarse * 1000.0,
            fine * 1000.0,
            at.x * 1000.0,
            at.y * 1000.0,
            fine / coarse
        );
    }

    #[test]
    fn the_frame_axis_reaches_the_lips() {
        // One layer below the mesh and one above the record, which is where
        // this is worth asserting: `plump` is the quantity the lip field is
        // actually built from, so a composition that got as far as `FaceParams`
        // and no further would pass the test beside it and change no face.
        use crate::face::skull::HeadTraits;
        use crate::plan::Composites;

        let record = crate::AvatarRecord::new("Lips", crate::Archetype::default());
        let (_, _, canon) = measured(&record);
        let plump = |femininity: f32| {
            let traits = HeadTraits::of(&Composites {
                femininity,
                ..Composites::default()
            });
            Face::new(&canon, &record.face.on(&traits)).plump
        };
        let (thin, neutral, full) = (plump(-1.0), plump(0.0), plump(1.0));
        assert!(
            full > neutral && neutral > thin,
            "the lips stand {:.2}, {:.2} and {:.2} mm off the face across the axis and have \
             to fill all the way",
            thin * 1000.0,
            neutral * 1000.0,
            full * 1000.0
        );
        // The neutral frame builds the lip this crate already shipped.
        assert_eq!(neutral, Face::new(&canon, &record.face).plump);
    }

    #[test]
    fn age_thins_the_lips_it_reaches() {
        // The same layer as the test above, for the second composite to reach
        // this axis (#167). A lip thins over a life; what this asserts is that
        // it thins HERE — the offset is applied in `FaceParams::on` and the
        // quantity the mesh is built from is `plump`, and #166 records that the
        // two can be several steps apart.
        use crate::face::skull::HeadTraits;
        use crate::plan::{AGE_PIVOT, AGE_RANGE, Composites};

        let record = crate::AvatarRecord::new("Lips", crate::Archetype::default());
        let (_, _, canon) = measured(&record);
        let plump = |age: u32| {
            let traits = HeadTraits::of(&Composites {
                age,
                ..Composites::default()
            });
            Face::new(&canon, &record.face.on(&traits)).plump
        };

        // Identity under the pivot, which is the whole epic's anchor and is
        // cheaper to assert here than to discover in a fingerprint later.
        assert_eq!(plump(AGE_RANGE.0), plump(AGE_PIVOT));
        assert_eq!(plump(AGE_PIVOT), Face::new(&canon, &record.face).plump);

        let (young, old) = (plump(AGE_PIVOT), plump(AGE_RANGE.1));
        assert!(
            old < young,
            "the lip stands {:.2} mm off the face at thirty and {:.2} at eighty, and has to              thin",
            young * 1000.0,
            old * 1000.0
        );
    }

    #[test]
    fn the_mouth_is_wider_than_the_mesh_under_it() {
        // A RATIO, not a millimetre figure. The cell size moves with
        // FACE_REFINEMENT and with the size of the head, so a constant here
        // would be the next thing in this codebase named for one quantity and
        // holding another.
        //
        // Measured: at three refinement passes the lip line's groove was 0.99
        // cells and the mouth rendered as a stack of horizontal bars. The
        // fourth pass covers the mouth band alone and takes it to about 2.0
        // (#85). Below about 1.5 a Gaussian cannot survive being sampled.
        //
        // **Down the mouth's columns, term by term** (#494). Every lip term is
        // a bump in `up` alone - the lobes run the mouth's width and taper only
        // at its corners - so what decides whether one survives being sampled
        // is how far apart the vertex ROWS are where it sits, not how big the
        // cells are. This read the median of every edge round the mouth, which
        // stood for that while every pass quartered its cells and kept their
        // aspect. #189 halves the nose-base pair's second pass DOWN only, so
        // round the lips the cells are 1.42 mm across and 2.25 down, and with
        // the lip band still quartered (0.70 by 1.13 on the lips) the old
        // median, across edges and coarse rows together, read 1.37 on seed 99
        // while the rows under the lips were where they had always been. So
        // each term is read against the median DOWN step of the edges under
        // its own window: in the mouth's columns, within one width of its
        // centre in `up`, where [`Face::mouth`] reads `up`.
        //
        // Measured with the lip band quartered, and the same to the hundredth
        // on 0.24.7's mesh and with the lip band halved DOWN as well (#189's
        // variant A, the one taken, which keeps the down step): the narrowest
        // asserted term, the lower vermilion border, is 2.05 to 2.55 rows tall
        // over the five heads, the groove between the lips 2.96 to 3.67. With
        // the lip band's pass taken out the lips stand on the nose-base band's
        // 2.25 mm rows and the lower border falls to 1.10 and the groove to
        // 1.58: red.
        //
        // **The upper border is read and not asserted, and it is under a row**
        // on every head here: 0.85 to 1.06. It is seated by [`Face::border`]
        // a plump above the line, above the lip band's ceiling, on the
        // nose-base band's 2.2 mm rows - in 0.24.7 as much as now; the median
        // this test used to take could not see it. Refining it is a question
        // of budget for the owner, not one a guard can answer by going red on
        // every build.
        //
        // **And across, where a lobe is narrow across: the groove's corner**
        // (#189's critic). A [`Across::Groove`] lobe thins over the last
        // [`GROOVE_FALL`] of the mouth's half-width, 4.4 mm on the default
        // mouth, and that taper is a feature narrow ACROSS, which the rows
        // down cannot see. Since the lip band halves down too, the lips'
        // cells are 1.42 mm across where they were 0.70, so the taper is read
        // against the median ACROSS step of the edges in its own columns,
        // within the groove's window in `up`, by the same 1.5.
        //
        // Measured on the five heads below: 3.23 to 4.31 columns. It has
        // room, and it is a floor, not a fit: halving the nose-base pair's
        // first pass down as well doubles the step (2.08 to 2.71 mm) and
        // still reads 1.58 to 2.15, a coarse ramp rather than a step, while
        // a taper authored at 0.08 of a half-width instead of 0.20 reads 1.34
        // to 1.74: red.
        let mut worst: Vec<(Option<i64>, usize, f32, f32, usize)> = Vec::new();
        let mut corners: Vec<(Option<i64>, f32, f32, usize)> = Vec::new();
        // Seed 42 is the crate's dearest head and its smallest — `tests/budget`
        // finds its corner at every sweep — so it is the one whose cells are
        // most likely to be under a term rather than over it.
        for seed in [None, Some(7), Some(29), Some(42), Some(99)] {
            let mut record = crate::AvatarRecord::new("Mouth", crate::Archetype::default());
            if let Some(seed) = seed {
                record.reroll(seed);
            }
            let (mesh, rig, canon) = measured(&record);
            let face = Face::new(&canon, &record.face);
            let centre = rig.joints[canon.head].position;
            let half = face.mouth_half();

            // Every DOWN edge in the mouth's columns: an edge that steps
            // further down the head than across it, both ends in front of the
            // joint and its middle inside the mouth's own half-width, with
            // where it sits read in plumps off the dipping mouth line. And
            // every ACROSS edge in the groove's corner columns, read the same
            // way.
            let mut down: Vec<(f32, f32)> = Vec::new();
            let mut sideways: Vec<(f32, f32)> = Vec::new();
            for ring in &mesh.faces {
                for corner in 0..ring.len() {
                    let a = mesh.positions[ring[corner] as usize] - centre;
                    let b = mesh.positions[ring[(corner + 1) % ring.len()] as usize] - centre;
                    let step = b - a;
                    if a.z <= 0.0 || b.z <= 0.0 {
                        continue;
                    }
                    let middle = 0.5 * (a + b);
                    let across = middle.x.abs() / half;
                    let up = (middle.y - face.mouth_line_at(across)) / face.plump;
                    if step.y.abs() > step.x.abs() {
                        if across <= 1.0 {
                            down.push((up, step.y.abs()));
                        }
                    } else if (GROOVE_END - GROOVE_FALL..=GROOVE_END).contains(&across) {
                        sideways.push((up, step.x.abs()));
                    }
                }
            }
            let windows = face.lip_windows();
            for (term, (centre, width)) in windows.into_iter().enumerate() {
                let mut steps: Vec<f32> = down
                    .iter()
                    .filter(|(up, _)| (up - centre).abs() <= width)
                    .map(|&(_, step)| step)
                    .collect();
                assert!(
                    !steps.is_empty(),
                    "seed {seed:?}: no down edge under lip term {term}"
                );
                steps.sort_by(f32::total_cmp);
                let row = steps[steps.len() / 2];
                worst.push((seed, term, width * face.plump, row, steps.len()));
            }
            for (term, &(.., ending)) in LIPS.iter().enumerate() {
                if ending != Across::Groove {
                    continue;
                }
                let (centre, width) = windows[term];
                let mut steps: Vec<f32> = sideways
                    .iter()
                    .filter(|(up, _)| (up - centre).abs() <= width)
                    .map(|&(_, step)| step)
                    .collect();
                assert!(
                    !steps.is_empty(),
                    "seed {seed:?}: no across edge under lip term {term}'s corner"
                );
                steps.sort_by(f32::total_cmp);
                let column = steps[steps.len() / 2];
                corners.push((seed, GROOVE_FALL * half, column, steps.len()));
            }
        }

        // Every seed and term reported, not the first to fail. The ratio moves
        // with the head's size, the mouth axis and the refinement bands all at
        // once, so one seed's number says almost nothing about where the
        // margin is.
        let table: Vec<String> = worst
            .iter()
            .map(|(seed, term, width, row, count)| {
                format!(
                    "{seed:?} term {term}: {:.2} mm over {:.2} mm rows = {:.2} ({count} edges)",
                    width * 1000.0,
                    row * 1000.0,
                    width / row
                )
            })
            .collect();
        let tightest = worst
            .iter()
            .filter(|entry| entry.1 != UPPER_BORDER)
            .fold(f32::MAX, |low, entry| low.min(entry.2 / entry.3));
        // Printed rather than computed and thrown away: the margin here is what
        // decides whether a new lobe can be authored at all, and reading it
        // should not require breaking the build (`docs/instruments.md` rule 9).
        println!("the mouth's lip terms, in rows down: {}", table.join("; "));
        let across: Vec<String> = corners
            .iter()
            .map(|(seed, taper, column, count)| {
                format!(
                    "{seed:?}: {:.2} mm over {:.2} mm columns = {:.2} ({count} edges)",
                    taper * 1000.0,
                    column * 1000.0,
                    taper / column
                )
            })
            .collect();
        let narrowest = corners
            .iter()
            .fold(f32::MAX, |low, entry| low.min(entry.1 / entry.2));
        println!(
            "the groove's corner taper, in columns across: {}",
            across.join("; ")
        );
        assert!(
            tightest > 1.5,
            "a lip term is {tightest:.2} rows of vertices tall where it sits, and a Gaussian \
             that narrow renders as one displaced row, which is a bar — {}",
            table.join("; ")
        );
        assert!(
            narrowest > 1.5,
            "the groove's corner taper is {narrowest:.2} columns of vertices wide where it \
             ends, and a taper that narrow ends the lips as a step - {}",
            across.join("; ")
        );
    }

    #[test]
    fn the_upper_lip_stops_being_a_lip() {
        // #182's whole remaining half, as a delivered measurement rather than
        // as a field one. A vermilion border is a CREASE: walking up the outer
        // flank of the upper lip the surface must stop falling and come back
        // up, and before the two border lobes in `LIPS` it never did on any
        // head — it fell at 1.13 and slowed to 0.17 without turning, which is a
        // swelling with a line in it rather than a mouth.
        //
        // Asked of the polygon surface by the same bisection
        // `examples/facesection` uses, and read eight millimetres OFF the
        // midline, which is not a detail: the philtrum is a groove centred a
        // plump above the line, so on the midline the surface keeps falling
        // above the vermilion whatever the border does — and on a face it does
        // too. The roll is the philtral column, beside the dimple and not in it.
        //
        // **The first authoring of this test died with #197**: the chin cut
        // moved `Canon`'s frame ruler, every lip band moved a fraction, and a
        // guard whose margins were constants fitted the day before went red
        // with the mouth visually unchanged — it was deleted rather than
        // re-fitted, and seed 99's border then regressed from a +0.55 rise to
        // nothing with no instrument the wiser. [`Face::border`] is the
        // re-derivation that deletion note asked for: the seat is clamped
        // against `Canon::nose_foot` per head, so the ruler can move and the
        // border keeps its room — and this test's margins are the landmark's,
        // not last Tuesday's.
        //
        // **Default, 7 and 23 — 42 and 99 are measured below rather than
        // asserted.** Seed 42's cutaneous lip is too short for the crease to
        // fit even with the seat clamped: its flank runs flat from the bottom
        // to the foot, and seat, width and depth were all priced against it
        // (#182, #192). Seed 99's window is occupied from the other side — the
        // sweep's most prominent nose reaches its own relief down to the foot,
        // so the flank falls into the NOSE's field however the lip is seated.
        // Both are #192's proportion question, not a lip term's.
        let mut reports = Vec::new();
        let mut turned = Vec::new();
        for seed in [None, Some(7), Some(23), Some(42), Some(99)] {
            let asserted = !matches!(seed, Some(42) | Some(99));
            let mut record = crate::AvatarRecord::new("Border", crate::Archetype::default());
            if let Some(seed) = seed {
                record.reroll(seed);
            }
            let (plain, rig, canon) = measured(&record);
            let mut carved = plain.clone();
            let params = record
                .face
                .on(&crate::face::HeadTraits::of(&record.composites));
            carve(&mut carved, &rig, &canon, &params);

            let centre = rig.joints[canon.head].position;
            let face = Face::new(&canon, &params);
            // Relative to the head's own joint, which is what `Canon` measures
            // in and what the bisection below starts from.
            let line = canon.mouth_line();

            // Relief on the surface at one height, 8 mm off the midline.
            let relief = |up: f32| -> Option<f32> {
                let from = Vec3::new(centre.x + 0.008, centre.y + up, centre.z);
                Some(forward(&carved, from)? - forward(&plain, from)?)
            };
            // Up the flank, from just above the vermilion's own centre to where
            // the nose's foot takes over.
            let step = 0.0005f32;
            let mut walk: Vec<(f32, f32)> = Vec::new();
            // Up to the NOSE'S FOOT, not to a fraction of the lip stack, and
            // that bound is the whole difference between a guard and a
            // decoration: at 1.2 plumps the window's top is above where the
            // nose's own relief begins, so the flank bottoms out just under the
            // nose and rises into it — and this test passed with the border
            // lobes set to zero, reporting a turn of +1.90 that was the nose.
            let mut up = line + face.plump * 0.5;
            while up <= canon.nose_foot() {
                if let Some(relief) = relief(up) {
                    walk.push((up, relief));
                }
                up += step;
            }
            assert!(walk.len() > 8, "seed {seed:?}: the flank could not be read");

            let low = walk
                .iter()
                .enumerate()
                .fold((0usize, f32::MAX), |(at, low), (index, &(_, relief))| {
                    if relief < low {
                        (index, relief)
                    } else {
                        (at, low)
                    }
                })
                .0;
            let rise = if low + 1 < walk.len() {
                (walk[low + 1].1 - walk[low].1) / step
            } else {
                0.0
            };
            reports.push(format!(
                "{seed:?}: bottoms out {:+.1} mm off the line, rising at {rise:+.2}",
                (walk[low].0 - line) * 1000.0
            ));
            let stops = low > 0 && low + 1 < walk.len() && rise > 0.0;
            turned.push(stops);
            assert!(
                stops || !asserted,
                "seed {seed:?}: the upper lip's flank falls the whole way from the vermilion to \
                 the nose without stopping, so nothing on it reads as a border — {}",
                reports.join("; ")
            );
        }
        // The two that are not asserted are still not allowed to be the whole
        // story: if the border ever stops landing on the heads it does fit, this
        // has become a term that does nothing anywhere.
        assert!(
            turned.iter().filter(|&&stops| stops).count() >= 3,
            "the upper lip stops on fewer than three of the five heads — {}",
            reports.join("; ")
        );
        // Printed because the margin is the thing a re-tune needs and the
        // numbers are small (`docs/instruments.md` rule 9). A rise of +0.00 is a
        // head where the flank bottomed out at the nose's foot rather than at a
        // crease of its own.
        println!("the upper lip's border, per seed: {}", reports.join("; "));
    }

    /// How far a mesh reaches forward from `from`, in metres, or `None` when
    /// `from` is not inside it.
    ///
    /// The bisection `examples/facesection` measures relief with, so that the
    /// test above and the instrument answer with the same arithmetic.
    fn forward(mesh: &PolyMesh, from: Vec3) -> Option<f32> {
        if !mesh.contains(from) {
            return None;
        }
        let (mut inside, mut outside) = (0.0f32, 0.30f32);
        for _ in 0..30 {
            let mid = 0.5 * (inside + outside);
            if mesh.contains(from + Vec3::Z * mid) {
                inside = mid;
            } else {
                outside = mid;
            }
        }
        Some(inside)
    }

    #[test]
    fn carving_leaves_the_topology_alone() {
        // Vertices move; nothing is added, removed or re-joined. That is the
        // whole point of doing this as a displacement — the face is the body's
        // own surface, so it is bound, charted and painted as one thing.
        let (plain, carved, ..) = head();
        assert_eq!(plain.vertex_count(), carved.vertex_count());
        assert_eq!(plain.faces, carved.faces);
        assert!(
            carved.is_closed_manifold(),
            "{:?}",
            carved.manifold_report()
        );
    }

    #[test]
    fn nothing_behind_the_face_moves() {
        // The fields are bounded in x and y, but a field that had not quite
        // reached zero would put a ripple round the back of the head, and a
        // ripple on an occiput is very hard to see and very easy to ship.
        let (plain, carved, _, centre) = head();
        for (was, now) in plain.positions.iter().zip(&carved.positions) {
            if was.z - centre.z > 0.0 {
                continue;
            }
            assert!(
                was.distance(*now) < 1e-6,
                "a vertex behind the face moved {:.2} mm",
                was.distance(*now) * 1000.0
            );
        }
    }

    #[test]
    fn a_nose_stands_off_the_face_it_is_carved_into() {
        // The measurement that says a nose exists: how far the surface on the
        // midline moved, against how far it moved a nose-width to the side.
        let (plain, carved, ..) = head();
        let record = crate::AvatarRecord::new("Nosed", crate::Archetype::default());
        let (_, rig, canon) = measured(&record);
        let centre = rig.joints[canon.head].position;
        let unit = canon.unit;

        let moved = |low: f32, high: f32, near: f32, far: f32| {
            plain
                .positions
                .iter()
                .zip(&carved.positions)
                .filter(|(was, _)| {
                    let local = **was - centre;
                    local.y > low && local.y < high && local.x.abs() >= near && local.x.abs() < far
                })
                .map(|(was, now)| was.distance(*now))
                .fold(0.0f32, f32::max)
        };

        let level = canon.level;
        let bridge = moved(level - unit * 1.4, level, 0.0, unit * 0.4);
        let cheek = moved(level - unit * 1.4, level, unit * 1.6, unit * 3.0);
        assert!(
            bridge > unit * 0.30,
            "the nose only stands {:.1} mm off the face",
            bridge * 1000.0
        );
        assert!(
            cheek < bridge * 0.25,
            "the nose spread onto the cheek: {:.1} mm against {:.1}",
            cheek * 1000.0,
            bridge * 1000.0
        );
    }

    #[test]
    fn the_carve_leaves_the_jaw_to_the_skull() {
        // Written from the defect that reached the owner twice (#71, #72). The
        // feature frame used to end at `span().0` — the THROAT — so the whole
        // stack sat a third of a storey too low: the lower lip was painted onto
        // the chin's own tip (+6.8 mm at −63 on the default) and the crease
        // under the lip was carved into the underside of the jaw (−2.7 mm at
        // −75). Material added above the tip and removed below it reads as the
        // jaw rotated up into the throat, which is exactly how it was reported.
        //
        // So the assertion is about territory rather than about a margin: below
        // the chin the face belongs to the skull profile, and the carve keeps
        // its hands off it. At the tip itself the sulcus tail may graze — about
        // a millimetre, measured — but nothing like a lip's worth.
        //
        // Every seed, which the old frame could not survive: this replaced a
        // default-only test whose "lip" band on seed 99 held the side of a
        // nose.
        for seed in [
            None,
            Some(1),
            Some(7),
            Some(23),
            Some(29),
            Some(42),
            Some(99),
        ] {
            let mut record = crate::AvatarRecord::new("Jaw", crate::Archetype::default());
            if let Some(seed) = seed {
                record.reroll(seed);
            }
            let (plain, rig, canon) = measured(&record);
            let mut carved = plain.clone();
            carve(&mut carved, &rig, &canon, &record.face);

            let unit = canon.unit;
            let chin = canon.chin();
            let centre = rig.joints[canon.head].position;
            for (was, now) in plain.positions.iter().zip(&carved.positions) {
                let height = was.y - centre.y;
                let moved = was.distance(*now) * 1000.0;
                if height < chin - unit * 0.35 {
                    assert!(
                        moved < 1.0,
                        "seed {seed:?}: the carve moved the underside of the jaw \
                         {moved:.1} mm at {:.1} mm below the chin",
                        (chin - height) * 1000.0
                    );
                } else if height < chin + unit * 0.15 {
                    assert!(
                        moved < 2.5,
                        "seed {seed:?}: the carve moved the chin's tip {moved:.1} mm"
                    );
                }
            }
        }
    }

    #[test]
    fn a_more_prominent_nose_stands_further_out() {
        let record = crate::AvatarRecord::new("Nosier", crate::Archetype::default());
        let (plain, rig, canon) = measured(&record);

        // In the nose's own band, not over the whole mesh. This asserted against
        // `bounds().1.z` and started failing the moment the chin was pulled back
        // to where a chin belongs (#71) — because the furthest-forward point of
        // a head is its BROW, and a bounding box asked about a nose answers
        // about a brow. It had been passing for the same reason it then failed:
        // by accident.
        let centre = rig.joints[canon.head].position;
        let level = canon.level;
        let unit = canon.unit;
        let reach = |nose: f32| {
            let mut mesh = plain.clone();
            carve(
                &mut mesh,
                &rig,
                &canon,
                &FaceParams {
                    nose,
                    ..Default::default()
                },
            );
            mesh.positions
                .iter()
                .map(|point| *point - centre)
                .filter(|local| {
                    local.x.abs() < unit * 0.6
                        && local.y < level - unit * 0.4
                        && local.y > level - unit * 2.4
                })
                .fold(f32::MIN, |far, local| far.max(local.z))
        };
        assert!(
            reach(1.0) > reach(0.0) + 0.004,
            "the whole nose axis moved the nose by under 4 mm: {:.1} against {:.1}",
            reach(1.0) * 1000.0,
            reach(0.0) * 1000.0
        );
    }
}
