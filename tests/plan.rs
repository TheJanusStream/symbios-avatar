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
use symbios_avatar::face::{HeadTraits, Skull};
use symbios_avatar::plan::{AGE_RANGE, BODY_FAT_RANGE, DEFAULT_AGE, DEFAULT_BODY_FAT, Family};
use symbios_avatar::{
    Archetype, AvatarRecord, BODY_SUBDIVISIONS, BodyPlan, CageConfig, Composites, HumanoidParams,
    Limb, Patch, QuadrupedParams, Rig, Skeleton, Vec3, WingedFamily, WingedParams, Zone,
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
fn every_humanoid_axis_meshes_at_its_extremes() {
    let heights = [1.2f32, 1.75, 2.2];
    let axes: [Axis<HumanoidParams>; 8] = [
        ("shoulder_width", |p, v| p.shoulder_width = v),
        ("hip_width", |p, v| p.hip_width = v),
        ("limb_length", |p, v| p.limb_length = v),
        ("neck_length", |p, v| p.neck_length = v),
        ("head_size", |p, v| p.head_size = v),
        // The head's own two (#61). `head_breadth` is the one that can fail
        // here: it widens the skull's lateral half-extent, and a socket
        // surfaces as a hull facet only when its plane clears every sibling
        // ring point, so the broad end has to clear the neck below it.
        // `face_length` moves the head joint up its neck and has no socket
        // beneath it to overlap, which is why its bound came from the
        // refinement bands instead.
        ("head_breadth", |p, v| p.head_breadth = v),
        ("face_length", |p, v| p.face_length = v),
        ("extremity_size", |p, v| p.extremity_size = v),
    ];

    for height in heights {
        for (name, apply) in axes {
            for value in EXTREMES {
                let mut params = HumanoidParams {
                    height,
                    ..Default::default()
                };
                apply(&mut params, value);
                params.sanitize();
                assert_meshable(
                    &Archetype::Humanoid(params),
                    &NEUTRAL,
                    &format!("humanoid h={height} {name}={value}"),
                );
            }
        }
    }
}

#[test]
fn the_humanoid_corners_of_the_space_mesh() {
    // Every axis pinned to the same extreme at once: the heaviest, widest,
    // longest-limbed body, and its opposite.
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
            assert_meshable(
                &Archetype::Humanoid(params),
                &NEUTRAL,
                &format!("humanoid corner h={height} all={value}"),
            );
        }
    }
}

#[test]
fn random_humanoids_always_mesh() {
    let mut rng = Pcg64Mcg::seed_from_u64(0xA1FA);
    for sample in 0..1500 {
        let mut params = HumanoidParams {
            height: rng.random_range(1.2..=2.2),
            shoulder_width: rng.random_range(-1.0..=1.0),
            hip_width: rng.random_range(-1.0..=1.0),
            limb_length: rng.random_range(-1.0..=1.0),
            neck_length: rng.random_range(-1.0..=1.0),
            head_size: rng.random_range(-1.0..=1.0),
            head_breadth: rng.random_range(-1.0..=1.0),
            face_length: rng.random_range(-1.0..=1.0),
            extremity_size: rng.random_range(-1.0..=1.0),
            chest_volume: rng.random_range(-1.0..=1.0),
            chest_projection: rng.random_range(-1.0..=1.0),
            chest_lift: rng.random_range(-1.0..=1.0),
            chest_spacing: rng.random_range(-1.0..=1.0),
            chest_fullness: rng.random_range(-1.0..=1.0),
        };
        params.sanitize();
        // **The composites are rolled here too, and that is the epic's rule
        // rather than an extra** (#161): a quantity is `formula(composites)`
        // then an offset, so a sweep that holds the composites neutral tests
        // half of every formula. `femininity` reaches the trunk, the hips and
        // both limb ladders (#100), and it met a wall the first time it was
        // swept — the pelvis's spine socket, at −1.30.
        // Age joins it in #167: it is the second composite to reach the cage,
        // and the one that spends a length the mesher's clearances are also
        // spending — the trunk's free spine run, which the settle takes out of
        // and two socket gaps sit either side of.
        let mut composites = Composites {
            femininity: rng.random_range(-3.0..=3.0),
            age: rng.random_range(AGE_RANGE.0..=AGE_RANGE.1),
            ..NEUTRAL
        };
        composites.sanitize();
        assert_meshable(
            &Archetype::Humanoid(params),
            &composites,
            &format!("random humanoid #{sample}: {params:?} {composites:?}"),
        );
    }
}

#[test]
fn the_frame_axis_meshes_against_every_corner_of_the_body() {
    // The composite corner product (#161's rule, #100's axis). Each end of the
    // frame axis against each corner of the per-region space, at both ends of
    // stature: the axis narrows a chest while `shoulder_width` widens it, and
    // widens a pelvis while `hip_width` narrows it, so the interesting bodies
    // are the ones where the two tiers disagree.
    //
    // The envelope ends are swept, not just ±1, because a rolled record reaches
    // them: `femininity` is a shape axis and carries the #160 stretch.
    for femininity in [-3.0f32, -1.0, 0.0, 1.0, 3.0] {
        let composites = Composites {
            femininity,
            ..NEUTRAL
        };
        for value in EXTREMES {
            for height in [1.2f32, 2.2] {
                let mut params = HumanoidParams {
                    height,
                    shoulder_width: value,
                    hip_width: -value,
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
                assert_meshable(
                    &Archetype::Humanoid(params),
                    &composites,
                    &format!("humanoid h={height} all={value} femininity={femininity}"),
                );
            }
        }
    }
}

#[test]
fn the_age_axis_meshes_against_every_corner_of_the_body() {
    // The same composite corner product as the frame axis above, for the axis
    // #167 added. Age is the one composite that spends a LENGTH rather than a
    // girth — the settle comes out of the trunk's free spine run, with a socket
    // clearance either side of it — so the bodies to worry about are the ones
    // whose trunk is already short: a small body at a long limb length, where
    // the girdle's floor and the pelvis's are closest together.
    //
    // Both ends of the frame axis are swept with it, because the settle is
    // interpolated between the two references' own height losses and so is
    // largest exactly where the frame is most feminine.
    for age in [AGE_RANGE.0, 50, AGE_RANGE.1] {
        for femininity in [-1.25f32, 0.0, 2.85] {
            let composites = Composites {
                age,
                femininity,
                ..NEUTRAL
            };
            for value in EXTREMES {
                for height in [1.2f32, 2.2] {
                    let mut params = HumanoidParams {
                        height,
                        shoulder_width: value,
                        hip_width: -value,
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
                    assert_meshable(
                        &Archetype::Humanoid(params),
                        &composites,
                        &format!(
                            "humanoid h={height} all={value} age={age} femininity={femininity}"
                        ),
                    );
                }
            }
        }
    }
}

#[test]
fn the_default_body_stands_near_the_proportion_canon() {
    // #66, re-based on measured bodies in #98. Shoulder and hip breadth are set
    // by coefficients that are ALSO meshability floors, so widening them back
    // would make every sweep above pass more easily and nothing else would
    // complain. Measured against the rendered height rather than the nominal
    // one, because subdivision shrinks a body by about six percent and it is
    // the rendered body that is looked at.
    //
    // **Both figures this used to assert were wrong, in different ways.**
    //
    // The shoulder bound compared `Zone::Chest`'s widest joint against 0.245,
    // the canon's *bideltoid* breadth — a measurement across the shoulder
    // muscle, which is not what any joint in this plan sits at. Two different
    // quantities were being held equal by a tolerance. It now measures where
    // the arm's chain actually starts, against the reference pair's 0.190 and
    // 0.156.
    //
    // The hip bound asserted 0.24 and explained that the canonical 0.190 was
    // unreachable — "0.190 needs a hip coefficient of about 1.13, and below
    // 1.35 the pelvis stops being able to separate two leg sockets from the
    // spine's". That was measuring the pelvis's own width, not the hips: the
    // floor is `PELVIS_SECTION.x · pelvis_r / 0.82`, so narrowing the pelvis
    // node moved it. The hips now sit at 0.098, inside the reference pair, and
    // the coefficient is 0.60.
    let params = HumanoidParams::default();
    let skeleton = params.skeleton(&symbios_avatar::Composites::default());
    let body = build_body(
        &skeleton,
        &CageConfig::default(),
        BODY_SUBDIVISIONS,
        &Default::default(),
    )
    .expect("the default body meshes");
    let (lo, hi) = body.bounds();
    let height = hi.y - lo.y;
    let rig = Rig::from_skeleton(&skeleton).expect("the default body rigs");

    // The root of each limb chain — the shoulder and the hip — rather than the
    // widest joint of a zone, which for an A-posed arm is the elbow.
    let root_span = |limb: Limb| {
        rig.limb_chain(limb)
            .map(|chain| rig.joints[chain[0]].position.x.abs() * 2.0 / height)
            .expect("a humanoid articulates its limbs")
    };

    // Above the reference pair, and knowingly: `clavicle_x` sits just over a
    // floor set by the CHEST's width, which is correct anatomy and must not be
    // narrowed to buy shoulder span. The bound is here to stop the old 0.337
    // coming back, not to claim the reference was reached.
    let shoulders = root_span(Limb::ForeLeft);
    assert!(
        (0.15..0.23).contains(&shoulders),
        "shoulders span {shoulders:.3} of height, against a reference 0.190 (male) \
         and 0.156 (female)"
    );

    let hips = root_span(Limb::HindLeft);
    assert!(
        (0.085..0.115).contains(&hips),
        "hips span {hips:.3} of height, against a reference 0.097 (male) and 0.099 (female)"
    );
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
        let mut record = AvatarRecord::new("Roll", Archetype::default());
        record.reroll(seed);
        assert_meshable(
            &record.archetype,
            &record.composites,
            &format!("rerolled humanoid seed {seed}"),
        );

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
            symbios_avatar::Avatar::build_for_shape(&record)
                .is_none()
                .then(|| format!("{:?} mass {mass} fat {body_fat} age {age}", params.family))
        })
        .collect();
    assert!(refused.is_empty(), "these do not build: {refused:#?}");
}

/// One corner of a person's sliders, as an editor can drag them (#409): every
/// signed axis at an envelope end or the middle, the composites at theirs, the
/// height anywhere, sanitised as a record from outside is. The same draw as
/// `examples/cornercensus --people`, so a corner this names is a corner the
/// census names.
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
fn every_corner_of_a_persons_sliders_meshes() {
    // #409: the beast's census (#391) run over people found 2,481 of 20,000
    // corners refusing to build, about one in eight, at six sites: the
    // pelvis's hip socket on a narrow-hipped feminine frame, its two hip
    // sockets overlapping on a heavy soft masculine one, its hull; the
    // girdle's clavicle socket under a slight body's fat short neck, its neck
    // socket on narrow feminine shoulders; and the heel's hull under a heavy
    // ankle on the smallest feet. Each was a floor in `Dimensions` that the
    // composites had walked past; each is mended where it stands, and
    // `examples/cornercensus --people` finds none in 320,000.
    let mut rng = Pcg64Mcg::seed_from_u64(0x391);
    for sample in 0..2000 {
        let record = person_corner(&mut rng);
        assert_meshable(
            &record.archetype,
            &record.composites,
            &format!(
                "person corner #{sample}: {:?} {:?}",
                record.archetype, record.composites
            ),
        );
    }
}

#[test]
fn a_person_meshes_anywhere_in_the_envelope() {
    // #409's other half: the census draws each axis at an end or the middle,
    // and a slider stops anywhere between. Drawn uniformly over every axis's
    // whole envelope and every composite's, 2,438 bodies in 100,000 refused
    // before #409, and 43 of them at a site no corner reaches - a heavy, soft,
    // feminine body with narrowish shoulders whose clavicle grew as fat as
    // its girdle. None refuses in 400,000 now.
    let mut rng = Pcg64Mcg::seed_from_u64(0x409);
    let axis = |rng: &mut Pcg64Mcg| rng.random_range(-3.0f32..=3.0);
    for sample in 0..2000 {
        let params = HumanoidParams {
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
        };
        let mut record = AvatarRecord::new("Anywhere", Archetype::Humanoid(params));
        record.composites = Composites {
            femininity: axis(&mut rng),
            mass: axis(&mut rng),
            body_fat: rng.random_range(BODY_FAT_RANGE.0..=BODY_FAT_RANGE.1),
            age: rng.random_range(AGE_RANGE.0..=AGE_RANGE.1),
        };
        record.sanitize();
        assert_meshable(
            &record.archetype,
            &record.composites,
            &format!(
                "person #{sample}: {:?} {:?}",
                record.archetype, record.composites
            ),
        );
    }
}

#[test]
fn the_worst_slider_corners_build_a_person() {
    // #409's sites through the whole build, each at the composites and the
    // axes that decide it in the census's corner that missed by most, stood at
    // 1.75 m and the rest of its axes simplified - each of these refused as it
    // stands before #409. The cage is not the only thing that has to take a
    // body its floors held back.
    let person =
        |shoulder_width: f32, hip_width: f32, neck_length: f32, extremity_size: f32, rest: f32| {
            HumanoidParams {
                height: 1.75,
                shoulder_width,
                hip_width,
                limb_length: rest,
                neck_length,
                head_size: rest,
                head_breadth: rest,
                face_length: rest,
                extremity_size,
                chest_volume: rest,
                chest_projection: rest,
                chest_lift: rest,
                chest_spacing: rest,
                chest_fullness: rest,
            }
        };
    let corners = [
        // The clavicle's socket under a slight body's fat, short neck: the
        // census's worst wanted 1.43 of the bone it had.
        (
            "clavicle socket",
            person(-3.0, 3.0, -3.0, 3.0, 0.0),
            3.0,
            -3.0,
            BODY_FAT_RANGE.0,
            AGE_RANGE.1,
        ),
        // The neck's socket on narrow feminine shoulders: 1.08 of it.
        (
            "neck socket",
            person(-3.0, 0.0, -3.0, 3.0, -3.0),
            3.0,
            0.0,
            BODY_FAT_RANGE.1,
            AGE_RANGE.0,
        ),
        // A hip's socket on a narrow feminine pelvis: 1.17 of it.
        (
            "hip socket",
            person(3.0, -3.0, -3.0, 0.0, -3.0),
            3.0,
            3.0,
            BODY_FAT_RANGE.0,
            AGE_RANGE.0,
        ),
        // The two hip sockets of a heavy, soft, masculine body, overlapping.
        (
            "hip sockets overlap",
            person(0.0, -3.0, 3.0, 0.0, 0.0),
            -3.0,
            3.0,
            BODY_FAT_RANGE.1,
            AGE_RANGE.0,
        ),
        // The pelvis's hull on an old, heavy, lean, feminine body.
        (
            "pelvis hull",
            person(-3.0, -3.0, 3.0, 0.0, -3.0),
            3.0,
            3.0,
            BODY_FAT_RANGE.0,
            AGE_RANGE.1,
        ),
        // The heel's hull under a heavy ankle on the smallest feet.
        (
            "heel hull",
            person(3.0, 3.0, 3.0, -3.0, 0.0),
            0.0,
            3.0,
            DEFAULT_BODY_FAT,
            AGE_RANGE.0,
        ),
        // The clavicle grown as fat as its girdle, which no corner reaches.
        (
            "fat clavicle",
            person(-1.5, 0.0, -0.9, 0.0, 0.0),
            2.83,
            2.75,
            0.49,
            60,
        ),
    ];
    let refused: Vec<String> = corners
        .into_iter()
        .filter_map(|(site, params, femininity, mass, body_fat, age)| {
            let mut record = AvatarRecord::new("Corner", Archetype::Humanoid(params));
            record.composites = Composites {
                femininity,
                mass,
                body_fat,
                age,
            };
            record.sanitize();
            symbios_avatar::Avatar::build_for_shape(&record)
                .is_none()
                .then(|| format!("{site}: {params:?} {:?}", record.composites))
        })
        .collect();
    assert!(refused.is_empty(), "these do not build: {refused:#?}");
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
    let body = build_body(
        &skeleton,
        &CageConfig::default(),
        BODY_SUBDIVISIONS,
        &HeadTraits::of(&record.composites),
    )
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
fn a_look_survives_a_share_code_and_still_meshes() {
    for seed in 0..200i64 {
        let mut record = AvatarRecord::new("Shared", Archetype::default());
        record.reroll(seed);

        let code = record.share_code();
        let copy = AvatarRecord::from_share_code("Copy", &code)
            .unwrap_or_else(|error| panic!("seed {seed}: {code} did not decode: {error}"));

        // Quantisation moves the axes slightly; the result must still be a body.
        assert_meshable(
            &copy.archetype,
            &copy.composites,
            &format!("share-code copy of seed {seed}"),
        );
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
        let mut biped = AvatarRecord::new("Roll", Archetype::default());
        biped.reroll(seed);
        bodies.push((
            format!("humanoid seed {seed}"),
            biped.archetype,
            biped.composites,
        ));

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
/// one of these moves.
///
/// **Re-based 2026-08-10 for #106**, the shoulder girdle's widening: 15 of the
/// 24 moved and all nine quadrupeds held, which is what a humanoid-only change
/// should do. Judged on `--bare` renders of the default body and seeds 3 and 21
/// before the paste, per the note on the test below.
///
/// **Re-based again the same day for #100**, the frame axis, and this time the
/// table GREW: the two `femininity` rows are new, because a body is its
/// composites as well as its archetype now and a ratchet that fingerprinted
/// only the archetype would have gone on passing while the axis moved every
/// quantity it touches. Ten of the 26 moved — those two, and the eight rolled
/// humanoids, which carry a rolled `femininity` that used to reach nothing. The
/// default body and all six corners are unmoved, which is the identity the
/// epic requires of a neutral composite. Judged on `--bare` renders at
/// `--femininity` −1, 0 and +1 before the paste.
///
/// **Re-based a third time for #164**, the allometric girth, and this one moved
/// everything: `build` and `muscle` retired, so every body here is built by a
/// different formula. Judged on `--bare` renders across the grid that issue
/// asks for — slight, neutral, muscular (`--mass 1 --fat 0.08`) and heavy
/// (`--mass 1 --fat 0.45`) — where what to look for is that the last two are
/// different bodies rather than one body at two sizes.
///
/// **Re-based a fourth time for #174**, the neck floor, and this one moved
/// exactly eight: the default body, `femininity` −1, four of the six corners,
/// and rolled seeds 3 and 5. Those eight are the bodies whose neck bone came
/// from the floor rather than from its own length term, which is the whole
/// population the change can reach — the other eighteen are bit-identical, and
/// that is the check that the fix went where it was aimed. Nothing but
/// `neck_y` and what hangs above it moved: the girdle node reads 1.32125 on the
/// default body before and after, so the trunk under it is untouched and the
/// rendered stature goes 1.7330 m back to 1.7235, which is where #164 found it.
/// Judged on `--bare` renders of the same grid, plus `--head --bare` on the
/// heavy body, where the neck sits deeper into the shoulders with the nape and
/// throat clean.
///
/// **Re-based a seventh time for #169**, the generation-3 draw, and this one
/// is the cleanest population split the table has produced: the eight rolled
/// humanoids moved and NOTHING else did. The default body, both `femininity`
/// rows, both `age` rows, all six corners and all eight quadrupeds are
/// bit-identical, which is the check that generation 3 changed the DRAW and not
/// the geometry — not one line of `plan::derive` was touched. The quadrupeds
/// hold because the two-tier model is the humanoid's: no composite reaches
/// that plan, so its axes are not offsets and its sigmas did not move.
///
/// Judged on `--bare` renders of seeds 0, 3, 5 and 7 against the same four
/// built from the previous commit in a worktree, which is the only way to see a
/// re-roll change: each body keeps its complexion and its hair — those streams
/// are untouched by the bump, which is the contract — while the silhouettes
/// come in, seed 5 most visibly, from a wide-hipped outlier to a body in the
/// same crowd as the others.
///
/// **Re-based a sixth time for #167**, the age composite, and this one names
/// its own population twice over. The table GREW by two rows — `age 55` and
/// `age 80`, added for the reason the `femininity` pair were: six of the eight
/// rolled seeds draw an age under `plan::AGE_PIVOT`, where this axis is
/// deliberately the identity, so a ratchet without them would have gone on
/// passing while the settle moved every body over thirty.
///
/// Of the 26 rows that already existed, exactly TWO moved: rolled humanoid
/// seeds 0 and 4. Those are the only two of the eight that roll an age past the
/// pivot — 43 and 37 years, for an `ageing` of 0.068 and 0.020 — and every
/// other body here holds age at its default, which is under the pivot. So the
/// default body, both `femininity` rows, all six corners and all eight
/// quadrupeds are bit-identical, and that is the acceptance #167 asks for
/// stated as a hash: neutral age is the body that was already built.
///
/// Judged on `--bare` renders at `--age` 18, 50 and 80, where the arms visibly
/// thin and the abdomen fills while the trunk holds, and on the numbers behind
/// them, because the sheet cannot see the rest: stature 1.7235 → 1.6826 m
/// (−4.1 cm, and the camera frames to the body's own height so a render can
/// never show it), the deltoid −9.4%, the wrist −3.0%, the waist +6% across and
/// +14% deep. The head terms were judged on `headaudit --axis age` rather than
/// on the head sheet, at 0.86 mm per pixel against a 3 mm change.
///
/// **Re-based a fifth time for #166's neck**, and this one names its own
/// population: the two `femininity` bodies and the eight rolled humanoids, which
/// are every body here that carries a non-neutral frame. The default body, all
/// six corners and every quadruped are bit-identical, because the corners hold
/// the composites neutral and `frame` is one at neutral. That split is the check
/// — a frame term that moved a neutral body would be a bug in the anchor pair,
/// not a new shape. Judged on `--bare` renders at `--femininity` −1 and +1,
/// where the masculine neck reads as a column into broad shoulders and the
/// feminine one as slimmer and longer without reading as a stalk.
///
/// **Re-based a sixth time for #215's brow markers and a seventh for #216's
/// mouth corners**, each of which moves every humanoid row and no quadruped
/// one: marker nodes joined the skeleton, so the digest — which hashes every
/// number the plan produces — moves even though the nodes mesh nothing. The
/// built GEOMETRY is the check both times: the default body's triangle count
/// is bit-identical at 25,726, the budget suite is untouched, and a rest-pose
/// render diffs clean against the prior sheet. Judged on `--bare --brows 10`
/// and `--bare --corners 22` against rest, where the feature visibly moves
/// and nothing outside its field does.
///
/// **Re-based for #366's quadruped graph**, which moves every quadruped row
/// and no humanoid one: a raised neck carrying an occiput, a cranium, a
/// muzzle and a nose; a higher, narrower loin; legs zoned as a person's, with
/// a forward stifle, a high hock and a pad and toes; a five-node tail. Judged
/// on `render --quadruped --gallery 16`, shaded and with `--pass silhouette`,
/// where every roll reads as a four-legged animal rather than a table.
///
/// **And again for its families**, every quadruped row and no humanoid one: a
/// roll is a dog, a cat, a horse or a cross of two, centred on its family's
/// anchor, with five new axes, a spine floor of 1.6 girdle radii for 2.5, and
/// a neck floor of 1.4 chest radii for 1.9. Judged on `render --quadruped
/// --gallery 16 --family` for each family and for the crosses, as silhouettes.
///
/// **And for #178 and the appeal axis**, every quadruped seed row, its default
/// unmoved: the composites reach a quadruped at sites of its own and are
/// rolled from its family, and a roll leans cute. **Three humanoid rows move
/// with them, seeds 0, 4 and 7, for the composites' order**: a person's body
/// fat now reads the age the same roll drew rather than the last roll's, which
/// moves the girths of every seed aged past `AGE_PIVOT` whose body fat came
/// out different; the humanoid default, the frame, age and corner rows, the
/// golden table of `record` and both golden renders hold.
///
/// **The eight humanoid seed rows re-pinned for generation 12** (#486,
/// Overlands #1953): a person's roll draws its frame as two bells on the
/// references and its stature at the measured means, so every seed is a
/// different person. Judged on `render --seed N` front sheets of seeds 0-15
/// before and after. Every other row held: the defaults, the frame, age and
/// corner rows (set, not rolled), and every quadruped row.
///
/// **Humanoid seeds 2 and 5 re-pinned for #520** (2026-12-07): rolls whose
/// girdle has grown, so their neck's radius now grows with it and its section
/// is swept astern. Judged on `--root` and `--throat` renders before and
/// after: a little more neck, the trapezius's junction as it was or smoother.
/// Every other row held; the corners set their sliders on neutral
/// composites, so their girdles have not grown.
///
/// **Humanoid seeds 4, 5 and 6 re-pinned for #526** (2026-12-08): rolls
/// fatter than the default, so fat now reaches their jaw, the underside of
/// their chin and their neck. Judged on `--close throat` renders before and
/// after, in the normal pass and bare: seed 5, at 28% fat, has a fuller
/// underside to its chin and a softer corner into the throat; seeds 4 and 6,
/// at 22.1% and 22.9%, move by too little to see. Every other row held: the
/// defaults, the frame, age and corner rows sit at the default body fat.
const FINGERPRINTS: [(&str, u64); 28] = [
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
    ("humanoid seed 0", 0x3732238804432a33),
    ("quadruped seed 0", 0x6c51f1a1790c3b6e),
    ("humanoid seed 1", 0x75bb1a8e20b4c5d3),
    ("quadruped seed 1", 0x6fed81869a0384ba),
    ("humanoid seed 2", 0xf9b77de451305672),
    ("quadruped seed 2", 0xe5b1607b0b6ddc6f),
    ("humanoid seed 3", 0xc6c196fa9d504a8c),
    ("quadruped seed 3", 0x0933948dfc07bd04),
    ("humanoid seed 4", 0x07b0d7d7fd4d95c3),
    ("quadruped seed 4", 0xeafd9d43ea2f28ff),
    ("humanoid seed 5", 0xbd0487ae5963686a),
    ("quadruped seed 5", 0x30fed88f09248dc2),
    ("humanoid seed 6", 0x524b81f3582d501f),
    ("quadruped seed 6", 0x430ab38008d0d025),
    ("humanoid seed 7", 0x3c7db13306e58db3),
    ("quadruped seed 7", 0xf0878d211abdca21),
];

/// Every number the two body plans produce, pinned.
///
/// **Quadruped rows re-pinned 2026-10-28 for the anatomical body** (#374,
/// #375): a six-ring trunk, the shoulder blade, the upper arm and the thigh
/// inside it, the legs under it, each family's frame and young (`appeal`),
/// and the thigh's muscle. Judged on `render --quadruped --gallery 6 --family`
/// per family, the turntables of seeds 1, 2 and 6, and `quadprobe` against
/// docs/quadruped-anatomy.md. Humanoid rows did not move. **The rolled
/// rows moved again the same day** for the review's fixes: `mass` and
/// `bodyFat` reach the trunk's depth as well as its width, the ribcage is
/// held round after them, and the chest's front is held ahead of the
/// shoulder joints. Judged on the same galleries and the seed 6 turntable;
/// the default dog did not move.
///
/// **Humanoid rows re-pinned 2026-08-20 for the toe-out** (#306): the foot's
/// level run turns seven degrees about the ankle, toe away from the midline.
/// Judged on `render --bare --close foot` (the overhead view) and the walk
/// sheets; the gait suites did not move. Quadruped rows did not move.
///
/// **Humanoid rows re-pinned 2026-08-20 for the feet** (#305): `FOOT_KEPT`
/// re-measured 0.61 → 0.884 (every foot was asked 45% too wide and half
/// again too thick for a subdivision shrink that no longer happens), the
/// heel cap's drop made a share of the sole plane's height, and the stance
/// clearance floor placing the ankle and foot at `foot_x`. Judged on
/// `render --bare --close foot` and the default sheet; `footaudit` reads
/// length/stature 0.164 against the male reference's 0.164 and width/length
/// 0.359 against 0.37. Quadruped rows did not move.
///
/// **Humanoid rows re-pinned 2026-08-20 for the wrist stub** (#297): the hand
/// node was shortened 0.040 → 0.026 and slimmed 0.020 → 0.013 of stature so
/// the welded hand contains it, judged by `render --bare --close hand` over
/// eight iterations. Quadruped rows did not move.
///
/// **This test cannot tell a good change from a bad one and is not trying to.**
/// Every other test in this file asks whether a body meshes or whether one
/// measurement lands in a range, and a plan can be rewritten under all of them
/// while quietly moving every coordinate it produces. This one asks the
/// remaining question — *did anything move at all* — which is the only question
/// a refactor has to answer, and the one the file's own docstrings say keeps
/// being answered wrong: `clavicle_x` records a comment that was made false by a
/// change in another file that never touched this one, and `HEAD_BELOW_JOINT`
/// records that the head, the neck and the shoulders are one measurement chain
/// where any change re-tunes the face in silence.
///
/// So a failure here means the geometry moved. That is fine when it was meant
/// to: **judge the new bodies by render** — `cargo run --release --example
/// render` — and paste the table this prints into [`FINGERPRINTS`], noting the
/// issue that moved them. It is not fine when the change was supposed to be a
/// refactor, and that is what this was added for (#163).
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
    let avatar = symbios_avatar::Avatar::build_for_shape(record).expect("the body builds");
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

#[test]
fn the_neck_is_the_width_of_a_neck_on_every_head_it_carries() {
    // **The guard that makes #175 hold, and the reason it is a RATIO.** A neck
    // and the skull on it used to be sized by expressions sharing only stature:
    // `neck_r` is a fraction of it times girth times the frame axis, `head_r` a
    // fraction of it times `head_size`. So the two could disagree by a whole
    // axis, and measured over this grid before `face::neck` existed the built
    // column ran from 0.65 of the skull's own width to 1.21 of it — at
    // `head_size` −1 the neck was WIDER than the head it carried, which is what
    // the owner was looking at when they asked for the throat stump to go.
    //
    // Asserting the absolute width instead would pass on every body in that
    // sweep, because the absolute width was never the defect: it barely moved
    // at all (54–71 mm) while the skull ran 54–90. Only the ratio can see it.
    //
    // The band is one-sided on purpose. `face::neck` narrows and never widens —
    // inflating a slender column to meet a target would be that module causing
    // the defect it exists to remove — so a body whose cage already gave it a
    // thin neck stays thin, and the floor here is what that leaves: 0.644 at
    // `head_size` +1 with `femininity` +1, the leanest corner of the grid.
    //
    // **0.82 → 0.83, and it is a cost rather than a drift** (#176). The carve
    // used to set the width from a twenty-four band envelope of the column,
    // which hit the target closely and was NOISE — a maximum over a band of a
    // coarse quad tube reports where the rings fall, so adjacent bands read 52,
    // 60, 43, 57 mm and the surface stepped wherever they did. It sets the
    // width from one windowed reading at the waist now, which is smooth in
    // height by construction, and the ceiling of the spread went 0.777 to
    // 0.815 with it. That is the whole of the trade: a tenth of a point of
    // width accuracy for a column that is not stepped, on a ruler whose spread
    // was 1.86x before any of this existed and is 1.27x now.
    //
    // **0.83 → 0.88, and it is the trapezius** (#302). `face::neck::trapezius`
    // flares the base of the column into the shoulder over the lower 0.6 of
    // the column's run, and this ruler takes the NARROWEST section anywhere
    // from the chin down to the girdle's crown — which on the cage's tube is
    // the bottom of the carve's plateau, inside the flare. Every cell grew 1
    // to 3.4 mm, most on the heavy bodies whose girdle sizes the fill: the
    // small-head cells went 0.792 → 0.839, 0.811 → 0.869, 0.782 → 0.799 and
    // 0.762 → 0.776. Judged on `--close head --head-size -1 --mass 1` with
    // the fill on and off: without it that body carries a stepped shelf at
    // the column's base (the carve's own release, the milder of #301's two
    // makers); with it the column runs into a trapezius and reads as a
    // thick-necked heavy body, which `mass` +1 is. The uncarved defect this
    // guards read 0.90 to 1.21, so the guard still holds; what moved is where
    // this ruler's minimum lives, not the waist.
    //
    // **0.88 back to 0.83, the same day** (#302, the nape pass). The owner's
    // eye found two lumps flanking the spine; the fill's outward component
    // became radial about the column, its flare 0.7 of its rise, its frame
    // slope halved and an aft fade added — and the worst cell reads 0.813
    // now (0.799, 0.813, 0.784, 0.770 on the small heads), inside the ceiling
    // the first fill could not keep. A ceiling that came down is the honest
    // measure of what the second pass gave back.
    //
    // **0.83 → 0.90, the third pass** (#302, the owner's read on a heavy
    // masculine nape). The fill alone left the girdle hull's ring at the
    // column's foot as a ledge on every body, so the junction band is now
    // Taubin-faired after it (`SETTLE_PASSES`), and a fairing that blends a
    // narrow column into a wide girdle pulls the column's foot outward: the
    // small-head heavy cell reads 0.880 (47.7 mm against 54.2). Judged on
    // `--close head --head-size -1 --mass 1` with the settle off and on:
    // off, the ledge ring is back at the base of the neck; on, the neck
    // flows into a heavy body's shoulders and the waist under the jaw is
    // untouched. This ruler's minimum lives in that blend now. The uncarved
    // defect read 0.90 to 1.21, so the ceiling sits at the foot of that
    // range; a ruler that read the WAIST rather than the foot is #300's to
    // build.
    //
    // **0.90 → 0.86, the fourth pass** (#302): the fill lost its backward
    // push — the nape is the settle's alone now — and the small-head heavy
    // cell reads 0.851, the rest 0.648 to 0.831. State plus slack.
    //
    // **The floor 0.60 -> 0.58 during milestone #25's re-mesh (#517,
    // 2026-12-07).** Meshed all the way round, the column lets the carve
    // reach the width it aims at: the other eleven cells read 0.67 to 0.72,
    // where they read 0.68 to 0.84, the default body's column 51.8 mm where it
    // was 54.4, and the leanest corner 0.595, 53.5 mm against a skull of 89.9,
    // where it read 0.647 at 58.2. With `SECTION_TAPER`'s sections left out
    // the grid reads the same within 1.1 mm, so it is the carve and not the
    // sections. That corner also swells below its waist, to 68 mm at 1.4 head
    // radii down, and dips to 64.7 at 1.65, where it widened evenly: the girth
    // and the junction are #518 to #520's.
    //
    // **The ceiling 0.86 -> 0.89 during milestone #25 (#520, 2026-12-07).**
    // The neck follows the shoulders now: on a body whose girdle has grown,
    // the carve lets the column keep the skull's share grown by the girdle's
    // growth (`HeadTraits::bulk`, never past one skull wide), and the plan's
    // neck radius grows with the girdle. So the three mass-1 cells read 0.876,
    // 0.825 and 0.749 from the small head to the large, where HEAD 2d7781e read
    // 0.691 and 0.726 on the small and the default head; the other nine cells
    // are unchanged, 0.595 to 0.715. The small head's column is 47.4 mm
    // against a skull of 54.1, judged by render as a heavy body's thick neck
    // under a small head.
    //
    // **Both fitted to the agreed shape (#524), as they stand.** The grid reads
    // 0.595 (head_size +1, femininity +1) to 0.876 (head_size -1, mass +1), so
    // the floor sits 0.015 under the one and the ceiling 0.014 over the other,
    // and the ceiling is still under the 0.90 to 1.21 the uncarved stump read.
    // The tree before the re-mesh read 0.647 to 0.84 (#517's note above),
    // inside both: this ruler guards #175's stump, and the throat's guards
    // (`tests/throat.rs`) hold the milestone's shape.
    //
    // **The ceiling 0.89 -> 0.94 for the throat's landmarks (#527,
    // 2026-12-09).** The sternocleidomastoid stands out of the column's sides
    // along the upper part of its run, 2 to 3 mm a side, and on the small head
    // this ruler's minimum lives there: the small-head mass-1 cell reads 0.922
    // (49.9 mm against a skull of 54.1) where it read 0.879 (47.6). On the
    // other eleven cells the minimum lives lower, where the muscle has come
    // round toward the front, and they move 0.2 to 1.3 mm, to 0.604 to 0.828.
    // Judged by render on that body: a heavy body's thick neck under a small
    // head, as before, with the muscle along its sides. A slower rise at the
    // muscle's top, over half its run for a quarter, still left the cell
    // 0.8 mm wider than before the muscle, about 0.89, and took the muscle
    // out of the feminine body's ring (`tests/throat.rs`). Set at the cell
    // plus about the slack #524 left.
    //
    // **A limit with it**: the carve's target (`NECK_SKULL`) was measured on a
    // neck the muscle is part of, and the muscle is drawn on top of the carved
    // column, so where it stands at the column's side the neck is that much
    // wider than the target. The stump this ruler guards was wider than its
    // head, and no cell comes near that; the one cell now overlaps the foot of
    // the 0.90 to 1.21 the uncarved stump read.
    let mut grid = Vec::new();
    for &head_size in &[-1.0f32, 0.0, 1.0] {
        for &(mass, femininity) in &[(0.0f32, 0.0f32), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0)] {
            let mut record = AvatarRecord::new("Column", Archetype::default());
            if let Archetype::Humanoid(ref mut params) = record.archetype {
                params.head_size = head_size;
            }
            record.composites.mass = mass;
            record.composites.femininity = femininity;
            record.composites.sanitize();
            record.sanitize();
            let skeleton = record.skeleton();
            // **The head's own read of the composites, not the neutral one**
            // (#179). This test sets `femininity` two lines up and then built a
            // head that had never heard of it: `HeadTraits` is what carries the
            // frame axis and age into the carve, and `Default::default()` is
            // the head the crate built before either existed. So the ruler was
            // measuring a body no shipped path produces — the cage carrying the
            // composites under a face that does not.
            let body = build_body(
                &skeleton,
                &CageConfig::default(),
                BODY_SUBDIVISIONS,
                &HeadTraits::of(&record.composites),
            )
            .expect("the body meshes");
            let rig = Rig::from_skeleton(&skeleton).expect("the body rigs");
            let Some(skull) = Skull::measure(&body, &rig) else {
                continue;
            };
            let head = *rig.in_zone(Zone::Head).first().expect("a head");
            let at = rig.joints[head].position;
            let (_, crown) = skull.throat_and_crown();

            // The widest chord of the section, swept over its own depth. A ray
            // fired sideways from the axis crosses an off-centre section on a
            // CHORD and reads it narrower the further the mass leans back,
            // which is the trap `examples/neckaudit` already records paying
            // for once.
            let widest = |y: f32| -> f32 {
                // Eighteen halvings of 0.40 m is 1.5 microns and this is
                // asserted to three decimal places of a ratio, so the cost of
                // the extra fourteen is a slower debug suite and nothing else.
                let bisect = |from: Vec3, along: Vec3| -> f32 {
                    let (mut inside, mut outside) = (0.0f32, 0.40f32);
                    for _ in 0..18 {
                        let middle = 0.5 * (inside + outside);
                        if body.contains(from + along * middle) {
                            inside = middle;
                        } else {
                            outside = middle;
                        }
                    }
                    inside
                };
                let axis = Vec3::new(at.x, y, at.z);
                let (ahead, behind) = (bisect(axis, Vec3::Z), bisect(axis, -Vec3::Z));
                (0..=8)
                    .map(|slice| {
                        let z = at.z - behind + (ahead + behind) * slice as f32 / 8.0;
                        bisect(Vec3::new(at.x, y, z), Vec3::X)
                    })
                    .fold(0.0f32, f32::max)
            };

            // The column is hunted from the CHIN rather than from the head's
            // floor: the waist sits well above where the head's surface stops —
            // 80 mm under the joint against a floor at 135 on the default body
            // — so a search starting at the floor starts below the neck and
            // measures the shoulders.
            let neck = *rig.in_zone(Zone::Neck).first().expect("a neck");
            let girdle = rig.joints[neck].parent.expect("a neck sits on a girdle");
            let chin = at.y + skull.chin();
            let bottom = rig.joints[girdle].position.y + rig.joints[girdle].radius;

            // A 5 mm ladder, which is finer than the rings the cage puts in
            // this region and coarse enough that the whole grid costs seconds
            // rather than minutes in a debug build.
            let mut skull_wide = 0.0f32;
            let mut y = chin;
            while y < at.y + crown {
                skull_wide = skull_wide.max(widest(y));
                y += 0.005;
            }
            let mut column = f32::MAX;
            let mut y = chin;
            while y > bottom {
                column = column.min(widest(y));
                y -= 0.005;
            }
            let ratio = column / skull_wide.max(f32::EPSILON);
            grid.push((head_size, mass, femininity, column, skull_wide, ratio));
        }
    }

    // The whole grid in every failure (`docs/instruments.md` rule 5).
    assert_eq!(grid.len(), 12, "a cell of the grid measured no skull");
    let report = grid
        .iter()
        .map(|(head_size, mass, femininity, column, skull, ratio)| {
            format!(
                "{head_size:+.0}/{mass:+.0}/{femininity:+.0}: {ratio:.3} ({:.1} of {:.1} mm)",
                column * 1000.0,
                skull * 1000.0
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    println!("the column against its skull, head_size/mass/femininity: {report}");
    for (head_size, mass, femininity, _, _, ratio) in &grid {
        assert!(
            (0.58..0.94).contains(ratio),
            "head_size {head_size:+.1}, mass {mass:+.1}, femininity {femininity:+.1}: the \
             column is {ratio:.3} of the skull it carries. The grid: {report}"
        );
    }
}

#[test]
fn the_neck_is_the_length_of_a_neck() {
    // #93. The neck's length is not an anatomical choice anywhere in this plan:
    // it falls out of the socket-clearance floor under `neck_y`, which BINDS, so
    // the coefficient that looks like it sets the neck does not. Nothing
    // measured the result until the owner said the head-to-body transition read
    // as mangled, and it came out at 0.480 of a head height against an eight-head
    // figure that puts the shoulder line about a third of a head below the chin.
    //
    // **Measured against the shoulder SURFACE, not the clavicle joint.** The
    // joint sits about 95 mm lower, under the trapezius, so reading the span off
    // the rig predicts 190 mm where the surface gives 103 — an 85% error, and
    // the reason a body checked against canon repeatedly still had this in it.
    // **The seeds are found rather than written down** (#179). This walked a
    // fixed five, and generation 3 turned three of them wild — the composites
    // carry the exploration draw now, so a fixed list is a list that goes on
    // meaning something different at every bump and leaves the ratchet judging
    // whatever it happens to catch. Rolling a record is free and only building
    // one is not, so the band is tested on the record and the first
    // `CLASSIC_BODIES` that pass it are what gets built. Any generation gets
    // the same-sized classic sample without anybody re-picking seeds.
    const CLASSIC_BODIES: usize = 6;
    let mut built = 0;
    let mut skipped = Vec::new();
    for seed in 0i64.. {
        if built >= CLASSIC_BODIES {
            break;
        }
        let mut record = AvatarRecord::new("Neck", Archetype::default());
        record.reroll(seed);
        let Archetype::Humanoid(params) = &record.archetype else {
            panic!("archetype changed")
        };
        // **The classic band, read off the record before anything is built,
        // and it reads the COMPOSITES as well as the offsets** (#179). The
        // three per-region axes were the axes that shaped a body when this
        // filter was written. They stopped being it in #100, which put the
        // frame axis into `girdle_r`, `neck_r` and the neck's own clearance
        // floor, and #169 finished the job by making the composites the place
        // the extremes live and shrinking the offsets to a third of their old
        // width. A band that read only the offsets called a body classic
        // because its `neck_length` was +0.01 while its `mass` was −2.48, and
        // those bodies are what dragged this bound from 0.44 to 0.655 over six
        // re-bases against a canon of 0.33 that never moved.
        let classic = params.neck_length.abs() <= 1.0
            && params.head_size.abs() <= 1.0
            && params.shoulder_width.abs() <= 1.0
            && record.composites.femininity.abs() <= 1.0
            && record.composites.mass.abs() <= 1.0;
        if !classic {
            skipped.push(seed);
            continue;
        }
        built += 1;
        let skeleton = record.skeleton();
        // The head this record actually builds — see the note at the width
        // ruler above, which had the same defect (#179).
        let body = build_body(
            &skeleton,
            &CageConfig::default(),
            BODY_SUBDIVISIONS,
            &HeadTraits::of(&record.composites),
        )
        .expect("the body meshes");
        let rig = Rig::from_skeleton(&skeleton).expect("the body rigs");
        let Some(skull) = Skull::measure(&body, &rig) else {
            continue;
        };
        let at = rig.joints[*rig.in_zone(Zone::Head).first().expect("a head")].position;
        let (throat, crown) = skull.throat_and_crown();
        let (chin, crown, throat) = (at.y + skull.chin(), at.y + crown, at.y + throat);

        // Bisected, like every other measurement in this crate: binning vertices
        // into height bands reports ripple that is not in the mesh.
        //
        // **The width of a slice, not a chord across it** (#148). This used to
        // fire sideways at the head joint's own `z` alone, which crosses an
        // off-centre section on a chord — the same trap `NECK_LOBE`'s docstring
        // records for an earlier probe. It went unnoticed while the neck's rear
        // lobe stood still; #148 pulled the lobe in, the chord at the joint's
        // `z` moved with it, and this ruler drifted 0.005 for a change the
        // lateral silhouette barely sees. Taking the widest reading across the
        // body's depth measures the silhouette the eye actually reads.
        let half_width = |y: f32| {
            let mut widest = 0.0f32;
            let mut probe = at.z - 0.18;
            while probe <= at.z + 0.12 {
                let (mut inside, mut outside) = (0.0f32, 0.40f32);
                for _ in 0..32 {
                    let mid = 0.5 * (inside + outside);
                    if body.contains(glam::Vec3::new(at.x + mid, y, probe)) {
                        inside = mid;
                    } else {
                        outside = mid;
                    }
                }
                widest = widest.max(inside);
                probe += 0.02;
            }
            widest
        };

        // Down from the throat to where the body is half again as wide as the
        // narrowest point of the neck: the shoulder line as an eye reads it.
        let (mut narrowest, mut y) = (f32::MAX, throat);
        while y > throat - 0.30 {
            narrowest = narrowest.min(half_width(y));
            if half_width(y) > narrowest * 1.5 {
                break;
            }
            y -= 0.001;
        }

        // **0.52 to 0.46, a ratchet rather than a fix** (#125). The bound has
        // always been the state and the eight-head figure it quotes is 0.33.
        // Giving the neck the forward lean the Quaternius reference has — its
        // neck node sits behind BOTH its parent and its child — seats the neck
        // further inside the shoulder mass, so the flare reaches higher and the
        // visible neck shortens on every one of these seeds: 0.423–0.472 to
        // 0.351–0.443.
        //
        // Not to 0.33, and what is still missing is not length. The reference's
        // surface reaches 2.0 to 2.4 times as far behind its neck axis as its
        // throat reaches in front, and ours reads 0.91 — measured from the
        // column's own axis, after a first attempt read 2.50 by measuring from
        // the midline while the axis had moved. Axis-free: the section at
        // mid-neck is 103 mm deep against the reference's 167. That is mass
        // this cage cannot express and it is #125's remaining half.
        //
        // **0.46 to 0.44, a ratchet on a state that did not move** (#129). No
        // geometry changed for this: the seeds read 0.385 to 0.429 today and
        // read the same before, and the bound is simply brought down onto them
        // so a regression cannot hide in the slack. It is still the state and
        // still not the target.
        //
        // **0.44 to 0.475, and it is the RULER that moved, not the neck**
        // (#148). Every figure above was read by the chord probe; the
        // silhouette probe reads the same bodies at 0.423–0.472, because a
        // wider `narrowest` raises the stop threshold and the walk finds the
        // shoulder line lower. Measured under this probe, #148's nape tuck
        // moved seeds 0, 3 and 7 by nothing at four decimals and brought 13
        // and 21 DOWN by 0.005 and 0.004 — the invariance the chord probe
        // lacked, and the reason it was replaced rather than its bound eased.
        // The bound is re-based onto the new instrument's state with the same
        // few-thousandths of slack the old one carried. Numbers on the two
        // rulers are not comparable.
        //
        // **And what the remaining 0.10 is made of, which is why no coefficient
        // in the neck reaches it.** `examples/neckaudit` prints this same span
        // broken into its four owners. Across these seeds:
        //
        // ```text
        //   chin to the head's own floor      42.6 – 57.8 mm   57–60%
        //   that floor to the neck joint      12.7 – 17.8       17–18%
        //   the neck joint to girdle's crown   2.1 –  5.3        2– 5%
        //   the crown to the shoulder line    15.7 – 28.7       20–27%
        // ```
        //
        // The neck BONE owns two to five millimetres of it, because the girdle's
        // crown sits directly under the neck joint by construction — the joint
        // is `girdle_y` plus a floor of `1.02 · girdle_r` and the crown is
        // `girdle_y + girdle_r`. Most of what an eye reads as neck is head-owned
        // surface below the chin, and the rest is the girdle's shoulder. #93,
        // #107 and #125 all tuned the neck; this is why each of them moved the
        // number by so much less than its own arithmetic predicted.
        // The ratchet judges bodies inside the classic range it was measured
        // over. Generator 2 (#160) deliberately rolls rare extremes past ±1,
        // and a `neck_length` of +2 is MEANT to read as an unusually long
        // neck — the wild band only refuses a neck longer than the head that
        // tops it, which is where unusual ends and detached begins.
        // **0.535 to 0.66, and this time the NECK moved** (#164). Measured over
        // the first twenty-four seeds, the six classic bodies now read 0.462,
        // 0.480, 0.503, 0.564, 0.623 and 0.637 where the bound was 0.535, and
        // the default body's rendered height went 1.724 m to 1.733 for the same
        // reason. The cause is one swept constant: `neck_y`'s floor buys the
        // girdle's neck-socket clearance in neck BONE at 1.02 girdle radii, and
        // the allometric girth grows the girdle enough that 1.02 stopped
        // clearing — 1.12 is where the 400-roll gate goes green again, and a
        // floor of 1.12 exceeds the neck's own length term at neutral, so it
        // binds on every body rather than on heavy ones.
        //
        // **This is a re-base onto a body nobody has judged yet, which is not
        // what this ratchet is for**, so it is recorded as a debt rather than a
        // decision: #174 owns the neck floor, and the number here comes down
        // when it lands. What makes it a cage question rather than a coefficient
        // one is that every bone in the trunk is a multiple of `girdle_r` — the
        // chest gap, the neck floor — so the trunk cannot thicken without
        // lengthening, and no coefficient in this file can separate them.
        //
        // **0.66 to 0.645, which is a tightening onto the state and NOT the
        // repayment the paragraph above promised** (#174). The neck floor is
        // fixed: it is a computed clearance now instead of a blanket 1.12
        // girdle radii, it no longer binds on the default body, and over the
        // 400 rolled records it binds on 172 rather than 234. **It moves this
        // ruler by nothing, because it never bound on the body this ruler
        // reads.** Seed 21 is the only classic body among the five swept here,
        // and its neck bone is its own length term — 0.1391 m against a floor
        // of 0.1201 under #164 and 0.1098 under #174 — so `max` picked the
        // length term before and picks it now. The ratio reads 0.637 either
        // way.
        //
        // So the paragraph above misattributed its own regression, and the
        // arithmetic to catch it was one subtraction: a floor cannot move a
        // body it does not bind on. What is left to own it is the rest of
        // #164 — the girth that grew `girdle_r` itself, which lifts
        // `girdle_y` through `torso_min` and the chest gap, and the retired
        // `build`/`muscle` axes, which changed which body seed 21 even is.
        // Neither is a debt this issue can pay, and 0.645 is the state plus
        // the same few thousandths of slack every re-base above carries.
        //
        // The previous re-base, kept because its lesson is the opposite one:
        //
        // **0.475 to 0.535, and it is the POPULATION that moved, not the
        // neck** (#160). The bound has always been the sweep's own state plus
        // slack, and generator 2 redrew what these five seeds roll: the one
        // still-classic body (21, neck +0.64 on shoulders −0.84) reads 0.528
        // where no old seed happened to pair those. Geometry is untouched —
        // the default body reads as it did — so this is a re-base onto the
        // new population, same instrument, same slack, still the state and
        // still not the 0.33 target.
        // **0.655 DOWN to 0.525, and it is the first time this bound has ever
        // come down** (#179). Two corrections did it, and both are the ruler
        // rather than the neck. The band now reads the composites, so the wild
        // bodies that were dragging it — `mass` −2.48, `femininity` −2.28 —
        // are outside it where they always belonged; and the sample is the
        // first six classic bodies rather than five fixed seeds, so it is a
        // population again instead of whatever the last bump left behind.
        //
        // Those six are seeds 4, 5, 6, 11, 12 and 13, and they read 0.4147,
        // 0.4175, 0.4182, 0.4383, 0.4448 and 0.5191. The bound is the worst of
        // them plus the few thousandths of slack every re-base carries.
        //
        // **The trend this comment used to warn about was mostly the band.**
        // Read the re-bases in order — 0.44, 0.475, 0.535, 0.66, 0.645, 0.655 —
        // against a canon of 0.33 that never moved; #169 added the last of
        // those and was wrong to, loosening a bound because a wild body had
        // walked into a filter that could not see it. Three of the earlier ones
        // were the instrument or the population rather than the body. What is
        // left after the correction is a classic population at 0.41 to 0.52
        // against a canon of 0.33 — a real shortfall, and a much smaller one
        // than 0.655 suggested.
        //
        // **`examples/neckaudit` reads the same bodies about 2.5% lower** —
        // seed 21 at 0.552 against this ruler's 0.566 — and the difference is
        // the FACE. It builds through `Avatar::build`, which carves features
        // and relief into the head; this builds through `build_body`, which
        // stops after the skull shaping. `Skull::chin` is a crest on the
        // midline profile and the carve moves it, which is #133. Neither
        // number is wrong; they are two bodies, and the one with a face is the
        // one anybody looks at.
        //
        // The breakdown in `examples/neckaudit` says why no coefficient in the
        // neck reaches the canon: most of this span is head-owned surface below
        // the chin, and on the two wild bodies it is the neck JOINT floating up
        // to 60 mm above the girdle's crown, which is the clearance floor
        // scaling with a girdle their composites shrank. Closing either is a
        // cage question.
        //
        // **0.525 to 0.535, and it is the collar this ruler was reading**
        // (#301). `HeadTraits::jaw_breadth` used to hold its lateral multiplier
        // at full strength down to the head's floor, and on a masculine body
        // that was a 10 mm step in half-width at the head/neck boundary — the
        // turtleneck collar #301 removed. This walk stops where the body is
        // half again as wide as the neck's narrowest, and the step tripped it
        // early: over the six classic seeds, 6 read 0.524 with the collar and
        // 0.529 without, 11 read 0.404 and 0.409, and the other four moved by
        // nothing at four decimals — the two that moved are the two whose
        // frame axis is masculine enough for the step to be the widest thing
        // at the collar, and the shoulder line is found a few millimetres
        // lower once the width rises smoothly. A ruler that reads a seam as a
        // shoulder is not reading a neck; the bound is the honest state plus
        // the usual slack.
        let bound = 0.535;
        let ratio = (chin - y) / (crown - chin);
        assert!(
            ratio < bound,
            "seed {seed}: the chin sits {:.1} mm above the shoulder line on a \
             {:.1} mm head, a ratio of {ratio:.3}. The eight-head figure puts it \
             near 0.33; this shipped at 0.480 before #93 shortened the girdle's \
             neck floor.",
            (chin - y) * 1000.0,
            (crown - chin) * 1000.0
        );
    }
}

/// How far the built sole may sit from the plan's own ground plane, in metres.
///
/// A millimetre. The plan puts its bodies on `y = 0` and every consumer trusts
/// it — `Extremities::build` measures stature from it, `stand_off` reads the
/// rest pose against it, and the footing solve plants contacts at it — so an
/// error here is not a foot defect, it is a systematic offset applied to the
/// whole body and to every clearance measured on it.
///
/// **Three millimetres, and the figure is the construction's guarantee rather
/// than a hope.** Measured over the seed set below: five of the six land at
/// 0.0 mm exactly, because the foot's level run is well conditioned — its nodes
/// are large and have neighbours their own size, so what they ask for is what
/// subdivision delivers. The sixth carries 2.4 mm, from the stub that closes the
/// heel: a short node between larger ones, whose delivered share genuinely moves
/// with the body around it and which no single constant can pin.
///
/// The baseline this replaced, on the same seeds: −9.2, +1.7, −12.8, −9.6, −4.4
/// and −11.9 mm.
const SOLE_ON_PLANE: f32 = 0.003;

/// How much the sole may vary along its own length, in metres.
///
/// A convex sole rocks: it bears on one band while the rest hangs clear, and
/// once the ankle articulates a foot pitched onto its heel or its toe rests on a
/// rim standing above its own deepest point rather than on the sole itself.
///
/// **Three millimetres, and read this bound beside [`SOLE_ON_PLANE`] rather than
/// alone.** At the band resolution below the profile went from 3.8 mm of spread
/// to 2.4 mm, which is a modest ratchet; what moved decisively is *where* those
/// bands sit. Before: −9.2 to −5.4 mm, the whole sole under the floor. After:
/// −0.0 to +2.4 mm, the whole sole on it. `examples/footaudit` reads the
/// convexity itself at a finer resolution with a ray cast — 7.8 mm to 2.1 mm —
/// and remains the instrument that owns that figure.
const SOLE_FLATNESS: f32 = 0.003;

/// The share at each end of the foot excluded from the flatness bound.
///
/// A real sole rounds up at the heel and the toe and so does this one; the
/// contact patch is what has to be flat. An eighth at each end, which is the
/// resolution `examples/footaudit` prints its profile at.
const SOLE_ENDS: f32 = 0.125;

#[test]
fn the_body_stands_on_the_plan_s_own_ground_plane() {
    // **#220, and the reason it is a body test rather than a foot test.** The
    // sole sat 11.7 mm BELOW `y = 0` and no test noticed for weeks, because the
    // two numbers that decide it were never tied together: `foot_y` was a
    // measured fraction of stature and the sole's actual depth is set by the
    // ball's radius, so #164's per-site girth moved one and left the other.
    //
    // `foot_y` is now derived from that radius, which is what makes this
    // assertion hold by construction rather than by luck — and this test is what
    // will catch the next thing that moves out from under it.
    let mut stood: Vec<(i64, f32)> = Vec::new();
    for seed in [0_i64, 3, 7, 19, 42, 101] {
        let record = AvatarRecord::rolled(
            "stance",
            Archetype::Humanoid(HumanoidParams::default()),
            seed,
        );
        let avatar = symbios_avatar::Avatar::build_for_shape(&record)
            .unwrap_or_else(|| panic!("seed {seed} would not build"));
        let low = avatar
            .parts
            .body
            .positions
            .iter()
            .fold(f32::MAX, |low, at| low.min(at.y));
        stood.push((seed, low));
    }
    let worst = stood.iter().copied().fold((0, 0.0f32), |worst, at| {
        if at.1.abs() > worst.1.abs() {
            at
        } else {
            worst
        }
    });
    assert!(
        worst.1.abs() < SOLE_ON_PLANE,
        "seed {} stands on y = {:.4}, {:.1} mm off the plan's ground plane; all seeds: {:?}",
        worst.0,
        worst.1,
        worst.1 * 1000.0,
        stood
            .iter()
            .map(|(seed, y)| (*seed, (y * 10000.0).round() / 10.0))
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_sole_is_flat_along_the_foot_it_stands_on() {
    // The other half of #220: landing the sole on the plane is not the same as
    // landing it FLAT. The foot's nodes do not share a radius, so a single
    // section multiplier asked each of them for a different depth and the sole
    // came out as four capsules tangent to a curve — deepest at the ball, 7.8 mm
    // clear at the toe. Each section is now solved for the depth it must reach.
    //
    // Measured on the built body rather than on `Foot::build`, because the
    // humanoid does not use that path at all: its foot is nodes in the capsule
    // graph, which is exactly why `foot.rs`'s own level-sole test passed
    // throughout.
    let record = AvatarRecord::rolled("stance", Archetype::Humanoid(HumanoidParams::default()), 0);
    let avatar = symbios_avatar::Avatar::build_for_shape(&record).expect("the body builds");

    // Selected by SKIN WEIGHT, not by zone label, which is the same selection
    // `examples/footaudit` makes and for the same reason: the zone array marks a
    // few dozen vertices on the foot and they clump around the node rings, so
    // banding them leaves gaps in the middle of the sole. `Patch::held_by` asks
    // which vertices the foot's joints actually carry, and answers with the
    // surface.
    let joints = avatar.rig.extremity_joints(Limb::HindLeft);
    assert!(!joints.is_empty(), "the body has no foot to stand on");
    let patch = Patch::held_by(&avatar.parts.body, &avatar.parts.weights, &joints);
    // **Read the sole by ray cast, not by binning vertices** (#305, #306).
    // The vertex profile this used to take reported a ring's SIDE row as a
    // hollow: the sole sections are so shallow that the second row up a ring
    // still faces the ground, and a band that straddles a ring boundary can
    // hold that row and none of the bottom — 5.6 mm, from a vertex 28 mm off
    // the centre line, twice over while every band holding sole read within
    // 0.9. `Patch::footprint` casts rays up from a grid under the foot and is
    // the instrument `examples/footaudit` owns the convexity figure with; its
    // hits are the underside at the grid's points and nothing else.
    let print = patch.footprint(&avatar.parts.body, 48);
    let feet: Vec<(f32, f32)> = print.hits().map(|(at, height)| (at.y, height)).collect();
    assert!(feet.len() > 32, "only {} cells under the foot", feet.len());
    let back = feet.iter().map(|(z, _)| *z).fold(f32::MAX, f32::min);
    let front = feet.iter().map(|(z, _)| *z).fold(f32::MIN, f32::max);
    let length = front - back;
    assert!(length > 0.05, "the foot measured {length} m long");

    // Bucket by position along the foot and take the lowest in each, which is
    // the sole's own profile.
    const BANDS: usize = 10;
    let mut profile = [None; BANDS];
    for (z, y) in feet {
        let band = ((((z - back) / length) * BANDS as f32) as usize).min(BANDS - 1);
        let low: &mut Option<f32> = &mut profile[band];
        *low = Some(low.map_or(y, |low| low.min(y)));
    }

    // A real sole rounds up at the heel and the toe, and so does this one; the
    // contact patch is what has to be flat.
    let skip = (BANDS as f32 * SOLE_ENDS).round().max(1.0) as usize;
    let _ = Zone::Extremity(Limb::HindLeft);
    let contact: Vec<f32> = profile[skip..BANDS - skip]
        .iter()
        .flatten()
        .copied()
        .collect();
    assert!(contact.len() >= 6, "only {} bands held sole", contact.len());

    let floor = contact.iter().copied().fold(f32::MAX, f32::min);
    let rim = contact.iter().copied().fold(f32::MIN, f32::max);
    assert!(
        rim - floor < SOLE_FLATNESS,
        "the sole varies by {:.1} mm along its contact patch: {:?}",
        (rim - floor) * 1000.0,
        contact
            .iter()
            .map(|y| (y * 10000.0).round() / 10.0)
            .collect::<Vec<_>>()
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
                symbios_avatar::Avatar::build(&record).is_some(),
                "rerolled winged seed {seed} does not build"
            );
        }
    }
    assert!(crosses > 20, "only {crosses} crosses in 400 rolls");
}
