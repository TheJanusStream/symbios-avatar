//! What it does besides going: how it breathes and looks about, how its body rides
//! on its steps, and what it can be asked for.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

use super::legs::Going;
use super::{Crawl, Posture, mirrored, smooth};
use crate::anim::pose::Pose;
use crate::det::{DetMath, Rot};

/// What one that crawls can be asked for. The last one takes wings.
pub const ROSTER: &[&str] = &[LIES, RISES, WAVES, GROOMS, DANCES, REARS, OPENS];
/// It lies down and stays there, until it goes on or is asked to get up.
const LIES: &str = "Lie Down";
/// And gets up.
const RISES: &str = crate::anim::emote::GET_UP;
const WAVES: &str = "Greeting";
const GROOMS: &str = "Groom";
const DANCES: &str = "Dance";
const REARS: &str = "Threaten";
const OPENS: &str = "Open Wings";

/// What this one can be asked for.
pub(crate) fn roster(crawl: &Crawl) -> &'static [&'static str] {
    let all = ROSTER.len();
    &ROSTER[..all - usize::from(crawl.wings.is_empty())]
}

/// How long it takes to go into what it stays in, in seconds, and `None` for what it
/// does once: [`crate::anim::emote::seconds`].
pub(crate) fn seconds(name: &str) -> Option<f32> {
    (name == LIES).then_some(DOWN)
}

/// How long each lasts, in seconds; lying down goes on.
fn lasts(name: &str) -> f32 {
    match name {
        WAVES => 2.4,
        GROOMS => 4.2,
        DANCES => 4.8,
        REARS => 3.0,
        OPENS => 3.2,
        _ => f32::INFINITY,
    }
}

/// How far a foot goes to and fro as it wipes, aside, up and to the front, in
/// heights of the back.
pub(crate) const WIPES: [f32; 3] = [0.0, 0.11, 0.08];

/// How long it takes to go down and to get up, in seconds.
const DOWN: f32 = 0.9;
const UP: f32 = 0.6;

/// What it was asked for and does.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Doing {
    what: Option<&'static str>,
    /// For how long, in seconds.
    since: f32,
    /// How far it is into it: `1` in the midst, less as it begins and ends.
    how: f32,
    /// Whether it is ending.
    ends: bool,
    /// What it was asked for meanwhile, and does as soon as this has ended.
    next: Option<&'static str>,
}

impl Doing {
    pub(super) fn is_on(&self) -> bool {
        self.what.is_some()
    }

    /// See [`super::Crawler::seat`].
    pub(super) fn seat(&mut self, name: &str, through: f32) -> bool {
        if name != LIES {
            return false;
        }
        *self = if through <= 0.0 {
            Self::default()
        } else {
            Self {
                what: Some(LIES),
                since: through * DOWN,
                how: through.min(1.0),
                ..Self::default()
            }
        };
        true
    }

    /// What it does and for how long it has.
    pub(super) fn now(&self) -> Option<(&'static str, f32)> {
        self.what.map(|what| (what, self.since))
    }

    pub(super) fn step(&mut self, crawl: &Crawl, asked: Option<&str>, stirs: bool, delta: f32) {
        if let Some(asked) = asked
            && let Some(&asked) = roster(crawl).iter().find(|own| **own == asked)
            && !stirs
        {
            match self.what {
                _ if asked == RISES => self.ends = true,
                None => self.what = Some(asked),
                // On its way up it can lie down again from where it is.
                Some(LIES) if asked == LIES => {
                    self.ends = false;
                    self.next = None;
                }
                Some(own) if own == asked && !self.ends => {}
                Some(_) => {
                    self.ends = true;
                    self.next = Some(asked);
                }
            }
        }
        if stirs {
            self.next = None;
        }
        let Some(what) = self.what else {
            return;
        };
        self.since += delta;
        self.ends |= stirs || self.since > lasts(what) - 0.35;
        let over = match (what == LIES, self.ends) {
            (true, false) => DOWN,
            (true, true) => {
                if stirs {
                    0.35 * UP
                } else {
                    UP
                }
            }
            _ => 0.35,
        };
        let step = delta / over;
        self.how = if self.ends {
            self.how - step
        } else {
            self.how + step
        }
        .clamp(0.0, 1.0);
        if self.ends && self.how <= 0.0 {
            *self = Self {
                what: self.next,
                ..Self::default()
            };
        }
    }

    pub(super) fn pose(&self, crawl: &Crawl, posture: &mut Posture) {
        let Some(what) = self.what else {
            return;
        };
        let how = smooth(self.how);
        let t = self.since;
        let wave = |rate: f32, from: f32| ((t * rate + from) * TAU).det_sin();
        match what {
            LIES => {
                // Down until its belly is nearly on the ground, legs drawn in.
                posture.moved.y -= how * crawl.down;
                // The less it has to go down, the further.
                posture.gathered = how * (0.30 + 0.60 * smooth(1.0 - crawl.down / 0.20));
                // Arms that hang low stay above it.
                if let Some(arms) = &crawl.arms {
                    for (arm, limb) in posture.arms.iter_mut().zip(arms) {
                        let sunk = crawl.down + 0.06 - limb.tip.y / crawl.tall;
                        arm.y += how * sunk.max(0.0);
                    }
                }
                posture.head.x += 0.22 * how * crawl.temper.looks.min(1.0);
                for feeler in &mut posture.feelers {
                    feeler[0] -= 0.22 * how;
                    feeler[1] += 0.35 * how;
                }
                posture.tail[0] -= 0.10 * how;
            }
            WAVES => {
                let up = 0.5 + 0.5 * wave(1.6, 0.0);
                if crawl.temper.grasps && crawl.arms.is_some() {
                    // With a pincer, that opens and shuts.
                    let at = Vec3::new(0.40 - 0.30 * up, 0.55 + 0.35 * up, 0.10);
                    posture.arms[0] = posture.arms[0].lerp(at, how);
                    posture.fingers[0] = posture.fingers[0].max(how * up);
                } else {
                    // Far out to the side, where it is seen beside the head.
                    let at = Vec3::new(1.00 - 0.55 * up, 0.75 + 0.55 * up, 0.42);
                    self.raise(crawl, posture, 0, at, how);
                }
                posture.turned.x -= (0.10 * how).min(crawl.rears);
                posture.turned.z += 0.06 * how;
                posture.head.z += 0.20 * how * wave(0.8, 0.0) * crawl.temper.looks.min(1.0);
            }
            GROOMS => {
                // Both front feet to its face, one over the other, and down over
                // its feelers.
                for side in 0..2 {
                    let from = 0.5 * side as f32;
                    let [_, high, far] = WIPES;
                    let at = Vec3::new(0.0, high * wave(1.7, from), far * wave(1.7, from + 0.25));
                    self.before_face(crawl, posture, side, at, how);
                    posture.feelers[side][0] -= how * (0.35 + 0.25 * wave(1.7, from));
                }
                posture.turned.x -= (0.08 * how).min(crawl.rears);
                posture.head.x +=
                    how * (0.16 + 0.06 * wave(0.85, 0.0)) * crawl.temper.looks.min(1.0);
                posture.jaws += 0.5 * how * (0.5 + 0.5 * wave(1.7, 0.0));
            }
            DANCES if crawl.temper.waggles => {
                // A bee's: to and fro along a line, and the hind part shaken as it
                // goes up it.
                let round = (t / 2.4).rem_euclid(1.0);
                let runs = smooth((round / 0.12).min((0.6 - round) / 0.12));
                posture.turned.y +=
                    how * (0.17 * wave(6.0, 0.0) * runs + 0.30 * wave(1.0 / 2.4, 0.0));
                posture.moved.x += how * 0.05 * wave(6.0, 0.0) * runs;
                posture.moved.z += how * 0.10 * (round * TAU).det_sin();
                posture.hind[1] += how * 0.42 * wave(6.0, 0.08) * runs;
                posture.wings = posture.wings.max(0.16 * how * runs);
            }
            DANCES => {
                // A jumping spider's: front feet up, down, and from side to side.
                let beat = wave(1.25, 0.0);
                for side in 0..2 {
                    let sign = if side == 0 { 1.0 } else { -1.0 };
                    let up = 0.5 + 0.5 * wave(2.5, 0.25 * side as f32);
                    self.raise(
                        crawl,
                        posture,
                        side,
                        Vec3::new(
                            0.22 + 0.10 * up,
                            0.92 + 0.34 * up,
                            0.04 + 0.06 * sign * beat,
                        ),
                        how,
                    );
                }
                posture.moved.x += how * 0.13 * beat;
                posture.moved.y += how * 0.05 * wave(2.5, 0.0).abs();
                posture.turned.z += how * 0.11 * beat;
                posture.turned.y += how * 0.10 * wave(1.25, 0.2);
                posture.turned.x -= how * crawl.rears.min(0.16);
                posture.hind[0] -= how * (0.16 + 0.12 * wave(2.5, 0.1));
                posture.hind[1] += how * 0.16 * wave(1.25, 0.3);
            }
            REARS => {
                let sways = wave(0.7, 0.0);
                posture.turned.x -= how * crawl.rears;
                posture.moved.y += how * 0.08;
                posture.moved.z -= how * 0.10;
                posture.turned.y += how * 0.07 * sways;
                // With what it catches with, if that is made for it; or else it holds
                // its front legs up as high as they go.
                for side in 0..2 {
                    if crawl.temper.grasps {
                        let at = Vec3::new(0.26, 0.30 + 0.05 * sways, 0.16);
                        posture.arms[side] = posture.arms[side].lerp(at, how);
                    } else {
                        let at = Vec3::new(0.20, 1.10 + 0.06 * sways, 0.12);
                        posture.held[0][side] = (at, how);
                        posture.arms[side] = posture.arms[side].lerp(Vec3::Y * 0.12, how);
                    }
                    posture.fingers[side] = posture.fingers[side].max(how);
                }
                posture.jaws += how * (0.7 + 0.3 * wave(1.4, 0.0));
                posture.tail[0] += how * (0.12 + 0.05 * wave(1.4, 0.2));
                posture.hind[0] -= how * 0.10;
                if crawl.temper.fans || crawl.temper.grasps {
                    posture.wings = posture.wings.max(0.9 * how);
                }
            }
            OPENS => {
                let slow = 0.5 - 0.5 * (t / 1.5 * TAU).det_cos();
                posture.wings = posture.wings.max(how * (0.35 + 0.65 * slow));
                posture.moved.y += 0.04 * how;
            }
            _ => {}
        }
    }

    /// A front foot up off the ground, on one with six of them or eight; an arm on
    /// one that needs all four.
    fn raise(&self, crawl: &Crawl, posture: &mut Posture, side: usize, at: Vec3, how: f32) {
        if crawl.legs.len() > 2 {
            posture.held[0][side] = (at, how);
        } else {
            let at = at * Vec3::new(1.0, 0.45, 1.0);
            posture.arms[side] = posture.arms[side].lerp(at, how);
        }
    }

    /// A front foot, or the arm of one that has arms, to so far from where it cleans.
    fn before_face(&self, crawl: &Crawl, posture: &mut Posture, side: usize, at: Vec3, how: f32) {
        let limbs = crawl.arms.as_ref().unwrap_or(&crawl.legs[0]);
        // The left one's, which the right one is a mirror of.
        let at = crawl.grooms / crawl.tall + at - limbs[0].tip / crawl.tall;
        if crawl.arms.is_some() {
            posture.arms[side] = posture.arms[side].lerp(at, how);
        } else {
            posture.held[0][side] = (at, how);
        }
    }
}

/// Something that goes to and fro without ever coming back the same way.
fn wanders(time: f32, rate: f32, from: f32) -> f32 {
    let one = (time * rate + from * 7.3).det_sin();
    let two = (time * rate * 0.618 + from * 3.1).det_sin();
    0.6 * one + 0.4 * two
}

/// A short stir now and then: `0` most of the time.
fn now_and_then(time: f32, every: f32, from: f32) -> f32 {
    let at = (time / every + from).rem_euclid(1.0);
    let at = at * every / 0.7;
    if at < 1.0 { (PI * at).det_sin() } else { 0.0 }
}

/// How it stands: breathing, its feelers about, its head turned to this and that.
///
/// `quick` is the clock of its feelers beside that of all the rest.
pub(super) fn idles(
    crawl: &Crawl,
    [time, quick]: [f32; 2],
    fast: f32,
    aloft: bool,
    posture: &mut Posture,
) {
    let temper = &crawl.temper;
    let calm = 1.0 - 0.8 * fast;
    posture.moved.y += 0.006 * (time * 1.9).det_sin() * calm;
    posture.hind[0] += 0.020 * (time * 1.9 + 0.7).det_sin();
    posture.hind[1] += 0.030 * wanders(time, 0.55, 0.2) * calm;
    posture.tail[0] += 0.05 * wanders(time, 0.8, 0.5);
    posture.tail[1] += 0.07 * wanders(time, 0.6, 0.8);
    // It looks at one thing, and then at another: held, and gone to quickly.
    let glance = |every: f32, from: f32| {
        let at = time / every + from;
        let own = at.floor();
        let was = ((own - 1.0) * 12.9898).det_sin();
        let now = (own * 12.9898).det_sin();
        was + (now - was) * smooth((at - own) * every / 0.35)
    };
    posture.head.y += temper.looks * glance(2.6, 0.0) * calm;
    posture.head.x += 0.35 * temper.looks * glance(3.7, 0.4) * calm;
    posture.head.z += 0.45 * temper.looks * glance(5.3, 0.7) * calm;
    for side in 0..2 {
        let own = 0.37 * side as f32;
        let feeler = &mut posture.feelers[side];
        feeler[0] += 0.16 * wanders(quick, 1.7, own);
        feeler[1] += 0.14 * wanders(quick, 1.3, own + 0.5);
        feeler[2] += 0.14 * wanders(quick, 2.1, own + 0.9);
        if aloft {
            feeler[0] -= 0.15;
            feeler[2] += 0.10;
        }
        let taps = now_and_then(time, 3.1, 0.5 * side as f32);
        posture.arms[side] += Vec3::new(
            0.015 * wanders(time, 0.9, own),
            0.02 * wanders(time, 1.1, own + 0.3) + 0.06 * taps,
            0.02 * wanders(time, 0.7, own + 0.6),
        );
        posture.fingers[side] += 0.5 * now_and_then(time, 4.3, 0.31 + 0.5 * side as f32);
    }
    posture.jaws += 0.35 * now_and_then(time, 3.7, 0.2);
    if temper.fans && !aloft {
        // Butterflies open and shut their wings as they sit.
        let slow = 0.5 - 0.5 * (time * 0.9).det_cos();
        posture.wings = posture.wings.max(calm * 0.75 * smooth(slow));
    } else if !crawl.wings.is_empty() && crawl.cases.is_none() && !aloft {
        posture.wings = posture.wings.max(0.10 * now_and_then(time, 6.1, 0.6));
    }
}

/// How its body rides on its steps.
pub(super) fn walks(crawl: &Crawl, clock: f32, going: &Going, posture: &mut Posture) {
    if going.top < 1e-3 {
        return;
    }
    let how = 0.35 + 0.65 * going.fast;
    let (sin, cos) = crate::det::sin_cos(clock * TAU);
    let twice = (2.0 * clock * TAU).det_sin();
    posture.moved.y += how * (0.012 * twice) - 0.05 * going.fast;
    posture.moved.x += how * 0.014 * sin;
    posture.turned.y += how * 0.030 * cos;
    posture.turned.z += how * 0.022 * sin;
    posture.turned.x += how * 0.010 * twice;
    posture.hind[1] -= how * 0.050 * cos;
    posture.hind[0] -= how * 0.022 * twice;
    posture.head.y -= how * 0.030 * cos;
    posture.tail[1] -= how * 0.04 * cos;
    let _ = crawl;
}

/// Turns the joints of everything but the legs and the wings.
pub(super) fn put(crawl: &Crawl, posture: &Posture, pose: &mut Pose) {
    let turn = |own: Vec3| Rot::y(own.y) * Rot::x(own.x) * Rot::z(own.z);
    if crawl.temper.looks > 0.0 {
        pose.rotations[crawl.head] = turn(posture.head);
    }
    let each = 1.0 / crawl.hind.len().max(1) as f32;
    for &joint in &crawl.hind {
        // It points backward: down is a turn the other way than the head's.
        pose.rotations[joint] = Rot::y(-posture.hind[1] * each) * Rot::x(-posture.hind[0] * each);
    }
    for &joint in &crawl.tail {
        pose.rotations[joint] = Rot::y(-posture.tail[1] * 0.4) * Rot::x(posture.tail[0] * 0.4);
    }
    if let Some(feelers) = &crawl.feelers {
        for (side, joints) in feelers.iter().enumerate() {
            let [up, out, curls] = posture.feelers[side];
            let own = |turn| if side == 0 { turn } else { mirrored(turn) };
            pose.rotations[joints[0]] = own(Rot::y(out) * Rot::x(-up));
            pose.rotations[joints[1]] = own(Rot::y(0.5 * out) * Rot::x(-0.5 * curls));
            pose.rotations[joints[2]] = own(Rot::x(-curls));
        }
    }
    if let Some(jaws) = crawl.jaws {
        let open = Rot::y(0.34 * posture.jaws.clamp(0.0, 1.3));
        pose.rotations[jaws[0]] = open;
        pose.rotations[jaws[1]] = mirrored(open);
    }
    if let Some(fingers) = crawl.fingers {
        for (side, joint) in fingers.into_iter().enumerate() {
            let open = Rot::y(0.42 * posture.fingers[side].clamp(0.0, 1.2));
            pose.rotations[joint] = if side == 0 { open } else { mirrored(open) };
        }
    }
}
