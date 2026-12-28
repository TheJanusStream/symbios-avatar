//! # symbios-avatar
//!
//! **Parametric humanoid and creature bodies from records of a few kilobytes.**
//!
//! symbios-avatar grows game-ready character geometry from small parameter
//! records. Creatures come from code alone; people from one human figure the
//! crate carries, which derives from Google's GNM (Apache-2.0, see
//! `assets/NOTICE-GNM.md`). It is the engine-agnostic half of the pair;
//! `bevy_symbios_avatar` binds it to Bevy.
//!
//! ## Pipeline
//!
//! ```text
//! Skeleton  ──►  control cage  ──►  Catmull-Clark  ──►  render mesh
//! (capsules)     (quad-dominant)    (smooth, all-quad)
//! ```
//!
//! The [`Skeleton`] is a graph of key balls. [`build_cage`] sweeps eight-point
//! rings along its limbs and hulls its joints into a closed, quad-dominant
//! control cage with edge loops that follow the body. [`catmull_clark`] then
//! smooths that cage into the surface a character actually deforms with.
//!
//! Humanoids and creatures are the same machinery: only the graph differs.
//!
//! Every stage is public, but [`Avatar::build`] is the one recipe: it takes an
//! [`AvatarRecord`] and returns merged skinned meshes grouped by material, a
//! painted skin atlas, the rig they are bound to, and the bill ([`Budget`]).
//!
//! ## Example
//!
//! ```rust
//! use symbios_avatar::{BODY_SUBDIVISIONS, CageConfig, build_cage, catmull_clark, demo};
//!
//! // A mesher fixture with no zones — see [`demo`]. For a finished body —
//! // face, skin atlas, rig, hair, outfit — build an [`Avatar`] from an
//! // [`AvatarRecord`] instead; `Avatar::build` is the one recipe.
//! let skeleton = demo::humanoid();
//! let cage = build_cage(&skeleton, &CageConfig::default())?;
//! let body = catmull_clark(&cage, BODY_SUBDIVISIONS);
//!
//! // The cage — and every subdivision of it — is a closed 2-manifold.
//! assert!(cage.is_closed_manifold());
//! assert!(body.is_closed_manifold());
//! assert_eq!(body.quad_fraction(), 1.0);
//! # Ok::<(), symbios_avatar::CageError>(())
//! ```
//!
//! ## Cargo features
//!
//! Both are off by default:
//!
//! * **`builtin-clips`** embeds the baked reference clips (`assets/clips.bin`,
//!   ~200 KiB) and turns on `ClipLibrary::builtin`. A development aid: the
//!   baked set is a comparison reference rather than a runtime motion source,
//!   and a consumer that would rather fetch the file at run time reads it with
//!   [`ClipLibrary::read`] and pays nothing here.
//! * **`serde-avatar`** makes a built [`Avatar`] serialisable, so one can
//!   cross a process or worker boundary. A round-tripped avatar is drawable,
//!   not rebuildable: it keeps its measured surface and its eyes, and drops
//!   the intermediates the build was made from.
//!
//! ## Design notes
//!
//! * **Joints are the hard part.** Where three or more limbs meet, the surface
//!   is built by hulling the limbs' socket rings and deleting the socket facets
//!   to leave openings the tubes plug into. Because the rings are *shared*, the
//!   result is watertight by construction rather than by stitching. See
//!   [`cage::build_cage`] for the two degeneracies that must be handled: flat
//!   socket fans and buried sockets.
//! * **Everything is deterministic.** The same skeleton always yields the same
//!   vertex layout, so a record round-trips to identical geometry and downstream
//!   caches stay valid.
//! * **Errors point at the skeleton.** [`CageError::SocketsOverlap`] and
//!   [`CageError::SocketNotOnHull`] name the limbs involved, because the fix is
//!   nearly always to widen a joint or spread its limbs rather than to retune
//!   the mesher.
//!
//! ## Where the numbers come from
//!
//! A person's shape is data: the figure and the directions it is moved in, from
//! GNM. Everything else is constants, several hundred numbers that together
//! decide what a body looks like. Each is tagged in its own docstring with one
//! of four provenances, and the tags are worth reading before changing anything.
//!
//! * **Looked up** — a published proportion, with the source named. There are
//!   few of these and they are the only numbers that mean anything outside this
//!   crate.
//! * **Derived** — computed from another constant, with the arithmetic written
//!   out so it can be re-run when what it depends on moves. A derived constant
//!   that does not show its working is indistinguishable from a guess.
//! * **Tuned by render** — chosen by building the body and looking at it.
//!   This is clean provenance, not an admission: a number honestly labelled
//!   this way is one nobody will later mistake for a measurement.
//! * **Unsourced** — carried from an early implementation and never checked
//!   against anything. Most of [`HumanoidParams`] is in this state.
//!
//! **The failure this exists to prevent is two wrong numbers that agree**: one
//! measured, the other fitted to it, and nothing about either to say which. The
//! other reason is the licence: a crate should be able to say where every number
//! in it came from.

#![cfg_attr(docsrs, feature(doc_cfg))]

/// The README's code blocks, compiled and run as doctests so they cannot
/// drift from the API the way un-checked examples always eventually do.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

pub mod anim;
pub mod animal;
pub mod avatar;
pub mod cage;
pub mod demo;
pub(crate) mod det;
pub mod dress;
pub mod extras;
pub mod extremity;
pub mod face;
pub mod gltf;
pub mod hair;
pub mod hull;
mod human;
pub mod mesh;
/// Hand-written `serde` impls for [`mesh::PolyMesh`]; see the module for why a
/// derived one is not good enough across a worker boundary.
#[cfg(feature = "serde-avatar")]
pub mod mesh_serde;
pub mod plan;
pub mod prim;
pub mod record;
pub mod retarget;
pub mod rig;
pub mod skeleton;
pub mod subdiv;
pub mod texture;
pub(crate) mod tolerant;
pub mod uv;
pub mod wing;

pub use anim::{
    Airborne, Carriage, Clip, ClipLibrary, Continuity, Curve, Driven, Driver, DriverConfig, Flight,
    FlightMode, Flown, Footholds, Footing, FootingConfig, Gait, Gaze, GazeConfig, Ground, Heading,
    Hold, Idle, IdleConfig, Idled, Inertializer, JointTrack, Key, Leap, Leapt, LibraryError, Play,
    Pose, PoseClip, Posed, Scale, Showing, Slot, Source, Space, Speed, Stride, Swim, Swum, Target,
    Track, Turn, Walk, Walked, contacts_in, look_at, plant_feet,
};
pub use avatar::{Avatar, AvatarConfig, AvatarMesh, Budget, MeshKind, Parts, VEIL_COVER};
pub use cage::{CageConfig, CageError, build_cage};
pub use dress::{GarmentParams, GarmentTexture, OutfitParams, SurfaceConfig};
pub use extras::Extra;
pub use extremity::Attached;
pub use face::{
    Aperture, Blink, Expression, EyeParams, Eyes, FaceParams, SaccadeConfig, Saccaded, Saccades,
    Talk, TalkConfig, Viseme,
};
pub use hair::{
    BrowStyle, ChinStyle, Cut, FlankStyle, FollicleParams, HairRecord, MoustacheStyle, Paint,
    PaintedHair, ScalpStyle, StrandMask, Tress, strand_mask,
};
pub use hull::{HullError, MAX_HULL_POINTS, convex_hull};
pub use human::hat::{Hat, HatLine};
pub use mesh::{ManifoldReport, PolyMesh};
pub use plan::{
    Anatomy, AnimalParams, Antlers, Archetype, BeastFeet, BeastHead, BodyPlan, Category, Coat,
    CoatChannel, CoatColours, CompositePriors, Composites, Family, Feet, FootKind, Fur, HeadKind,
    Horn, HumanoidParams, Legs, Limb, Nose, Ornament, OrnamentKind, Ornaments, Plumage,
    PlumagePattern, Pupil, QuadrupedParams, Toes, TrunkKind, WingedFamily, WingedFoot,
    WingedParams, Zone,
};
pub use record::{AvatarRecord, GENERATOR_VERSION, LockSet, ProfileRecord, ShareCodeError};
pub use rig::{
    Anchor, Beat, Build, Drape, Influence, Joint, Landmark, Landmarks, MAX_INFLUENCES, Moving,
    Outline, Panel, Rig, RigError, Role, SkinConfig, SkinWeights, Socket, Stirring, Surface,
};
pub use skeleton::{Chain, Node, NodeKind, Skeleton, SkeletonError};
pub use subdiv::catmull_clark;
/// The painted atlas an [`Avatar`] carries.
///
/// Re-exported because it is the type of a public field and a consumer cannot
/// otherwise name it without depending on `symbios-texture` at exactly the
/// version this crate pins.
pub use symbios_texture::generator::TextureMap;
pub use wing::{Drive, Gaits, Kinship, Stroke, WingParts, WingSide, Wings};

/// How many Catmull-Clark passes a body's cage gets.
///
/// One constant rather than a literal at every call site, because **anything
/// measuring the body's surface has to build it the way the body ships**: a
/// test that builds at a level of its own measures a head nobody renders, and
/// goes on passing when the shipped level moves underneath it.
///
/// The value is one because the cage's rings are eight-pointed, and the pair
/// moves together or not at all. Ring size governs how far a control cage sits
/// outside the surface it approximates, and an eight-point cage sits close
/// enough to its limit surface that a second pass is a smoothing of something
/// already smooth. Measured on the default body: 24,776 triangles at four
/// points and two passes, 43,196 at eight and two, and **15,862 at eight and
/// one**.
pub const BODY_SUBDIVISIONS: usize = 1;

/// Builds a body's surface from its skeleton, shaped and ready to bind.
///
/// The whole of it: cage, subdivision, and the head and the feet a capsule
/// graph cannot express, shaped onto what the plan declares. Kept as one call
/// because the shaping has to happen before anything is bound or unwrapped -
/// do it after and the skin weights, the texture charts and every attached
/// part are fitted to a head that no longer exists.
///
/// A person is not built this way: their body is a measured figure, and
/// [`Avatar::build`] is what stands it on its rig.
///
/// # Errors
///
/// Returns [`CageError`] if the skeleton cannot be meshed.
pub fn build_body(
    skeleton: &Skeleton,
    config: &CageConfig,
    subdivisions: usize,
) -> Result<PolyMesh, CageError> {
    let mut mesh = catmull_clark(&build_cage(skeleton, config)?, subdivisions);
    if let Ok(rig) = Rig::from_skeleton(skeleton) {
        // The head, onto the one its plan declares (#367).
        if let Some(head) = &skeleton.beast_head {
            mesh = face::beast::shape(&mesh, &rig, head);
        }
        // And the feet, onto the paws or hooves it declares.
        if let Some(feet) = &skeleton.beast_feet {
            mesh = extremity::beast::shape(&mesh, &rig, feet);
        }
    }
    Ok(mesh)
}

pub use texture::SkinParams;
pub use uv::{Chart, UvConfig, UvUnwrap, unwrap};

/// The vector and rotation types every public signature here is written in.
///
/// `Quat` is one of them because [`Pose::rotations`] is a public `Vec<Quat>`:
/// without this a consumer can be handed a pose and read it, but cannot write
/// one without taking a direct dependency on the exact `glam` version this
/// crate resolved to.
///
/// [`Pose::rotations`]: anim::Pose::rotations
pub use glam::{Quat, Vec2, Vec3};
