//! How a person built from a measured figure carries themselves.
//!
//! What `tests/driver.rs` asks of every body - feet that hold, nothing that
//! snaps - it asks of a person as well. These are the claims only a person's
//! own motion makes: a stance on one leg, joints that bend the way a person's
//! do, hands that show their palms, on any build the record can ask for.

use symbios_avatar::anim::driver::{Driver, Inputs, Source, level_ground};
use symbios_avatar::anim::{Heading, Posed, gesture};
use symbios_avatar::{
    Archetype, Avatar, AvatarConfig, AvatarRecord, ClipLibrary, Extra, Limb, Pose, Quat, Rig, Role,
    Stirring, Vec3, Zone,
};

const STEP: f32 = 1.0 / 60.0;

const ARMS: [Limb; 2] = [Limb::ForeLeft, Limb::ForeRight];
const LEGS: [Limb; 2] = [Limb::HindLeft, Limb::HindRight];

/// The rig of a person with some of the record's numbers set.
fn rig_of(set: impl Fn(&mut AvatarRecord)) -> Rig {
    let mut record = AvatarRecord::new("Person", Archetype::default());
    set(&mut record);
    record.sanitize();
    let config = AvatarConfig {
        atlas: 64,
        ..Default::default()
    };
    Avatar::build_with(&record, &config)
        .expect("a person builds")
        .rig
}

/// An ordinary person, and people far from it.
fn builds() -> Vec<(&'static str, Rig)> {
    let limbs = |record: &mut AvatarRecord, long: f32| {
        if let Archetype::Humanoid(plan) = &mut record.archetype {
            plan.limb_length = long;
        }
    };
    vec![
        ("plain", rig_of(|_| {})),
        ("a woman", rig_of(|r| r.composites.femininity = 1.0)),
        ("a man", rig_of(|r| r.composites.femininity = -1.0)),
        (
            "heavy",
            rig_of(|r| {
                r.composites.body_fat = 0.5;
                r.composites.mass = 1.0;
            }),
        ),
        ("long limbs", rig_of(|r| limbs(r, 3.0))),
        ("short limbs", rig_of(|r| limbs(r, -3.0))),
    ]
}

/// Drives `rig` for `seconds`, `travel` saying where the body is at each time,
/// and hands every frame drawn to `see`.
fn drive(
    rig: &Rig,
    seed: u64,
    seconds: f32,
    travel: impl Fn(f32) -> Vec3,
    gesture: Option<&str>,
    swimming: bool,
    mut see: impl FnMut(f32, Vec3, Source, bool, &Pose),
) {
    let mut driver = Driver::seeded(seed);
    let frames = (seconds / STEP) as usize;
    for frame in 0..frames {
        let t = frame as f32 * STEP;
        let (at, before) = (travel(t), travel((t - STEP).max(0.0)));
        // Everybody here faces the same way, whichever way they go.
        let going = Vec3::new(at.x - before.x, 0.0, at.z - before.z);
        let heading = (going != Vec3::ZERO).then(|| Heading::toward(going));
        let driven = driver
            .drive(
                rig,
                &Inputs {
                    delta: STEP,
                    velocity: (at - before) / STEP,
                    at,
                    heading,
                    gesture: gesture.filter(|_| frame == 30),
                    swimming,
                    ..Inputs::default()
                },
                level_ground,
            )
            .expect("an unheld body is posed every frame");
        see(t, at, driven.source, driven.strained, &driven.pose);
    }
}

/// Everything a person is asked to do here: a name, how they travel, a gesture
/// and whether they swim.
type Doing = (&'static str, fn(f32) -> Vec3, Option<&'static str>, bool);
const DOINGS: [Doing; 11] = [
    ("standing", |_| Vec3::ZERO, None, false),
    ("walking", |t| Vec3::Z * 1.35 * t, None, false),
    ("running", |t| Vec3::Z * 3.5 * t, None, false),
    ("backing up", |t| Vec3::Z * -0.9 * t, None, false),
    ("going sideways", |t| Vec3::X * 0.9 * t, None, false),
    ("jumping", jumping, None, false),
    (
        "jumping at a run",
        |t| jumping(t) + Vec3::Z * 3.0 * t,
        None,
        false,
    ),
    ("waving", |_| Vec3::ZERO, Some("Greeting"), false),
    ("refusing", |_| Vec3::ZERO, Some("Reject"), false),
    ("sitting", |_| Vec3::ZERO, Some("Sitting_Idle"), false),
    ("swimming", |t| Vec3::Z * 1.0 * t, None, true),
];

/// A jump at 3 m/s a second in.
fn jumping(t: f32) -> Vec3 {
    let since = (t - 1.0).max(0.0);
    Vec3::Y * (3.0 * since - 0.5 * 9.81 * since * since).max(0.0)
}

/// How far the joint in the middle of a limb is bent, in radians, and how much
/// of the bend is toward `way`, a direction of the upper bone's own.
fn bend(rig: &Rig, posed: &Posed, limb: Limb, way: Vec3) -> (f32, f32) {
    let [root, middle, end] = rig.limb_chain(limb).expect("a limb");
    let upper = (posed.positions[middle] - posed.positions[root]).normalize();
    let lower = (posed.positions[end] - posed.positions[middle]).normalize();
    let aside = lower - upper * lower.dot(upper);
    (
        upper.angle_between(lower),
        aside.normalize_or_zero().dot(posed.rotations[root] * way),
    )
}

#[test]
fn only_a_person_has_a_build() {
    assert!(rig_of(|_| {}).build.is_some());
    for kind in ["wolf", "raven"] {
        let avatar = Avatar::build(&crate::kinds::animal(kind)).expect("builds");
        assert!(
            avatar.rig.build.is_none(),
            "a beast would be moved as a person is"
        );
    }
}

#[test]
fn knees_and_elbows_bend_the_way_they_do() {
    // A knee folds back and an elbow forward, neither past what a joint does,
    // and no leg that bears the body is asked further than it reaches.
    for (build, rig) in builds() {
        for (doing, travel, asked, swimming) in DOINGS {
            drive(
                &rig,
                9,
                3.0,
                travel,
                asked,
                swimming,
                |t, _, _, strained, pose| {
                    let posed = pose.forward(&rig);
                    assert!(!strained, "{build}, {doing}, at {t:.2} s: a leg strained");
                    for leg in LEGS {
                        let (angle, back) = bend(&rig, &posed, leg, Vec3::NEG_Z);
                        assert!(
                            angle < 0.12 || back > 0.7,
                            "{build}, {doing}, at {t:.2} s: a knee bent {angle:.2} the wrong way \
                         ({back:.2})"
                        );
                        assert!(
                            angle < 2.45,
                            "{build}, {doing}, at {t:.2} s: a knee folded {angle:.2}"
                        );
                    }
                    for arm in ARMS {
                        let (angle, _) = bend(&rig, &posed, arm, Vec3::Z);
                        assert!(
                            angle < 2.55,
                            "{build}, {doing}, at {t:.2} s: an elbow folded {angle:.2}"
                        );
                    }
                },
            );
        }
    }
}

#[test]
fn nothing_a_person_does_begins_or_ends_with_a_snap() {
    // Read in the body's own frame, as the furthest any joint goes in a frame
    // over how tall the body is. The quickest honest things are the fingertips
    // when a run is stopped in a third of a second, at .10, and when short arms
    // go up into a jump at a run, at .11. Breaking into a run without a blend
    // was .36, and a foot let go of from far behind sprang the hips up by .05.
    for (build, rig) in builds() {
        let tall = rig.extent();
        for (doing, travel, asked, swimming) in DOINGS {
            let mut last: Option<Vec<Vec3>> = None;
            let mut worst = (0.0f32, 0.0f32, 0usize);
            // Set off a second in, at speed a third of a second later, and
            // stopped as quickly at the third.
            let held = |t: f32| {
                const TAKEN: f32 = 0.33;
                let from = |since: f32| {
                    let gone = since.clamp(0.0, TAKEN);
                    gone * gone / (2.0 * TAKEN) + (since - TAKEN).max(0.0)
                };
                travel(from(t - 1.0) - from(t - 3.0))
            };
            let path = |t: f32| {
                if doing.starts_with("jumping") {
                    travel(t)
                } else {
                    held(t)
                }
            };
            drive(&rig, 9, 4.0, path, asked, swimming, |t, _, _, _, pose| {
                let at = pose.forward(&rig).positions;
                // The jump at a run is run at from the first frame, out of nothing.
                if let Some(last) = last.as_ref().filter(|_| t > 0.5) {
                    for (joint, (now, was)) in at.iter().zip(last).enumerate() {
                        let went = now.distance(*was) / tall;
                        if went > worst.0 {
                            worst = (went, t, joint);
                        }
                    }
                }
                last = Some(at);
            });
            assert!(
                worst.0 < 0.12,
                "{build}, {doing}: joint {} went {:.3} of the body's height in the frame at {:.2} s",
                worst.2,
                worst.0,
                worst.1
            );
        }
    }
}

/// Somebody who stops dead brings the foot left behind in, and the leg that lets
/// go of the ground is as good as straight: a little of its length is a lot of its
/// knee. It went 55 mm in the one frame, and its neighbours 9 (#593).
#[test]
fn a_foot_left_behind_by_a_stop_is_let_go_without_a_jerk() {
    const HZ: f32 = 144.0;
    for (build, rig) in builds() {
        for (speed, late) in [1.3f32, 3.0, 6.0]
            .into_iter()
            .flat_map(|speed| (0..6).map(move |late| (speed, late)))
        {
            let stop = 1.0 + late as f32 * 0.09;
            let mut driver = Driver::seeded(3);
            let mut at = Vec3::ZERO;
            let mut last: Option<Vec<Vec3>> = None;
            // How far the joint that goes furthest goes in each frame since.
            let mut went: Vec<f32> = Vec::new();
            for frame in 0..((stop + 1.0) * HZ) as usize {
                let since = frame as f32 / HZ - stop;
                let velocity = Vec3::Z * if since < 0.0 { speed } else { 0.0 };
                at += velocity / HZ;
                let inputs = Inputs {
                    delta: 1.0 / HZ,
                    velocity,
                    at,
                    ..Inputs::default()
                };
                let driven = driver
                    .drive(&rig, &inputs, level_ground)
                    .expect("a body that stops is posed");
                let now = driven.pose.forward(&rig).positions;
                // Past the stop's own two frames.
                if let Some(last) = last.as_ref().filter(|_| since > 0.03) {
                    let each = now.iter().zip(last).map(|(now, was)| now.distance(*was));
                    went.push(each.fold(0.0, f32::max));
                }
                last = Some(now);
            }
            for around in went.windows(9) {
                let beside = (0..9)
                    .filter(|&frame| frame != 4)
                    .map(|frame| around[frame])
                    .fold(0.0, f32::max);
                assert!(
                    around[4] < beside + 0.020,
                    "{build}, stopped from {speed} m/s after {stop:.2} s: {:.0} mm in a frame beside {:.0}",
                    around[4] * 1000.0,
                    beside * 1000.0
                );
            }
        }
    }
}

#[test]
fn a_standing_person_puts_their_weight_on_one_leg_and_changes_it() {
    for (build, rig) in builds() {
        let hip =
            |posed: &Posed, leg: Limb| posed.positions[rig.limb_chain(leg).expect("a leg")[0]];
        let (mut left, mut right) = (0, 0);
        drive(
            &rig,
            4,
            60.0,
            |_| Vec3::ZERO,
            None,
            false,
            |_, _, source, _, pose| {
                assert_eq!(source, Source::Idle);
                let posed = pose.forward(&rig);
                let [l, r] = LEGS.map(|leg| hip(&posed, leg));
                // The hip stood on is the higher one.
                let list = (l.y - r.y).atan2((l.x - r.x).abs());
                left += usize::from(list > 0.02);
                right += usize::from(list < -0.02);
                // Both feet on the floor, but for the one being moved.
                let low = LEGS
                    .map(|leg| posed.positions[rig.in_zone(Zone::Extremity(leg))[0]].y)
                    .into_iter()
                    .fold(f32::MAX, f32::min);
                let rest = rig.joints[rig.in_zone(Zone::Extremity(Limb::HindLeft))[0]]
                    .position
                    .y;
                assert!(
                    (low - rest).abs() < 0.004,
                    "{build}: the foot stood on is {low} up"
                );
            },
        );
        assert!(
            left > 300,
            "{build}: stood on the left leg for {left} frames of 3600"
        );
        assert!(
            right > 300,
            "{build}: stood on the right leg for {right} frames of 3600"
        );
        assert!(
            left + right > 2600,
            "{build}: stood on both legs, like a post"
        );
    }
}

/// The palm of `limb`'s hand, the way its fingers point, and how far the
/// furthest finger bends back behind it, in radians.
fn hand(rig: &Rig, posed: &Posed, limb: Limb) -> (Vec3, Vec3, f32) {
    let wrist = rig.limb_chain(limb).expect("an arm")[2];
    let joints = rig.in_zone(Zone::Extremity(limb));
    // Each finger from its knuckle out, the index first and the thumb last.
    let knuckle = |digit: usize| rig.joints[joints[1 + digit * 4]].position;
    let along = (knuckle(1) - rig.joints[wrist].position).normalize();
    let side = if limb == Limb::ForeLeft { 1.0 } else { -1.0 };
    let palm = along.cross(knuckle(0) - knuckle(3)).normalize() * side;
    let (palm, along) = (
        posed.rotations[wrist] * palm,
        posed.rotations[wrist] * along,
    );
    let mut back = 0.0f32;
    for digit in 0..4 {
        let bones = &joints[1 + digit * 4..][..4];
        // Each bone against the one before it, the first against the hand.
        let mut before = along;
        for bone in bones.windows(2) {
            let run = (posed.positions[bone[1]] - posed.positions[bone[0]]).normalize();
            let closed = before.cross(run).dot(along.cross(palm).normalize());
            back = back.max((-closed).atan2(before.dot(run)));
            before = run;
        }
    }
    (palm, along, back)
}

#[test]
fn a_wave_and_a_refusal_show_the_palm_with_the_fingers_up() {
    // The clips were written for a hand held palm down at rest. A person's
    // rests with the thumb leading, and shown as such a hand it came out half a
    // right angle round.
    for (build, rig) in builds() {
        for (name, arms) in [("Greeting", &ARMS[1..]), ("Reject", &ARMS[..])] {
            let clip = gesture::by_name(name).expect("in the roster");
            let pose = clip.pose(&rig, 0.5);
            let posed = pose.forward(&rig);
            for &arm in arms {
                let (palm, fingers, _) = hand(&rig, &posed, arm);
                assert!(palm.z > 0.85, "{build}, {name}: the palm faces {palm}");
                assert!(
                    fingers.y > 0.75,
                    "{build}, {name}: the fingers point {fingers}"
                );
            }
        }
    }
}

#[test]
fn no_clip_bends_a_finger_back_or_breaks_a_wrist() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/clips.bin"))
        .expect("assets/clips.bin is checked in");
    let baked = ClipLibrary::read(&bytes).expect("the artifact parses");
    let rig = rig_of(|_| {});
    let check = |name: &str, pose: &Pose| {
        let posed = pose.forward(&rig);
        for arm in ARMS {
            let [_, elbow, wrist] = rig.limb_chain(arm).expect("an arm");
            let (_, fingers, back) = hand(&rig, &posed, arm);
            assert!(back < 0.35, "{name}: a finger bent {back:.2} back");
            let fore = (posed.positions[wrist] - posed.positions[elbow]).normalize();
            let bent = fore.angle_between(fingers);
            assert!(bent < 1.25, "{name}: a wrist bent {bent:.2}");
        }
    };
    for name in gesture::ROSTER {
        let clip = gesture::by_name(name).expect("in the roster");
        for at in 0..=20 {
            check(name, &clip.pose(&rig, at as f32 / 20.0));
        }
    }
    for clip in &baked.clips {
        for at in 0..=20 {
            check(
                &clip.name,
                &clip.pose(&rig, clip.duration() * at as f32 / 20.0),
            );
        }
    }
}

/// The rig of a person who wears one extra.
fn wearing(kind: &str, style: &str) -> Rig {
    rig_of(|record| record.extras = vec![Extra::new(kind, style)])
}

#[test]
fn wings_beat_in_the_air_and_rest_on_the_ground() {
    // #573. How far a wing's root is turned from how it was built, at its most.
    for style in ["angel", "dragon", "butterfly", "fairy"] {
        let rig = wearing("wings", style);
        let mut roots: Vec<usize> = rig.moving.iter().map(|moving| moving.joint).collect();
        roots.retain(|&joint| {
            rig.moving
                .iter()
                .any(|one| one.joint == joint && one.beat.is_some())
        });
        assert!(!roots.is_empty(), "{style}: nothing beats");
        let (mut standing, mut flying) = (0.0f32, 0.0f32);
        drive(
            &rig,
            3,
            3.5,
            jumping,
            None,
            false,
            |_, at, source, _, pose| {
                let most = roots
                    .iter()
                    .map(|&joint| pose.rotations[joint].angle_between(Quat::IDENTITY))
                    .fold(0.0, f32::max);
                if at.y > 0.0 {
                    flying = flying.max(most);
                } else if source == Source::Idle {
                    standing = standing.max(most);
                }
            },
        );
        assert!(
            flying > 0.25 && flying > 1.8 * standing,
            "{style}: {flying} in the air, {standing} standing"
        );
    }
}

#[test]
fn a_worn_tail_streams_behind_a_runner_and_comes_home() {
    // #573. How far the tail's tip is from where its own sway alone has it.
    let rig = wearing("tail", "dragon");
    let tip = rig.moving.last().expect("a tail sways").joint;
    assert_eq!(rig.joints[tip].role, Role::Spring);
    let mut stirring = Stirring::default();
    let (mut running, mut still) = (0.0f32, 0.0f32);
    let run = |t: f32| Vec3::Z * 3.4 * t.min(2.0);
    drive(&rig, 3, 5.0, run, None, false, |t, _, _, _, pose| {
        stirring.advance(STEP, false);
        let mut own = pose.clone();
        rig.stir(&mut own, &stirring);
        let away = own.forward(&rig).positions[tip].distance(pose.forward(&rig).positions[tip]);
        if (1.0..1.9).contains(&t) {
            running = running.max(away);
        } else if t > 4.0 {
            still = still.max(away);
        }
    });
    assert!(
        running > 0.03,
        "a runner's tail hangs as a statue's: {running}"
    );
    assert!(still < 0.012, "a tail never comes home: {still}");
}

#[test]
fn a_chain_somebody_hung_on_a_person_is_left_to_them() {
    // The driver steps what the engine grew; a host's own hem is the host's.
    let mut rig = wearing("tail", "dragon");
    let head = (0..rig.len())
        .find(|&joint| rig.joints[joint].zone == Zone::Head)
        .expect("a head");
    let hung = rig
        .attach(
            head,
            rig.joints[head].position + Vec3::Y * 0.1,
            Role::Spring,
        )
        .expect("a joint to hang from");
    drive(&rig, 3, 2.0, jumping, None, false, |_, _, _, _, pose| {
        assert_eq!(pose.rotations[hung], Quat::IDENTITY);
    });
}

#[test]
fn a_rotation_stays_one_however_long_somebody_walks() {
    // A turn composed every frame from what the last frame left would lose its
    // length a little each time, and a head would shrink over an evening.
    let rig = rig_of(|_| {});
    let mut worst = [0.0f32; 2];
    drive(
        &rig,
        7,
        120.0,
        |t| Vec3::Z * 1.3 * t,
        None,
        false,
        |t, _, _, _, pose| {
            let off = pose
                .rotations
                .iter()
                .map(|turn| (turn.length_squared() - 1.0).abs())
                .fold(0.0, f32::max);
            let half = usize::from(t > 60.0);
            worst[half] = worst[half].max(off);
        },
    );
    println!("ZZ {worst:?}");
    assert!(worst[0].max(worst[1]) < 2e-5, "{worst:?}");
}
