//! Motion described so it survives being replayed on a body that did not exist
//! when it was written.
//!
//! A conventional clip stores joint rotations, which bakes in the skeleton it
//! was authored on. A clip here stores two things instead, both borrowed from
//! Spore's retargeting (Hecker et al., SIGGRAPH 2008):
//!
//! * a **semantic query** naming which parts it addresses — every ground
//!   contact, every grasper — rather than which bones;
//! * **goals in normalised body space**, measured as fractions of the limb's own
//!   reach rather than in metres.
//!
//! Both matter. The query lets a clip meet whatever body it lands on: "raise
//! both graspers" waves a biped's arms and does nothing to a quadruped, which
//! has none free, and neither case needs a special path. The normalised goal
//! lets a child and a giant perform the same gesture at their own scale.
//!
//! **Body space is the body's, not the world's.** A goal stated as a
//! displacement from the part's rest position is only a displacement from the
//! *body* while the body is at rest. Laid over a walk it is not: the gait has
//! sunk the pelvis, wound the spine and pitched the trunk, and a goal that
//! stays at the rest height sits up to 191 mm high on the body it is supposed
//! to be a gesture of — driving the arm toward its reach limit instead of
//! toward droop. Each track therefore says which frame it means, and a
//! body-relative one is resolved against the joint its limb hangs from. See
//! [`Space`].
//!
//! What is lost is the ability to specify an exact joint angle. That is the
//! trade: this format can express what a movement *is* for, and cannot express
//! motion that only means something on one particular skeleton.

use crate::det::{self, Rot};
use glam::{Quat, Vec3};

use super::gait::incline_trunk;
use super::gaze::{GazeConfig, look_at};
use super::ground::{Foot, solve_contact_held, solve_contact_laid_by, solve_contact_with};
use super::pose::Pose;
use crate::plan::{Limb, Zone};
use crate::rig::{Rig, Role, landmark};

/// Which parts of a body a track addresses.
///
/// Resolved against the body at play time, so a track that finds nothing simply
/// does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Every limb the body stands on.
    Contacts,
    /// Every limb free to hold something — a biped's hands, and nothing on a
    /// body that walks on all of its limbs.
    Graspers,
    /// One named limb, for motion that is genuinely one-sided.
    ///
    /// Addresses the limb whatever it is for: a march and a kick lift a limb the
    /// body stands on, so this deliberately does not ask whether it is free.
    /// [`Target::Grasper`] is the one that asks.
    Just(Limb),
    /// One named limb, but only where it is free to gesture.
    ///
    /// **The per-item refusal an expressive roster needs.** A greeting
    /// wave is one-handed — [`Target::Graspers`] would raise both — and it is
    /// also a motion a body walking on all four of its limbs simply cannot
    /// make. Neither [`Target::Just`] nor [`Target::Graspers`] can say both of
    /// those at once, so a gesture written with either says the wrong thing on
    /// one body or the other: `Just` waves a quadruped's front leg at you, and
    /// `Graspers` turns every one-handed gesture into a two-handed one.
    ///
    /// Resolving to nothing is the refusal, and it needs no special path: a
    /// track that finds no limb does nothing, and a clip of nothing but such
    /// tracks leaves the body alone.
    Grasper(Limb),
    /// Where the body looks — the only part of this format that is not a limb.
    ///
    /// **A head is addressed as a rotation, not as a place, and that was
    /// measured rather than assumed.** Written as a place — a goal the
    /// neck chain solves toward, the way a limb's contact is — the same
    /// authored displacement delivered a 26 degree nod on a big-headed body
    /// and a 40 degree one on a small-headed body, a drift wider than half the
    /// gesture; written as a gaze it is the same nod on every body in the
    /// sweep, to 0.06 of a degree. Each normalisation holds constant exactly
    /// the quantity it is stated in, and what a nod MEANS is its angle.
    ///
    /// So a gaze key's offset is neither reaches nor body heights but a
    /// **tangent** — see [`Key::offset`] — and [`Scale`] is not consulted for
    /// one. The turn itself is [`super::look_at`]'s, which already spreads a
    /// gaze down the chain a body actually has and already clamps it at a
    /// neck's limit; see [`gaze_config`] for the one convention this adds.
    ///
    /// Resolves to no limb, because it drives none. A body with no head is the
    /// refusal, and it needs no special path: the track finds nothing to aim
    /// and leaves the body alone.
    Gaze,
    /// How the trunk stands — the other part of a body that is not a limb.
    ///
    /// **A rotation, for [`Target::Gaze`]'s reason and measured the same way.**
    /// A bow is a trunk inclined by an angle, and an angle is what survives
    /// being asked of a body of different proportions; so neither [`Scale`] nor
    /// [`Space`] is consulted for a trunk key.
    ///
    /// **In QUARTER TURNS off vertical rather than in the gaze's tangent**, and
    /// the roster's sleeping gesture is what settles it. A tangent is right
    /// for a gaze, which is a ray, and wrong for a rotation the moment the
    /// rotation gets large: it is nonlinear where it works — a key of 2.0 is 63
    /// degrees and 10.0 is 84 — and it cannot say a quarter turn at all, which
    /// is where a body lying down is. So `1.0` is a right angle, `0.333` is the
    /// 30 degrees a bow uses, and the unit reaches the horizontal.
    ///
    /// **The inclination is the trunk's CHORD, pelvis to shoulders, and not the
    /// rotation put at the hinge.** The pelvis cannot turn, because it carries
    /// the legs out from
    /// under the footing solve, so the joint above it swings a segment that is
    /// only part of the chord and delivers a fraction of the angle applied: 3.0
    /// degrees of a 5.5 asked, on the default body. [`super::gait`]'s
    /// `trunk_angle_for` inverts that relation and this asks it for the same
    /// thing, so there is one description of how a trunk pitches rather than
    /// two.
    ///
    /// **Only the horizontal part of the offset is read**, because a trunk
    /// cannot lean upward: `(0.0, 0.0, 0.333)` is "bow 30 degrees forward" and
    /// the vertical component of a trunk key means nothing at all.
    Trunk,
    /// Where the body itself is — the carriage's place, rather than any part's.
    ///
    /// **The third kind of thing this format addresses, and it takes a third
    /// unit.** A reach is measured in the limb's own reach and a
    /// rotation in turns; a carriage is measured in **the standing leg's**
    /// reach, because what holds a root up is the leg. Measured across the
    /// sweep, a seated pelvis stated in body heights drifts 0.0440 of a body
    /// height — the leg is between 0.3975 and 0.4415 of a body — and stated in
    /// leg reaches it is exact.
    ///
    /// So [`Scale::Reach`] means the leg's here, and [`Scale::Body`] is still
    /// available for a carriage that genuinely means something about the whole
    /// body. [`Space`] is not consulted: the offset displaces the root from
    /// wherever the pose already has it, which is what lets this ride whatever
    /// is underneath.
    ///
    /// **This is what folds the legs**, and it does it without saying anything
    /// about a knee. Drop the root and hold the contacts still in the world and
    /// the solve has no choice but to bend them — which is the whole argument
    /// for goals over angles, arriving at the one item that looked least like a
    /// reach.
    Root,
    /// How far the whole body is tipped off upright.
    ///
    /// In quarter turns, like [`Target::Trunk`], and for the same reason
    /// doubled: sleeping is a body at a right angle to standing, and that is
    /// exactly the rotation a tangent cannot name. `(0.0, 0.0, 1.0)` lays a
    /// body on its back with its feet toward `+Z`; `(0.0, 0.0, 0.0)` is
    /// standing, so a track that returns to zero stands the body back up.
    ///
    /// **The root, not the spine.** [`Target::Trunk`] pitches a body's trunk
    /// above its pelvis and leaves the legs under it, which is a bow; this
    /// turns the body and everything on it, which is lying down. A gesture that
    /// wants both says both, in two tracks.
    Tilt,
    /// How a four-legged body's trunk pitches, by the end it sinks (#370).
    ///
    /// In quarter turns read off the key's `z`: positive sinks the
    /// hindquarters, turning the trunk nose up about the withers - a sit -
    /// and negative sinks the forehand, turning it nose down about the hips -
    /// a play bow. **The end that moves goes down**, for the reason the gait's
    /// own rock gives: a girdle that sinks asks its legs only to bend, where
    /// one that rose would ask them to reach. Hold the contacts in the world
    /// ([`Track::in_world`]) and the legs under the sinking end fold.
    ///
    /// Does nothing on a body that does not stand on four legs, which is the
    /// refusal: a person sits by [`Target::Root`], and bows by
    /// [`Target::Trunk`].
    Pitch,
    /// How far a four-legged body's trunk turns about its own length, in
    /// quarter turns read off the key's `z`, positive rolling its back toward
    /// its left (#370): the forehand turning about the loin over hindquarters
    /// that stay square, a dog shaking itself dry. The fores swing with their
    /// girdle, and a contact held in the world puts each foot back; the hinds
    /// are left standing, because a hind leg rolled out from under its hip
    /// came back 15 mm wide of its foot. Does nothing on a body that does not
    /// stand on four legs.
    Roll,
    /// Where a tail swings, in quarter turns: its tip toward the body's left
    /// by the key's `x` and up by its `y`, the turn shared down the tail so
    /// the tip goes furthest (#370). Does nothing on a body with no tail.
    Tail,
    /// How a beast's ears turn, in quarter turns: back by the key's `z` and
    /// out by its `x`, the right ear the left's mirror (#370). Each ear's
    /// spring carries its tip on after the turn. Does nothing on a body with
    /// no ears of a beast's.
    Ears,
    /// How far a beast's mouth opens, the key's `y` of the way to its widest,
    /// and its tongue comes out over the lip, its `z` of the way (#370): a
    /// yawn is the jaw alone, a pant a little of each. Does nothing on a body
    /// with no jaw of a beast's.
    Jaw,
    /// How far the head cants about the way it faces, in quarter turns read
    /// off the key's `z`, its crown toward the body's left (#370): a dog's
    /// questioning tilt. Turned after the gaze, so a head aimed somewhere
    /// tilts there. Does nothing on a body with no head.
    Cant,
    /// How far a four-legged body has sat down on its haunches, read off the
    /// key's `z`: `0` standing, `1` sitting (#377). The whole body is posed
    /// from where it meets the ground - see `rest` - and a track whose last
    /// key sits lower than its first is getting up, in the order an animal
    /// rises, not the order it went down. Does nothing on a body that does
    /// not stand on four legs.
    Sit,
    /// How far a four-legged body has lain down, read off the key's `z` as
    /// [`Target::Sit`] is (#377). Does nothing on a body that does not stand
    /// on four legs.
    Lie,
    /// One wing of a winged body, off its fold (#424): its extension the
    /// key's `x`, `0` folded as it rests to `1` spread
    /// ([`Rig::spread_wings`]); the whole wing then raised by its `y` and
    /// swept forward by its `z`, in quarter turns at the shoulder, so a
    /// stretch can lay a spread wing down and back or lift both over the
    /// back. Does nothing on a body with no wings.
    Wing(Limb),
    /// How far a bird's tail fans, the key's `z`, `0` closed to `1` fanned
    /// ([`Rig::spread_tail`]) (#424). Does nothing on a body with no fan.
    Fan,
    /// How far a winged body's drawn toes curl into a grip, the key's `z`,
    /// `0` flat to `1` closed (#424): a bird's on its perch. Does nothing on
    /// a body with no drawn toes - a person's, a beast's, a glider's.
    Grip,
    /// How far a winged body's head turns back over its shoulder, the key's
    /// `z` of the way, toward the body's left for a positive `x` and its
    /// right for a negative one, and dips by its `y` in quarter turns
    /// (#424): a roosting bird's head laid back into its scapulars, and a
    /// preening one's reaching for its wing. Turned past any gaze's limit,
    /// as a bird's neck does. Does nothing on a body with no wings.
    Tuck,
    /// How far a bird raises its crest or opens its train, the key's `z`
    /// ([`crate::Wings::show`]). Does nothing on a body that has neither.
    Show,
    /// How far a bird has bent down to the ground before its feet with its beak,
    /// the key's `z`, `0` standing to `1` with the tip on the ground: the body
    /// tips as far as the neck is too short for it. Does nothing on a body with
    /// no beak.
    Peck,
    /// How far a bird has drawn up its right leg under its belly, the key's `z`.
    /// Does nothing on a body with no such leg.
    Stork,
    /// How far a four-legged winged body has lain down to rest, the key's
    /// `z`, `0` standing to `1` down (#424): low on its belly, its legs
    /// folded under it, a bat's wrists drawn in close and its head down on
    /// them, a glider curled round with its tail wrapped about it - each by
    /// its family's share of the body, so a cross between them lies between
    /// the two. Does nothing on a body that has no wings or does not stand
    /// on four legs. Laid on the ground under it as [`super::Driver::drive`]
    /// plays it (#450); a clip applied on its own lays it on the level.
    Curl,
}

impl Target {
    /// The limbs this addresses on `rig`, in the rig's own order.
    #[must_use]
    pub fn resolve(self, rig: &Rig) -> Vec<Limb> {
        let contacts = rig.ground_contacts();
        match self {
            Target::Contacts => contacts,
            Target::Graspers => Limb::ALL
                .into_iter()
                .filter(|limb| {
                    !contacts.contains(limb) && !rig.in_zone(Zone::Extremity(*limb)).is_empty()
                })
                .collect(),
            Target::Just(limb) => {
                if rig.in_zone(Zone::Extremity(limb)).is_empty() {
                    Vec::new()
                } else {
                    vec![limb]
                }
            }
            Target::Grasper(limb) => {
                if contacts.contains(&limb) || rig.in_zone(Zone::Extremity(limb)).is_empty() {
                    Vec::new()
                } else {
                    vec![limb]
                }
            }
            // None of these drives a limb, so none is something this list can
            // name. `Clip::apply` reaches them directly.
            Target::Gaze
            | Target::Trunk
            | Target::Root
            | Target::Tilt
            | Target::Pitch
            | Target::Roll
            | Target::Tail
            | Target::Ears
            | Target::Jaw
            | Target::Cant
            | Target::Sit
            | Target::Lie
            | Target::Wing(_)
            | Target::Fan
            | Target::Grip
            | Target::Tuck
            | Target::Show
            | Target::Peck
            | Target::Stork
            | Target::Curl => Vec::new(),
        }
    }
}

/// Whether a track's goal travels with the body or stays where it is.
///
/// The distinction is invisible on a body at rest and is the whole of the
/// behaviour on one that is doing anything else, which is the normal case: a
/// clip here is meant to be laid *over* a gait rather than played on its own.
///
/// A **gesture** is body-relative. A wave is a wave because of where the hand
/// is relative to the shoulder, so when the walk underneath it sinks the body
/// and pitches the trunk, the wave sinks and pitches with it. A **contact** is
/// world-relative. A foot on the ground stays on the ground whatever the pelvis
/// above it does; that is the entire job of a plant, and carrying the goal along
/// with the body would undo it.
///
/// **Why this is a property of the track**, rather than of [`Target`] or of the
/// caller. It is not [`Target`]'s to answer, because the two questions cross: a
/// march or a kick lifts a limb the body stands on and is body-relative while it
/// does, and a body bracing against a wall holds a grasper still in the world.
/// The correlation between "contact" and "world" is real and is not an identity,
/// and folding it into `Target` would make the common case free at the price of
/// making the other one unsayable. It is not the caller's either, because one
/// clip needs both answers at once — a wave that also holds the feet still is a
/// body-relative track and a world-relative track in the same [`Clip`] — and a
/// caller playing a clip does not know what its author meant. The track is where
/// the author already says what this part is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    /// Carried by the body: measured in the frame of the joint the limb hangs
    /// from, so the goal follows every crouch, lean and turn above it.
    #[default]
    Body,
    /// Fixed in the space the body is posed in, which is where the ground is.
    World,
}

/// What a track's offsets are measured in.
///
/// **Two normalisations, because a gesture means one of two different things**
/// and stating both in one unit is what makes a roster read wrong on half the
/// bodies it lands on.
///
/// A **push, a stretch, a reach** is about how far the limb extends, and it
/// scales with the limb: a long-armed body pushing something away puts its hand
/// further out, and that is right. That is [`Scale::Reach`], and it is the
/// default because it is what the format was built for.
///
/// A **wave, a hand on the chest, a salute** is about where the hand IS on the
/// body, and it does not scale with the limb at all: a long-armed body waving
/// still puts its hand beside its own head, with a more folded elbow. Measured
/// in reaches, that gesture drifts — the audit puts it at 0.115 of a body
/// height between the short-limbed and long-limbed ends of the sweep, which is
/// a hand at the ear on one body and above the crown on the other.
///
/// The unit is a property of the track rather than of the clip, because one
/// gesture wants both: a refusal holds its hands at chest height, which is the
/// body's business, and pushes them out, which is the arm's.
///
/// **Neither unit answers for a rotation, and a [`Target::Gaze`] track does not
/// consult this at all.** A nod is an angle; an angle is dimensionless; the
/// body's own size cancels out of it rather than scaling it. Extending this
/// enum with a third arm for that would be a unit that multiplies nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scale {
    /// Multiples of the limb's own reach, shoulder to extremity.
    #[default]
    Reach,
    /// Multiples of the body's own vertical extent — see [`Rig::extent`].
    Body,
}

/// Where a part should be, at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    /// When, as a fraction of the clip's length.
    pub time: f32,
    /// Where, as a displacement from the part's rest position in multiples of
    /// its limb's reach.
    ///
    /// Measuring in reaches rather than metres is what makes the same gesture
    /// suit any body: `(0.0, 0.6, 0.4)` is "half a limb-length up and a little
    /// forward" whether the limb is a toddler's arm or a giant's.
    ///
    /// **What this measures depends on what the track addresses, and there
    /// are three answers because there are three kinds of thing.**
    ///
    /// * a limb — reaches, or body heights under [`Scale::Body`]; a
    ///   [`Target::Root`] the same, in the standing leg's reach;
    /// * a rotation, [`Target::Trunk`] and [`Target::Tilt`] — **quarter
    ///   turns** off vertical, so `1.0` is a right angle and only the
    ///   horizontal part is read;
    /// * a gaze — a **tangent**, and one by construction rather than by
    ///   convention: the look point is the head's own rest facing plus this,
    ///   carried out to [`GAZE_AHEAD`], so both the run and the rise scale with
    ///   the body, the extent divides out of the ratio, and `(0.0, -0.27, 0.0)`
    ///   is "look `atan 0.27` — about 15 degrees — down" on every body there
    ///   is. A gaze is a ray, and rise over run is what a ray means.
    pub offset: Vec3,
}

impl Key {
    /// A key at `time` displacing the part by `offset` limb-reaches.
    #[must_use]
    pub fn new(time: f32, offset: Vec3) -> Self {
        Self { time, offset }
    }
}

/// One part's motion through a clip.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// Which parts this drives.
    pub target: Target,
    /// Keys in time order.
    pub keys: Vec<Key>,
    /// Whether the goal travels with the body or stays put.
    pub space: Space,
    /// What the offsets are measured in.
    pub scale: Scale,
    /// Which way the limb's elbow (or knee) should point, or `None` for the
    /// body's own preference.
    ///
    /// **Where the middle of the limb goes is half of what a gesture is.** The
    /// contact goal fixes the hand and leaves the elbow to the solve, whose
    /// default pole is the plan's — backward, for an arm — and a hand raised
    /// beside the head with a backward pole gets an elbow flared up level with
    /// it, which is a stretch. A casual wave is the same hand position with the
    /// elbow kept low, and only this can say so.
    ///
    /// A direction in the track's own frame (see [`Space`]), not a point.
    /// Stated as authored for every limb the track resolves to — a direction
    /// with a lateral component means different things to the two arms, so a
    /// track that wants mirrored elbows is written once per limb, which is also
    /// how a track wants mirrored *offsets* (see [`Target::Grasper`]).
    pub bending: Option<Vec3>,
    /// Which way the flat of the extremity — a hand's palm — should face, or
    /// `None` to leave it wherever the solve carries it.
    ///
    /// **A palm is half a gesture's meaning.** A raised hand with the palm
    /// shown is a greeting; the same hand edge-on is a salute, and palm-down is
    /// a dismissal. The solve cannot say: it places the contact and the hand
    /// keeps whatever orientation the forearm's arc happens to carry it into.
    ///
    /// Applied in proportion to how far the track has displaced its goal, so a
    /// hand at a rest key is the body's and a hand arrived at its goal faces
    /// where the author said — the palm turns *while* the arm travels, the way
    /// a forearm actually pronates, and a track whose keys return to zero
    /// returns the palm with them.
    pub facing: Option<Vec3>,
    /// How the foot hanging off each limb is carried as the leg is solved
    /// (#370): with its shank, by default; standing, for a foot a beast's
    /// clip holds on the ground while its girdle moves; laid flat ahead of
    /// its ankle, for a beast sitting or lying.
    ///
    /// **A body sunk below its own ankle needs it laid.** A beast's foot hangs
    /// off a long metatarsus, and a leg folded under a hip lower than its hock
    /// has nowhere to put a hanging foot down: a sitting dog's hind paw came
    /// out 188 mm behind where it was sent. And a foot carried while a girdle
    /// rolls the leg above it sideways came back 13 mm wide of where it stood.
    pub foot: Foot,
}

impl Track {
    /// A track over `target` with the given keys, sorted into time order.
    ///
    /// Body-relative, because that is what a gesture is and gestures are what
    /// this format is for. A track that means to hold something still in the
    /// world says so with [`Self::in_world`].
    #[must_use]
    pub fn new(target: Target, keys: impl Into<Vec<Key>>) -> Self {
        let mut keys = keys.into();
        keys.sort_by(|a, b| a.time.total_cmp(&b.time));
        Self {
            target,
            keys,
            space: Space::Body,
            scale: Scale::Reach,
            bending: None,
            facing: None,
            foot: Foot::Carried,
        }
    }

    /// Points the limb's elbow (or knee) toward `direction`. See
    /// [`Self::bending`].
    #[must_use]
    pub fn bending_toward(mut self, direction: Vec3) -> Self {
        self.bending = Some(direction);
        self
    }

    /// Faces the flat of the extremity toward `direction`. See [`Self::facing`].
    #[must_use]
    pub fn facing(mut self, direction: Vec3) -> Self {
        self.facing = Some(direction);
        self
    }

    /// Measures this track's offsets in the body's own extent rather than in
    /// the limb's reach. See [`Scale`].
    #[must_use]
    pub fn on_body(mut self) -> Self {
        self.scale = Scale::Body;
        self
    }

    /// Lays this track's feet flat along the ground ahead of their ankles.
    /// See [`Track::foot`].
    #[must_use]
    pub fn laid(mut self) -> Self {
        self.foot = Foot::Laid;
        self
    }

    /// Stands this track's feet upright, as feet on the ground stand. See
    /// [`Track::foot`].
    #[must_use]
    pub fn standing(mut self) -> Self {
        self.foot = Foot::Stood;
        self
    }

    /// Fixes this track's goal in the space the body is posed in, rather than
    /// carrying it along with the body. See [`Space`].
    #[must_use]
    pub fn in_world(mut self) -> Self {
        self.space = Space::World;
        self
    }

    /// Where this track wants its parts at `time`, in limb-reaches.
    ///
    /// Interpolation happens in goal space, not joint space. Two poses half a
    /// second apart interpolate to a sensible in-between *place*, where
    /// interpolated joint angles would swing a limb through wherever the
    /// arithmetic happened to lead.
    #[must_use]
    pub fn offset_at(&self, time: f32, looping: bool) -> Option<Vec3> {
        let first = self.keys.first()?;
        let last = self.keys.last()?;
        if self.keys.len() == 1 {
            return Some(first.offset);
        }

        if time <= first.time {
            return Some(if looping {
                // Wrapping round: blend from the last key back to the first.
                let span = 1.0 - last.time + first.time;
                let t = if span > f32::EPSILON {
                    (time + 1.0 - last.time) / span
                } else {
                    0.0
                };
                last.offset.lerp(first.offset, t.clamp(0.0, 1.0))
            } else {
                first.offset
            });
        }
        if time >= last.time {
            return Some(if looping {
                let span = 1.0 - last.time + first.time;
                let t = if span > f32::EPSILON {
                    (time - last.time) / span
                } else {
                    0.0
                };
                last.offset.lerp(first.offset, t.clamp(0.0, 1.0))
            } else {
                last.offset
            });
        }

        let index = self
            .keys
            .partition_point(|key| key.time <= time)
            .saturating_sub(1);
        let (before, after) = (self.keys[index], self.keys[index + 1]);
        let span = after.time - before.time;
        let t = if span > f32::EPSILON {
            (time - before.time) / span
        } else {
            0.0
        };
        Some(before.offset.lerp(after.offset, t))
    }
}

/// A motion, described by what it does rather than by how one body does it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clip {
    /// The parts this moves.
    pub tracks: Vec<Track>,
    /// Whether the end joins back onto the beginning.
    pub looping: bool,
}

impl Clip {
    /// A clip made of `tracks`.
    #[must_use]
    pub fn new(tracks: impl Into<Vec<Track>>) -> Self {
        Self {
            tracks: tracks.into(),
            looping: false,
        }
    }

    /// Marks the clip as joining its end back onto its beginning.
    #[must_use]
    pub fn looping(mut self) -> Self {
        self.looping = true;
        self
    }

    /// Poses `rig` at `time`, starting from its rest pose.
    #[must_use]
    pub fn pose(&self, rig: &Rig, time: f32) -> Pose {
        let mut pose = Pose::rest(rig);
        self.apply(rig, &mut pose, time);
        pose
    }

    /// Applies the clip to an existing pose, leaving untouched anything it does
    /// not address.
    ///
    /// Returns the limbs whose goal was out of reach, which is information a
    /// caller may want — a gesture that a stubby-armed body cannot complete is
    /// worth knowing about — rather than a failure.
    pub fn apply(&self, rig: &Rig, pose: &mut Pose, time: f32) -> Vec<Limb> {
        self.apply_resting(
            rig,
            pose,
            time,
            &mut super::rest::Rests::default(),
            &super::driver::level_ground,
        )
    }

    /// [`Self::apply`], what a rest solves from the rig alone kept in `rests`
    /// between calls (#377): see [`super::rest::Rests`]. A winged body's rest
    /// is laid on `ground` (#450, [`Target::Curl`]); [`Self::apply`] lays it on
    /// the level.
    pub(crate) fn apply_resting(
        &self,
        rig: &Rig,
        pose: &mut Pose,
        time: f32,
        rests: &mut super::rest::Rests,
        ground: &dyn Fn(Vec3) -> Option<super::ground::Ground>,
    ) -> Vec<Limb> {
        if !pose.fits(rig) {
            return Vec::new();
        }
        let time = if self.looping {
            time.rem_euclid(1.0)
        } else {
            time.clamp(0.0, 1.0)
        };
        let mut straining = Vec::new();

        // **Outward from the carriage, whatever order the tracks were written
        // in.** Every part that is not a limb is measured in a frame something
        // else moves, so the order is the body's own: place and tip the whole
        // body, then pitch the trunk on it, then solve the limbs against where
        // that left them, then aim the head last. A gaze aimed before the trunk
        // pitched is aimed from a body that has not bowed yet; a contact solved
        // before the root dropped is solved from a body still standing up, and
        // that one is the whole of what makes a seated body's legs fold.
        //
        // Stable, so tracks that do not care keep the order their author gave
        // them — the normal clip has one track of each kind and this costs it a
        // five-element sort.
        let mut ordered: Vec<&Track> = self.tracks.iter().collect();
        ordered.sort_by_key(|track| match track.target {
            Target::Root
            | Target::Tilt
            | Target::Pitch
            | Target::Sit
            | Target::Lie
            | Target::Peck
            | Target::Curl => 0,
            Target::Trunk | Target::Roll => 1,
            Target::Gaze => 3,
            Target::Cant | Target::Tail | Target::Ears | Target::Jaw => 4,
            // A winged body's own parts (#424): after the limbs are solved,
            // since a bat's wing is the leg it walks on, and the head's turn
            // back after its gaze, which it goes past.
            Target::Wing(_)
            | Target::Fan
            | Target::Grip
            | Target::Tuck
            | Target::Show
            | Target::Stork => 5,
            _ => 2,
        });

        // **A winged body's feet are held from where the pose it is laid over
        // stands them** (#451, #454): a world track's goal is the foot's place
        // there, not where it rests on the rig. Measured from its rest, a
        // foot was held at the level floor's height whatever the ground under
        // it - a bat grooming on a slope of 20 degrees it faced up had its
        // forepads 172 mm in the ground and facing down 195 mm over it, and
        // the drawn toes, kept out of the ground on every frame but an
        // emote's, threw its forearm 248 mm in the frame the Groom handed
        // back; and walking, each foot the stride sets down was settled onto
        // the ground under it and let go to the floor's height as it lifted.
        // Read before any track moves the body, so a foot is held where it
        // stood as the body braces, rolls or crouches over it. A person's and
        // a beast's are measured from their rest, as they always were.
        let stood = (rig.wings.is_some()
            && self
                .tracks
                .iter()
                .any(|track| track.space == Space::World && !track.target.resolve(rig).is_empty()))
        .then(|| pose.forward(rig));

        for track in ordered {
            let Some(offset) = track.offset_at(time, self.looping) else {
                continue;
            };
            if track.target == Target::Trunk {
                pitch_trunk(rig, pose, offset);
                continue;
            }
            if track.target == Target::Root {
                let unit = match track.scale {
                    Scale::Reach => stance_reach(rig).unwrap_or_else(|| rig.extent()),
                    Scale::Body => rig.extent(),
                };
                pose.translation += offset * unit;
                continue;
            }
            if track.target == Target::Tilt {
                tilt_body(rig, pose, offset);
                continue;
            }
            // A beast's parts (#370): see each target's own account.
            let quarter = std::f32::consts::FRAC_PI_2;
            match track.target {
                Target::Pitch => {
                    if rig.four_legged() {
                        super::quadruped::sink_end_standing(rig, pose, offset.z * quarter);
                    } else if rig.strides() {
                        super::strider::pitch(rig, pose, offset.z * quarter);
                        let floor = ground(pose.translation).map_or(0.0, |at| at.position.y);
                        super::strider::arms_up(rig, pose, floor);
                    }
                    continue;
                }
                Target::Roll => {
                    roll_trunk(rig, pose, offset.z * quarter);
                    continue;
                }
                Target::Tail => {
                    swing_tail(rig, pose, offset * quarter);
                    continue;
                }
                Target::Ears => {
                    turn_ears(rig, pose, offset * quarter);
                    continue;
                }
                Target::Jaw => {
                    open_jaw(rig, pose, offset);
                    continue;
                }
                Target::Sit | Target::Lie if rig.strides() => {
                    let lies = track.target == Target::Lie;
                    super::strider::rest(rig, pose, lies, offset.z, ground);
                    continue;
                }
                Target::Sit | Target::Lie => {
                    if rig.four_legged() {
                        let rest = if track.target == Target::Sit {
                            super::rest::Rest::Sit
                        } else {
                            super::rest::Rest::Lie
                        };
                        let rising = matches!(
                            (track.keys.first(), track.keys.last()),
                            (Some(first), Some(last)) if last.offset.z < first.offset.z
                        );
                        super::rest::rest(rig, pose, rest, offset.z, rising, rests);
                    }
                    continue;
                }
                Target::Cant => {
                    if let Some(&head) = rig.in_zone(Zone::Head).first() {
                        pose.rotations[head] *= Rot::z(-offset.z * quarter);
                    }
                    continue;
                }
                Target::Wing(limb) => {
                    super::winged::rests::wing_on(rig, pose, limb, offset, ground);
                    continue;
                }
                Target::Fan => {
                    rig.spread_tail(pose, offset.z.clamp(0.0, 1.0));
                    continue;
                }
                Target::Show => {
                    if let Some(wings) = &rig.wings {
                        wings.show(pose, offset.z.clamp(0.0, 1.0));
                    }
                    continue;
                }
                Target::Peck => {
                    super::winged::plumed::peck(rig, pose, offset.z);
                    continue;
                }
                Target::Stork => {
                    super::winged::plumed::draw_up(rig, pose, offset.z);
                    continue;
                }
                Target::Grip => {
                    super::winged::rests::grip(rig, pose, offset.z);
                    continue;
                }
                Target::Tuck => {
                    super::winged::rests::tuck(rig, pose, offset);
                    continue;
                }
                Target::Curl => {
                    super::winged::rests::curl_on(rig, pose, offset.z, ground);
                    continue;
                }
                _ => {}
            }
            if track.target == Target::Gaze {
                let frame = match track.space {
                    Space::World => Frame::REST,
                    Space::Body => Frame::carrying_gaze(rig, pose),
                };
                aim_gaze(rig, pose, frame, offset);
                continue;
            }
            // How far along its own excursion the track is, `0..1`: the palm
            // aim ramps with it — see [`Track::facing`]. Against the largest
            // key rather than the current one, so the ramp is a property of
            // the track and not of wherever the interpolation happens to be.
            let widest = track
                .keys
                .iter()
                .map(|key| key.offset.length())
                .fold(0.0f32, f32::max);
            let engaged = if widest > f32::EPSILON {
                (offset.length() / widest).clamp(0.0, 1.0)
            } else {
                0.0
            };
            for limb in track.target.resolve(rig) {
                let home = match (&stood, track.space) {
                    (Some(stood), Space::World) => rig
                        .in_zone(Zone::Extremity(limb))
                        .first()
                        .map(|&pad| stood.positions[pad]),
                    _ => rest_contact(rig, limb),
                };
                let (Some(reach), Some(home), Some(rest_pole)) =
                    (rig.limb_reach(limb), home, rig.bend_pole(limb))
                else {
                    continue;
                };
                // Both the goal and the fold direction go through the same
                // frame. Moving one without the other would put the limb on a
                // bend plane that drifts with the crouch.
                let frame = match track.space {
                    Space::World => Frame::REST,
                    Space::Body => Frame::carrying(rig, pose, limb),
                };
                let unit = match track.scale {
                    Scale::Reach => reach,
                    Scale::Body => rig.extent(),
                };
                // The author's pole is a direction; the solver wants a point.
                // Anchored at the chain's root and thrown a body's length out,
                // exactly as `bend_pole` throws its own.
                let pole = track
                    .bending
                    .and_then(|toward| {
                        let root = rig.limb_chain(limb)?[0];
                        Some(
                            rig.joints[root].position
                                + toward.normalize_or(Vec3::NEG_Y) * rig.extent(),
                        )
                    })
                    .unwrap_or(rest_pole);
                let mut goal = frame.at(home + offset * unit);
                // **And sent along the ground under it** (#457): a winged
                // foot's world offset is the author's on the level, and on a
                // slope it is carried up or down by as far as the ground
                // rises from where the foot stood to where it is sent - a
                // glider's bow walking its forepaws out ahead put them 12 mm
                // into a 20 degree slope it faced up, a Glider x Bat cross's
                // 27. Nothing on the level, nor for a foot held where it is.
                let stood_world = stood.as_ref().filter(|_| track.space == Space::World);
                if stood_world.is_some()
                    && offset != Vec3::ZERO
                    && let (Some(from), Some(to)) = (ground(home), ground(goal))
                {
                    goal.y += to.position.y - from.position.y;
                }
                // A laid foot goes down as the track does: see
                // [`solve_contact_laid_by`]. **A winged foot held where it
                // stands keeps the attitude it stood at** (#457): see
                // [`solve_contact_held`].
                let held = stood_world
                    .filter(|_| track.foot == Foot::Stood)
                    .and_then(|stood| Some(stood.rotations[rig.limb_chain(limb)?[2]]));
                // A person's arm is taken from wherever it hangs, and given
                // back there: sent from its place on the rig as built, it was
                // flung out to the side first.
                let hand = super::hands::of(rig, limb);
                let hung = hand.map(|hand| hand.chain.map(|joint| pose.rotations[joint]));
                let reached = if track.foot == Foot::Laid {
                    solve_contact_laid_by(rig, pose, limb, goal, frame.at(pole), engaged)
                } else if let Some(held) = held {
                    solve_contact_held(rig, pose, limb, goal, frame.at(pole), held)
                } else {
                    solve_contact_with(rig, pose, limb, goal, frame.at(pole), track.foot)
                };
                if !reached {
                    straining.push(limb);
                }
                if let Some(toward) = track.facing {
                    face_extremity(rig, pose, limb, frame.rotation * toward, engaged);
                }
                if let (Some(hand), Some(hung)) = (hand, hung) {
                    let taken = super::person::ease(engaged / 0.7);
                    for (joint, hung) in hand.chain.into_iter().zip(hung) {
                        pose.rotations[joint] = det::slerp(hung, pose.rotations[joint], taken);
                    }
                    super::hands::settle(rig, pose, limb, true);
                    if track.facing.is_some() {
                        super::hands::open(rig, pose, limb, taken);
                    }
                }
            }
        }
        super::rest::ends_up(rig, pose);
        if rig.build.is_some() {
            // Sat down, a person's hands go to their thighs.
            let at = |target: Target| {
                self.tracks
                    .iter()
                    .find(|track| track.target == target)
                    .and_then(|track| track.offset_at(time, self.looping))
            };
            let sat = at(Target::Root).map_or(0.0, |root| -root.y / super::gesture::SEAT);
            let over = at(Target::Tilt).map_or(0.0, |tilt| tilt.z.abs());
            let much = super::person::ease(sat) * (1.0 - super::person::ease(over * 1.5));
            super::hands::on_thighs(rig, pose, much);
        }

        straining
    }
}

/// Where a limb's contact sits when the body is at rest.
fn rest_contact(rig: &Rig, limb: Limb) -> Option<Vec3> {
    let joint = *rig.in_zone(Zone::Extremity(limb)).first()?;
    Some(rig.joints[joint].position)
}

/// How far in front of the head a gaze track's look point sits, in body
/// lengths.
///
/// The run and the offset are scaled together — the point is
/// `head + (FORWARD + offset) * GAZE_AHEAD * extent` — so this cancels out of
/// the ratio between them and a key's offset is the tangent of the angle at any
/// distance at all. What the distance buys is not the angle but its
/// **exactness**, and that is measured.
///
/// [`super::look_at`] aims from where the head IS toward a point that is fixed,
/// and a turning head moves — a nod carries it 12 to 22 mm across the humanoid
/// sweep, and further on a long neck. So a near point subtends a slightly
/// different angle at the end of the turn than at the start and the gesture
/// lands short by that much. The shortfall halves with every doubling of the
/// run; measured on the quadruped, which is the worst body for it, against an
/// asked-for 17.19 degrees:
///
/// | run | 1 | 2 | 4 | 8 | 16 | 32 |
/// |-----|---|---|---|---|----|----|
/// | delivered | 15.62 | 16.41 | 16.80 | 16.99 | 17.09 | 17.14 |
///
/// Sixteen is where the error reaches a tenth of a degree, which is well inside
/// what an eye or a body plan could care about, and a point sixteen
/// body-lengths out costs exactly what one a body-length out costs. Past it the
/// returns are hundredths of a degree apiece.
pub const GAZE_AHEAD: f32 = 16.0;

/// How a clip's gaze is spread down the body, and how far it may go.
///
/// **The chest takes none of it, and that is a convention rather than a
/// field.** What separates a gaze from a posture is exactly whether the trunk
/// joins in: a head dropped with the chest following is a bow, whether its
/// author meant one or not. A gesture that wants the trunk says so with a
/// track that moves the trunk, and then this aims the head *relative to it* —
/// so the field a caller might have wanted here is already the next track
/// along. Measured on the nod, the default share put 3.5 degrees of a 14
/// degree dip into the chest, which is a quarter of the gesture spent bowing.
///
/// The limit is a neck's rather than a whole body's, for the same reason: with
/// the chest excluded, the chain that remains is the neck and the head, and
/// cervical flexion runs out around 50 degrees. It is [`super::idle`]'s glance
/// limit, arrived at from the same argument.
#[must_use]
pub fn gaze_config() -> GazeConfig {
    GazeConfig {
        limit: 0.9,
        shares: [0.0, 0.35, 1.0],
    }
}

/// Points the body's gaze `offset` tangents away from where it rests.
///
/// **The rig's forward IS where the head rests**, and that is worth a line
/// because it looks like it needs guarding and does not: a [`Pose`] carries
/// every orientation this crate has, [`Pose::rest`] is identity throughout, and
/// a [`Rig`] holds joint positions and no rotations at all. So a zero key aims
/// the head exactly where it already points, on any body plan, without
/// re-deriving a rest facing that cannot differ. A plan that one day gives its
/// joints rest orientations would have to revisit this.
///
/// Returns quietly on a body with no head, which is [`Target::Gaze`]'s refusal.
fn aim_gaze(rig: &Rig, pose: &mut Pose, frame: Frame, offset: Vec3) {
    let Some(&head) = rig.in_zone(Zone::Head).first() else {
        return;
    };
    let ahead = (landmark::FORWARD + offset) * GAZE_AHEAD * rig.extent();
    look_at(
        rig,
        pose,
        frame.at(rig.joints[head].position + ahead),
        &gaze_config(),
    );
}

/// How far from vertical a trunk may already rest and still be one this can
/// pitch, in radians.
///
/// **A quarter turn, which is just "nearer standing than lying".** Inclining a
/// trunk off vertical is only a movement a body has if its trunk is upright to
/// begin with: measured against the pitch of the chord itself, which goes to
/// `atan2` of a vertical run that a horizontal body does not have. A quadruped's
/// rest chord lies 88 degrees off vertical, and asked to bow 30 it threw joints
/// 690 mm across a body 580 mm tall.
///
/// So this is [`Target::Trunk`]'s refusal, and it is the same discipline
/// [`Target::Grasper`] applies to a body with no free hand: the answer to "bow"
/// on a body built to stand on all fours is nothing at all, arrived at from what
/// the body is rather than from which plan built it.
const TRUNK_UPRIGHT: f32 = std::f32::consts::FRAC_PI_4;

/// Inclines the trunk by `offset` tangents off vertical.
///
/// Only the horizontal part of `offset` is read — a trunk cannot lean upward —
/// and the inclination is the trunk's chord rather than the rotation delivering
/// it. See [`Target::Trunk`], and [`super::gait`] for the anatomy this borrows
/// whole.
///
/// Returns quietly on a body with no neck to find the shoulder girdle by, and
/// on one whose trunk does not stand up: see [`TRUNK_UPRIGHT`].
fn pitch_trunk(rig: &Rig, pose: &mut Pose, offset: Vec3) {
    let (toward, wanted) = turned(offset);
    if wanted <= f32::EPSILON || toward == Vec3::ZERO || !stands_up(rig) {
        return;
    }
    incline_trunk(rig, pose, toward, wanted);
}

/// Tips the whole body `offset` quarter turns off upright.
///
/// **Composed onto the root's rotation rather than assigned**, so a tilt rides
/// whatever else has turned the body — a heading, a swim's roll — instead of
/// replacing it. See [`Target::Tilt`].
fn tilt_body(rig: &Rig, pose: &mut Pose, offset: Vec3) {
    let (toward, wanted) = turned(offset);
    if wanted <= f32::EPSILON || toward == Vec3::ZERO {
        return;
    }
    let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
        return;
    };
    // The axis that carries `+Y` toward `toward`, written as a cross product
    // for `incline_trunk`'s reason: naming it would need one convention per
    // direction a body can tip in.
    pose.rotations[root] *= Rot::axis_angle(Vec3::Y.cross(toward), wanted);
}

/// Rolls a four-legged body's forehand `angle` radians about the trunk's own
/// length, at the loin. See [`Target::Roll`].
///
/// **And a winged body's on two legs** (#424): a bird shaking its feathers
/// rolls its trunk about the trunk's own line, which a perching bird carries
/// raised, over legs that hang from the pelvis below the roll.
fn roll_trunk(rig: &Rig, pose: &mut Pose, angle: f32) {
    if angle == 0.0 {
        return;
    }
    let Some(&loin) = rig.in_zone(Zone::Abdomen).first() else {
        return;
    };
    if rig.stands_as_beast() {
        pose.rotations[loin] *= Rot::z(-angle);
    } else if rig.wings.is_some() {
        super::winged::rests::roll(rig, pose, loin, angle);
    }
}

/// Swings a tail by `turn` - its `x` across, its `y` up, in radians - shared
/// evenly down it. See [`Target::Tail`].
fn swing_tail(rig: &Rig, pose: &mut Pose, turn: Vec3) {
    let tail = rig.tail();
    if tail.is_empty() || (turn.x == 0.0 && turn.y == 0.0) {
        return;
    }
    #[expect(clippy::cast_precision_loss, reason = "a tail is a handful of joints")]
    let share = 1.0 / tail.len() as f32;
    // A tail runs back from the body, so a turn about `+Y` that carries `+Z`
    // toward the left carries the tip toward the right: across is the
    // negative turn, and up the positive one about `X`.
    let each = Rot::y(-turn.x * share) * Rot::x(turn.y * share);
    for joint in tail {
        pose.rotations[joint] *= each;
    }
}

/// Turns a beast's ears by `turn` - back by its `z`, out by its `x`, in
/// radians. See [`Target::Ears`].
fn turn_ears(rig: &Rig, pose: &mut Pose, turn: Vec3) {
    for root in super::quadruped::ear_roots(rig) {
        let side = rig.joints[root].position.x.signum();
        pose.rotations[root] *= Rot::x(-turn.z) * Rot::z(-turn.x * side);
    }
}

/// How far a beast's jaw opens at the most, in radians: a yawn's.
const MAX_OPEN: f32 = 0.65;

/// And a hunting dinosaur's, whose jaw was hung for it.
const GAPES: f32 = 0.86;

/// How far its tongue turns out over the lower lip at the most, in radians: a
/// pant's.
const TONGUE_OUT: f32 = 0.7;

/// Opens a beast's jaw `offset.y` of the way and puts its tongue out
/// `offset.z` of the way: the jaw is the facial joint the head carries that
/// carries one of its own, the tongue. See [`Target::Jaw`].
fn open_jaw(rig: &Rig, pose: &mut Pose, offset: Vec3) {
    if let Some(beak) = rig.wings.as_ref().and_then(|wings| wings.beak) {
        pose.rotations[beak.jaw] *= Rot::x(super::winged::plumed::GAPES * offset.y.clamp(0.0, 1.0));
        return;
    }
    let facial = |joint: usize| rig.joints[joint].role == Role::Facial;
    let child_of = |parent: usize| {
        (0..rig.len()).find(|&joint| rig.joints[joint].parent == Some(parent) && facial(joint))
    };
    let Some((jaw, tongue)) = (0..rig.len())
        .filter(|&joint| facial(joint))
        .filter(|&joint| {
            rig.joints[joint]
                .parent
                .is_some_and(|head| rig.joints[head].zone == Zone::Head)
        })
        .find_map(|jaw| child_of(jaw).map(|tongue| (jaw, tongue)))
    else {
        return;
    };
    let most = if rig.strides() { GAPES } else { MAX_OPEN };
    pose.rotations[jaw] *= Rot::x(most * offset.y.clamp(0.0, 1.0));
    pose.rotations[tongue] *= Rot::x(TONGUE_OUT * offset.z.clamp(0.0, 1.0));
}

/// A rotation key read: which way it tips the part, and how far in radians.
///
/// **Only the horizontal part is read**, because neither a trunk nor a body
/// tips upward, and **the length is quarter turns** — see [`Target::Trunk`] for
/// why a rotation is not keyed in the gaze's tangent.
fn turned(offset: Vec3) -> (Vec3, f32) {
    let sideways = Vec3::new(offset.x, 0.0, offset.z);
    (
        sideways.normalize_or_zero(),
        sideways.length() * std::f32::consts::FRAC_PI_2,
    )
}

/// The reach of a limb the body stands on, which is what holds its root up.
///
/// The unit [`Scale::Reach`] means on a [`Target::Root`] track. `None` on a
/// body that stands on nothing, which is the refusal: a carriage measured in a
/// leg needs a leg.
fn stance_reach(rig: &Rig) -> Option<f32> {
    rig.ground_contacts()
        .into_iter()
        .filter_map(|limb| rig.limb_reach(limb))
        .fold(None, |most: Option<f32>, reach| {
            Some(most.map_or(reach, |most| most.max(reach)))
        })
}

/// Whether the body's trunk rests near enough to upright to be pitched off it.
fn stands_up(rig: &Rig) -> bool {
    let Some(girdle) = rig
        .in_zone(Zone::Neck)
        .first()
        .and_then(|&neck| rig.joints[neck].parent)
    else {
        return false;
    };
    let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
        return false;
    };
    let chord = rig.joints[girdle].position - rig.joints[root].position;
    chord.normalize_or_zero().angle_between(Vec3::Y) <= TRUNK_UPRIGHT
}

/// Which way the flat of `limb`'s extremity faces on the body at rest.
///
/// **Two answers, because a body has two kinds of extremity and they are not
/// built the same way.**
///
/// A **sole** is the side of a foot that meets the ground, and on a body that
/// stands at rest that side is `-Y` by construction: the humanoid plan puts
/// heel, ball and toe at one height, and a body whose feet did not rest on the
/// floor would not be standing. [`Rig::ground_contacts`] is the question "is
/// this limb one the body stands on", answered by the legs the plan declares
/// (#419), so this gets a quadruped's four right for the same reason it gets a
/// biped's two.
///
/// A **palm** has no such definition, because nothing rests on it, so it comes
/// from the hand builder's own convention re-derived: `Hand::build` frames a
/// hand from the wrist bone's direction and world up — `across = out × up` —
/// and curls the fingers away from that `up`, so the palm faces `-(Y ⊥ out)`:
/// on the A-pose arm, down and in toward the thigh. The mirrored hand works
/// out to the same expression in its own `out`, because reflecting the frame
/// reflects the normal with it.
///
/// **Using the second for a foot is what this exists to stop** (#263). A foot's
/// contact joint is its HEEL and the joint above it is the ankle, so `out`
/// there points nearly straight down rather than out along the part — 77.7
/// degrees off the hand's case — and the expression returns a near-horizontal
/// vector that is not the sole in any direction. Aiming that at the floor puts
/// a lying body's toe 200 mm THROUGH it.
fn extremity_flat(rig: &Rig, limb: Limb) -> Option<Vec3> {
    if rig.ground_contacts().contains(&limb) {
        return Some(Vec3::NEG_Y);
    }
    let contact = *rig.in_zone(Zone::Extremity(limb)).first()?;
    let parent = rig.joints[contact].parent?;
    let out = (rig.joints[contact].position - rig.joints[parent].position).normalize_or_zero();
    if out == Vec3::ZERO {
        return None;
    }
    let flat = -(Vec3::Y - out * out.dot(Vec3::Y)).normalize_or_zero();
    (flat != Vec3::ZERO).then_some(flat)
}

/// Turns the extremity so its flat faces `toward`, by `engaged` of the way.
///
/// Which direction the flat is on the rest body is [`extremity_flat`]'s, and it
/// is a different derivation for a sole than for a palm.
///
/// The turn is the minimal arc from where the flat currently faces, applied at
/// the contact joint the whole extremity hangs from — the wrist for a hand,
/// which composes pronation and flexion with the solve's arm left alone, and
/// the heel for a foot, which is the ankle's angle and the one thing about a
/// foot this format could not otherwise say.
fn face_extremity(rig: &Rig, pose: &mut Pose, limb: Limb, toward: Vec3, engaged: f32) {
    let toward = toward.normalize_or_zero();
    if toward == Vec3::ZERO || engaged <= f32::EPSILON {
        return;
    }
    // A person's hand hangs from the wrist and carries the contact with it, and
    // its palm is where the hand is built with it.
    let hand = super::hands::of(rig, limb);
    let Some(contact) = hand
        .map(|hand| hand.chain[2])
        .or_else(|| rig.in_zone(Zone::Extremity(limb)).first().copied())
    else {
        return;
    };
    let Some(parent) = rig.joints[contact].parent else {
        return;
    };
    let out = hand.map_or_else(
        || (rig.joints[contact].position - rig.joints[parent].position).normalize_or_zero(),
        |hand| hand.along,
    );
    if out == Vec3::ZERO {
        return;
    }
    let Some(flat) = hand
        .map(|hand| hand.palm)
        .or_else(|| extremity_flat(rig, limb))
    else {
        return;
    };

    let posed = pose.forward(rig);
    let showing = posed.rotations[contact] * flat;
    let turn = det::from_rotation_arc(showing, toward);

    // **The fingers follow, and which way they point is a convention rather
    // than a field.** Aiming the normal leaves the hand free to roll about it,
    // and the minimal arc leaves that roll wherever the arm's configuration
    // happens to put it — measured on the refusal, palms correctly forward
    // with the fingers pointing at each other, which is a body presenting its
    // chest. A shown palm carries its fingers as UP as the palm allows, and a
    // palm shown flat — up or down, where "up" stops meaning anything — points
    // them forward instead. A gesture that wants sideways fingers is a field
    // this does not have yet, on purpose.
    //
    // **A SOLE takes no roll at all, and that is the same convention rather
    // than an exception to it** (#263). The free turn about the aimed normal
    // has to point the part's length axis somewhere the author did not say; for
    // a hand that is "up", and for a foot it is "along the leg", which is
    // exactly where the minimal arc has already left it. Rolling one anyway
    // spins the foot to stand its heel up: measured on a lying body, aiming the
    // sole with the hand's roll applied put the toe 188 mm through the floor.
    let roll = if rig.ground_contacts().contains(&limb) {
        Quat::IDENTITY
    } else {
        let out_world = turn * posed.rotations[contact] * out;
        let fingers = (out_world - toward * out_world.dot(toward)).normalize_or_zero();
        let wanted = {
            let up = Vec3::Y - toward * toward.dot(Vec3::Y);
            let flatwise = Vec3::Z - toward * toward.dot(Vec3::Z);
            if up.length() > 0.2 { up } else { flatwise }.normalize_or_zero()
        };
        if fingers != Vec3::ZERO && wanted != Vec3::ZERO {
            det::from_rotation_arc(fingers, wanted)
        } else {
            Quat::IDENTITY
        }
    };

    let parent_world = posed.rotations[parent];
    // Composed in the world and written back in the joint's own frame, scaled
    // by how far the track is into its excursion.
    let eased = det::slerp(Quat::IDENTITY, roll * turn, engaged.clamp(0.0, 1.0));
    pose.rotations[contact] = parent_world.inverse() * eased * posed.rotations[contact];
}

/// The rigid transform taking a point in the rig's rest space to where a pose
/// has carried it.
///
/// Everything a clip is written in — [`rest_contact`], [`Rig::bend_pole`], the
/// reach an offset is measured in — is stated about the rig at rest, because
/// that is the only body the author has. This is what turns those statements
/// into places on a body that is mid-stride.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    /// Orientation of the anchor in the posed body.
    rotation: Quat,
    /// Where the anchor has ended up.
    origin: Vec3,
    /// Where the anchor sits on the rig at rest.
    rest: Vec3,
}

impl Frame {
    /// The rig's own rest space, unmoved — what [`Space::World`] measures in.
    const REST: Self = Self {
        rotation: Quat::IDENTITY,
        origin: Vec3::ZERO,
        rest: Vec3::ZERO,
    };

    /// The frame `limb` is carried by: the joint its chain hangs from.
    ///
    /// **The chain's parent, not the chain's root and not the pelvis.** Not the
    /// chain root, because that is the joint the IK solve is about to rotate, so
    /// a goal stated in its frame would depend on the arm's previous pose and
    /// stop being the same gesture twice. Not the pelvis, because measured over
    /// a walk the shoulder girdle leaves the pelvis behind: the spine wind and
    /// the trunk lean move it 47 to 92 mm at moments when the root translation
    /// is exactly zero, and a goal hung off the root would carry all of that as
    /// error.
    ///
    /// A limb whose chain hangs straight off the root has no joint above it to
    /// borrow a frame from, and the root translation is the whole of what
    /// carries it.
    fn carrying(rig: &Rig, pose: &Pose, limb: Limb) -> Self {
        let anchor = rig
            .limb_chain(limb)
            .and_then(|chain| rig.joints[chain[0]].parent);
        Self::anchored(rig, pose, anchor)
    }

    /// The frame a gaze is carried by: the joint the neck chain hangs from.
    ///
    /// **Below the chest, not at it**, by [`Self::carrying`]'s own argument one
    /// part along. [`super::look_at`] spreads its turn down whatever run of
    /// chest, neck and head the body has, so every one of those is a joint the
    /// gaze is about to rotate and none of them can be the frame the gaze is
    /// measured in. The first ancestor that is neither is the trunk carrying
    /// the whole head — which is what makes a bow's gaze drop land relative to
    /// the bow, and a nod laid over a walk nod with the trunk's lean rather
    /// than against it.
    fn carrying_gaze(rig: &Rig, pose: &Pose) -> Self {
        let anchor = rig.in_zone(Zone::Head).first().copied().and_then(|head| {
            let mut at = head;
            while let Some(parent) = rig.joints[at].parent {
                if !matches!(rig.joints[parent].zone, Zone::Neck | Zone::Chest) {
                    return Some(parent);
                }
                at = parent;
            }
            None
        });
        Self::anchored(rig, pose, anchor)
    }

    /// The frame `anchor` carries, or the root's own translation where a part
    /// hangs straight off the root and there is no joint above it to borrow
    /// one from.
    fn anchored(rig: &Rig, pose: &Pose, anchor: Option<usize>) -> Self {
        let Some(anchor) = anchor else {
            return Self {
                origin: pose.translation,
                ..Self::REST
            };
        };
        let posed = pose.forward(rig);
        Self {
            rotation: posed.rotations[anchor],
            origin: posed.positions[anchor],
            rest: rig.joints[anchor].position,
        }
    }

    /// Where `point`, given in the rig's rest space, has been carried to.
    fn at(self, point: Vec3) -> Vec3 {
        self.origin + self.rotation * (point - self.rest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anim::gait::{self, Gait};
    use crate::plan::{BodyPlan, HumanoidParams};

    fn biped() -> Rig {
        Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    fn quadruped() -> Rig {
        Rig::from_skeleton(&crate::animal::named("wolf").skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    /// A hand raised and lowered.
    fn wave() -> Clip {
        Clip::new([Track::new(
            Target::Graspers,
            [
                Key::new(0.0, Vec3::ZERO),
                Key::new(0.5, Vec3::new(0.0, 0.5, 0.35)),
                Key::new(1.0, Vec3::ZERO),
            ],
        )])
    }

    #[test]
    fn a_query_finds_the_parts_a_body_actually_has() {
        // The point of naming parts semantically: a biped has two free hands, a
        // quadruped has none, and neither needs a special case.
        assert_eq!(Target::Graspers.resolve(&biped()).len(), 2);
        assert_eq!(Target::Graspers.resolve(&quadruped()).len(), 0);
        assert_eq!(Target::Contacts.resolve(&biped()).len(), 2);
        assert_eq!(Target::Contacts.resolve(&quadruped()).len(), 4);
        assert_eq!(
            Target::Just(Limb::ForeLeft).resolve(&biped()),
            vec![Limb::ForeLeft]
        );
    }

    #[test]
    fn a_gesture_a_body_cannot_make_simply_does_not_happen() {
        let rig = quadruped();
        let before = Pose::rest(&rig);
        let after = wave().pose(&rig, 0.5);
        assert_eq!(before, after, "a quadruped has no free hand to wave");
    }

    #[test]
    fn the_same_gesture_scales_to_the_body_making_it() {
        // What normalised goals buy: one description, every body, at its own
        // size — and the same shape of movement in each.
        let reach_of = |height: f32| {
            let rig = Rig::from_skeleton(
                &HumanoidParams {
                    height,
                    ..Default::default()
                }
                .skeleton(&crate::Composites::default()),
            )
            .expect("rigs");
            let joint = rig.in_zone(Zone::Extremity(Limb::ForeLeft))[0];
            let rest = Pose::rest(&rig).forward(&rig).positions[joint];
            let raised = wave().pose(&rig, 0.5).forward(&rig).positions[joint];
            (
                raised.y - rest.y,
                rig.limb_reach(Limb::ForeLeft).expect("reach"),
            )
        };

        let (small_lift, small_reach) = reach_of(1.3);
        let (large_lift, large_reach) = reach_of(2.1);

        assert!(large_lift > small_lift, "a bigger body lifts further");
        // And by the same fraction of itself.
        let ratio = (large_lift / large_reach) / (small_lift / small_reach);
        assert!(
            (ratio - 1.0).abs() < 0.15,
            "the gesture should be the same size relative to each body, got {ratio:.3}"
        );
    }

    #[test]
    fn keys_interpolate_in_goal_space() {
        let track = Track::new(
            Target::Contacts,
            [
                Key::new(0.0, Vec3::ZERO),
                Key::new(1.0, Vec3::new(0.0, 1.0, 0.0)),
            ],
        );
        assert_eq!(track.offset_at(0.0, false), Some(Vec3::ZERO));
        assert_eq!(track.offset_at(0.5, false), Some(Vec3::new(0.0, 0.5, 0.0)));
        assert_eq!(track.offset_at(1.0, false), Some(Vec3::new(0.0, 1.0, 0.0)));
    }

    #[test]
    fn keys_are_held_outside_a_clip_that_does_not_loop() {
        let track = Track::new(
            Target::Contacts,
            [Key::new(0.25, Vec3::X), Key::new(0.75, Vec3::Y)],
        );
        assert_eq!(track.offset_at(0.0, false), Some(Vec3::X));
        assert_eq!(track.offset_at(1.0, false), Some(Vec3::Y));
    }

    #[test]
    fn a_looping_clip_joins_its_end_to_its_beginning() {
        let track = Track::new(
            Target::Contacts,
            [Key::new(0.0, Vec3::ZERO), Key::new(0.5, Vec3::Y)],
        );
        // Between the last key and the first, the wrap blends back.
        let three_quarters = track.offset_at(0.75, true).expect("interpolates");
        assert!(
            (three_quarters.y - 0.5).abs() < 1e-5,
            "halfway back round, got {three_quarters:?}"
        );
        assert_eq!(track.offset_at(1.0, true), track.offset_at(0.0, true));
    }

    #[test]
    fn keys_out_of_order_are_sorted_rather_than_trusted() {
        let track = Track::new(
            Target::Contacts,
            [Key::new(1.0, Vec3::Y), Key::new(0.0, Vec3::ZERO)],
        );
        assert_eq!(track.offset_at(0.5, false), Some(Vec3::new(0.0, 0.5, 0.0)));
    }

    #[test]
    fn a_clip_leaves_alone_what_it_does_not_address() {
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        wave().apply(&rig, &mut pose, 0.5);

        // Legs are untouched by a clip that only addresses graspers.
        let legs = rig.limb_chain(Limb::HindLeft).expect("a leg");
        for joint in legs {
            assert!(
                pose.rotations[joint].is_near_identity(),
                "the legs should not have moved"
            );
        }
    }

    #[test]
    fn an_unreachable_goal_is_reported_rather_than_hidden() {
        let rig = biped();
        let far = Clip::new([Track::new(
            Target::Graspers,
            [Key::new(0.0, Vec3::new(0.0, 8.0, 0.0))],
        )]);
        let mut pose = Pose::rest(&rig);
        let straining = far.apply(&rig, &mut pose, 0.0);
        assert_eq!(straining.len(), 2, "both arms should report the shortfall");
    }

    #[test]
    fn an_empty_clip_leaves_a_body_at_rest() {
        let rig = biped();
        assert_eq!(Clip::default().pose(&rig, 0.5), Pose::rest(&rig));
    }

    #[test]
    fn playing_a_clip_is_deterministic() {
        let rig = biped();
        assert_eq!(wave().pose(&rig, 0.3), wave().pose(&rig, 0.3));
    }

    /// A body sunk, pitched and turned, which is what a gait leaves behind.
    ///
    /// Deliberately not [`Walk`]: the arm swing changes the arm's own local
    /// rotations, and how far that moves an extremity through one solve is
    /// [`solve_contact`]'s business, not this frame's. Everything here
    /// moves the body *above* the shoulder, which a goal measured in body
    /// space cannot express on its own — and it moves it three ways: a translation, a
    /// rotation below the anchor, and a rotation of the root itself — because
    /// adding `pose.translation` answers only the first.
    fn carried(rig: &Rig, sink: f32, yaw: f32) -> Pose {
        let mut pose = Pose::rest(rig);
        pose.translation.y -= sink;
        pose.rotations[0] = Rot::y(yaw);
        gait::lean(
            rig,
            &mut pose,
            &Gait::wave(rig),
            &gait::Stride::for_body(rig, 1.0),
        );
        pose
    }

    /// The hand and the elbow, as the shoulder girdle sees them.
    fn arm_from_the_girdle(rig: &Rig, pose: &Pose) -> (Vec3, Vec3) {
        let chain = rig.limb_chain(Limb::ForeLeft).expect("an arm");
        let anchor = rig.joints[chain[0]].parent.expect("a girdle");
        let hand = rig.in_zone(Zone::Extremity(Limb::ForeLeft))[0];
        let posed = pose.forward(rig);
        // Undone by the anchor's own orientation, so this is the gesture rather
        // than the gesture plus wherever the body happens to be pointing.
        let seen = |joint: usize| {
            posed.rotations[anchor].inverse() * (posed.positions[joint] - posed.positions[anchor])
        };
        (seen(hand), seen(chain[1]))
    }

    #[test]
    fn a_gesture_is_the_same_gesture_on_a_body_that_has_moved_under_it() {
        // **#49.** A goal was measured from the part's REST position, which is
        // only a body-relative statement while the body is at rest. Over a walk
        // it is not: the gait sinks the pelvis by up to 117 mm at pace 1.5 and
        // the trunk lean carries the shoulder girdle 150 mm from where it
        // started, and a goal that stayed behind sat that far high on the body
        // it was supposed to be a gesture of — measured at 191 mm, which drove
        // the arm toward its reach limit instead of toward droop.
        let rig = biped();
        let (rest_hand, rest_elbow) = {
            let mut pose = Pose::rest(&rig);
            wave().apply(&rig, &mut pose, 0.5);
            arm_from_the_girdle(&rig, &pose)
        };

        for (sink, yaw) in [
            (0.0, 0.0),
            (0.047, 0.0),
            (0.117, 0.0),
            (0.117, 0.9),
            (0.0, -1.4),
        ] {
            let mut pose = carried(&rig, sink, yaw);
            wave().apply(&rig, &mut pose, 0.5);
            let (hand, elbow) = arm_from_the_girdle(&rig, &pose);
            assert!(
                hand.distance(rest_hand) < 1e-4,
                "sunk {sink} and turned {yaw}, the hand moved {:.1} mm on the body",
                hand.distance(rest_hand) * 1000.0
            );
            // The elbow too, which is the pole's half of it: the fold direction
            // is read off the rest pose and has to travel with the goal, or the
            // arm bends on a plane that drifts with the crouch.
            assert!(
                elbow.distance(rest_elbow) < 1e-4,
                "sunk {sink} and turned {yaw}, the elbow moved {:.1} mm on the body",
                elbow.distance(rest_elbow) * 1000.0
            );
        }
    }

    #[test]
    fn a_world_goal_stays_where_it_is_while_the_body_sinks_past_it() {
        // The other half of the decision, and the reason it is a property of
        // the track rather than a fix applied everywhere: a foot on the ground
        // does not follow the pelvis down. Same clip, same body, one word
        // different, opposite behaviour.
        let rig = biped();
        let hand = rig.in_zone(Zone::Extremity(Limb::ForeLeft))[0];
        let held =
            Clip::new([Track::new(Target::Graspers, [Key::new(0.0, Vec3::ZERO)]).in_world()]);

        let mut rest = Pose::rest(&rig);
        held.apply(&rig, &mut rest, 0.0);
        let anchored = rest.forward(&rig).positions[hand];

        // The same clip, one word different, on the same sunk body.
        let follows = Clip::new([Track::new(Target::Graspers, [Key::new(0.0, Vec3::ZERO)])]);

        let mut sunk = carried(&rig, 0.117, 0.0);
        // Where the hand would have gone had nothing held it at all.
        let adrift = sunk.forward(&rig).positions[hand].distance(anchored);
        let mut body = sunk.clone();
        follows.apply(&rig, &mut body, 0.0);
        let carried_down = body.forward(&rig).positions[hand].distance(anchored);
        held.apply(&rig, &mut sunk, 0.0);
        let stayed = sunk.forward(&rig).positions[hand].distance(anchored);

        assert!(
            adrift > 0.1,
            "the body did not move far enough for this to be a test: {adrift:.4}"
        );
        // The body-space track goes down with the body, as it should.
        assert!(
            carried_down > adrift * 0.9,
            "the body-space track held the hand back: {:.1} mm of {:.1}",
            carried_down * 1000.0,
            adrift * 1000.0
        );
        // The world-space one does not. It is not exactly still, and the
        // remainder is not this frame's: the solve corrects for the way the
        // hand hangs off the wrist using an offset it read before turning the
        // wrist, so it lands short by that much (#254). Measured at 38.1 mm
        // against a body that sank 117.
        assert!(
            stayed < adrift * 0.35,
            "a world-space goal followed the body down by {:.1} mm of {:.1}",
            stayed * 1000.0,
            adrift * 1000.0
        );
    }

    #[test]
    fn the_frame_a_gesture_is_measured_in_does_not_move_when_the_limb_does() {
        // **Why the anchor is the chain's parent and not the chain's root.**
        // The root is the joint the solve is about to rotate — and something
        // has usually rotated it already, since `swing_arms` swings the arms
        // before a clip is layered over the walk. Reading the frame off it
        // would make a gesture mean one thing at the top of the arm swing and
        // another at the bottom, which is the same class of defect as #49 and
        // harder to see.
        let rig = biped();
        let chain = rig.limb_chain(Limb::ForeLeft).expect("an arm");
        let rest = Frame::carrying(&rig, &Pose::rest(&rig), Limb::ForeLeft);

        let mut swung = Pose::rest(&rig);
        swung.rotations[chain[0]] = Rot::x(-0.6);
        swung.rotations[chain[1]] = Rot::x(0.4);
        assert_eq!(
            Frame::carrying(&rig, &swung, Limb::ForeLeft),
            rest,
            "the arm's own pose moved the frame its goal is measured in"
        );

        // And it does move when the body above it does, or it would be measuring
        // nothing at all.
        assert_ne!(
            Frame::carrying(&rig, &carried(&rig, 0.117, 0.4), Limb::ForeLeft),
            rest
        );
    }

    #[test]
    fn body_space_is_what_a_track_means_unless_it_says_otherwise() {
        // Gestures are what this format is for, and a gesture is body-relative.
        let track = Track::new(Target::Graspers, [Key::new(0.0, Vec3::ZERO)]);
        assert_eq!(track.space, Space::Body);
        assert_eq!(track.in_world().space, Space::World);
    }
}
