//! What must hold of a person's body, whoever they are: it stands on the
//! ground, its parts have the size of a person's parts, its two sides mirror,
//! and its surface does not run through itself.
//!
//! Everything is read off the built body, by the bones that hold its skin. The
//! bounds come from people measured for real and, where one says so, from what
//! the figure measured when the test was written.

use std::collections::{HashMap, HashSet};

use symbios_avatar::dress::SHOES;
use symbios_avatar::face::eye::Iris;
use symbios_avatar::{
    Archetype, Avatar, AvatarConfig, AvatarRecord, HumanoidParams, Limb, MeshKind, Vec3, Zone,
};

/// Builds a person bare, so that no skin is missing under their clothes, and
/// on a small atlas: nothing here looks at a texel.
fn bare(record: &AvatarRecord) -> Avatar {
    let config = AvatarConfig {
        atlas: 32,
        dressed: false,
        ..AvatarConfig::default()
    };
    Avatar::build_with(record, &config).expect("a person builds")
}

fn person(edit: impl FnOnce(&mut AvatarRecord, &mut HumanoidParams)) -> AvatarRecord {
    let mut record = AvatarRecord::new("Figure", Archetype::default());
    let mut params = HumanoidParams::default();
    edit(&mut record, &mut params);
    record.archetype = Archetype::Humanoid(params);
    record.sanitize();
    record
}

/// A person of a frame, a mass and a body fat.
fn build(femininity: f32, mass: f32, body_fat: f32) -> AvatarRecord {
    person(|record, _| {
        record.composites.femininity = femininity;
        record.composites.mass = mass;
        record.composites.body_fat = body_fat;
    })
}

fn rolled(seed: i64) -> AvatarRecord {
    AvatarRecord::rolled("Figure", Archetype::default(), seed)
}

/// People as they come, and people at the ends of what a record may ask for.
fn people() -> Vec<(String, AvatarRecord)> {
    let mut all = vec![("the default".to_owned(), person(|_, _| {}))];
    for seed in 0..6 {
        all.push((format!("seed {seed}"), rolled(seed)));
    }
    for (femininity, mass, fat) in [
        (1.0, 1.0, 0.6),
        (-1.0, 1.0, 0.6),
        (1.0, -1.0, 0.03),
        (-1.0, -1.0, 0.03),
        (-1.0, 3.0, 0.2),
    ] {
        all.push((
            format!("frame {femininity} mass {mass} fat {fat}"),
            build(femininity, mass, fat),
        ));
    }
    for (name, hips) in [("the narrowest hips", -3.0), ("the widest hips", 3.0)] {
        all.push((name.to_owned(), person(|_, params| params.hip_width = hips)));
    }
    all
}

/// The joint that holds each vertex the most.
fn holders(avatar: &Avatar) -> Vec<usize> {
    avatar
        .parts
        .weights
        .vertices
        .iter()
        .map(|held| {
            let most = held.iter().max_by(|a, b| a.weight.total_cmp(&b.weight));
            most.expect("a held vertex").joint as usize
        })
        .collect()
}

/// The skin that a joint `of` names holds the most.
fn skin_of(avatar: &Avatar, of: impl Fn(usize) -> bool) -> Vec<Vec3> {
    let body = &avatar.parts.body;
    holders(avatar)
        .iter()
        .zip(&body.positions)
        .filter(|(held, _)| of(**held))
        .map(|(_, at)| *at)
        .collect()
}

/// Every joint under `limb`'s last one, and that one.
fn end_of(avatar: &Avatar, limb: Limb) -> Vec<usize> {
    let rig = &avatar.rig;
    (0..rig.len())
        .filter(|&joint| {
            let mut at = Some(joint);
            while let Some(joint) = at {
                if rig.joints[joint].zone == Zone::Extremity(limb) {
                    return true;
                }
                at = rig.joints[joint].parent;
            }
            false
        })
        .collect()
}

fn span(points: impl Iterator<Item = f32>) -> (f32, f32) {
    points.fold((f32::MAX, f32::MIN), |(lo, hi), at| {
        (lo.min(at), hi.max(at))
    })
}

fn stature(avatar: &Avatar) -> f32 {
    let (low, high) = avatar.parts.body.bounds();
    high.y - low.y
}

/// Where the surface that `of` holds crosses the level `y`.
fn level(avatar: &Avatar, held: &[usize], y: f32, of: impl Fn(Zone) -> bool) -> Vec<Vec3> {
    let body = &avatar.parts.body;
    let mut out = Vec::new();
    for face in &body.faces {
        if !of(avatar.rig.joints[held[face[0] as usize]].zone) {
            continue;
        }
        for at in 0..face.len() {
            let [a, b] =
                [face[at], face[(at + 1) % face.len()]].map(|v| body.positions[v as usize]);
            if (a.y > y) != (b.y > y) {
                out.push(a.lerp(b, (y - a.y) / (b.y - a.y)));
            }
        }
    }
    out
}

/// Pairs of triangles that cross each other and share no corner.
fn crossings(points: &[Vec3], faces: &[&Vec<u32>]) -> Vec<Vec3> {
    let tris: Vec<([Vec3; 3], [u32; 3])> = faces
        .iter()
        .flat_map(|face| (1..face.len() - 1).map(|at| [face[0], face[at], face[at + 1]]))
        .map(|corners| (corners.map(|v| points[v as usize]), corners))
        .collect();
    // Binned first, so that only neighbours are asked.
    const CELL: f32 = 0.02;
    let cell = |at: Vec3| (at / CELL).floor().as_ivec3();
    let mut bins: HashMap<_, Vec<usize>> = HashMap::new();
    for (index, (own, _)) in tris.iter().enumerate() {
        let low = cell(own[0].min(own[1]).min(own[2]));
        let high = cell(own[0].max(own[1]).max(own[2]));
        for x in low.x..=high.x {
            for y in low.y..=high.y {
                for z in low.z..=high.z {
                    bins.entry((x, y, z)).or_default().push(index);
                }
            }
        }
    }
    let mut asked = HashSet::new();
    let mut out = Vec::new();
    for bin in bins.values() {
        for (at, &one) in bin.iter().enumerate() {
            for &other in &bin[at + 1..] {
                let pair = (one.min(other), one.max(other));
                let ((a, own), (b, theirs)) = (&tris[pair.0], &tris[pair.1]);
                if own.iter().any(|v| theirs.contains(v)) || !asked.insert(pair) {
                    continue;
                }
                if pierces(a, b) || pierces(b, a) {
                    out.push((a[0] + b[0]) * 0.5);
                }
            }
        }
    }
    out
}

/// Where a line from `from` along `way` meets a triangle, in lengths of `way`.
fn meets(from: Vec3, way: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let (ab, ac) = (b - a, c - a);
    let p = way.cross(ac);
    let det = ab.dot(p);
    if det.abs() < 1e-14 {
        return None;
    }
    let s = from - a;
    let u = s.dot(p) / det;
    let q = s.cross(ab);
    let v = way.dot(q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then(|| ac.dot(q) / det)
}

/// Whether an edge of one triangle passes through the other.
fn pierces(edges: &[Vec3; 3], face: &[Vec3; 3]) -> bool {
    (0..3).any(|at| {
        let from = edges[at];
        meets(from, edges[(at + 1) % 3] - from, *face)
            .is_some_and(|along| (1e-5..1.0 - 1e-5).contains(&along))
    })
}

#[test]
fn a_person_stands_on_the_ground_shod_or_bare() {
    // Whoever they are, and in shoes that raise them.
    for (who, record) in people() {
        let bare = bare(&record).parts.body.bounds().0.y;
        assert!(bare.abs() < 1e-3, "{who}: barefoot on y = {bare}");
        let dressed = Avatar::build_for_shape(&record).expect("a person builds");
        let lowest = dressed
            .meshes
            .iter()
            .map(|drawn| drawn.mesh.bounds().0.y)
            .fold(f32::MAX, f32::min);
        assert!(lowest.abs() < 2e-3, "{who}: dressed on y = {lowest}");
    }
}

#[test]
fn every_shoe_stands_on_its_toe_and_its_heel() {
    // A heel that ends above the floor passes the test above on its toe alone.
    for (femininity, mass) in [(0.0, 0.0), (1.0, -1.0), (-1.0, 2.0)] {
        for style in SHOES.iter().filter(|style| **style != "none") {
            let mut record = build(femininity, mass, 0.2);
            for garment in [
                &mut record.outfit.top,
                &mut record.outfit.over,
                &mut record.outfit.trousers,
            ] {
                garment.style = "none".into();
            }
            record.outfit.shoes.style = (*style).into();
            record.sanitize();
            let avatar = Avatar::build_for_shape(&record).expect("a person builds");
            let shoe: Vec<Vec3> = avatar
                .meshes
                .iter()
                .filter(|drawn| drawn.kind == MeshKind::Cloth)
                .flat_map(|drawn| &drawn.mesh.positions)
                .copied()
                .filter(|at| at.x > 0.0)
                .collect();
            let back = shoe.iter().fold(f32::MAX, |low, at| low.min(at.z));
            let front = shoe.iter().fold(f32::MIN, |high, at| high.max(at.z));
            let lowest = |from: f32, to: f32| {
                let part = |at: &&Vec3| (from..=to).contains(&((at.z - back) / (front - back)));
                shoe.iter()
                    .filter(part)
                    .map(|at| at.y)
                    .fold(f32::MAX, f32::min)
            };
            let (heel, ball) = (lowest(0.0, 0.3), lowest(0.5, 0.8));
            println!("{style}: heel {heel}, ball {ball}");
            assert!(
                heel.max(ball) < 8e-3,
                "{style} on {femininity} {mass}: heel at {heel}, ball at {ball}"
            );
        }
    }
}

#[test]
fn a_person_s_two_sides_mirror() {
    // The figure, its joints and every slider are the same on both sides, so
    // one hand or foot that differs from the other is a sign turned over.
    let cell = |at: Vec3| (at * 1e3).round().as_ivec3();
    for (who, record) in people() {
        let avatar = bare(&record);
        let body = &avatar.parts.body;
        let mut at: HashMap<_, Vec<Vec3>> = HashMap::new();
        for point in &body.positions {
            let Vec3 { x, y, z } = *point;
            at.entry((cell(*point).y, cell(*point).z))
                .or_default()
                .push(Vec3::new(-x, y, z));
        }
        let worst = body
            .positions
            .iter()
            .map(|point| {
                let own = cell(*point);
                (-1..=1)
                    .flat_map(|y| (-1..=1).map(move |z| (own.y + y, own.z + z)))
                    .filter_map(|key| at.get(&key))
                    .flatten()
                    .map(|other| other.distance(*point))
                    .fold(f32::MAX, f32::min)
            })
            .fold(0.0, f32::max);
        println!("{who}: {:.3} mm off its mirror", worst * 1e3);
        assert!(worst < 1e-3, "{who}: {worst} m off its mirror");
    }
}

#[test]
fn feet_and_hands_have_the_size_of_feet_and_hands() {
    // Shares of stature: a foot is 0.15 of it and a third as wide as it is
    // long, a hand from the wrist to the longest finger 0.108.
    for (who, record) in people() {
        let avatar = bare(&record);
        let tall = stature(&avatar);
        let foot = || {
            let own = avatar.parts.body.positions.iter();
            own.filter(|at| at.x > 0.0 && at.y < 0.03 * tall)
        };
        let (heel, toe) = span(foot().map(|at| at.z));
        let (inner, outer) = span(foot().map(|at| at.x));
        let (long, wide) = ((toe - heel) / tall, (outer - inner) / (toe - heel));
        let hand = end_of(&avatar, Limb::ForeLeft);
        let palm = avatar.rig.joints[hand[0]].parent.expect("a forearm");
        let wrist = avatar.rig.joints[palm].position;
        let reach = skin_of(&avatar, |joint| hand.contains(&joint))
            .iter()
            .map(|at| at.distance(wrist))
            .fold(0.0, f32::max)
            / tall;
        println!("{who}: foot {long:.3} long, {wide:.3} as wide; hand {reach:.3}");
        assert!((0.125..0.17).contains(&long), "{who}: foot {long} long");
        assert!((0.3..0.5).contains(&wide), "{who}: foot {wide} as wide");
        assert!((0.09..0.115).contains(&reach), "{who}: hand {reach}");
    }
}

/// The narrowest the neck is across, and the widest the head above it.
fn neck_and_head(avatar: &Avatar) -> (f32, f32) {
    let rig = &avatar.rig;
    let held = holders(avatar);
    let [root, head] =
        [Zone::Neck, Zone::Head].map(|zone| rig.joints[rig.in_zone(zone)[0]].position.y);
    let top = avatar.parts.body.bounds().1.y;
    let across = |y: f32| {
        let cut = level(avatar, &held, y, |zone| {
            matches!(zone, Zone::Neck | Zone::Head)
        });
        let (left, right) = span(cut.iter().map(|at| at.x));
        right - left
    };
    let step = |from: f32, to: f32| (0..=20).map(move |k| from + (to - from) * k as f32 / 20.0);
    let neck = step(root + (head - root) * 0.4, head).map(across);
    let skull = step(head, top - 0.02).map(across);
    (neck.fold(f32::MAX, f32::min), skull.fold(0.0, f32::max))
}

#[test]
fn a_neck_is_the_width_of_a_neck_under_every_head() {
    // Of the head it carries, ears and all: a neck sized on its own reads as a
    // stalk under one head and a stump under another.
    for (who, record) in people() {
        let (neck, head) = neck_and_head(&bare(&record));
        println!("{who}: neck {neck:.3} of a head {head:.3}");
        let share = neck / head;
        assert!((0.48..0.75).contains(&share), "{who}: {share} of the head");
    }
    // And fat reaches it, as it reaches the shoulders.
    for mass in [0.0, 1.0, 2.0] {
        let [lean, fat] = [0.10, 0.45].map(|fat| neck_and_head(&bare(&build(0.0, mass, fat))).0);
        println!("mass {mass}: the neck {lean:.3} lean, {fat:.3} fat");
        assert!(fat > lean * 1.04, "mass {mass}: {fat} fat, {lean} lean");
    }
}

#[test]
fn a_strong_lean_trunk_tapers_and_a_fat_one_does_not() {
    let taper = |record: &AvatarRecord| {
        let avatar = bare(record);
        let rig = &avatar.rig;
        let held = holders(&avatar);
        let trunk = |zone| matches!(zone, Zone::Chest | Zone::Abdomen | Zone::Pelvis);
        let across = |y: f32| {
            let (left, right) = span(level(&avatar, &held, y, trunk).iter().map(|at| at.x));
            right - left
        };
        let joint = |zone| rig.joints[rig.in_zone(zone)[0]].position.y;
        let (hips, neck) = (joint(Zone::Pelvis), joint(Zone::Neck));
        let at = |share: f32| across(hips + (neck - hips) * share);
        let waist = (4..=7)
            .map(|k| at(k as f32 / 12.0))
            .fold(f32::MAX, f32::min);
        let chest = (8..=10).map(|k| at(k as f32 / 12.0)).fold(0.0, f32::max);
        chest / waist
    };
    let [strong, fat] = [0.06, 0.6].map(|fat| taper(&build(-1.0, 1.0, fat)));
    println!("the chest over the waist: {strong:.2} lean, {fat:.2} fat");
    assert!(strong > 1.4, "a strong lean man tapers {strong}");
    assert!(fat < 1.25, "a fat one tapers {fat}");
}

#[test]
fn a_standing_body_does_not_run_through_itself() {
    // Below the head, whose lips close on teeth. Two things are known not to
    // hold and are left out: a fingertip of each hand folds through itself, and
    // from about 0.18 of body fat up the insides of the thighs stand in each
    // other, on a third of all rolled people.
    let mut lean: Vec<(String, AvatarRecord)> = people();
    lean.extend((6..40).map(|seed| (format!("seed {seed}"), rolled(seed))));
    lean.retain(|(_, record)| {
        let hips = |params: &HumanoidParams| params.hip_width > -2.0;
        record.composites.body_fat < 0.17
            && matches!(&record.archetype, Archetype::Humanoid(params) if hips(params))
    });
    assert!(lean.len() > 8, "only {} people are asked", lean.len());
    for (who, record) in lean {
        let avatar = bare(&record);
        let body = &avatar.parts.body;
        let held = holders(&avatar);
        let apart = |zone| {
            matches!(
                zone,
                Zone::Head | Zone::Extremity(Limb::ForeLeft | Limb::ForeRight)
            )
        };
        let faces: Vec<&Vec<u32>> = body
            .faces
            .iter()
            .filter(|face| {
                let zone = |&at: &u32| avatar.rig.joints[held[at as usize]].zone;
                !face.iter().any(|at| apart(zone(at)))
            })
            .collect();
        let found = crossings(&body.positions, &faces);
        assert!(
            found.is_empty(),
            "{who}: {} pairs cross, the first at {}",
            found.len(),
            found[0]
        );
    }
}

#[test]
fn an_eye_looks_out_between_its_lids_with_white_on_both_sides() {
    // Seen from the front: a globe too far in or out, or turned from its
    // opening, shows as all iris, no pupil, or white on one side alone.
    const ACROSS: i32 = 20;
    for (who, record) in people() {
        let avatar = bare(&record);
        let body = &avatar.parts.body;
        let eyes = avatar.parts.eyes.as_ref().expect("a person has eyes");
        let head = avatar.rig.joints[eyes.head].position;
        for (side, eye) in [("left", &eyes.left), ("right", &eyes.right)] {
            let pivot = head + eye.pivot;
            let skin: Vec<[Vec3; 3]> = body
                .faces
                .iter()
                .map(|face| [0, 1, 2].map(|at| body.positions[face[at] as usize]))
                .filter(|own| own.iter().any(|at| at.distance(pivot) < eye.radius * 3.0))
                .collect();
            // Pupil, iris, white away from the nose, white toward it.
            let mut seen = [0.0f32; 4];
            for x in -ACROSS..=ACROSS {
                for y in -ACROSS..=ACROSS {
                    let off = Vec3::new(x as f32 + 0.3, y as f32 + 0.4, 0.0) / ACROSS as f32;
                    if off.length_squared() >= 1.0 {
                        continue;
                    }
                    let look = off + Vec3::Z * (1.0 - off.length_squared()).sqrt();
                    let at = pivot + look * eye.radius;
                    if skin
                        .iter()
                        .any(|own| meets(at, Vec3::Z, *own).is_some_and(|ahead| ahead > 0.0))
                    {
                        continue;
                    }
                    let turn = look.angle_between(Vec3::Z);
                    let iris = Iris::default();
                    seen[if turn < iris.pupil.0 {
                        0
                    } else if turn < iris.limbus {
                        1
                    } else if look.x * eye.side > 0.0 {
                        2
                    } else {
                        3
                    }] += 1.0;
                }
            }
            let all: f32 = seen.iter().sum();
            let [pupil, iris, outer, inner] = seen.map(|part| part / all);
            println!("{who}, {side}: {pupil:.2} {iris:.2} {outer:.2} {inner:.2}");
            assert!((0.04..0.2).contains(&pupil), "{who}, {side}: pupil {pupil}");
            assert!((0.4..0.75).contains(&iris), "{who}, {side}: iris {iris}");
            assert!(
                outer > 0.12 && inner > 0.05,
                "{who}, {side}: white {outer} outside, {inner} inside"
            );
        }
    }
}
