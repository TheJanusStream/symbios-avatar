//! How a person carries their body: the trunk, the arms and the feet of one
//! built from a measured figure ([`crate::human`]).
//!
//! The rest of this crate's motion is written for a body whose joints a plan
//! laid out. A person's stand where a real skeleton has them, and carry two
//! things a planned rig has not: a collar bone each side, and a foot whose ball
//! bends. This module is what uses them, and nothing else in the crate does:
//! every entry asks [`Rig::build`] first, which only a person has.
//!
//! * [`Trunk`] and [`arms`] pose the upper body from where its parts are meant
//!   to be in the world: the hips, the chest and the head each at a turn of
//!   their own, the spine sharing what lies between, the arms hung plumb
//!   whatever the chest under them does.
//! * [`stand_on`] puts both feet where they belong, each rolled over its own
//!   heel or ball, and lets the body down only as far as the legs then need.
//!   A foot up on its ball stands its ankle higher and further forward, which
//!   is why a real walker's leg can be nearly straight both when it lands and
//!   when it pushes off. Sunk for a flat foot instead, a body walks crouched.
//! * [`stride`] is what a walking and a running body does above its legs.

use glam::{Quat, Vec3};

use super::gait::{Gait, Phase, Steps, Stride, contact_heading, contact_offset, home_of, led};
use super::ground::{Footing, Ground};
use super::heading::Heading;
use super::leap::Stage;
use super::pose::{Pose, Posed};
use crate::det::{self, DetMath, Rot};
use crate::plan::{Limb, Zone};
use crate::rig::{Build, Rig};

/// The legs, left first: every pair here is in this order.
pub(crate) const LEGS: [Limb; 2] = [Limb::HindLeft, Limb::HindRight];

/// The arms, left first.
const ARMS: [Limb; 2] = [Limb::ForeLeft, Limb::ForeRight];

/// Which way out from the midline each of a pair lies.
pub(crate) const SIDES: [f32; 2] = [1.0, -1.0];

/// How firmly a body is stood on its legs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Firm {
    /// How long a loaded leg is let become, as a share of its bones laid end
    /// to end.
    loaded: f32,
    /// How far the needs of the two legs are rounded into each other, in
    /// metres. What it rounds off it adds to how far the body is let down, and
    /// a few millimetres of that are ten degrees at both knees.
    pub soft: f32,
}

/// On the way somewhere: just short of straight, about nine degrees at the
/// knee.
pub(crate) const MOVING: Firm = Firm {
    loaded: 0.997,
    soft: 0.012,
};

/// Standing: on a leg as good as straight, about four degrees.
pub(crate) const STANDING: Firm = Firm {
    loaded: 0.9994,
    soft: 0.004,
};

/// How long any leg may become.
const LONGEST: f32 = 0.9995;

/// How far a shoulder's own joint drops from the built pose, in radians. The
/// figure is built with its arms held out, which lifts the shoulders.
const SHOULDER_DROP: f32 = 0.10;

/// How far the elbow of a hanging arm is bent, in radians.
pub(crate) const ELBOW: f32 = 0.27;

/// A curve through `keys`, smooth and never past a key's own height: the slope
/// is nought at every key that is a peak or on a flat.
fn curve(keys: &[(f32, f32)], at: f32) -> f32 {
    let rise = |i: usize| (keys[i + 1].1 - keys[i].1) / (keys[i + 1].0 - keys[i].0).max(1e-6);
    let slope = |i: usize| {
        if i == 0 || i + 1 == keys.len() {
            return 0.0;
        }
        let (before, after) = (rise(i - 1), rise(i));
        if before * after <= 0.0 {
            0.0
        } else {
            2.0 * before * after / (before + after)
        }
    };
    let Some(i) = (0..keys.len() - 1).find(|&i| at <= keys[i + 1].0) else {
        return keys[keys.len() - 1].1;
    };
    let run = (keys[i + 1].0 - keys[i].0).max(1e-6);
    let t = ((at - keys[i].0) / run).clamp(0.0, 1.0);
    let (t2, t3) = (t * t, t * t * t);
    keys[i].1 * (2.0 * t3 - 3.0 * t2 + 1.0)
        + keys[i + 1].1 * (3.0 * t2 - 2.0 * t3)
        + slope(i) * run * (t3 - 2.0 * t2 + t)
        + slope(i + 1) * run * (t3 - t2)
}

/// The larger of two, the corner between them rounded over about `soft`.
pub(crate) fn either(a: f32, b: f32, soft: f32) -> f32 {
    0.5 * (a + b + ((a - b) * (a - b) + soft * soft).sqrt())
}

/// A ramp from nought to one, flat at both ends.
pub(crate) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The turns of a person's trunk, each in the body's own upright frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Trunk {
    pub hips: Quat,
    pub chest: Quat,
    pub head: Quat,
    /// How much of the turn from the hips to the chest each joint of the spine
    /// has made, from the lowest up, less the last, which is all of it.
    pub bent: [f32; 2],
}

impl Trunk {
    /// Turns the trunk, on top of whatever the pose already holds.
    pub fn apply(&self, rig: &Rig, pose: &mut Pose) -> Option<()> {
        let &neck = rig.in_zone(Zone::Neck).first()?;
        let &head = rig.in_zone(Zone::Head).first()?;
        let spine = super::gait::spine_to(rig, rig.joints[neck].parent?);
        let root = rig.joints[*spine.first()?].parent?;
        pose.rotations[root] *= self.hips;
        let mut last = self.hips;
        for (at, &joint) in spine.iter().enumerate() {
            let turned = match self.bent.get(at) {
                Some(&share) if at + 1 < spine.len() => det::slerp(self.hips, self.chest, share),
                _ => self.chest,
            };
            pose.rotations[joint] *= last.inverse() * turned;
            last = turned;
        }
        // The neck bends below and the head nods above: the lower half of the
        // way at the neck.
        let turned = det::slerp(self.chest, self.head, 0.45);
        pose.rotations[neck] *= self.chest.inverse() * turned;
        pose.rotations[head] *= turned.inverse() * self.head;
        Some(())
    }
}

/// How one arm hangs or swings.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Arm {
    /// How far forward of plumb the upper arm is, in radians.
    pub swing: f32,
    /// How much further out than it hangs, in radians.
    pub out: f32,
    /// How far the elbow is bent, in radians.
    pub elbow: f32,
    /// How far the shoulder is lifted and brought forward, in radians.
    pub shrug: f32,
    pub reach: f32,
    /// How far the hand is bent back, in radians.
    pub wrist: f32,
}

impl Default for Arm {
    fn default() -> Self {
        Self {
            swing: 0.0,
            out: 0.0,
            elbow: ELBOW,
            shrug: 0.0,
            reach: 0.0,
            wrist: 0.0,
        }
    }
}

/// Hangs both arms from wherever the trunk has carried the shoulders, plumb in
/// the body's own frame turned by `facing`, and further out by however far the
/// hips have moved out from under the shoulders.
pub(crate) fn arms(rig: &Rig, pose: &mut Pose, facing: Quat, each: [Arm; 2]) {
    let mut collars = [None; 2];
    for (at, arm) in each.iter().enumerate() {
        let Some([shoulder, ..]) = rig.limb_chain(ARMS[at]) else {
            continue;
        };
        let Some(collar) = rig.joints[shoulder].parent else {
            continue;
        };
        collars[at] = Some(collar);
        let side = SIDES[at];
        pose.rotations[collar] *=
            Rot::y(-arm.reach * side) * Rot::z((arm.shrug - SHOULDER_DROP) * side);
    }
    let posed = pose.forward(rig);
    let hips = rig
        .joints
        .iter()
        .position(|joint| joint.parent.is_none())
        .unwrap_or(0);
    for (at, arm) in each.iter().enumerate() {
        let (Some([shoulder, elbow, wrist]), Some(collar)) =
            (rig.limb_chain(ARMS[at]), collars[at])
        else {
            continue;
        };
        let side = SIDES[at];
        // How far the hip has gone out toward this arm, past the shoulder over
        // it, against how far down the arm the hip is.
        let moved = |joint: usize| {
            (facing.inverse() * (posed.positions[joint] - rig.joints[joint].position)).x * side
        };
        let past = moved(hips) - moved(shoulder);
        let long = rig.joints[shoulder]
            .position
            .distance(rig.joints[wrist].position)
            .max(0.05);
        let out = arm.out + either(past / long, 0.0, 0.03).min(0.5);
        let drop = rig.arm_drop - out;
        let want = facing * Rot::x(-arm.swing) * Rot::z(-drop * side);
        pose.rotations[shoulder] *= posed.rotations[collar].inverse() * want;
        let fold = Rot::z(drop * side) * Vec3::X;
        pose.rotations[elbow] *= Rot::axis_angle(fold, -arm.elbow);
        pose.rotations[wrist] *= Rot::axis_angle(fold, arm.wrist);
    }
}

/// The arms of a person doing nothing with them.
pub(crate) fn hang(rig: &Rig, pose: &mut Pose) {
    arms(rig, pose, Quat::IDENTITY, [Arm::default(); 2]);
}

/// One foot and where it is to be.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tread {
    /// Which of the two legs.
    pub leg: usize,
    /// Where the foot's contact joint goes with the sole laid flat.
    pub at: Vec3,
    /// The ground's own normal there.
    pub up: Vec3,
    /// Which way the foot is turned from the way it is built, in radians.
    pub yaw: f32,
    /// How far the toe is up, in radians; below nought the heel is.
    pub pitch: f32,
    /// How far the toes are bent up from the foot.
    pub toes: f32,
    /// Whether it bears on the ground.
    pub down: bool,
    /// How softly its leg comes to its full length, from `0` for one stood on to
    /// `1` for one that swings. **Eased over a step taken from a stand**: switched
    /// with `down` it took 15 mm of the length of a leg as good as straight in one
    /// frame, and moved its knee by 55 as somebody stopped dead (#593).
    pub soft: f32,
    /// Where the foot is taken to be when the body asks how far to come down:
    /// a swinging foot may be sent further than the body sinks for.
    pub plan: Vec3,
}

/// The joints of one foot: ankle, contact, ball.
fn foot_of(rig: &Rig, leg: usize) -> Option<([usize; 3], usize, usize)> {
    let limb = LEGS[leg];
    let chain = rig.limb_chain(limb)?;
    let toes = rig.in_zone(Zone::Extremity(limb));
    let &contact = toes.first()?;
    // The ball hangs off the contact, ahead of it; the toe's tip off the ball.
    let ball = toes
        .iter()
        .copied()
        .filter(|&joint| rig.joints[joint].parent == Some(contact))
        .max_by(|&a, &b| {
            let ahead = |joint: usize| rig.joints[joint].position.z;
            ahead(a).total_cmp(&ahead(b))
        })?;
    Some((chain, contact, ball))
}

/// Which way a foot points as it is built, in radians out from straight ahead.
fn toe_out(rig: &Rig, leg: usize) -> f32 {
    foot_of(rig, leg).map_or(0.0, |(chain, _, ball)| {
        let run = rig.joints[ball].position - rig.joints[chain[2]].position;
        run.x.det_atan2(run.z)
    })
}

/// Where a tread puts the ankle and how it turns it, with the foot flat at `at`.
///
/// A foot rolls over a round heel and over the ball's own joint, so each is a
/// point that stays where it is while the foot turns about it.
fn ankle_of(rig: &Rig, build: &Build, tread: &Tread, at: Vec3) -> Option<(Vec3, Quat)> {
    let (chain, contact, ball) = foot_of(rig, tread.leg)?;
    let rest = |joint: usize| rig.joints[joint].position;
    let ankle = rest(chain[2]);
    let flat = Rot::axis_angle(tread.up, tread.yaw) * det::from_rotation_arc(Vec3::Y, tread.up);
    let run = Vec3::new(rest(ball).x - ankle.x, 0.0, rest(ball).z - ankle.z).normalize_or(Vec3::Z);
    let pivot = pivot_of(rig, build, chain[2], ball, tread.pitch > 0.0);
    let axis = (flat * run).cross(tread.up).normalize_or(Vec3::NEG_X);
    let turned = Rot::axis_angle(axis, tread.pitch) * flat;
    let home = at + flat * (ankle - rest(contact));
    let hung = pivot - ankle;
    // The heel is round and rolls: its middle is as far back as the arc of it
    // the foot has still to roll over.
    let rolled = pivot.y * tread.pitch.max(0.0);
    Some((
        home + flat * hung - turned * hung - flat * run * rolled,
        turned,
    ))
}

/// Where a foot's contact is once the foot is laid flat from the way it stands
/// in a pose, about whatever part of it is on the ground, and which way it then
/// points.
pub(crate) fn laid_flat(
    rig: &Rig,
    build: &Build,
    posed: &Posed,
    leg: usize,
) -> Option<(Vec3, f32)> {
    let (chain, contact, ball) = foot_of(rig, leg)?;
    let rest = |joint: usize| rig.joints[joint].position;
    let turned = posed.rotations[chain[2]];
    let across = turned * Vec3::X;
    let yaw = (-across.z).det_atan2(across.x);
    let pivot = pivot_of(rig, build, chain[2], ball, (turned * Vec3::Z).y > 0.0);
    let pitch = (turned * Vec3::Z).y.clamp(0.0, 1.0).det_asin();
    let ahead = (Vec3::new(rest(ball).x, 0.0, rest(ball).z)
        - Vec3::new(rest(chain[2]).x, 0.0, rest(chain[2]).z))
    .normalize_or(Vec3::Z);
    let stands = posed.positions[chain[2]]
        + turned * (pivot - rest(chain[2]))
        + Rot::y(yaw) * ahead * (pivot.y * pitch);
    let at = stands + Rot::y(yaw) * (rest(contact) - pivot);
    Some((at, yaw))
}

/// The point of a foot, as it is built, that stays put while the foot rolls:
/// the middle of its round heel, or the ball's own joint.
fn pivot_of(rig: &Rig, build: &Build, ankle: usize, ball: usize, heel: bool) -> Vec3 {
    let rest = |joint: usize| rig.joints[joint].position;
    let (ankle, ball) = (rest(ankle), rest(ball));
    if !heel {
        return ball;
    }
    let run = Vec3::new(ball.x - ankle.x, 0.0, ball.z - ankle.z).normalize_or(Vec3::Z);
    let round = (build.heel * 0.5).min(ankle.y * 0.6);
    ankle - run * (build.heel - round) - Vec3::Y * (ankle.y - round)
}

/// How far a hip at `hip` has to come down for `leg` to reach an ankle at
/// `ankle`: below nought when it has height to spare.
fn need_of(rig: &Rig, leg: usize, hip: Vec3, ankle: Vec3, firm: Firm) -> f32 {
    let long = rig.limb_reach(LEGS[leg]).unwrap_or(0.0) * firm.loaded;
    // Past seven tenths of its length out to one side a leg is not stood on,
    // and the body is not let down to the floor for it.
    let across = Vec3::new(ankle.x - hip.x, 0.0, ankle.z - hip.z)
        .length()
        .min(long * 0.7);
    hip.y - ankle.y - (long * long - across * across).max(0.0).sqrt()
}

/// Stands a body on its feet: lets it down until both legs reach, and solves
/// each leg to its foot. Returns how far down that was and which legs fell
/// short, which none should.
///
/// `plan` is handed what each foot on the ground, and each off it, needs, and
/// answers with how far down the body goes.
pub(crate) fn stand_on(
    rig: &Rig,
    pose: &mut Pose,
    treads: &[Tread],
    firm: Firm,
    plan: impl Fn(Option<f32>, Option<f32>) -> f32,
) -> (f32, Vec<Limb>) {
    let Some(build) = rig.build else {
        return (0.0, Vec::new());
    };
    let posed = pose.forward(rig);
    let (mut borne, mut free) = (None, None);
    let mut legs = Vec::with_capacity(2);
    for tread in treads {
        let Some((chain, _, ball)) = foot_of(rig, tread.leg) else {
            continue;
        };
        let (Some((planned, _)), Some(goal)) = (
            ankle_of(rig, &build, tread, tread.plan),
            ankle_of(rig, &build, tread, tread.at),
        ) else {
            continue;
        };
        let need = need_of(rig, tread.leg, posed.positions[chain[0]], planned, firm);
        let side = if tread.down { &mut borne } else { &mut free };
        *side = Some(side.map_or(need, |other: f32| either(other, need, firm.soft)));
        legs.push((chain, ball, goal, *tread));
    }
    let sink = plan(borne, free);
    pose.translation.y -= sink;
    let mut short = Vec::new();
    for (chain, ball, (ankle, turned), tread) in legs {
        let front = Rot::y(tread.yaw + toe_out(rig, tread.leg) * 0.8) * Vec3::Z;
        let reach = rig.limb_reach(LEGS[tread.leg]).unwrap_or(0.0);
        if !bend_leg(rig, pose, chain, ankle, front, reach, tread.soft) {
            short.push(LEGS[tread.leg]);
        }
        let shank = pose.forward_to(rig, &[chain[1]]).rotations[chain[1]];
        pose.rotations[chain[2]] = shank.inverse() * turned;
        let run = rig.joints[ball].position - rig.joints[chain[2]].position;
        let axis = Vec3::new(run.x, 0.0, run.z)
            .cross(Vec3::Y)
            .normalize_or(Vec3::NEG_X);
        pose.rotations[ball] = Rot::axis_angle(axis, tread.toes);
    }
    (sink, short)
}

/// Bends one leg so that its ankle comes to `ankle`, the knee to its `front`: over
/// the toes, of one that stands. `soft` is [`Tread::soft`]. Says whether it reached.
pub(crate) fn bend_leg(
    rig: &Rig,
    pose: &mut Pose,
    chain: [usize; 3],
    ankle: Vec3,
    front: Vec3,
    reach: f32,
    soft: f32,
) -> bool {
    let posed = pose.forward_to(rig, &chain);
    let [hip, knee, end] = chain.map(|joint| posed.positions[joint]);
    let (thigh, shank) = (hip.distance(knee), knee.distance(end));
    let toward = ankle - hip;
    let far = toward.length();
    if far <= 1e-4 || thigh <= 1e-4 || shank <= 1e-4 {
        return false;
    }
    let way = toward / far;
    let most = reach * LONGEST;
    let stood = far.min(most);
    // A swinging leg comes to its full length smoothly rather than at a stop.
    let (from, room) = (reach * 0.97, most - reach * 0.97);
    let past = far - from;
    let swung = if past <= 0.0 {
        far
    } else {
        from + room * past / (past + room)
    };
    let solved = (stood + (swung - stood) * soft).max((thigh - shank).abs() + 1e-3);
    let bend = (front - way * front.dot(way)).normalize_or(Vec3::Z);
    let cosine = ((thigh * thigh + solved * solved - shank * shank) / (2.0 * thigh * solved))
        .clamp(-1.0, 1.0);
    let sine = (1.0 - cosine * cosine).max(0.0).sqrt();
    let bent = hip + (way * cosine + bend * sine) * thigh;
    super::ik::retarget(
        rig,
        pose,
        &chain,
        &[hip, knee, end],
        &[hip, bent, hip + way * solved],
        &posed.rotations,
    );
    far - solved <= 0.006
}

/// A person's feet through a change between a walk and a run.
///
/// The body's joints are blended through it, and blended joints let go of the
/// ground: the hips ride lower at one end than at the other, and a planted foot
/// went with them by 60 mm. So the feet are blended as places instead: one that is
/// down in both gaits stays where it is, and one that has to get anywhere else
/// steps there, off the ground by as much as it has still to go.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stepped {
    /// How far each foot's ball was from where the new gait has it.
    apart: [Vec3; 2],
    /// Where in its swing each was first seen, and how much of its way over it
    /// still has to go by that swing: it is there by the time it lands.
    swung: [(Option<f32>, f32); 2],
}

impl Stepped {
    /// Between the last two poses drawn and the first of the new gait, `share`
    /// being this frame's length over the last one's.
    pub fn between(rig: &Rig, last: [&Pose; 2], new: &Pose, share: f32) -> Option<Self> {
        let balls = |pose: &Pose| -> Option<[Vec3; 2]> {
            let posed = pose.forward(rig);
            let at = |leg| foot_of(rig, leg).map(|(_, _, ball)| posed.positions[ball]);
            Some([at(0)?, at(1)?])
        };
        let (before, now, new) = (balls(last[0])?, balls(last[1])?, balls(new)?);
        // Less than this, in metres, is a planted foot rolling a little further
        // in one gait than in the other.
        const PLANTED: f32 = 0.03;
        Some(Self {
            apart: [0, 1].map(|leg| {
                let apart = now[leg] + (now[leg] - before[leg]) * share - new[leg];
                let over = Vec3::new(apart.x, 0.0, apart.z).length();
                if over < PLANTED { Vec3::ZERO } else { apart }
            }),
            swung: [(None, 1.0); 2],
        })
    }

    /// Puts the feet of the blended `pose` where they belong, `through` the
    /// blend from `0` to `1`; `new` is the pose blended toward.
    pub fn settle(&self, rig: &Rig, new: &Pose, pose: &mut Pose, through: f32) {
        let (wanted, blended) = (new.forward(rig), pose.forward(rig));
        for (leg_at, apart) in self.apart.iter().enumerate() {
            let Some((chain, _, ball)) = foot_of(rig, leg_at) else {
                continue;
            };
            // The foot keeps the turn the blend gives it, about its ball.
            let turned = blended.rotations[chain[2]];
            let hung = rig.joints[ball].position - rig.joints[chain[2]].position;
            let left = *apart * (1.0 - ease(through)) * self.swung[leg_at].1;
            let lift = (0.3 * Vec3::new(left.x, 0.0, left.z).length()).min(0.05);
            let to = wanted.positions[ball] + left.with_y(left.y.max(lift)) - turned * hung;
            let front = turned * Vec3::Z;
            let front = Rot::y(front.x.det_atan2(front.z)) * Vec3::Z;
            let reach = rig.limb_reach(LEGS[leg_at]).unwrap_or(0.0);
            bend_leg(rig, pose, chain, to, front, reach, 0.0);
            let shank = pose.forward_to(rig, &[chain[1]]).rotations[chain[1]];
            pose.rotations[chain[2]] = shank.inverse() * turned;
        }
    }

    /// Says that the foot of `limb` is `t` through its swing.
    pub fn swing(&mut self, limb: Limb, t: f32) {
        // One about to land would have to be thrown over; it takes the length of
        // the blend.
        const LATE: f32 = 0.6;
        if let Some(leg) = LEGS.iter().position(|&one| one == limb) {
            let (first, left) = &mut self.swung[leg];
            let first = *first.get_or_insert(t);
            if first < LATE && t >= first {
                *left = left.min(1.0 - ease((t - first) / (1.0 - first)));
            }
        }
    }
}

/// How much of an ordinary walking step this stride's is, and how much of a run
/// the gait is, both from nought up.
fn effort(rig: &Rig, gait: &Gait, stride: &Stride) -> (f32, f32) {
    let leg = super::speed::leg_of(rig).max(1e-3);
    let step = stride.length / (gait.duty.max(0.05) * 2.0 * leg);
    let run = ((0.5 - gait.duty) / (0.5 - super::gait::RUN_DUTY)).clamp(0.0, 1.0);
    ((step / 0.8).clamp(0.0, 1.4), run)
}

/// How far in toward the midline each foot is brought by a stride going ahead.
/// A walker's feet land nearly under the body, a runner's more so; a heavy
/// person's thighs keep them apart, and no foot may land on the other. And each
/// falls a little behind where it stands under the hip, or, said the other way,
/// the body is carried ahead of the middle of its stride: a leg reaches further
/// behind, up on its ball, than it does in front.
pub(crate) fn narrowed(rig: &Rig, limb: Limb, gait: &Gait, stride: &Stride) -> Option<Vec3> {
    let build = rig.build?;
    if gait.duty >= 1.0 {
        return None;
    }
    let home = home_of(rig, limb)?;
    let (step, run) = effort(rig, gait, stride);
    let along = Heading::toward(stride.direction).along();
    // All of it straight ahead, half of it backing up, none of it sideways.
    let ahead = along * along * if along < 0.0 { 0.5 } else { 1.0 };
    let share = 0.60 - 0.06 * build.femininity + 0.25 * build.heft - 0.12 * run;
    let to = (home.x.abs() * share)
        .max(build.instep + 0.006)
        .min(home.x.abs());
    let much = (step * 1.6).min(1.0) * ahead;
    let behind = 0.110 * super::speed::leg_of(rig) * step.min(1.2) * (1.0 + 0.24 * run) * ahead;
    Some(
        Vec3::X * (home.x.signum() * (to - home.x.abs()) * much)
            - stride.direction.normalize_or_zero() * behind,
    )
}

/// How a foot is pitched and its toes bent at this point of the cycle.
fn roll(phase: Phase, duty: f32, step: f32, run: f32) -> (f32, f32) {
    // A walker lands on the heel; a runner nearly flat, the ball a touch first.
    let strike = 0.40 * step.min(1.05) * (1.0 - 1.50 * run);
    let push = (0.82 * step.min(1.1)).min(0.86) + 0.15 * run;
    // One clock for the whole cycle, so the foot leaves the ground turning as
    // fast as it was turning on it.
    let (down, up) = (duty, 1.0 - duty);
    let at = match phase {
        Phase::Stance(t) => t * down,
        Phase::Swing(t) => down + t * up,
    };
    let pitch = curve(
        &[
            (0.0, strike),
            (0.17 * down, 0.0),
            ((0.46 - 0.10 * run) * down, 0.0),
            (0.78 * down, -0.36 * push),
            (down, -push),
            (down + 0.13 * up, -push * (1.06 + 0.35 * run)),
            (down + 0.62 * up, -0.02),
            (down + 0.88 * up, strike),
            (1.0, strike),
        ],
        at,
    );
    let toes = match phase {
        Phase::Stance(_) => (-pitch).max(0.0),
        Phase::Swing(t) => (-pitch).max(0.0) * (1.0 - ease(t / 0.32)),
    };
    (pitch, toes)
}

/// Where the left foot is in its own cycle, nought as its heel lands.
fn left_foot(gait: &Gait, cycle: f32) -> f32 {
    let at = gait.limbs.iter().position(|&limb| limb == Limb::HindLeft);
    let offset = at
        .and_then(|at| gait.offsets.get(at))
        .copied()
        .unwrap_or(0.0);
    (cycle - offset).rem_euclid(1.0)
}

/// What a walking or running body does above its legs: the hips turn with the
/// legs and the shoulders against them, the hips drop on the side whose foot is
/// off the ground and move over the one that is down, the whole leans into the
/// way it goes, the head stays level over it, and the arms swing against the
/// legs from shoulders that turn a little with them.
///
/// `level` holds the head level; without it the head goes with the chest.
pub(crate) fn stride(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    steps: &mut Steps,
    cycle: f32,
    level: bool,
) {
    let Some(build) = rig.build else {
        return;
    };
    if gait.duty >= 1.0 {
        hang(rig, pose);
        return;
    }
    let (step, run) = effort(rig, gait, stride);
    let heading = Heading::toward(stride.direction);
    let ahead = heading.along() * heading.reach();
    let tall = rig.extent() / 1.74;
    let beat = |lag: f32| (left_foot(gait, cycle) - lag) * std::f32::consts::TAU;
    let woman = build.femininity;

    // Past the middle of a stance the body has gone over the foot: a quarter of
    // the cycle after its heel landed, less a little, the hips are over it.
    let over = beat(-0.02).det_sin() * (0.45 + 0.55 * step.min(1.0));
    pose.translation.x += over * tall * (0.020 + 0.012 * build.heft) * (1.0 - 0.6 * run);

    let turn = -beat(0.0).det_cos() * ahead * step * (0.075 + 0.020 * woman + 0.05 * run);
    let list =
        beat(-0.04).det_sin() * (0.35 + 0.65 * step) * (0.055 + 0.022 * woman) * (1.0 - 0.3 * run);
    let wound = -turn * (1.05 - 0.15 * woman + 0.35 * run);

    // The lean, and into a turn the bank with it.
    let pitch = (0.045 * step + 0.10 * run * step).min(0.20);
    let bank = super::gait::bank_of(rig, gait, stride);
    let way = stride.direction.normalize_or(Vec3::Z);
    let lean =
        (way * pitch * if ahead < 0.0 { 0.5 } else { 1.0 } + Vec3::X * bank).clamp_length_max(0.30);
    let tip = |share: f32| {
        Rot::axis_angle(
            Vec3::Y.cross(lean).normalize_or(Vec3::X),
            lean.length() * share,
        )
    };

    let hips = tip(0.55) * Rot::y(turn) * Rot::z(list);
    let chest = tip(1.35) * Rot::y(wound) * Rot::z(-list * 0.30);
    let head = if level { Rot::y(wound * 0.10) } else { chest };
    Trunk {
        hips,
        chest,
        head,
        bent: [0.22, 0.60],
    }
    .apply(rig, pose);

    // An arm goes with the other side's leg, a little behind it, and further
    // back than forward; running it is folded and driven.
    let wide = (0.32 * step * (1.0 + 0.08 * woman) + 0.18 * run) * ahead;
    let each = [0, 1].map(|at| {
        let drive = -SIDES[at] * beat(0.05).det_cos();
        let late = -SIDES[at] * beat(0.12).det_cos();
        let fore = late.max(0.0);
        Arm {
            swing: wide * drive - 0.11 * step * ahead.max(0.0) - 0.05 * run,
            out: 0.02 * step + 0.10 * run,
            elbow: ELBOW
                + 0.05 * step
                + (0.16 * step * fore) * (1.0 - run) * ahead.abs()
                + run * (1.15 + 0.22 * drive),
            shrug: 0.02 * run,
            reach: 0.07 * drive * step * ahead,
            wrist: 0.10 * late * step * (1.0 - run) * ahead,
        }
    });
    arms(rig, pose, tip(0.4) * Rot::y(wound * 0.6), each);
    remember(rig, pose, steps);
}

/// Notes where each foot is once the trunk has moved, both the standing and the
/// swinging, so that [`tread`] can tell whether anything has taken a leg since.
fn remember(rig: &Rig, pose: &Pose, steps: &mut Steps) {
    let posed = pose.forward(rig);
    steps.placed = steps
        .asked
        .iter()
        .filter_map(|&(limb, ..)| {
            let foot = *rig.in_zone(Zone::Extremity(limb)).first()?;
            Some((limb, posed.positions[foot]))
        })
        .collect();
}

/// Whether a stride's legs are still where the gait left them, so that this
/// module may finish them. A clip or a rest laid over the stride takes them.
pub(crate) fn owns(rig: &Rig, pose: &Pose, gait: &Gait, steps: &Steps, kept: f32) -> bool {
    if rig.build.is_none() || gait.duty >= 1.0 || steps.placed.len() != 2 {
        return false;
    }
    let posed = pose.forward(rig);
    steps.placed.iter().all(|&(limb, was)| {
        rig.in_zone(Zone::Extremity(limb))
            .first()
            .is_some_and(|&foot| posed.positions[foot].distance(was) <= kept)
    })
}

/// One foot of a stride at one moment, its contact sent to `asked` from where
/// it rests, with the ground's own height in it, and what a swinging one still
/// trails of where it was held ([`Steps::trailing`]).
fn footfall(
    rig: &Rig,
    gait: &Gait,
    stride: &Stride,
    index: usize,
    cycle: f32,
    asked: Option<(Vec3, Vec3)>,
    up: Vec3,
) -> Option<Tread> {
    let limb = *gait.limbs.get(index)?;
    let leg = LEGS.iter().position(|&one| one == limb)?;
    let home = home_of(rig, limb)?;
    let (step, run) = effort(rig, gait, stride);
    let heading = Heading::toward(stride.direction);
    let (ahead, aside) = (heading.along(), heading.across().abs());
    let phase = gait.phase(index, cycle);
    let (forward, toes) = roll(phase, gait.duty, step, run);
    // Backward the foot comes down on its ball and rolls to the heel, and
    // sideways it only peels a little.
    let peel = (-forward).max(0.0) * aside * 0.35;
    let (pitch, toes) = if ahead >= 0.0 {
        (
            forward * ahead - peel,
            toes * (ahead + 0.35 * aside).min(1.0),
        )
    } else {
        let pitch = (forward * ahead).clamp(-0.45, 0.22) - peel;
        let bent = if phase.is_stance() {
            (-pitch).max(0.0)
        } else {
            0.0
        };
        (pitch, bent)
    };
    let lead = super::gait::stride_lead(rig, limb, gait, stride);
    let level = led(contact_offset(led(home, lead), stride, phase), lead);
    let (asked, trailing) = asked.unwrap_or((level, Vec3::ZERO));
    let mut at = home + asked;
    if let Phase::Swing(t) = phase {
        // The heel lifts as the foot turns over its ball, so the arc over the
        // ground is left with little to do at a walk.
        let own = super::gait::swing_rise(stride, t);
        at.y += own * ((0.30 + 0.45 * run).max(1.0 - ahead.abs()) - 1.0);
    }
    let plan = if phase.is_stance() {
        at
    } else {
        Vec3::new(home.x + level.x, at.y, home.z + level.z) + trailing
    };
    Some(Tread {
        leg,
        at,
        up,
        yaw: contact_heading(stride, phase),
        pitch,
        toes,
        down: phase.is_stance(),
        soft: if phase.is_stance() { 0.0 } else { 1.0 },
        plan,
    })
}

/// Sends a swinging foot round the other one where the two would come closer
/// than the feet of a straight walk ever do, which a step into a sharp turn
/// asks for. Where a foot leaves the ground and where it lands stay as they are.
fn go_round(rig: &Rig, build: &Build, gait: &Gait, cycle: f32, treads: &mut [Tread]) {
    let &mut [ref mut one, ref mut other] = treads else {
        return;
    };
    let clear = 2.0 * (build.instep + 0.006);
    let aloft = |tread: &Tread| {
        let index = gait.limbs.iter().position(|&limb| limb == LEGS[tread.leg]);
        match index.map(|index| gait.phase(index, cycle)) {
            Some(Phase::Swing(t)) => ease(t * 4.0) * ease((1.0 - t) * 4.0),
            _ => 0.0,
        }
    };
    let (mine, theirs) = (aloft(one), aloft(other));
    let side = home_of(rig, LEGS[one.leg]).map_or(1.0, |home| home.x.signum());
    // Two feet right over each other part to their own sides.
    let gap = Vec3::new(one.at.x - other.at.x, 0.0, one.at.z - other.at.z)
        + Vec3::X * (side * 0.05 * clear);
    let short = (clear - gap.length()).max(0.0);
    let push = gap.normalize_or(Vec3::X * side) * (short * short / (short + 0.004));
    let shared = (mine + theirs).max(1.0);
    for (tread, by) in [
        (one, push * (mine / shared)),
        (other, -push * (theirs / shared)),
    ] {
        tread.at += by;
        tread.plan += by;
    }
}

/// What the deeper of a stride's two feet needs of the body on level ground at
/// one moment, the hips where they rest.
fn planned(rig: &Rig, build: &Build, gait: &Gait, stride: &Stride, cycle: f32) -> f32 {
    (0..gait.limbs.len())
        .filter_map(|index| {
            let tread = footfall(rig, gait, stride, index, cycle, None, Vec3::Y)?;
            let (chain, ..) = foot_of(rig, tread.leg)?;
            let (ankle, _) = ankle_of(rig, build, &tread, tread.plan)?;
            Some(need_of(
                rig,
                tread.leg,
                rig.joints[chain[0]].position,
                ankle,
                MOVING,
            ))
        })
        .fold(None, |deepest: Option<f32>, need| {
            Some(deepest.map_or(need, |deepest| either(deepest, need, MOVING.soft)))
        })
        .unwrap_or(0.0)
}

/// How much further down a walking body is than its feet need, in metres,
/// because it does not drop and rise by corners: it rides an even wave, two to
/// the cycle, laid as high as it can lie under what the feet ask.
fn easing(rig: &Rig, build: &Build, gait: &Gait, stride: &Stride, cycle: f32) -> f32 {
    /// How many moments of the cycle the wave is laid under.
    const LOOKS: usize = 28;
    /// How much of a corner the wave leaves to the feet to round, in metres.
    const CORNER: f32 = 0.004;
    // The wave's own parts: twice a cycle, and twice as fast again.
    let wave = |at: f32| {
        let (a, b) = det::sin_cos(at * 2.0 * std::f32::consts::TAU);
        let (c, d) = det::sin_cos(at * 4.0 * std::f32::consts::TAU);
        [a, b, c, d]
    };
    let mut asked = [(0.0f32, [0.0f32; 4]); LOOKS];
    let mut parts = [0.0f32; 4];
    for (look, slot) in asked.iter_mut().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a handful")]
        let at = look as f32 / LOOKS as f32;
        let need = planned(rig, build, gait, stride, at);
        *slot = (need, wave(at));
        for (part, share) in parts.iter_mut().zip(slot.1) {
            #[expect(clippy::cast_precision_loss, reason = "a handful")]
            let each = 2.0 / LOOKS as f32;
            *part += need * share * each;
        }
    }
    // Followed all the way, the quicker part would lift the body a third time
    // over the middle of a stance.
    parts[2] *= 0.6;
    parts[3] *= 0.6;
    let height = |shares: [f32; 4]| -> f32 { parts.iter().zip(shares).map(|(a, b)| a * b).sum() };
    let mean = asked
        .iter()
        .map(|&(need, shares)| need - height(shares))
        .fold(f32::MIN, f32::max);
    let over = mean + height(wave(cycle)) - CORNER - planned(rig, build, gait, stride, cycle);
    either(over, 0.0, 0.006)
}

/// How far below its standing height a running body rides at this moment, on
/// level ground: it falls onto each foot, sinks over it as a spring does and is
/// thrown off it, at the speed the flight between two feet asks for.
fn bounding(rig: &Rig, build: &Build, gait: &Gait, stride: &Stride, cycle: f32) -> f32 {
    let duty = gait.duty;
    let flight = (0.5 - duty).max(0.0);
    let cadence = super::speed::Speed::of(rig, gait, stride)
        .cadence(rig)
        .max(0.1);
    // What each end of a stance needs, and the body lands and leaves at one
    // height.
    let ends = [0.0, duty * 0.999]
        .map(|at| planned(rig, build, gait, stride, at + stance_from(gait)))
        .into_iter()
        .fold(f32::MIN, f32::max);
    let (aloft, down) = (flight / cadence, duty / cadence);
    let thrown = super::speed::GRAVITY * aloft * 0.5;
    let sunk = (thrown * down / std::f32::consts::PI).clamp(0.015, 0.10);
    let at = left_foot(gait, cycle).rem_euclid(0.5);
    if at < duty {
        ends + sunk * (at / duty * std::f32::consts::PI).det_sin()
    } else {
        let t = (at - duty) / flight.max(1e-3);
        ends - thrown * aloft * t * (1.0 - t)
    }
}

/// Where in the cycle the left foot lands.
fn stance_from(gait: &Gait) -> f32 {
    -left_foot(gait, 0.0)
}

/// Puts a striding body on its feet, in place of the flat plant and the roll
/// after it: see [`stand_on`].
pub(crate) fn tread<F>(
    rig: &Rig,
    pose: &mut Pose,
    gait: &Gait,
    stride: &Stride,
    steps: &Steps,
    cycle: f32,
    ground: &F,
) -> Footing
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let Some(build) = rig.build else {
        return Footing::default();
    };
    let mut treads: Vec<Tread> = gait
        .limbs
        .iter()
        .enumerate()
        .filter_map(|(index, &limb)| {
            let &(_, asked, _) = steps.asked.iter().find(|&&(of, ..)| of == limb)?;
            let up = ground(home_of(rig, limb)? + asked)
                .map_or(Vec3::Y, |ground| ground.normal)
                .normalize_or(Vec3::Y);
            let trailing = steps
                .trailing
                .iter()
                .find(|(of, _)| *of == limb)
                .map_or(Vec3::ZERO, |&(_, gap)| Vec3::new(gap.x, 0.0, gap.z));
            footfall(rig, gait, stride, index, cycle, Some((asked, trailing)), up)
        })
        .collect();
    go_round(rig, &build, gait, cycle, &mut treads);
    pose.translation.y += steps.crouch - steps.rise;
    let (sink, straining) = if gait.has_flight() {
        let riding = bounding(rig, &build, gait, stride, cycle) + steps.landed;
        stand_on(rig, pose, &treads, MOVING, |borne, _| {
            borne.map_or(riding, |need| either(need, riding, 0.004))
        })
    } else {
        let early = easing(rig, &build, gait, stride, cycle);
        stand_on(rig, pose, &treads, MOVING, |borne, free| {
            let need = match (borne, free) {
                (Some(borne), Some(free)) => either(borne, free, MOVING.soft),
                (one, other) => one.or(other).unwrap_or(0.0),
            };
            need + early + steps.landed
        })
    };
    Footing {
        planted: steps
            .stance
            .iter()
            .copied()
            .filter(|limb| !straining.contains(limb))
            .collect(),
        straining: straining
            .into_iter()
            .filter(|limb| steps.stance.contains(limb))
            .collect(),
        pelvis_drop: (sink - steps.crouch).max(0.0),
    }
}

/// How a person goes through the air: which way the body travels over the
/// ground, in metres a second, and which leg goes first.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Going {
    pub over: Vec3,
    /// The leading leg, `0` the left.
    pub lead: usize,
}

/// Which leg leads out of a stride at `cycle`: the one that is swinging.
pub(crate) fn leading(gait: &Gait, cycle: f32) -> usize {
    usize::from(left_foot(gait, cycle) < 0.5)
}

/// Where in the cycle the leg `lead` comes down.
pub(crate) fn comes_down(gait: &Gait, lead: usize) -> f32 {
    let half = if lead == 0 { 0.0 } else { 0.5 };
    (half - left_foot(gait, 0.0)).rem_euclid(1.0)
}

/// Poses a person at one moment of a leap, in place of the straight-backed
/// spring a planned body is: the arms throw and spread, the legs draw up one
/// after the other or, over the ground, split into a stride, and the landing is
/// taken with the hips going back and the chest coming down over the feet.
///
/// `strength` is how much of a hearty jump this one is, and `height` where the
/// leap has the body. Returns the legs that did not reach the ground.
#[expect(
    clippy::too_many_arguments,
    reason = "one private caller, every input a different thing it reads"
)]
pub(crate) fn leapt<F>(
    rig: &Rig,
    pose: &mut Pose,
    stage: Stage,
    height: f32,
    squash: f32,
    strength: f32,
    going: Going,
    ground: &F,
) -> Vec<Limb>
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let Some(_) = rig.build else {
        return Vec::new();
    };
    let long = super::speed::leg_of(rig).max(1e-3);
    let much = strength.clamp(0.35, 1.15);
    // How much of a stride the flight is.
    let split = (going.over.z / (2.6 * long.sqrt())).clamp(-0.35, 1.0);
    let bunched = 1.0 - split.abs();
    // Where the body is in the air, and how low it is over its feet.
    let (air, low) = match stage {
        Stage::WindUp(t) => (0.0, (t * std::f32::consts::PI).det_sin()),
        Stage::Flight(t) => (t, 0.0),
        Stage::Landing(t) => (1.0, (t * std::f32::consts::PI).det_sin()),
        Stage::Standing => {
            hang(rig, pose);
            return Vec::new();
        }
    };
    // How much of the flight's own pose is held: it is grown into over a
    // wind-up and let go over a landing.
    let held = match stage {
        Stage::WindUp(t) => ease((t - 0.45) / 0.55),
        Stage::Landing(t) => 1.0 - ease(t / 0.85),
        _ => 1.0,
    };
    let depth = squash * low;
    let bent = (depth / long).min(0.5);

    let lean = (0.05 + 0.10 * air + 0.10 * split.max(0.0)) * held;
    let side = SIDES[going.lead];
    // The hip of the leading leg goes with it, and the shoulders against it.
    let wound = -side * 0.16 * split * held;
    let nod = 0.10 * air * held * bunched;
    Trunk {
        hips: Rot::x(lean + bent * 1.15) * Rot::y(wound),
        chest: Rot::x(lean * 1.5 + bent * 2.1) * Rot::y(-wound * 1.1),
        head: Rot::x(nod + bent * 0.55),
        bent: [0.25, 0.65],
    }
    .apply(rig, pose);
    pose.translation.z -= depth * 0.42;

    // Most jumps come with no wind-up, so the arms are still on their way up as
    // the feet leave: at the top at once, a hand would be thrown, not swung.
    let thrown = curve(&[(0.0, 0.40), (0.38, 1.15), (0.75, 0.62), (1.0, 0.40)], air);
    let spread = curve(&[(0.0, 0.16), (0.5, 0.62), (1.0, 0.52)], air);
    // Wound up, the arms go back behind the hips.
    let back = match stage {
        Stage::WindUp(t) => (t * std::f32::consts::PI).det_sin() * (1.0 - 0.5 * held),
        _ => 0.0,
    };
    let each = [0, 1].map(|at| {
        let against = if at == going.lead { -1.0 } else { 1.0 };
        let small = 1.0 + 0.10 * SIDES[at];
        Arm {
            swing: held * (thrown * bunched * small + against * 0.85 * split) * much
                - back * 0.95 * much
                + low * bent * 0.7,
            out: held * spread * (0.55 + 0.45 * bunched) * much + low * 0.10,
            elbow: ELBOW + held * (0.45 + 0.45 * split.max(0.0)) * much + low * 0.35,
            shrug: held * 0.07 * much,
            reach: 0.0,
            wrist: 0.06 * held,
        }
    });
    arms(rig, pose, Quat::IDENTITY, each);

    let grounded = !matches!(stage, Stage::Flight(_));
    let treads = [0, 1].map(|leg| {
        let first = leg == going.lead;
        let ahead = if first { 1.0 } else { -1.0 };
        let home = home_of(rig, LEGS[leg]).unwrap_or(Vec3::ZERO);
        // Landed with the feet a little apart, one a little ahead.
        let mut at = home + Vec3::new(SIDES[leg] * 0.022, 0.0, ahead * 0.030) * (long / 0.85);
        let (mut pitch, mut up) = (0.0, Vec3::Y);
        match stage {
            Stage::Flight(t) => {
                // Drawn up, the leading leg first, and the feet behind the
                // knees; then reaching for the ground.
                let tuck = curve(
                    &if first {
                        [(0.0, 0.0), (0.42, 1.0), (1.0, 0.0)]
                    } else {
                        [(0.0, 0.0), (0.58, 0.88), (1.0, 0.0)]
                    },
                    t,
                ) * bunched
                    * much;
                let leaves = 1.0 - ease(t / 0.45);
                at.y += long * (0.20 * tuck - 0.06 * leaves);
                at.z -= long * ((0.17 - 0.03 * ahead) * tuck + 0.07 * leaves * bunched);
                let stretch = curve(&[(0.0, 0.62), (0.45, 1.0), (1.0, 0.50)], t);
                let up = if first {
                    curve(&[(0.0, 0.16), (0.40, 0.20), (1.0, 0.0)], t)
                } else {
                    curve(&[(0.0, 0.0), (0.5, 0.20), (1.0, 0.26)], t)
                };
                at.z += long * split * ahead * stretch * 0.52;
                at.y += long * split.abs() * up;
                let pointed = curve(
                    &[(0.0, -0.75), (0.22, -0.95), (0.7, -0.62), (1.0, -0.22)],
                    t,
                );
                let level = if first {
                    curve(&[(0.0, -0.4), (0.5, 0.05), (1.0, 0.18)], t)
                } else {
                    curve(&[(0.0, -0.9), (0.5, -1.15), (1.0, -0.85)], t)
                };
                pitch = pointed + (level - pointed) * split.max(0.0);
            }
            Stage::WindUp(t) => {
                pitch = -0.75 * ease((t - 0.72) / 0.28);
            }
            Stage::Landing(t) => {
                pitch = -0.22 * (1.0 - ease(t / 0.16));
            }
            Stage::Standing => {}
        }
        if grounded && let Some(beneath) = ground(at) {
            up = beneath.normal.normalize_or(Vec3::Y);
            at.y += beneath.position.y;
        }
        Tread {
            leg,
            at,
            up,
            yaw: SIDES[leg] * 0.05,
            pitch,
            toes: if grounded { (-pitch).max(0.0) } else { 0.0 },
            down: grounded,
            soft: if grounded { 0.0 } else { 1.0 },
            plan: at,
        }
    });
    pose.translation.y += if grounded { height } else { 0.0 };
    let (_, short) = stand_on(rig, pose, &treads, MOVING, |borne, _| {
        borne.map_or(0.0, |need| either(need, 0.0, MOVING.soft))
    });
    if grounded {
        short
    } else {
        pose.translation.y += height;
        Vec::new()
    }
}

/// How far down a body running on out of a landing is, `since` seconds after it
/// came down: quickly down over the foot it lands on, and slower up again.
pub(crate) fn landed(since: f32, whole: f32, deep: f32) -> f32 {
    let t = (since / whole.max(1e-3)).clamp(0.0, 1.0);
    deep * curve(&[(0.0, 0.0), (0.38, 1.0), (1.0, 0.0)], t)
}
