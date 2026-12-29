//! A bird on the water (#587): it sits on it, and paddles.
//!
//! **A bird is a boat.** Its feathers hold more air than it weighs, so it lies in
//! the water as a hull does, at a line its build and its feathers set, whatever
//! its legs are doing: its trunk level, its neck up as it stands, its wings
//! folded over its back, and only its feet at work, by turns, under it. That is
//! neither a person's crawl nor a beast's paddle, whose whole body hangs from its
//! strokes.
//!
//! # The line
//!
//! [`Rig::waterline`] says how high over the ground a bird stands on the water
//! would reach, once it floats: the one number a host needs. A body whose feet
//! are that far under the surface floats at its own line, so a host starts the
//! swim where the water is as deep and hangs the body there. **The trunk's middle
//! stays where it stands**, and only turns: a duck wading out of its depth is
//! lifted off its feet and moves nowhere, and an owl or a penguin, whose trunk
//! stands upright, lies down about it.
//!
//! # The feet
//!
//! One cycle is a stroke of each foot. The shank swings back with the web spread
//! and comes forward with the toes trailing, which every bird that swims does. At
//! rest that is hardly a stroke at all, and the body rocks and dips a little.
//!
//! # Under water
//!
//! A bird that dives lies along its way, its neck out ahead. Most kick with both
//! feet at once and keep their wings shut. One whose wings are flippers - a
//! penguin - flies: its feet trail and its wings beat.
//!
//! Provenance of every number here: **chosen by render** (#587), where nothing
//! else is said.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use super::plumed;
use crate::anim::pose::Pose;
use crate::anim::swim::{Swim, Swum};
use crate::det::{DetMath, Rot};
use crate::plan::Zone;
use crate::rig::Rig;
use crate::wing::Stroke;

/// How far nose up a trunk lies on the water, in radians, on a bird that is not at
/// home there and on one that is. One that stands more level than that keeps to
/// what it is.
const LIES: [f32; 2] = [0.38, 0.12];

/// How much of the trunk's height is under water, on a bird that is not at home
/// there, on one that is, and on one with flippers, whose bones are solid.
const DRAUGHT: [f32; 3] = [0.60, 0.45, 0.72];

/// How much further it goes down in the water at speed, and how much of its nose
/// comes down with it, as shares of the trunk's height and of how far it is up.
const SINKS: f32 = 0.05;
const LEVELS: f32 = 0.4;

/// At how many times the speed of the wave it makes a bird swims as hard as it can.
/// **A hull as long as its trunk makes a wave as long at the speed a wave of that
/// length runs**, and goes little faster: half a metre a second for a duck, whose
/// real ones swim at that. An avatar is asked for more.
const HULL_SPEEDS: f32 = 2.5;

/// How far it dips and rises with the water, as a share of the trunk's height, and
/// how far it rocks, in radians, lying still and swimming.
const DIPS: [f32; 2] = [0.022, 0.016];
const ROCKS: [f32; 2] = [0.030, 0.045];

/// How the shin runs, in radians back from straight down, and how far it swings.
const SHIN: [f32; 2] = [0.95, 0.22];
/// How the shank runs, back from straight down: the middle of its stroke, and how
/// far it swings to either side of it, lying still and swimming.
const SHANK: f32 = 0.30;
const SWINGS: [f32; 2] = [0.16, 0.95];
/// How far the toes trail behind the shank as it comes forward, in radians.
const TRAILS: f32 = 1.15;
/// How much of a stroke is its way back.
const PUSHES: f32 = 0.42;

/// How far the tail wags, in radians.
const WAGS: f32 = 0.05;

/// How far a bird that is not at home on the water holds its wings off its sides.
const HOLDS_OUT: f32 = 0.05;

/// How far over the water a floating bird carries its folded wings, as a share of
/// its trunk's height, and the furthest it lifts them for that, in radians. **A
/// fold that is right on land trails its quills in the water**: a swan's reach
/// down past its tail.
const CLEARS: f32 = 0.0;
const LIFTS: [f32; 2] = [0.20, 0.32];
/// How far a bird that is not at home there lifts its tail, in radians.
const COCKS: f32 = 0.22;

/// A flipper's stroke: how far it stands out, how far it beats up and down and how
/// far it is swept back, on the water and under it, in radians but the first.
const FLIPPER: [[f32; 3]; 2] = [[0.30, 0.10, 0.10], [0.75, 0.62, 0.30]];
/// Where the middle of that beat is, up from level.
const FLIPPER_AT: [f32; 2] = [-0.45, -0.05];

/// The steepest a diving bird points, in radians.
const POINTS: f32 = 0.95;
/// How much further back the legs of a diving bird go.
const KICKS_BACK: f32 = 0.55;

/// A bird's hull: what of it lies in the water, and how.
pub(crate) struct Hull {
    root: usize,
    /// The middle of the trunk, which its floating turns about.
    middle: Vec3,
    /// How far its nose goes down to lie as it floats, in radians.
    lays: f32,
    /// How far nose up that leaves it.
    lies: f32,
    /// How high it is there, belly to back.
    high: f32,
    /// How long, breast to rump.
    long: f32,
    /// How far over the ground it stands on the water's surface is.
    line: f32,
    /// How far it is at home there, `0..=1`.
    swims: f32,
    /// Whether its wings are flippers.
    flippers: bool,
}

impl Hull {
    /// `rig`'s, if it is a bird on two legs.
    pub(crate) fn of(rig: &Rig) -> Option<Self> {
        let swims = super::bird(rig)?.swims.clamp(0.0, 1.0);
        let root = rig.joints.iter().position(|joint| joint.parent.is_none())?;
        let trunk = || (0..rig.len()).filter(|&joint| rig.is_trunk(joint));
        let hips = rig.joints[trunk().next()?].position;
        let withers = rig.joints[rig.withers()?].position;
        let (middle, run) = ((hips + withers) * 0.5, withers - hips);
        let raised = run.y.det_atan2(run.z.max(1e-6));
        let flippers = crate::wing::vanes(rig).is_empty();
        let between = |[land, home]: [f32; 2]| land + (home - land) * swims;
        let lies = raised.min(between(LIES));
        let lays = raised - lies;
        let turn = Rot::x(lays);
        let mut low = Vec3::MAX;
        let mut top = Vec3::MIN;
        for joint in trunk() {
            let own = &rig.joints[joint];
            let at = middle + turn * (own.position - middle);
            let round = Vec3::splat(own.radius * own.scale.y);
            low = low.min(at - round);
            top = top.max(at + round);
        }
        let high = (top.y - low.y).max(1e-3);
        let draught = if flippers {
            DRAUGHT[2]
        } else {
            between([DRAUGHT[0], DRAUGHT[1]])
        };
        let line = low.y + high * draught;
        Some(Self {
            root,
            middle,
            lays,
            lies,
            high,
            long: (top.z - low.z).max(1e-3),
            line,
            swims,
            flippers,
        })
    }

    /// How far its folded wings are lifted out of the water, in radians: what the
    /// lowest of its quills asks, turned at the shoulder.
    fn lifts(&self, rig: &Rig) -> f32 {
        let turn = Rot::x(self.lays);
        let floats = |at: Vec3| self.middle + turn * (at - self.middle);
        let dry = self.line + CLEARS * self.high;
        let mut lifts = 0.0_f32;
        for vane in crate::wing::vanes(rig) {
            let Some(shoulder) = shoulder(rig, vane.joint) else {
                continue;
            };
            let hinge = floats(rig.joints[shoulder].position);
            for &corner in &vane.corners {
                let from = floats(rig.joints[vane.joint].position + corner);
                let behind = hinge.z - from.z;
                if behind > 0.25 * (hinge.y - from.y).abs() + 1e-3 {
                    lifts = lifts.max((dry - from.y) / behind);
                }
            }
        }
        lifts.min(LIFTS[0] + (LIFTS[1] - LIFTS[0]) * self.swims)
    }

    /// The fastest it swims, in metres a second.
    fn flat_out(&self) -> f32 {
        HULL_SPEEDS * (crate::anim::speed::GRAVITY * self.long / TAU).sqrt()
    }
}

/// The joint a wing turns at, up from the `quill` it holds.
fn shoulder(rig: &Rig, quill: usize) -> Option<usize> {
    let mut joint = quill;
    loop {
        let above = rig.joints[joint].parent?;
        if rig.is_trunk(above) {
            return Some(joint);
        }
        joint = above;
    }
}

impl Rig {
    /// How high over the ground it stands on the surface of the water is once this
    /// body floats, in metres, or `None` for a body that does not sit on the water:
    /// anything but a bird on its two legs.
    ///
    /// What a host puts a swimming bird at ([`crate::anim::Swim`]): its feet, as they
    /// stand, this far under the surface. Where the water is no deeper, it stands.
    #[must_use]
    pub fn waterline(&self) -> Option<f32> {
        Hull::of(self).map(|hull| hull.line)
    }
}

/// How far a bird's trunk goes down to lie on the water, in radians.
pub(crate) fn lays(rig: &Rig) -> Option<f32> {
    Hull::of(rig).map(|hull| hull.lays)
}

/// How often a bird on the water strokes, a second: hardly at all while it lies
/// there, and the faster the shorter its legs are.
pub(crate) fn strokes(rig: &Rig, pace: f32, under: f32) -> Option<f32> {
    let hull = Hull::of(rig)?;
    let leg = crate::anim::speed::leg_of(rig).max(1e-3);
    let swing = (crate::anim::speed::GRAVITY / leg).sqrt() / TAU;
    let hard = (pace / hull.flat_out()).clamp(0.0, 1.0);
    let afloat = IDLES + (FULL - IDLES) * hard;
    let dived = if hull.flippers { BEATS } else { KICKS };
    let dived = dived[0] + (dived[1] - dived[0]) * hard;
    Some(swing * (afloat + (dived - afloat) * under.clamp(0.0, 1.0)))
}

/// How often it strokes lying still and swimming as hard as it can, against how
/// often its leg would swing by itself.
const IDLES: f32 = 0.34;
const FULL: f32 = 1.9;
/// The same under water: a kick of both feet, and a flipper's beat.
const KICKS: [f32; 2] = [0.7, 1.6];
const BEATS: [f32; 2] = [0.35, 0.95];

fn mix([still, swimming]: [f32; 2], effort: f32) -> f32 {
    still + (swimming - still) * effort
}

/// Where a foot is at `phase` of its stroke: `1` ahead to `-1` behind, and how far
/// its toes trail, `0..=1`.
fn stroke(phase: f32) -> [f32; 2] {
    let at = phase.rem_euclid(1.0);
    if at < PUSHES {
        [(PI * at / PUSHES).det_cos(), 0.0]
    } else {
        let back = (at - PUSHES) / (1.0 - PUSHES);
        [-(PI * back).det_cos(), (PI * back).det_sin()]
    }
}

/// Poses a bird on the water, or under it: see the module. `None`, and nothing
/// posed, on any other body.
pub(crate) fn float(rig: &Rig, pose: &mut Pose, swim: &Swim) -> Option<Swum> {
    let hull = Hull::of(rig)?;
    let cycle = swim.cycle.rem_euclid(1.0);
    let under = super::rests::smooth(swim.under.clamp(0.0, 1.0));
    let way = Vec3::new(0.0, swim.climb, swim.pace);
    let pace = swim.pace + (way.length() - swim.pace) * under;
    let effort = super::rests::smooth((pace / hull.flat_out()).clamp(0.0, 1.0));
    let mut swum = Swum {
        effort,
        ..Swum::default()
    };

    // The trunk about its middle, and what rides on it.
    let points = if way.length() > 1e-3 {
        way.y
            .det_atan2(way.z.max(0.35 * way.length()))
            .clamp(-POINTS, POINTS)
            * (way.length() / hull.flat_out() * 4.0).min(1.0)
    } else {
        0.0
    };
    let nose_up = hull.lies * (1.0 - LEVELS * effort) * (1.0 - under) + points * under;
    let turned = hull.lays + hull.lies - nose_up;
    let rocked = if swim.carriage {
        mix(ROCKS, effort) * (cycle * TAU).det_sin() * (1.0 - under)
    } else {
        0.0
    };
    let dips = if swim.carriage {
        mix(DIPS, effort) * (cycle * TAU).det_cos() * (1.0 - 0.5 * under)
    } else {
        0.0
    };
    swum.pitch = turned;
    swum.roll = rocked;
    swum.surge = hull.high * (dips - SINKS * effort * (1.0 - under));
    let turn = Rot::z(rocked) * Rot::x(turned);
    let at = rig.joints[hull.root].position + pose.translation;
    pose.rotations[hull.root] = (turn * pose.rotations[hull.root]).normalize();
    pose.translation += (hull.middle - at) - turn * (hull.middle - at);
    pose.translation.y += swum.surge;

    // The head held as it was: every joint of the neck takes its share.
    let neck = rig.in_zone(Zone::Neck);
    let holds = if neck.is_empty() {
        rig.in_zone(Zone::Head).into_iter().take(1).collect()
    } else {
        neck
    };
    let each = turn.inverse();
    let share = 1.0 / holds.len().max(1) as f32;
    let part = crate::det::slerp(Quat::IDENTITY, each, share);
    for joint in holds {
        pose.rotations[joint] = (part * pose.rotations[joint]).normalize();
    }

    // Its feet by turns; under water both at once.
    let apart = 0.5 * (1.0 - under);
    for limb in rig.ground_contacts() {
        let phase = cycle + if limb.is_left() { 0.0 } else { apart };
        let [ahead, trails] = stroke(phase);
        let swings = mix(SWINGS, effort.max(0.6 * under));
        let back = KICKS_BACK * under;
        let shin = SHIN[0] + back - SHIN[1] * ahead * swings;
        let shank = SHANK + back - swings * ahead;
        let run = |angle: f32| Vec3::new(1.0, -angle.det_cos(), -angle.det_sin());
        let toes = TRAILS * trails * (swings / SWINGS[1]).min(1.0);
        plumed::lay_leg(rig, pose, limb, [run(shin), run(shank)], toes, 1.0);
    }

    if hull.flippers {
        // Its feet trail and its wings do the work.
        plumed::lay_back(rig, pose, 1.0);
        let beat = |of: usize| FLIPPER[0][of] + (FLIPPER[1][of] - FLIPPER[0][of]) * under;
        let hard = 0.35 + 0.65 * effort;
        let own = Stroke {
            extension: beat(0),
            elevation: mix(FLIPPER_AT, under) + beat(1) * hard * (cycle * TAU).det_cos(),
            sweep: beat(2) * hard * (cycle * TAU).det_sin(),
            reach: 0.0,
        };
        rig.stroke_wings(pose, own, own);
    } else {
        let held = HOLDS_OUT * (1.0 - hull.swims) * (1.0 - under);
        if held > 0.0 {
            rig.spread_wings(pose, held, held);
        }
        let lift = Rot::x(hull.lifts(rig) * (1.0 - under));
        let mut lifted = [None; 2];
        for vane in crate::wing::vanes(rig) {
            let side = usize::from(rig.joints[vane.joint].position.x > 0.0);
            if lifted[side].is_some() {
                continue;
            }
            lifted[side] = shoulder(rig, vane.joint);
            if let Some(joint) = lifted[side] {
                pose.rotations[joint] = (lift * pose.rotations[joint]).normalize();
            }
        }
    }
    let wag = WAGS * (0.4 + 0.6 * effort) * (cycle * TAU).det_sin();
    let cocked = COCKS * (1.0 - hull.swims) * (1.0 - under);
    rig.steer_tail(pose, 0.0, wag, -cocked);
    if under > 0.0
        && let Some(aloft) = rig.wings.as_ref().and_then(|wings| wings.aloft)
    {
        plumed::lay_tail(rig, pose, &aloft, under);
        plumed::hold_neck(rig, pose, aloft.neck.max(0.5) * under);
    }
    Some(swum)
}
