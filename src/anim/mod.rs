//! Making a body move.
//!
//! **Before touching any gait term, read `docs/locomotion-playbook.md`.** It
//! holds the target magnitudes a real walker measures, the craft vocabulary a
//! strip is judged in, and the method decisions of milestone #11
//! (reference-guided, strips-first) — every posture change cites the section
//! it acts on, and the precedent for why is recorded there: five verified
//! fixes once moved a render by nothing.
//!
//! Motion here is described by **goals** rather than by joint angles, because a
//! joint angle bakes in the skeleton it was authored on. A body whose
//! proportions come from a record has no fixed skeleton, so the only description
//! that survives is one phrased in terms of what the body is *doing*: this foot
//! is on the ground at this place, this hand is on that handle. Solvers turn
//! those goals into a pose for whatever body is actually present.
//!
//! [`Driver`] is the layer above all of them, and the one an application
//! wants: it decides which of them is running this frame, keeps the clocks
//! that outlive a frame, and joins two of them when the answer changes. It is
//! fed a chassis — a velocity, a place, a heading — rather than a choice of
//! motion. Everything below it stays usable on its own, for a caller that
//! wants one stage rather than a body.
//!
//! Three layers, each usable on its own:
//!
//! * [`Pose`] — local rotations per joint, resolved to world space by forward
//!   kinematics and applied to geometry by linear blend skinning.
//! * [`ik`] — [`ik::two_bone`] for limbs, which has a closed form, and
//!   [`ik::fabrik`] for spines and tails, which does not.
//! * [`Leap`] — jumping, falling and landing, which are one motion: the leg is
//!   a spring and the body is a projectile, so the wind-up, the flight and the
//!   landing all follow from a single dimensionless stiffness and cannot
//!   disagree at the seams.
//! * [`Speed`] — one dimensionless axis, the Froude number, from which the
//!   stride, the cadence, the duty and the choice of walking or running all
//!   follow. A caller says how fast the body is going and stops choosing the
//!   rest. On four legs it picks a [`Pattern`] too - a walk, a trot, a canter
//!   or a gallop - and the body carries its trunk as a beast does, rocking
//!   and folding rather than leaning (#370).
//! * [`Inertializer`] — transitions that carry momentum through, rather than
//!   crossfades that stall it — and [`transition`], the layer above it that
//!   decides when a transition is needed at all. Along the speed axis it is
//!   not: a walk becoming a run is one generator moving along one parameter.
//! * [`plant_feet`] — putting a body's contacts on whatever it is standing on,
//!   which is what makes it look like it is *in* a place rather than played back
//!   near one.
//! * [`gait`] — walking and running, for whatever number of legs a body turns
//!   out to have. [`Walk`] drives one frame of it start to finish; the stages
//!   underneath it stay public for anything that wants to run only some of
//!   them. A run is [`Gait::running`] or, better, whatever [`Speed::gait`] says
//!   at the speed in hand.
//! * [`Clip`] — authored motion, described by semantic queries and normalised
//!   goals so one description serves every body. [`gesture`] is a person's
//!   roster of them, [`emote`] a beast's (#370) and [`winged::rests`] a
//!   bird's, a bat's and a glider's, their rests among them (#424).
//! * [`winged`] - what a winged body adds to all of it (#424): its gaits on
//!   the ground, its flight as a source of its own ([`Flight`] on
//!   [`Inputs::flight`]), its rests and emotes, and the order the driver
//!   takes the three in.
//! * [`PoseClip`] — the opposite trade, and it exists because the first one
//!   cannot be walked back: motion that was performed on a body carries joint
//!   angles no query recovers, so an imported clip keeps them. Addressed by
//!   [`Slot`] rather than by joint index, so one bake still meets many bodies.
//! * [`look_at`] — turning a body toward something, shared down the chain from
//!   the torso rather than swivelled by the skull alone.
//! * [`Springs`] — the hair, hems and tails that follow late, which is most of
//!   what stops a body reading as a puppet. [`Driver`] steps a beast's ears
//!   on them, and no other chain (#370).
//!
//! ```rust
//! use symbios_avatar::{
//!     AvatarRecord, Limb, Rig, Zone,
//!     anim::{Pose, ik},
//! };
//!
//! let rig = Rig::from_skeleton(&AvatarRecord::default().skeleton())?;
//! let mut pose = Pose::rest(&rig);
//!
//! // Reach with the left arm: shoulder, elbow, wrist.
//! let upper = rig.in_zone(Zone::UpperLimb(Limb::ForeLeft));
//! let chain = [upper[0], upper[1], rig.in_zone(Zone::LowerLimb(Limb::ForeLeft))[0]];
//!
//! let shoulder = pose.forward(&rig).positions[chain[0]];
//! let target = shoulder + symbios_avatar::Vec3::new(-0.2, -0.15, 0.15);
//! assert!(ik::two_bone(&rig, &mut pose, chain, target, target + symbios_avatar::Vec3::Z));
//!
//! let reached = pose.forward(&rig).positions[chain[2]];
//! assert!(reached.distance(target) < 1e-3);
//! # Ok::<(), symbios_avatar::RigError>(())
//! ```

pub mod blend;
pub mod clip;
pub mod crawl;
pub mod driver;
pub mod dual;
pub mod emote;
pub mod foothold;
pub mod gait;
pub mod gaze;
pub mod gesture;
pub mod graze;
pub mod ground;
mod hands;
pub mod heading;
pub mod idle;
pub mod ik;
pub mod leap;
pub mod library;
mod manner;
mod pattern;
mod person;
pub mod pose;
pub mod pose_clip;
mod quadruped;
pub(crate) mod rest;
pub mod seat;
pub mod speed;
pub mod spring;
mod stand;
mod strider;
pub mod swim;
pub mod transition;
pub mod turn;
pub mod winged;

pub use blend::Inertializer;
pub use clip::{Clip, Key, Scale, Space, Target, Track};
pub use driver::{
    Airborne, Carriage, Driven, Driver, DriverConfig, Hold, Inputs, Showing, Source, WalkFlags,
    level_ground, velocity_of,
};
pub use foothold::Footholds;
pub(crate) use gait::ARM_DROP;
pub use gait::{Gait, Phase, Steps, Stride, Walk, Walked};
pub use gaze::{Gaze, GazeConfig, look_at};
pub use gesture::{reject, wave};
pub use graze::Graze;
pub use ground::{
    CONTACT_SLACK, CONTACT_SPEED, Footing, FootingConfig, Ground, contacts_during, contacts_in,
    level_feet, plant_feet, plant_feet_of,
};
pub use heading::Heading;
pub use idle::{Idle, IdleConfig, Idled};
pub use ik::{FabrikConfig, fabrik, two_bone};
pub use leap::{Leap, Leapt, Stage};
pub use library::{ClipLibrary, LibraryError};
pub use manner::{Manner, Way};
pub use pattern::{Lead, Pattern};
pub use pose::{Pose, Posed};
pub use pose_clip::{Continuity, Curve, JointTrack, Play, PoseClip, Slot};
pub(crate) use quadruped::animal::way as way_of;
pub use seat::{Lie, Sit};
pub use speed::Speed;
pub use spring::{SpringConfig, Springs};
pub use swim::{Swim, Swum};
pub use transition::{Entry, Family, Frames};
pub use turn::Turn;
pub use winged::borne::{Flier, Flies, FlightSize, Strokes};
pub use winged::flight::{Flight, FlightMode, Flown};
