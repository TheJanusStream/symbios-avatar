//! What a body on six or eight legs owes the ground it goes over, asked of every
//! one there is.

use glam::Vec3;

use crate::anim::driver::{Driven, Driver, DriverConfig, Inputs, Source};
use crate::anim::{Flier, Flight, FlightMode, Ground, Pose, emote, gesture};
use crate::animal::{Animal, species};
use crate::avatar::AvatarConfig;
use crate::det::Rot;
use crate::rig::Rig;

const HZ: f32 = 60.0;

fn rigs() -> Vec<(&'static str, Rig)> {
    species::bugs()
        .map(|own| {
            let config = AvatarConfig {
                atlas: 16,
                ..AvatarConfig::default()
            };
            let built = Animal::of(own, &own.coats[0]).build(&config);
            (own.name, built.expect("a body").rig)
        })
        .collect()
}

/// A way over the ground.
#[derive(Clone, Copy, Debug)]
struct Trip {
    speed: f32,
    turn: f32,
    slope: f32,
    humps: f32,
}

fn ground_of(trip: Trip, at: Vec3) -> f32 {
    use crate::det::DetMath;
    trip.slope * at.z + trip.humps * (at.x * 2.1).det_sin() * (at.z * 1.7).det_sin()
}

/// What a trip came to: how fast a foot that stands slides at the most, how many
/// frames a leg did not reach, and the most any joint is moved in a frame beyond
/// where it was going.
#[derive(Debug, Default)]
struct Came {
    slides: f32,
    strains: usize,
    jumps: (f32, usize),
    sinks: f32,
    /// How many times a foot was seen standing.
    stood: usize,
    how: String,
}

fn go(rig: &Rig, trip: Trip, seconds: f32) -> Came {
    let crawl = rig.crawl.as_ref().expect("it crawls");
    let mut driver = Driver::new(DriverConfig::default(), 3);
    let (mut at, mut facing) = (Vec3::ZERO, 0.0f32);
    let mut came = Came::default();
    let mut were: [Option<Vec<Vec3>>; 2] = [None, None];
    let mut tips: Vec<Vec3> = vec![];
    // For how many frames each foot has been down.
    let mut downs = [0; 8];
    for frame in 0..(seconds * HZ) as usize {
        facing += trip.turn / HZ;
        // Nobody goes off at full speed from one frame to the next.
        let speed = trip.speed * (frame as f32 / (0.4 * HZ)).min(1.0);
        let velocity = Rot::y(facing) * Vec3::Z * speed;
        at += velocity / HZ;
        let base = ground_of(trip, at);
        let here = at;
        let ground = move |own: Vec3| {
            let world = here + Rot::y(facing) * own;
            Some(Ground {
                position: own.with_y(ground_of(trip, world) - base),
                normal: Vec3::Y,
            })
        };
        let inputs = Inputs {
            delta: 1.0 / HZ,
            velocity,
            at,
            facing,
            turn: trip.turn,
            ..Inputs::default()
        };
        let driven = driver.drive(rig, &inputs, ground).expect("a pose");
        let posed = driven.pose.forward(rig);
        let world = |own: Vec3| at + Vec3::Y * base + Rot::y(facing) * own;
        let now: Vec<Vec3> = crawl
            .legs
            .iter()
            .flatten()
            .map(|leg| {
                let ankle = leg.joints[3];
                let own = posed.positions[ankle]
                    + posed.rotations[ankle] * (leg.tip - rig.joints[ankle].position);
                world(own)
            })
            .collect();
        if frame > 30 {
            let thick = crawl.legs.iter().flatten().map(|leg| leg.tip.y);
            for (((tip, was), thick), down) in now.iter().zip(&tips).zip(thick).zip(&mut downs) {
                let over = tip.y - ground_of(trip, *tip) - thick;
                came.sinks = came.sinks.max(-over);
                *down = if over < 0.002 * crawl.tall {
                    *down + 1
                } else {
                    0
                };
                // From the frame after the one it came down in.
                if *down > 2 {
                    came.stood += 1;
                    let slid = glam::Vec2::new(tip.x - was.x, tip.z - was.z).length() * HZ;
                    came.slides = came.slides.max(slid);
                }
            }
            came.strains += usize::from(driven.strained);
            let joints = &posed.positions;
            if let [Some(one), Some(two)] = &were {
                for (k, joint) in joints.iter().enumerate() {
                    let off = joint.distance(two[k] + (two[k] - one[k]));
                    if off > came.jumps.0 {
                        came.jumps = (off, k);
                        came.how = format!("frame {frame}");
                    }
                }
            }
        }
        were = [were[1].take(), Some(posed.positions.clone())];
        tips = now;
    }
    came
}

/// The ways every one of them is sent.
const TRIPS: [(&str, Trip); 8] = {
    const fn trip(speed: f32, turn: f32, slope: f32, humps: f32) -> Trip {
        Trip {
            speed,
            turn,
            slope,
            humps,
        }
    }
    [
        ("creeping", trip(0.15, 0.0, 0.0, 0.0)),
        ("walking", trip(0.8, 0.0, 0.0, 0.0)),
        ("running", trip(3.0, 0.0, 0.0, 0.0)),
        ("racing", trip(6.0, 0.0, 0.0, 0.0)),
        ("turning on the spot", trip(0.0, 1.5, 0.0, 0.0)),
        ("going round", trip(1.5, 1.2, 0.0, 0.0)),
        ("going up", trip(1.0, 0.0, 0.5, 0.0)),
        ("going over humps", trip(1.0, 0.3, 0.0, 0.15)),
    ]
};

#[test]
fn every_foot_stands_where_it_stands_on_every_ground() {
    let mut off = vec![];
    for (name, rig) in rigs() {
        let tall = rig.crawl.as_ref().expect("it crawls").tall;
        for (what, trip) in TRIPS {
            let came = go(&rig, trip, 6.0);
            println!(
                "{name} {what}: slides {:.3} m/s, strains {}, jumps {:.3} m at {}, sinks {:.4} m, {}",
                came.slides, came.strains, came.jumps.0, came.jumps.1, came.sinks, came.how
            );
            let slides = came.slides > 0.05 || came.stood < 90;
            let sinks = came.sinks > 0.02 * tall;
            let jumps = came.jumps.0 > tall * (0.16 + 0.17 * trip.speed.min(2.0));
            if slides || sinks || jumps || came.strains > 0 {
                off.push(format!("{name} {what}: {came:?}"));
            }
        }
    }
    assert!(off.is_empty(), "{} of them:\n{}", off.len(), off.join("\n"));
}

/// One that is driven on level ground, at rest until something is asked.
struct Kept<'a> {
    rig: &'a Rig,
    driver: Driver,
    high: f32,
    climbs: f32,
}

impl<'a> Kept<'a> {
    fn new(rig: &'a Rig) -> Self {
        Self {
            rig,
            driver: Driver::new(DriverConfig::default(), 3),
            high: 0.0,
            climbs: 0.0,
        }
    }

    fn frame(&mut self, asked: Inputs<'_>) -> Driven {
        let delta = if asked.delta > 0.0 {
            asked.delta
        } else {
            1.0 / HZ
        };
        let inputs = Inputs {
            delta,
            at: Vec3::Y * self.high,
            velocity: asked.velocity.with_y(self.climbs),
            ..asked
        };
        let high = self.high;
        let ground = move |own: Vec3| {
            Some(Ground {
                position: own.with_y(-high),
                normal: Vec3::Y,
            })
        };
        self.driver
            .drive(self.rig, &inputs, ground)
            .expect("a pose")
    }

    fn rests(&mut self, seconds: f32) -> Pose {
        let mut pose = Pose::rest(self.rig);
        for _ in 0..(seconds * HZ) as usize {
            pose = self.frame(Inputs::default()).pose;
        }
        pose
    }

    fn asked(&mut self, name: &str) -> Driven {
        self.frame(Inputs {
            gesture: Some(name),
            ..Inputs::default()
        })
    }
}

/// How far the joint of one pose is from that of another, the farthest of them.
fn apart(rig: &Rig, one: &Pose, two: &Pose) -> f32 {
    let (one, two) = (one.forward(rig), two.forward(rig));
    one.positions
        .iter()
        .zip(&two.positions)
        .map(|(a, b)| a.distance(*b))
        .fold(0.0, f32::max)
}

fn trunk(rig: &Rig, pose: &Pose) -> f32 {
    pose.forward(rig).positions[rig.crawl.as_ref().expect("it crawls").trunk].y
}

#[test]
fn whatever_it_is_asked_for_it_does_and_then_stands_again() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        let all = gesture::roster(&rig);
        assert_eq!(
            all.contains(&"Open Wings"),
            !crawl.wings.is_empty(),
            "{name}"
        );
        for &asked in all.iter().filter(|own| **own != emote::GET_UP) {
            assert!(gesture::for_body(&rig, asked).is_none(), "{name} {asked}");
            let mut kept = Kept::new(&rig);
            let stood = kept.rests(1.0);
            kept.asked(asked);
            let (mut most, mut done) = (0.0f32, false);
            let mut before = stood.clone();
            for frame in 0..(6.0 * HZ) as usize {
                let driven = kept.frame(Inputs::default());
                most = most.max(apart(&rig, &driven.pose, &stood));
                let step = apart(&rig, &driven.pose, &before);
                assert!(
                    step < 0.22 * crawl.reach,
                    "{name} {asked}: a joint goes {step} m in frame {frame}"
                );
                before = driven.pose;
                done = driven.source != Source::Gesture;
            }
            assert!(most > 0.05 * crawl.tall, "{name} {asked}: only {most} m");
            let stays = emote::seconds(&rig, asked).is_some();
            assert_eq!(done, !stays, "{name} {asked}");
        }
    }
}

#[test]
fn one_that_lies_down_stays_there_until_it_gets_up_or_goes() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        let down = crawl.down * crawl.tall;
        let mut kept = Kept::new(&rig);
        let stood = trunk(&rig, &kept.rests(1.0));
        kept.asked("Lie Down");
        let lay = kept.rests(8.0);
        assert!(
            trunk(&rig, &lay) < stood - 0.6 * down + 0.03 * crawl.tall,
            "{name} lies at {} and stood at {stood}",
            trunk(&rig, &lay)
        );
        kept.asked(emote::GET_UP);
        let up = trunk(&rig, &kept.rests(1.5));
        assert!((up - stood).abs() < 0.1 * stood, "{name} gets up to {up}");

        // Put there at once, it lies as one that went there.
        let mut put = Kept::new(&rig);
        assert!(put.driver.seat(&rig, "Lie Down", 1.0));
        let first = put.frame(Inputs::default());
        assert_eq!(first.source, Source::Gesture, "{name}");
        let off = (trunk(&rig, &first.pose) - trunk(&rig, &lay)).abs();
        assert!(off < 0.05 * stood, "{name} is put {off} m off");
        assert!(!put.driver.seat(&rig, "Sit", 1.0), "{name}");

        let mut source = Source::Gesture;
        for _ in 0..(1.0 * HZ) as usize {
            source = put
                .frame(Inputs {
                    velocity: Vec3::Z * 0.8,
                    ..Inputs::default()
                })
                .source;
        }
        assert_eq!(source, Source::Gait, "{name}");
    }
}

#[test]
fn what_has_wings_flies_and_folds_them_again() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        let mut kept = Kept::new(&rig);
        let stood = kept.rests(1.0);
        if crawl.wings.is_empty() {
            assert_eq!(rig.flier(), None, "{name}");
            assert!(kept.driver.flight(&rig).is_none(), "{name}");
            continue;
        }
        assert_eq!(rig.flier(), Some(Flier::Insect), "{name}");
        let size = rig.flight_size().expect("a size");
        assert!(
            size.span.expect("wings") > 0.5 * size.trunk,
            "{name} {size:?}"
        );

        let wing = crawl.wings[0].joints[0][0];
        let mut lifted = None;
        let mut widest = 0.0f32;
        let mut before = stood.clone();
        for frame in 0..(4.0 * HZ) as usize {
            let t = frame as f32 / HZ;
            let mode = if t < 0.6 {
                FlightMode::Takeoff
            } else {
                FlightMode::Flap
            };
            let up = kept.driver.flight(&rig).is_some_and(|own| own.lifted);
            if up {
                lifted.get_or_insert(t);
                kept.climbs = (3.0 * (1.5 - kept.high)).clamp(-3.0, 3.0);
                kept.high += kept.climbs / HZ;
            }
            let driven = kept.frame(Inputs {
                flight: Some(Flight::new(mode)),
                ..Inputs::default()
            });
            assert_eq!(driven.source, Source::Fly, "{name} at {t}");
            let turned = driven.pose.rotations[wing].angle_between(stood.rotations[wing]);
            widest = widest.max(turned);
            before = driven.pose;
        }
        let lifted = lifted.expect("it takes off");
        assert!(
            (0.1..0.8).contains(&lifted),
            "{name} takes off after {lifted} s"
        );
        assert!(widest > 0.5, "{name} opens its wings by {widest}");
        let legs: Vec<f32> = crawl
            .legs
            .iter()
            .map(|pair| before.forward(&rig).positions[pair[0].joints[3]].y)
            .collect();
        assert!(
            legs.iter().all(|own| *own > -0.6 * crawl.tall),
            "{name} hangs its legs to {legs:?}"
        );

        // And down again.
        let mut settled = None;
        for frame in 0..(6.0 * HZ) as usize {
            let mode = if kept.high < 0.1 {
                FlightMode::Land
            } else {
                FlightMode::Flare
            };
            let down = kept.driver.flight(&rig).is_none_or(|own| own.settled);
            if down && kept.high <= 0.0 {
                settled.get_or_insert(frame as f32 / HZ);
            }
            kept.climbs = if kept.high > 0.0 {
                (-3.0 * kept.high).clamp(-1.5, -0.2)
            } else {
                0.0
            };
            kept.high = (kept.high + kept.climbs / HZ).max(0.0);
            kept.frame(Inputs {
                flight: settled.is_none().then(|| Flight::new(mode)),
                ..Inputs::default()
            });
        }
        let settled = settled.expect("it settles");
        assert!(settled < 4.0, "{name} settles after {settled} s");
        let after = kept.rests(1.0);
        for pair in &crawl.wings {
            let joint = pair.joints[0][0];
            let off = after.rotations[joint].angle_between(stood.rotations[joint]);
            // A butterfly opens and shuts them a little where it sits.
            let sways = if crawl.temper.fans { 0.7 } else { 0.05 };
            assert!(off < sways, "{name} keeps a wing open by {off}");
        }
    }
}

#[test]
fn a_leap_and_a_swim_are_told_from_a_walk() {
    for (name, rig) in rigs() {
        let mut kept = Kept::new(&rig);
        kept.rests(1.0);
        kept.climbs = 3.0;
        let (mut leapt, mut lowest) = (false, 0.0f32);
        for _ in 0..(2.0 * HZ) as usize {
            kept.high = (kept.high + kept.climbs / HZ).max(0.0);
            kept.climbs = if kept.high > 0.0 {
                kept.climbs - 9.81 / HZ
            } else {
                0.0
            };
            let driven = kept.frame(Inputs::default());
            leapt |= driven.source == Source::Leap;
            let crawl = rig.crawl.as_ref().expect("it crawls");
            let posed = driven.pose.forward(&rig);
            let ankles = crawl.legs.iter().flatten().map(|leg| leg.joints[3]);
            for ankle in ankles {
                lowest = lowest.min(posed.positions[ankle].y + kept.high);
            }
        }
        assert!(leapt, "{name} leaps");
        assert!(lowest > -0.02, "{name} goes {lowest} m into the ground");
        let swims = kept.frame(Inputs {
            swimming: true,
            velocity: Vec3::Z * 0.6,
            ..Inputs::default()
        });
        assert!(
            matches!(swims.source, Source::Swim),
            "{name} {:?} in the water",
            swims.source
        );
    }
}

#[test]
fn a_frame_of_any_length_leaves_a_whole_body() {
    for (name, rig) in rigs() {
        let mut kept = Kept::new(&rig);
        assert!(
            kept.driver
                .drive(&rig, &Inputs::default(), |_| None)
                .is_none()
        );
        let ways = [1e-6, 1.0 / 240.0, 1.0 / 60.0, 0.25, 3.0, 40.0];
        for (k, delta) in ways.into_iter().cycle().take(60).enumerate() {
            let velocity = Vec3::Z * [0.0, 0.8, 12.0, 60.0][k % 4];
            let driven = kept
                .driver
                .drive(
                    &rig,
                    &Inputs {
                        delta,
                        velocity,
                        turn: [0.0, 9.0, -9.0][k % 3],
                        ..Inputs::default()
                    },
                    |_| None,
                )
                .expect("a pose");
            let whole = driven.pose.rotations.iter().all(|own| own.is_finite())
                && driven.pose.translation.is_finite();
            assert!(whole, "{name} at frame {k} of {delta} s");
        }
    }
}

#[cfg(feature = "serde-avatar")]
#[test]
fn how_one_goes_crosses_the_wire_with_its_bones() {
    for (name, rig) in rigs() {
        let sent = serde_json::to_string(&rig).expect("it is written");
        let came: Rig = serde_json::from_str(&sent).expect("it is read");
        assert_eq!(came.crawl, rig.crawl, "{name}");
    }
}

/// Asked for one thing while it still does another, it ends the first and then does
/// the second: no joint is anywhere else from one frame to the next.
#[test]
fn one_gesture_after_another_goes_over_without_a_jump() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        for [first, second] in [["Threaten", "Groom"], ["Greeting", "Dance"]] {
            let mut kept = Kept::new(&rig);
            let mut before = kept.rests(1.0);
            kept.asked(first);
            for frame in 0..(8.0 * HZ) as usize {
                let driven = if frame == 36 {
                    kept.asked(second)
                } else {
                    kept.frame(Inputs::default())
                };
                let step = apart(&rig, &driven.pose, &before);
                assert!(
                    step < 0.22 * crawl.reach,
                    "{name} {first}, {second}: a joint goes {step} m in frame {frame}"
                );
                before = driven.pose;
            }
        }
    }
}

/// One that comes down a slope of air keeps its hind part and its legs out of the
/// ground, whoever carries it.
#[test]
fn one_that_lands_sets_nothing_into_the_ground() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        if crawl.wings.is_empty() {
            continue;
        }
        let own: Vec<usize> = crawl
            .legs
            .iter()
            .flatten()
            .flat_map(|own| own.joints)
            .collect();
        let wings: Vec<usize> = crawl
            .wings
            .iter()
            .flat_map(|own| own.joints)
            .flatten()
            .collect();
        let mut kept = Kept::new(&rig);
        kept.high = 1.5;
        let mut lowest = [(0.0f32, 0.0f32, 0usize); 2];
        for _ in 0..(5.0 * HZ) as usize {
            let far = kept.high;
            kept.climbs = if far > 0.0 { -1.0 } else { 0.0 };
            kept.high = (far + kept.climbs / HZ).max(0.0);
            let mode = if kept.high < 0.1 {
                FlightMode::Land
            } else {
                FlightMode::Flap
            };
            let settled = kept.driver.flight(&rig).is_some_and(|own| own.settled);
            let mut flight = Flight::new(mode);
            flight.contact = (kept.high > 0.0).then_some(kept.high);
            let driven = kept.frame(Inputs {
                flight: (!settled || kept.high > 0.0).then_some(flight),
                ..Inputs::default()
            });
            let posed = driven.pose.forward(&rig);
            for (joint, at) in posed.positions.iter().enumerate() {
                if wings.contains(&joint) {
                    continue;
                }
                let radius = rig.joints[joint].radius;
                let rests = (rig.joints[joint].position.y - radius).min(0.0);
                let low = at.y + kept.high - radius - rests;
                let which = usize::from(!own.contains(&joint));
                if low < lowest[which].0 {
                    lowest[which] = (low, kept.high, joint);
                }
            }
        }
        let [legs, body] = lowest.map(|(low, high, joint)| (low / crawl.tall, high, joint));
        assert!(legs.0 > -0.07, "{name}'s legs go {legs:?} into the ground");
        assert!(
            body.0 > -0.08,
            "{name}'s body goes {body:?} into the ground"
        );
    }
}

/// How near two lines come to each other.
fn between([a, b]: [Vec3; 2], [c, d]: [Vec3; 2]) -> f32 {
    let mut least = f32::MAX;
    for i in 0..=8 {
        let at = a.lerp(b, i as f32 / 8.0);
        let way = d - c;
        let share = (at - c).dot(way) / way.length_squared().max(1e-9);
        least = least.min(at.distance(c + way * share.clamp(0.0, 1.0)));
    }
    least
}

/// The legs of one side keep out of each other at a walk.
#[test]
fn no_leg_walks_through_the_next() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        // How deep each pair of them is in each other: thick ones touch at the hips.
        let deep = |pose: &Pose| {
            let at = pose.forward(&rig).positions;
            let mut all = vec![];
            for pair in crawl.legs.windows(2) {
                for (one, two) in pair[0].iter().zip(&pair[1]) {
                    for a in one.joints.windows(2).skip(1) {
                        for b in two.joints.windows(2).skip(1) {
                            let thick = rig.joints[a[1]].radius + rig.joints[b[1]].radius;
                            let far = between([at[a[0]], at[a[1]]], [at[b[0]], at[b[1]]]);
                            all.push((thick - far).max(0.0));
                        }
                    }
                }
            }
            all
        };
        let rests = deep(&Pose::rest(&rig));
        let mut kept = Kept::new(&rig);
        kept.rests(0.5);
        for frame in 0..(4.0 * HZ) as usize {
            let driven = kept.frame(Inputs {
                velocity: Vec3::Z * 0.8,
                ..Inputs::default()
            });
            for (own, rest) in deep(&driven.pose).iter().zip(&rests) {
                assert!(
                    own - rest < 0.05 * crawl.tall,
                    "{name}'s legs go {own} m into each other in frame {frame}, and {rest} m at rest"
                );
            }
        }
    }
}

/// Over an edge as high as itself it bows a little, and does not try to stand on what
/// it cannot reach.
#[test]
fn one_at_an_edge_does_not_pitch_down_it() {
    for (name, rig) in rigs() {
        let crawl = rig.crawl.as_ref().expect("it crawls");
        for deep in [1.0, 30.0] {
            let mut driver = Driver::new(DriverConfig::default(), 3);
            let edge = crawl.ends[1];
            let ground = |own: Vec3| {
                Some(Ground {
                    position: own.with_y(if own.z > 0.4 * edge { -deep } else { 0.0 }),
                    normal: Vec3::Y,
                })
            };
            let inputs = Inputs {
                delta: 1.0 / HZ,
                ..Inputs::default()
            };
            let mut pose = Pose::rest(&rig);
            for _ in 0..(2.0 * HZ) as usize {
                pose = driver.drive(&rig, &inputs, ground).expect("a pose").pose;
            }
            let ahead = pose.rotations[crawl.trunk];
            let nose = (ahead * Vec3::Z).y;
            assert!(nose > -0.35, "{name} looks down by {nose} at {deep} m");
            let low = trunk(&rig, &pose) - rig.joints[crawl.trunk].position.y;
            assert!(low > -0.5 * crawl.tall, "{name} sinks {low} m at {deep} m");
        }
    }
}

/// One number that is none, or beyond all sense, leaves a whole body, and a second
/// later nothing is left of it.
#[test]
fn one_bad_number_is_gone_with_its_frame() {
    let none = f32::NAN;
    for (name, rig) in rigs() {
        let flies = !rig.crawl.as_ref().expect("it crawls").wings.is_empty();
        for bad in 0..11 {
            let mut kept = Kept::new(&rig);
            let aloft = bad >= 8;
            let flight = (aloft && flies).then(|| Flight::new(FlightMode::Flap));
            for frame in 0..90 {
                let mut inputs = Inputs {
                    delta: 1.0 / HZ,
                    velocity: Vec3::Z * 0.8,
                    flight,
                    ..Inputs::default()
                };
                let mut deep = 0.0;
                if frame == 30 {
                    match bad {
                        0 => inputs.velocity.x = none,
                        1 => inputs.velocity = Vec3::X * 1e30,
                        2 => inputs.at.y = none,
                        3 => inputs.at.z = f32::INFINITY,
                        4 => inputs.facing = none,
                        5 => inputs.turn = f32::INFINITY,
                        6 => deep = none,
                        7 => deep = f32::NEG_INFINITY,
                        8 => inputs
                            .flight
                            .iter_mut()
                            .for_each(|own| own.phase = Some(none)),
                        9 => inputs
                            .flight
                            .iter_mut()
                            .for_each(|own| own.contact = Some(none)),
                        _ => inputs
                            .flight
                            .iter_mut()
                            .for_each(|own| own.air = Some(Vec3::X * none)),
                    }
                }
                let ground = |own: Vec3| {
                    Some(Ground {
                        position: own.with_y(deep),
                        normal: Vec3::Y,
                    })
                };
                let driven = kept.driver.drive(&rig, &inputs, ground).expect("a pose");
                let whole = driven.pose.rotations.iter().all(|own| own.is_finite())
                    && driven.pose.translation.is_finite();
                assert!(whole, "{name}, bad number {bad}, at frame {frame}");
            }
        }
    }
}
