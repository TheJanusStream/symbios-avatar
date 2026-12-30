//! The animals as they are drawn ([`symbios_avatar::animal`]): every species
//! walks, runs and rests on the ground it stands on, a further head does what
//! the first one does, and a whole animal crosses to a worker and back.
//!
//! The readings are off the drawn skin, posed through its own weights, and off
//! the bodies a record can ask for: each species as it is, and the ends of the
//! sliders a leg or a belly is at its longest under.

use symbios_avatar::anim::driver::{Driver, Inputs, level_ground};
use symbios_avatar::anim::winged::flight::{Flight, FlightMode};
use symbios_avatar::anim::{Ground, Pattern, Pose, Swim, emote, gesture};
use symbios_avatar::animal::{Traits, species};
use symbios_avatar::plan::Zone;
use symbios_avatar::rig::Role;
use symbios_avatar::{Archetype, Avatar, AvatarRecord, Quat, Rig, Speed, Vec3, Wings};

use crate::driver::midstance_slide;

/// One frame at sixty a second, in seconds.
const STEP: f32 = 1.0 / 60.0;

/// How far a moving animal's skin may reach below the ground, against its
/// height at the withers.
const SINK: f32 = 0.022;

/// How far off the ground the lowest of a walking animal may be.
const FLOAT: f32 = 0.012;

/// How much more of an animal's inside may be seen, in thousandths of all that is
/// seen of it, than with one head and one tail. Left open, a wolf showed 25.
const OPEN: f32 = 6.0;

/// A built animal and what it is.
struct Beast {
    what: String,
    avatar: Avatar,
    /// Its height at the withers, in metres.
    tall: f32,
}

/// An animal of `species` with its sliders at `traits`.
fn record(name: &str, traits: Traits) -> AvatarRecord {
    let kind = species::named(name).expect("a species");
    let mut params = symbios_avatar::AnimalParams::of(kind);
    params.traits = traits;
    let mut record = AvatarRecord::new("Beast", Archetype::Animal(params));
    record.sanitize();
    record
}

fn built(name: &str, what: &str, traits: Traits) -> Beast {
    let record = record(name, traits);
    let Archetype::Animal(params) = &record.archetype else {
        unreachable!("every record here is an animal")
    };
    let tall = params.animal().tall;
    Beast {
        what: format!("{name}{what}"),
        avatar: Avatar::build_for_shape(&record).expect("an animal builds"),
        tall,
    }
}

/// Every species on four legs as it is, and the first of them at the ends of what
/// its legs and its trunk can be.
fn beasts() -> Vec<Beast> {
    let ends = [
        (" long on the leg", 0.0, 1.0, 1.0, -1.0),
        (" short on the leg", 0.0, -1.0, -1.0, 1.0),
        (" as a cub", 1.0, 0.0, 0.0, 0.0),
        (" long and low", 0.0, -1.0, 1.0, 0.0),
    ];
    let first = species::ALL[0].name;
    std::thread::scope(|scope| {
        let mut waiting = Vec::new();
        for kind in species::beasts().chain(species::scaled()) {
            waiting.push(scope.spawn(|| built(kind.name, "", Traits::default())));
        }
        for (what, young, legs, long, heft) in ends {
            waiting.push(scope.spawn(move || {
                let traits = Traits {
                    young,
                    legs,
                    long,
                    heft,
                    ..Traits::default()
                };
                built(first, what, traits)
            }));
        }
        waiting
            .into_iter()
            .map(|beast| beast.join().expect("it builds"))
            .collect()
    })
}

/// The lowest of `beast`'s drawn skin in `pose`, against its height, and the
/// joint that holds it most.
fn lowest(beast: &Beast, pose: &Pose) -> (f32, usize) {
    let (rig, weights) = (&beast.avatar.rig, &beast.avatar.parts.weights);
    let drawn = pose
        .forward(rig)
        .deform(rig, &beast.avatar.parts.body.positions, weights);
    drawn
        .iter()
        .zip(&weights.vertices)
        .map(|(at, held)| (at.y / beast.tall, usize::from(held[0].joint)))
        .fold((f32::MAX, 0), |low, at| if at.0 < low.0 { at } else { low })
}

/// The paces an animal moves at, by the name of its gait.
fn paces(rig: &Rig) -> [(&'static str, f32); 4] {
    [
        ("walking", 0.3),
        ("trotting", 1.4),
        ("cantering", 3.2),
        ("galloping", 7.0),
    ]
    .map(|(name, froude)| (name, Speed::from_froude(froude).metres_per_second(rig)))
}

#[test]
fn every_animal_moves_on_the_ground_and_not_in_it() {
    let mut wrong = Vec::new();
    for beast in beasts() {
        let rig = &beast.avatar.rig;
        for (name, pace) in paces(rig) {
            let mut driver = Driver::seeded(7);
            let mut at = Vec3::ZERO;
            let (mut low, mut high) = ((f32::MAX, 0), f32::MIN);
            for frame in 0..240 {
                let velocity = Vec3::Z * pace;
                at += velocity * STEP;
                let driven = driver
                    .drive(
                        rig,
                        &Inputs {
                            delta: STEP,
                            velocity,
                            at,
                            ..Inputs::default()
                        },
                        level_ground,
                    )
                    .expect("an unheld body is posed every frame");
                if frame >= 120 && frame % 3 == 0 {
                    let off = lowest(&beast, &driven.pose);
                    low = if off.0 < low.0 { off } else { low };
                    high = high.max(off.0);
                }
            }
            println!(
                "{} {name} at {pace:.2} m/s: lowest skin {low:?} to {high:.4} of its height",
                beast.what
            );
            if low.0 <= -SINK {
                wrong.push(format!("{} sinks {name}: {low:?}", beast.what));
            }
            // Only a walk always has a foot down, and a hare hops at that pace too.
            let walks = Speed::new(rig, pace).pattern() == Some(Pattern::Walk);
            if walks && high >= FLOAT {
                wrong.push(format!("{} floats {name}: {high}", beast.what));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How much lower than it stands an animal may carry its trunk on average at a
/// walk and at anything faster, against its height at the withers.
const LOW: [f32; 2] = [0.03, 0.06];

/// Where `joints` of a moving `beast` are over two seconds and more of a pace, a
/// frame at a time, after it has settled into it.
fn heights(beast: &Beast, pace: f32, joints: [usize; 3]) -> Vec<[f32; 3]> {
    let rig = &beast.avatar.rig;
    let mut driver = Driver::seeded(7);
    let mut at = Vec3::ZERO;
    let mut seen = Vec::new();
    for frame in 0..360 {
        let velocity = Vec3::Z * pace;
        at += velocity * STEP;
        let inputs = Inputs {
            delta: STEP,
            velocity,
            at,
            ..Inputs::default()
        };
        let driven = driver
            .drive(rig, &inputs, level_ground)
            .expect("an unheld body is posed every frame");
        if frame >= 180 {
            let posed = driven.pose.forward(rig).positions;
            seen.push(joints.map(|joint| posed[joint].y / beast.tall));
        }
    }
    seen
}

/// The hips, the joint between the shoulder blades and the head of an animal.
fn along_the_back(rig: &Rig) -> [usize; 3] {
    let neck = rig.in_zone(Zone::Neck)[0];
    let withers = rig.joints[neck].parent.expect("a neck hangs from a trunk");
    [0, withers, rig.in_zone(Zone::Head)[0]]
}

#[test]
fn every_animal_carries_its_trunk_at_its_height() {
    // A wolf went a seventh of its height under the height it stood at, its
    // elbows and hocks bent as if it crept, for legs reckoned shorter than they
    // are. Asked at every pace an animal goes and not at one in each gait.
    let mut wrong = Vec::new();
    for beast in beasts() {
        let rig = &beast.avatar.rig;
        let joints = along_the_back(rig);
        let stands = joints.map(|joint| rig.joints[joint].position.y / beast.tall);
        for pace in [0.4, 0.8, 1.5, 2.5, 4.0, 6.0, 8.0] {
            let walks = Speed::new(rig, pace).pattern() == Some(Pattern::Walk);
            let seen = heights(&beast, pace, joints);
            #[expect(clippy::cast_precision_loss, reason = "a few hundred frames")]
            let count = seen.len() as f32;
            let low = seen
                .iter()
                .map(|at| 0.5 * (at[0] - stands[0] + at[1] - stands[1]))
                .sum::<f32>()
                / count;
            println!("{} at {pace} m/s: {low:.3}", beast.what);
            if low.abs() > LOW[usize::from(!walks)] {
                wrong.push(format!("{} at {pace} m/s goes {low:.3} off", beast.what));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **An animal that walks off a hill onto a floor comes down evenly.** Down a
/// 20 degree hill and onto the level at its foot, at 144 frames a second, from
/// four starts, so another foot is the one that lands at the edge each time: in
/// no frame do its hips go down by more than [`DROP`] of its height. The stride
/// is planned for half the hill there, and what a landing hind foot asked past
/// that was once asked whole in the frame it came down: a horse's hips dropped
/// 27 to 41 mm in it at a walk and up to 92 at a trot, and a rider with them.
#[test]
fn an_animal_comes_off_a_hill_without_a_drop() {
    /// Against its height at the withers. A horse goes 13 mm of 1.6 m.
    const DROP: f32 = 0.013;
    const HZ: f32 = 144.0;
    let grade = 20.0f32.to_radians().tan();
    let hill = move |z: f32| if z < 0.0 { -grade * z } else { 0.0 };
    let mut wrong = Vec::new();
    for name in ["horse", "wolf", "house cat", "red deer"] {
        let beast = built(name, "", Traits::default());
        let rig = &beast.avatar.rig;
        let foot = beast.tall * 0.35;
        let [walk, trot, ..] = paces(rig);
        for ((pace, speed), start) in [walk, trot]
            .into_iter()
            .flat_map(|pace| (0..4).map(move |start| (pace, start)))
        {
            let mut z = -beast.tall * (1.6 + 0.05 * start as f32);
            let (first, mut before) = (z, 0.0f32);
            let mut driver = Driver::seeded(7);
            while z < foot {
                z += speed / HZ;
                // The hill under the middle of the body, as its host carries it.
                let y = hill(z).max(grade * (foot - z) * 0.5);
                let ground = move |at: Vec3| {
                    let (behind, ahead) = (hill(at.z + z - 0.12), hill(at.z + z + 0.12));
                    Some(Ground {
                        position: Vec3::new(at.x, (behind + ahead) * 0.5 - y, at.z),
                        normal: Vec3::new(0.0, 0.24, behind - ahead).normalize(),
                    })
                };
                let inputs = Inputs {
                    delta: 1.0 / HZ,
                    velocity: Vec3::Z * speed,
                    at: Vec3::new(0.0, y, z),
                    ..Inputs::default()
                };
                let driven = driver.drive(rig, &inputs, ground).expect("posed");
                let hips = driven.pose.forward(rig).positions[0].y + y;
                let down = before - hips;
                if z > first + speed * 0.4 && down > beast.tall * DROP {
                    wrong.push(format!(
                        "{name} {pace} from {first:.2}: down {:.1} mm in a frame at {z:.2}",
                        down * 1000.0
                    ));
                }
                before = hips;
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn each_family_goes_its_own_way() {
    let of = |name: &str| {
        let beast = built(name, "", Traits::default());
        let joints = along_the_back(&beast.avatar.rig);
        // How far each of the three rises and falls in a walk and in a trot.
        [0.25, 1.3].map(|froude| {
            let pace = Speed::from_froude(froude).metres_per_second(&beast.avatar.rig);
            let seen = heights(&beast, pace, joints);
            [0, 1, 2].map(|which| {
                let (low, high) = seen
                    .iter()
                    .map(|at| at[which])
                    .fold((f32::MAX, f32::MIN), |(low, high), at| {
                        (low.min(at), high.max(at))
                    });
                high - low
            })
        })
    };
    let [wolf, cat, horse] = ["wolf", "house cat", "horse"].map(of);
    println!("wolf {wolf:?}\ncat {cat:?}\nhorse {horse:?}");
    assert!(
        horse[0][2] > 3.0 * horse[1][2],
        "a horse nods in its walk and not in its trot"
    );
    assert!(
        horse[1][1] > 1.2 * wolf[1][1] && wolf[1][1] > 1.5 * cat[1][1],
        "a horse springs in its trot, and a cat goes smoothly"
    );
    assert!(
        cat[1][2] < 0.5 * cat[1][1],
        "a cat's head goes along at one height over its shoulders"
    );
}

#[test]
fn every_animal_keeps_its_feet_still_while_they_bear_it() {
    for beast in beasts() {
        let rig = &beast.avatar.rig;
        for (name, pace) in paces(rig) {
            let slid = midstance_slide(rig, pace, 0.0, 0.0, None);
            println!("{} {name}: {:.1} mm", beast.what, slid * 1000.0);
            assert!(
                slid < 0.006,
                "{} {name}, a foot moved {:.1} mm while it bore the body",
                beast.what,
                slid * 1000.0
            );
        }
    }
}

#[test]
fn every_gesture_of_an_animal_stays_above_the_ground() {
    let mut wrong = Vec::new();
    for beast in beasts() {
        let rig = &beast.avatar.rig;
        assert_eq!(gesture::roster(rig), emote::ROSTER, "{}", beast.what);
        for name in emote::ROSTER {
            let clip = gesture::for_body(rig, name).expect("its own roster");
            let steps = 24;
            let low = (0..=steps)
                .map(|step| {
                    let mut pose = Pose::rest(rig);
                    clip.apply(rig, &mut pose, step as f32 / steps as f32);
                    let low = lowest(&beast, &pose);
                    assert!(low.0.is_finite(), "{} {name}", beast.what);
                    low
                })
                .fold((f32::MAX, 0), |low, at| if at.0 < low.0 { at } else { low });
            println!("{} {name}: {low:?} of its height", beast.what);
            if low.0 <= -SINK {
                wrong.push(format!("{} sinks in its {name}: {low:?}", beast.what));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How far the chin of `beast` is under the top of its back in `pose`, against its
/// height, read off the joints of both: what hangs from a head may be in the water,
/// a trunk, a beard and a dewlap.
fn chin_under(beast: &Beast, pose: &Pose) -> f32 {
    let rig = &beast.avatar.rig;
    let posed = pose.forward(rig);
    let (mut chin, mut back) = (f32::MAX, f32::MIN);
    for (joint, it) in rig.joints.iter().enumerate() {
        if it.marker || it.role != Role::Deform {
            continue;
        }
        let (at, half) = (posed.positions[joint].y, it.radius * it.scale.y);
        match it.zone {
            Zone::Head => chin = chin.min(at - half),
            Zone::Neck | Zone::Tail => {}
            zone if zone.is_core() => back = back.max(at + half),
            _ => {}
        }
    }
    (back - chin) / beast.tall
}

/// A game lets a swimming animal float with its back awash and lifts it a little
/// where its chin is under water; a rhinoceros, whose head hangs, had to be lifted
/// out of the water for that (#584).
#[test]
fn every_animal_swims_with_its_chin_up() {
    /// What a chin may be under the back, against the height.
    const DEEP: f32 = 0.45;
    let mut wrong = Vec::new();
    for beast in beasts() {
        let rig = &beast.avatar.rig;
        for pace in [0.0, 1.0] {
            let deep = (0..12)
                .map(|step| {
                    let mut pose = Pose::rest(rig);
                    Swim::at(step as f32 / 12.0)
                        .toward(pace)
                        .drive(rig, &mut pose);
                    chin_under(&beast, &pose)
                })
                .fold(f32::MIN, f32::max);
            println!("{} at {pace} m/s: {deep:.3} of its height", beast.what);
            if deep > DEEP {
                wrong.push(format!("{} at {pace} m/s: {deep:.3}", beast.what));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// One that holds its head high as it is swims as it did.
#[test]
fn a_swim_leaves_a_head_that_is_high_enough() {
    for name in ["wolf", "house cat", "horse", "red deer"] {
        let beast = built(name, "", Traits::default());
        let rig = &beast.avatar.rig;
        let neck = rig.in_zone(Zone::Neck)[0];
        let mut pose = Pose::rest(rig);
        Swim::at(0.25).toward(1.0).drive(rig, &mut pose);
        // The neck only takes back what the trunk pitches: a tenth of a radian.
        let (_, turned) = pose.rotations[neck].to_axis_angle();
        assert!(turned.abs() < 0.12, "{name}'s neck turned {turned}");
    }
}

/// Every bird on its two legs, and a bat and a glider on their four: at a walk, at
/// a run or a hop, and through all it does where it stands. A beast's paw is let in
/// by [`SINK`]; a bird that pushes off at a run digs in the points of its claws.
#[test]
fn everything_with_wings_goes_on_the_ground_and_not_in_it() {
    /// Both against its height.
    const CLAWS: f32 = 0.040;
    /// One that roosts settles onto the feathers of its belly.
    const BELLY: f32 = 0.026;
    /// How far a bird's hips come down at a run, against how high they stand: a
    /// heron's, its shanks held upright, sank it to its belly at every footfall. The
    /// most now is a penguin's, 0.27: it has next to no leg.
    const SINKS: f32 = 0.3;
    let mut wrong = Vec::new();
    for kind in species::birds().chain(species::webbed()) {
        let beast = built(kind.name, "", Traits::default());
        let rig = &beast.avatar.rig;
        for froude in [0.05, 0.3, 1.0] {
            let pace = Speed::from_froude(froude).metres_per_second(rig);
            let mut driver = Driver::seeded(7);
            let mut at = Vec3::ZERO;
            let mut low = (f32::MAX, 0);
            let hip = rig.in_zone(Zone::Pelvis)[0];
            let stands = rig.joints[hip].position.y;
            let mut hips = f32::MAX;
            for frame in 0..240 {
                let velocity = Vec3::Z * pace;
                at += velocity * STEP;
                let inputs = Inputs {
                    delta: STEP,
                    velocity,
                    at,
                    ..Inputs::default()
                };
                let driven = driver
                    .drive(rig, &inputs, level_ground)
                    .expect("an unheld body is posed every frame");
                if frame >= 120 && frame % 3 == 0 {
                    let off = lowest(&beast, &driven.pose);
                    low = if off.0 < low.0 { off } else { low };
                    hips = hips.min(driven.pose.forward(rig).positions[hip].y / stands);
                }
            }
            println!(
                "{} at {pace:.2} m/s: {low:?} of its height, its hips at {hips:.2} of theirs",
                beast.what
            );
            if kind.family.is_bird() && hips < 1.0 - SINKS {
                wrong.push(format!(
                    "{} at {pace:.2} m/s: its hips at {hips:.2}",
                    beast.what
                ));
            }
            if low.0 <= -if froude < 0.2 { SINK } else { CLAWS } {
                wrong.push(format!("{} sinks at {pace:.2} m/s: {low:?}", beast.what));
            }
        }
        for name in gesture::roster(rig) {
            let clip = gesture::for_body(rig, name).expect("its own roster");
            let steps = 24;
            for step in 0..=steps {
                let mut pose = Pose::rest(rig);
                clip.apply(rig, &mut pose, step as f32 / steps as f32);
                let low = lowest(&beast, &pose);
                if low.0 <= -if *name == "Roost" { BELLY } else { SINK } {
                    wrong.push(format!("{} sinks in its {name}: {low:?}", beast.what));
                    break;
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How fast it beats is a matter of how long its trunk is, and a program asks that
/// of the skeleton, before there is a body: what grows on one changes neither. An
/// eagle's hackles were once taken for its withers, and it beat a quarter too slow.
#[test]
fn everything_that_flies_beats_as_its_bare_bones_do() {
    let beat = |rig: &Rig| {
        let mut driver = Driver::seeded(7);
        for _ in 0..90 {
            let inputs = Inputs {
                delta: STEP,
                velocity: Vec3::Z * 3.0,
                flight: Some(Flight::new(FlightMode::Flap)),
                ..Inputs::default()
            };
            driver.drive(rig, &inputs, |_| None);
        }
        driver.flight(rig).expect("it flies").rate
    };
    for kind in species::ALL.iter().filter(|own| own.family.flies()) {
        let record = record(kind.name, Traits::default());
        let built = Avatar::build_for_shape(&record).expect("it builds").rig;
        let mut bare = Rig::from_skeleton(&record.skeleton()).expect("it rigs");
        let trunk = |rig: &Rig| rig.trunk().collect::<Vec<usize>>();
        assert_eq!(trunk(&built), trunk(&bare), "{}", kind.name);
        bare.wings = Some(Wings {
            kinship: built.wings.as_ref().and_then(|own| own.kinship),
            ..Wings::default()
        });
        let (built, bare) = (beat(&built), beat(&bare));
        println!("{}: {built:.3} a second, its bones {bare:.3}", kind.name);
        assert!(
            (built / bare - 1.0).abs() < 0.01,
            "{} beats {built} times a second, its bones {bare}",
            kind.name
        );
    }
}

/// The record of an animal with `heads` and `tails`.
fn many(name: &str, heads: u8, tails: u8) -> AvatarRecord {
    let kind = species::named(name).expect("a species");
    let mut params = symbios_avatar::AnimalParams::of(kind);
    (params.heads, params.tails) = (heads, tails);
    AvatarRecord::new("Beast", Archetype::Animal(params))
}

/// How much of what is seen of a body is the inside of its skin, in thousandths:
/// the worst of the ways round it, from above, from below and from its level.
fn seen_from_within(avatar: &Avatar) -> f32 {
    const ACROSS: usize = 150;
    let drawn = avatar.drawn(0.0);
    let points = || drawn.iter().flat_map(|own| &own.mesh.positions);
    let (low, high) = points().fold((Vec3::MAX, Vec3::MIN), |(low, high), &at| {
        (low.min(at), high.max(at))
    });
    let (middle, reach) = ((low + high) * 0.5, (high - low).length() * 0.5);
    let scale = ACROSS as f32 / (2.0 * reach);
    let mut worst = 0.0f32;
    for way in 0..18 {
        let turned = Quat::from_rotation_y((way / 3) as f32 * std::f32::consts::FRAC_PI_3 + 0.2)
            * Quat::from_rotation_x((way % 3) as f32 * 0.95 - 0.95);
        // Off what is nearest: how near it is, and whether it is seen from behind.
        let mut nearest = vec![(f32::MIN, false); ACROSS * ACROSS];
        for own in &drawn {
            let skin = own.kind == symbios_avatar::MeshKind::Skin;
            let seen: Vec<Vec3> = own
                .mesh
                .positions
                .iter()
                .map(|&at| {
                    (turned.inverse() * (at - middle)) * scale + Vec3::splat(ACROSS as f32 * 0.5)
                })
                .collect();
            for triangle in own.mesh.triangulated() {
                let [a, b, c] = triangle.map(|corner| seen[corner as usize]);
                let (ab, ac) = ((b - a).truncate(), (c - a).truncate());
                let twice = ab.perp_dot(ac);
                if twice.abs() < 1e-9 {
                    continue;
                }
                let from = a.min(b).min(c).max(Vec3::ZERO).ceil();
                let to = a.max(b).max(c).min(Vec3::splat(ACROSS as f32 - 1.0));
                let mut y = from.y;
                while y <= to.y {
                    let mut x = from.x;
                    while x <= to.x {
                        let ap = Vec3::new(x, y, 0.0).truncate() - a.truncate();
                        let (v, w) = (ap.perp_dot(ac) / twice, ab.perp_dot(ap) / twice);
                        if v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
                            let near = a.z + (b.z - a.z) * v + (c.z - a.z) * w;
                            let cell = &mut nearest[y as usize * ACROSS + x as usize];
                            if near > cell.0 {
                                *cell = (near, skin && twice < 0.0);
                            }
                        }
                        x += 1.0;
                    }
                    y += 1.0;
                }
            }
        }
        let all = nearest.iter().filter(|cell| cell.0 > f32::MIN).count();
        let within = nearest.iter().filter(|cell| cell.1).count();
        worst = worst.max(1000.0 * within as f32 / all.max(1) as f32);
    }
    worst
}

/// A neck or a tail that is taken off leaves the skin whole, and one that is put
/// on ends inside the body: with an even number of heads one saw into the chest.
#[test]
fn no_animal_stands_open_where_its_further_heads_and_tails_begin() {
    let ends = [
        ("", Traits::default()),
        (
            " thin and long in the neck",
            Traits {
                heft: -1.0,
                neck: 1.0,
                ..Traits::default()
            },
        ),
        (
            " heavy and long in the tail",
            Traits {
                heft: 1.0,
                tail: 1.0,
                ..Traits::default()
            },
        ),
    ];
    let names = [
        "wolf",
        "lion",
        "horse",
        "pig",
        "elephant",
        "camel",
        "giraffe",
        "hare",
        "dragon",
        "hydra",
        "iguana",
        "tortoise",
        "crocodile",
        "triceratops",
        "tyrannosaurus",
        "pteranodon",
        "fruit bat",
    ];
    let open: Vec<String> = std::thread::scope(|scope| {
        let waiting: Vec<_> = names
            .iter()
            .flat_map(|&name| ends.map(|(what, traits)| (name, what, traits)))
            .map(|(name, what, traits)| {
                scope.spawn(move || {
                    let seen = |heads, tails| {
                        let mut own = record(name, traits);
                        if let Archetype::Animal(params) = &mut own.archetype {
                            (params.heads, params.tails) = (heads, tails);
                        }
                        seen_from_within(&Avatar::build_for_shape(&own).expect("it builds"))
                    };
                    let one = seen(1, 1);
                    let each = [(2, 1), (3, 2), (1, 3)].map(|(heads, tails)| {
                        let more = seen(heads, tails) - one;
                        (more > OPEN).then(|| {
                            format!("{name}{what}, {heads} heads and {tails} tails: {more:.1}")
                        })
                    });
                    each.into_iter().flatten().collect::<Vec<_>>()
                })
            })
            .collect();
        let each = waiting
            .into_iter()
            .map(|own| own.join().expect("it is seen"));
        each.flatten().collect()
    });
    assert!(open.is_empty(), "one sees into them:\n{}", open.join("\n"));
}

#[test]
fn further_heads_open_their_mouths_and_shut_their_eyes_with_the_first() {
    let avatar = Avatar::build_for_shape(&many("wolf", 3, 2)).expect("it builds");
    let rig = &avatar.rig;
    let eyes = avatar.parts.eyes.as_ref().expect("an animal has eyes");
    let mut pose = Pose::rest(rig);
    gesture::for_body(rig, "Yawn")
        .expect("a beast yawns")
        .apply(rig, &mut pose, 0.5);
    eyes.blink(&mut pose, 1.0);
    let before = pose.clone();
    rig.follow(&mut pose);
    let turned = |pose: &Pose, joint: usize| pose.rotations[joint].angle_between(Quat::IDENTITY);
    let mut moved = 0;
    for twin in &rig.twins {
        let (its, own) = (turned(&pose, twin.joint), turned(&pose, twin.of));
        assert!(
            (its - own).abs() < 1e-3,
            "joint {} turns {its}, the one it follows {own}",
            twin.joint
        );
        moved += usize::from(own > 0.05);
    }
    assert!(
        moved > 8,
        "only {moved} of the twins had anything to follow"
    );
    // The first head's own are left as they were, and a second time changes
    // nothing.
    for joint in 0..rig.joints.len() {
        if !rig.twins.iter().any(|twin| twin.joint == joint) {
            assert_eq!(pose.rotations[joint], before.rotations[joint]);
        }
    }
    let once = pose.clone();
    rig.follow(&mut pose);
    assert_eq!(pose.rotations, once.rotations);
}

#[cfg(feature = "serde-avatar")]
#[test]
fn an_animal_crosses_to_a_worker_and_back() {
    let sent = Avatar::build(&many("three-headed hound", 0, 2)).expect("it builds");
    let bytes = rmp_serde::to_vec_named(&sent).expect("it packs");
    let back: Avatar = rmp_serde::from_slice(&bytes).expect("it unpacks");
    assert_eq!(back.rig.twins, sent.rig.twins);
    assert_eq!(back.pelt, sent.pelt);
    assert!(sent.pelt.is_some() && sent.parts.beside.is_some());
    let (ours, theirs) = (sent.drawn(0.0), back.drawn(0.0));
    assert_eq!(ours.len(), theirs.len());
    for (ours, theirs) in ours.iter().zip(&theirs) {
        assert_eq!(ours.kind, theirs.kind);
        assert_eq!(ours.mesh.positions, theirs.mesh.positions);
        assert_eq!(ours.mesh.faces, theirs.mesh.faces);
    }
    assert!(
        ours.iter()
            .any(|drawn| drawn.kind == symbios_avatar::MeshKind::Eye)
    );
}
