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
use symbios_avatar::plan::{AGE_RANGE, BODY_FAT_RANGE, DEFAULT_AGE, DEFAULT_BODY_FAT, Family};
use symbios_avatar::{
    Archetype, Avatar, AvatarRecord, BODY_SUBDIVISIONS, BodyPlan, CageConfig, Composites,
    HumanoidParams, Limb, QuadrupedParams, Skeleton, Vec3, WingedFamily, WingedParams, Zone,
    build_body, build_cage,
};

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

/// A named axis of a body plan, so each can be driven to its extremes in turn.
type Axis<P> = (&'static str, fn(&mut P, f32));

/// A named axis that can also be read back, to check what sanitising did to it.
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
fn a_non_finite_quadruped_axis_takes_its_documented_default() {
    let axes: [Readable<QuadrupedParams>; 12] = [
        ("height", |p, v| p.height = v, |p| p.height),
        ("body_length", |p, v| p.body_length = v, |p| p.body_length),
        ("leg_length", |p, v| p.leg_length = v, |p| p.leg_length),
        ("neck_length", |p, v| p.neck_length = v, |p| p.neck_length),
        ("head_size", |p, v| p.head_size = v, |p| p.head_size),
        ("tail_length", |p, v| p.tail_length = v, |p| p.tail_length),
        (
            "muzzle_length",
            |p, v| p.muzzle_length = v,
            |p| p.muzzle_length,
        ),
        ("stance", |p, v| p.stance = v, |p| p.stance),
        (
            "neck_carriage",
            |p, v| p.neck_carriage = v,
            |p| p.neck_carriage,
        ),
        (
            "tail_carriage",
            |p, v| p.tail_carriage = v,
            |p| p.tail_carriage,
        ),
        ("chest_depth", |p, v| p.chest_depth = v, |p| p.chest_depth),
        ("appeal", |p, v| p.appeal = v, |p| p.appeal),
    ];
    assert_non_finite_axes_fall_back("quadruped", &axes, Archetype::Quadruped);
}

#[test]
fn every_quadruped_axis_meshes_at_its_extremes() {
    // The envelope's ends as well as ±1 (#366): a roll's wildcard reaches
    // them, and every saturation and floor the families brought is written
    // for them.
    let heights = [0.25f32, 0.58, 1.8];
    let axes: [Axis<QuadrupedParams>; 11] = [
        ("body_length", |p, v| p.body_length = v),
        ("leg_length", |p, v| p.leg_length = v),
        ("neck_length", |p, v| p.neck_length = v),
        ("head_size", |p, v| p.head_size = v),
        ("tail_length", |p, v| p.tail_length = v),
        ("muzzle_length", |p, v| p.muzzle_length = v),
        ("stance", |p, v| p.stance = v),
        ("neck_carriage", |p, v| p.neck_carriage = v),
        ("tail_carriage", |p, v| p.tail_carriage = v),
        ("chest_depth", |p, v| p.chest_depth = v),
        ("appeal", |p, v| p.appeal = v),
    ];

    for height in heights {
        for (name, apply) in axes {
            for value in [-3.0f32, -1.0, 0.0, 1.0, 3.0] {
                let mut params = QuadrupedParams {
                    height,
                    ..Default::default()
                };
                apply(&mut params, value);
                params.sanitize();
                // Compounded with the girth at the same end, as `build` and
                // `muscle` were before they retired into these (#178).
                let mut composites = Composites {
                    mass: value,
                    body_fat: DEFAULT_BODY_FAT + 0.15 * value,
                    ..NEUTRAL
                };
                composites.sanitize();
                assert_meshable(
                    &Archetype::Quadruped(params),
                    &composites,
                    &format!("quadruped h={height} {name}={value}"),
                );
            }
        }
    }
}

#[test]
fn random_quadrupeds_always_mesh() {
    let mut rng = Pcg64Mcg::seed_from_u64(0x4BEA_5700);
    for sample in 0..1500 {
        let mut params = QuadrupedParams {
            height: rng.random_range(0.25..=1.8),
            body_length: rng.random_range(-1.0..=1.0),
            leg_length: rng.random_range(-1.0..=1.0),
            neck_length: rng.random_range(-1.0..=1.0),
            head_size: rng.random_range(-1.0..=1.0),
            tail_length: rng.random_range(-1.0..=1.0),
            muzzle_length: rng.random_range(-1.0..=1.0),
            stance: rng.random_range(-1.0..=1.5),
            neck_carriage: rng.random_range(-1.0..=1.0),
            tail_carriage: rng.random_range(-1.0..=1.0),
            chest_depth: rng.random_range(-1.0..=1.0),
            appeal: rng.random_range(-1.0..=1.5),
            ..Default::default()
        };
        params.sanitize();
        let mut composites = Composites {
            mass: rng.random_range(-1.0..=1.0),
            body_fat: rng.random_range(BODY_FAT_RANGE.0..=BODY_FAT_RANGE.1),
            age: rng.random_range(AGE_RANGE.0..=AGE_RANGE.1),
            ..NEUTRAL
        };
        composites.sanitize();
        assert_meshable(
            &Archetype::Quadruped(params),
            &composites,
            &format!("random quadruped #{sample}: {params:?} {composites:?}"),
        );
    }
}

#[test]
fn the_composites_mesh_against_every_corner_of_a_quadruped() {
    // The humanoid's composite corner product (#161's rule) for the plan the
    // composites reach since #178: each end of `mass`, `bodyFat` and age
    // against every axis at once at each of its ends, at both ends of the
    // back's height. Mass and fat are the girth `build` and `muscle` were, so
    // the bodies to worry about are the old pair sweep's: a slight one on
    // long legs, a heavy one on short.
    for mass in [-3.0f32, 0.0, 3.0] {
        for body_fat in [BODY_FAT_RANGE.0, DEFAULT_BODY_FAT, BODY_FAT_RANGE.1] {
            for age in [AGE_RANGE.0, AGE_RANGE.1] {
                let composites = Composites {
                    mass,
                    body_fat,
                    age,
                    ..NEUTRAL
                };
                for value in [-3.0f32, -1.0, 0.0, 1.0, 3.0] {
                    for height in [0.25f32, 1.8] {
                        let mut params = QuadrupedParams {
                            height,
                            body_length: value,
                            leg_length: value,
                            neck_length: value,
                            head_size: value,
                            tail_length: value,
                            muzzle_length: value,
                            stance: value,
                            neck_carriage: value,
                            tail_carriage: value,
                            chest_depth: value,
                            appeal: value,
                            ..Default::default()
                        };
                        params.sanitize();
                        assert_meshable(
                            &Archetype::Quadruped(params),
                            &composites,
                            &format!(
                                "quadruped h={height} all={value} mass={mass} fat={body_fat} \
                                 age={age}"
                            ),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn every_rerolled_record_meshes() {
    // The path a creator's randomise button actually takes.
    for seed in 0..400i64 {
        if seed < 60 {
            let record = AvatarRecord::rolled("Roll", Archetype::default(), seed);
            assert_person_builds(&record, &format!("rerolled humanoid seed {seed}"));
        }

        let mut beast =
            AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
        beast.reroll(seed);
        assert_meshable(
            &beast.archetype,
            &beast.composites,
            &format!("rerolled quadruped seed {seed}"),
        );
    }
}

/// One corner of a beast's sliders, as an editor can drag them (#391): every
/// signed axis at an envelope end or the middle, the composites at theirs,
/// the height anywhere, sanitised as a record from outside is.
fn slider_corner(rng: &mut Pcg64Mcg) -> AvatarRecord {
    let end = |rng: &mut Pcg64Mcg| [-3.0f32, 0.0, 3.0][rng.random_range(0..3)];
    let families = [Family::Dog, Family::Cat, Family::Horse];
    let family = families[rng.random_range(0..3)];
    let hybrid = rng
        .random_bool(0.3)
        .then(|| families[rng.random_range(0..3)]);
    let params = QuadrupedParams {
        height: rng.random_range(0.0..=4.3),
        body_length: end(rng),
        leg_length: end(rng),
        neck_length: end(rng),
        head_size: end(rng),
        tail_length: end(rng),
        family,
        hybrid,
        blend: rng.random_range(0.0..=1.0),
        muzzle_length: end(rng),
        stance: end(rng),
        neck_carriage: end(rng),
        tail_carriage: end(rng),
        chest_depth: end(rng),
        appeal: end(rng),
        muzzle_breadth: end(rng),
        stop: end(rng),
        eye_set: end(rng),
        ..Default::default()
    };
    let mut record = AvatarRecord::new("Corner", Archetype::Quadruped(params));
    record.composites.mass = end(rng);
    record.composites.body_fat =
        [BODY_FAT_RANGE.0, DEFAULT_BODY_FAT, BODY_FAT_RANGE.1][rng.random_range(0..3)];
    record.composites.age = [AGE_RANGE.0, AGE_RANGE.1][rng.random_range(0..2)];
    record.sanitize();
    record
}

#[test]
fn every_corner_of_a_beasts_sliders_meshes() {
    // #391: an editor's sliders reach the envelope's ends, where no roll goes,
    // and about one corner in thirteen used to crowd a girdle's sockets off
    // its hull - 201 of the critic's 3,000 - so the viewer's host showed a
    // build-failed banner for a body its creator had only dragged sliders to.
    // A beast's skeleton now eases such a body until its cage meshes
    // (`QuadrupedParams::skeleton`); `examples/cornercensus` runs the long
    // census, and finds none in 70,000.
    let mut rng = Pcg64Mcg::seed_from_u64(0x391);
    for sample in 0..1000 {
        let record = slider_corner(&mut rng);
        assert_meshable(
            &record.archetype,
            &record.composites,
            &format!(
                "slider corner #{sample}: {:?} {:?}",
                record.archetype, record.composites
            ),
        );
    }
}

#[test]
fn the_worst_slider_corners_build_a_beast() {
    // #391's families of refusal, through the whole build: the cage is not
    // the only thing that has to take an eased body. #384's cat at the top of
    // the height's envelope and a fat kitten, whose chests bury their elbows'
    // sockets; a slight dog whose forechest is deeper than the run back to
    // its ribs; a foal's short thigh under a heavy croup.
    let cat = QuadrupedParams {
        family: Family::Cat,
        height: 4.24,
        chest_depth: 3.0,
        leg_length: -3.0,
        ..Default::default()
    };
    let kitten = QuadrupedParams {
        family: Family::Cat,
        leg_length: -3.0,
        chest_depth: 3.0,
        appeal: 3.0,
        body_length: -3.0,
        ..Default::default()
    };
    let dog = QuadrupedParams {
        height: 2.0,
        neck_length: 3.0,
        neck_carriage: 3.0,
        stance: 3.0,
        chest_depth: 3.0,
        ..Default::default()
    };
    let foal = QuadrupedParams {
        family: Family::Horse,
        height: 1.45,
        leg_length: -3.0,
        stance: -3.0,
        appeal: 3.0,
        ..Default::default()
    };
    let corners = [
        (cat, 0.0, DEFAULT_BODY_FAT, DEFAULT_AGE),
        (kitten, 3.0, BODY_FAT_RANGE.1, AGE_RANGE.1),
        (dog, -3.0, BODY_FAT_RANGE.1, AGE_RANGE.0),
        (foal, 3.0, DEFAULT_BODY_FAT, AGE_RANGE.1),
    ];
    let refused: Vec<String> = corners
        .into_iter()
        .filter_map(|(params, mass, body_fat, age)| {
            let mut record = AvatarRecord::new("Corner", Archetype::Quadruped(params));
            record.composites = Composites {
                mass,
                body_fat,
                age,
                ..NEUTRAL
            };
            record.sanitize();
            Avatar::build_for_shape(&record)
                .is_none()
                .then(|| format!("{:?} mass {mass} fat {body_fat} age {age}", params.family))
        })
        .collect();
    assert!(refused.is_empty(), "these do not build: {refused:#?}");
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

/// How far the skin of a quadruped's chest stands ahead of its left shoulder
/// joint, along the midline at the joint's height, in withers heights; `None`
/// when that line does not pass through the chest at all.
///
/// The run is the stretch of the line inside the mesh that holds the
/// forechest's node: the front girdle, the trunk's foremost ring.
fn chest_ahead_of_shoulder(record: &AvatarRecord) -> Option<f32> {
    let Archetype::Quadruped(params) = &record.archetype else {
        panic!("not a quadruped");
    };
    // The withers height the plan builds a back height to (`WITHERS`).
    let wh = params.height * 1.2;
    let skeleton = record.skeleton();
    let body = build_body(&skeleton, &CageConfig::default(), BODY_SUBDIVISIONS)
        .expect("a rolled beast meshes");
    // The shoulder joint: the last marker inside the trunk, the joint the
    // leg's IK swings from (`Rig::limb_root`).
    let shoulder = skeleton
        .nodes
        .iter()
        .rfind(|node| node.zone == Zone::UpperLimb(Limb::ForeLeft) && node.marker)
        .expect("a fore leg")
        .position;
    let forechest = skeleton
        .nodes
        .iter()
        .filter(|node| node.zone == Zone::Chest)
        .map(|node| node.position.z)
        .fold(f32::MIN, f32::max);
    // Where the line at the shoulder's height, a hair off the midline the
    // mesh has edges along, crosses each triangle.
    let mut crossings: Vec<f32> = Vec::new();
    for face in &body.faces {
        for i in 1..face.len() - 1 {
            let [a, b, c] = [face[0], face[i], face[i + 1]].map(|v| body.positions[v as usize]);
            let at = |p: Vec3| (p.x, p.y);
            let (a2, b2, c2) = (at(a), at(b), at(c));
            let (px, py) = (1e-4, shoulder.y);
            let denominator = (b2.0 - a2.0) * (c2.1 - a2.1) - (b2.1 - a2.1) * (c2.0 - a2.0);
            if denominator.abs() < 1e-12 {
                continue;
            }
            let u = ((px - a2.0) * (c2.1 - a2.1) - (py - a2.1) * (c2.0 - a2.0)) / denominator;
            let v = ((b2.0 - a2.0) * (py - a2.1) - (b2.1 - a2.1) * (px - a2.0)) / denominator;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                crossings.push(a.z + (b.z - a.z) * u + (c.z - a.z) * v);
            }
        }
    }
    crossings.sort_by(f32::total_cmp);
    // Pairs of crossings bound the runs inside a closed surface.
    crossings
        .chunks(2)
        .filter(|pair| pair.len() == 2)
        .find(|pair| pair[0] <= forechest && forechest <= pair[1])
        .map(|pair| (pair[1] - shoulder.z) / wh)
}

#[test]
fn the_chest_stands_in_front_of_the_shoulders_on_every_roll() {
    // #374, #375: the shoulder joint is a marker inside the trunk, and the
    // leg's IK root and the shoulder's socket stand on it, so the skin of the
    // chest has to close in front of it - with room, as the pectorals do. A
    // foal's long cannons raised its underline under shoulders that stayed
    // where the blades put them: before the forechest was held down past the
    // shoulders and on ahead of them, a rolled horse's chest ended up to 0.13
    // withers heights behind its own shoulder joints.
    const MARGIN: f32 = 0.02;
    let mut records = Vec::new();
    for family in Family::ALL {
        for appeal in [-1.5, 0.0, 1.0, 1.5, 2.0] {
            for mass in [-2.0, 0.0, 2.0] {
                let mut params = QuadrupedParams::default();
                params.set_kind(family, None, 0.0);
                params.appeal = appeal;
                let mut record = AvatarRecord::new("Beast", Archetype::Quadruped(params));
                record.composites.mass = mass;
                records.push((format!("{family:?} appeal {appeal} mass {mass}"), record));
            }
        }
    }
    let mut seen = [0usize; 3];
    for seed in 0..400i64 {
        let record = AvatarRecord::rolled(
            "Beast",
            Archetype::Quadruped(QuadrupedParams::default()),
            seed,
        );
        if let Archetype::Quadruped(params) = &record.archetype
            && let Some(at) = Family::ALL.iter().position(|&f| f == params.family)
        {
            seen[at] += 1;
        }
        records.push((format!("rolled seed {seed}"), record));
    }
    assert!(
        seen.iter().all(|&count| count > 0),
        "every family is rolled: {seen:?}"
    );
    for (what, record) in &records {
        let ahead = chest_ahead_of_shoulder(record);
        assert!(
            ahead.is_some_and(|ahead| ahead >= MARGIN),
            "{what}: the chest stands {ahead:?} withers heights ahead of the shoulder joint, \
             under {MARGIN}"
        );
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
        (
            "quadruped default".to_string(),
            Archetype::Quadruped(QuadrupedParams::default()),
            NEUTRAL,
        ),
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
        let mut beast = AvatarRecord::new("Roll", Archetype::Quadruped(QuadrupedParams::default()));
        beast.reroll(seed);
        bodies.push((
            format!("quadruped seed {seed}"),
            beast.archetype,
            beast.composites,
        ));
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
const FINGERPRINTS: [(&str, u64); 20] = [
    ("humanoid default", 0x9173c75bf766fde2),
    ("quadruped default", 0xa5a2688192fb3fde),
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
    ("quadruped seed 0", 0x6c51f1a1790c3b6e),
    ("quadruped seed 1", 0x6fed81869a0384ba),
    ("quadruped seed 2", 0xe5b1607b0b6ddc6f),
    ("quadruped seed 3", 0x0933948dfc07bd04),
    ("quadruped seed 4", 0xeafd9d43ea2f28ff),
    ("quadruped seed 5", 0x30fed88f09248dc2),
    ("quadruped seed 6", 0x430ab38008d0d025),
    ("quadruped seed 7", 0xf0878d211abdca21),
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
    let beast = AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
    let [across, tall, _] = zone_extent(&beast, symbios_avatar::Zone::Abdomen);
    assert!(
        tall / across > 1.15,
        "a four-legged trunk measured {across:.4} across and {tall:.4} deep — ratio {:.2}",
        tall / across
    );
}

/// Every family of the winged plan, and a cross of each pair at both sides of
/// its posture's switch (#420).
fn winged_lineages() -> Vec<(WingedFamily, Option<WingedFamily>, f32)> {
    use WingedFamily::{Bat, Bird, Glider};
    let mut lineages = vec![(Bird, None, 0.0), (Bat, None, 0.0), (Glider, None, 0.0)];
    for (a, b) in [(Bird, Bat), (Bat, Glider), (Glider, Bird)] {
        for blend in [0.25, 0.49, 0.51, 0.75] {
            lineages.push((a, Some(b), blend));
        }
    }
    lineages
}

#[test]
fn a_non_finite_winged_axis_takes_its_documented_default() {
    let axes: [Readable<WingedParams>; 10] = [
        ("size", |p, v| p.size = v, |p| p.size),
        ("wing_length", |p, v| p.wing_length = v, |p| p.wing_length),
        ("neck_length", |p, v| p.neck_length = v, |p| p.neck_length),
        ("leg_length", |p, v| p.leg_length = v, |p| p.leg_length),
        ("tail_length", |p, v| p.tail_length = v, |p| p.tail_length),
        ("head_size", |p, v| p.head_size = v, |p| p.head_size),
        ("appeal", |p, v| p.appeal = v, |p| p.appeal),
        ("beak_length", |p, v| p.beak_length = v, |p| p.beak_length),
        ("beak_hook", |p, v| p.beak_hook = v, |p| p.beak_hook),
        ("facial_disc", |p, v| p.facial_disc = v, |p| p.facial_disc),
    ];
    assert_non_finite_axes_fall_back("winged", &axes, Archetype::Winged);
}

#[test]
fn every_winged_axis_meshes_at_its_extremes() {
    // #420: each axis at the envelope's ends and between, on every family and
    // on crosses either side of their posture's switch, small and large, with
    // the girth at the same end.
    let axes: [Axis<WingedParams>; 6] = [
        ("wing_length", |p, v| p.wing_length = v),
        ("neck_length", |p, v| p.neck_length = v),
        ("leg_length", |p, v| p.leg_length = v),
        ("tail_length", |p, v| p.tail_length = v),
        ("head_size", |p, v| p.head_size = v),
        ("appeal", |p, v| p.appeal = v),
    ];
    for (family, hybrid, blend) in winged_lineages() {
        for size in [0.05f32, 0.6, 2.4] {
            for (name, apply) in axes {
                for value in [-3.0f32, -1.0, 1.0, 3.0] {
                    let mut params = WingedParams {
                        size,
                        family,
                        hybrid,
                        blend,
                        ..Default::default()
                    };
                    apply(&mut params, value);
                    params.sanitize();
                    let mut composites = Composites {
                        mass: value,
                        body_fat: DEFAULT_BODY_FAT + 0.15 * value,
                        ..NEUTRAL
                    };
                    composites.sanitize();
                    assert_meshable(
                        &Archetype::Winged(params),
                        &composites,
                        &format!(
                            "winged {family:?} x {hybrid:?} at {blend} size {size} {name}={value}"
                        ),
                    );
                }
            }
        }
    }
}

#[test]
fn random_winged_bodies_always_mesh() {
    // Every axis anywhere in the envelope at once, crosses at any blend, and
    // the composites anywhere in theirs: the slider corners an editor reaches.
    let mut rng = Pcg64Mcg::seed_from_u64(0x0420_3B1D);
    let families = [WingedFamily::Bird, WingedFamily::Bat, WingedFamily::Glider];
    for sample in 0..800 {
        let axis = |rng: &mut Pcg64Mcg| rng.random_range(-3.0..=3.0f32);
        let mut params = WingedParams {
            size: rng.random_range(0.05..=2.4),
            wing_length: axis(&mut rng),
            neck_length: axis(&mut rng),
            leg_length: axis(&mut rng),
            tail_length: axis(&mut rng),
            head_size: axis(&mut rng),
            appeal: axis(&mut rng),
            family: families[rng.random_range(0..3)],
            hybrid: rng
                .random_bool(0.4)
                .then(|| families[rng.random_range(0..3)]),
            blend: rng.random_range(0.0..=1.0),
            beak_length: axis(&mut rng),
            beak_hook: axis(&mut rng),
            facial_disc: axis(&mut rng),
            ..WingedParams::default()
        };
        params.sanitize();
        let mut composites = Composites {
            mass: rng.random_range(-3.0..=3.0),
            body_fat: rng.random_range(BODY_FAT_RANGE.0..=BODY_FAT_RANGE.1),
            age: rng.random_range(AGE_RANGE.0..=AGE_RANGE.1),
            ..NEUTRAL
        };
        composites.sanitize();
        assert_meshable(
            &Archetype::Winged(params),
            &composites,
            &format!("random winged #{sample}: {params:?} {composites:?}"),
        );
    }
}

#[test]
fn every_rerolled_winged_record_meshes_and_builds() {
    // The path a creator's randomise button takes, crosses included (about one
    // roll in seven), and every fortieth roll built whole.
    let mut crosses = 0;
    for seed in 0..400i64 {
        let mut record = AvatarRecord::new("Roll", Archetype::Winged(WingedParams::default()));
        record.reroll(seed);
        if let Archetype::Winged(params) = &record.archetype {
            crosses += usize::from(params.hybrid.is_some());
        }
        assert_meshable(
            &record.archetype,
            &record.composites,
            &format!("rerolled winged seed {seed}"),
        );
        if seed % 40 == 0 {
            assert!(
                Avatar::build(&record).is_some(),
                "rerolled winged seed {seed} does not build"
            );
        }
    }
    assert!(crosses > 20, "only {crosses} crosses in 400 rolls");
}
