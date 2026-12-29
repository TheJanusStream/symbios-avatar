//! How a person stands: on one leg more than the other.
//!
//! Nobody stands square. The weight is over one foot, that hip is pushed up and
//! out, the shoulders tip the other way over it, and the other leg rests with
//! its knee loose and its foot a little ahead and turned out. After a while the
//! weight goes over to that foot, the leg that bore it is free, and it takes a
//! small step to wherever it will rest next.
//!
//! [`super::Idle`] keeps the clock, the breath, the sway and the glances, and
//! hands a person's legs and trunk to this ([`crate::rig::Rig::build`]); every
//! other body it stands as it always has.

use glam::Vec3;
use rand::Rng;
use rand_pcg::Pcg64Mcg;

use super::ground::Ground;
use super::idle::IdleConfig;
use super::person::{
    Arm, ELBOW, LEGS, SIDES, STANDING, Tread, Trunk, arms, ease, either, laid_flat, stand_on,
};
use super::pose::Pose;
use crate::det::{DetMath, Rot};
use crate::plan::Limb;
use crate::rig::{Build, Rig};

/// How much of the way from between the feet to over one of them the hips go.
const OVER: f32 = 0.60;

/// The longest a foot is left where the body stopped before it is brought in.
const BRING_IN: f32 = 0.62;

/// Where one foot stands: how far from where it rests, and turned how much.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Place {
    at: Vec3,
    yaw: f32,
}

impl Place {
    fn toward(self, other: Self, share: f32) -> Self {
        Self {
            at: self.at.lerp(other.at, share),
            yaw: self.yaw + (other.yaw - self.yaw) * share,
        }
    }
}

/// A change of the leg stood on, under way.
#[derive(Clone, Copy, Debug)]
struct Shift {
    /// Seconds in, and in all.
    gone: f32,
    whole: f32,
    /// Where the leg let go of stood, and where it goes.
    free: usize,
    from: Place,
    to: Place,
}

/// What stays a person's own for as long as they stand: nobody's habits are
/// even.
#[derive(Clone, Copy, Debug)]
struct Habit {
    /// How deep into the hip they stand.
    depth: f32,
    /// How each elbow hangs, and each hand.
    elbows: [f32; 2],
    swings: [f32; 2],
    /// How the head is held.
    tilt: f32,
    turn: f32,
}

/// A person standing. See the module's own account.
#[derive(Clone, Debug)]
pub(crate) struct Stand {
    feet: [Place; 2],
    /// Whether a foot is still where the body stopped, not where it would rest.
    astray: [bool; 2],
    /// Where the weight is, from `-1` on the right foot to `1` on the left.
    weight: f32,
    shift: Option<Shift>,
    wait: f32,
    habit: Habit,
}

impl Stand {
    /// Somebody who has been standing a while.
    pub fn new(build: &Build, config: &IdleConfig, rig: &Rig, rng: &mut Pcg64Mcg) -> Self {
        let on = usize::from(rng.random::<bool>());
        let mut each = || rng.random_range(-1.0f32..1.0);
        let habit = Habit {
            depth: 0.88 + 0.12 * each(),
            elbows: [0.05 * each(), 0.05 * each()],
            swings: [0.025 * each(), 0.025 * each()],
            tilt: 0.018 * each(),
            turn: 0.035 * each(),
        };
        let mut feet = [Place::default(); 2];
        feet[on] = settled(rig, build, on);
        feet[1 - on] = resting(rig, build, 1 - on, feet[on], rng);
        Self {
            feet,
            astray: [false; 2],
            weight: SIDES[on],
            shift: None,
            wait: wait(config, rng),
            habit,
        }
    }

    /// Takes the feet as a body that has just stopped has them: see
    /// [`super::Idle::arrive`].
    pub fn arrive(&mut self, rig: &Rig, build: &Build, pose: &Pose, bearing: &[Limb]) {
        let posed = pose.forward(rig);
        let mut weight = 0.0f32;
        for (leg, &limb) in LEGS.iter().enumerate() {
            let bears = bearing.contains(&limb);
            self.astray[leg] = bears;
            let laid = bears.then(|| laid_flat(rig, build, &posed, leg)).flatten();
            self.feet[leg] = if let Some((at, yaw)) = laid {
                weight += SIDES[leg];
                let from = at - super::gait::home_of(rig, limb).unwrap_or(at);
                Place {
                    at: Vec3::new(from.x, 0.0, from.z),
                    yaw,
                }
            } else {
                Place::default()
            };
        }
        // Stood on whichever foot was down, and between them when both were.
        self.weight = weight * 0.4;
        self.shift = None;
        self.wait = 0.0;
    }

    /// Which leg the body stands on, once it stands on one.
    pub fn bearing(&self) -> Option<Limb> {
        let onto = self.shift.map_or(self.weight, |shift| -SIDES[shift.free]);
        (onto.abs() > 0.5).then(|| LEGS[usize::from(onto < 0.0)])
    }

    /// Lets time pass: begins a change of leg when the wait is over, and ends it.
    pub fn advance(
        &mut self,
        rig: &Rig,
        build: &Build,
        config: &IdleConfig,
        dt: f32,
        rng: &mut Pcg64Mcg,
    ) {
        if let Some(shift) = &mut self.shift {
            shift.gone += dt;
            if shift.gone >= shift.whole {
                self.weight = -SIDES[shift.free];
                self.feet[shift.free] = shift.to;
                self.astray[shift.free] = false;
                self.shift = None;
                self.wait = if self.astray.contains(&true) {
                    0.0
                } else {
                    wait(config, rng)
                };
            }
            return;
        }
        self.wait -= dt;
        if self.wait > 0.0 {
            return;
        }
        // The leg that goes free is one still astray, the furthest first, or
        // else the one the weight has been on.
        let off = |leg: usize| {
            if self.astray[leg] {
                self.feet[leg].at.length()
            } else {
                -1.0
            }
        };
        let astray = self.astray.contains(&true);
        let free = if astray {
            usize::from(off(1) > off(0))
        } else {
            usize::from(self.weight < 0.0)
        };
        // A foot that stays astray to be stood on takes the other near it only
        // when it is about to be brought in itself.
        let beside = if self.astray[1 - free] {
            settled(rig, build, 1 - free)
        } else {
            self.feet[1 - free]
        };
        let to = resting(rig, build, free, beside, rng);
        self.shift = Some(Shift {
            gone: 0.0,
            whole: if astray {
                BRING_IN.min(config.shift_time)
            } else {
                config.shift_time * rng.random_range(0.95..1.25)
            }
            .max(1e-3),
            free,
            from: self.feet[free],
            to,
        });
    }

    /// Stands the pose. `sway` is how far the body has drifted forward and to
    /// the left, in metres, `breath` how full the chest is from `-1` to `1`.
    #[expect(
        clippy::too_many_arguments,
        reason = "one private caller, every input a different thing it reads"
    )]
    pub fn pose<F>(
        &self,
        rig: &Rig,
        build: &Build,
        pose: &mut Pose,
        sway: (f32, f32),
        breath: f32,
        roll: f32,
        ground: &F,
    ) where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let mut feet = self.feet;
        let mut lifted = [0.0f32; 2];
        let mut soft = [0.0f32; 2];
        let mut weight = self.weight;
        if let Some(shift) = self.shift {
            let done = (shift.gone / shift.whole).clamp(0.0, 1.0);
            weight += (-SIDES[shift.free] - weight) * ease(done / 0.75);
            // The foot is free once the weight is nearly over the other.
            let went = ((done - 0.36) / 0.60).clamp(0.0, 1.0);
            feet[shift.free] = shift.from.toward(shift.to, ease(went));
            let far = (shift.to.at - shift.from.at).length();
            lifted[shift.free] = (went * std::f32::consts::PI).det_sin()
                * (far * super::speed::LIFT_OF_STRIDE).max(0.012 * ease(far / 0.02));
            soft[shift.free] = ease(went.min(1.0 - went) / 0.4);
        }

        let home =
            |leg: usize| -> Vec3 { super::gait::home_of(rig, LEGS[leg]).unwrap_or(Vec3::ZERO) };
        let stood = [0, 1].map(|leg| home(leg) + feet[leg].at);
        let middle = (stood[0] + stood[1]) * 0.5;
        let half = (stood[0].x - stood[1].x).abs() * 0.5;
        let resting = (home(0) + home(1)) * 0.5;
        // How much this stance is stood into a hip: not at all with the feet
        // far apart fore and aft, as a body stops.
        let stride = (stood[0].z - stood[1].z).abs();
        let deep = self.habit.depth
            * (1.0 - 0.35 * build.heft)
            * (1.0 - 0.7 * ease((stride - 0.12) / 0.25));
        let tall = rig.extent();
        let toward = stood[usize::from(weight < 0.0)];
        pose.translation += Vec3::new(
            middle.x - resting.x + weight * half * OVER * (0.55 + 0.45 * deep) + sway.1,
            0.0,
            (middle.z - resting.z) + (toward.z - middle.z) * 0.35 * weight.abs(),
        );

        let woman = build.femininity;
        let list = weight * deep * (0.088 + 0.030 * woman);
        let turned = weight * deep * 0.055;
        let yaw = (feet[0].yaw + feet[1].yaw) * 0.25;
        // The whole body leans about its ankles as it sways: at most a finger's
        // breadth at the head.
        let lean = (sway.0 / tall).clamp(-0.05, 0.05);
        let tipped = Rot::x(lean);
        let fill = breath * 0.010;
        let hips = Rot::y(yaw + turned) * tipped * Rot::z(list);
        let chest = Rot::y(yaw - turned * 0.6)
            * tipped
            * Rot::z(-weight * deep * (0.050 + 0.012 * woman))
            * Rot::x(-fill);
        let head = Rot::y(yaw * 0.5 + self.habit.turn)
            * Rot::z(weight * deep * 0.022 + self.habit.tilt)
            * tipped;
        Trunk {
            hips,
            chest,
            head,
            bent: [0.12, 0.52],
        }
        .apply(rig, pose);
        // The feet stay where they are while the body leans over them, so the
        // hips go forward by their share of it.
        pose.translation.z += sway.0 * rig.joints[0].position.y / tall;

        // The arm on the side the hip has gone out to hangs clear of it by
        // itself (`arms`); each keeps its own small habit.
        let each = [0, 1].map(|at| Arm {
            swing: self.habit.swings[at] - 0.015 - SIDES[at] * weight * deep * 0.03,
            out: 0.0,
            elbow: ELBOW + self.habit.elbows[at] + 0.05 * SIDES[at] * weight * deep,
            shrug: fill * 0.9 + roll * SIDES[at],
            reach: 0.0,
            wrist: 0.03,
        });
        arms(rig, pose, Rot::y(yaw * 0.7), each);

        let treads = [0, 1].map(|leg| {
            let flat = stood[leg];
            let beneath = ground(flat);
            let (up, high) = beneath.map_or((Vec3::Y, 0.0), |ground| {
                (ground.normal.normalize_or(Vec3::Y), ground.position.y)
            });
            let at = flat + Vec3::Y * (high + lifted[leg]);
            // A foot being moved hangs from its heel a little, toe last to
            // leave and first to land.
            let pitch = -(lifted[leg] * 5.0).min(0.35);
            Tread {
                leg,
                at,
                up,
                yaw: feet[leg].yaw,
                pitch,
                toes: -pitch * 0.6,
                down: lifted[leg] <= 1e-4,
                soft: soft[leg],
                plan: at,
            }
        });
        stand_on(rig, pose, &treads, STANDING, |borne, free| {
            match (borne, free) {
                (Some(borne), Some(free)) => either(borne, free, STANDING.soft),
                (one, other) => one.or(other).unwrap_or(0.0),
            }
        });
    }
}

/// How long until the weight goes over again.
fn wait(config: &IdleConfig, rng: &mut Pcg64Mcg) -> f32 {
    let (low, high) = (
        config.min_shift.min(config.max_shift).max(0.0),
        config.max_shift.max(config.min_shift).max(0.0),
    );
    if high <= low {
        low
    } else {
        rng.random_range(low..high)
    }
}

/// How much further out than it is built a standing foot goes: a man and a
/// heavy person stand a little wider, a woman a little closer.
fn apart(rig: &Rig, build: &Build, leg: usize) -> f32 {
    let home = super::gait::home_of(rig, LEGS[leg]).map_or(0.0, |home| home.x.abs());
    let wide = home * (0.10 - 0.16 * build.femininity + 0.45 * build.heft);
    // And never one foot on the other.
    wide.max(build.instep + 0.012 - home)
}

/// Where the foot stood on goes when there is nothing else to say.
fn settled(rig: &Rig, build: &Build, leg: usize) -> Place {
    Place {
        at: Vec3::new(SIDES[leg] * apart(rig, build, leg), 0.0, 0.0),
        yaw: SIDES[leg] * 0.05,
    }
}

/// Where a foot goes to rest beside the one stood on: mostly a little ahead and
/// turned out, now and then back.
fn resting(rig: &Rig, build: &Build, leg: usize, beside: Place, rng: &mut Pcg64Mcg) -> Place {
    let reach = super::speed::leg_of(rig);
    let ahead = if rng.random_range(0.0f32..1.0) < 0.78 {
        rng.random_range(0.035..0.085)
    } else {
        rng.random_range(-0.055..-0.030)
    };
    let out = rng.random_range(0.0..0.030);
    // Kept near the middle, so a body that shifts for an hour is still here.
    let z = (beside.at.z * 0.5 + ahead * reach).clamp(-0.09 * reach, 0.09 * reach);
    Place {
        at: Vec3::new(SIDES[leg] * (apart(rig, build, leg) + out * reach), 0.0, z),
        yaw: SIDES[leg] * rng.random_range(0.11..0.26),
    }
}
