//! Birds on the water (#587, `anim::winged::afloat`): each sits at a line of its
//! own, paddles, dives, and comes and goes without a joint of it jumping.

use symbios_avatar::anim::driver::{Driver, Inputs, level_ground};
use symbios_avatar::anim::winged::flight::{Flight, FlightMode};
use symbios_avatar::anim::{Pose, Swim};
use symbios_avatar::animal::{Traits, species};
use symbios_avatar::plan::Zone;
use symbios_avatar::{Archetype, Avatar, AvatarRecord, Rig, Vec3};

/// One frame at sixty a second, in seconds.
const STEP: f32 = 1.0 / 60.0;

/// A bird and what it is.
struct Bird {
    what: String,
    name: &'static str,
    avatar: Avatar,
}

fn built(name: &str, traits: Traits) -> Avatar {
    let kind = species::named(name).expect("a species");
    let mut params = symbios_avatar::AnimalParams::of(kind);
    params.traits = traits;
    let mut record = AvatarRecord::new("Bird", Archetype::Animal(params));
    record.sanitize();
    Avatar::build_for_shape(&record).expect("a bird builds")
}

/// Every bird as it is, and at the ends of the sliders its hull changes most under.
fn birds() -> Vec<Bird> {
    let ends = [
        ("", 0.0, 0.0, 0.0),
        (" as a chick", 1.0, 0.0, 0.0),
        (" long on the leg", 0.0, 1.0, 0.0),
        (" fat", 0.0, 0.0, 1.0),
        (" thin and short on the leg", 0.0, -1.0, -1.0),
    ];
    std::thread::scope(|scope| {
        let waiting: Vec<_> = species::birds()
            .map(|kind| {
                scope.spawn(move || {
                    ends.map(|(what, young, legs, heft)| Bird {
                        what: format!("{}{what}", kind.name),
                        name: kind.name,
                        avatar: built(
                            kind.name,
                            Traits {
                                young,
                                legs,
                                heft,
                                ..Traits::default()
                            },
                        ),
                    })
                })
            })
            .collect();
        waiting
            .into_iter()
            .flat_map(|birds| birds.join().expect("they build"))
            .collect()
    })
}

/// How much of the drawn trunk of `bird` in `pose` is under `line`, of its height.
fn sunk(bird: &Bird, pose: &Pose, line: f32) -> f32 {
    let (rig, weights) = (&bird.avatar.rig, &bird.avatar.parts.weights);
    let posed = pose.forward(rig);
    let drawn = posed.deform(rig, &bird.avatar.parts.body.positions, weights);
    let trunk = || (0..rig.len()).filter(|&joint| rig.is_trunk(joint));
    let along = |joint: usize| posed.positions[joint].z;
    let back = trunk().map(along).fold(f32::MAX, f32::min);
    let front = trunk().map(along).fold(f32::MIN, f32::max);
    let margin = 0.1 * (front - back);
    let (mut low, mut top) = (f32::MAX, f32::MIN);
    for (at, held) in drawn.iter().zip(&weights.vertices) {
        let core = held
            .iter()
            .any(|by| by.weight > 0.5 && rig.is_trunk(usize::from(by.joint)));
        let middle = at.x.abs() < 0.02 && (back + margin..front - margin).contains(&at.z);
        if core && middle {
            low = low.min(at.y);
            top = top.max(at.y);
        }
    }
    (line - low) / (top - low)
}

/// A duck, a goose and a swan ride high, a penguin low, and everything else a bit
/// deeper than its middle; the head and the back are out of the water on every one.
#[test]
fn every_bird_sits_on_the_water_at_its_own_line() {
    let mut wrong = Vec::new();
    for bird in birds() {
        let rig = &bird.avatar.rig;
        let line = rig.waterline().expect("a bird floats");
        let asked = match bird.name {
            "duck" | "goose" | "swan" => 0.38..0.54,
            "penguin" => 0.64..0.82,
            _ => 0.42..0.68,
        };
        for pace in [0.0, 2.5] {
            let mut so = [f32::MAX, f32::MIN];
            for step in 0..8 {
                let mut pose = Pose::rest(rig);
                Swim::at(step as f32 / 8.0)
                    .toward(pace)
                    .drive(rig, &mut pose);
                let deep = sunk(&bird, &pose, line);
                so = [so[0].min(deep), so[1].max(deep)];
                let posed = pose.forward(rig);
                let head = posed.positions[rig.in_zone(Zone::Head)[0]].y;
                if head <= line {
                    wrong.push(format!("{} at {pace} m/s: its head under water", bird.what));
                }
            }
            println!(
                "{} at {pace} m/s: {:.2} to {:.2} deep",
                bird.what, so[0], so[1]
            );
            // At speed it goes down a little.
            let end = asked.end + if pace > 0.0 { 0.1 } else { 0.0 };
            if so[0] < asked.start || so[1] > end {
                wrong.push(format!("{} at {pace} m/s: {so:.2?} deep", bird.what));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Only what sits on the water has a line there: the others hang in it.
#[test]
fn only_a_bird_on_two_legs_has_a_waterline() {
    for name in ["wolf", "griffin", "pegasus", "fruit bat", "sugar glider"] {
        assert_eq!(
            built(name, Traits::default()).rig.waterline(),
            None,
            "{name}"
        );
    }
    let person = Avatar::build(&AvatarRecord::default()).expect("a person builds");
    assert_eq!(person.rig.waterline(), None);
}

#[test]
fn a_birds_stroke_closes_on_itself() {
    for name in ["duck", "penguin", "eagle owl", "heron"] {
        let avatar = built(name, Traits::default());
        let rig = &avatar.rig;
        for (pace, under, climb) in [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, -0.5)] {
            let at = |cycle: f32| {
                let mut pose = Pose::rest(rig);
                Swim::at(cycle)
                    .toward(pace)
                    .below(under, climb)
                    .drive(rig, &mut pose);
                pose.forward(rig).positions
            };
            let step = 1.0 / 512.0;
            let apart = |one: &[Vec3], other: &[Vec3]| {
                one.iter()
                    .zip(other)
                    .map(|(a, b)| a.distance(*b))
                    .fold(0.0, f32::max)
            };
            let over = apart(&at(1.0 - step), &at(0.0));
            let most = (0..512)
                .map(|k| apart(&at(k as f32 * step), &at((k + 1) as f32 * step)))
                .fold(0.0, f32::max);
            assert!(
                over <= most * 1.001 && most < 0.03 * rig.extent(),
                "{name} at {pace} m/s, {under} under: {over} m over the seam, {most} at most"
            );
        }
    }
}

/// The feet hardly move while it lies there, and work the harder the faster it goes;
/// a bird under water kicks both at once and points along its way.
#[test]
fn a_bird_paddles_by_turns_and_dives_along_its_way() {
    let avatar = built("duck", Traits::default());
    let rig = &avatar.rig;
    let feet = [Zone::Pelvis, Zone::Head].map(|zone| rig.in_zone(zone)[0]);
    let contacts = rig.ground_contacts();
    let sole = |limb| rig.in_zone(Zone::Extremity(limb))[0];
    let swing = |pace: f32, under: f32, climb: f32| {
        let (mut wide, mut apart, mut nose) = ([f32::MAX, f32::MIN], 0.0_f32, 0.0);
        for step in 0..32 {
            let mut pose = Pose::rest(rig);
            Swim::at(step as f32 / 32.0)
                .toward(pace)
                .below(under, climb)
                .drive(rig, &mut pose);
            let at = pose.forward(rig).positions;
            let hips = at[feet[0]];
            let [left, right] = [contacts[0], contacts[1]].map(|limb| at[sole(limb)] - hips);
            wide = [wide[0].min(left.z), wide[1].max(left.z)];
            apart = apart.max((left.z - right.z).abs());
            nose = at[feet[1]].y - hips.y;
        }
        (wide[1] - wide[0], apart, nose)
    };
    let (rest, fast) = (swing(0.0, 0.0, 0.0), swing(2.5, 0.0, 0.0));
    assert!(rest.0 * 3.0 < fast.0, "{rest:?} at rest, {fast:?} fast");
    assert!(fast.1 > fast.0 * 0.8, "by turns: {fast:?}");
    let (down, up) = (swing(1.0, 1.0, -1.0), swing(1.0, 1.0, 1.0));
    assert!(down.1 < down.0 * 0.1, "both at once: {down:?}");
    assert!(down.2 < 0.0 && up.2 > 0.0, "{down:?} down, {up:?} up");
}

/// A paddling foot reaches under the level ground a host hands over for want of
/// another: nothing bends its toes up there, as it does a walking bird's.
#[test]
fn a_paddling_foot_knows_no_ground() {
    for name in ["duck", "flamingo"] {
        let avatar = built(name, Traits::default());
        let rig = &avatar.rig;
        let [mut over, mut without] = [Driver::seeded(7), Driver::seeded(7)];
        for frame in 0..240 {
            let inputs = Inputs {
                delta: STEP,
                velocity: Vec3::Z * 2.5,
                swimming: true,
                ..Inputs::default()
            };
            let over = over.drive(rig, &inputs, level_ground).expect("posed");
            let without = without.drive(rig, &inputs, |_| None).expect("posed");
            for (a, b) in over.pose.rotations.iter().zip(&without.pose.rotations) {
                assert!(a.angle_between(*b) < 1e-3, "{name}, frame {frame}");
            }
        }
    }
}

/// What a bird is asked for through one frame of [`story`].
struct Asked {
    does: &'static str,
    swims: bool,
    /// Ahead and up, in metres a second.
    goes: [f32; 2],
    under: f32,
    flies: Option<FlightMode>,
}

/// Off the shore, down and up again, ashore, away, down on the water and off it.
fn story(t: f32) -> Asked {
    let on = |does, swims, goes, under, flies| Asked {
        does,
        swims,
        goes,
        under,
        flies,
    };
    match t {
        t if t < 1.0 => on("stands", false, [0.0, 0.0], 0.0, None),
        t if t < 2.0 => on("walks", false, [0.4, 0.0], 0.0, None),
        t if t < 3.0 => on("floats off", true, [0.4, 0.0], 0.0, None),
        t if t < 4.0 => on("swims on", true, [2.0, 0.0], 0.0, None),
        t if t < 5.5 => on("dives", true, [0.8, -0.8], ((t - 4.0) * 2.0).min(1.0), None),
        t if t < 6.0 => on("comes up", true, [0.8, 0.8], 1.0 - (t - 5.5) * 2.0, None),
        t if t < 7.0 => on("lies still", true, [0.0, 0.0], 0.0, None),
        t if t < 8.0 => on("wades out", false, [0.4, 0.0], 0.0, None),
        t if t < 8.8 => on(
            "takes off",
            false,
            [1.0, 1.0],
            0.0,
            Some(FlightMode::Takeoff),
        ),
        t if t < 10.0 => on("flies", false, [3.0, 0.0], 0.0, Some(FlightMode::Flap)),
        t if t < 10.5 => on("flares", false, [1.0, -0.5], 0.0, Some(FlightMode::Flare)),
        t if t < 12.0 => on("comes down on it", true, [0.6, 0.0], 0.0, None),
        _ => on(
            "takes off from it",
            false,
            [1.0, 1.0],
            0.0,
            Some(FlightMode::Takeoff),
        ),
    }
}

/// How far the joint of `rig` that moves furthest in a frame goes, by what the
/// body does, in metres.
fn strides(rig: &Rig) -> Vec<(&'static str, f32)> {
    let mut driver = Driver::seeded(7);
    let mut last: Option<Vec<Vec3>> = None;
    let mut most: Vec<(&'static str, f32)> = Vec::new();
    for frame in 0..780 {
        let asked = story(frame as f32 * STEP);
        let inputs = Inputs {
            delta: STEP,
            velocity: Vec3::new(0.0, asked.goes[1], asked.goes[0]),
            swimming: asked.swims,
            under: asked.under,
            flight: asked.flies.map(Flight::new),
            ..Inputs::default()
        };
        // The level ground in the water as well: what the adapter hands over for
        // a body whose host names none.
        let driven = driver.drive(rig, &inputs, level_ground);
        let at = driven.expect("a bird is posed").pose.forward(rig).positions;
        if let Some(last) = &last {
            let far = at
                .iter()
                .zip(last)
                .map(|(now, was)| now.distance(*was))
                .fold(0.0, f32::max);
            match most.last_mut() {
                Some((does, so_far)) if *does == asked.does => *so_far = so_far.max(far),
                _ => most.push((asked.does, far)),
            }
        }
        last = Some(at);
    }
    most
}

/// Measured against the same bird's own wing beat as it takes off, which is the
/// fastest thing it does: in the water and at its edge nothing moves at more than
/// [`WET`] of that, and a wing that folds as the bird comes down no faster than it
/// beats, give or take where in its beat it leaves.
#[test]
fn a_bird_goes_in_and_out_of_the_water_without_a_jump() {
    const WET: f32 = 0.65;
    let mut wrong = Vec::new();
    for bird in birds() {
        let most = strides(&bird.avatar.rig);
        let beats = most
            .iter()
            .find(|(does, _)| *does == "takes off")
            .expect("it takes off")
            .1;
        println!(
            "{}: {:.2?}",
            bird.what,
            most.iter()
                .map(|(does, far)| (*does, far / beats))
                .collect::<Vec<_>>()
        );
        for (does, far) in most {
            let share = far / beats;
            let bound = match does {
                "floats off" | "swims on" | "dives" | "comes up" | "lies still" | "wades out" => {
                    WET
                }
                "comes down on it" | "takes off from it" => 1.2,
                _ => continue,
            };
            if share > bound {
                wrong.push(format!("{} {does}: {share:.2} of its beat", bird.what));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// It looks about as it lies there, as it does standing.
#[test]
fn a_bird_afloat_looks_about() {
    let avatar = built("duck", Traits::default());
    let rig = &avatar.rig;
    let head = rig.in_zone(Zone::Head)[0];
    let turns = |under: f32| {
        let mut driver = Driver::seeded(7);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        for _ in 0..600 {
            let inputs = Inputs {
                delta: STEP,
                swimming: true,
                under,
                ..Inputs::default()
            };
            let driven = driver.drive(rig, &inputs, |_| None).expect("it is posed");
            let ahead = driven.pose.forward(rig).rotations[head] * Vec3::Z;
            least = least.min(ahead.x);
            most = most.max(ahead.x);
        }
        most - least
    };
    assert!(turns(0.0) > 0.5, "{}", turns(0.0));
    assert!(turns(1.0) < 0.1, "{}", turns(1.0));
}
