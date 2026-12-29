//! What flight with wings on a person's back promises ([`super::person`]): whoever
//! wears a pair flies, whatever pair it is and whoever they are, that nothing in it
//! jumps or goes into the ground, that the two wings do not go through each other,
//! and that the clothes go with the wind.

use glam::Vec3;

use super::borne_tests::{Shot, WHOLE, built, flown, goes_smoothly};
use crate::anim::driver::{Driver, Inputs};
use crate::anim::{Flier, Flight, FlightMode, Pose, Posed};
use crate::extras::{self, Extra, Slider};
use crate::plan::{Archetype, Limb, Zone};
use crate::rig::Rig;
use crate::{Avatar, AvatarRecord, MeshKind};

/// Every pair there is.
fn pairs() -> impl Iterator<Item = Extra> {
    extras::kinds()
        .find(|kind| kind.name == "wings")
        .expect("wings are an extra")
        .styles
        .iter()
        .map(|style| Extra::new("wings", style.name))
}

fn person(
    seed: i64,
    style: &str,
    [size, spread]: [f32; 2],
    shape: impl Fn(&mut AvatarRecord),
) -> AvatarRecord {
    let mut record = AvatarRecord::rolled("Person", Archetype::default(), seed);
    let mut wings = Extra::new("wings", style);
    *wings.at_mut(Slider::Size) = size;
    *wings.at_mut(Slider::Spread) = spread;
    record.extras = vec![wings];
    shape(&mut record);
    record.sanitize();
    record
}

fn tall(record: &mut AvatarRecord, height: f32) {
    let Archetype::Humanoid(body) = &mut record.archetype else {
        panic!("a person");
    };
    body.height = height;
}

/// Those that are flown here: each way a wing is made, at either end of its sliders,
/// on a child's height and a giant's, on somebody heavy, in a skirt and in a cloak.
fn fliers() -> Vec<(&'static str, Avatar)> {
    [
        ("angel", person(4, "angel", [0.0; 2], |_| {})),
        ("small bat", person(5, "bat", [-1.0, 1.0], |r| tall(r, 1.2))),
        (
            "heavy hawk",
            person(6, "hawk", [1.0, -1.0], |r| {
                r.composites.mass = 3.0;
                r.composites.body_fat = 0.5;
            }),
        ),
        (
            "fairy in a dress",
            person(7, "fairy", [0.0; 2], |r| {
                "dress".clone_into(&mut r.outfit.top.style);
                "none".clone_into(&mut r.outfit.over.style);
            }),
        ),
        (
            "tall moth in a cloak",
            person(8, "moth", [1.0, 0.0], |r| {
                tall(r, 2.2);
                "cloak".clone_into(&mut r.outfit.over.style);
            }),
        ),
        ("machine", person(9, "mechanical", [0.0, 1.0], |_| {})),
        ("energy", person(10, "energy", [0.0; 2], |_| {})),
    ]
    .map(|(name, record)| (name, built(&record)))
    .into()
}

fn place(rig: &Rig, posed: &Posed, (joint, at): (usize, Vec3)) -> Vec3 {
    posed.positions[joint] + posed.rotations[joint] * (at - rig.joints[joint].position)
}

/// The owner's rule: every avatar that has wings flies, people included.
#[test]
fn whoever_wears_wings_flies() {
    let mut all = 0;
    for pair in pairs() {
        for size in [-1.0, 1.0] {
            let record = person(3, &pair.style, [size, 0.0], |_| {});
            let rig = built(&record).rig;
            assert_eq!(record.flier(), Some(Flier::Person), "{}", pair.style);
            assert_eq!(rig.flier(), Some(Flier::Person), "{}", pair.style);
            let span = rig.flight_size().expect("a size").span;
            assert!(span > Some(0.3), "{}: {span:?}", pair.style);
            all += 1;
        }
    }
    assert!(all >= 30, "only {all}");
    assert!(!Flier::Person.is_beast() && Flier::Person.flaps());
    let bare = AvatarRecord::rolled("Person", Archetype::default(), 3);
    let horned = |many: usize| {
        let mut record = bare.clone();
        record.extras = vec![Extra::new("horns", "ram"); many];
        record
    };
    // Nor do those fly whose wings are not drawn: none, and one piece too many.
    let mut none = bare.clone();
    none.extras = vec![Extra::new("wings", extras::NONE)];
    let mut many = horned(extras::MOST);
    many.extras.push(Extra::new("wings", "angel"));
    for record in [bare.clone(), horned(1), none, many] {
        assert_eq!(record.flier(), built(&record).rig.flier());
        assert_eq!(record.flier(), None, "{:?}", record.extras.last());
        assert_eq!(record.wingbeat(), None);
    }
}

/// The rate a host reads before anything is built is the one that is drawn, and the
/// same for every pair: they all carry alike.
#[test]
fn it_beats_as_often_as_its_record_says() {
    let ground = crate::anim::level_ground;
    let rate = |record: &AvatarRecord| {
        let said = record.wingbeat().expect("it beats");
        let rig = built(record).rig;
        let mut driver = Driver::seeded(1);
        let inputs = Inputs {
            delta: 1.0 / 60.0,
            flight: Some(Flight::new(FlightMode::Flap)),
            ..Inputs::default()
        };
        driver.drive(&rig, &inputs, ground).expect("a pose");
        let drawn = driver.flight(&rig).expect("it flies").rate;
        assert_eq!(rig.wingbeat(), Some(drawn));
        assert!((drawn - said).abs() < 1e-3 * said, "{drawn}, not {said}");
        said
    };
    let rates: Vec<f32> = ["angel", "fairy", "mechanical"]
        .map(|style| rate(&person(3, style, [0.0; 2], |r| tall(r, 1.75))))
        .into();
    assert!(rates.windows(2).all(|two| two[0] == two[1]), "{rates:?}");
    assert!((1.3..1.8).contains(&rates[0]), "{rates:?}");
    let small = rate(&person(3, "angel", [0.0; 2], |r| tall(r, 1.2)));
    let large = rate(&person(3, "angel", [0.0; 2], |r| tall(r, 2.2)));
    assert!(small > 1.2 * rates[0] && large < 0.9 * rates[0]);
}

/// Neither where one mode follows another, nor where a landing is cut short, nor
/// where a host lets go of the body in the air.
#[test]
fn nothing_jumps() {
    for (name, avatar) in fliers() {
        goes_smoothly(name, &avatar);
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
        let same = here.iter().zip(&there).all(|(a, b)| a.pose == b.pose);
        assert!(same, "{name}");
    }
}

/// Drawn: neither feet nor wings nor cloth in the ground, from the crouch to the
/// folded wing, and both feet on it when they are down.
#[test]
fn it_keeps_on_top_of_the_ground() {
    for (name, avatar) in fliers() {
        let rig = &avatar.rig;
        let tall = rig.extent();
        let shots = flown(rig, &WHOLE, 20.0, 0.0);
        for (k, shot) in shots.iter().enumerate() {
            let lowest = |pose: &Pose, cloth: bool| {
                let posed = pose.forward(rig);
                let drawn = avatar.meshes.iter();
                drawn
                    .filter(|drawn| (drawn.kind == MeshKind::Cloth) == cloth)
                    .flat_map(|drawn| posed.deform_mesh(rig, &drawn.mesh).positions)
                    .fold(f32::MAX, |low, at| low.min(at.y))
                    + shot.high
            };
            // A skirt that touches the ground as its body crouches is no worse in
            // the wind than hanging.
            let mut hung = shot.pose.clone();
            rig.drape(&mut hung);
            let cloth = lowest(&shot.pose, true) - lowest(&hung, true).min(0.0);
            for low in [lowest(&shot.pose, false), cloth] {
                assert!(
                    low > -0.02 * tall,
                    "{name}: {:.0} mm under at frame {k}, {}",
                    -1000.0 * low,
                    shot.word
                );
            }
        }
        let last = shots.last().expect("a landing");
        let posed = last.pose.forward(rig);
        for limb in [Limb::HindLeft, Limb::HindRight] {
            for foot in rig.in_zone(Zone::Extremity(limb)) {
                let off = posed.positions[foot].y - rig.joints[foot].position.y;
                assert!(off.abs() < 0.02 * tall, "{name}: {limb:?} is {off} off");
            }
        }
    }
}

/// Either wing stays on its own side: neither goes through the other behind the
/// back, nor through the trunk.
#[test]
fn no_wing_goes_through_the_other_or_the_body() {
    for (name, avatar) in fliers() {
        let rig = &avatar.rig;
        let tall = rig.extent();
        let tips = &rig.flies.as_ref().expect("they fly").tips;
        let back = Zone::Chest;
        let chest = rig
            .joints
            .iter()
            .position(|joint| joint.zone == back && joint.node.is_some())
            .expect("a chest");
        for shot in flown(rig, &WHOLE, 30.0, 0.0) {
            if matches!(shot.word, "stand" | "land") {
                continue;
            }
            let posed = shot.pose.forward(rig);
            for &(joint, at) in tips {
                // Not what lies on the back at the wing's root.
                let side = rig.joints[joint].position.x.signum();
                if at.x * side < 0.10 * tall {
                    continue;
                }
                let to = place(rig, &posed, (joint, at));
                let word = shot.word;
                assert!(to.x * side > -0.01 * tall, "{name}: across, {word}");
                let seen = posed.rotations[chest].conjugate() * (to - posed.positions[chest]);
                // A skin that runs in at the flank comes no further than its back.
                let trunk = seen.x.abs() < 0.09 * tall && seen.z.abs() < 0.025 * tall;
                assert!(
                    !(trunk && seen.y < 0.15 * tall && seen.y > -0.3 * tall),
                    "{name}: in the trunk, {word}"
                );
            }
        }
    }
}

/// What it does in the air reads: beating it leans well forward, gliding it lies on
/// the air, a flare stands it up with the feet first, it looks where it goes, and it
/// lands on both feet.
#[test]
fn it_flies_as_a_person_would() {
    for (name, avatar) in fliers() {
        let rig = &avatar.rig;
        let tall = rig.extent();
        let shots = flown(rig, &WHOLE, 60.0, 0.0);
        let last = |word: &str| -> &Shot {
            shots
                .iter()
                .rfind(|shot| shot.word == word)
                .expect("it does that")
        };
        let leans = |word: &str| {
            let up = last(word).pose.rotations[0] * Vec3::Y;
            up.z.atan2(up.y)
        };
        assert!(
            (0.5..1.2).contains(&leans("flap")),
            "{name}: {}",
            leans("flap")
        );
        assert!(leans("glide") > 1.1, "{name}: {}", leans("glide"));
        assert!(leans("dive") > 1.3, "{name}: {}", leans("dive"));
        assert!(leans("flare") < 0.15, "{name}: {}", leans("flare"));
        assert!(leans("stand").abs() < 0.1, "{name}: {}", leans("stand"));
        let head = rig.in_zone(Zone::Head)[0];
        for word in ["flap", "glide", "flare", "land"] {
            let looks = last(word).pose.forward(rig).rotations[head] * Vec3::Z;
            assert!(looks.z > 0.6, "{name}: looks {looks}, {word}");
        }
        // The feet come forward before the body, and together.
        let posed = last("flare").pose.forward(rig);
        let feet = [Limb::HindLeft, Limb::HindRight].map(|limb| {
            let foot = rig.in_zone(Zone::Extremity(limb))[0];
            posed.positions[foot]
        });
        let hips = posed.positions[0];
        assert!(feet.iter().all(|foot| foot.z > hips.z), "{name}: {feet:?}");
        assert!(feet[0].distance(feet[1]) < 0.25 * tall, "{name}: {feet:?}");
    }
}

/// A skirt lies along the legs in a glide, where it would hang down across them, and
/// hangs as ever on somebody standing.
#[test]
fn cloth_goes_with_the_wind() {
    let all = fliers();
    let (_, avatar) = all
        .iter()
        .find(|(name, _)| name.contains("dress"))
        .expect("a dress");
    let rig = &avatar.rig;
    let shots = flown(rig, &WHOLE, 60.0, 0.0);
    let turned = |word: &str| {
        let shot = shots
            .iter()
            .rfind(|shot| shot.word == word)
            .expect("a shot");
        let posed = shot.pose.forward(rig);
        let cloth = rig.drapes[0].panels.iter().map(|panel| panel.joints[1]);
        cloth
            .map(|joint| (posed.rotations[joint] * Vec3::NEG_Y, posed.rotations[0]))
            .map(|(hangs, hips)| hangs.angle_between(hips * Vec3::NEG_Y))
            .fold(0.0f32, f32::max)
    };
    assert!(turned("glide") < 0.75, "{}", turned("glide"));
    assert!(turned("stand") < 0.25, "{}", turned("stand"));
}
