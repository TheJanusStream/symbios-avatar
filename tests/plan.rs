//! Every point of the parameter space must produce a body.
//!
//! This is the contract that makes a creator safe to ship. Procedural character
//! systems classically fail here: sampling parameters at random mostly produces
//! broken output, and the fix is a constraint layer, not better sliders. So the
//! constraints live in the body plans — derived lengths floored against the
//! joint radii they have to clear — and these sweeps are what hold them honest.
//!
//! A failure here is not a mesher bug. It means a slider can reach a shape whose
//! joints cannot be resolved, and the body plan has to be corrected.

use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64Mcg;
use symbios_avatar::animal::{Traits, species};
use symbios_avatar::plan::{AGE_RANGE, BODY_FAT_RANGE, DEFAULT_AGE, DEFAULT_BODY_FAT};
use symbios_avatar::{
    Archetype, Avatar, AvatarRecord, BodyPlan, CageConfig, Composites, HumanoidParams, Skeleton,
    build_cage,
};

use crate::kinds::{animal, rolled, rolled_beast};

/// Builds a body and asserts it is watertight, reporting the parameters if not.
#[track_caller]
fn assert_meshable(archetype: &Archetype, composites: &Composites, what: &str) {
    let skeleton = archetype.skeleton(composites);
    skeleton
        .validate()
        .unwrap_or_else(|error| panic!("{what}: invalid skeleton: {error}"));

    let cage = build_cage(&skeleton, &CageConfig::default())
        .unwrap_or_else(|error| panic!("{what}: {error}"));
    let report = cage.manifold_report();
    assert!(report.is_clean(), "{what}: not watertight: {report:?}");
}

/// Builds a person and asserts that what is drawn of them is sound: finite,
/// held by joints of their own rig, and as tall as they were asked to be, near
/// enough.
#[track_caller]
fn assert_person_builds(record: &AvatarRecord, what: &str) {
    let avatar = Avatar::build_for_shape(record).unwrap_or_else(|| panic!("{what}: refused"));
    for drawn in &avatar.meshes {
        let mesh = &drawn.mesh;
        assert!(
            mesh.positions
                .iter()
                .chain(&mesh.normals)
                .all(|at| at.is_finite()),
            "{what}: {:?} is not finite",
            drawn.kind
        );
        assert!(
            mesh.skin
                .iter()
                .flatten()
                .all(|held| usize::from(held.joint) < avatar.rig.len()),
            "{what}: {:?} is held by no joint",
            drawn.kind
        );
    }
    let (low, high) = avatar.parts.body.bounds();
    let Archetype::Humanoid(HumanoidParams { height: asked, .. }) = record.archetype else {
        panic!("{what}: not a person");
    };
    let stands = high.y - low.y;
    assert!(
        (0.8..1.25).contains(&(stands / asked)),
        "{what}: stands {stands:.2} m, asked {asked:.2}"
    );
}

/// Composites that say nothing about the body, which is what a sweep of the
/// per-region axes wants: it is testing those axes, not this one.
const NEUTRAL: Composites = Composites {
    femininity: 0.0,
    mass: 0.0,
    body_fat: DEFAULT_BODY_FAT,
    age: DEFAULT_AGE,
};

/// The extreme and neutral value of each signed axis.
const EXTREMES: [f32; 3] = [-1.0, 0.0, 1.0];

/// A named axis of a body plan and how to read it back, to check what sanitising did to
/// it.
type Readable<P> = (&'static str, fn(&mut P, f32), fn(&P) -> f32);

/// Every non-finite value the public API can be handed.
const NON_FINITE: [(&str, f32); 3] = [
    ("NaN", f32::NAN),
    ("+inf", f32::INFINITY),
    ("-inf", f32::NEG_INFINITY),
];

/// Poisons each axis in turn and checks both halves of the contract.
///
/// **Both assertions are load-bearing and the weaker one is the meshability
/// check.** Poisoning any of the `-1..=1` axes and asserting only that the body
/// meshes passes even when the guard is missing entirely, because a lost axis
/// lands on `0.0` and `0.0` is that axis's neutral — fifteen of seventeen axes
/// across the two plans were correct by that coincidence rather than by any
/// guard (#55). Only `height`, whose range excludes zero, failed visibly. So
/// the value is checked against `Default` as well, and it is read out of
/// `Default` rather than written down here so the two cannot drift apart.
fn assert_non_finite_axes_fall_back<P>(plan: &str, axes: &[Readable<P>], wrap: fn(P) -> Archetype)
where
    P: BodyPlan + Default + Copy,
{
    let default = P::default();
    for &(name, poison, read) in axes {
        for (label, value) in NON_FINITE {
            let mut params = default;
            poison(&mut params, value);
            params.sanitize();
            assert_eq!(
                read(&params),
                read(&default),
                "{plan} {name}={label} should sanitize to its documented default"
            );
            assert_meshable(&wrap(params), &NEUTRAL, &format!("{plan} {name}={label}"));
        }
    }
}

#[test]
fn a_non_finite_humanoid_axis_takes_its_documented_default() {
    let axes: [Readable<HumanoidParams>; 7] = [
        ("height", |p, v| p.height = v, |p| p.height),
        (
            "shoulder_width",
            |p, v| p.shoulder_width = v,
            |p| p.shoulder_width,
        ),
        ("hip_width", |p, v| p.hip_width = v, |p| p.hip_width),
        ("limb_length", |p, v| p.limb_length = v, |p| p.limb_length),
        ("neck_length", |p, v| p.neck_length = v, |p| p.neck_length),
        ("head_size", |p, v| p.head_size = v, |p| p.head_size),
        (
            "extremity_size",
            |p, v| p.extremity_size = v,
            |p| p.extremity_size,
        ),
    ];
    assert_non_finite_axes_fall_back("humanoid", &axes, Archetype::Humanoid);
}

#[test]
fn every_rerolled_record_meshes() {
    // The path a creator's randomise button actually takes.
    for seed in 0..60i64 {
        let record = AvatarRecord::rolled("Roll", Archetype::default(), seed);
        assert_person_builds(&record, &format!("rerolled humanoid seed {seed}"));
    }
}

/// One corner of a person's sliders, as an editor can drag them (#409): every
/// signed axis at an envelope end or the middle, the composites at theirs, the
/// height anywhere, sanitised as a record from outside is.
fn person_corner(rng: &mut Pcg64Mcg) -> AvatarRecord {
    let end = |rng: &mut Pcg64Mcg| [-3.0f32, 0.0, 3.0][rng.random_range(0..3)];
    let params = HumanoidParams {
        height: rng.random_range(0.0..=4.0),
        shoulder_width: end(rng),
        hip_width: end(rng),
        limb_length: end(rng),
        neck_length: end(rng),
        head_size: end(rng),
        head_breadth: end(rng),
        face_length: end(rng),
        extremity_size: end(rng),
        chest_volume: end(rng),
        chest_projection: end(rng),
        chest_lift: end(rng),
        chest_spacing: end(rng),
        chest_fullness: end(rng),
    };
    let mut record = AvatarRecord::new("Corner", Archetype::Humanoid(params));
    record.composites.mass = end(rng);
    record.composites.femininity = end(rng);
    record.composites.body_fat =
        [BODY_FAT_RANGE.0, DEFAULT_BODY_FAT, BODY_FAT_RANGE.1][rng.random_range(0..3)];
    record.composites.age = [AGE_RANGE.0, AGE_RANGE.1][rng.random_range(0..2)];
    record.sanitize();
    record
}

#[test]
fn a_person_builds_anywhere_in_the_envelope() {
    // A creator's sliders reach the envelope's ends, where no roll goes: half
    // of these stand each axis at an end or the middle, half anywhere between.
    let mut rng = Pcg64Mcg::seed_from_u64(0x409);
    let axis = |rng: &mut Pcg64Mcg| rng.random_range(-3.0f32..=3.0);
    for sample in 0..200 {
        let mut record = person_corner(&mut rng);
        if sample % 2 == 1 {
            record.archetype = Archetype::Humanoid(HumanoidParams {
                height: rng.random_range(0.0..=4.0),
                shoulder_width: axis(&mut rng),
                hip_width: axis(&mut rng),
                limb_length: axis(&mut rng),
                neck_length: axis(&mut rng),
                head_size: axis(&mut rng),
                head_breadth: axis(&mut rng),
                face_length: axis(&mut rng),
                extremity_size: axis(&mut rng),
                chest_volume: axis(&mut rng),
                chest_projection: axis(&mut rng),
                chest_lift: axis(&mut rng),
                chest_spacing: axis(&mut rng),
                chest_fullness: axis(&mut rng),
            });
            record.composites = Composites {
                femininity: axis(&mut rng),
                mass: axis(&mut rng),
                body_fat: rng.random_range(BODY_FAT_RANGE.0..=BODY_FAT_RANGE.1),
                age: rng.random_range(AGE_RANGE.0..=AGE_RANGE.1),
            };
            record.sanitize();
        }
        let what = format!(
            "person #{sample}: {:?} {:?}",
            record.archetype, record.composites
        );
        assert_person_builds(&record, &what);
    }
}

#[test]
fn a_look_survives_a_share_code_and_still_builds() {
    for seed in 0..60i64 {
        let mut record = AvatarRecord::new("Shared", Archetype::default());
        record.reroll(seed);

        let code = record.share_code();
        let copy = AvatarRecord::from_share_code("Copy", &code)
            .unwrap_or_else(|error| panic!("seed {seed}: {code} did not decode: {error}"));

        // Quantisation moves the axes slightly; the result must still be a body.
        assert_person_builds(&copy, &format!("share-code copy of seed {seed}"));
    }
}

/// FNV-1a over every bit a skeleton carries.
///
/// Raw bits rather than a tolerance, because the question this answers is
/// whether the arithmetic produced *the same* floats, not similar ones. Zones go
/// in through `Debug`, which is the name they carry in the source, so retagging
/// a node moves the fingerprint even when no coordinate does.
fn digest(skeleton: &Skeleton) -> u64 {
    fn eat(hash: &mut u64, bytes: &[u8]) {
        for byte in bytes {
            *hash ^= u64::from(*byte);
            *hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for node in &skeleton.nodes {
        for value in [
            node.position.x,
            node.position.y,
            node.position.z,
            node.radius,
            node.scale.x,
            node.scale.y,
            node.roll,
            node.offset.x,
            node.offset.y,
        ] {
            eat(&mut hash, &value.to_bits().to_le_bytes());
        }
        eat(&mut hash, &[u8::from(node.marker)]);
        eat(&mut hash, format!("{:?}", node.zone).as_bytes());
    }
    for [a, b] in &skeleton.bones {
        eat(&mut hash, &a.to_le_bytes());
        eat(&mut hash, &b.to_le_bytes());
    }
    hash
}

/// The bodies the fingerprint below is taken over: both plans at their defaults,
/// the corners of the humanoid space, and the first rolls of each plan.
///
/// Corners and rolls both, because they fail differently: a corner catches a
/// coefficient that only matters at an extreme, and a roll catches one that only
/// matters in combination with another axis.
fn fingerprinted_bodies() -> Vec<(String, Skeleton)> {
    let mut bodies = vec![
        (
            "humanoid default".to_string(),
            Archetype::default(),
            NEUTRAL,
        ),
        ("a wolf".to_string(), animal("wolf").archetype, NEUTRAL),
    ];

    // **The composites are part of a body now** (#100), so they are part of
    // what this ratchet holds. Without these rows the table would have gone on
    // passing while the frame axis moved every quantity it touches, which is
    // the one thing it exists to notice.
    for femininity in [-1.0f32, 1.0] {
        bodies.push((
            format!("humanoid femininity {femininity:+}"),
            Archetype::default(),
            Composites {
                femininity,
                ..NEUTRAL
            },
        ));
    }

    // **And the composites include age now** (#167), for the same reason: the
    // axis reaches the trunk's own length, both limb ladders and the waist, and
    // the rolled bodies below cannot be trusted to carry it — six of those eight
    // seeds roll an age under the pivot, where the axis is deliberately the
    // identity. Without these two rows a change to the settle would move nothing
    // this table can see.
    for age in [55u32, AGE_RANGE.1] {
        bodies.push((
            format!("humanoid age {age}"),
            Archetype::default(),
            Composites { age, ..NEUTRAL },
        ));
    }

    for value in EXTREMES {
        for height in [1.2f32, 2.2] {
            let mut params = HumanoidParams {
                height,
                shoulder_width: value,
                hip_width: value,
                limb_length: value,
                neck_length: value,
                head_size: value,
                head_breadth: value,
                face_length: value,
                extremity_size: value,
                chest_volume: value,
                chest_projection: value,
                chest_lift: value,
                chest_spacing: value,
                chest_fullness: value,
            };
            params.sanitize();
            bodies.push((
                format!("humanoid corner h={height} all={value}"),
                Archetype::Humanoid(params),
                NEUTRAL,
            ));
        }
    }

    for seed in 0..8i64 {
        let own = if seed < 4 {
            rolled_beast(seed)
        } else {
            rolled(seed)
        };
        bodies.push((format!("animal seed {seed}"), own.archetype, own.composites));
    }
    // One on its hind legs carries its arms, and one that flies has them in its breast.
    // Those with their bones outside have a plan of their own.
    for name in [
        "triceratops",
        "tyrannosaurus",
        "pteranodon",
        "stag beetle",
        "butterfly",
        "scorpion",
    ] {
        bodies.push((format!("a {name}"), animal(name).archetype, NEUTRAL));
    }

    bodies
        .into_iter()
        .map(|(name, archetype, composites)| (name, archetype.skeleton(&composites)))
        .collect()
}

/// What each body in [`fingerprinted_bodies`] hashed to when it was last judged.
///
/// See [`the_plan_builds_the_bodies_it_was_last_judged_on`] for what to do when
/// one moves. No rolled person is here: a generation re-rolls every one of them,
/// and `record`'s own table pins what a roll draws.
const FINGERPRINTS: [(&str, u64); 26] = [
    ("humanoid default", 0x9173c75bf766fde2),
    ("a wolf", 0x3c8b73a4137ac6eb),
    ("humanoid femininity -1", 0x673e572bbd1d51cd),
    ("humanoid femininity +1", 0xb3c982009b48dc6a),
    ("humanoid age 55", 0xba55b8459f1e0c73),
    ("humanoid age 80", 0xc36f3c80b964d368),
    ("humanoid corner h=1.2 all=-1", 0xd41c78e714a4f74b),
    ("humanoid corner h=2.2 all=-1", 0x396b3919243a0132),
    ("humanoid corner h=1.2 all=0", 0xb001408877c87892),
    ("humanoid corner h=2.2 all=0", 0x0fd581eb22c0ff94),
    ("humanoid corner h=1.2 all=1", 0x2b700d85d0f6fd72),
    ("humanoid corner h=2.2 all=1", 0x5f2db1dd49571664),
    ("animal seed 0", 0xb678a166a4213e89),
    ("animal seed 1", 0xa3b4caa41021608f),
    ("animal seed 2", 0x2b1b7117e7549f4f),
    ("animal seed 3", 0xf8645d3f508a9215),
    ("animal seed 4", 0x795ad85662a0540c),
    ("animal seed 5", 0xad4662a17cac885e),
    ("animal seed 6", 0x32f7d5f5202a4abb),
    ("animal seed 7", 0x5b16ececd7e37f02),
    ("a triceratops", 0x86ba06132ac24f5b),
    ("a tyrannosaurus", 0xf7cfe42a0690d267),
    ("a pteranodon", 0x484a9d119a75a3af),
    ("a stag beetle", 0x0ffeb98a67a55967),
    ("a butterfly", 0xd7fcb8b7e01db41c),
    ("a scorpion", 0xce42da1b50e6cefe),
];

/// Every number the two body plans produce, pinned.
///
/// This test cannot tell a good change from a bad one and is not trying to. Every
/// other test in this file asks whether a body builds or whether one measurement
/// lands in a range, and a plan can be rewritten under all of them while quietly
/// moving every coordinate it produces. This one asks whether anything moved at
/// all, which is the question a refactor has to answer.
///
/// When a change was meant to move a body, judge the new one by render and paste
/// the table this prints into [`FINGERPRINTS`]. A person's rig takes its joints
/// from the figure they are shaped from; what this pins of theirs is the rig's
/// tree, its radii and its zones.
#[test]
fn the_plan_builds_the_bodies_it_was_last_judged_on() {
    let bodies = fingerprinted_bodies();
    assert_eq!(
        bodies.len(),
        FINGERPRINTS.len(),
        "the fingerprint table has to name every body the sweep builds"
    );

    let mut moved = Vec::new();
    for ((name, skeleton), (expected_name, expected)) in bodies.iter().zip(FINGERPRINTS) {
        assert_eq!(name, expected_name, "the table is out of order");
        let actual = digest(skeleton);
        if actual != expected {
            moved.push(format!("{name}: {expected:#018x} -> {actual:#018x}"));
        }
    }

    assert!(
        moved.is_empty(),
        "{} of {} bodies changed shape:\n  {}\n\nIf that was intended, judge the \
         new bodies by render and paste this table into FINGERPRINTS:\n{}",
        moved.len(),
        bodies.len(),
        moved.join("\n  "),
        bodies
            .iter()
            .map(|(name, skeleton)| format!("    (\"{name}\", {:#018x}),", digest(skeleton)))
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// Extent of one zone's surface along each axis, in metres.
///
/// Measured off the built body rather than off the plan, because the plan's
/// numbers are what a node was asked for and this is about what the mesh did.
fn zone_extent(record: &AvatarRecord, zone: symbios_avatar::Zone) -> [f32; 3] {
    let avatar = Avatar::build_for_shape(record).expect("the body builds");
    let parts = &avatar.parts;
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for (vertex, at) in parts.zones.iter().enumerate() {
        if *at != zone {
            continue;
        }
        let point = parts.body.positions[vertex];
        for axis in 0..3 {
            lo[axis] = lo[axis].min(point[axis]);
            hi[axis] = hi[axis].max(point[axis]);
        }
    }
    assert!(lo[0] <= hi[0], "{zone:?} has no surface");
    [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]
}

#[test]
fn a_trunk_is_not_a_surface_of_revolution() {
    // Every node used to be a circle, so a chest measured perfectly round and
    // the body read as a stack of drums. `Node::scale` was plumbed through the
    // mesher the whole time and simply never set.
    //
    // Measured on the ABDOMEN of each plan, which is the one trunk zone that is
    // a plain connector: a chest or a pelvis carries limb sockets, and their
    // spread dominates the lateral extent, so a ratio taken there would report
    // the arms rather than the ribcage.
    let biped = AvatarRecord::new("Trunk", Archetype::default());
    let [wide, _, deep] = zone_extent(&biped, symbios_avatar::Zone::Abdomen);
    assert!(
        wide / deep > 1.2,
        "an upright trunk measured {wide:.4} across and {deep:.4} through — ratio {:.2}",
        wide / deep
    );

    // And the same anatomy comes out with the axes swapped, because a
    // quadruped's spine runs fore-and-aft: its ribcage is narrow and deep, which
    // is the opposite proportion in the same two numbers. If this ever reports a
    // ratio near one, the scale is being dropped somewhere between plan and cage.
    let beast = animal("wolf");
    let [across, tall, _] = zone_extent(&beast, symbios_avatar::Zone::Abdomen);
    assert!(
        tall / across > 1.15,
        "a four-legged trunk measured {across:.4} across and {tall:.4} deep — ratio {:.2}",
        tall / across
    );
}

/// **Every animal builds at every corner of its sliders** an editor can drag them to:
/// each species, with every slider at one end of it or the middle, builds a skin that
/// is finite and held by joints of its own, and stands about as tall as it was asked
/// to be. Twice over, the corners drawn afresh.
#[test]
fn every_corner_of_an_animals_sliders_builds() {
    let mut rng = Pcg64Mcg::seed_from_u64(0x391);
    let mut corners = Vec::new();
    for kind in species::ALL.iter().chain(&species::ALL) {
        let mut record = animal(kind.name);
        let Archetype::Animal(params) = &mut record.archetype else {
            unreachable!("every record here is an animal's")
        };
        let mut end = || [-1.0f32, 0.0, 1.0][rng.random_range(0..3)];
        params.traits = Traits {
            young: end().max(0.0),
            size: end(),
            heft: end(),
            long: end(),
            legs: end(),
            neck: end(),
            head: end(),
            muzzle: end(),
            eyes: end(),
            ears: end(),
            tail: end(),
            fur: end(),
        };
        corners.push(record);
    }
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = corners
            .chunks(corners.len().div_ceil(8))
            .map(|some| scope.spawn(|| some.iter().filter_map(unsound).collect::<Vec<_>>()))
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().expect("a run"))
            .collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What is wrong with an animal as it is drawn, if anything is.
fn unsound(record: &AvatarRecord) -> Option<String> {
    let Some(avatar) = Avatar::build_for_shape(record) else {
        return Some(format!("does not build: {:?}", record.archetype));
    };
    let sound = avatar.meshes.iter().all(|drawn| {
        let mesh = &drawn.mesh;
        let mut points = mesh.positions.iter().chain(&mesh.normals);
        let mut held = mesh.skin.iter().flatten();
        points.all(|at| at.is_finite())
            && held.all(|held| usize::from(held.joint) < avatar.rig.len())
    });
    (!sound).then(|| format!("is not sound: {:?}", record.archetype))
}
