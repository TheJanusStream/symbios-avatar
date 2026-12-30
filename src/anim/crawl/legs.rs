//! The feet: where each stands, whose turn it is, and the legs bent to reach them.

use std::f32::consts::{PI, TAU};

use glam::{Mat3, Quat, Vec2, Vec3};

use super::{Crawl, Limbed, Posture, ease, smooth};
use crate::anim::ground::Ground;
use crate::anim::pose::Pose;
use crate::anim::speed::GRAVITY;
use crate::det::{DetMath, Rot};
use crate::rig::Rig;

/// The share of its round a foot stands: at a creep, at a walk, and as fast as it
/// goes.
const STANDS: [f32; 3] = [0.74, 0.52, 0.36];
/// The shortest round of a foot, in seconds: any shorter and nobody sees it go.
const SHORTEST: f32 = 0.17;
/// The least time a foot takes to go, in seconds.
const QUICKEST: f32 = 0.06;
/// How long a round takes that brings the feet home under a body that stands.
const HOMEWARD: f32 = 0.62;
/// How far from its place a foot may stand while the body does, in reaches.
const ASTRAY: f32 = 0.07;
/// How far along the way it goes a leg can reach out of the most it could.
const EASY: f32 = 0.975;
/// How much of the ground it reaches a leg goes along.
const USED: f32 = 0.88;
/// How far under a body that leaps its feet still push, in heights of its back.
const PUSHES: f32 = 0.30;
/// How far under one that comes down they reach for the ground.
const REACHES: f32 = 0.75;
/// How far a foot goes along, against the room between it and the next.
const ROOM: f32 = 1.0;
/// How far round a leg turns at the body, in radians.
const ROUND: f32 = 1.15;

/// Where each foot is.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// On the ground.
    Down,
    /// On its way from where it stood, and how much of the way is done.
    Up { from: Vec3, done: f32 },
    /// Off the ground with the whole body.
    Hangs,
}

#[derive(Clone, Copy, Debug)]
struct Foot {
    /// Where its tip is, in the body's own space.
    at: Vec3,
    step: Step,
    /// How much of its shift along the body it has: it comes and goes with the way
    /// the body takes, and not in the frame it sets off in.
    leans: f32,
}

/// How long that takes, in seconds.
const LEANS: f32 = 0.16;

/// All its feet: the left and the right one of each pair, from the front on.
#[derive(Clone, Debug, Default)]
pub(super) struct Feet {
    feet: Vec<Foot>,
    /// Where in the round they are, in rounds.
    pub clock: f32,
    was: Option<(Vec3, f32)>,
}

/// How it goes: from how fast it does to how its feet take turns.
#[derive(Clone, Copy, Debug)]
pub(super) struct Going {
    /// How fast that is for a body of its size, `0..=1`.
    pub fast: f32,
    /// How long a foot stands, in seconds, and how much of the round that is.
    stands: f32,
    pub duty: f32,
    /// How fast its fastest foot goes back under it, in metres a second.
    pub top: f32,
    pace: Vec3,
    turning: f32,
    /// How much of a way along the ground is a way over it: less on a slope.
    level: f32,
}

/// Where the feet stand under a body at rest.
pub(super) fn homes(crawl: &Crawl) -> Vec<Vec3> {
    crawl
        .legs
        .iter()
        .flatten()
        .map(|leg| Vec3::new(leg.tip.x, 0.0, leg.tip.z))
        .collect()
}

/// How far out its feet stand from their hips, how far one of them can go along
/// while it stands, and where the middle of each pair's way is: every leg has a
/// stretch of ground of its own that it reaches, before its place or behind it.
pub(crate) fn measure(rig: &Rig, legs: &[[Limbed; 2]]) -> (f32, f32, Vec<f32>) {
    let mut out = 0.0;
    let mut spans = vec![];
    for [leg, _] in legs {
        let [root, hip, knee, ankle] = leg.joints.map(|joint| rig.joints[joint].position);
        let flat = |own: Vec3| Vec2::new(own.x, own.z);
        out += flat(hip).distance(flat(leg.tip)) / legs.len() as f32;
        let most = (hip.distance(knee) + knee.distance(ankle)) * EASY;
        let reaches = |by: f32| {
            let tip = leg.tip + Vec3::Z * by;
            let round = turn_of(root, leg.tip, tip);
            let own = Rot::y(-round) * (tip - root) + root + ankle - leg.tip;
            round.abs() < ROUND && hip.distance(own) < most
        };
        spans.push([-1.0, 1.0].map(|way: f32| {
            let mut along = 0.0;
            while along < 2.0 * most && reaches(way * along) {
                along += 0.02 * most;
            }
            along
        }));
    }
    let out = out.max(1e-3);
    // And no further than the room between two of them lets it: at a run the one
    // lifts off beside where the other comes down.
    let room = legs
        .windows(2)
        .map(|pair| {
            let [[one, _], [two, _]] = [&pair[0], &pair[1]];
            let thick = rig.joints[one.joints[3]].radius + rig.joints[two.joints[3]].radius;
            one.tip.distance(two.tip) - 1.2 * thick
        })
        .fold(f32::MAX, f32::min);
    let stride = spans
        .iter()
        .map(|[back, ahead]| (back + ahead) * USED)
        .fold(ROOM * room, f32::min)
        .clamp(0.40 * out, 1.25 * out);
    let shifts = spans
        .iter()
        .map(|&[back, ahead]| {
            let most = [0.5 * stride - back, ahead - 0.5 * stride];
            if most[0] > most[1] {
                0.5 * (ahead - back)
            } else {
                0.0f32.clamp(most[0], most[1])
            }
        })
        .collect();
    (out, stride, shifts)
}

/// How far a leg is turned about the upright from where it points at rest to where
/// it has to.
fn turn_of(root: Vec3, from: Vec3, to: Vec3) -> f32 {
    let [from, to] = [from - root, to - root];
    let cross = from.z * to.x - from.x * to.z;
    let dot = from.x * to.x + from.z * to.z;
    cross.det_atan2(dot)
}

impl Going {
    pub(super) fn of(crawl: &Crawl, pace: Vec3, turning: f32, level: f32) -> Self {
        let mut going = Self {
            fast: 0.0,
            stands: HOMEWARD * STANDS[0],
            duty: STANDS[0],
            top: 0.0,
            pace,
            turning,
            level,
        };
        going.top = homes(crawl)
            .iter()
            .map(|&home| going.under(home).length())
            .fold(0.0, f32::max);
        if going.top < 1e-3 {
            return going;
        }
        let at = going.top / (GRAVITY * crawl.reach).sqrt();
        going.fast = smooth(at / 1.1);
        let [creep, walk, run] = STANDS;
        going.duty = if at < 0.6 {
            creep + (walk - creep) * smooth(at / 0.6)
        } else {
            walk + (run - walk) * smooth((at - 0.6) / 1.6)
        };
        let far = crawl.stride * level * (0.55 + 0.45 * going.fast);
        // A slow one takes short steps rather than standing about between them.
        going.stands = (far / going.top).min(1.1 * going.duty);
        going.duty = going.duty.min(going.stands / SHORTEST).max(0.2);
        going
    }

    /// How fast the body goes over a place under it.
    fn under(&self, home: Vec3) -> Vec3 {
        self.pace + Vec3::new(home.z, 0.0, -home.x) * self.turning
    }

    /// How long a foot is on its way, in seconds.
    fn swings(&self) -> f32 {
        if self.top > 1e-3 {
            (self.round() * (1.0 - self.duty)).max(QUICKEST)
        } else {
            HOMEWARD * (1.0 - STANDS[0])
        }
    }

    /// How long a whole round is, in seconds.
    fn round(&self) -> f32 {
        self.stands / self.duty
    }
}

/// What moves the ground under it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Carried {
    pub at: Vec3,
    pub facing: f32,
    /// How fast it goes and turns by itself where nothing carries it.
    pub by: Option<[Vec3; 2]>,
}

/// All that a frame of the legs reads.
pub(super) struct Under<'a, F> {
    pub rig: &'a Rig,
    pub crawl: &'a Crawl,
    pub pose: &'a mut Pose,
    /// Where the body's middle is and where it rests, and how it is turned.
    pub body: [Vec3; 2],
    pub turned: Quat,
    /// How the ground under it lies.
    pub lies: Quat,
    pub going: &'a Going,
    pub posture: &'a Posture,
    pub hangs: bool,
    /// Whether it comes down.
    pub falls: bool,
    pub wet: f32,
    pub time: f32,
    /// The clock it rows by, in rounds.
    pub rows: f32,
    pub delta: f32,
    pub carried: Carried,
    pub ground: &'a F,
}

impl Feet {
    pub(super) fn forget(&mut self) {
        self.feet.clear();
        self.was = None;
    }

    /// Poses the legs, and says how many of them do not reach.
    pub(super) fn step<F>(&mut self, under: &mut Under<'_, F>) -> usize
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let crawl = under.crawl;
        // On a slope they stand on it as far from each other as on the level.
        let homes: Vec<Vec3> = homes(crawl)
            .into_iter()
            .map(|home| {
                let home = under.lies * home * (1.0 - 0.45 * under.posture.gathered);
                Vec3::new(home.x, 0.0, home.z)
            })
            .collect();
        let floor =
            |at: Vec3| (under.ground)(Vec3::new(at.x, 0.0, at.z)).map_or(0.0, |own| own.position.y);
        if self.feet.len() != homes.len() {
            self.was = None;
            self.feet = homes
                .iter()
                .map(|&home| Foot {
                    at: home.with_y(floor(home)),
                    step: Step::Down,
                    leans: 0.0,
                })
                .collect();
        }
        for (foot, &home) in self.feet.iter_mut().zip(&homes) {
            foot.leans += (under.going.along(home) - foot.leans) * ease(under.delta, LEANS);
        }
        self.carry(under);
        self.take_turns(under, &homes);

        let mut straining = 0;
        for (k, foot) in self.feet.iter_mut().enumerate() {
            let leg = &crawl.legs[k / 2][k % 2];
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let home = homes[k];
            let over = leg.tip.y;
            let wanted = match &mut foot.step {
                Step::Down => {
                    foot.at.y = floor(foot.at);
                    foot.at + Vec3::Y * over
                }
                Step::Up { from, done } => {
                    let to = under
                        .going
                        .aims(home, crawl.shifts[k / 2] * foot.leans, crawl, *done);
                    let share = smooth(*done);
                    let at = from.lerp(to, share);
                    let high = floor(*from).max(floor(to)).max(floor(at));
                    let base = floor(at) + (high - floor(at)) * (PI * share).det_sin();
                    let lifts = crawl.tall * (0.13 + 0.10 * under.going.fast);
                    foot.at = at.with_y(base + lifts * (PI * done.det_powf(0.8)).det_sin());
                    foot.at + Vec3::Y * over
                }
                Step::Hangs => {
                    let mut to = hung(under, leg, k);
                    let below = floor(home);
                    if under.falls && under.wet < 0.5 {
                        let near = smooth((REACHES * crawl.tall + below) / (0.5 * crawl.tall));
                        to = to.lerp(home.with_y(below.max(-0.25 * crawl.tall)), near);
                    }
                    let share = ease(under.delta, 0.09);
                    foot.at += (to - foot.at) * share;
                    // However low it hangs, not into the ground.
                    let own = (under.ground)(Vec3::new(foot.at.x, 0.0, foot.at.z));
                    if let Some(own) = own.filter(|_| under.wet < 0.5) {
                        foot.at.y = foot.at.y.max(own.position.y);
                    }
                    foot.at + Vec3::Y * over
                }
            };
            // In the body's own space at rest, where the leg is bent.
            let [at, middle] = under.body;
            let mut own = under.turned.inverse() * (wanted - at) + middle;
            let (lifted, how) = under.posture.held[k / 2][k % 2];
            if how > 0.0 {
                let lifted = Vec3::new(lifted.x * side, lifted.y, lifted.z) * crawl.tall;
                own = own.lerp(leg.tip + lifted, how);
            }
            let loose = if matches!(foot.step, Step::Hangs) {
                // It sets down flat on the ground that comes up.
                let own = (under.ground)(Vec3::new(foot.at.x, 0.0, foot.at.z));
                let clear = own.map_or(1.0, |own| {
                    (foot.at.y - own.position.y) / (0.45 * crawl.tall)
                });
                0.5 * smooth(clear)
            } else {
                how
            };
            let short = bend(under.rig, under.pose, leg, own, loose);
            if matches!(foot.step, Step::Down) && how == 0.0 && short > 0.03 * crawl.tall {
                straining += 1;
            }
        }
        if let Some(arms) = &crawl.arms {
            let [at, middle] = under.body;
            for (side, arm) in arms.iter().enumerate() {
                let moved = under.posture.arms[side] * crawl.tall;
                let moved = if side == 0 {
                    moved
                } else {
                    moved * Vec3::new(-1.0, 1.0, 1.0)
                };
                // Never into the ground, however low it lies.
                let there = at + under.turned * (arm.tip + moved - middle);
                let there = there.with_y(there.y.max(floor(there) + 0.03 * crawl.tall));
                let own = under.turned.inverse() * (there - at) + middle;
                bend(under.rig, under.pose, arm, own, 0.0);
            }
        }
        straining
    }

    /// Leaves what stands where it stands while the body goes on.
    fn carry<F>(&mut self, under: &Under<'_, F>) {
        let Carried { at, facing, by } = under.carried;
        let was = self.was.replace((at, facing));
        let moves: Box<dyn Fn(Vec3) -> Vec3> = match (by, was) {
            (Some([pace, turning]), _) => {
                let (pace, turn) = (pace * under.delta, Rot::y(-turning.y * under.delta));
                Box::new(move |own| turn * (own - pace))
            }
            (None, Some((from, before))) => {
                let gone = Vec2::new(at.x - from.x, at.z - from.z);
                // Put somewhere else in a frame: its feet come with it.
                let most = 0.6 * under.crawl.tall + 4.0 * under.going.top * under.delta;
                if gone.length() > most {
                    return;
                }
                let (before, now) = (Rot::y(before), Rot::y(-facing));
                Box::new(move |own| {
                    let own = before * own + Vec3::new(-gone.x, 0.0, -gone.y);
                    now * own
                })
            }
            (None, None) => return,
        };
        for foot in &mut self.feet {
            match &mut foot.step {
                Step::Down => foot.at = moves(foot.at),
                Step::Up { from, .. } => *from = moves(*from),
                Step::Hangs => {}
            }
        }
    }

    /// Whose turn it is to go, and who has come to stand.
    fn take_turns<F>(&mut self, under: &Under<'_, F>, homes: &[Vec3])
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let (crawl, going) = (under.crawl, under.going);
        let floor = |at: Vec3| {
            (under.ground)(Vec3::new(at.x, 0.0, at.z)).map_or(-1e3, |own| own.position.y)
        };
        let goes = going.top > 1e-3;
        let off =
            |foot: &Foot, home: Vec3| Vec2::new(foot.at.x - home.x, foot.at.z - home.z).length();
        let astray = ASTRAY * crawl.reach;
        let awake = goes
            || self
                .feet
                .iter()
                .zip(homes)
                .any(|(foot, &home)| !matches!(foot.step, Step::Down) || off(foot, home) > astray);
        let round = if goes { going.round() } else { HOMEWARD };
        let duty = if goes { going.duty } else { STANDS[0] };
        if awake {
            self.clock = (self.clock + under.delta / round).rem_euclid(1.0);
        }
        let away = 1.0 - duty;
        let later = away.min(0.5);
        let pairs = crawl.legs.len();
        let down: Vec<bool> = self
            .feet
            .iter()
            .map(|foot| matches!(foot.step, Step::Down))
            .collect();
        let [at, middle] = under.body;
        for (k, foot) in self.feet.iter_mut().enumerate() {
            let (pair, side) = (k / 2, k % 2);
            let leg = &crawl.legs[pair][side];
            let hip = at + under.turned * (under.rig.joints[leg.joints[1]].position - middle);
            let long = reach_of(under.rig, leg);
            match &mut foot.step {
                _ if under.wet > 0.5 => foot.step = Step::Hangs,
                Step::Down => {
                    if under.hangs {
                        // It pushes off for as long as it reaches.
                        let tip = foot.at.with_y(floor(foot.at));
                        if hip.distance(tip) > 0.97 * long || tip.y < -PUSHES * crawl.tall {
                            foot.step = Step::Hangs;
                        }
                        continue;
                    }
                    let turn = self.clock - later * (pairs - 1 - pair) as f32 + 0.5 * side as f32;
                    let turn = turn.rem_euclid(1.0);
                    let far = off(
                        foot,
                        homes[k] + going.shifted(crawl.shifts[pair] * foot.leans),
                    );
                    // How much of itself it takes to reach where it will stand soon.
                    let soon = foot.at - going.under(homes[k]) * SOON;
                    let soon = soon.with_y(floor(foot.at).max(-crawl.tall) + leg.tip.y);
                    let own = under.turned.inverse() * (soon - at) + middle;
                    let takes = stretch(under.rig, leg, own);
                    let beside = |other: usize| down.get(other).copied().unwrap_or(true);
                    let free = beside(k ^ 1) && beside(k + 2) && (k < 2 || beside(k - 2));
                    let due = turn < 0.6 * away && (goes || far > astray);
                    let late = far > 0.60 * crawl.stride && free
                        || far > 0.80 * crawl.stride
                        || goes && (takes > 0.97 && free || takes > 1.0);
                    if due || late {
                        foot.step = Step::Up {
                            from: foot.at,
                            done: 0.0,
                        };
                    }
                }
                Step::Up { done, .. } => {
                    if under.hangs {
                        foot.step = Step::Hangs;
                        continue;
                    }
                    *done += under.delta / going.swings();
                    if *done >= 1.0 {
                        let to =
                            going.aims(homes[k], crawl.shifts[pair] * foot.leans, crawl, *done);
                        foot.at = to.with_y(floor(to).max(-crawl.tall));
                        foot.step = Step::Down;
                    }
                }
                Step::Hangs => {
                    let home = homes[k];
                    let floor = floor(home);
                    if !under.hangs && floor > -0.6 * crawl.tall {
                        // Down it goes onto the ground that comes up.
                        foot.step = if foot.at.y - floor < 0.05 * crawl.tall {
                            foot.at.y = floor;
                            Step::Down
                        } else {
                            Step::Up {
                                from: foot.at,
                                done: 0.45,
                            }
                        };
                    }
                }
            }
        }
    }
}

impl Going {
    /// Where a foot comes down that has `done` so much of its way: a place on the
    /// ground, which the body still goes toward. As both ends of its way stay where
    /// they are, it leaves the one and comes to the other without sliding.
    fn aims(&self, home: Vec3, shift: f32, crawl: &Crawl, done: f32) -> Vec3 {
        let left = (1.0 - done) * self.swings();
        home + self.lands(home, shift, crawl) + self.under(home) * left
    }

    /// How far from its place a foot lands: half its way ahead of the middle of it.
    fn lands(&self, home: Vec3, shift: f32, crawl: &Crawl) -> Vec3 {
        let ahead = self.under(home) * self.stands * 0.5;
        ahead.clamp_length_max(0.55 * crawl.stride) + self.shifted(shift)
    }

    /// How much of a foot's way goes along the body.
    fn along(&self, home: Vec3) -> f32 {
        let goes = self.under(home);
        goes.z.abs() / goes.length().max(0.05)
    }

    /// How far from its place the middle of a foot's way is, `shift` on the level.
    fn shifted(&self, shift: f32) -> Vec3 {
        Vec3::Z * shift * self.level
    }
}

/// How far a leg reaches from its hip.
fn reach_of(rig: &Rig, leg: &Limbed) -> f32 {
    let [_, hip, knee, ankle] = leg.joints.map(|joint| rig.joints[joint].position);
    hip.distance(knee) + knee.distance(ankle) + 0.8 * ankle.distance(leg.tip)
}

/// Where a foot is as the body hangs: drawn up under it and trailing in the air,
/// rowing in the water.
fn hung<F>(under: &Under<'_, F>, leg: &Limbed, k: usize) -> Vec3 {
    let tall = under.crawl.tall;
    let hip = under.rig.joints[leg.joints[1]].position;
    let out = leg.tip - hip;
    let fast = (under.going.top / 6.0).min(1.0);
    let sways = (under.time * 2.3 + k as f32 * 1.7).det_sin() * 0.03;
    let drawn = Vec3::new(out.x * 0.72, out.y * 0.62 + sways * tall, out.z * 0.7)
        - Vec3::Z * tall * (0.12 + 0.25 * fast);
    let round = under.rows + 0.5 * (k % 2) as f32 + 0.17 * (k / 2) as f32;
    let (sin, cos) = crate::det::sin_cos(round * TAU);
    let rows = Vec3::new(
        out.x * (0.94 + 0.06 * sin),
        out.y * 0.55 + 0.10 * tall * sin.max(0.0),
        out.z + 0.24 * under.crawl.reach * cos,
    );
    let own = hip + drawn.lerp(rows, smooth(under.wet));
    let [at, middle] = under.body;
    at + under.turned * (own - middle) - Vec3::Y * leg.tip.y
}

/// How near its root a foot may come, in how far out it rests.
const CLOSEST: f32 = 0.35;

/// How far ahead a foot looks whether it will still reach, in seconds.
const SOON: f32 = 0.05;

/// Where in the plane a leg rests in the ankle of one is that stands at `to`, and
/// the turn at its root that brings the plane there; and how much too far in under
/// the body that place is.
///
/// Past its root a leg would have to turn right round, and past its hip to fold over
/// backward, both from one frame to the next: it stays out of there.
fn planed(rig: &Rig, leg: &Limbed, to: Vec3) -> (Vec3, Quat, f32) {
    let [root, hip, knee, ankle] = leg.joints.map(|joint| rig.joints[joint].position);
    let out = (leg.tip - root).with_y(0.0);
    let (long, out) = (out.length(), out.normalize_or(Vec3::X));
    let beyond = (hip - root).dot(out) + 0.33 * (hip.distance(knee) + knee.distance(ankle));
    let near = (CLOSEST * long).max(beyond).min(0.8 * long);
    let inside = (near - (to - root).dot(out)).max(0.0);
    let to = to + out * inside;
    let yaw = Rot::y(turn_of(root, leg.tip, to));
    let goal = yaw.inverse() * (to - root) + root + ankle - leg.tip;
    (goal, yaw, inside)
}

/// How much of a leg it takes to stand at `to`: more than one is where it does not
/// reach, or not without going in under the body.
fn stretch(rig: &Rig, leg: &Limbed, to: Vec3) -> f32 {
    let [_, hip, knee, ankle] = leg.joints.map(|joint| rig.joints[joint].position);
    let (goal, _, inside) = planed(rig, leg, to);
    let far = goal.distance(hip) / (hip.distance(knee) + knee.distance(ankle)).max(1e-4);
    if inside > 0.0 { far.max(1.01) } else { far }
}

/// Bends a leg so that its tip comes to `to`, in the space the body rests in, and
/// says how much it falls short.
///
/// It turns at the body until its plane holds the place, and bends at hip and knee
/// in that plane, the knee staying on the side it is on; what is under the ankle
/// keeps the slant it stands with, or hangs on in the line of the shin as far as it
/// is `loose`.
fn bend(rig: &Rig, pose: &mut Pose, leg: &Limbed, to: Vec3, loose: f32) -> f32 {
    let [_, hip, knee, ankle] = leg.joints.map(|joint| rig.joints[joint].position);
    let (goal, yaw, _) = planed(rig, leg, to);
    let foot = ankle - leg.tip;
    let [thigh, shin] = [hip.distance(knee), knee.distance(ankle)];
    let way = goal - hip;
    let far = way.length();
    let held = far.clamp((thigh - shin).abs() * 1.02 + 1e-4, (thigh + shin) * 0.999);
    let along = way.normalize_or(Vec3::NEG_Y);
    let rests = (ankle - hip).normalize_or(Vec3::NEG_Y);
    let side = (knee - hip) - rests * rests.dot(knee - hip);
    let side = crate::det::from_rotation_arc(rests, along) * side.normalize_or(Vec3::Y);
    let side = (side - along * along.dot(side)).normalize_or(Vec3::Y);
    let near = (thigh * thigh - shin * shin + held * held) / (2.0 * held);
    let aside = (thigh * thigh - near * near).max(0.0).sqrt();
    let bent = hip + along * near + side * aside;
    let end = hip + along * held;

    let across = rests.cross(knee - hip).normalize_or(Vec3::X);
    let over = along.cross(side).normalize_or(Vec3::X);
    let one = between([knee - hip, across], [bent - hip, over]);
    let two = between([ankle - knee, across], [end - bent, over]);
    pose.rotations[leg.joints[0]] = yaw;
    pose.rotations[leg.joints[1]] = one;
    pose.rotations[leg.joints[2]] = one.inverse() * two;
    let line = crate::det::from_rotation_arc(
        -foot.normalize_or(Vec3::Y),
        (ankle - knee).normalize_or(Vec3::NEG_Y),
    );
    pose.rotations[leg.joints[3]] = if loose > 0.0 {
        crate::det::slerp(two.inverse(), line, 0.85 * loose)
    } else {
        two.inverse()
    };
    (far - held).max(0.0)
}

/// Where hip, knee, ankle and tip of a leg are that is bent to `to`, and how much
/// it falls short.
pub(crate) fn bent_to(rig: &Rig, leg: &Limbed, to: Vec3) -> ([Vec3; 4], f32) {
    let mut pose = Pose::rest(rig);
    let short = bend(rig, &mut pose, leg, to, 1.0);
    let [root, hip, knee, ankle] = leg.joints.map(|joint| rig.joints[joint].position);
    let mut at = root;
    let mut turned = Quat::IDENTITY;
    let mut from = root;
    let line = [hip, knee, ankle, leg.tip];
    let own = std::array::from_fn(|k| {
        turned *= pose.rotations[leg.joints[k]];
        at += turned * (line[k] - from);
        from = line[k];
        at
    });
    (own, short)
}

/// The turn from one way with what is across it to another.
fn between([from, over]: [Vec3; 2], [to, across]: [Vec3; 2]) -> Quat {
    let frame = |along: Vec3, across: Vec3| {
        let along = along.normalize_or(Vec3::Z);
        let across = (across - along * along.dot(across)).normalize_or(Vec3::X);
        Mat3::from_cols(along, across, along.cross(across))
    };
    Quat::from_mat3(&(frame(to, across) * frame(from, over).transpose())).normalize()
}
