//! Putting feet on the ground.
//!
//! A walk cycle authored in the air lands wrong on everything else: on a slope
//! the downhill foot floats and the uphill one sinks, on a step both do. Foot
//! placement fixes that after the fact, and it is the single change that does
//! most to make a body look like it is *in* a place rather than played back near
//! one.
//!
//! The recipe is standard and worth stating because the order matters. Probe the
//! ground beneath each planted foot; drop the pelvis by the largest downward
//! correction, so the leg that has furthest to reach can still reach without
//! straightening; then solve each leg to its own ground contact. Skipping the
//! pelvis drop is the common mistake — legs hyperextend and the body appears to
//! hover on tiptoe.
//!
//! This crate never traces a ray itself. The caller passes a closure that
//! answers "what is beneath this point?", so the same code works against a
//! physics engine, a heightmap, or a flat plane in a test.
//!
//! Feet are placed **and oriented**. A body plan's foot is not one node but a
//! heel, a ball and a toe lying across a sole, and [`level_feet`] holds
//! that sole against the ground instead of letting it ride the shin.
//!
//! What riding the shin costs, measured over a walk cycle by
//! `examples/walkaudit`: **a planted foot sinks 121 mm through the floor.**
//! The leg IK aims the joint the foot hangs from, and everything below it
//! keeps whatever orientation the rest pose left it with — so as the body
//! travels over a planted foot, the foot turns with the shin and drives its
//! toe into the ground. The sole starts a stance 33 mm under and finishes it
//! 121 mm under. A swinging foot is no better: at its lowest it is 101 mm
//! below the floor it is supposed to be swinging over.

use crate::det::{self, Rot};
use glam::{Quat, Vec3};

use super::ik::two_bone;
use super::pose::{Pose, Posed};
use super::pose_clip::PoseClip;
use crate::plan::{FootKind, Limb, Zone};
use crate::rig::Rig;

/// What lies beneath a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Where the surface is.
    pub position: Vec3,
    /// Which way it faces. Normalised.
    pub normal: Vec3,
}

impl Ground {
    /// A patch of level ground at height `y`.
    #[must_use]
    pub fn level(position: Vec3) -> Self {
        Self {
            position,
            normal: Vec3::Y,
        }
    }
}

/// Tuning for [`plant_feet`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootingConfig {
    /// Furthest the pelvis may drop, in metres.
    ///
    /// Bounds how much of a fall or a hole the body will try to absorb by
    /// crouching before it should be doing something else entirely.
    pub max_pelvis_drop: f32,
    /// Furthest a foot may be lifted onto ground above it, in metres.
    pub max_step_up: f32,
    /// Furthest the ankle may be turned to keep a sole flat, in radians.
    ///
    /// Forty degrees, which is about what an ankle has; a beast's hock or
    /// carpus turns further, whatever this says (#370). The clamp is what keeps
    /// a leg that is reaching hard from answering with a foot folded under
    /// itself: on ground the body cannot properly reach, a *visibly* strained
    /// ankle is the honest failure and a broken one is not.
    pub max_ankle: f32,
    /// How many times to probe and re-solve.
    ///
    /// Solving a leg moves its foot, which changes what is beneath it — so on
    /// anything but level ground one pass leaves the foot near the surface
    /// rather than on it. A second pass closes almost all of the remainder.
    pub passes: usize,
}

impl Default for FootingConfig {
    fn default() -> Self {
        Self {
            max_pelvis_drop: 0.35,
            max_step_up: 0.4,
            max_ankle: 0.70,
            passes: 2,
        }
    }
}

/// What foot placement did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Footing {
    /// Limbs that found ground and were solved onto it.
    pub planted: Vec<Limb>,
    /// Limbs whose ground was out of reach even after the pelvis dropped.
    pub straining: Vec<Limb>,
    /// How far the pelvis was lowered, in metres.
    pub pelvis_drop: f32,
}

impl Footing {
    /// Whether every contact found ground it could reach.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.straining.is_empty() && !self.planted.is_empty()
    }
}

/// How near the lowest point of a body a foot must be to count as standing on
/// it, in metres.
///
/// A hand's breadth. Loose enough that a walk's trailing foot still counts while
/// its heel is peeling, tight enough that a foot in flight does not: measured
/// over the shipped clip set, `Jog` alternates one contact and two, and `Sprint`
/// spends most of its cycle on one.
pub const CONTACT_SLACK: f32 = 0.1;

/// Which of a body's feet are on the ground **in this pose**.
///
/// **Not the same question as [`Rig::ground_contacts`].** That one asks which
/// limbs a body of this shape stands on — a fact about the rig, true of a biped
/// whatever it is doing. This asks which of them are down *now*, which is a
/// fact about the pose. Handing every contact to [`plant_feet_of`] drags a foot
/// that is in the air down onto the floor, which is the failure a run makes
/// obvious and a walk hides.
///
/// A foot counts if any of its extremity joints is within [`CONTACT_SLACK`] of
/// the lowest joint on the body. Measured against the body itself rather than
/// against a ground plane, because the caller may not have one yet — this is
/// what it passes to [`plant_feet_of`] to *find* the ground.
///
/// **What it does NOT do, recorded because the first version of this claimed
/// it.** It does not detect that a body is lying down or sitting. Measured on
/// the shipped artifact, `Sleeping` reports both feet and `Sitting_Idle` reports
/// both — correctly, because a body on its back has its heels on the floor
/// beside its back, and a body on a chair has its feet on the floor. The rule is
/// about height and nothing else, and a foot near the bottom of a lying body
/// really is near the ground.
///
/// A gait knows better and should say so: [`Steps::stance`] names the feet that
/// are carrying the body this instant, and passing those is strictly more
/// accurate than inferring them here. This is for motion that arrives without
/// that answer attached, which is every clip.
///
/// [`Steps::stance`]: super::gait::Steps::stance
#[must_use]
pub fn contacts_in(rig: &Rig, pose: &Pose) -> Vec<Limb> {
    if !pose.fits(rig) {
        return Vec::new();
    }
    let posed = pose.forward(rig);
    let floor = posed
        .positions
        .iter()
        .fold(f32::MAX, |low, at| low.min(at.y));
    rig.ground_contacts()
        .into_iter()
        .filter(|&limb| {
            rig.extremity_joints(limb)
                .iter()
                .any(|&joint| posed.positions[joint].y - floor < CONTACT_SLACK)
        })
        .collect()
}

/// How fast a foot may be moving, as a share of the fastest foot's speed, and
/// still count as planted.
///
/// Measured on the reference library's own `Walk`: the slowest frame-to-frame
/// step of a toe is 2.7 mm against a quickest of 97, a separation of thirty-six
/// times. A third leaves room for a foot that is peeling or settling without
/// letting a swinging one through.
pub const CONTACT_SPEED: f32 = 0.35;

/// Which of a body's feet are planted at one moment of a **clip**.
///
/// [`contacts_in`] asks only how low a foot is, and on a walk that is not enough:
/// a walking foot lifts about 150 mm at its highest, so for much of its swing it
/// is within [`CONTACT_SLACK`] of the floor and gets planted — which drags it
/// down and ruins the very motion the solve was meant to settle. This adds the
/// question that actually separates them: **a planted foot is not moving.**
///
/// **Speed is measured with the clip's root motion in, and that is not optional.**
/// A foot planted on the ground is stationary in the world while the body travels
/// over it. Play the same clip in place — root translation zeroed, which is what
/// a viewer does to compare it against a gait that stays put — and that same
/// foot slides backwards at exactly walking pace, so nothing about the in-place
/// pose can tell a plant from a skate. The answer has to be taken from the
/// travelling version and applied to whichever one is being drawn.
///
/// A foot must pass both tests: near the floor, and slower than
/// [`CONTACT_SPEED`] of the fastest foot. Sampled one frame of the clip's own
/// rate either side, so it is a property of the clip rather than of how fast
/// anything is playing it — a scrubbed clip gives the same answer as a running
/// one.
#[must_use]
pub fn contacts_during(rig: &Rig, clip: &PoseClip, time: f32) -> Vec<Limb> {
    let near = contacts_in(rig, &clip.pose(rig, time));
    if near.len() < 2 {
        return near;
    }
    let step = if clip.rate > 0.0 {
        1.0 / clip.rate
    } else {
        return near;
    };

    // With root motion, deliberately — see above. `PoseClip::pose` carries it.
    let at = |when: f32| {
        let when = if clip.looping {
            when.rem_euclid(clip.duration().max(f32::EPSILON))
        } else {
            when.clamp(0.0, clip.duration())
        };
        let pose = clip.pose(rig, when);
        let travel = pose.translation;
        // `Posed::positions` are relative to the body's own root, so the clip's
        // travel is added back: the question is where a foot is in the world the
        // body is moving through.
        pose.forward(rig)
            .positions
            .iter()
            .map(|at| *at + travel)
            .collect::<Vec<_>>()
    };
    let before = at(time - step);
    let after = at(time + step);

    let speed = |limb: Limb| -> f32 {
        rig.extremity_joints(limb)
            .iter()
            .map(|&joint| before[joint].distance(after[joint]))
            .fold(0.0f32, f32::max)
    };
    let speeds: Vec<(Limb, f32)> = near.iter().map(|&limb| (limb, speed(limb))).collect();
    let fastest = rig
        .ground_contacts()
        .into_iter()
        .map(speed)
        .fold(0.0f32, f32::max);

    speeds
        .into_iter()
        .filter(|(_, moving)| *moving <= fastest * CONTACT_SPEED)
        .map(|(limb, _)| limb)
        .collect()
}

/// Solves a body's ground contacts onto the surface beneath them.
///
/// `beneath` is asked, for each foot's current world position, what surface lies
/// under it — returning `None` where there is nothing, which leaves that leg
/// as the pose had it.
pub fn plant_feet<F>(rig: &Rig, pose: &mut Pose, beneath: F, config: &FootingConfig) -> Footing
where
    F: Fn(Vec3) -> Option<Ground>,
{
    plant_feet_of(rig, pose, &rig.ground_contacts(), beneath, config)
}

/// Solves only the named contacts onto the surface beneath them.
///
/// What a gait needs: its stance feet are carrying the body and belong on the
/// ground, while its swinging feet are travelling over that ground and must be
/// left alone. Planting everything would drag each swinging foot down and reduce
/// the walk to a shuffle.
pub fn plant_feet_of<F>(
    rig: &Rig,
    pose: &mut Pose,
    limbs: &[Limb],
    beneath: F,
    config: &FootingConfig,
) -> Footing
where
    F: Fn(Vec3) -> Option<Ground>,
{
    plant_feet_as(rig, pose, limbs, beneath, config, standing_foot(rig))
}

/// The foot a leg set on the ground stands: a beast's upright, a person's
/// carried on the shank.
fn standing_foot(rig: &Rig) -> Foot {
    if rig.anatomy.feet == FootKind::Human {
        Foot::Carried
    } else {
        Foot::Stood
    }
}

/// [`plant_feet_of`], with the legs solved holding the foot as `foot` says: a
/// beast's stride plants them in its pantograph (#378).
pub(crate) fn plant_feet_as<F>(
    rig: &Rig,
    pose: &mut Pose,
    limbs: &[Limb],
    beneath: F,
    config: &FootingConfig,
    holding: Foot,
) -> Footing
where
    F: Fn(Vec3) -> Option<Ground>,
{
    if !pose.fits(rig) {
        return Footing::default();
    }

    let contacts: Vec<Limb> = limbs.to_vec();
    let mut footing = Footing::default();

    for _ in 0..config.passes.max(1) {
        // **Level before solving, every pass, and the order is the whole of why
        // it converges.** Turning an ankle swings the contact joint hanging off
        // it, so levelling a foot that has just been planted un-plants it. The
        // solve, though, measures the contact-to-ankle offset from the pose in
        // front of it — see [`solve_contact`] — so a foot levelled first is a
        // foot the solve places correctly. What is left over is only the shin
        // rotation that same solve introduced, and the next pass takes most of
        // that out again. Measured on the default walk, the sole settles from
        // 19 mm under the floor to under 4 mm.
        //
        // Every contact, not only the planted ones: a swinging foot is pinned
        // by nothing, so levelling it is free, and it is the foot most likely
        // to be ploughing through the ground.
        level_feet_as(rig, pose, &beneath, config, holding);
        let posed = pose.forward(rig);

        // Probe before moving anything: the corrections have to be known against
        // one consistent pose, or each leg would be measured against a body that
        // had already shifted under it.
        let mut probes: Vec<(Limb, usize, Vec3)> = Vec::new();
        for &limb in &contacts {
            let Some(&foot) = rig.in_zone(Zone::Extremity(limb)).first() else {
                continue;
            };
            if let Some(ground) = beneath(posed.positions[foot]) {
                // **Where the joint goes, not where the ground is.** A contact
                // joint is inside the foot, not on its sole: on a body whose
                // foot is a chain of its own the heel node sits 29 mm up. Aimed
                // at the surface itself, every planted foot spends the whole
                // stance that far under it — which is what the sole measured
                // before this, and no amount of levelling the ankle could fix a
                // target that was simply too low.
                probes.push((limb, foot, ground.position + Vec3::Y * stand_off(rig, foot)));
            }
        }
        if probes.is_empty() {
            return footing;
        }

        // The lowest correction sets how far the body has to sink for its most
        // stretched leg to reach; ground above a foot is met by bending instead.
        let deepest = probes
            .iter()
            .map(|(_, foot, target)| target.y - posed.positions[*foot].y)
            .fold(0.0f32, f32::min);
        let remaining = config.max_pelvis_drop - footing.pelvis_drop;
        let drop = deepest.clamp(-remaining.max(0.0), 0.0);
        pose.translation.y += drop;
        footing.pelvis_drop -= drop;

        footing.planted.clear();
        footing.straining.clear();

        for (limb, foot, target) in probes {
            if target.y - posed.positions[foot].y > config.max_step_up {
                footing.straining.push(limb);
                continue;
            }

            if solve_contact_as(rig, pose, limb, target, holding) {
                footing.planted.push(limb);
            } else {
                footing.straining.push(limb);
            }
        }
    }
    if holding != Foot::Carried && rig.stands_as_beast() && rig.wings.is_none() {
        lay_toes(rig, pose, &footing.planted, &beneath);
    }

    footing
}

/// Lays the toes of a beast's planted feet along the ground.
///
/// Its foot is stood upright whatever the ground does, so that what meets a
/// slope is the toes: level as at rest, a wolf's went 17 mm into a hill of 20
/// degrees it stood facing (#577). Turned about the contact joint, which stays
/// where it was planted. A stride lays them itself, with the roll of the step
/// (`super::quadruped::articulate`).
fn lay_toes<F>(rig: &Rig, pose: &mut Pose, limbs: &[Limb], beneath: &F)
where
    F: Fn(Vec3) -> Option<Ground>,
{
    for &limb in limbs {
        let joints = rig.extremity_joints(limb);
        let [ankle, contact, _, ..] = joints[..] else {
            continue;
        };
        let posed = pose.forward_to(rig, &[ankle, contact]);
        let up = beneath(posed.positions[contact]).map_or(Vec3::Y, |ground| ground.normal);
        if up != Vec3::Y {
            let along = det::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y));
            pose.rotations[contact] = posed.rotations[ankle].inverse() * along;
        }
    }
}

/// How far above the floor a contact joint rests when the body stands.
///
/// **Read off the rest pose, because the rest pose is a body standing up.** Every
/// plan in this crate builds its bodies on `y = 0`, so the
/// height a contact joint sits at when nothing has been posed is exactly the
/// height it should be held at when it is planted. Nothing has to be measured
/// off a mesh, and a plan that puts its feet somewhere else is right for free.
///
/// Floored at zero so a body built below its own floor cannot drive its feet
/// further down.
fn stand_off(rig: &Rig, foot: usize) -> f32 {
    rig.joints[foot].position.y.max(0.0)
}

/// Turns each foot so its sole lies along the ground rather than along the shin.
///
/// **A foot is not a fixed part of the shin, and a walk is where that shows.**
/// The leg solve aims the joint the foot hangs from and stops there; everything
/// past it inherits the shin's orientation, so a planted foot rotates as the
/// body passes over it and a swinging foot points wherever the knee left it
/// pointing. Measured on the default body before this existed, the sole reached
/// 121 mm below the floor during stance and 101 mm below it mid-swing.
///
/// `beneath` answers what lies under a foot, exactly as [`plant_feet`] asks it;
/// a foot over nothing is levelled against world up, which is the right answer
/// for a foot in the air and the only one available for a foot over a hole.
///
/// **The ankle's rotation is assigned, not composed.** It is a constraint on
/// where the foot ends up rather than a contribution to a gesture — the same
/// thing the contact solve does to the hip and knee, in the same pass, and for
/// the same reason. That also makes it idempotent: levelling an already-level
/// foot changes nothing, so a caller that runs it twice is not punished.
///
/// Call after the legs are placed. Running it before [`plant_feet`] would level
/// the feet against a pose the solve is about to change.
pub fn level_feet<F>(rig: &Rig, pose: &mut Pose, beneath: F, config: &FootingConfig)
where
    F: Fn(Vec3) -> Option<Ground>,
{
    level_feet_as(rig, pose, beneath, config, standing_foot(rig));
}

/// [`level_feet`], with the legs put back holding the foot as `foot` says.
fn level_feet_as<F>(rig: &Rig, pose: &mut Pose, beneath: F, config: &FootingConfig, holding: Foot)
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let beneath = &beneath;
    if !pose.fits(rig) {
        return;
    }

    for limb in rig.ground_contacts() {
        // The joint the foot hangs from — the ankle on a body whose foot is a
        // chain of its own, the last leg node on one whose foot is an attached
        // part. `extremity_joints` answers that without either being assumed.
        let joints = rig.extremity_joints(limb);
        let (Some(&ankle), Some(&foot)) = (joints.first(), joints.get(1)) else {
            continue;
        };
        let Some(parent) = rig.joints[ankle].parent else {
            continue;
        };
        let Some(&contact) = rig.in_zone(Zone::Extremity(limb)).first() else {
            continue;
        };
        // Where the contact stands before the ankle turns. Turning an ankle
        // swings everything hanging off it, and this is the thing that must not
        // move.
        //
        // Read afresh for each limb, because levelling the last one moved the
        // leg it hangs from. One sweep for all of them was right while this
        // only assigned a rotation; it stopped being right when it started
        // putting the contact back (#257).
        let posed = pose.forward_to(rig, &[parent, foot, contact]);
        let held = posed.positions[contact];

        // Level against the ground under the foot itself, not under the ankle:
        // on a slope those are a step apart, and the sole is what has to lie
        // flat.
        let up = beneath(posed.positions[foot]).map_or(Vec3::Y, |ground| ground.normal);
        let want = det::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y));

        // What the ankle must hold locally for the foot to end up there, and
        // then how far that is from leaving it alone, so it can be clamped.
        let local = posed.rotations[parent].inverse() * want;
        pose.rotations[ankle] = folded_within(local, ankle_limit(rig, config));

        // **And then put the contact back** (#257). Levelling used to be
        // described here as free, on the grounds that a swinging foot is pinned
        // by nothing. It is not free: turning the ankle swings the contact
        // hanging off it — measured at 41.7 mm on a walk and 54.3 on a run —
        // and for a foot nothing is about to solve, nothing took it out again.
        //
        // It hid behind a second defect for as long as both existed. The
        // one-pass solve aimed the ANKLE at the goal plus the rest hang, which
        // is roughly straight up from where the contact belongs, so a foot
        // levelled afterwards landed its sole at zero by accident. Fixing the
        // solve (#254) removed the accident and left the drag showing at 11 mm.
        // The two had to land together.
        solve_contact_as(rig, pose, limb, held, holding);
    }
}

/// `local` with its turn clamped to `limit`, in radians.
///
/// **The fold is the subtle half and it is why this is one function rather than
/// two copies.** `Quat::to_axis_angle` reports the turn the short way round or
/// the long way depending on the sign of the scalar part, so a small correction
/// comes back as a nearly-full turn and a naive clamp then refuses it. Folding
/// into `-PI..=PI` first is what makes the comparison mean anything.
///
/// Two stages clamp the same joint one after the other — [`level_feet`] lays
/// the sole into the ground and [`super::gait::roll_feet`] takes it off again —
/// and while they each carried their own copy of this, only one of them had it
/// (#256).
pub(crate) fn folded_within(local: Quat, limit: f32) -> Quat {
    let (axis, angle) = det::to_axis_angle(local);
    let angle = angle.rem_euclid(std::f32::consts::TAU);
    let angle = if angle > std::f32::consts::PI {
        angle - std::f32::consts::TAU
    } else {
        angle
    };
    Rot::axis_angle(axis, angle.clamp(-limit, limit))
}

/// Solves one limb so its ground contact lands on `target`.
///
/// The leg solves to the joint *above* the contact, because the foot hangs off
/// it — aiming the ankle itself at the ground would bury the foot in it. Shared
/// with the gait engine, which places contacts for a different reason but has
/// exactly the same problem.
///
/// **Iterated, because the hang turns as the limb solves.** The offset
/// below is read off the pose, and the solve it feeds then rotates the joint it
/// was read from — so one pass lands the extremity where it *was* hanging
/// rather than on `target`, and `two_bone` reports success when it does.
///
/// **What one pass costs, measured on the default biped.** A hand lands 69.7
/// mm from its goal on a rest pose. A stance foot sits 36 mm above a flat
/// floor at pace 0.5 and 67 mm at pace 1.5 — pace-dependent, because the miss
/// is a fraction of how far the limb turned, and pace-dependent foot placement
/// is what a skate looks like. Worst of all, the **body travels 12.3% further
/// than its stride says**: a planted contact slides back under the hip by
/// `d(1 + hang/reach)` when the goal moves by `d`, and 1 + 0.09/0.71 is 1.127
/// against 1.123 measured. Every walk produced that way is 12% out against the
/// floor it is walking on.
///
/// Re-reading and re-solving is the same fixed point [`FootingConfig::passes`],
/// [`level_feet`] and the gait's own trunk angle each iterate, and for the same
/// reason: the answer moves what the question was asked about.
pub(crate) fn solve_contact(rig: &Rig, pose: &mut Pose, limb: Limb, target: Vec3) -> bool {
    // Which way the joint folds is the rig's to say, not this function's. It
    // used to be hardcoded forward here, which is right for a biped's knee and
    // a quadruped's stifle and backwards for everything else that can be
    // solved. See [`Rig::bend_pole`].
    let Some(pole) = rig.bend_pole(limb) else {
        return false;
    };
    solve_contact_with(rig, pose, limb, target, pole, standing_foot(rig))
}

/// [`solve_contact`], holding the foot as `foot` says, the fold direction the
/// rig's.
pub(crate) fn solve_contact_as(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    foot: Foot,
) -> bool {
    let Some(pole) = rig.bend_pole(limb) else {
        return false;
    };
    solve_contact_with(rig, pose, limb, target, pole, foot)
}

/// As [`solve_contact`], but with the fold direction given rather than read off
/// the rest pose.
///
/// [`Rig::bend_pole`] answers in the rig's **rest** space — it is a point thrown
/// a body's length out from where the chain's root sits on an unposed body. That
/// is the right answer for a goal which is itself in rest space, which every
/// ground contact is: the floor does not move when the pelvis does. It is the
/// wrong answer for a goal carried along by the body, because the pole would
/// then stay behind while the goal travelled, and the limb would fold on a plane
/// that drifts with the crouch. A caller that moves the goal moves the pole with
/// it, through the same transform.
pub(crate) fn solve_contact_toward(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    pole: Vec3,
) -> bool {
    solve_contact_with(rig, pose, limb, target, pole, Foot::Carried)
}

/// [`solve_contact`], keeping the foot's attitude as it stands: for the toe
/// roll, which turns the foot itself (#370). Stood again instead, a beast's
/// foot undid the toe-off roll that had just turned it, and rose 11 mm off the
/// ground by lift-off as the contact went where the roll sent it.
pub(crate) fn solve_contact_carried(rig: &Rig, pose: &mut Pose, limb: Limb, target: Vec3) -> bool {
    let Some(pole) = rig.bend_pole(limb) else {
        return false;
    };
    solve_contact_with(rig, pose, limb, target, pole, Foot::Carried)
}

/// How a leg's solve carries the foot hanging off it (#370).
///
/// **A beast's foot is most of a leg.** It hangs off a long metatarsus - a
/// dog's hock stands a third of its leg off the ground - so where the paw
/// lands depends on how the foot is held as much as on the leg above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Foot {
    /// Rigidly with the shank, as the leg folds: a person's, and what an
    /// authored pose folding a leg wants.
    #[default]
    Carried,
    /// Upright in the world, as [`level_feet`] lays it: a foot standing on
    /// the ground, which a girdle swinging the leg above it cannot tip.
    Stood,
    /// Turned with the leg above it, as a beast's stride turns it, the blade
    /// with the forearm and the metatarsus with the femur (#378). A body at rest
    /// stands [`Self::Stood`].
    Striding,
    /// Flat along the ground ahead of its ankle, the toes turned back level:
    /// a sitting or lying beast's hock or wrist on the ground and its paw
    /// before it. A leg folded under a body sunk below its own ankle cannot
    /// put a hanging foot down anywhere.
    Laid,
}

/// [`solve_contact_toward`], carrying the foot as `foot` says.
///
/// **Only a stance's solve stands it.** A leg the gait, the plant or the idle
/// sets on the ground stands its foot as [`level_feet`] lays it; a leg a clip
/// or a leap folds keeps its foot on its shank, as an authored pose folds it -
/// stood instead, a lying dog's hind feet knotted under hocks held upright -
/// or lays it flat where the clip says so.
pub(crate) fn solve_contact_with(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    pole: Vec3,
    foot: Foot,
) -> bool {
    solve_leg(rig, pose, limb, target, pole, foot, 1.0)
}

/// [`solve_contact_with`] a foot [`Foot::Laid`] only `lay` of the way, from
/// standing at `0` to flat at `1`: a clip lays a foot down as the body it
/// carries sinks, since a leg still standing cannot put its ankle on the
/// ground - laid from the first frame, every sitting beast's hind legs
/// strained and a paw floated 131 mm.
pub(crate) fn solve_contact_laid_by(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    pole: Vec3,
    lay: f32,
) -> bool {
    solve_leg(
        rig,
        pose,
        limb,
        target,
        pole,
        Foot::Laid,
        lay.clamp(0.0, 1.0),
    )
}

/// [`solve_contact_with`] a [`Foot::Stood`] foot, stood at `held` - the
/// attitude its ankle had in the pose a clip is laid over - rather than
/// upright in the pose's space (#457): a winged body's foot a clip holds
/// where it stands, which its idle stood to the slope under it. Stood
/// upright instead, the ankle swung over the contact and carried the leg
/// with it, a rolled glider's stifle 8 mm lower and into a slope it faced up
/// as it groomed or shook. On the level its idle stands it upright, as
/// [`Foot::Stood`] would.
pub(crate) fn solve_contact_held(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    pole: Vec3,
    held: Quat,
) -> bool {
    solve_leg_held(
        rig,
        pose,
        limb,
        target,
        pole,
        (Foot::Stood, 1.0),
        Some(held),
    )
}

/// The solve behind every entry above: `foot`'s attitude, a laid one `lay`
/// of the way.
fn solve_leg(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    pole: Vec3,
    foot: Foot,
    lay: f32,
) -> bool {
    solve_leg_held(rig, pose, limb, target, pole, (foot, lay), None)
}

/// [`solve_leg`], a [`Foot::Stood`] foot stood at `held` where one is given
/// ([`solve_contact_held`]) and upright where none is.
fn solve_leg_held(
    rig: &Rig,
    pose: &mut Pose,
    limb: Limb,
    target: Vec3,
    pole: Vec3,
    (foot, lay): (Foot, f32),
    held: Option<Quat>,
) -> bool {
    let Some(chain) = rig.limb_chain(limb) else {
        return false;
    };
    let Some(&contact) = rig.in_zone(Zone::Extremity(limb)).first() else {
        return false;
    };
    // A crawling bat's splayed leg is stood and swung about its own bend,
    // never a beast's stride (#424): see `winged::crawls`.
    let foot = if foot == Foot::Striding && super::winged::crawls(rig) {
        Foot::Stood
    } else {
        foot
    };

    // **A limb nothing has posed, asked for exactly where it already is, is
    // left alone** (#262). Solving is not free: `two_bone` reaches the goal and
    // then settles the bend on the POLE's plane, which is not quite the plane a
    // rest limb sits in, so the mid joint moves a little and the extremity
    // less. Every gesture in [`super::gesture`] opens and closes on a zero key
    // and paid 1.6 mm of it at both ends, which is what held their return guard
    // at five millimetres against a real drift it could not then have caught.
    //
    // **Both halves are needed, and the second one is what the gait's foot roll
    // costs.** Gating on arrival alone regressed
    // `the_part_of_the_sole_bearing_weight_does_not_move_as_the_foot_rolls`
    // from 2.2 mm of slide to 4.6: [`level_feet`] alternates pinning the ankle
    // at the attitude a roll wants against solving the leg under it, and
    // neither constraint is exact until the two agree — so a pass that arrives
    // is still a pass that has to run. What tells the two apart is not the
    // distance but whether anything has posed the limb at all: the rest
    // configuration is itself a valid answer to a rest goal, and the one the
    // body's author chose.
    //
    // **But only where the solve would draw the limb as it rests** (#449):
    // its middle joint swung no further than [`rest_swing`] reads to bend it
    // on its pole's side, and its foot turned no further than [`rest_lean`]
    // reads to stand it in `foot`'s attitude, the two together within
    // [`CONTACT_TOLERANCE`] - so where a limb goes from one side of that to
    // the other, the hand-over between its rest and the solve moves it no
    // further than the solve's own tolerance. Where the body over it is
    // turned, the rest bend and the rest foot are turned with it and the pole
    // and the attitude are not: a Glider x Bat cross standing across a 20
    // degree slope rides its trunk rolled the slope's whole 20 degrees, and
    // its hind leg rests on a plane 0.21 rad off the one every frame round it
    // solves it on. Left in its rest bend in the one frame its contact came
    // within the tolerance of the goal, its stifle went 26.7 mm out and back
    // in that frame, 63.8 mm a sixtieth at 144 frames a second. **The
    // tolerance, not the verdict's slack, and the foot as well as the
    // bend**: let through while the swing alone stayed within the verdict's
    // five millimetres or more, the hand-over still jumped by that much on
    // gentle slopes, where the swing is small - a Bat x Glider cross a degree
    // across one moved a joint 8.0 mm a sixtieth standing still at 144 frames
    // a second, against 0.7 solved every frame - and let through on the swing
    // alone, a body pitched as a slope faced up or down pitches it kept its
    // rest foot leaning off upright, a Glider x Bat cross half a degree up
    // one moving 5.1 mm. A level body's limb rests in or near its pole's
    // plane with its foot upright, so the level is left nearly as it was: a
    // person's or a beast's as it was but for one frame of a cat's idle,
    // whose paw went 0.7 mm a sixtieth out and back at 144 frames a second
    // and no longer does, and a winged body's by under a millimetre, but
    // for a Glider x Bird cross getting up from its curl, whose 5.6 mm a
    // sixtieth among frames of 3 it took down to 2.8;
    // persons and beasts on a slope stand their ankles to it, which poses
    // the limb, and never come here at all. **Nor is a stride's**
    // ([`Foot::Striding`]): its pole swings round with the stride
    // (`quadruped::side_pole`) and the gait's own passes solve the leg again
    // after this one whatever it did - solved here instead, a Cat x Horse
    // cross's forepaw walking on the level ended a hundredth of a millimetre
    // off where it walks.
    let joint = |index: usize| rig.joints[chain[index]].position;
    let span = joint(0).distance(joint(1)) + joint(1).distance(joint(2));
    let allowed = CONTACT_STRAIN.max(span * super::ik::SOFT_ZONE);
    let untouched = chain
        .iter()
        .all(|&joint| pose.rotations[joint].angle_between(Quat::IDENTITY) <= REST_SLACK);
    if untouched {
        let posed = pose.forward_to(rig, &[chain[0], chain[1], chain[2], contact]);
        if posed.positions[contact].distance(target) <= CONTACT_TOLERANCE {
            // The bend first, which costs no second sweep.
            let drawn_as_rests = || {
                let swing = rest_swing(&posed, chain, pole);
                swing <= CONTACT_TOLERANCE
                    && swing
                        + rest_lean(
                            rig,
                            pose,
                            &posed,
                            (chain, contact),
                            (foot, held),
                            (lay, target),
                        )
                        <= CONTACT_TOLERANCE
            };
            if foot == Foot::Striding || drawn_as_rests() {
                return true;
            }
        }
    }

    // **A stance stands a beast's foot up as the leg is solved** (#370). It
    // hangs off a long metatarsus - a dog's hock stands a third of its leg off
    // the ground - and carried rigidly with the shank a stride swings it, so
    // a hind paw sent 12 cm ahead of where it rests missed by 6 mm and one
    // sent 20 cm by 41, a reach the joint above it had to spare. Stood in the
    // world as [`level_feet`] lays it afterwards, the paw lands where its
    // ankle is sent, which is what the crouch's sink is reckoned for.
    let mut reached = false;
    for _ in 0..CONTACT_PASSES {
        attitude(rig, pose, chain, contact, (foot, held), lay, target);
        let posed = pose.forward_to(rig, &[chain[0], chain[2], contact]);
        // The convergence check reads the pose the *previous* pass left, which
        // costs at most one extra pass and saves resolving the leg again every
        // other one. A limb that cannot reach its goal never meets
        // the tolerance and spends the full budget, which is the right way for
        // a straining limb to be bounded rather than to spin.
        //
        // Guarded on `reached` rather than on the pass index so a limb that
        // something HAS posed always gets one solve: callers reach for this to
        // make a leg answer for an ankle they have just turned, and a foot
        // already standing where it is being sent still needs the leg moved
        // under it. The limb nothing has posed is the one exception, and it
        // returned above.
        if reached && posed.positions[contact].distance(target) <= CONTACT_TOLERANCE {
            break;
        }
        let offset = posed.positions[chain[2]] - posed.positions[contact];
        // A stride swings a leg right round its fixed pole: see `side_pole`.
        let pole = if foot == Foot::Striding {
            super::quadruped::side_pole(rig, chain, posed.positions[chain[0]], target + offset)
        } else {
            pole
        };
        // And a winged body's stride never runs its wrist into its fold
        // (#445): see `quadruped::clear_of_fold`.
        let goal = if foot == Foot::Striding && rig.wings.is_some() {
            super::quadruped::short_of_fold(rig, chain, posed.positions[chain[0]], target + offset)
        } else {
            target + offset
        };
        reached = two_bone(rig, pose, chain, goal, pole);
    }
    attitude(rig, pose, chain, contact, (foot, held), lay, target);

    // **The verdict gets its own tolerance, and a looser one.** `reached` means
    // "this limb strained" to every caller, and neither of the obvious readings
    // says that. `two_bone`'s own answer is about the joint IT was given, and
    // the goal handed to it moves every pass as the hang is re-read, so near
    // the edge of a limb's reach its verdict straddles the limit and a caller
    // sees whichever pass happened to be last — that is how a gait came to
    // report a strained leg walking on flat ground. Arrival within
    // [`CONTACT_TOLERANCE`] is too strict at the same edge: a rest-pose leg
    // stands at exactly full extension, which is where the solver deliberately
    // holds back from the singularity, so a goal that IS within reach — by two
    // tenths of a millimetre, measured — never closes the last of the distance.
    //
    // A limb missing by [`CONTACT_STRAIN`] is not straining; one missing by
    // centimetres is, and that is the case worth reporting. Since #282 the
    // hold-back is limb-relative: the soft reach limit withholds up to half
    // of [`super::ik::SOFT_ZONE`] of the chain's own span from a goal at full
    // extension, so the verdict allows the whole zone — the deliberate half,
    // and as much again for the hang wobbling across the limit — before it
    // cries strain. On the default leg that is 7.1 mm against the old flat 5.
    reached || pose.forward_to(rig, &[contact]).positions[contact].distance(target) <= allowed
}

/// How far a solve would swing `chain`'s middle joint, drawn in `posed`, to
/// fold the limb toward `pole` rather than the way it is drawn: its distance
/// off the line from the limb's top to its end, times the chord between the
/// two directions square to that line. Nought for a limb drawn straight,
/// which has no way it is drawn.
///
/// **What a solve sent where a limb already stands costs** (#449): it keeps
/// the line and turns the bend about it onto its pole's side, which is the
/// rest's own side when the limb stands as it was built and not when the
/// body above it has been turned and the pole has not.
fn rest_swing(posed: &Posed, chain: [usize; 3], pole: Vec3) -> f32 {
    let [root, mid, tip] = chain.map(|joint| posed.positions[joint]);
    let line = (tip - root).normalize_or_zero();
    let square = |run: Vec3| run - line * run.dot(line);
    let bend = square(mid - root);
    match (bend.try_normalize(), square(pole - root).try_normalize()) {
        (Some(drawn), Some(asked)) => bend.length() * drawn.distance(asked),
        _ => 0.0,
    }
}

/// How far a solve would move the foot hanging off `chain`'s last joint
/// against its contact, standing it in `foot`'s attitude ([`attitude`])
/// from the way `pose`, drawn in `posed`, holds it: the distance the ankle
/// would go from where it hangs over the contact. Nought for a carried foot,
/// and for a stood one already upright, as every foot of a level body at
/// rest is.
///
/// **The foot's half of what a solve sent where a limb already stands
/// costs** (#449), beside [`rest_swing`]'s bend: on a body pitched or
/// rolled as a slope turns it, its rest foot is turned with it, and a solve
/// stands it upright again.
fn rest_lean(
    rig: &Rig,
    pose: &Pose,
    posed: &Posed,
    (chain, contact): ([usize; 3], usize),
    (foot, held): (Foot, Option<Quat>),
    (lay, target): (f32, Vec3),
) -> f32 {
    if foot == Foot::Carried {
        return 0.0;
    }
    let mut stood = pose.clone();
    attitude(rig, &mut stood, chain, contact, (foot, held), lay, target);
    let hang = |drawn: &Posed| drawn.positions[chain[2]] - drawn.positions[contact];
    hang(&stood.forward_to(rig, &[chain[2], contact])).distance(hang(posed))
}

/// Turns the foot hanging off `chain`'s last joint to `foot`'s attitude:
/// upright in the pose's space as far as its ankle turns - the attitude
/// [`level_feet`] lays a sole in on level ground - in the leg's pantograph
/// as [`super::quadruped::stand`] stands a stride's, or laid `lay` of the way
/// flat ahead of its ankle with `contact`'s toes turned back as far; a
/// carried foot is left alone. A stood foot given `held` is stood at that
/// attitude in the pose's space instead of upright ([`solve_contact_held`]).
fn attitude(
    rig: &Rig,
    pose: &mut Pose,
    chain: [usize; 3],
    contact: usize,
    (foot, held): (Foot, Option<Quat>),
    lay: f32,
    target: Vec3,
) {
    if foot == Foot::Carried {
        return;
    }
    if foot == Foot::Striding {
        super::quadruped::stand(rig, pose, chain, target, 0.0);
        return;
    }
    let carried = pose.forward_to(rig, &[chain[1]]).rotations[chain[1]];
    if foot == Foot::Stood {
        let limit = ankle_limit(rig, &FootingConfig::default());
        // A bird's shank leans as far as its leg does, over toes that stay level.
        let hip = pose.forward_to(rig, &[chain[0]]).positions[chain[0]];
        let leans = super::winged::plumed::shank_leans(rig, chain, contact, hip, target);
        pose.rotations[chain[2]] = match held {
            Some(held) => folded_within(carried.inverse() * held, limit),
            None if leans != 0.0 => folded_within(carried.inverse() * Rot::x(leans), limit),
            None => folded_within(carried.inverse(), limit),
        };
        if held.is_none() && leans != 0.0 && rig.joints[contact].parent == Some(chain[2]) {
            pose.rotations[contact] = Rot::x(-leans);
        }
        return;
    }
    // A quarter turn about the body's across carries a foot hanging down to
    // one lying forward, and the toes it carried up with it come back down.
    let quarter = std::f32::consts::FRAC_PI_2 * lay;
    pose.rotations[chain[2]] = carried.inverse() * Rot::x(-quarter);
    if rig.joints[contact].parent == Some(chain[2]) {
        pose.rotations[contact] = Rot::x(quarter);
    }
}

/// How far a beast's ankle turns, in radians, wherever a person's would stop
/// at [`FootingConfig::max_ankle`].
///
/// **A hock or a carpus is not an ankle.** It opens and closes through most
/// of a right angle as a stride swings the leg over it, where a person's
/// ankle stops at forty degrees; held to a person's, a dog's paw sent 14 cm
/// ahead of where it rests missed by 12 mm with the hock standing it as far
/// as it was allowed, and allowed this it lands from 10 cm behind to 16
/// ahead with nothing sunk.
/// Provenance: **measured** (#370), the least that lands the default dog's
/// paws across its strides.
const BEAST_ANKLE: f32 = 1.2;

/// How far `rig`'s ankles turn under `config`: [`BEAST_ANKLE`] for a beast's,
/// at least.
pub(crate) fn ankle_limit(rig: &Rig, config: &FootingConfig) -> f32 {
    if rig.anatomy.feet == FootKind::Human {
        config.max_ankle
    } else {
        config.max_ankle.max(BEAST_ANKLE)
    }
}

/// How far a joint may be turned and still count as unposed, in radians.
///
/// **A milliradian, which is not a tolerance so much as a guard against
/// arithmetic.** The question [`solve_contact_toward`] asks with it is whether
/// anything has posed this limb at all, and the honest answer is exact
/// identity; this is only enough slack that a caller who composed a turn and
/// its inverse still reads as having done nothing. A thousandth of a radian
/// moves the reference body's ankle 0.7 mm — below the tolerance the solve
/// aims for — so nothing a pose actually means can hide under it.
const REST_SLACK: f32 = 1e-3;

/// How far an extremity may land from its goal before the limb counts as
/// straining, in metres.
///
/// **Five millimetres, an order of magnitude above [`CONTACT_TOLERANCE`].** The
/// tighter number is what the iteration aims for; this is what a caller is told
/// about. Two are needed because a limb at full extension cannot meet the first
/// even when its goal is inside its reach — see [`solve_contact_toward`] — and
/// a report that cries strain there is a report nobody can act on.
pub(crate) const CONTACT_STRAIN: f32 = 5e-3;

/// Most times [`solve_contact_toward`] will re-aim before giving up.
///
/// **Six, and in the ordinary case [`CONTACT_TOLERANCE`] stops it sooner.** The
/// correction shrinks by about a factor of four a pass — 69.7 mm, 10.8, 2.9,
/// 0.76, and so on — so the cap only binds on a goal the limb cannot reach,
/// where the extremity never arrives and no tolerance is ever met.
const CONTACT_PASSES: usize = 6;

/// How near its target an extremity has to land for the solve to stop, in
/// metres.
///
/// **Half a millimetre.** The residual after that is smaller than the line a
/// renderer would draw it with, and each further pass solves the
/// leg over again. Measured on the default biped over a
/// walk: this leaves a hand 0.1–0.3 mm from its goal and takes a walk frame
/// from 8.1 to 16.4 microseconds, against 24.0 for chasing it to a tenth of a
/// millimetre.
const CONTACT_TOLERANCE: f32 = 5e-4;

#[cfg(test)]
mod contact_tests {
    use super::*;

    use crate::anim::gait::{self, Gait, Stride};
    use crate::det::DetMath;
    use crate::plan::{BodyPlan, HumanoidParams, Zone};
    use crate::rig::Rig;

    fn biped() -> Rig {
        Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    #[test]
    fn a_contact_lands_where_it_was_aimed_rather_than_where_it_was_hanging() {
        // **#254.** `solve_contact` aims the joint the extremity hangs off, and
        // corrects for the hang with an offset read BEFORE the solve — which
        // the solve then turns. One pass left a hand 69.7 mm from its goal on a
        // rest pose while `two_bone` reported success, so nothing surfaced it.
        let rig = biped();
        let limb = Limb::ForeLeft;
        let reach = rig.limb_reach(limb).expect("reach");
        let hand = rig.in_zone(Zone::Extremity(limb))[0];
        let home = rig.joints[hand].position;

        for offset in [
            Vec3::new(0.0, 0.5, 0.35),
            Vec3::new(0.0, 0.3, 0.2),
            Vec3::new(0.05, 0.15, 0.1),
        ] {
            let mut pose = Pose::rest(&rig);
            let goal = home + offset * reach;
            let reported = solve_contact(&rig, &mut pose, limb, goal);
            let miss = pose.forward(&rig).positions[hand].distance(goal);
            assert!(
                reported,
                "{offset:?} was out of reach: missed by {miss:.4} m"
            );
            assert!(
                miss < 1e-3,
                "the hand landed {:.1} mm from the goal it was aimed at",
                miss * 1000.0
            );
        }
    }

    #[test]
    fn a_goal_crossing_the_reach_limit_moves_the_contact_smoothly() {
        // **#282.** When a goal crosses in and out of reach, the solved contact
        // must keep moving at a finite rate. It did not: the clamp to full
        // extension is where `two_bone`'s knee angle goes as `acos`, whose
        // derivative is unbounded at the straight-leg limit, and the contact
        // joint hangs off the ankle and swings with the shin — so a goal
        // sliding smoothly past the limit teleported the foot.
        //
        // Asked the only way a discontinuity can be told from a fast motion
        // (`crossing_the_walk_run_boundary` is the template, and this is
        // #1183-proof for the same reason: every figure is a relation within
        // one build): sample twice as finely and see whether the largest step
        // shrinks with the sampling. Under the hard clamp the largest contact
        // step read 7.94 / 5.06 / 3.72 mm at 240 / 480 / 960 samples, pinned
        // to the two reach crossings — shrinking at 0.64 and 0.74 per
        // doubling, heading for a floor no sampling removes. With the soft
        // limit it reads 7.94 / 4.26 / 2.44, the worst step moves OFF the
        // crossings to where the goal is genuinely fastest, and the decay is
        // 0.54 and 0.57.
        let rig = biped();
        let limb = Limb::HindLeft;
        let contact = rig.in_zone(Zone::Extremity(limb))[0];
        let home = rig.joints[contact].position;
        let reach = rig.limb_reach(limb).expect("reach");

        // A path shaped like an overshooting swing: from a raised point well
        // inside reach, out past the limit along the direction of travel, and
        // back — crossing the reach sphere once outbound and once home.
        let inside = home + Vec3::Y * (0.15 * reach);
        let outside = home + Vec3::Z * (0.80 * reach);
        let contact_at = |t: f32| {
            let goal = inside.lerp(outside, (t * std::f32::consts::PI).det_sin());
            let mut pose = Pose::rest(&rig);
            solve_contact(&rig, &mut pose, limb, goal);
            pose.forward(&rig).positions[contact]
        };
        let worst_step = |samples: usize| {
            (1..=samples).fold(0.0f32, |worst, at| {
                let a = contact_at((at - 1) as f32 / samples as f32);
                let b = contact_at(at as f32 / samples as f32);
                worst.max(a.distance(b))
            })
        };

        let steps: Vec<f32> = [240, 480, 960].map(worst_step).to_vec();
        // Six tenths rather than a half on the first doubling, as the template
        // test says: halving is what a smooth motion does exactly, and the
        // slack is for two samplings straddling the peak differently. Seven
        // tenths on the second, because by 960 samples the largest step is
        // within reach of the solver's own noise floor — the early-break pass
        // count flips between neighbouring goals and moves the answer by the
        // iterate gap at the tolerance, ~0.8 mm, which predates #282 and is
        // not what this test convicts.
        for (pair, allowed) in steps.windows(2).zip([0.6f32, 0.7]) {
            assert!(
                pair[1] <= pair[0] * allowed,
                "the contact stepped {:.1} mm and then {:.1} mm at twice the sampling — \
                 a step that does not shrink when the sampling doubles is a cliff at the \
                 reach limit, not a fast foot",
                pair[0] * 1000.0,
                pair[1] * 1000.0,
            );
        }
    }

    #[test]
    fn a_stance_foot_lands_the_same_distance_from_the_floor_at_every_pace() {
        // **#254 on the gait, which shares the solver.** The miss is the hang
        // the solve did not re-read, so it grew with how far the leg had to
        // turn: a stance contact sat 36 mm above a flat floor at pace 0.5 and
        // 67 mm at pace 1.5. What is left is the contact joint's own height
        // above the sole, which is a constant of the body and not a pace.
        let rig = biped();
        let gait = Gait::wave(&rig);
        let ground = |point: Vec3| Some(Ground::level(Vec3::new(point.x, 0.0, point.z)));

        let worst_at = |pace: f32| {
            let stride = Stride::for_body(&rig, pace);
            (0..60).fold(0.0f32, |worst, sample| {
                let mut pose = Pose::rest(&rig);
                let steps = gait::step(
                    &rig,
                    &mut pose,
                    &gait,
                    &stride,
                    sample as f32 / 60.0,
                    ground,
                );
                let posed = pose.forward(&rig);
                steps.stance.iter().fold(worst, |worst, &limb| {
                    let foot = rig.in_zone(Zone::Extremity(limb))[0];
                    worst.max(posed.positions[foot].y.abs())
                })
            })
        };

        let (slow, fast) = (worst_at(0.5), worst_at(1.5));
        assert!(
            (fast - slow).abs() < 1e-3,
            "the miss still grows with pace: {:.1} mm at 0.5 against {:.1} mm at 1.5",
            slow * 1000.0,
            fast * 1000.0
        );
    }

    #[test]
    fn levelling_a_foot_leaves_its_contact_where_it_found_it() {
        // **#257, which had to land with #254 and did not exist on its own.**
        // Levelling was described as free on the grounds that a swinging foot
        // is pinned by nothing. Turning an ankle swings the contact hanging off
        // it — measured at 41.7 mm on a walk and 54.3 on a run — and for a foot
        // nothing was about to solve, nothing took it out again.
        //
        // It hid behind #254 for as long as both existed: the one-pass solve
        // aimed the ANKLE at the goal plus the rest hang, which is roughly
        // straight up from where the contact belongs, so a foot levelled
        // afterwards landed its sole at zero by accident.
        let rig = biped();
        let gait = Gait::wave(&rig);
        let stride = Stride::for_body(&rig, 1.0);
        let ground = |point: Vec3| Some(Ground::level(Vec3::new(point.x, 0.0, point.z)));

        let mut worst_stance = 0.0f32;
        let mut worst_swing = 0.0f32;
        for sample in 0..120 {
            let cycle = sample as f32 / 120.0;
            let mut pose = Pose::rest(&rig);
            let steps = gait::step(&rig, &mut pose, &gait, &stride, cycle, ground);
            let before = pose.forward(&rig).positions;
            level_feet(&rig, &mut pose, ground, &FootingConfig::default());
            let after = pose.forward(&rig).positions;
            for &limb in &steps.stance {
                let foot = rig.in_zone(Zone::Extremity(limb))[0];
                worst_stance = worst_stance.max(before[foot].distance(after[foot]));
            }
            for &limb in &steps.swing {
                let foot = rig.in_zone(Zone::Extremity(limb))[0];
                worst_swing = worst_swing.max(before[foot].distance(after[foot]));
            }
        }
        // **2.0 → 2.5 mm** (#305): the foot's asked radii came down by a
        // third when `FOOT_KEPT` was re-measured, the contact's hang off the
        // ankle changed with them, and the residual the put-back leaves went
        // from 1.77 mm to 2.04. The put-back still runs; the state moved a
        // quarter of a millimetre and the bound is the state plus slack.
        assert!(
            worst_stance < 2.5e-3,
            "levelling dragged a stance contact {:.1} mm and nothing put it back",
            worst_stance * 1000.0
        );
        // **The put-back's promise is bounded by reach** (#265): a swing leg
        // mid-overshoot rides at the soft reach limit, and a leg at its limit
        // cannot fully answer for an ankle the levelling just turned — the
        // put-back recovers what the leg has, 10.1 mm measured at the worst
        // overshoot moment against 41.7 unrecovered before #257. The tail the
        // real sequences run re-solves the swing leg toward its own goal right
        // after the plant, which is where the rest of this comes back.
        assert!(
            worst_swing < 12e-3,
            "levelling dragged a swing contact {:.1} mm and the put-back plus the reach \
             limit should hold it near 10",
            worst_swing * 1000.0
        );
    }

    #[test]
    fn a_leg_that_falls_short_makes_the_body_sink_the_difference() {
        // **The crouch is chosen before the solve that would tell you better.**
        // It is sized with the hang the rest pose has; the solve then turns the
        // shin, which swings that hang and moves the ankle position the goal
        // implies — occasionally past full extension. Measured at 0.29 mm on
        // the default biped at one frame in 240, which `two_bone` correctly
        // refuses, so the gait reported a strained leg on level ground. `step`
        // now reads the shortfall back off the solved pose and sinks by it.
        //
        // **Asserted on where the foot ENDED UP, not on the strain flag.** At
        // full extension that flag is the wrong instrument twice over: the
        // solver holds back from the singularity by design, and the goal handed
        // to `two_bone` moves every pass as the hang is re-read, so its verdict
        // straddles the limit. How far the contact is from where the gait sent
        // it is what #254 is about and what a body shows.
        // **Asked of `Steps::asked`, not re-derived** (#264, #265): the gait
        // eases a swing between its flight's world ends now, so a test that
        // rebuilds the goal from `contact_offset` measures the easing, not a
        // defect — it read 80.2 mm of pure construction gap. And **stance
        // contacts only**: a swing mid-overshoot is *designed* to fall short —
        // the envelope fold declines to sink for the easing's overshoot and
        // the soft reach limit degrades it (#282) — while a stance goal is
        // inside the envelope by construction, so a stance miss is still
        // exactly the #254 class this test exists to catch.
        let rig = biped();
        for gait in [Gait::wave(&rig), Gait::natural(&rig)] {
            let stride = Stride::for_body(&rig, 1.0);
            let mut worst = 0.0f32;
            for sample in 0..240 {
                let cycle = sample as f32 / 240.0;
                let mut pose = Pose::rest(&rig);
                let steps = gait::step(&rig, &mut pose, &gait, &stride, cycle, |_| None);
                let posed = pose.forward(&rig);
                for &(limb, offset, _) in &steps.asked {
                    if !steps.stance.contains(&limb) {
                        continue;
                    }
                    let foot = rig.in_zone(Zone::Extremity(limb))[0];
                    let goal = rig.joints[foot].position + offset;
                    worst = worst.max(posed.positions[foot].distance(goal));
                }
            }
            // **41.72 mm before this, 2.42 mm after** — the worst any contact
            // lands from where the gait sent it, over a whole cycle on level
            // ground. The remainder is the solver's own hold-back at full
            // extension, which a rest-pose leg is permanently at — and which
            // #282 deliberately widened: the soft reach limit compresses the
            // last [`crate::anim::ik`] `SOFT_ZONE` of the extension, so a goal
            // riding exactly at full extension lands half the zone short, 4.7 mm
            // measured. The bound sits above that and still an order of
            // magnitude under the 41.72 mm regression this test exists to
            // catch.
            assert!(
                worst < 6e-3,
                "a contact ended {:.1} mm from where the gait sent it on level ground",
                worst * 1000.0
            );
        }
    }

    /// An animal of a species that flies and stands on four.
    fn webbed(kind: &str) -> Rig {
        let archetype = crate::Archetype::Animal(crate::animal::named(kind));
        crate::Avatar::build_for_shape(&crate::AvatarRecord::new("Webbed", archetype))
            .expect("it builds")
            .rig
    }

    /// **#449.** A leg nothing has posed, sent along a path through where it
    /// already stands on a body turned as a slope turns it, moves along the
    /// path, not out of its rest and back: a Glider x Bat cross standing
    /// across a 20 degree slope rides its trunk rolled the slope's 20
    /// degrees, its hind leg resting on a plane 0.21 rad off the one the
    /// solve folds it on, and left in that rest bend wherever its contact
    /// came within the solve's tolerance of the goal, its stifle went 26.7
    /// mm out and back in a frame of the driver's - here, rolled on its
    /// rest, a joint moved 23.5 mm in a step of a tenth of a millimetre.
    ///
    /// **On every grade, not only the steep one**: the body rolled and
    /// pitched every half degree from 20 one way to 20 the other, a glider,
    /// a bat and the Glider x Bat cross, all four legs - what one leg does
    /// on one roll its mirror does on the other. Let through while the
    /// swing of its bend alone stayed within the solve's five millimetres of
    /// slack, a leg still jumped by up to that slack on gentle grades, and
    /// pitched by its rest foot leaning off upright: a bat's forelegs 6.4 mm
    /// rolled 1.5 degrees, the cross's hind legs 6.0 at 4.5, a glider's hind
    /// legs 34.2 pitched 20 degrees nose up - and 11.3 at 6.5 with the swing
    /// held within the solve's own tolerance but the foot left out. Now no joint moves more than
    /// the millimetre the level's own hand-over at that tolerance costs (0.8
    /// mm, a bat's forelegs pitched half a degree). **And on a level body it
    /// is still left alone** (#262).
    #[test]
    fn a_leg_nothing_has_posed_on_a_rolled_body_moves_with_its_goal() {
        let mut failures = Vec::new();
        for name in ["fruit bat", "mouse-eared bat", "sugar glider"] {
            let rig = webbed(name);
            for limb in [
                Limb::HindLeft,
                Limb::HindRight,
                Limb::ForeLeft,
                Limb::ForeRight,
            ] {
                let chain = rig.limb_chain(limb).expect("a leg");
                let contact = rig.in_zone(Zone::Extremity(limb))[0];
                for (turn, axis) in [("rolled", Vec3::Z), ("pitched", Vec3::X)] {
                    for half in -40i8..=40 {
                        let degrees = f32::from(half) * 0.5;
                        let mut turned = Pose::rest(&rig);
                        turned.rotations[0] =
                            Rot::axis_angle(axis, degrees.to_radians()) * turned.rotations[0];
                        let home = turned.forward(&rig).positions[contact];
                        let drawn = |goal: Vec3| {
                            let mut pose = turned.clone();
                            solve_contact(&rig, &mut pose, limb, goal);
                            let posed = pose.forward(&rig);
                            [chain[1], chain[2], contact].map(|joint| posed.positions[joint])
                        };
                        // Two millimetres either side, a tenth of one at a time.
                        let mut worst = 0.0f32;
                        let mut was = drawn(home - Vec3::Y * 0.002);
                        for step in 1..=40u8 {
                            let now = drawn(home + Vec3::Y * (f32::from(step) * 1e-4 - 0.002));
                            for (a, b) in was.iter().zip(&now) {
                                worst = worst.max(a.distance(*b));
                            }
                            was = now;
                        }
                        if worst >= 1e-3 {
                            failures.push(format!(
                                "{name} {limb:?} {turn} {degrees} degrees: a joint moved {:.1} mm \
                                 as its goal moved a tenth of a millimetre",
                                worst * 1000.0
                            ));
                        }
                    }
                }
                let mut level = Pose::rest(&rig);
                let home = level.forward(&rig).positions[contact];
                assert!(solve_contact(&rig, &mut level, limb, home));
                assert!(
                    chain
                        .iter()
                        .all(|&joint| level.rotations[joint] == Pose::rest(&rig).rotations[joint]),
                    "{name} {limb:?}: a level body's unposed leg sent where it stands was solved"
                );
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_lifted_foot_is_not_a_contact_and_the_other_one_still_is() {
        // **What the pose-level question buys over the rig-level one.**
        // `Rig::ground_contacts` answers about the SHAPE and says both feet
        // whatever the body is doing, so handing it to `plant_feet_of` drags a
        // foot that is in the air down onto the floor.
        let rig = biped();
        let standing = Pose::rest(&rig);
        assert_eq!(
            contacts_in(&rig, &standing),
            rig.ground_contacts(),
            "a body at rest is standing on every foot it has"
        );

        // One leg swung well clear at the hip. Which limb is irrelevant — what
        // matters is that the answer is per foot rather than all or nothing.
        let lifted = Limb::HindLeft;
        let hip = rig
            .in_zone(Zone::UpperLimb(lifted))
            .first()
            .copied()
            .expect("a leg");
        let mut raised = Pose::rest(&rig);
        raised.rotations[hip] = Rot::x(-std::f32::consts::FRAC_PI_2);

        let down = contacts_in(&rig, &raised);
        assert!(
            !down.contains(&lifted),
            "a foot swung up to hip height was still called a contact"
        );
        assert!(
            down.contains(&lifted.mirrored()),
            "the foot still on the floor stopped being a contact"
        );
    }
    use super::*;
    use crate::det::DetMath;
    use crate::plan::{BodyPlan, HumanoidParams};

    fn biped() -> Rig {
        Rig::from_skeleton(&HumanoidParams::default().skeleton(&crate::Composites::default()))
            .expect("rigs")
    }

    /// Level ground at a fixed height.
    fn flat(height: f32) -> impl Fn(Vec3) -> Option<Ground> {
        move |point: Vec3| Some(Ground::level(Vec3::new(point.x, height, point.z)))
    }

    /// A slope rising toward `+x`.
    fn slope(grade: f32) -> impl Fn(Vec3) -> Option<Ground> {
        move |point: Vec3| {
            Some(Ground {
                position: Vec3::new(point.x, point.x * grade, point.z),
                normal: Vec3::new(-grade, 1.0, 0.0).normalize(),
            })
        }
    }

    /// The world position of one foot in the given pose.
    fn foot_of(rig: &Rig, pose: &Pose, limb: Limb) -> Vec3 {
        let joint = rig.in_zone(Zone::Extremity(limb))[0];
        pose.forward(rig).positions[joint]
    }

    #[test]
    fn a_biped_stands_on_two_feet_and_a_quadruped_on_four() {
        assert_eq!(biped().ground_contacts().len(), 2);
        let beast = Rig::from_skeleton(
            &crate::animal::named("wolf").skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        assert_eq!(beast.ground_contacts().len(), 4);
    }

    #[test]
    fn feet_meet_ground_that_is_lower_than_they_are() {
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let start = foot_of(&rig, &pose, Limb::HindLeft).y;

        let footing = plant_feet(
            &rig,
            &mut pose,
            flat(start - 0.1),
            &FootingConfig::default(),
        );
        assert!(footing.is_settled(), "{footing:?}");
        assert!(footing.pelvis_drop > 0.0, "the pelvis should sink");

        // **The contact joint lands a foot's thickness above the ground, not on
        // it.** It is inside the foot rather than on its sole, and this used to
        // assert it went to the surface itself — which put the sole of every
        // planted foot that far under the floor for the whole stance. What has
        // to hold is that the joint keeps the height it stands at, which is what
        // `stand_off` reads off the rest pose.
        for limb in [Limb::HindLeft, Limb::HindRight] {
            let landed = foot_of(&rig, &pose, limb).y;
            let foot = rig.in_zone(Zone::Extremity(limb))[0];
            let wanted = start - 0.1 + stand_off(&rig, foot);
            assert!(
                (landed - wanted).abs() < 0.02,
                "{limb:?} landed at {landed}, wanted {wanted}"
            );
        }
    }

    #[test]
    fn a_slope_is_met_by_each_foot_separately() {
        // The defect this guards against: both feet placed at one height, which
        // leaves the downhill one floating and the uphill one buried.
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let footing = plant_feet(&rig, &mut pose, slope(0.25), &FootingConfig::default());
        assert!(footing.is_settled(), "{footing:?}");

        // **Measured against the surface PLUS the foot's own stand-off**, the
        // same correction the flat-ground test above spells out: the contact
        // joint sits inside the foot rather than on its sole, so a joint exactly
        // on the surface would be a foot buried to its ankle. This used to
        // compare the joint against the bare slope and absorb the difference in
        // its tolerance, which held only while the foot happened to be thin
        // enough — #220 moved the sole onto the plan's ground plane, the
        // stand-off moved with it, and a tolerance standing in for a term
        // failed the moment the term changed.
        for limb in [Limb::HindLeft, Limb::HindRight] {
            let landed = foot_of(&rig, &pose, limb);
            let foot = rig.in_zone(Zone::Extremity(limb))[0];
            let expected = landed.x * 0.25 + stand_off(&rig, foot);
            assert!(
                (landed.y - expected).abs() < 0.02,
                "{limb:?} sits {:.3} off the slope",
                landed.y - expected
            );
        }

        let left = foot_of(&rig, &pose, Limb::HindLeft).y;
        let right = foot_of(&rig, &pose, Limb::HindRight).y;
        assert!(
            (left - right).abs() > 0.02,
            "the two feet should end at different heights on a slope"
        );
    }

    #[test]
    fn the_pelvis_drop_is_bounded() {
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let config = FootingConfig {
            max_pelvis_drop: 0.1,
            ..Default::default()
        };
        let footing = plant_feet(&rig, &mut pose, flat(-5.0), &config);
        assert!(
            footing.pelvis_drop <= 0.1 + 1e-5,
            "dropped {} past its limit",
            footing.pelvis_drop
        );
        assert!(
            !footing.straining.is_empty(),
            "an unreachable floor strains"
        );
    }

    #[test]
    fn ground_far_above_a_foot_is_refused_rather_than_climbed() {
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let config = FootingConfig {
            max_step_up: 0.05,
            ..Default::default()
        };
        let footing = plant_feet(&rig, &mut pose, flat(1.0), &config);
        assert_eq!(footing.planted.len(), 0);
        assert_eq!(footing.straining.len(), 2);
    }

    #[test]
    fn ground_that_is_not_there_leaves_the_pose_alone() {
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let before = pose.clone();
        let footing = plant_feet(&rig, &mut pose, |_| None, &FootingConfig::default());
        assert_eq!(footing, Footing::default());
        assert_eq!(pose, before);
    }

    /// The world orientation of the foot hanging off `limb`'s contact.
    fn foot_tilt(rig: &Rig, pose: &Pose, limb: Limb) -> f32 {
        let joints = rig.extremity_joints(limb);
        let posed = pose.forward(rig);
        // Where the foot's own up axis has ended up, against the world's.
        let up = posed.rotations[joints[0]] * Vec3::Y;
        up.dot(Vec3::Y).clamp(-1.0, 1.0).det_acos().to_degrees()
    }

    #[test]
    fn a_planted_foot_lies_flat_however_the_leg_leans() {
        // The defect in one sentence: the leg IK aims the joint the foot hangs
        // from and stops, so the foot rides the shin. Lean the shin and the foot
        // tips with it — which on a walk drove the sole 121 mm through the floor
        // by the end of a stance (#114).
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        // Shove the body well forward of its feet, which is what the second half
        // of a stance is: the pelvis has travelled past the planted foot.
        pose.translation.z += 0.2;
        plant_feet(&rig, &mut pose, flat(0.0), &FootingConfig::default());

        for limb in [Limb::HindLeft, Limb::HindRight] {
            let tilt = foot_tilt(&rig, &pose, limb);
            assert!(
                tilt < 5.0,
                "{limb:?} sat {tilt:.1} degrees off level with the body over it"
            );
        }
    }

    #[test]
    fn levelling_a_foot_does_not_unplant_it() {
        // The two constraints fight: turning an ankle swings the contact joint
        // hanging off it. Levelling after planting therefore undoes the plant,
        // which is why the levelling happens *inside* the solve loop and before
        // each probe. What must hold is that both are true at the end.
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        pose.translation.z += 0.15;
        let footing = plant_feet(&rig, &mut pose, flat(-0.05), &FootingConfig::default());
        assert!(footing.is_settled(), "{footing:?}");

        for limb in [Limb::HindLeft, Limb::HindRight] {
            let foot = rig.in_zone(Zone::Extremity(limb))[0];
            let landed = foot_of(&rig, &pose, limb).y;
            let wanted = -0.05 + stand_off(&rig, foot);
            assert!(
                (landed - wanted).abs() < 0.01,
                "{limb:?} levelled itself off its own footing: {landed} against {wanted}"
            );
            assert!(foot_tilt(&rig, &pose, limb) < 5.0, "{limb:?} is not flat");
        }
    }

    #[test]
    fn a_foot_on_a_slope_lies_along_it() {
        // A level foot is not the goal — a foot on the ground is. On a ramp the
        // sole should follow the ramp, which is the whole reason `level_feet`
        // takes the surface normal rather than assuming world up.
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let grade: f32 = 0.25;
        let normal = Vec3::new(0.0, 1.0, -grade).normalize();
        let ramp = |at: Vec3| {
            Some(Ground {
                position: Vec3::new(at.x, at.z * grade, at.z),
                normal,
            })
        };
        plant_feet(&rig, &mut pose, ramp, &FootingConfig::default());

        let want = normal.dot(Vec3::Y).det_acos().to_degrees();
        for limb in [Limb::HindLeft, Limb::HindRight] {
            let tilt = foot_tilt(&rig, &pose, limb);
            assert!(
                (tilt - want).abs() < 5.0,
                "{limb:?} tilted {tilt:.1} degrees on a slope of {want:.1}"
            );
        }
    }

    #[test]
    fn the_ankle_will_not_fold_further_than_an_ankle_folds() {
        // On ground the body cannot properly reach, a visibly strained ankle is
        // the honest failure; one folded through itself is not.
        let rig = biped();
        let mut pose = Pose::rest(&rig);
        let config = FootingConfig::default();
        // A surface standing on end, so levelling against it asks for a right
        // angle the clamp has to refuse.
        let wall = |at: Vec3| {
            Some(Ground {
                position: Vec3::new(at.x, 0.0, at.z),
                normal: Vec3::Z,
            })
        };
        level_feet(&rig, &mut pose, wall, &config);

        for limb in [Limb::HindLeft, Limb::HindRight] {
            let tilt = foot_tilt(&rig, &pose, limb);
            assert!(
                tilt <= config.max_ankle.to_degrees() + 1.0,
                "{limb:?} turned {tilt:.1} degrees against a clamp of {:.1}",
                config.max_ankle.to_degrees()
            );
        }
    }

    #[test]
    fn a_quadruped_plants_all_four() {
        let rig = Rig::from_skeleton(
            &crate::animal::named("wolf").skeleton(&crate::Composites::default()),
        )
        .expect("rigs");
        let mut pose = Pose::rest(&rig);
        let start = foot_of(&rig, &pose, Limb::HindLeft).y;

        let footing = plant_feet(
            &rig,
            &mut pose,
            flat(start - 0.05),
            &FootingConfig::default(),
        );
        assert_eq!(footing.planted.len(), 4, "{footing:?}");
        for limb in Limb::ALL {
            let landed = foot_of(&rig, &pose, limb).y;
            let foot = rig.in_zone(Zone::Extremity(limb))[0];
            let wanted = start - 0.05 + stand_off(&rig, foot);
            assert!(
                (landed - wanted).abs() < 0.03,
                "{limb:?} landed at {landed}, wanted {wanted}"
            );
        }
    }
}
