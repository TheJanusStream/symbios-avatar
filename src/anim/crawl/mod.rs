//! How a body goes that stands on six or eight legs: insects, spiders, scorpions
//! ([`crate::animal::bug`]).
//!
//! **Beside the gait, not in it.** Everything in [`super::gait`] counts in a
//! beast's four limbs and in how one falls from one onto the next. A body on six
//! legs never falls: it stands on three of them while the other three go. So what
//! moves it is written the other way round, from the feet: each foot stays on its
//! own place on the ground until its turn comes, then goes to where the next one
//! will be; the body rides over what its feet stand on, and the legs are bent to
//! reach from the one to the other.
//!
//! **The turn runs from the back to the front** on each side, and the two sides
//! are half a round apart. How long a foot stands of that round is all that
//! changes with the speed: three quarters of it at a creep, and the wave that runs
//! along the legs can be seen; half of it at a walk, and the first, the third and
//! the middle one of the other side go together, the tripod all insects run in. A
//! spider's eight and a mantis' four come out of the same rule.

pub(crate) mod legs;
pub(crate) mod ways;
mod wings;

use glam::{Quat, Vec3};

use super::driver::{Carriage, Inputs};
use super::ground::Ground;
use super::pose::Pose;
use super::winged::borne::FlightSize;
use super::winged::flight::{FlightMode, Flown};
use crate::det::{DetMath, Rot};
use crate::rig::Rig;

pub(crate) use legs::measure;
pub use ways::ROSTER;
pub(crate) use ways::{roster, seconds};

/// One of its legs, or an arm: the joints at the body, at the hip, at the knee and
/// at the ankle, and where its tip is as the body rests.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Limbed {
    /// The joints, from the body on.
    pub joints: [usize; 4],
    /// Its tip, in the body's space.
    pub tip: Vec3,
}

/// Where something worn on its trunk sits as the body rests, all in the body's space.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Seat {
    /// The joint that carries it.
    pub joint: usize,
    /// The middle of the body there, or what is as far under the skin as the body is
    /// wide to a side.
    pub at: Vec3,
    /// Which way a ring round the body there looks, or what is set down on it.
    pub along: Vec3,
    /// Half how wide and how high the body is there, in metres.
    pub across: [f32; 2],
    /// Where the thing touches the skin.
    pub skin: Vec3,
    /// Which way is out of the body there.
    pub out: Vec3,
}

/// A pair of wings: the joint at the root of each and the one in its middle, left
/// first, and how the left one lies.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Sails {
    /// Root and middle, left and right.
    pub joints: [[usize; 2]; 2],
    /// How far back, up and round about itself it is turned at rest, in turns.
    pub rest: [f32; 3],
    /// The same as it is spread.
    pub spread: [f32; 3],
    /// Whether the outer half lies folded under the inner one at rest.
    pub folded: bool,
    /// How long it is spread, in metres.
    pub long: f32,
}

/// How it carries itself, by what it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Temper {
    /// How many beats a second its wings make, and how far they go to each side of
    /// the middle, in radians.
    pub beat: [f32; 2],
    /// How much later the hind wings beat than the fore ones, in beats.
    pub apart: f32,
    /// Whether it sails with its wings held still.
    pub sails: bool,
    /// Whether it opens and shuts its wings as it rests.
    pub fans: bool,
    /// How far its nose is up as it hangs in the air, in radians.
    pub nose: f32,
    /// How far it turns its head to look about, in radians.
    pub looks: f32,
    /// Whether the limbs before its legs are made to catch and hold with.
    pub grasps: bool,
    /// Whether it dances with the hind part, as a bee does.
    pub waggles: bool,
}

/// What of a rig the crawl moves: [`Rig::crawl`].
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde-avatar", derive(serde::Serialize, serde::Deserialize))]
pub struct Crawl {
    /// How high its back is, in metres.
    pub tall: f32,
    /// Where its trunk ends behind and where its head does before it, along its way in
    /// metres, without jaws, horns, feelers and a tail.
    pub ends: [f32; 2],
    /// Half how wide the trunk is, its wing cases with it, in metres.
    pub wide: f32,
    /// How far out its feet stand from their hips, and how far one goes along while
    /// it stands, in metres.
    pub reach: f32,
    /// See [`Self::reach`].
    pub stride: f32,
    /// How far before the place it stands on at rest the middle of each pair's way
    /// is, in metres: a leg that is nearly straight there cannot go further.
    pub shifts: Vec<f32>,
    /// How far its belly is over the ground, in heights of its back.
    pub down: f32,
    /// How far it can rear up before its hind part is on the ground, in radians.
    pub rears: f32,
    /// The place before its mouth, in the body's space.
    pub face: Vec3,
    /// Where its left front foot cleans it, or the arm of one that has arms: as near
    /// to its face as the limb comes without going through the body.
    pub grooms: Vec3,
    /// The joint in its middle, which everything hangs on.
    pub trunk: usize,
    /// Its head's.
    pub head: usize,
    /// Its hind part's, from the waist on.
    pub hind: Vec<usize>,
    /// Its tail's, from the hind part on.
    pub tail: Vec<usize>,
    /// Its legs, from the front to the back, the left one of each pair first.
    pub legs: Vec<[Limbed; 2]>,
    /// The limbs before them it does not stand on.
    pub arms: Option<[Limbed; 2]>,
    /// The finger of each of its pincers.
    pub fingers: Option<[usize; 2]>,
    /// Its feelers.
    pub feelers: Option<[[usize; 3]; 2]>,
    /// Its jaws.
    pub jaws: Option<[usize; 2]>,
    /// The cases over its wings.
    pub cases: Option<[usize; 2]>,
    /// Its wings, the fore ones first.
    pub wings: Vec<Sails>,
    /// Where worn things sit on its trunk: the first eight of
    /// [`Socket::ALL`](crate::rig::Socket::ALL).
    pub seats: [Seat; 8],
    /// How it carries itself.
    pub temper: Temper,
}

impl Crawl {
    /// How many beats a second it flies at, or `None` without wings.
    #[must_use]
    pub fn beats(&self) -> Option<f32> {
        (!self.wings.is_empty()).then_some(self.temper.beat[0])
    }

    /// How large it is as a flier.
    pub(super) fn flight_size(&self, rig: &Rig) -> FlightSize {
        let at = |joint: usize| rig.joints[joint].position;
        let end = self.hind.last().map_or(at(self.trunk), |&joint| at(joint));
        let span = self
            .wings
            .iter()
            .map(|pair| 2.0 * (at(pair.joints[0][0]).x.abs() + pair.long))
            .fold(0.0, f32::max);
        FlightSize {
            trunk: at(self.head).distance(end),
            stand: self.tall,
            span: Some(span).filter(|span| *span > 0.0),
        }
    }
}

/// What a frame came to.
pub(super) struct Crawled {
    pub pose: Pose,
    pub by: By,
    /// How many of its feet could not reach the ground they stand on.
    pub straining: usize,
}

/// What carried it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum By {
    Rest,
    Feet,
    Air,
    Wings,
    Water,
    Gesture,
}

/// Where one that crawls is in all it does: kept from frame to frame.
#[derive(Clone, Debug)]
pub(super) struct Crawler {
    feet: legs::Feet,
    /// How long it has been going, in seconds, and where on it began.
    time: f32,
    /// The same of what goes quicker the faster it does, its feelers and its
    /// rowing: clocks of their own, as one that is only counted from `time` would
    /// race whenever the speed changes.
    quick: f32,
    rows: f32,
    /// How fast it goes, in its own space, and how fast it turns, both eased.
    pace: Vec3,
    turning: f32,
    /// How the ground under it lies: how high in its middle, how far it falls
    /// toward the back and how far to the right.
    lie: Option<[f32; 3]>,
    /// How far the body is down on its legs after a landing, and how fast it is
    /// going down.
    dip: [f32; 2],
    /// How much of it hangs in the air, `0..=1`, and how fast it fell last.
    hangs: f32,
    falls: f32,
    /// How deep it is in the water, `0..=1`.
    wet: f32,
    flying: wings::Flying,
    doing: ways::Doing,
}

/// How far toward a value something goes in a frame that takes `over` seconds for
/// most of the way.
fn ease(delta: f32, over: f32) -> f32 {
    1.0 - (-delta / over.max(1e-3)).det_exp()
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// How far everything is from where the body rests: what the ways of a body add up
/// before its legs are bent.
#[derive(Clone, Debug, Default)]
pub(super) struct Posture {
    /// The body's middle, in heights of its back.
    pub moved: Vec3,
    /// How far its nose is down, how far it is turned to its left and how far it
    /// leans to its right, in radians.
    pub turned: Vec3,
    /// The same of its head.
    pub head: Vec3,
    /// How far each joint of the hind part bends down and to its left.
    pub hind: [f32; 2],
    /// The same of the tail's.
    pub tail: [f32; 2],
    /// How far each feeler is up, how far out, and how far it curls.
    pub feelers: [[f32; 3]; 2],
    /// How far the jaws and the pincers are open.
    pub jaws: f32,
    pub fingers: [f32; 2],
    /// Where the arms' tips are, from where they rest, in heights of its back:
    /// outward, up and to the front.
    pub arms: [Vec3; 2],
    /// Where the tips of the legs are that it holds up, outward, up and to the
    /// front of where they stand, and how much of each does.
    pub held: [[(Vec3, f32); 2]; 4],
    /// How far its wings and their cases are open, `0..=1`.
    pub wings: f32,
    /// How far its feet stand under it, `0` where they do to `1` right under it.
    pub gathered: f32,
}

impl Crawler {
    pub(super) fn seeded(seed: u64) -> Self {
        // Where on its slow ways it begins: no two of them sway together.
        let began = (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 44) as f32 / 1048.576;
        Self {
            feet: legs::Feet::default(),
            time: began,
            quick: began,
            rows: began,
            pace: Vec3::ZERO,
            turning: 0.0,
            lie: None,
            dip: [0.0; 2],
            hangs: 0.0,
            falls: 0.0,
            wet: 0.0,
            flying: wings::Flying::default(),
            doing: ways::Doing::default(),
        }
    }

    /// Forgets where its feet stood: the body was put somewhere else.
    pub(super) fn warped(&mut self) {
        self.feet.forget();
        self.lie = None;
        self.pace = Vec3::ZERO;
        self.turning = 0.0;
        self.dip = [0.0; 2];
    }

    /// Whether it is off the ground.
    pub(super) fn is_aloft(&self) -> bool {
        self.hangs > 0.5 || self.flying.is_on()
    }

    /// Where in their round its feet are.
    pub(super) fn cycle(&self) -> f32 {
        self.feet.clock
    }

    /// What it was asked for, and how long it has done it.
    pub(super) fn doing(&self) -> Option<(&'static str, f32)> {
        self.doing.now()
    }

    /// Puts it `through` of the way down where it lies, held there from one up, or up
    /// again with nothing or less. `false` for what is no state of its own.
    pub(super) fn seat(&mut self, name: &str, through: f32) -> bool {
        self.doing.seat(name, through)
    }

    /// What it flies as, for its host.
    pub(super) fn flown(&self, crawl: &Crawl) -> Option<Flown> {
        self.flying.flown(crawl)
    }

    /// One frame of it.
    pub(super) fn step<F>(
        &mut self,
        rig: &Rig,
        crawl: &Crawl,
        inputs: &Inputs<'_>,
        carriage: Carriage,
        ground: &F,
    ) -> Crawled
    where
        F: Fn(Vec3) -> Option<Ground>,
    {
        let delta = inputs.delta;
        self.time += delta;
        let tall = crawl.tall;
        // What it is told goes on from frame to frame in what it remembers: one bad
        // number in it would stay for good.
        let velocity = sound(inputs.velocity, FASTEST);
        let facing = sound(inputs.facing, 1e4);
        let place = sound(inputs.at, 1e7);
        let ground = &|at: Vec3| {
            ground(at).filter(|own| own.position.is_finite() && own.position.y.abs() < 1e6)
        };

        // How fast it goes in its own space.
        let world = Vec3::new(velocity.x, 0.0, velocity.z);
        let own = match carriage {
            Carriage::Chassis => Rot::y(-facing) * world,
            Carriage::Own => {
                let way = inputs.heading.map_or(0.0, |heading| heading.angle());
                Rot::y(way) * Vec3::Z * world.length()
            }
        };
        let turn = sound(inputs.turn, 1e3);
        let still = own.length() < 0.02 && turn.abs() < 0.02;
        self.pace += (own - self.pace) * ease(delta, 0.07);
        self.turning += (turn - self.turning) * ease(delta, 0.07);
        if still && self.pace.length() < 0.03 && self.turning.abs() < 0.03 {
            self.pace = Vec3::ZERO;
            self.turning = 0.0;
        }

        // What carries it.
        let swims = inputs.swimming;
        self.wet += (f32::from(u8::from(swims)) - self.wet) * ease(delta, 0.18);
        let flight = inputs.flight.filter(|_| !swims && !crawl.wings.is_empty());
        self.flying.step(crawl, flight, self.pace.length(), delta);
        let below = ground(Vec3::ZERO).map_or(-1e3, |own| own.position.y);
        let off = -below / tall + self.flying.high(carriage);
        let rises = velocity.y;
        let leaves = rises > 1.2 * tall.sqrt() && self.flying.mode().is_none();
        let hangs = !swims
            && match self.flying.mode() {
                Some(FlightMode::Takeoff) => self.flying.is_up() || off > 0.35,
                Some(FlightMode::Land) => off > 0.12,
                Some(_) => true,
                None => leaves || off > if self.hangs > 0.5 { 0.10 } else { 0.35 },
            };
        if hangs {
            self.falls = rises.min(0.0);
        } else if self.hangs > 0.5 && !swims {
            // Down on its legs: the faster it came, the deeper it goes into them.
            self.dip[1] -= (0.6 * -self.falls).min(2.6 * tall.sqrt());
            self.falls = 0.0;
        }
        self.hangs = if hangs { 1.0 } else { 0.0 };
        let [dip, fast] = &mut self.dip;
        const SPRINGS: f32 = 15.0;
        let pull = -SPRINGS * SPRINGS * *dip - 1.5 * SPRINGS * *fast;
        *fast += pull * delta.min(0.02);
        // As far as its belly is over the ground and no further.
        let room = crawl.down.min(0.45) * tall;
        *dip = (*dip + *fast * delta.min(0.02)).clamp(-room, 0.2 * tall);

        let mut posture = Posture::default();
        let level = self
            .lie
            .map_or(1.0, |[_, ahead, _]| ahead.det_atan().det_cos());
        let going = legs::Going::of(crawl, self.pace, self.turning, level);
        let stirs = !still || hangs || swims || self.flying.mode().is_some();
        self.doing.step(crawl, inputs.gesture, stirs, delta);
        self.quick += delta * (1.0 + 1.4 * going.fast);
        self.rows += delta * (0.9 + 1.3 * (going.top / 6.0).min(1.0));
        let times = [self.time, self.quick];
        ways::idles(crawl, times, going.fast, self.is_aloft(), &mut posture);
        ways::walks(crawl, self.feet.clock, &going, &mut posture);
        self.doing.pose(crawl, &mut posture);
        self.flying.pose(crawl, off, &mut posture);

        // The ground under it, which it lies along.
        let homes = legs::homes(crawl);
        let read = (!hangs && !swims).then(|| lie_of(&homes, tall, ground));
        let to = read.unwrap_or(match self.lie {
            Some([high, ..]) if !swims && self.flying.mode().is_none() => {
                [high.min(0.0) * 0.6, 0.0, 0.0]
            }
            _ => [0.0; 3],
        });
        let lie = match self.lie {
            Some(mut lie) => {
                let over = if hangs { 0.25 } else { 0.07 };
                for (own, to) in lie.iter_mut().zip(to) {
                    *own += (to - *own) * ease(delta, over);
                }
                lie
            }
            None => to,
        };
        self.lie = Some(lie);
        let [high, falls_back, falls_right] = lie;

        // The body itself.
        let mut pose = Pose::rest(rig);
        let middle = rig.joints[crawl.trunk].position;
        let tilt = Rot::x(-falls_back.det_atan()) * Rot::z(falls_right.det_atan());
        let turned =
            tilt * Rot::y(posture.turned.y) * Rot::x(posture.turned.x) * Rot::z(posture.turned.z);
        let own =
            Vec3::Y * (self.dip[0] + self.flying.height(crawl, carriage)) + posture.moved * tall;
        let at = Vec3::Y * high + tilt * (middle + own);
        pose.rotations[crawl.trunk] = turned;
        pose.translation = at - middle;

        let straining = self.feet.step(&mut legs::Under {
            rig,
            crawl,
            pose: &mut pose,
            body: [at, middle],
            turned,
            lies: tilt,
            going: &going,
            posture: &posture,
            hangs,
            falls: hangs && rises < -0.05,
            wet: self.wet,
            time: self.time,
            rows: self.rows,
            delta,
            carried: legs::Carried {
                at: place,
                facing,
                by: (carriage == Carriage::Own)
                    .then_some([own_pace(self.pace), Vec3::Y * self.turning]),
            },
            ground,
        });
        ways::put(crawl, &posture, &mut pose);
        let high = off * tall + posture.moved.y * tall;
        self.flying
            .beat(rig, crawl, [posture.wings, high], &mut pose);

        let by = if swims {
            By::Water
        } else if self.flying.mode().is_some() {
            By::Wings
        } else if hangs {
            By::Air
        } else if self.doing.is_on() {
            By::Gesture
        } else if still {
            By::Rest
        } else {
            By::Feet
        };
        Crawled {
            pose,
            by,
            straining,
        }
    }
}

/// The fastest anything is taken to go, in metres a second.
const FASTEST: f32 = 400.0;

/// A number or a place as it is told, or nothing of it where that cannot be.
fn sound<T: Default + Copy + Size>(told: T, most: f32) -> T {
    if told.size() <= most {
        told
    } else {
        T::default()
    }
}

trait Size {
    /// How large it is; not a number where any of it is none.
    fn size(self) -> f32;
}

impl Size for f32 {
    fn size(self) -> f32 {
        self.abs()
    }
}

impl Size for Vec3 {
    fn size(self) -> f32 {
        self.length()
    }
}

fn own_pace(pace: Vec3) -> Vec3 {
    Vec3::new(pace.x, 0.0, pace.z)
}

/// How far from the lie of the ground about it the place of one foot may be, in
/// heights of the back: what is further off is a ledge and no slope.
const LEDGE: f32 = 0.30;

/// How the ground lies under its feet: how high in the middle, how much higher a
/// metre to the front, and a metre to its left.
///
/// Where the ground breaks off under some of them it lies as under the others: a
/// slope is half as far down half the way out, and a drop is not.
fn lie_of<F>(homes: &[Vec3], tall: f32, ground: &F) -> [f32; 3]
where
    F: Fn(Vec3) -> Option<Ground>,
{
    let high = |at: Vec3| ground(at).map(|own| own.position.y);
    let here = high(Vec3::ZERO);
    let read: Vec<Vec3> = homes
        .iter()
        .filter_map(|&at| {
            let mut own = high(at)?;
            if let Some((here, half)) = here.zip(high(at * 0.5)) {
                let ledge = LEDGE * tall;
                if ((own - here) - 2.0 * (half - here)).abs() > ledge {
                    own = own.clamp(here - ledge, here + ledge);
                }
            }
            Some(at.with_y(own))
        })
        .collect();
    if read.len() < 3 {
        return [0.0; 3];
    }
    let middle = read.iter().copied().sum::<Vec3>() / read.len() as f32;
    let mut sums = [0.0f32; 5];
    for own in &read {
        let own = *own - middle;
        for (sum, more) in sums.iter_mut().zip([
            own.x * own.x,
            own.z * own.z,
            own.x * own.z,
            own.x * own.y,
            own.z * own.y,
        ]) {
            *sum += more;
        }
    }
    let [xx, zz, xz, xy, zy] = sums;
    let whole = xx * zz - xz * xz;
    if whole < 1e-9 {
        return [middle.y, 0.0, 0.0];
    }
    const STEEP: f32 = 1.2;
    let aside = ((xy * zz - zy * xz) / whole).clamp(-STEEP, STEEP);
    let ahead = ((zy * xx - xy * xz) / whole).clamp(-STEEP, STEEP);
    [middle.y - aside * middle.x - ahead * middle.z, ahead, aside]
}

/// The same turn on the other side of the body.
fn mirrored(own: Quat) -> Quat {
    Quat::from_xyzw(own.x, -own.y, -own.z, own.w)
}

#[cfg(test)]
mod tests;
