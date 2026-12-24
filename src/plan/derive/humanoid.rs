//! Every dimension of a person's skeleton.
//!
//! What a person looks like is not decided here: their body is the measured figure
//! (`crate::human`), and its joints replace these positions on the rig. What the rig
//! keeps of this skeleton is its tree, its zones and markers, and each joint's radius
//! and section.
//!
//! The positions are still ones a body could be meshed round, because the skeleton is
//! public ([`crate::BodyPlan::skeleton`]) and [`crate::build_cage`] takes it: where a
//! comment names a wall, it is a bone too short for the sockets the mesher has to open
//! on it (#409).

use glam::{Vec2, Vec3};

use crate::plan::{Composites, DEFAULT_BODY_FAT, HumanoidParams};

/// Cross-sections of the torso, as `(lateral, fore-and-aft)` multiples of the node's
/// radius: a torso is a flattened box, broad across the shoulders and shallow front to
/// back.
const PELVIS_SECTION: Vec2 = Vec2::new(1.0, 0.80);
/// See [`PELVIS_SECTION`]. The waist is the shallowest part of the trunk.
const WAIST_SECTION: Vec2 = Vec2::new(1.0, 0.76);
/// See [`PELVIS_SECTION`]. A ribcage is about three-quarters as deep as it is wide.
const CHEST_SECTION: Vec2 = Vec2::new(1.0, 0.74);
/// See [`PELVIS_SECTION`]. The one section deeper than it is wide: the clavicles beside
/// it carry the breadth.
const GIRDLE_SECTION: Vec2 = Vec2::new(0.75, 1.10);
/// How far the girdle's clavicle socket has slid toward the clavicle node by the time
/// its ring clears the joint, as a fraction of that bone.
const CLAVICLE_RING_BLEND: f32 = 0.62;
/// [`CageConfig::max_socket_fraction`](crate::CageConfig::max_socket_fraction),
/// mirrored so the plan can floor a bone against what the mesher lets a socket spend of
/// it.
const MAX_SOCKET_FRACTION: f32 = 0.82;
/// [`CageConfig::socket_margin`](crate::CageConfig::socket_margin), mirrored for the
/// same reason: a socket clears its siblings' rings by this share of its own ring's
/// largest half-extent.
const SOCKET_MARGIN: f32 = 0.06;
/// [`CageConfig::socket_distance`](crate::CageConfig::socket_distance), mirrored for
/// the same reason: a socket is first placed this many of its joint's radii out.
const SOCKET_DISTANCE: f32 = 0.9;
/// See [`PELVIS_SECTION`]. A neck is very nearly round.
const NECK_SECTION: Vec2 = Vec2::new(1.0, 0.94);

/// How far astern of its own joint the neck's section is swept, in neck radii.
const NECK_LOBE: f32 = 0.00;

/// How far behind the midline the neck node sits, in neck radii.
const NECK_BACK: f32 = 0.35;

/// How far the neck's radius follows the girdle's growth: the base radius grown by
/// [`girdle_growth`] to this power, on a body whose girdle has grown (#520).
const NECK_FOLLOW: f32 = 0.5;

/// Where the shoulders' share of the neck ([`NECK_FOLLOW`]) stops: at one and a half
/// head radii (#520).
const NECK_FOLLOW_HEAD: f32 = 1.5;

/// How much the neck grows with the body's fat: by `1 + NECK_FAT * padding`, the
/// padding being [`fat_padding`]'s (#526).
pub(crate) const NECK_FAT: f32 = 0.75;

/// Where the crown node sits above the head joint, in head radii.
const CROWN_HIGH: f32 = 0.917;

/// How wide the crown node is, in head radii.
const CROWN_WIDE: f32 = 0.825;

/// How broad the skull is for its own height, as a scale on both cross-section axes of
/// the head's nodes.
const SKULL_SLENDER: f32 = 0.897;

/// Where the jaw's hinge sits, in head radii about the head joint: `(down, forward)`.
const JAW_PIVOT: Vec2 = Vec2::new(0.45, 0.10);

/// Where the jaw bone ends: `(down as a share of the head's reach BELOW ITS JOINT,
/// forward in head radii)`.
const JAW_TIP: Vec2 = Vec2::new(0.603, 0.92);

/// The marker radii of the jaw's two nodes, in head radii: `(pivot, tip)`.
const JAW_REACH: Vec2 = Vec2::new(0.10, 0.20);

/// Where each brow's marker sits: `(out from the midline, up from the head's joint)`,
/// both in head radii, on the skull's own axis rather than its surface, so that turning
/// it slides the brow over the skull.
const BROW_JOINT: Vec2 = Vec2::new(0.30, 0.049);

/// The brow markers' radius, in head radii.
const BROW_REACH: f32 = 0.10;

/// Where each mouth-corner marker sits: `(out from the midline in head radii, down from
/// the head's joint as a share of its reach below the joint)`, on the skull's axis like
/// [`BROW_JOINT`].
const CORNER_JOINT: Vec2 = Vec2::new(0.06, 0.345);

/// The corner markers' radius, in head radii. See [`BROW_REACH`].
const CORNER_REACH: f32 = 0.10;

/// How far the `head_breadth` axis narrows or broadens the skull, as a share of its own
/// lateral half-extent at each end.
const HEAD_BREADTH_SPAN: f32 = 0.20;

/// How far the `face_length` axis stretches the head below its own joint, as a share of
/// [`Dimensions::of`]'s `HEAD_BELOW_JOINT`.
const FACE_LENGTH_SPAN: f32 = 0.17;

/// How far below horizontal a resting arm lies, in radians.
const A_POSE: f32 = 0.70;

/// Every number the biped skeleton is built from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Dimensions {
    /// Height of the pelvis node above the ground plane.
    pub pelvis_y: f32,
    /// Radius of the pelvis node.
    pub pelvis_r: f32,
    /// Cross-section of the pelvis node.
    pub pelvis_section: Vec2,
    /// Height of the waist connector.
    pub waist_y: f32,
    /// Radius of the waist connector.
    pub waist_r: f32,
    /// Cross-section of the waist connector.
    pub waist_section: Vec2,
    /// Height of the chest connector.
    pub chest_y: f32,
    /// Radius of the chest connector.
    pub chest_r: f32,
    /// Cross-section of the chest connector.
    pub chest_section: Vec2,
    /// Height of the shoulder girdle.
    pub girdle_y: f32,
    /// Radius of the shoulder girdle.
    pub girdle_r: f32,
    /// Cross-section of the shoulder girdle.
    pub girdle_section: Vec2,
    /// Where the neck's joint sits, behind the midline by [`NECK_BACK`] of the radius
    /// before the shoulders' share (#520).
    pub neck_at: Vec3,
    /// Radius of the neck node, the shoulders' share included: see [`NECK_FOLLOW`] and,
    /// on a small head, [`NECK_FOLLOW_HEAD`].
    pub neck_r: f32,
    /// Cross-section of the neck node.
    pub neck_section: Vec2,
    /// How far astern of its own joint the neck's section is swept. See [`NECK_LOBE`].
    pub neck_offset: Vec2,
    /// Height of the head's joint.
    pub head_y: f32,
    /// Radius of the head node.
    pub head_r: f32,
    /// Cross-section shared by the head and crown nodes.
    pub skull_section: Vec2,
    /// Height of the crown node.
    pub crown_y: f32,
    /// Radius of the crown node.
    pub crown_r: f32,
    /// Where the jaw's hinge marker sits.
    pub jaw_pivot_at: Vec3,
    /// Marker radius of the jaw's hinge.
    pub jaw_pivot_r: f32,
    /// Where the jaw's chin marker sits.
    pub jaw_tip_at: Vec3,
    /// Marker radius of the jaw's tip.
    pub jaw_tip_r: f32,
    /// Where the `+X` brow's marker sits; the other is its mirror.
    pub brow_at: Vec3,
    /// Marker radius of a brow.
    pub brow_r: f32,
    /// Where the `+X` mouth-corner's marker sits; the other is its mirror.
    pub corner_at: Vec3,
    /// Marker radius of a mouth corner.
    pub corner_r: f32,
    /// How far out the clavicle sits, on the `+X` side.
    pub clavicle_x: f32,
    /// Height of the clavicle.
    pub clavicle_y: f32,
    /// Radius of the clavicle node.
    pub clavicle_r: f32,
    /// Where the arm's chain begins, on the `+X` side.
    pub shoulder_at: Vec3,
    /// Radius of the shoulder node.
    pub shoulder_r: f32,
    /// Where the elbow sits, on the `+X` side.
    pub elbow_at: Vec3,
    /// Radius of the elbow node.
    pub elbow_r: f32,
    /// Where the wrist sits, on the `+X` side.
    pub wrist_at: Vec3,
    /// Radius of the wrist node.
    pub wrist_r: f32,
    /// Where the hand's stub sits, on the `+X` side.
    pub hand_at: Vec3,
    /// Radius of the hand's stub.
    pub hand_r: f32,
    /// How far out the leg's chain runs, on the `+X` side.
    pub hip_x: f32,
    /// How far out the ankle and the foot's level run sit, on the `+X` side.
    pub foot_x: f32,
    /// Height of the hip socket.
    pub hip_y: f32,
    /// Radius of the hip node.
    pub hip_r: f32,
    /// Height of the knee.
    pub knee_y: f32,
    /// How far forward of the hip-to-ankle line the knee stands.
    pub knee_z: f32,
    /// Radius of the knee node.
    pub knee_r: f32,
    /// Height of the ankle.
    pub ankle_y: f32,
    /// Radius of the ankle node.
    pub ankle_r: f32,
    /// Height of the foot's level run.
    pub foot_y: f32,
    /// Share of its asked half-depth that a node of the foot's level run delivers as
    /// surface, once subdivision has smoothed it.
    pub sole_kept: f32,
    /// The same share for the stub that closes the heel.
    pub cap_kept: f32,
    /// How far below [`Self::foot_y`] every node of the foot reaches.
    pub sole_depth: f32,
    /// How far behind the ankle the heel sits.
    pub heel_z: f32,
    /// Radius of the heel node.
    pub heel_r: f32,
    /// Height of the stub that closes the heel.
    pub cap_y: f32,
    /// How far behind the ankle that stub sits.
    pub cap_z: f32,
    /// Radius of that stub.
    pub cap_r: f32,
    /// How far ahead of the ankle the ball sits.
    pub ball_z: f32,
    /// Radius of the ball node.
    pub ball_r: f32,
    /// How far ahead of the ankle the toe sits.
    pub toe_z: f32,
    /// Radius of the toe node.
    pub toe_r: f32,
}

/// How much more body there is than neutral, and how much of it is fat.
#[derive(Clone, Copy, Debug)]
struct Girth {
    /// Lean volume per unit height, relative to the neutral body.
    lean: f32,
    /// Fat volume per unit height, relative to the neutral body.
    fat: f32,
    /// What is left of the arms' and the legs' lean budget after age has taken its
    /// share of it. One at and under [`crate::plan::AGE_PIVOT`].
    wasting: f32,
    /// How far into the changes of age this body is, straight off
    /// [`Composites::ageing`].
    ageing: f32,
    /// Where this body sits on the frame axis, which splits several exponents.
    femininity: f32,
}

impl Girth {
    /// Reads the two composites into a lean budget and a fat one.
    fn of(composites: &Composites, femininity: f32) -> Self {
        /// Volume per unit height at `mass` +1, relative to neutral.
        const MASS_SPAN: f32 = 1.49;
        let bulk = MASS_SPAN.powf(composites.mass);
        // Fat and lean are shares of one budget, so raising the fraction at a fixed
        // mass takes volume out of the lean sites and puts it in the fat ones, and a
        // body that puts on fat gets bigger.
        const SOFT: f32 = 0.08;
        let fat = composites.body_fat.clamp(0.0, 0.95);
        // What age takes out of the limbs by eighty, as a share of their lean volume:
        // sarcopenia runs at about a percent a year, a fifth to a quarter between
        // thirty and eighty.
        const WASTING_SPAN: f32 = 0.22;
        let ageing = composites.ageing();
        Self {
            lean: bulk,
            fat: bulk * (fat + SOFT) / (DEFAULT_BODY_FAT + SOFT),
            wasting: bulk * (1.0 - WASTING_SPAN * ageing),
            ageing,
            femininity,
        }
    }

    /// The factor at one site.
    fn at(&self, male: f32, female: f32, fat_share: f32) -> f32 {
        self.spent(self.lean, male, female, fat_share)
    }

    /// The factor at one site of an arm or a leg.
    fn limb(&self, male: f32, female: f32, fat_share: f32) -> f32 {
        self.spent(self.wasting, male, female, fat_share)
    }

    /// One site's factor, given which lean budget it spends.
    fn spent(&self, lean: f32, male: f32, female: f32, fat_share: f32) -> f32 {
        let power = between(self.femininity, male, female);
        lean.powf(power * (1.0 - fat_share)) * self.fat.powf(power * fat_share)
    }
}

/// The girdle's growth with the body, one on the neutral body: the lean budget to the
/// 0.55, a quarter of it fat (`ribcage` in [`Dimensions::of`], which builds the girdle,
/// the chest and so the shoulders from it).
pub(crate) fn girdle_growth(composites: &Composites) -> f32 {
    Girth::of(composites, body_femininity(composites)).at(0.55, 0.55, 0.25)
}

/// How much fat the body carries over the default's, as the neck reads it (#526): a
/// pure fat site's growth less a lean site's, both to the 0.55 the girdle grows by.
pub(crate) fn fat_padding(composites: &Composites) -> f32 {
    let girth = Girth::of(composites, body_femininity(composites));
    (girth.at(0.55, 0.55, 1.0) - girth.at(0.55, 0.55, 0.0)).max(0.0)
}

/// The frame axis as the body reads it: the record's femininity, saturated where the
/// pelvis and the shoulders stop being ones that mesh.
fn body_femininity(composites: &Composites) -> f32 {
    composites.femininity.clamp(-1.25, 2.85)
}

/// The factor that carries one quantity between the two measured references.
pub(crate) fn frame(femininity: f32, male: f32, female: f32) -> f32 {
    between(femininity, male, female) / ((male + female) * 0.5)
}

/// The value itself, rather than the factor: a plain interpolation whose ends are the
/// two references and whose middle is their midpoint.
pub(crate) fn between(femininity: f32, male: f32, female: f32) -> f32 {
    (male + female) * 0.5 + femininity * (female - male) * 0.5
}

impl Dimensions {
    /// Derives every dimension of one biped from its record's axes.
    pub(crate) fn of(params: &HumanoidParams, composites: &Composites) -> Self {
        let h = params.height;
        // The frame axis: where this body sits between the two measured references
        // (#100). Every quantity that carries it names its own pair of anchors at the
        // site; see [`frame`].
        let femininity = body_femininity(composites);
        let girth = Girth::of(composites, femininity);
        let shoulder_frame = frame(femininity, 0.0911, 0.0702);

        // The torso carries a separate shoulder girdle above the ribcage, so that the
        // ribcage can be broad while the girdle stays slim: one node carrying the
        // spine, the neck and both arms would need a neck long enough to clear them
        // all.
        let pelvis_r = h * 0.079 * girth.at(0.42, 0.49, 0.60) * frame(femininity, 0.0910, 0.1019);
        // The belly goes to the waist's depth rather than its width, which the hip
        // sockets below leave little room for.
        const VISCERAL_WIDTH: f32 = 0.06;
        const VISCERAL_DEPTH: f32 = 0.08;
        let waist_r = (h
            * 0.074
            * girth.at(0.62, 0.61, 0.45)
            * (1.0 + VISCERAL_WIDTH * girth.ageing)
            * frame(femininity, 0.0706, 0.0618))
        .min(pelvis_r * 1.05);
        // Capped at a round waist, past which depth costs the clearance the width was
        // avoiding.
        let waist_section = Vec2::new(
            WAIST_SECTION.x,
            (WAIST_SECTION.y * girth.at(0.62, 0.61, 0.75) * (1.0 + VISCERAL_DEPTH * girth.ageing))
                .min(1.0),
        );
        // The chest and the girdle take one factor and the same clamp: `clavicle_x`'s
        // floor is a weighted sum of the two, so anything that moves them apart moves
        // the shoulder onto its own floor (#100).
        let ribcage = girdle_growth(composites);
        // The girdle is bone where the ribcage is not, so it grows far less: a heavy
        // person has a thicker neck, not a longer one.
        let chest_r = h * 0.086 * ribcage * (1.0 + 0.08 * params.shoulder_width) * shoulder_frame;
        let girdle_r = h * 0.062 * ribcage * (1.0 + 0.06 * params.shoulder_width) * shoulder_frame;
        // A neck is a good deal narrower than the skull above it.
        let neck_soft = h
            * (0.040 + 0.020 * (girth.at(0.30, 0.30, 0.25) - 1.0))
            * frame(femininity, 0.05387, 0.04411);
        let head_r = h * 0.059 * (1.0 + 0.25 * params.head_size);
        // The shoulders' share (#520): see [`NECK_FOLLOW`] and [`NECK_FOLLOW_HEAD`].
        let neck_r = neck_soft.max(
            (h * 0.040 * ribcage.powf(NECK_FOLLOW) * frame(femininity, 0.05387, 0.04411))
                .min(NECK_FOLLOW_HEAD * head_r),
        );
        // And the neck's own fat (#526), on a body fatter than the default only, and
        // never past the same bound.
        let neck_r = neck_r.max(
            (neck_r * (1.0 + NECK_FAT * fat_padding(composites))).min(NECK_FOLLOW_HEAD * head_r),
        );

        let ankle_y = h * 0.0686;
        // How far the hip sockets sit below the pelvis node, which every millimetre of
        // the thigh pays for.
        const HIP_DROP: f32 = 0.30;
        let hip_drop = pelvis_r * HIP_DROP;

        // Only the pelvis and the girdle are joints; the waist and the chest between
        // them are connectors. The spine has to leave the pelvis and reach the girdle
        // with room to spare for both joints' sockets. Age settles the trunk alone:
        // height loss is spinal, and the legs do not shorten (#167).
        const AXIAL_SHARE: f32 = 0.6;
        const SETTLE_HEADROOM: f32 = 0.64;
        const SPINE_GAP: f32 = 0.06;
        let settle = (h * between(femininity, 0.029, 0.049) * AXIAL_SHARE * girth.ageing)
            .min(h * SPINE_GAP * SETTLE_HEADROOM);
        let pelvis_gap = pelvis_r * 1.5;
        let chest_gap = girdle_r * 1.3;
        let torso_min = pelvis_gap + (h * SPINE_GAP - settle) + chest_gap;

        let nominal_girdle = h * 0.755 - settle;

        let pelvis_y = (h * (0.5 + 0.03 * params.limb_length))
            .min(nominal_girdle - torso_min)
            .max(ankle_y + hip_drop + h * 0.10);
        let girdle_y = nominal_girdle.max(pelvis_y + torso_min);
        let chest_y = girdle_y - chest_gap;
        // The waist is the midpoint of pelvis and chest, kept off the chest.
        let waist_y = (pelvis_y + (chest_y - pelvis_y) * 0.5)
            .clamp(pelvis_y + pelvis_gap, chest_y - h * 0.02);

        // Hoisted out of the limb ladder below, because the neck's floor is a clearance
        // against the clavicle's socket.
        let arm_upper = frame(femininity, 0.0369, 0.0304);
        // Never fatter than 0.85 of the girdle it hangs off (#409): the two carry
        // different exponents and frame factors, and a clavicle as fat as its girdle
        // leaves the girdle's sockets no room. The wall is 0.885.
        const CLAVICLE_UNDER_GIRDLE: f32 = 0.85;
        let clavicle_r = (h * 0.040 * girth.at(0.61, 0.62, 0.35) * arm_upper)
            .min(girdle_r * CLAVICLE_UNDER_GIRDLE);
        // How far the clavicle stands above the girdle, which the neck's floor has to
        // clear too.
        let clavicle_rise = h * 0.004;

        // The girdle is a joint, so its neck socket has to clear the clavicles'.
        let neck_clearance = (GIRDLE_SECTION.y * girdle_r * (1.0 - CLAVICLE_RING_BLEND)
            + clavicle_r * CLAVICLE_RING_BLEND)
            / MAX_SOCKET_FRACTION;
        // And a second bound (#409), for a girdle small for its stature or a clavicle
        // nearly as fat as it: the ring at the smaller of the two half-extents it
        // blends between, the clavicle's rise and the socket's margin.
        let neck_clearance = neck_clearance.max(
            (clavicle_rise
                + (GIRDLE_SECTION.y * girdle_r).min(clavicle_r)
                + SOCKET_MARGIN * (GIRDLE_SECTION.y * girdle_r).min(neck_r))
                / MAX_SOCKET_FRACTION,
        );
        let neck_y = girdle_y + (h * 0.064 * (1.0 + 0.3 * params.neck_length)).max(neck_clearance);
        // How far the head reaches below its own joint, in head radii: a head's measure
        // rather than a stature's, so that a larger head carries a longer face (#78).
        const HEAD_BELOW_JOINT: f32 = 1.599;
        let head_y =
            neck_y + head_r * HEAD_BELOW_JOINT * (1.0 + FACE_LENGTH_SPAN * params.face_length);

        // How far out the hip sockets sit.
        let hip_x = pelvis_r
            * (0.64 + 0.10 * params.hip_width).max(0.49)
            * frame(femininity, 0.0973, 0.0986)
            / frame(femininity, 0.0910, 0.1019);
        // Floored again after that division, which on a feminine frame can take it
        // under the wall of 0.45 (#409).
        const HIP_FLOOR: f32 = 0.47;
        let hip_x = hip_x.max(pelvis_r * HIP_FLOOR);
        let hip_y = pelvis_y - hip_drop;

        // Where the knee sits between hip and ankle, and so how the leg's length is
        // split between thigh and shank.
        const THIGH_FRACTION: f32 = 0.487;
        // Dimorphic, and only just.
        let thigh_fraction = THIGH_FRACTION * frame(femininity, 0.4842, 0.4967);
        let knee_y = ankle_y + (hip_y - ankle_y) * (1.0 - thigh_fraction);
        // How far forward of the hip-to-ankle line the knee stands.
        const KNEE_FORWARD: f32 = 0.0222;
        let knee_z = h * KNEE_FORWARD;
        // The foot, as real nodes in the leg's chain: the heel, the ball and the toe
        // (#111).
        const FOOT_LONG: f32 = 0.156;
        const FOOT_BALL_ALONG: f32 = 0.537;
        const FOOT_TOE_ALONG: f32 = 0.823;
        let foot_long = h * FOOT_LONG;
        let ball_z = foot_long * FOOT_BALL_ALONG;
        let toe_z = foot_long * FOOT_TOE_ALONG;

        // The foot is a level run, but for the stub that closes the heel.
        const FOOT_HEEL_BACK: f32 = 0.07;
        const FOOT_CAP_BACK: f32 = 0.05;
        // The drop is a share of the sole plane's height rather than of the foot's
        // length, so that the stub keeps its aspect whatever the radii do (#305).
        const FOOT_CAP_DROP: f32 = 0.42;
        let heel_z = -foot_long * FOOT_HEEL_BACK;
        let cap_z = heel_z - foot_long * FOOT_CAP_BACK;

        // How high the level run sits, and so where the body's sole ends up.
        const FOOT_SOLE_KEPT: f32 = 0.923;
        const FOOT_CAP_KEPT: f32 = 0.800;

        // The radius that makes the foot the right width: 0.37 to 0.38 of its length on
        // both references.
        const FOOT_KEPT: f32 = 0.884;
        let foot_r = foot_long * 0.185 / FOOT_KEPT;
        // How thick the foot is against how wide: about 0.20 of its length deep at the
        // ball.
        const FOOT_FLAT: f32 = 0.55;
        const FOOT_BALL_WIDE: f32 = 1.0;
        // The heel is 0.82 of the ball's width on both references.
        const FOOT_HEEL_WIDE: f32 = 0.82;
        // The stub that closes the back of the heel: full-bodied, because the sole
        // reaches the ground there.
        const FOOT_CAP_WIDE: f32 = 0.75;
        // The toe is narrower than the ball.
        const FOOT_TOE_WIDE: f32 = 0.77;

        // Clamped where hands and feet stop growing rather than stop building (#160).
        let extremity = (1.0 + 0.3 * params.extremity_size).clamp(0.55, 1.36);

        // The clavicle has to reach past the chest socket's corners before an arm can
        // attach.
        let clavicle_x = girdle_r * (1.51 + 0.08 * params.shoulder_width).max(1.41);
        // The base of a short neck stands inside the shoulders (#409): its ring takes
        // most of the neck's own width, which on a slight body with narrow shoulders is
        // more than the clavicles' sockets clear.
        const NECK_RING_UNDER_SHOULDER: f32 = 1.42;
        let neck_bone = neck_y - girdle_y;
        let neck_blend = ((SOCKET_DISTANCE * girdle_r)
            .max(MAX_SOCKET_FRACTION * neck_clearance)
            .min(MAX_SOCKET_FRACTION * neck_bone)
            / neck_bone)
            .min(1.0);
        let ring = (clavicle_x / NECK_RING_UNDER_SHOULDER
            - (1.0 - neck_blend) * GIRDLE_SECTION.x * girdle_r)
            / neck_blend;
        let neck_r = neck_r.min(ring);
        let neck_soft = neck_soft.min(ring);
        // Where the shoulders' share goes (#520): astern, so that the section's front
        // stands where it stood.
        let neck_lobe = NECK_LOBE + NECK_SECTION.y * (1.0 - neck_soft / neck_r);
        // How high the shoulder mass arrives.
        let clavicle_y = girdle_y + clavicle_rise;
        // How far outboard of the clavicle the arm's chain starts.
        let shoulder_x = clavicle_x + h * 0.010;
        // Arms hang at an angle, not straight out: an A-pose about halves the worst
        // turn a shoulder makes, down to a hanging arm and up to a raised one.
        let arm = Vec3::new(A_POSE.cos(), -A_POSE.sin(), 0.0);
        let upper_arm =
            h * (0.1404 + 0.025 * params.limb_length) * frame(femininity, 0.1621, 0.1293);
        let forearm = h * (0.1484 + 0.025 * params.limb_length) * frame(femininity, 0.1529, 0.1549);
        let hand_len = h * 0.026 * (1.0 + 0.3 * params.extremity_size);
        let shoulder_at = Vec3::new(shoulder_x, clavicle_y, 0.0);
        let elbow_at = shoulder_at + arm * upper_arm;
        let wrist_at = elbow_at + arm * forearm;
        let hand_at = wrist_at + arm * hand_len;

        // The limbs' radii, from the two references (#104).
        let arm_lower = frame(femininity, 0.0263, 0.0238);
        let shoulder_r = h * 0.041 * girth.limb(0.61, 0.62, 0.35) * arm_upper;
        let elbow_r = h * 0.026 * girth.limb(0.45, 0.45, 0.20) * arm_lower;
        let wrist_r = h * 0.018 * girth.limb(0.12, 0.12, 0.00) * frame(femininity, 0.0181, 0.0167);
        let hip_r = h * 0.054 * girth.limb(0.50, 0.54, 0.55);
        // The knee takes the calf's frame factor, which is the mass the eye reads
        // there.
        let knee_r = h * 0.028 * girth.limb(0.38, 0.33, 0.25) * frame(femininity, 0.0250, 0.0286);
        let ankle_r = h * 0.019 * girth.limb(0.12, 0.12, 0.00) * frame(femininity, 0.0183, 0.0184);
        // Slim: this is the base of the hand, not a stand-in for one.
        let hand_r = h * 0.013 * extremity;
        // The ankle above a heel may be at most 1.43 times as wide (#409); the wall is
        // 1.49.
        const FOOT_UNDER_ANKLE: f32 = 1.43;
        let foot_extremity = extremity.max(ankle_r / (FOOT_UNDER_ANKLE * FOOT_HEEL_WIDE * foot_r));
        let heel_r = foot_r * FOOT_HEEL_WIDE * foot_extremity;
        let cap_r = foot_r * FOOT_CAP_WIDE * foot_extremity;
        let ball_r = foot_r * FOOT_BALL_WIDE * foot_extremity;
        let toe_r = foot_r * FOOT_TOE_WIDE * foot_extremity;
        // The narrowest node of the level run sets the sole's plane: a section made
        // deeper is one made wider in its own plane, which a socket has no room for.
        let sole_depth = foot_r * foot_extremity * FOOT_TOE_WIDE * FOOT_FLAT;
        let foot_y = sole_depth * FOOT_SOLE_KEPT;
        let cap_y = foot_y * (1.0 - FOOT_CAP_DROP);

        // The feet stand a quarter of a foot apart, whatever the hips do (#305).
        const FOOT_CLEARANCE: f32 = 0.25;
        // And in the hip's own radii (#409): a heavy, soft, masculine body grows its
        // hips faster than its pelvis. The wall is 0.635.
        const HIP_SPREAD: f32 = 0.66;
        let hip_x = hip_x.max(hip_r * HIP_SPREAD);
        let foot_half = ball_r * FOOT_KEPT;
        let foot_x = hip_x.max(foot_half * (1.0 + FOOT_CLEARANCE));

        // Both skull nodes carry the same section, so the breadth axis narrows the
        // vault and the face by one factor.
        let skull_section = Vec2::new(
            SKULL_SLENDER * (1.0 + HEAD_BREADTH_SPAN * params.head_breadth),
            SKULL_SLENDER,
        );

        Self {
            pelvis_y,
            pelvis_r,
            pelvis_section: PELVIS_SECTION,
            waist_y,
            waist_r,
            waist_section,
            chest_y,
            chest_r,
            chest_section: CHEST_SECTION,
            girdle_y,
            girdle_r,
            girdle_section: GIRDLE_SECTION,
            neck_at: Vec3::new(0.0, neck_y, -NECK_BACK * neck_soft),
            neck_r,
            neck_section: NECK_SECTION,
            neck_offset: Vec2::new(0.0, -neck_lobe * neck_r),
            head_y,
            head_r,
            skull_section,
            crown_y: head_y + head_r * CROWN_HIGH,
            crown_r: head_r * CROWN_WIDE,
            jaw_pivot_at: Vec3::new(0.0, head_y - head_r * JAW_PIVOT.x, head_r * JAW_PIVOT.y),
            jaw_pivot_r: head_r * JAW_REACH.x,
            // The tip's height is a share of the head's reach below its joint, which is
            // what `face_length` stretches.
            jaw_tip_at: Vec3::new(
                0.0,
                head_y - (head_y - neck_y) * JAW_TIP.x,
                head_r * JAW_TIP.y,
            ),
            jaw_tip_r: head_r * JAW_REACH.y,
            brow_at: Vec3::new(head_r * BROW_JOINT.x, head_y + head_r * BROW_JOINT.y, 0.0),
            brow_r: head_r * BROW_REACH,
            corner_at: Vec3::new(
                head_r * CORNER_JOINT.x,
                head_y - (head_y - neck_y) * CORNER_JOINT.y,
                0.0,
            ),
            corner_r: head_r * CORNER_REACH,
            clavicle_x,
            clavicle_y,
            clavicle_r,
            shoulder_at,
            shoulder_r,
            elbow_at,
            elbow_r,
            wrist_at,
            wrist_r,
            hand_at,
            hand_r,
            hip_x,
            hip_y,
            hip_r,
            knee_y,
            knee_z,
            knee_r,
            ankle_y,
            ankle_r,
            foot_y,
            sole_kept: FOOT_SOLE_KEPT,
            cap_kept: FOOT_CAP_KEPT,
            sole_depth,
            heel_z,
            heel_r,
            cap_y,
            cap_z,
            cap_r,
            ball_z,
            ball_r,
            toe_z,
            toe_r,
            foot_x,
        }
    }
}
