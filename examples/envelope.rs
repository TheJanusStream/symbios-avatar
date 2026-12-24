//! Where each axis of a beast stops building, measured.
//!
//! The exploration envelope stretches every shape axis [`EXPLORE`]x past its
//! conservative range, and the one contract that cannot bend is that a
//! sanitised record always builds. This walks each axis from its default
//! toward each envelope end, one at a time with everything else at default,
//! and bisects the last value that [`Avatar::build`] accepts: the measured
//! wall the envelope must stay inside. It then rolls a run of seeds and
//! reports every one that fails to build, which is what catches the walls
//! axes only hit in pairs; `--pairs` tries every two axes at their ends.
//!
//! People have no walls: their body is the measured figure's, whose triangles
//! are the same in every shape.
//!
//! [`EXPLORE`]: symbios_avatar::plan::EXPLORE

use symbios_avatar::{Archetype, Avatar, AvatarRecord, QuadrupedParams, plan::explore_range};

/// How finely the boundary is bisected, in halvings of the span.
const BISECTIONS: usize = 12;

/// How many rolled seeds the run at the end walks.
const ROLLS: i64 = 400;

/// How a sweep writes one axis into a record.
type Setter = Box<dyn Fn(&mut AvatarRecord, f32)>;

/// One axis to sweep: name, default, envelope, and how to set it.
type Axis = (&'static str, f32, (f32, f32), Setter);

/// Wraps a quadruped-plan field write.
fn hoof(set: fn(&mut QuadrupedParams, f32)) -> Setter {
    Box::new(move |record, value| {
        if let Archetype::Quadruped(params) = &mut record.archetype {
            set(params, value);
        }
    })
}

/// The default beast.
fn beast() -> AvatarRecord {
    AvatarRecord::new("Sweep", Archetype::Quadruped(QuadrupedParams::default()))
}

fn main() {
    let signed = explore_range(0.0, (-1.0, 1.0));
    let axes: Vec<Axis> = vec![
        (
            "height",
            0.58,
            explore_range(0.58, (0.25, 1.8)),
            hoof(|p, v| p.height = v),
        ),
        ("bodyLength", 0.0, signed, hoof(|p, v| p.body_length = v)),
        ("legLength", 0.0, signed, hoof(|p, v| p.leg_length = v)),
        ("neckLength", 0.0, signed, hoof(|p, v| p.neck_length = v)),
        ("headSize", 0.0, signed, hoof(|p, v| p.head_size = v)),
        ("tailLength", 0.0, signed, hoof(|p, v| p.tail_length = v)),
        // The six the families brought (#366).
        (
            "muzzleLength",
            0.0,
            signed,
            hoof(|p, v| p.muzzle_length = v),
        ),
        ("stance", 0.0, signed, hoof(|p, v| p.stance = v)),
        (
            "neckCarriage",
            0.0,
            signed,
            hoof(|p, v| p.neck_carriage = v),
        ),
        (
            "tailCarriage",
            0.0,
            signed,
            hoof(|p, v| p.tail_carriage = v),
        ),
        ("chestDepth", 0.0, signed, hoof(|p, v| p.chest_depth = v)),
        ("appeal", 0.0, signed, hoof(|p, v| p.appeal = v)),
        // The head's (#367).
        (
            "muzzleBreadth",
            0.0,
            signed,
            hoof(|p, v| p.muzzle_breadth = v),
        ),
        ("stop", 0.0, signed, hoof(|p, v| p.stop = v)),
        ("eyeSet", 0.0, signed, hoof(|p, v| p.eye_set = v)),
        ("earSize", 0.0, signed, hoof(|p, v| p.ear_size = v)),
        ("earPoint", 0.0, signed, hoof(|p, v| p.ear_point = v)),
        ("earCarriage", 0.0, signed, hoof(|p, v| p.ear_carriage = v)),
        ("whiskers", 0.0, signed, hoof(|p, v| p.whiskers = v)),
        // And the composites a beast reads since `build` and `muscle` retired
        // into them (#178).
        (
            "mass",
            0.0,
            signed,
            Box::new(|record: &mut AvatarRecord, value| record.composites.mass = value),
        ),
        (
            "bodyFat",
            symbios_avatar::plan::DEFAULT_BODY_FAT,
            symbios_avatar::plan::BODY_FAT_RANGE,
            Box::new(|record: &mut AvatarRecord, value| record.composites.body_fat = value),
        ),
    ];
    let probe = |set: &dyn Fn(&mut AvatarRecord, f32), value: f32| -> bool {
        let mut record = beast();
        set(&mut record, value);
        record.sanitize();
        Avatar::build(&record).is_some()
    };

    println!("axis walls: everything else at default");
    let mut walled = 0;
    for (name, default, envelope, set) in &axes {
        for (end, label) in [(envelope.0, "low"), (envelope.1, "high")] {
            if probe(&**set, end) {
                println!("  {name:>16} {label:<4} end {end:+.3} builds");
                continue;
            }
            let (mut good, mut bad) = (*default, end);
            assert!(
                probe(&**set, good),
                "{name}: the default itself does not build"
            );
            for _ in 0..BISECTIONS {
                let middle = 0.5 * (good + bad);
                if probe(&**set, middle) {
                    good = middle;
                } else {
                    bad = middle;
                }
            }
            walled += 1;
            println!("  {name:>16} {label:<4} end {end:+.3} WALL at {good:+.3}");
        }
    }

    // Two axes at their far corners together, which is where walls hide from
    // single-axis sweeps: the seed sweep only reaches a corner when two
    // wildcards land in one body.
    if std::env::args().any(|arg| arg == "--pairs") {
        println!("\npairwise corners that fail to build:");
        let mut failed = 0;
        for first in 0..axes.len() {
            for second in (first + 1)..axes.len() {
                let (a_name, _, a_env, a_set) = &axes[first];
                let (b_name, _, b_env, b_set) = &axes[second];
                for a_end in [a_env.0, a_env.1] {
                    for b_end in [b_env.0, b_env.1] {
                        let mut record = beast();
                        a_set(&mut record, a_end);
                        b_set(&mut record, b_end);
                        record.sanitize();
                        if Avatar::build(&record).is_none() {
                            failed += 1;
                            println!("  {a_name} {a_end:+.2} with {b_name} {b_end:+.2}");
                        }
                    }
                }
            }
        }
        println!("{failed} failing pair corners");
    }

    println!("\nrolled seeds that fail to build:");
    let mut broken = 0;
    for seed in 0..ROLLS {
        let mut record = beast();
        record.reroll(seed);
        if Avatar::build(&record).is_none() {
            broken += 1;
            let stage = match symbios_avatar::build_cage(
                &record.skeleton(),
                &symbios_avatar::CageConfig::default(),
            ) {
                Err(error) => format!("cage: {error}"),
                Ok(_) => "past the cage".to_string(),
            };
            println!("  seed {seed}: {stage}\n    {:?}", record.archetype);
        }
    }
    println!("{broken} of {ROLLS} seeds fail; {walled} axis ends walled");
}
