//! What flight on four legs promises ([`super::borne`]): who flies, how often it
//! beats, that it keeps off the ground and comes down on its feet, that nothing in
//! it jumps, and that a rig sent through a browser's worker flies the same.

use glam::Vec3;

use crate::anim::driver::{Carriage, Driver, DriverConfig, Inputs, Source};
use crate::anim::{Flier, Flight, FlightMode, Ground, Pose, level_ground};
use crate::animal::species;
use crate::extras::{self, Extra};
use crate::plan::{AnimalParams, Archetype, Zone};
use crate::rig::{Rig, Role};
use crate::{Avatar, AvatarConfig, AvatarRecord};

fn record(name: &str, extras: &[Extra]) -> AvatarRecord {
    let species = species::ALL
        .iter()
        .find(|own| own.name == name)
        .expect("a species");
    let mut record = AvatarRecord::new(name, Archetype::Animal(AnimalParams::of(species)));
    record.extras = extras.to_vec();
    record
}

pub(super) fn built(record: &AvatarRecord) -> Avatar {
    let config = AvatarConfig {
        atlas: 64,
        ..Default::default()
    };
    Avatar::build_with(record, &config).expect("it builds")
}

/// Those that are flown here: large and small, feathers and leather, hooves and
/// paws, one without wings and one that was given a pair.
fn fliers() -> Vec<(&'static str, Avatar)> {
    let hawk = [Extra::new("wings", "hawk")];
    let fairy = [Extra::new("wings", "fairy")];
    [
        ("dragon", &[][..]),
        ("pteranodon", &[]),
        ("dragonet", &[]),
        ("eastern dragon", &[]),
        ("griffin", &[]),
        ("pegasus", &[]),
        ("fox", &hawk),
        ("wolf", &fairy),
    ]
    .map(|(name, extras)| (name, built(&record(name, extras))))
    .into()
}

/// One frame of a flight: the pose, and how high the body stands over the ground.
pub(super) struct Shot {
    pub word: &'static str,
    pub pose: Pose,
    pub high: f32,
    /// Whether the flight posed it, and not the ground's gait.
    pub flies: bool,
}

/// A flight as a host that carries the body flies it, each word for its seconds:
/// it launches the body, brings it down by the end of the flare, and slides on at
/// `slides` metres a second.
pub(super) fn flown(rig: &Rig, script: &[(&'static str, f32)], hz: f32, slides: f32) -> Vec<Shot> {
    let mut driver = Driver::new(
        DriverConfig {
            carriage: Carriage::Chassis,
            ..DriverConfig::default()
        },
        3,
    );
    let (mut at, mut velocity) = (Vec3::ZERO, Vec3::ZERO);
    let mut shots = Vec::new();
    for &(word, long) in script {
        let frames = (long * hz).round() as usize;
        for frame in 0..frames {
            let left = (frames - frame) as f32 / hz;
            let mode = match word {
                "takeoff" => Some(FlightMode::Takeoff),
                "flap" => Some(FlightMode::Flap),
                "glide" => Some(FlightMode::Glide),
                "soar" => Some(FlightMode::Soar),
                "dive" => Some(FlightMode::Dive),
                "flare" => Some(FlightMode::Flare),
                "land" => Some(FlightMode::Land),
                _ => None,
            };
            let (ahead, up) = match word {
                "takeoff" => (3.0, 2.5),
                "flap" => (6.0, 0.6),
                "glide" | "soar" => (6.0, -0.4),
                "dive" => (8.0, -2.5),
                "flare" => (slides.max(left), -at.y / left),
                _ => (slides, 0.0),
            };
            let share = 1.0 - (-7.0 / hz).exp();
            velocity = velocity.lerp(Vec3::new(0.0, up, ahead), share);
            if matches!(word, "flare" | "land" | "stand") {
                velocity.y = up;
            }
            at += velocity / hz;
            at.y = at.y.max(0.0);
            let high = at.y;
            let flight = mode.map(|mode| Flight {
                contact: (word == "flare").then_some(left),
                ..Flight::new(mode)
            });
            let inputs = Inputs {
                delta: 1.0 / hz,
                velocity,
                at,
                flight,
                ..Inputs::default()
            };
            let ground = |p: Vec3| {
                Some(Ground {
                    position: Vec3::new(p.x, -high, p.z),
                    normal: Vec3::Y,
                })
            };
            let driven = driver.drive(rig, &inputs, ground).expect("a pose");
            shots.push(Shot {
                word,
                flies: driven.source == Source::Fly,
                pose: driven.pose,
                high,
            });
        }
    }
    shots
}

pub(super) const WHOLE: [(&str, f32); 9] = [
    ("stand", 0.5),
    ("takeoff", 1.5),
    ("flap", 1.2),
    ("glide", 0.8),
    ("dive", 0.5),
    ("flap", 0.6),
    ("flare", 0.9),
    ("land", 1.6),
    ("stand", 0.6),
];

/// The owner's rule: every body that was given wings flies and beats, whatever it is
/// and whatever wings they are; a glider too, that only glides on its own skin.
#[test]
fn whoever_was_given_wings_flies_and_beats() {
    let pairs = || {
        extras::kinds()
            .find(|kind| kind.name == "wings")
            .expect("wings are an extra")
            .styles
            .iter()
            .map(|style| Extra::new("wings", style.name))
    };
    // An insect has its own or none, and shows no extras at all.
    let given = |own: &&species::Species| own.bug.is_none();
    for species in species::ALL.iter().filter(given) {
        for wings in pairs() {
            let own = record(species.name, &[wings]);
            let by = own.flier().expect("it flies");
            assert!(by.flaps(), "{}: {by:?}", species.name);
            assert!(own.wingbeat().is_some(), "{}", species.name);
        }
    }
    let glider = |extras: &[Extra]| {
        let own = record("sugar glider", extras);
        let rig = built(&own).rig;
        assert_eq!(rig.flier(), own.flier());
        assert_eq!(rig.wingbeat(), own.wingbeat());
        rig
    };
    assert_eq!(glider(&[]).flier(), Some(Flier::Glider));
    assert_eq!(glider(&[]).wingbeat(), None);
    let rig = glider(&[Extra::new("wings", "angel")]);
    assert_eq!(rig.flier(), Some(Flier::Beast));
    // Its new wings beat as it flaps, and lie folded while it glides on its skin.
    let open = |word: &'static str| {
        let shots = flown(&rig, &[("takeoff", 0.6), (word, 2.0)], 30.0, 0.0);
        let root = rig
            .moving
            .iter()
            .find(|own| own.beat.is_some())
            .expect("a wing")
            .joint;
        let late = shots.iter().rev().take(30);
        let turned: Vec<_> = late.map(|shot| shot.pose.rotations[root]).collect();
        turned
            .iter()
            .map(|own| own.angle_between(turned[0]))
            .fold(0.0f32, f32::max)
    };
    assert!(open("flap") > 0.3, "{}", open("flap"));
    assert!(open("glide") < 0.01, "{}", open("glide"));
    let mut driver = Driver::seeded(9);
    for _ in 0..60 {
        let inputs = Inputs {
            delta: 1.0 / 60.0,
            flight: Some(Flight::new(FlightMode::Flap)),
            ..Default::default()
        };
        driver.drive(&rig, &inputs, level_ground);
    }
    let flown = driver.flight(&rig).expect("it flies");
    assert_eq!(flown.mode, FlightMode::Flap);
    assert_eq!(Some(flown.rate), rig.wingbeat());
}

#[test]
fn who_flies_and_who_does_not() {
    let wings = [
        "dragon",
        "wood dragon",
        "frost dragon",
        "dragonet",
        "pteranodon",
        "griffin",
        "hippogriff",
        "pegasus",
        "manticore",
        "wolpertinger",
    ];
    let sails = [
        "ladybird",
        "stag beetle",
        "rhinoceros beetle",
        "scarab",
        "bumblebee",
        "honeybee",
        "wasp",
        "praying mantis",
        "grasshopper",
        "butterfly",
        "moth",
        "dragonfly",
    ];
    for species in &species::ALL {
        let flier = record(species.name, &[]).flier();
        let expected = match species.name {
            _ if species.family.flies() => species.family.wings().map(Flier::of),
            "eastern dragon" => Some(Flier::Winding),
            name if wings.contains(&name) => Some(Flier::Beast),
            name if sails.contains(&name) => Some(Flier::Insect),
            _ => None,
        };
        assert_eq!(flier, expected, "{}", species.name);
    }
    // The built body says the same, and is a beast on the ground.
    let every: Vec<Extra> = extras::kinds()
        .find(|kind| kind.name == "wings")
        .expect("wings are an extra")
        .styles
        .iter()
        .map(|style| Extra::new("wings", style.name))
        .collect();
    let bare = [
        "dragon",
        "pteranodon",
        "eastern dragon",
        "griffin",
        "hydra",
        "wolf",
        "golden eagle",
        "fruit bat",
        "sugar glider",
        "wolpertinger",
    ]
    .map(|name| record(name, &[]));
    let worn = every
        .iter()
        .map(|own| record("fox", std::slice::from_ref(own)))
        .chain([record("hydra", &every[..1]), record("gecko", &every[..1])]);
    for record in bare.into_iter().chain(worn) {
        let rig = built(&record).rig;
        assert_eq!(
            rig.flier(),
            record.flier(),
            "{}: {:?}",
            record.name,
            record.extras
        );
        if rig.flier().is_some_and(Flier::is_beast) {
            assert!(rig.wings.is_none(), "{} is no beast", record.name);
        }
        if !record.extras.is_empty() {
            assert_eq!(rig.flier(), Some(Flier::Beast), "{:?}", record.extras);
        }
    }
    for (name, flier) in [
        ("raven", Flier::Bird),
        ("fruit bat", Flier::Bat),
        ("sugar glider", Flier::Glider),
    ] {
        let record = record(name, &[]);
        assert_eq!(record.flier(), Some(flier));
        assert_eq!(built(&record).rig.flier(), Some(flier));
    }
}

/// The rate a host reads before anything is built is the one that is drawn.
#[test]
fn it_beats_as_often_as_its_record_says() {
    let hawk = [Extra::new("wings", "hawk")];
    let mut records: Vec<AvatarRecord> = species::ALL
        .iter()
        .map(|species| record(species.name, &[]))
        .filter(|record| record.flier().is_some_and(Flier::flaps))
        .collect();
    records.push(record("fox", &hawk));
    for record in &records {
        let said = record.wingbeat().expect("it beats");
        let rig = built(record).rig;
        let mut driver = Driver::seeded(1);
        let inputs = Inputs {
            delta: 1.0 / 60.0,
            flight: Some(Flight::new(FlightMode::Flap)),
            ..Inputs::default()
        };
        let ground = crate::anim::level_ground;
        driver.drive(&rig, &inputs, ground).expect("a pose");
        let drawn = driver.flight(&rig).expect("it flies").rate;
        let name = &record.name;
        assert!(
            (drawn - said).abs() < 1e-3 * said,
            "{name}: {drawn}, not {said}"
        );
        assert_eq!(rig.wingbeat(), Some(said), "{name}");
    }
    assert_eq!(record("sugar glider", &[]).wingbeat(), None);
    assert_eq!(record("wolf", &[]).wingbeat(), None);
    // The heavy ones slowly.
    let rate = |name: &str| record(name, &[]).wingbeat().expect("it beats");
    assert!((1.2..1.6).contains(&rate("dragon")), "{}", rate("dragon"));
    assert!((1.2..1.6).contains(&rate("pegasus")), "{}", rate("pegasus"));
    assert!(
        (4.0..5.0).contains(&rate("dragonet")),
        "{}",
        rate("dragonet")
    );
}

/// What a host sizes the flight by: known of the bones, but for the span.
#[test]
fn it_says_how_large_it_is() {
    for (name, avatar) in fliers() {
        let size = avatar.rig.flight_size().expect("a size");
        let tall = avatar.rig.joints[0].position.y;
        assert!(size.trunk > 0.5 * tall, "{name}: {size:?}");
        assert!(
            size.stand > tall && size.stand < 1.8 * tall,
            "{name}: {size:?}"
        );
        match avatar.rig.flier() {
            Some(Flier::Winding) => assert_eq!(size.span, None, "{name}"),
            _ => assert!(size.span > Some(1.5 * size.stand), "{name}: {size:?}"),
        }
    }
}

#[cfg(feature = "serde-avatar")]
#[test]
fn it_flies_the_same_behind_a_worker() {
    for (name, avatar) in fliers() {
        let sent = serde_json::to_vec(&avatar.rig).expect("it is written");
        let rig: Rig = serde_json::from_slice(&sent).expect("it is read");
        assert_eq!(rig, avatar.rig, "{name}");
        let [here, there] = [&avatar.rig, &rig].map(|rig| flown(rig, &WHOLE, 20.0, 0.0));
        assert!(
            here.iter().zip(&there).all(|(a, b)| a.pose == b.pose),
            "{name}"
        );
    }
    let wolf = serde_json::to_string(&built(&record("wolf", &[])).rig).expect("it is written");
    assert!(
        !wolf.contains("flies"),
        "one that does not fly is sent as ever"
    );
}

/// Neither where one mode follows another, nor where a landing is cut short, nor
/// where a host lets go of the body in the air: a joint that jumps goes further in
/// one frame than in the one before it and the one after it.
#[test]
fn nothing_jumps() {
    for (name, avatar) in fliers() {
        goes_smoothly(name, &avatar);
    }
}

/// See [`nothing_jumps`].
pub(super) fn goes_smoothly(name: &str, avatar: &Avatar) {
    const HZ: f32 = 240.0;
    let cut: [(&str, f32); 9] = [
        ("takeoff", 0.12),
        ("land", 0.2),
        ("takeoff", 0.9),
        ("dive", 0.1),
        ("flare", 0.3),
        ("flap", 0.4),
        ("flare", 0.6),
        ("land", 0.15),
        ("stand", 0.6),
    ];
    // A host's own takeoff is short, and it may ask for another in the air.
    let soon: [(&str, f32); 9] = [
        ("takeoff", 0.5),
        ("flap", 0.5),
        ("takeoff", 0.3),
        ("glide", 0.4),
        ("takeoff", 0.4),
        ("flap", 0.2),
        ("flare", 0.6),
        ("land", 0.9),
        ("stand", 0.6),
    ];
    let rig = &avatar.rig;
    let tall = rig.flight_size().expect("a size").stand;
    let scripts = [
        (&WHOLE, 0.0),
        (&WHOLE, 3.0),
        (&cut, 0.0),
        (&soon, 0.0),
        (&soon, 3.0),
    ];
    for (script, slides) in scripts {
        let shots = flown(rig, script, HZ, slides);
        let all: Vec<Vec<Vec3>> = shots
            .iter()
            .map(|shot| shot.pose.forward(rig).positions)
            .collect();
        // What hangs from a joint by a spring is thrown about, and may be.
        let loose = |joint: usize| {
            std::iter::successors(Some(joint), |&up| rig.joints[up].parent)
                .any(|up| rig.joints[up].role == Role::Spring)
        };
        for joint in (0..rig.len()).filter(|&joint| !loose(joint)) {
            let step = |k: usize| all[k][joint].distance(all[k - 1][joint]);
            // Every frame of the flight, and those a gait or a stance takes it
            // over in: what they do later they always did.
            for k in 2..all.len() - 1 {
                if !shots[k.saturating_sub(12)..=k]
                    .iter()
                    .any(|shot| shot.flies)
                {
                    continue;
                }
                let around = step(k - 1).max(step(k + 1));
                assert!(
                    step(k) <= 2.0 * around + 0.004 * tall,
                    "{name}, slides {slides}: {:?} {joint} jumps {:.0} mm at frame {k} ({}), {:.0} around it",
                    rig.joints[joint].zone,
                    1000.0 * step(k),
                    shots[k].word,
                    1000.0 * around,
                );
            }
        }
    }
}

/// Drawn: neither feet nor wings nor tail in the ground, from the crouch to the
/// folded wing, and all four feet on it when it is down.
#[test]
fn it_keeps_on_top_of_the_ground() {
    for (name, avatar) in fliers() {
        let tall = avatar.rig.flight_size().expect("a size").stand;
        let shots = flown(&avatar.rig, &WHOLE, 20.0, 0.0);
        for (k, shot) in shots.iter().enumerate() {
            let drawn = avatar.posed(&shot.pose, 0.0);
            let points = drawn.iter().flat_map(|own| &own.mesh.positions);
            let low = points.fold(f32::MAX, |low, at| low.min(at.y)) + shot.high;
            assert!(
                low > -0.02 * tall,
                "{name}: {:.0} mm under at frame {k}, {}",
                -1000.0 * low,
                shot.word
            );
        }
        let last = shots.last().expect("a landing");
        let posed = last.pose.forward(&avatar.rig);
        for limb in avatar.rig.ground_contacts() {
            for foot in avatar.rig.in_zone(Zone::Extremity(limb)) {
                let off = posed.positions[foot].y - avatar.rig.joints[foot].position.y;
                assert!(off.abs() < 0.02 * tall, "{name}: {limb:?} is {off} off");
            }
        }
    }
}

/// The wings beat beside the trunk and never through it.
#[test]
fn no_wing_goes_through_the_body() {
    for (name, avatar) in fliers() {
        let rig = &avatar.rig;
        let Some(flies) = &rig.flies else {
            panic!("{name} flies");
        };
        let trunk: Vec<usize> = (0..rig.len())
            .filter(|&joint| {
                let own = &rig.joints[joint];
                let trunk = matches!(own.zone, Zone::Pelvis | Zone::Abdomen | Zone::Chest);
                trunk && own.node.is_some()
            })
            .collect();
        let shots: Vec<_> = flown(rig, &WHOLE, 30.0, 0.0)
            .into_iter()
            .filter(|shot| !matches!(shot.word, "stand" | "land"))
            .map(|shot| (shot.word, shot.pose.forward(rig)))
            .collect();
        let place = |posed: &crate::anim::Posed, (joint, at): (usize, Vec3)| {
            posed.positions[joint] + posed.rotations[joint] * (at - rig.joints[joint].position)
        };
        // The outer half of the wing: its root lies on the flank.
        let out = |tip| {
            let all = shots.iter().map(|(_, posed)| place(posed, tip).x.abs());
            all.fold(0.0, f32::max)
        };
        let half = 0.5 * flies.tips.iter().map(|&tip| out(tip)).fold(0.0, f32::max);
        let tips: Vec<_> = flies.tips.iter().filter(|&&tip| out(tip) > half).collect();
        for (word, posed) in &shots {
            for &&tip in &tips {
                let at = place(posed, tip);
                for &bone in &trunk {
                    let far = at.distance(posed.positions[bone]);
                    let radius = rig.joints[bone].radius;
                    assert!(far > radius, "{name}: a tip in the trunk, {word}");
                }
            }
        }
    }
}

/// What it does in the air reads: it rears to leap, its wings open and fold, its
/// trunk heaves against the beat, it banks, and its hind feet come down first.
#[test]
fn it_flies_as_a_beast_does() {
    for (name, avatar) in fliers() {
        let rig = &avatar.rig;
        let tall = rig.flight_size().expect("a size").stand;
        let shots = flown(rig, &WHOLE, 60.0, 0.0);
        let up = |shot: &Shot| {
            let nose = shot.pose.rotations[0] * Vec3::Z;
            nose.y.clamp(-1.0, 1.0).asin()
        };
        let most = |word: &str| {
            let own = shots.iter().filter(|shot| shot.word == word);
            own.map(up).fold(f32::MIN, f32::max)
        };
        assert!(most("takeoff") > 0.15, "{name}: {}", most("takeoff"));
        assert!(most("flare") > 0.12, "{name}: {}", most("flare"));
        let lowest = |shot: &Shot, fore: bool| {
            let posed = shot.pose.forward(rig);
            let limbs = rig.ground_contacts();
            limbs
                .into_iter()
                .filter(|limb| limb.is_fore() == fore)
                .flat_map(|limb| rig.in_zone(Zone::Extremity(limb)))
                .map(|foot| posed.positions[foot].y + shot.high)
                .fold(f32::MAX, f32::min)
        };
        let last = shots.iter().rfind(|shot| shot.word == "flare");
        let last = last.expect("a flare");
        assert!(
            lowest(last, false) + 0.05 * tall < lowest(last, true),
            "{name}: its fore feet come down first"
        );
        let roots = shots.iter().filter(|shot| shot.word == "flap");
        let heights: Vec<f32> = roots.map(|shot| shot.pose.translation.y).collect();
        let heave = heights.iter().copied().fold(f32::MIN, f32::max)
            - heights.iter().copied().fold(f32::MAX, f32::min);
        if rig.flier() == Some(Flier::Beast) {
            assert!(heave > 0.03 * tall, "{name}: heaves {heave}");
        }
    }
}
