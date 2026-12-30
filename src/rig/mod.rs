//! Turning a capsule graph into something that can be posed.
//!
//! A [`Skeleton`] is an undirected graph, which is the right shape for meshing
//! but not for animation: posing needs a hierarchy, so that rotating a shoulder
//! carries the whole arm with it. A [`Rig`] is that hierarchy — the same nodes,
//! rooted and ordered parent-before-child, which is also the order glTF and VRM
//! want joints written in.
//!
//! From there, [`skin::bind`] attaches a mesh to the rig and [`Landmarks`]
//! extracts the named anchors that hats, garments and other attachments fit
//! against.
//!
//! ```rust
//! use symbios_avatar::{AvatarRecord, Landmark, Limb, Rig, Zone};
//!
//! let rig = Rig::from_skeleton(&AvatarRecord::default().skeleton())?;
//!
//! // Semantic queries instead of bone names — the same call works on a quadruped.
//! // A hind extremity is a graph of its own — heel, the stub that closes it,
//! // ball and toe — so this finds every joint of both feet rather than one
//! // apiece.
//! let feet = rig.query(|zone| matches!(zone, Zone::Extremity(limb) if !limb.is_fore()));
//! assert_eq!(feet.len(), 8);
//!
//! // And the joints that DEFORM a foot are those plus the ankle they hang from,
//! // because a joint moves the bones leaving it. See `Rig::extremity_joints`.
//! let left = rig.extremity_joints(Limb::HindLeft);
//! assert_eq!(left.len(), 5);
//!
//! // Named anchors for fitting hats, garments, and other attachments.
//! let marks = rig.landmarks();
//! let hat = marks.get(Landmark::Crown).expect("every body has a crown");
//! let shoulders = marks.span(
//!     Landmark::LimbRoot(Limb::ForeLeft),
//!     Landmark::LimbRoot(Limb::ForeRight),
//! );
//! assert!(shoulders.is_some());
//! # Ok::<(), symbios_avatar::RigError>(())
//! ```

pub mod drape;
pub mod landmark;
pub mod outline;
pub mod skin;
pub mod socket;
pub mod surface;
pub mod tress;

use glam::{Quat, Vec2, Vec3};
use std::collections::VecDeque;
use thiserror::Error;

use crate::det::DetMath;
use crate::plan::{Limb, Zone};
use crate::skeleton::{Skeleton, SkeletonError};

pub use drape::{Drape, Panel};
pub use landmark::{Anchor, Landmark, Landmarks};
pub use outline::Outline;
pub use skin::{Influence, MAX_INFLUENCES, SkinConfig, SkinWeights};
pub use socket::Socket;
pub use surface::Surface;
pub use tress::{Lies, Strand, Tress};

/// Where the body's skeleton lies beneath a point on its surface.
///
/// Answers questions about the *skeleton* — how thick the body is here, how far
/// under the skin the bone runs. It deliberately answers nothing about the shape
/// of the surface. A `crease` derived here — a normal compared
/// against the direction away from the bone — would hold only where the surface
/// was swept around that bone: an attached hand, nose or ear sits past the end
/// of the nearest bone, so the direction away from it is the limb's own axis
/// while the part's normals point every other way, and every one of them reads
/// as a deep cavity. Surface shape is [`crate::mesh::PolyMesh::crease`], which
/// measures the mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneHit {
    /// The nearest joint's index.
    pub joint: usize,
    /// Distance from the query point to that joint's bone.
    pub distance: f32,
    /// The body's radius where the bone was met.
    pub radius: f32,
    /// The nearest point on the bone itself.
    pub closest: Vec3,
}

/// What a joint is for.
///
/// Every joint a skeleton produces deforms the body, because every skeleton
/// node is a capsule the cage was swept over — the two are the same list. The
/// other roles are joints the body has *no* geometry for, and the fact they all
/// share is the one that matters: the body's own surface must not be bound to
/// them. A spring bone hanging in the hair that drags a patch of scalp with it
/// is not a subtle defect.
///
/// Nothing here makes a joint behave differently when it is posed. A helper
/// joint is a joint: it has a parent, it inherits its parent's transform, and
/// [`crate::anim::Pose`] evaluates it like any other. The role says who is
/// allowed to bind to it, not how it moves.
///
/// **Under `serde-avatar`, a role this build does not know reads as
/// [`Role::Deform`]** (#419), from a body a newer build sent: what every joint a
/// skeleton gives is, and the role nothing at run time singles out - no spring
/// is simulated on it, no expression or grip drives it - so it is posed by
/// what it hangs from, and the skin on it moves with it. The skin was bound by
/// the build that sent it, so the role decides no binding here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize))]
pub enum Role {
    /// Drives the body's own surface. Every joint from a skeleton is one.
    #[default]
    Deform,
    /// Carries something without deforming anything — an attachment point for a
    /// prop, a pivot a constraint aims at, the target end of a twist.
    Helper,
    /// Driven by simulation rather than by a pose: hair, hems, tails, ears.
    Spring,
    /// Moves a face. Kept apart from [`Role::Helper`] because a face rig is
    /// addressed as a set — retargeted, named against ARKit, driven by an
    /// expression track — and asking for "the facial joints" is a question
    /// something will need to answer.
    Facial,
    /// Bends a finger or a toe.
    ///
    /// A digit joint *does* deform something — the hand it belongs to — which is
    /// why it is not a [`Role::Helper`]. What it must never deform is the
    /// **body's own surface**: it sits inside the wrist's reach, so a bind that
    /// considered it would attach a patch of forearm to a fingertip. Keeping it
    /// out of [`Role::Deform`] is what stops that, and it is the same reason a
    /// hand rig is worth naming as a set: hand poses, grips and retargeting all
    /// want to ask for the digits and nothing else.
    Digit,
}

crate::tolerant::tolerant_unit!(
    #[cfg(feature = "serde-avatar")]
    Role, "a joint's role", fallback Deform, {
        Deform => "Deform",
        Helper => "Helper",
        Spring => "Spring",
        Facial => "Facial",
        Digit => "Digit",
    }
);

impl Role {
    /// Whether the body's own surface may be bound to a joint in this role.
    #[must_use]
    pub fn deforms(self) -> bool {
        matches!(self, Self::Deform)
    }
}

/// One posable joint.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Joint {
    /// The skeleton node this joint came from, or `None` if it came from no
    /// node — every joint that is not a [`Role::Deform`] one is attached to the
    /// rig after the fact and has no capsule behind it.
    pub node: Option<u32>,
    /// Index of this joint's parent, or `None` for the root.
    pub parent: Option<usize>,
    /// Rest position in body space.
    pub position: Vec3,
    /// The node's radius, which sets how far this joint's influence reaches.
    pub radius: f32,
    /// The node's elliptical cross-section, as multiples of that radius.
    ///
    /// **A radius alone does not say how wide a body part is, and anything
    /// measuring one has to know that.** Every trunk node in the humanoid plan
    /// carries a section, and the skull carries one too — so a head's lateral
    /// reach is `radius * section.x` and reading it as `radius` puts a broad
    /// skull's surface outside its own node and a narrow one's well inside.
    /// Mirrored here rather than looked up in the skeleton because the rig is
    /// what everything downstream is handed.
    ///
    /// `Vec2::ONE` for a joint attached after the fact, which has no node behind
    /// it and no section either.
    pub scale: Vec2,
    /// Which part of the body this joint drives.
    pub zone: Zone,
    /// What the joint is for, and so what may bind to it.
    pub role: Role,
    /// Whether the skeleton node behind this joint was a marker — a joint the
    /// cage never meshed. The generic falloff must not bind the body to
    /// one: the jaw's pivot and tip get their skin from the mandible REGION
    /// instead, and a marker that also falloff-bound would hold the
    /// same skin twice. Distinct from [`Role`], because a marker still
    /// deforms — its held skin must follow it when it is posed.
    pub marker: bool,
}

/// Errors raised while rooting a skeleton.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum RigError {
    /// The skeleton itself is malformed.
    #[error("skeleton is not usable: {0}")]
    Skeleton(#[from] SkeletonError),
    /// The requested root does not exist.
    #[error("root node {root} does not exist; the skeleton has {count} nodes")]
    RootOutOfRange {
        /// The requested root.
        root: u32,
        /// How many nodes exist.
        count: usize,
    },
    /// Some nodes cannot be reached from the root.
    ///
    /// A body has to be one connected piece; a detached island could never be
    /// posed, and would have been meshed as a separate surface anyway.
    #[error("nodes {unreachable:?} cannot be reached from root {root}")]
    Disconnected {
        /// The root the walk started from.
        root: u32,
        /// Nodes the walk never reached.
        unreachable: Vec<u32>,
    },
}

/// A skeleton rooted into a posable hierarchy.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Rig {
    /// Joints ordered parent-before-child, root first.
    pub joints: Vec<Joint>,
    /// What the body's parts are (#365), from the skeleton it was rooted
    /// from. The rules every pass applies to a part ask this, and since #419
    /// so does every pass that asks which limbs the body stands on
    /// ([`Self::legs`]). A rig serialised before it existed reads back as a
    /// person's, whatever it was: rebuild from the record where that matters.
    /// One serialised before legs were declared reads back with none, and
    /// counts them as it always did.
    #[cfg_attr(feature = "serde-avatar", serde(default))]
    pub anatomy: crate::plan::Anatomy,
    /// Where the skin over it reaches (#377), once a body has been built
    /// over it and only on a body something reads it for: one on four legs,
    /// whose sit and lying down rest that skin on the ground. `None` on a rig
    /// rooted straight from a skeleton, which has no skin yet; a rest then
    /// reads the joints' own radii instead, as it does for an empty one.
    ///
    /// Left out of a sent rig that has none, so a person's rig is written
    /// exactly as it was before there were outlines.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub outline: Option<Outline>,
    /// What folds and spreads a winged body's wings and fans its tail
    /// (#421), once its wing parts have been grown on it: read by
    /// [`Self::spread_wings`] and [`Self::spread_tail`]. `None` on every
    /// other body, and on a rig rooted straight from a skeleton.
    ///
    /// Left out of a sent rig that has none, so a person's and a beast's are
    /// written exactly as they were before there were wings, and an older
    /// build reading a winged body's passes it by.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub wings: Option<crate::wing::Wings>,
    /// How far this body's arms drop from the pose it was built in to hang at
    /// its sides, in radians: as near as its own hips and belly let them.
    ///
    /// Measured on the skin where a body is built from one, so a heavy person
    /// carries their arms further out than a slender one. A rig rooted straight
    /// from a skeleton, and one written before this was, has the drop that
    /// skeleton's own proportions want.
    #[cfg_attr(feature = "serde-avatar", serde(default = "plain_drop"))]
    pub arm_drop: f32,
    /// Joints that move by themselves whatever the body does (#573): a halo
    /// that turns, antennae that waver. Written into a pose by
    /// [`Self::stir`]. Empty on nearly everybody, and then left out of a sent
    /// rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub moving: Vec<Moving>,
    /// Joints that do what another joint does: the further heads and tails of
    /// a fabled animal. Written into a pose by [`Self::follow`]. Empty on
    /// everybody else, and then left out of a sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub twins: Vec<Twin>,
    /// How the feathered wings an animal wears open as it leaves the ground
    /// ([`crate::animal`]): written by [`Self::stir`], under what
    /// [`Self::moving`] does. Empty on everybody else, and then left out of a
    /// sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub folds: Vec<crate::wing::Drive>,
    /// How an animal with such wings carries its legs, its neck and its tail in
    /// the air: each joint goes from wherever its gait has it to the turn named
    /// here, over its own share of the way off the ground. Empty on everybody
    /// else, and then left out of a sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub tucks: Vec<crate::wing::Drive>,
    /// What winds as it goes through the air, over what its joints do anyway: the
    /// back and the tail of a dragon without wings. Empty on everybody else, and
    /// then left out of a sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub waves: Vec<Moving>,
    /// That this body flies although its limbs are not its wings
    /// ([`Self::wings`]): one on four legs with wings on its back, and one that
    /// winds through the air. `None` on every other body, and then left out of a
    /// sent rig. Ask [`Self::flier`], which knows the winged ones too.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub flies: Option<crate::anim::Flies>,
    /// That this body goes on six or eight legs, and which of its joints are what
    /// ([`crate::anim::crawl`]). `None` on everybody else, and then left out of a
    /// sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub crawl: Option<crate::anim::crawl::Crawl>,
    /// The cloth this body wears that hangs free, a skirt or a cloak, turned
    /// by [`Self::drape`]. Empty on everybody else, and then left out of a
    /// sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub drapes: Vec<Drape>,
    /// The long hair of this body, turned by [`Self::drape`] as well. Empty on
    /// everybody else, and then left out of a sent rig.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Vec::is_empty")
    )]
    pub tresses: Vec<Tress>,
    /// What this person's build asks of the way they stand and move, measured
    /// where a body is built from a figure. `None` on every other body and on a
    /// rig rooted straight from a skeleton, which move as they always did.
    ///
    /// Left out of a sent rig that has none.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub build: Option<Build>,
    /// Whose way of going this animal has ([`crate::anim::Way`]). `None` on
    /// every other body, which moves as it always did.
    ///
    /// Left out of a sent rig that has none.
    #[cfg_attr(
        feature = "serde-avatar",
        serde(default, skip_serializing_if = "Option::is_none")
    )]
    pub way: Option<crate::anim::Way>,
}

/// A joint that does what another does, turned the way it stands beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Twin {
    /// The joint.
    pub joint: usize,
    /// Whose turns it makes: a joint that is nobody's twin.
    pub of: usize,
    /// How it stands turned beside that one, in the body's resting frame.
    pub turn: Quat,
}

/// A joint that moves by itself: round and round, or to and fro.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Moving {
    /// The joint.
    pub joint: usize,
    /// What it turns about, in the body's resting frame.
    pub axis: Vec3,
    /// How often it goes round, or to and fro, in a second.
    pub rate: f32,
    /// How far it swings to either side, in radians; `None` goes round.
    pub swing: Option<f32>,
    /// Where in its round it starts, `0` to `1`.
    pub phase: f32,
    /// What it does while the body is off the ground, over what it does
    /// anyway: a wing's strokes. `None` for whatever does not care.
    pub beat: Option<Beat>,
}

/// A stroke made in the air. See [`Moving::beat`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Beat {
    /// How many strokes a second.
    pub rate: f32,
    /// How far one goes to either side, in radians.
    pub swing: f32,
}

/// How far along a body's self-moving joints are: what [`Rig::stir`] poses
/// them by. One is kept per body and advanced by a frame's time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stirring {
    /// Seconds since it began.
    pub seconds: f32,
    /// Seconds since the body last left the ground, running on until its
    /// strokes have died away.
    pub aloft: f32,
    /// How fully it is in the air, `0` to `1`: eased at both ends, so that
    /// neither a jump nor a landing snaps a wing.
    pub air: f32,
    /// How near the ground is that it comes down on, `1` on it: what it had drawn
    /// up in the air ([`Rig::tucks`]) reaches for it again. Nought on a body that
    /// draws nothing up.
    pub down: f32,
    /// Where the wings of a four-legged body are in a flight its host flies: they
    /// are posed by that, and not by [`Self::aloft`] and [`Self::air`], and the
    /// flight carries what else would be drawn up. `None` otherwise.
    pub strokes: Option<crate::anim::Strokes>,
    /// How far free cloth streams out behind in the wind of a flight, `0` to `1`:
    /// what the strokes say ([`crate::anim::Strokes::streams`]), and after them eased
    /// back to hanging.
    pub wind: f32,
}

impl Stirring {
    /// How long a body has to be off the ground until its wings beat fully,
    /// and on it until they are still, in seconds. Provenance: **chosen by
    /// render**: a jump lasts about 0.7 s and has to show a stroke.
    const EASE: [f32; 2] = [0.12, 0.40];
    /// How soon cloth hangs again when a flight is over, in seconds.
    const CALMS: f32 = 0.18;

    /// A body that stands on the ground, `seconds` in.
    #[must_use]
    pub fn at(seconds: f32) -> Self {
        Self {
            seconds,
            ..Self::default()
        }
    }

    /// One frame on.
    pub fn advance(&mut self, delta: f32, airborne: bool) {
        self.seconds += delta;
        self.air = if airborne {
            (self.air + delta / Self::EASE[0]).min(1.0)
        } else {
            (self.air - delta / Self::EASE[1]).max(0.0)
        };
        self.aloft = if self.air > 0.0 {
            self.aloft + delta
        } else {
            0.0
        };
        self.wind *= (-delta / Self::CALMS).det_exp();
        if self.wind < 1e-3 {
            self.wind = 0.0;
        }
    }
}

impl Moving {
    /// A joint that goes round, `rate` times a second.
    #[must_use]
    pub fn turning(joint: usize, axis: Vec3, rate: f32) -> Self {
        Self {
            joint,
            axis: axis.normalize_or(Vec3::Y),
            rate,
            swing: None,
            phase: 0.0,
            beat: None,
        }
    }

    /// A joint that swings by `swing` radians to either side.
    #[must_use]
    pub fn swinging(joint: usize, axis: Vec3, rate: f32, swing: f32, phase: f32) -> Self {
        Self {
            joint,
            axis: axis.normalize_or(Vec3::Y),
            rate,
            swing: Some(swing),
            phase,
            beat: None,
        }
    }

    /// A joint that is still until the body leaves the ground, and then makes
    /// `rate` strokes a second of `swing` radians to either side.
    #[must_use]
    pub fn beating(joint: usize, axis: Vec3, rate: f32, swing: f32, phase: f32) -> Self {
        Self {
            beat: Some(Beat { rate, swing }),
            ..Self::swinging(joint, axis, 0.0, 0.0, phase)
        }
    }

    /// How it stands.
    #[must_use]
    pub fn turn(&self, at: &Stirring) -> Quat {
        use crate::det::{DetMath, Rot};
        let round = |rate: f32, seconds: f32| {
            (rate * seconds + self.phase).rem_euclid(1.0) * std::f32::consts::TAU
        };
        let own = round(self.rate, at.seconds);
        let own = self.swing.map_or(own, |swing| swing * own.det_sin());
        let beat = self.beat.map_or(0.0, |beat| {
            let eased = at.air * at.air * (3.0 - 2.0 * at.air);
            beat.swing * eased * round(beat.rate, at.aloft).det_sin()
        });
        Rot::axis_angle(self.axis, own + beat)
    }
}

/// What has to be known of a person's body beyond where its joints are, to
/// move it and to look out of it. See [`Rig::build`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Build {
    /// From a man's at `-1` to a woman's at `1`: how far the hips sway and turn
    /// against the shoulders, and how near each other the feet fall.
    pub femininity: f32,
    /// How heavy, from nought for anybody lean or ordinary to `1`: a heavy
    /// person stands and walks wider, and swings less.
    pub heft: f32,
    /// How far the heel reaches behind the ankle's joint, in metres.
    pub heel: f32,
    /// How far the foot reaches in toward the midline from its ankle, in metres.
    pub instep: f32,
    /// Half way between the two eyes, off the head's joint.
    pub eyes: Vec3,
}

/// The arm drop of a body nobody measured.
fn plain_drop() -> f32 {
    crate::anim::ARM_DROP
}

impl Rig {
    /// Roots a skeleton at the node best suited to carry the body.
    ///
    /// The pelvis is preferred, then the rest of the torso, then any joint —
    /// the same choice a rigger makes, and the one that keeps a limb's hierarchy
    /// running outward from the body rather than inward from a fingertip.
    ///
    /// # Errors
    ///
    /// Returns [`RigError`] if the skeleton is malformed or disconnected.
    pub fn from_skeleton(skeleton: &Skeleton) -> Result<Self, RigError> {
        skeleton.validate()?;
        // Preference order, not body order: the pelvis carries the most of the
        // body, so rooting there keeps every limb's hierarchy running outward.
        const PREFERRED: [Zone; 3] = [Zone::Pelvis, Zone::Abdomen, Zone::Chest];
        let root = PREFERRED
            .into_iter()
            .find_map(|zone| skeleton.nodes.iter().position(|node| node.zone == zone))
            .unwrap_or(0);
        Self::rooted_at(skeleton, root as u32)
    }

    /// Roots a skeleton at a specific node.
    ///
    /// # Errors
    ///
    /// Returns [`RigError`] if the skeleton is malformed, the root does not
    /// exist, or some nodes cannot be reached from it.
    pub fn rooted_at(skeleton: &Skeleton, root: u32) -> Result<Self, RigError> {
        skeleton.validate()?;
        if root as usize >= skeleton.nodes.len() {
            return Err(RigError::RootOutOfRange {
                root,
                count: skeleton.nodes.len(),
            });
        }

        // Breadth-first, so joints come out parent-before-child: the order glTF
        // requires and the order a pose has to be evaluated in.
        let mut joint_of: Vec<Option<usize>> = vec![None; skeleton.nodes.len()];
        let mut joints = Vec::with_capacity(skeleton.nodes.len());
        let mut queue = VecDeque::from([(root, None)]);

        while let Some((node, parent)) = queue.pop_front() {
            if joint_of[node as usize].is_some() {
                continue;
            }
            let source = skeleton.nodes[node as usize];
            joint_of[node as usize] = Some(joints.len());
            joints.push(Joint {
                node: Some(node),
                parent,
                position: source.position,
                radius: source.radius,
                scale: source.scale,
                zone: source.zone,
                role: Role::Deform,
                // Carried through so a consumer can tell a rig-only joint from
                // one the surface was swept round without the skeleton back.
                // It stays [`Role::Deform`], because skin is held by it.
                marker: source.marker,
            });
            let here = joints.len() - 1;
            for neighbor in skeleton.neighbors(node) {
                if joint_of[neighbor as usize].is_none() {
                    queue.push_back((neighbor, Some(here)));
                }
            }
        }

        let unreachable: Vec<u32> = joint_of
            .iter()
            .enumerate()
            .filter(|(_, joint)| joint.is_none())
            .map(|(node, _)| node as u32)
            .collect();
        if !unreachable.is_empty() {
            return Err(RigError::Disconnected { root, unreachable });
        }

        Ok(Self {
            joints,
            anatomy: skeleton.anatomy,
            outline: None,
            wings: None,
            arm_drop: plain_drop(),
            moving: Vec::new(),
            twins: Vec::new(),
            folds: Vec::new(),
            tucks: Vec::new(),
            waves: Vec::new(),
            flies: None,
            crawl: None,
            drapes: Vec::new(),
            tresses: Vec::new(),
            build: None,
            way: None,
        })
    }

    /// Writes what moves by itself into a pose ([`Self::moving`]), and hangs
    /// the free cloth as the pose has it ([`Self::drape`]). Those
    /// joints belong to nothing else, so what stood there is replaced; a joint
    /// listed twice makes both of its movements, the first one outermost.
    ///
    /// A [`Driver`](crate::anim::Driver) does this in every frame it drives:
    /// this is for a body posed by hand.
    pub fn stir(&self, pose: &mut crate::anim::Pose, at: &Stirring) {
        for moving in &self.moving {
            if let Some(rotation) = pose.rotations.get_mut(moving.joint) {
                *rotation = Quat::IDENTITY;
            }
        }
        if let Some(strokes) = &at.strokes {
            crate::anim::winged::borne::write(self, pose, strokes);
            crate::anim::winged::borne::wind(self, pose, strokes);
        } else {
            if !self.folds.is_empty() {
                crate::wing::write(&self.folds, pose, at.air);
            }
            self.tuck(pose, at.air, 1.0 - at.down);
            for wave in &self.waves {
                if let Some(rotation) = pose.rotations.get_mut(wave.joint) {
                    *rotation *= Quat::IDENTITY.slerp(wave.turn(at), 1.0 - at.down);
                }
            }
        }
        for moving in &self.moving {
            if at.strokes.is_some() && moving.beat.is_some() {
                continue;
            }
            if let Some(rotation) = pose.rotations.get_mut(moving.joint) {
                *rotation *= moving.turn(at);
            }
        }
        self.follow(pose);
        self.drape_in(pose, at.wind, at.seconds);
    }

    /// Draws the legs up and stretches neck and tail, `air` of the way into the
    /// air and `far` of the way from the ground ([`Self::tucks`]).
    fn tuck(&self, pose: &mut crate::anim::Pose, air: f32, far: f32) {
        self.tuck_those(pose, air, far, |_| true);
    }

    /// [`Self::tuck`] of the joints that are `asked` for.
    pub(crate) fn tuck_those(
        &self,
        pose: &mut crate::anim::Pose,
        air: f32,
        far: f32,
        asked: impl Fn(usize) -> bool,
    ) {
        for tuck in self.tucks.iter().filter(|own| asked(own.joint)) {
            let share = ((air - tuck.from) / (tuck.to - tuck.from)).clamp(0.0, 1.0);
            let share = share * share * (3.0 - 2.0 * share) * far;
            if share <= 0.0 {
                continue;
            }
            let above = self
                .tucks
                .iter()
                .find(|own| Some(own.joint) == tuck.anchor)
                .map_or(Quat::IDENTITY, |own| own.spread);
            if let Some(rotation) = pose.rotations.get_mut(tuck.joint) {
                let own = (above.inverse() * tuck.spread).normalize();
                *rotation = rotation.slerp(own, share);
            }
        }
    }

    /// Has every twin ([`Self::twins`]) make the turns of the joint it goes
    /// with. The last thing done to a pose, after the blink and the glance: a
    /// [`Driver`](crate::anim::Driver) does it, and so does
    /// [`Avatar::posed`](crate::Avatar::posed) and [`Self::stir`]. Doing it
    /// twice changes nothing.
    pub fn follow(&self, pose: &mut crate::anim::Pose) {
        for twin in &self.twins {
            let Some(&first) = pose.rotations.get(twin.of) else {
                continue;
            };
            if let Some(rotation) = pose.rotations.get_mut(twin.joint) {
                *rotation = twin.turn * first * twin.turn.inverse();
            }
        }
    }

    /// Hangs a joint off an existing one, and returns its index.
    ///
    /// This is the only way a rig gets a joint the body has no capsule for — a
    /// spring chain down a lock of hair, a bone under a cheek, a socket a prop
    /// hangs from. It appends, so the parent-before-child order the rest of the
    /// crate relies on survives: a new joint's parent is always already in the
    /// list.
    ///
    /// The joint takes its parent's zone, because a bone under a cheek is part
    /// of the head and a chain down a tail is part of the tail, and a radius of
    /// zero, because it stands for no geometry. Both are public fields if a
    /// caller wants otherwise.
    ///
    /// Returns `None` if `parent` is not a joint of this rig. Attaching a
    /// [`Role::Deform`] joint is allowed and does what it says — the body binds
    /// to it — but the point of this is the roles that do not.
    pub fn attach(&mut self, parent: usize, position: Vec3, role: Role) -> Option<usize> {
        let zone = self.joints.get(parent)?.zone;
        self.joints.push(Joint {
            node: None,
            parent: Some(parent),
            position,
            radius: 0.0,
            scale: Vec2::ONE,
            zone,
            role,
            marker: false,
        });
        Some(self.joints.len() - 1)
    }

    /// The joints the body's own surface may be bound to, in hierarchy order.
    pub fn deforming(&self) -> impl Iterator<Item = usize> + '_ {
        self.joints
            .iter()
            .enumerate()
            .filter(|(_, joint)| joint.role.deforms())
            .map(|(index, _)| index)
    }

    /// The joints the body's surface is actually made OF, in hierarchy order.
    ///
    /// [`Self::deforming`] less the markers. **The two are different questions
    /// and [`Role`] answers only one of them**: a marker is a joint the
    /// surface BINDS to and is not made of — the mandible's pivot and tip hold
    /// skin so that skin follows a jaw when it opens, but the cage never meshed
    /// them and there is no surface under them to measure. Binding wants
    /// `deforming`; anything asking what lies beneath a point wants this.
    ///
    /// `Role` cannot carry that distinction as it stands, because `Deform` is
    /// both the only role that binds and the role a surface query trusts.
    /// Whether marker-ness ought to be a role rather
    /// than a bit is open; the bit is what the skeleton already carries, so the
    /// bit is what this reads.
    pub fn surfaced(&self) -> impl Iterator<Item = usize> + '_ {
        self.joints
            .iter()
            .enumerate()
            .filter(|(_, joint)| joint.role.deforms() && !joint.marker)
            .map(|(index, _)| index)
    }

    /// How many joints the rig has.
    #[must_use]
    pub fn len(&self) -> usize {
        self.joints.len()
    }

    /// Whether the rig has no joints.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.joints.is_empty()
    }

    /// The bone leading into `joint`, as `(start, end)` positions.
    ///
    /// The root has no bone, so its segment is the single point it occupies.
    #[must_use]
    pub fn bone(&self, joint: usize) -> (Vec3, Vec3) {
        let here = self.joints[joint];
        match here.parent {
            Some(parent) => (self.joints[parent].position, here.position),
            None => (here.position, here.position),
        }
    }

    /// The radii at each end of the bone leading into `joint`.
    #[must_use]
    pub fn bone_radii(&self, joint: usize) -> (f32, f32) {
        let here = self.joints[joint];
        match here.parent {
            Some(parent) => (self.joints[parent].radius, here.radius),
            None => (here.radius, here.radius),
        }
    }

    /// The bone nearest `point`, and where on it the nearest spot lies.
    ///
    /// Only bones the body is actually made of. This answers "what part of the
    /// body lies under this point", which everything that measures a surface
    /// asks, and a
    /// joint with no geometry behind it has no answer to give. A face rig would
    /// otherwise put a dozen bones inside the skull and win every one of those
    /// queries.
    ///
    /// Markers are left out for that reason: a jaw's bone runs through the
    /// middle of the skull, nearer to most of the face than any bone the head
    /// is made of.
    #[must_use]
    pub fn nearest_bone(&self, point: Vec3) -> BoneHit {
        self.nearest_bone_where(point, |_| true)
    }

    /// [`Self::nearest_bone`] among the surfaced joints `keep` accepts: a
    /// beast's coat asks for the trunk's grain at a texel a leg is nearer
    /// to (#376).
    pub(crate) fn nearest_bone_where(&self, point: Vec3, keep: impl Fn(usize) -> bool) -> BoneHit {
        let mut best = BoneHit {
            joint: self.surfaced().find(|&joint| keep(joint)).unwrap_or(0),
            distance: f32::INFINITY,
            radius: 1.0,
            closest: point,
        };
        for joint in self.surfaced().filter(|&joint| keep(joint)) {
            let (start, end) = self.bone(joint);
            let (start_radius, end_radius) = self.bone_radii(joint);
            let axis = end - start;
            let along = if axis.length_squared() <= f32::EPSILON {
                0.0
            } else {
                ((point - start).dot(axis) / axis.length_squared()).clamp(0.0, 1.0)
            };
            let closest = start + axis * along;
            let distance = point.distance(closest);
            if distance < best.distance {
                best = BoneHit {
                    joint,
                    distance,
                    radius: start_radius + (end_radius - start_radius) * along,
                    closest,
                };
            }
        }
        best
    }

    /// Joints belonging to `zone`, in hierarchy order.
    #[must_use]
    pub fn in_zone(&self, zone: Zone) -> Vec<usize> {
        self.joints
            .iter()
            .enumerate()
            .filter(|(_, joint)| joint.zone == zone)
            .map(|(index, _)| index)
            .collect()
    }

    /// The joints of the trunk itself, from the pelvis to the withers, in hierarchy
    /// order.
    ///
    /// **Not the three zones**, on a body something grows on: what hangs on a trunk
    /// or at the foot of a neck - a wing, a hackle, a further head - has the
    /// trunk's zone and comes after it, so the last joint of the chest's zone is a
    /// feather. Everything that measures the trunk or asks how it stands reads this.
    pub fn trunk(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        (0..self.joints.len()).filter(|&joint| self.is_trunk(joint))
    }

    /// Whether `joint` is one of [`Self::trunk`]'s.
    #[must_use]
    pub fn is_trunk(&self, joint: usize) -> bool {
        let own = &self.joints[joint];
        matches!(own.zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest)
            && own.role.deforms()
            && !own.marker
    }

    /// The last joint of the trunk itself, where the neck begins: see
    /// [`Self::trunk`].
    #[must_use]
    pub fn withers(&self) -> Option<usize> {
        self.trunk()
            .rfind(|&joint| self.joints[joint].zone == Zone::Chest)
    }

    /// The body's own tail, root to tip: its tail zone's joints but the
    /// wings' (#425).
    ///
    /// **Not the tail zone**, on a bird: its fan's two edge joints are zoned
    /// as the tail they grow from and attached after the bony stub, so the
    /// zone reads the stub's five joints and then two edges at the rump, and
    /// its last joint is not the tip. Everything that drives or measures a
    /// tail as a chain - its tip, a turn shared along it, each joint and the
    /// next - reads this. On every other body it is the zone, joint for joint.
    #[must_use]
    pub fn tail(&self) -> Vec<usize> {
        let mut joints = self.in_zone(Zone::Tail);
        if let Some(wings) = &self.wings {
            joints.retain(|&joint| !wings.owns(joint));
        }
        joints
    }

    /// The joints that deform a limb's extremity, in hierarchy order.
    ///
    /// **Not the same as the extremity zone**, and the difference is the whole
    /// reason this exists. A joint deforms the bones *leaving* it, so a leaf
    /// joint holds no body surface at all: on a foot meshed as ankle, ball and
    /// toe the toe holds nothing, and a heel hung off the ankle as a leaf would
    /// hold nothing either — its surface is deformed by the **ankle**, the joint
    /// whose bone runs out to it. The joint the extremity hangs from is
    /// therefore part of the foot as far as anything reading the binding is
    /// concerned, and it is included here.
    ///
    /// The reference mannequins are bound the same way for the same reason:
    /// their rig has no heel bone at all, so their entire heel is held by the
    /// joint they call `foot_l`. Selecting a foot from [`Zone::Extremity`] alone
    /// drops the heel and then reports that the foot has not got one.
    ///
    /// **A wing's own joints are left out** (#421, the end review). A bat's
    /// digits, a glider's spars and a bird's feathers take the zone of the arm
    /// they grow from, and none of them is the foot: folded back along a bat's
    /// forearm, its digits read to the gait as a heel half a metre long, and
    /// the last of them as the tip a prop is held at. See
    /// [`crate::wing::Wings::joints`].
    ///
    /// Returns an empty vector for a limb this body does not have.
    #[must_use]
    pub fn extremity_joints(&self, limb: Limb) -> Vec<usize> {
        let mut joints = self.foot_zone(limb);
        if let Some(&first) = joints.first()
            && let Some(parent) = self.joints[first].parent
            && !joints.contains(&parent)
        {
            joints.insert(0, parent);
        }
        joints
    }

    /// How far a limb's extremity reaches behind and ahead of its contact
    /// joint, along `along`, on the rig at rest.
    ///
    /// **The crate's notion of how long a foot is.** Without one,
    /// [`crate::anim::gait`] could only stand in the stride's own toe
    /// clearance, which is the right order of magnitude and the wrong quantity
    /// — 85 mm against this body's 257. A gait needs the real one twice over.
    /// It cannot
    /// choose how finely to probe ground a foot is about to swing over without
    /// knowing what the foot spans, because a foot bridges anything narrower
    /// than itself; and it cannot tell whether a swing clears a step without
    /// knowing how far in front of the joint it seats the toe actually is.
    ///
    /// **From [`Self::extremity_joints`] and not from [`Zone::Extremity`]**, so
    /// the heel is in it. On this plan, and on the reference mannequins, the
    /// rearmost part of a foot hangs off the ankle rather than off a heel joint
    /// of its own; the zone list starts past that and reports a foot with no
    /// back to it at all. This plan happens to carry a heel joint in the zone,
    /// so the two lists agree on it and the choice costs nothing here; the
    /// reference mannequins are the case it is made for.
    ///
    /// Measured to the joints, which is a little short of the sole: the surface
    /// hangs off each joint by its own radius, and a body walking is judged on
    /// the sole. Both figures are honest and this is the conservative one —
    /// a shorter foot probes more finely and clears less eagerly.
    ///
    /// Returns `None` for a limb this body has not got, and `(0.0, 0.0)` for one
    /// whose extremity is a single joint, which has no length to speak of.
    #[must_use]
    pub fn extremity_extent(&self, limb: Limb, along: Vec3) -> Option<(f32, f32)> {
        let along = along.normalize_or_zero();
        let joints = self.extremity_joints(limb);
        let &contact = self.foot_zone(limb).first()?;
        if along == Vec3::ZERO {
            return Some((0.0, 0.0));
        }
        let seat = self.joints[contact].position;
        Some(
            joints
                .into_iter()
                .fold((0.0f32, 0.0f32), |(behind, ahead), joint| {
                    let along = (self.joints[joint].position - seat).dot(along);
                    (behind.max(-along), ahead.max(along))
                }),
        )
    }

    /// The joints in `limb`'s extremity zone that are its own: all of them,
    /// but for the joints a wing added there ([`Self::extremity_joints`]).
    fn foot_zone(&self, limb: Limb) -> Vec<usize> {
        let mut joints = self.in_zone(Zone::Extremity(limb));
        if let Some(wings) = &self.wings {
            joints.retain(|&joint| !wings.owns(joint));
        }
        joints
    }

    /// The joint `limb` hangs from: its first upper-limb joint, a person's
    /// shoulder or hip - or, on a limb whose upper bones lie inside the trunk
    /// as markers (#374), the last of them, the shoulder or the hip joint a
    /// beast's leg swings from, rather than the top of its shoulder blade.
    /// What a prop at a shoulder or a hip rides, and where it sits.
    pub(crate) fn limb_root(&self, limb: Limb) -> Option<usize> {
        let upper = self.in_zone(Zone::UpperLimb(limb));
        upper
            .iter()
            .rev()
            .find(|&&joint| self.joints[joint].marker)
            .or_else(|| upper.first())
            .copied()
    }

    /// The three joints an [`crate::anim::ik::two_bone`] solve needs for `limb`.
    ///
    /// Returns `[root, mid, tip]` — hip, knee, ankle, or shoulder, elbow, wrist —
    /// or `None` if the body does not articulate that limb far enough to solve.
    ///
    /// The tip is the last joint *above* the extremity where a limb has enough
    /// of them, so a biped solves to its ankle and lets the foot hang off it. A
    /// quadruped's leg has one segment fewer, so its extremity is the tip. Both
    /// are handled by taking whatever the limb has and topping up from the end,
    /// rather than by assuming a particular anatomy.
    #[must_use]
    pub fn limb_chain(&self, limb: Limb) -> Option<[usize; 3]> {
        // Kept as it goes rather than listed and cut: a walking body asks for
        // its legs' chains hundreds of times a frame (#576).
        let mut chain = [0; 3];
        let mut found = 0;
        let mut follow = |zone: Zone| {
            for (index, joint) in self.joints.iter().enumerate() {
                if joint.zone == zone {
                    chain = [chain[1], chain[2], index];
                    found += 1;
                }
            }
            found
        };
        follow(Zone::UpperLimb(limb));
        if follow(Zone::LowerLimb(limb)) < 3 {
            follow(Zone::Extremity(limb));
        }
        (found >= 3).then_some(chain)
    }

    /// The limbs this body stands on (#419): the ones its plan declares
    /// ([`crate::Anatomy::legs`]) that end in an extremity here.
    ///
    /// **Declared, never counted**, so a limb that hangs low at rest - a wing's
    /// drooping tip - is not a leg however low it hangs. A rig from before legs
    /// were declared, an older build's sent across a worker boundary, declares
    /// none, and is read as every rig was: by its rest pose, every limb whose
    /// extremity rests within a quarter of the body's height of the lowest.
    /// That rule gets a person and a beast right, and nothing a plan builds now
    /// relies on it.
    #[must_use]
    pub fn legs(&self) -> crate::plan::Legs {
        let Some(declared) = self.anatomy.legs else {
            return self.resting_extremities().into_iter().collect();
        };
        declared
            .iter()
            .filter(|&limb| {
                self.joints
                    .iter()
                    .any(|joint| joint.zone == Zone::Extremity(limb))
            })
            .collect()
    }

    /// The limbs this body stands on, in [`Limb::ALL`]'s order: [`Self::legs`].
    ///
    /// What the gait steps, a rest kneels and the ground plants, and what
    /// tells the end of a limb a foot from a hand.
    #[must_use]
    pub fn ground_contacts(&self) -> Vec<Limb> {
        self.legs().iter().collect()
    }

    /// Whether this body stands on four legs: what every pass that moves a
    /// quadruped otherwise from a biped asks (#419), of [`Self::legs`].
    #[must_use]
    pub fn four_legged(&self) -> bool {
        self.legs().len() == 4
    }

    /// Whether this is an animal that stands on its hind legs with its trunk level,
    /// a tyrannosaurus and its kind: it goes as a beast does on the legs it has,
    /// and carries the rest over them (`anim::strider`).
    ///
    /// Neither a person, who has no way of going of a kind's, nor a bird, which has
    /// its own.
    #[must_use]
    pub fn strides(&self) -> bool {
        self.way.is_some() && self.legs() == crate::plan::Legs::HIND
    }

    /// Whether it stands as an animal does, on four legs or on two under a level
    /// trunk.
    #[must_use]
    pub fn stands_as_beast(&self) -> bool {
        self.four_legged() || self.strides()
    }

    /// Limbs whose extremity rests near the ground: how legs were found before
    /// a plan declared them, and how they still are on a rig that declares
    /// none ([`Self::legs`]).
    pub(crate) fn resting_extremities(&self) -> Vec<Limb> {
        let extremities: Vec<(Limb, f32)> = Limb::ALL
            .into_iter()
            .filter_map(|limb| {
                let joint = *self.in_zone(Zone::Extremity(limb)).first()?;
                Some((limb, self.joints[joint].position.y))
            })
            .collect();

        let Some(lowest) = extremities
            .iter()
            .map(|(_, y)| *y)
            .fold(None, |acc: Option<f32>, y| {
                Some(acc.map_or(y, |a| a.min(y)))
            })
        else {
            return Vec::new();
        };
        // A quarter of the body's height of slack: enough that four legs of
        // slightly different length all count, far too little for a T-posed
        // biped's hands to.
        let slack = self.extent() * 0.25;

        extremities
            .into_iter()
            .filter(|(_, y)| *y - lowest <= slack)
            .map(|(limb, _)| limb)
            .collect()
    }

    /// A point the middle joint of `limb` should bend toward.
    ///
    /// Every two-bone solve needs one, because the bend plane is undetermined
    /// whenever the limb is straight. Callers were inventing it, and all of them
    /// invented the same forward direction — right for a knee, backwards for
    /// everything else that can be solved.
    ///
    /// **The rest pose answers it wherever the rest pose has an opinion.** A
    /// body plan that builds a limb with a bend in it has already said which way
    /// that limb folds, and reading it is strictly better than any rule about
    /// limb names: it is measured from the body in hand rather than assumed
    /// about bodies in general, and a plan nobody has written yet gets it right
    /// for free. Measured on the plans that exist, a quadruped's fore and hind
    /// limbs *both* fold backward — the carpus and the hock — which is exactly
    /// the case a fore-versus-hind rule gets wrong.
    ///
    /// **Only a straight limb needs the fallback, and then it is anatomy:** fore
    /// folds back, hind folds forward. Every limb of the humanoid plan is dead
    /// straight at rest — the arms by design, an A-pose being what it is, and
    /// the legs because the plan puts hip, knee and ankle on one line — so this
    /// is the branch a biped always takes.
    ///
    /// Returns `None` for a limb this body does not articulate far enough to
    /// solve.
    #[must_use]
    pub fn bend_pole(&self, limb: Limb) -> Option<Vec3> {
        let chain = self.limb_chain(limb)?;
        let [root, mid, tip] = chain.map(|joint| self.joints[joint].position);

        // How far the middle joint stands off the line from root to tip: the
        // bend the plan built in, if it built one.
        let line = (tip - root).normalize_or(landmark::UP);
        let offset = mid - root;
        let bend = offset - line * offset.dot(line);

        // Half a percent of the body's height. Below that it is arithmetic
        // noise rather than an articulation — the humanoid's limbs measure
        // exactly zero, and the quadruped's smallest genuine bend is six times
        // this.
        let toward = if bend.length() > self.extent() * 0.005 {
            bend.normalize()
        } else if limb.is_fore() {
            -landmark::FORWARD
        } else {
            landmark::FORWARD
        };
        // Anchored at the chain's root and thrown a body's length out, so the
        // direction survives the limb swinging about underneath it.
        Some(root + toward * self.extent())
    }

    /// How far a limb can reach: the sum of the bones an IK solve controls.
    ///
    /// The straight-line distance to the extremity is the wrong measure twice
    /// over — it stops short of the bones' true extent when the limb rests bent,
    /// and it includes the foot, which hangs off the chain rather than being part
    /// of it. Summing the chain's bones is what a solver can actually deliver.
    #[must_use]
    pub fn limb_reach(&self, limb: Limb) -> Option<f32> {
        let chain = self.limb_chain(limb)?;
        let joint = |index: usize| self.joints[chain[index]].position;
        Some(joint(0).distance(joint(1)) + joint(1).distance(joint(2)))
    }

    /// Vertical extent of the rig's rest pose, in metres.
    #[must_use]
    pub fn extent(&self) -> f32 {
        let (low, high) = self.joints.iter().fold((f32::MAX, f32::MIN), |acc, joint| {
            (acc.0.min(joint.position.y), acc.1.max(joint.position.y))
        });
        (high - low).max(f32::EPSILON)
    }

    /// Named anchors for fitting hats, garments, and other attachments.
    #[must_use]
    pub fn landmarks(&self) -> Landmarks {
        Landmarks::from_rig(self)
    }

    /// Joints whose zone satisfies `predicate`, in hierarchy order.
    ///
    /// The general form of a semantic query — "every ground contact", "every
    /// grasper" — which is how motion gets described without naming bones.
    #[must_use]
    pub fn query(&self, predicate: impl Fn(Zone) -> bool) -> Vec<usize> {
        self.joints
            .iter()
            .enumerate()
            .filter(|(_, joint)| predicate(joint.zone))
            .map(|(index, _)| index)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::{Archetype, BodyPlan, HumanoidParams, Limb};

    /// #419: a role a newer build added reads as a deforming joint, bare or
    /// carrying content, through both codecs a sent body crosses by.
    #[cfg(feature = "serde-avatar")]
    #[test]
    fn every_role_reads_back_and_one_this_build_does_not_know_deforms() {
        use crate::tolerant::{round_trips, through_both, unknowns};
        round_trips(&[
            Role::Deform,
            Role::Helper,
            Role::Spring,
            Role::Facial,
            Role::Digit,
        ]);
        for unknown in unknowns() {
            assert_eq!(through_both::<Role>(&unknown), Role::Deform, "{unknown}");
        }
    }

    /// #419: every person and beast stands on the legs its plan declares, and
    /// they are the legs the rest pose counted before there was a declaration -
    /// over rolls of both plans, every family and every cross - so no body
    /// moved when the count gave way to it.
    #[test]
    fn the_declared_legs_are_the_ones_the_rest_pose_counted() {
        let mut rigs = Vec::new();
        for seed in 0..48 {
            for archetype in [
                Archetype::Humanoid(HumanoidParams::default()),
                Archetype::Animal(crate::animal::named("wolf")),
            ] {
                let record = crate::AvatarRecord::rolled("Legs", archetype, seed);
                rigs.push(Rig::from_skeleton(&record.skeleton()).expect("rigs"));
            }
        }
        for rig in &rigs {
            let counted: crate::Legs = rig.resting_extremities().into_iter().collect();
            assert_eq!(rig.anatomy.legs.map(|legs| legs == counted), Some(true));
            assert_eq!(rig.legs(), counted);
            assert_eq!(rig.four_legged(), !rig.anatomy.hands);
        }
    }

    /// #419: a limb that hangs low is not a leg unless the plan says it is -
    /// the wing whose tip droops to the ground - and a rig from before legs
    /// were declared still counts them off its rest pose.
    #[test]
    fn a_limb_that_hangs_low_is_no_leg_unless_it_is_declared() {
        let mut rig = Rig::from_skeleton(
            &crate::animal::named("wolf").skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        assert_eq!(rig.ground_contacts(), Limb::ALL.to_vec());
        // Every fore limb low enough to count, declared a biped's.
        rig.anatomy.legs = Some(crate::Legs::HIND);
        assert_eq!(rig.ground_contacts(), vec![Limb::HindLeft, Limb::HindRight]);
        assert!(!rig.four_legged());
        // Declared nothing, it is counted: all four, as before.
        rig.anatomy.legs = None;
        assert_eq!(rig.ground_contacts(), Limb::ALL.to_vec());
        assert!(rig.four_legged());
        // A declared leg with no extremity on this rig is no contact.
        rig.anatomy.legs = Some(crate::Legs::ALL);
        for joint in &mut rig.joints {
            if joint.zone == Zone::Extremity(Limb::ForeLeft) {
                joint.zone = Zone::LowerLimb(Limb::ForeLeft);
            }
        }
        assert_eq!(rig.ground_contacts().len(), 3);
        assert!(!rig.four_legged());
    }

    #[test]
    fn a_foot_has_a_length_and_it_runs_the_way_the_foot_points() {
        // A gait needs a foot's real length (#259), to choose how finely to
        // probe ground it is about to swing over, and to know whether a swing
        // that clears a riser with the joint it seats also clears it with the
        // toe out in front.
        let avatar = crate::Avatar::build_for_shape(&crate::AvatarRecord::default())
            .expect("the default record builds");
        let rig = &avatar.rig;
        let (behind, ahead) = rig
            .extremity_extent(Limb::HindRight, Vec3::Z)
            .expect("a biped has a hind foot");
        // Against the skin on the ground: the toes run on past their joint.
        let (heel, toe) = avatar
            .parts
            .body
            .positions
            .iter()
            .filter(|at| at.y < 0.05)
            .fold((f32::MAX, f32::MIN), |(low, high), at| {
                (low.min(at.z), high.max(at.z))
            });
        let share = (behind + ahead) / (toe - heel);
        println!("the joints span {share:.3} of a foot {} m long", toe - heel);
        assert!(
            (0.75..=1.0).contains(&share),
            "the foot's joints span {share} of its skin"
        );
        // Mostly in front of the joint being seated, and not entirely: the toe
        // is the part that drags through a riser.
        assert!(
            ahead > behind * 4.0 && behind > 0.005,
            "the foot reached {:.0} mm ahead of its contact and {:.0} mm behind",
            ahead * 1000.0,
            behind * 1000.0,
        );

        // **Along the direction asked for and not along the foot**, because a
        // body shuffling sideways swings its feet across their own width. A
        // foot is long one way and narrow the other and the number has to know
        // which was wanted.
        let (across_back, across_ahead) = rig
            .extremity_extent(Limb::HindRight, Vec3::X)
            .expect("a biped has a hind foot");
        assert!(
            across_back + across_ahead < (behind + ahead) / 3.0,
            "the foot read {:.0} mm across against {:.0} mm along",
            (across_back + across_ahead) * 1000.0,
            (behind + ahead) * 1000.0,
        );

        // A body that has not got the limb is asked and says so, rather than
        // answering zero — which a caller would take for a foot with no length.
        let quadruped = Rig::from_skeleton(
            &crate::animal::named("wolf").skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        assert!(
            quadruped
                .extremity_extent(Limb::HindRight, Vec3::Z)
                .is_some()
        );
        let legless =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        assert_eq!(
            legless.extremity_extent(Limb::HindRight, Vec3::ZERO),
            Some((0.0, 0.0)),
            "a direction with no direction in it has no span to report"
        );
    }

    #[test]
    fn joints_come_out_parent_before_child() {
        let rig =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        for (index, joint) in rig.joints.iter().enumerate() {
            if let Some(parent) = joint.parent {
                assert!(parent < index, "joint {index} precedes its parent {parent}");
            }
        }
        assert_eq!(rig.joints[0].parent, None, "exactly one root, first");
        assert_eq!(rig.joints.iter().filter(|j| j.parent.is_none()).count(), 1);
    }

    #[test]
    fn no_marker_bone_answers_a_surface_query() {
        // The contract `nearest_bone`'s own docstring states, held as a test
        // for the first time (#136). It was true by luck until #134 added the
        // jaw's markers, and then false for six weeks over 6,425 of 8,965 body
        // vertices — with nothing to notice, because the two callers that read
        // more than the hit's zone assert nothing. Every joint the face rig
        // adds inside the skull (#118: brows, lids, mouth corners) is another
        // chance to break it the same way, which is why the guard goes in now
        // rather than after.
        //
        // Sampled at the CAGE's nodes rather than at a built mesh's vertices:
        // this module knows nothing about meshing, and the failure is a bone
        // winning points near the skull, which the cage's own head nodes sit
        // among.
        let skeleton = HumanoidParams::default().skeleton(&crate::Composites::default());
        let rig = Rig::from_skeleton(&skeleton).expect("rigs");
        assert!(
            rig.joints.iter().any(|joint| joint.marker),
            "this body has no markers, so the test would pass vacuously"
        );
        for node in &skeleton.nodes {
            for offset in [
                Vec3::ZERO,
                Vec3::new(node.radius, 0.0, 0.0),
                Vec3::new(0.0, 0.0, node.radius),
            ] {
                let hit = rig.nearest_bone(node.position + offset);
                assert!(
                    !rig.joints[hit.joint].marker,
                    "a marker bone answered for a point at {:?}: it has no surface to answer with",
                    node.position + offset
                );
            }
        }
    }

    #[test]
    fn a_body_roots_at_its_pelvis() {
        for archetype in [
            Archetype::Humanoid(HumanoidParams::default()),
            Archetype::Animal(crate::animal::named("wolf")),
        ] {
            let rig = Rig::from_skeleton(&archetype.skeleton(&crate::Composites::default()))
                .expect("rigs");
            assert_eq!(
                rig.joints[0].zone,
                Zone::Pelvis,
                "{} should root at the pelvis",
                archetype.name()
            );
        }
    }

    #[test]
    fn every_node_becomes_exactly_one_joint() {
        let skeleton = crate::animal::named("wolf").skeleton(&crate::Composites::default());
        let rig = Rig::rooted_at(&skeleton, 0).expect("rigs");
        assert_eq!(rig.len(), skeleton.nodes.len());

        let mut nodes: Vec<u32> = rig
            .joints
            .iter()
            .map(|j| j.node.expect("a joint from a skeleton came from a node"))
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        assert_eq!(nodes.len(), skeleton.nodes.len());
    }

    /// A rig with a three-link spring chain hanging off the head, of the kind
    /// hair or an ear would want, and the head joint it hangs from.
    fn with_a_spring_chain() -> (Rig, usize, Vec<usize>) {
        let mut rig =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        let head = *rig.in_zone(Zone::Head).first().expect("a head");
        let mut chain = Vec::new();
        let mut parent = head;
        for link in 1..=3 {
            // Hung out to the side and downward, well inside the body's reach,
            // so that if the skin did bind to these it would certainly show.
            let at = rig.joints[head].position + Vec3::new(0.04 * link as f32, -0.02, 0.0);
            parent = rig
                .attach(parent, at, Role::Spring)
                .expect("the head exists");
            chain.push(parent);
        }
        (rig, head, chain)
    }

    #[test]
    fn an_attached_joint_hangs_off_its_parent_in_order() {
        let (mut rig, head, chain) = with_a_spring_chain();
        assert_eq!(rig.joints[chain[0]].parent, Some(head));
        for (index, &joint) in chain.iter().enumerate() {
            assert!(
                rig.joints[joint].parent.expect("attached") < joint,
                "attaching broke parent-before-child at {joint}"
            );
            assert_eq!(rig.joints[joint].role, Role::Spring);
            assert_eq!(rig.joints[joint].node, None, "link {index} claims a node");
            // The zone comes down the chain from the head it hangs off.
            assert_eq!(rig.joints[joint].zone, Zone::Head);
        }
        assert_eq!(rig.attach(rig.len(), Vec3::ZERO, Role::Helper), None);
    }

    #[test]
    fn the_body_does_not_bind_to_a_joint_it_has_no_geometry_for() {
        // The whole issue. A rig that carries hair, a face or a prop socket has
        // joints with no capsule behind them, and the body's own surface has to
        // ignore every one — silently binding to them attaches a patch of skin
        // to something that was never meant to move it.
        use crate::cage::{CageConfig, build_cage};
        use crate::rig::skin;
        use crate::subdiv::catmull_clark;

        let skeleton = HumanoidParams::default().skeleton(&crate::Composites::default());
        let mesh = catmull_clark(
            &build_cage(&skeleton, &CageConfig::default()).expect("meshes"),
            1,
        );
        let plain = Rig::from_skeleton(&skeleton).expect("rigs");
        let (sprung, _, chain) = with_a_spring_chain();

        let before = skin::bind(&mesh, &plain, &SkinConfig::default());
        let after = skin::bind(&mesh, &sprung, &SkinConfig::default());
        assert_eq!(
            before, after,
            "adding joints the body is not made of changed how it is skinned"
        );
        for vertex in &after.vertices {
            for influence in vertex {
                assert!(
                    !chain.contains(&(influence.joint as usize)),
                    "a body vertex was bound to a spring bone"
                );
            }
        }
        assert!(
            after.is_normalized(1e-4),
            "the weights stopped summing to one"
        );
    }

    #[test]
    fn a_joint_with_no_geometry_never_wins_a_surface_query() {
        // nearest_bone answers "what part of the body is under this point", and
        // a face rig would otherwise put a dozen bones inside the skull and win
        // that question at every vertex of the head.
        let (rig, head, chain) = with_a_spring_chain();
        for &joint in &chain {
            let at = rig.joints[joint].position;
            assert_ne!(
                rig.nearest_bone(at).joint,
                joint,
                "a spring bone answered for the point it sits on"
            );
        }
        // And the answer is the one it was before the chain was hung there.
        let plain =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        let probe = rig.joints[head].position + Vec3::new(0.04, -0.02, 0.0);
        assert_eq!(
            rig.nearest_bone(probe).joint,
            plain.nearest_bone(probe).joint
        );
    }

    #[test]
    fn an_attached_joint_is_still_posed_like_any_other() {
        // The role says who may bind to a joint, not how it moves. A spring
        // chain that did not follow the head would be useless for the thing it
        // exists for.
        use crate::anim::Pose;
        use glam::Quat;

        let (rig, head, chain) = with_a_spring_chain();
        let rest = Pose::rest(&rig).forward(&rig);
        for &joint in &chain {
            assert!(rest.positions[joint].distance(rig.joints[joint].position) < 1e-5);
        }

        let mut pose = Pose::rest(&rig);
        pose.rotations[head] = Quat::from_rotation_z(0.6);
        let turned = pose.forward(&rig);
        for &joint in &chain {
            assert!(
                turned.positions[joint].distance(rest.positions[joint]) > 0.005,
                "a spring bone did not follow the head it hangs from"
            );
        }
    }

    #[test]
    fn semantic_queries_find_limbs_without_naming_bones() {
        let rig =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");

        // Asked as LIMBS, not as nodes. A hind extremity is a chain now — ball
        // and toe — so counting nodes counts the foot's own joints and answers
        // four (#111). What this test is about is that the query finds the right
        // limbs without naming a bone, and that is unchanged.
        let contacts = rig.query(|zone| matches!(zone, Zone::Extremity(limb) if !limb.is_fore()));
        let standing: std::collections::BTreeSet<_> = contacts
            .iter()
            .filter_map(|&joint| match rig.joints[joint].zone {
                Zone::Extremity(limb) => Some(limb),
                _ => None,
            })
            .collect();
        assert_eq!(standing.len(), 2, "a biped stands on two feet");

        let graspers = rig.query(|zone| matches!(zone, Zone::Extremity(limb) if limb.is_fore()));
        assert_eq!(graspers.len(), 2, "and has two hands");

        // Skull and crown, which a head needs to have a dome, plus the jaw's
        // pivot and tip (#134), the two brow markers (#215) and the two mouth
        // corners (#216) — rig-only markers, so they are joints here and
        // nothing in the cage. Anything that wants THE head joint takes the
        // first, which is the skull.
        assert_eq!(rig.in_zone(Zone::Head).len(), 8);
        assert_eq!(rig.in_zone(Zone::UpperLimb(Limb::ForeLeft)).len(), 2);
    }

    /// #576: a limb's chain is the end of what its bones list, foot and all
    /// only where the leg alone is too short, on every kind of body.
    #[test]
    fn a_limbs_chain_is_the_last_three_of_its_bones() {
        let bodies = [
            Archetype::Humanoid(HumanoidParams::default()),
            Archetype::Animal(crate::animal::named("wolf")),
            Archetype::Animal(crate::animal::named("raven")),
        ];
        for body in bodies {
            let rig =
                Rig::from_skeleton(&body.skeleton(&crate::Composites::default())).expect("rigs");
            for limb in Limb::ALL {
                let mut bones = rig.in_zone(Zone::UpperLimb(limb));
                bones.extend(rig.in_zone(Zone::LowerLimb(limb)));
                if bones.len() < 3 {
                    bones.extend(rig.in_zone(Zone::Extremity(limb)));
                }
                let listed = bones.last_chunk::<3>().copied();
                assert_eq!(rig.limb_chain(limb), listed, "{limb:?}");
            }
        }
        let mut handless =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        let [_, elbow, _] = handless.limb_chain(Limb::ForeLeft).expect("an arm");
        handless.joints.truncate(elbow);
        assert_eq!(handless.limb_chain(Limb::ForeLeft), None);
    }

    #[test]
    fn a_quadruped_stands_on_four_feet() {
        let rig = Rig::from_skeleton(
            &crate::animal::named("wolf").skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        assert_eq!(rig.ground_contacts().len(), 4);
        // A pad and toes a foot since #366, and a tail of five nodes.
        let feet = rig.query(|zone| matches!(zone, Zone::Extremity(_)));
        assert_eq!(feet.len(), 8);
        assert_eq!(rig.in_zone(Zone::Tail).len(), 5);
    }

    #[test]
    fn bones_run_from_parent_to_child() {
        let rig =
            Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
                .expect("rigs");
        let (start, end) = rig.bone(0);
        assert_eq!(start, end, "the root has no bone, only a position");

        let child = rig.joints.iter().position(|j| j.parent == Some(0)).unwrap();
        let (start, end) = rig.bone(child);
        assert_eq!(start, rig.joints[0].position);
        assert_eq!(end, rig.joints[child].position);
    }

    #[test]
    fn a_bad_root_is_reported() {
        let skeleton = HumanoidParams::default().skeleton(&crate::Composites::default());
        assert!(matches!(
            Rig::rooted_at(&skeleton, 999),
            Err(RigError::RootOutOfRange { root: 999, .. })
        ));
    }

    #[test]
    fn a_detached_island_is_reported() {
        use crate::skeleton::Node;

        let mut skeleton = HumanoidParams::default().skeleton(&crate::Composites::default());
        let a = skeleton.add_node(Node::new(Vec3::new(9.0, 9.0, 9.0), 0.1));
        let b = skeleton.add_node(Node::new(Vec3::new(9.0, 9.5, 9.0), 0.1));
        skeleton.connect(a, b);

        match Rig::rooted_at(&skeleton, 0) {
            Err(RigError::Disconnected { unreachable, .. }) => {
                assert_eq!(unreachable, vec![a, b]);
            }
            other => panic!("expected a disconnection report, got {other:?}"),
        }
    }
}
