//! Its wings: out from under their cases, beating, and folded away again.
//!
//! An insect does not row as a bird does. It hangs in the air under wings that
//! swing to and fro and turn over at each end, so that both ways carry it; what a
//! host sees of that is a body that stands in the air, nose up, and tips forward to
//! go.

use std::f32::consts::TAU;

use super::{Crawl, Posture, Sails, ease, mirrored, smooth};
use crate::anim::driver::Carriage;
use crate::anim::pose::Pose;
use crate::anim::winged::flight::{FLARE_FULL, FLARE_TAU, Flight, FlightMode, Flown};
use crate::det::{self, DetMath, Rot};
use crate::rig::Rig;

/// How long the wings take to open and to fold, in seconds.
const OPENS: f32 = 0.30;
const FOLDS: f32 = 0.45;
/// How long it stands with its wings going before it leaves the ground, in seconds.
const GATHERS: f32 = 0.34;
/// How fast it goes when it lies flat in the air, in metres a second.
const FLAT: f32 = 7.0;
/// How far the cases are turned outward and up, in radians.
const CASES: [f32; 2] = [0.85, 0.62];
/// How far a wing turns over about its own length at each end of its swing, and how
/// far its outer half stays behind, in radians.
const TURNS: f32 = 0.55;
const BEHIND: f32 = 0.22;

/// A flight, while its host flies it, and what is left of one.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Flying {
    mode: Option<FlightMode>,
    seconds: f32,
    /// Where in the beat it is, in beats.
    phase: f32,
    rate: f32,
    /// How far the wings are open, how wide they beat and how deep it flares.
    open: f32,
    width: f32,
    flare: f32,
    /// How far its nose is up, in radians.
    nose: f32,
    /// How high one that carries itself hangs, in heights of its back.
    high: f32,
}

impl Flying {
    pub(super) fn mode(&self) -> Option<FlightMode> {
        self.mode
    }

    pub(super) fn is_on(&self) -> bool {
        self.mode.is_some_and(|mode| mode != FlightMode::Land)
    }

    /// Whether a takeoff has left the ground.
    pub(super) fn is_up(&self) -> bool {
        self.mode
            .is_some_and(|mode| mode != FlightMode::Takeoff || self.seconds > GATHERS)
    }

    pub(super) fn flown(&self, crawl: &Crawl) -> Option<Flown> {
        let mode = self.mode?;
        Some(Flown {
            mode,
            phase: self.phase,
            rate: self.rate,
            downstroke: 0.5,
            extension: self.open,
            amplitude: self.width * crawl.temper.beat[1],
            flare: self.flare,
            level: 1.0,
            seconds: self.seconds,
            lifted: self.is_up(),
            settled: mode == FlightMode::Land && self.seconds > 0.35 && self.high < 0.02,
            height: self.high * crawl.tall,
        })
    }

    /// How high one that carries itself hangs, in heights of its back.
    pub(super) fn high(&self, carriage: Carriage) -> f32 {
        if carriage == Carriage::Own {
            self.high
        } else {
            0.0
        }
    }

    /// How high it hangs over the ground, where nothing else carries it.
    pub(super) fn height(&self, crawl: &Crawl, carriage: Carriage) -> f32 {
        self.high(carriage) * crawl.tall
    }

    pub(super) fn step(&mut self, crawl: &Crawl, flight: Option<Flight>, pace: f32, delta: f32) {
        let temper = &crawl.temper;
        let near = flight
            .and_then(|flight| flight.contact)
            .filter(|left| left.is_finite())
            .map_or(0.0, |left| (FLARE_TAU - left) / (FLARE_TAU - FLARE_FULL));
        let mode = flight.map(|flight| match flight.mode {
            FlightMode::Land => FlightMode::Land,
            _ if near > 0.0 => FlightMode::Flare,
            FlightMode::Glide | FlightMode::Soar if !temper.sails => FlightMode::Flap,
            mode => mode,
        });
        if mode == self.mode {
            self.seconds += delta;
        } else {
            self.mode = mode;
            self.seconds = 0.0;
        }
        let (open, width, rate) = match mode {
            None => (0.0, 0.0, 0.8),
            Some(FlightMode::Takeoff) => (1.0, 1.05, 1.12),
            Some(FlightMode::Flap) => (1.0, 0.92, 1.0),
            Some(FlightMode::Glide | FlightMode::Soar) => (1.0, 0.06, 0.5),
            Some(FlightMode::Dive) => (0.8, 0.45, 0.9),
            Some(FlightMode::Flare) => (1.0, 1.1, 1.08),
            Some(FlightMode::Land) => (
                if self.high > 0.3 { 1.0 } else { 0.0 },
                if self.seconds < 0.12 { 0.7 } else { 0.0 },
                0.9,
            ),
        };
        let over = if open > self.open { OPENS } else { FOLDS };
        let most = delta / over;
        self.open += (open - self.open).clamp(-most, most);
        // They swing once they are out.
        let width = width * smooth((self.open - 0.55) / 0.4);
        self.width += (width - self.width) * ease(delta, 0.10);
        let flare = if mode == Some(FlightMode::Flare) {
            near.clamp(0.35, 1.0)
        } else {
            0.0
        };
        self.flare += (flare - self.flare) * ease(delta, 0.10);
        self.rate = temper.beat[0] * rate;
        let mut goes = self.rate * delta;
        let host = flight.and_then(|flight| flight.phase);
        if let Some(host) = host.filter(|host| host.is_finite()) {
            let apart = (host - self.phase + 0.5).rem_euclid(1.0) - 0.5;
            goes = (goes + 0.2 * apart).clamp(0.5 * goes, 2.0 * goes);
        }
        self.phase = (self.phase + goes).rem_euclid(64.0);
        let nose = match mode {
            None | Some(FlightMode::Land) => 0.0,
            Some(FlightMode::Dive) => -0.75,
            Some(_) if !self.is_up() => 0.10,
            Some(_) => temper.nose * (1.0 - 1.15 * smooth(pace / FLAT)) + 0.45 * self.flare,
        };
        self.nose += (nose - self.nose) * ease(delta, 0.16);
        let high = match mode {
            None | Some(FlightMode::Land) => 0.0,
            Some(_) if self.is_up() => 0.9,
            Some(_) => 0.0,
        };
        self.high += (high - self.high) * ease(delta, 0.30);
        if high == 0.0 && self.high < 0.01 {
            self.high = 0.0;
        }
    }

    /// How it hangs in the air, `high` over the ground in heights of its back.
    pub(super) fn pose(&self, crawl: &Crawl, high: f32, posture: &mut Posture) {
        // Near the ground its nose is only as far up as its hind part has room.
        let clear = smooth(high / 0.9);
        let [back, fore] = crawl.ends;
        let room = high.max(0.0) * crawl.tall / (0.8 * (fore - back)).max(1e-3);
        posture.turned.x -= self.nose.min(0.35 * crawl.rears + room.det_atan());
        posture.wings = posture.wings.max(self.open);
        // A slow wing heaves the body with every beat, a fast one makes it hum.
        let slow = (3.0 / self.rate.max(1.0)).min(1.0);
        let swing = (self.phase * TAU).det_sin() * self.width;
        posture.moved.y -= 0.055 * slow * slow * swing;
        posture.hind[0] +=
            clear * (self.width * (0.10 + 0.08 * slow * swing) - 0.5 * self.nose.min(0.0));
        if !self.is_up() && self.is_on() {
            // It goes down on its legs before it leaps.
            posture.moved.y -= 0.10 * smooth(self.seconds / (0.7 * GATHERS));
        }
    }

    /// Puts wings and cases where they are, `open` of the way out and `high` metres
    /// further over the ground than where they rest.
    pub(super) fn beat(&self, rig: &Rig, crawl: &Crawl, [open, high]: [f32; 2], pose: &mut Pose) {
        if let Some(cases) = crawl.cases {
            let out = smooth(open / 0.6);
            let hums = 0.05 * self.width * (self.phase * TAU + 0.6).det_sin();
            let turn = Rot::y(-CASES[0] * out) * Rot::x((CASES[1] + hums) * out);
            pose.rotations[cases[0]] = turn;
            pose.rotations[cases[1]] = mirrored(turn);
        }
        let from = if crawl.cases.is_some() { 0.35 } else { 0.0 };
        let out = smooth((open - from) / (1.0 - from));
        for (k, pair) in crawl.wings.iter().enumerate() {
            let at = (self.phase - crawl.temper.apart * k as f32) * TAU;
            let (sin, cos) = det::sin_cos(at);
            let wide = crawl.temper.beat[1] * self.width;
            // Near the ground its strokes end above it.
            let hinge = rig.joints[pair.joints[0][0]].position.y + high;
            let deepest = -(0.85 * hinge / pair.long).clamp(0.0, 1.0).det_asin();
            let raised = pair.way(out)[1];
            let least = (raised - wide).max(deepest.min(raised)) - raised;
            let up = 0.5 * (wide + least) + 0.5 * (wide - least) * cos;
            let swing = [up, -TURNS * self.width * sin];
            let turn = pair.turned(out, swing);
            // The outer half comes after the inner one, either way.
            let behind = det::sin_cos(at - 0.9).1;
            let unfolds = if pair.folded {
                std::f32::consts::PI * smooth((out - 0.45) / 0.5)
            } else {
                0.0
            };
            let bends = Rot::z(unfolds - BEHIND * wide * behind);
            for (side, [root, mid]) in pair.joints.into_iter().enumerate() {
                let own = |turn| if side == 0 { turn } else { mirrored(turn) };
                pose.rotations[root] = own(turn);
                pose.rotations[mid] = own(pair.about(bends));
            }
        }
    }
}

impl Sails {
    /// Which way the left wing lies `out` of the way it opens, in radians, back,
    /// up and round.
    fn way(&self, out: f32) -> [f32; 3] {
        std::array::from_fn(|k| (self.rest[k] + (self.spread[k] - self.rest[k]) * out) * TAU)
    }

    /// The turn of the left wing's root, `out` of the way open and swung up and
    /// rolled by so much more.
    fn turned(&self, out: f32, [up, roll]: [f32; 2]) -> glam::Quat {
        let [back, raised, rolled] = self.way(out);
        let rest = self.rest.map(|own| own * TAU);
        let turn = |[back, up, roll]: [f32; 3]| Rot::y(back) * Rot::z(up) * Rot::x(roll);
        turn([back, raised + up, rolled + roll]) * turn(rest).inverse()
    }

    /// A bend given about the axes of the wing laid flat, about those it rests in.
    fn about(&self, bend: glam::Quat) -> glam::Quat {
        let [back, up, roll] = self.rest.map(|own| own * TAU);
        let rest = Rot::y(back) * Rot::z(up) * Rot::x(roll);
        rest * bend * rest.inverse()
    }
}
