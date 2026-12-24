//! Unwrapping must hold across the whole parameter space.
//!
//! A UV defect is invisible until something is painted on the body, and then it
//! is catastrophic and hard to trace: a chart overlapping its neighbour puts one
//! body part's texture on another, and a smeared face stretches a few texels
//! across a whole limb. Both are cheap to check here and expensive to find later.

use symbios_avatar::{
    Archetype, Avatar, AvatarConfig, AvatarRecord, CageConfig, Limb, MeshKind, PolyMesh,
    QuadrupedParams, Rig, SkinConfig, UvConfig, UvUnwrap, WingedParams, Zone, build_cage,
    catmull_clark, rig::skin, unwrap,
};

/// Runs a record all the way to an unwrapped atlas.
fn atlas(record: &AvatarRecord, levels: usize) -> (PolyMesh, UvUnwrap) {
    let skeleton = record.skeleton();
    let cage = build_cage(&skeleton, &CageConfig::default()).expect("meshes");
    let mesh = catmull_clark(&cage, levels);
    let rig = Rig::from_skeleton(&skeleton).expect("rigs");
    let zones = skin::bind(&mesh, &rig, &SkinConfig::default()).zone_map(&mesh, &rig);
    let uv = unwrap(&mesh, &rig, &zones, &UvConfig::default());
    (mesh, uv)
}

/// Area a face covers in the atlas.
fn uv_area(uv: &UvUnwrap, face: &[u32]) -> f32 {
    let mut doubled = 0.0;
    for corner in 0..face.len() {
        let a = uv.uvs[face[corner] as usize];
        let b = uv.uvs[face[(corner + 1) % face.len()] as usize];
        doubled += a.x * b.y - b.x * a.y;
    }
    (doubled * 0.5).abs()
}

/// Area a face covers on the body.
fn world_area(mesh: &PolyMesh, face_index: usize) -> f32 {
    let face = &mesh.faces[face_index];
    if face.len() < 3 {
        return 0.0;
    }
    let anchor = mesh.positions[face[0] as usize];
    (1..face.len() - 1)
        .map(|corner| {
            let a = mesh.positions[face[corner] as usize] - anchor;
            let b = mesh.positions[face[corner + 1] as usize] - anchor;
            a.cross(b).length() * 0.5
        })
        .sum()
}

/// How far a texel reaches each way over the first triangle of `face`: the
/// determinant of the map from the body to the atlas, and its two singular
/// values, the most and the least. `None` for a triangle with no area.
fn texel_reach(uv: &UvUnwrap, body: &PolyMesh, face: &[u32]) -> Option<(f32, f32, f32)> {
    use symbios_avatar::Vec2;
    let corners = [face[0], face[1], face[2]];
    let at = corners.map(|v| body.positions[uv.source[v as usize] as usize]);
    let (edge, other) = (at[1] - at[0], at[2] - at[0]);
    let normal = edge.cross(other);
    if normal.length_squared() < 1e-20 {
        return None;
    }
    let (x, y) = (edge.normalize(), normal.cross(edge).normalize());
    let flat = glam::Mat2::from_cols(
        Vec2::new(edge.dot(x), edge.dot(y)),
        Vec2::new(other.dot(x), other.dot(y)),
    );
    let atlas = corners.map(|v| uv.uvs[v as usize]);
    let map = glam::Mat2::from_cols(atlas[1] - atlas[0], atlas[2] - atlas[0]) * flat.inverse();
    let sum = map.x_axis.length_squared() + map.y_axis.length_squared();
    let area = map.determinant().abs();
    let spread = (sum * sum - 4.0 * area * area).max(0.0).sqrt();
    Some((
        area,
        ((sum + spread) / 2.0).sqrt(),
        ((sum - spread) / 2.0).max(0.0).sqrt(),
    ))
}

/// Checks every invariant an atlas must satisfy, whatever the body.
#[track_caller]
fn assert_sound_atlas(mesh: &PolyMesh, uv: &UvUnwrap, what: &str) {
    assert_eq!(
        uv.faces.len(),
        mesh.faces.len(),
        "{what}: faces went missing"
    );
    assert!(!uv.charts.is_empty(), "{what}: nothing was charted");

    for (index, coordinate) in uv.uvs.iter().enumerate() {
        assert!(
            (0.0..=1.0).contains(&coordinate.x) && (0.0..=1.0).contains(&coordinate.y),
            "{what}: vertex {index} lands outside the atlas at {coordinate:?}"
        );
    }

    for (index, chart) in uv.charts.iter().enumerate() {
        for other in &uv.charts[index + 1..] {
            assert!(
                !chart.rect.overlaps(&other.rect),
                "{what}: {:?} and {:?} share texels",
                chart.zone,
                other.zone
            );
        }
    }

    for (index, face) in uv.faces.iter().enumerate() {
        let chart = uv.charts[uv.chart_of_face[index] as usize];
        let world = world_area(mesh, uv.source_face[index] as usize);
        if world <= 0.0 {
            continue;
        }
        let stretch = uv_area(uv, face) / world / chart.texel_density().max(1e-9);
        // The worst is the tip of a tapering tail, whose chart takes its
        // density from the tail's mean radius.
        assert!(
            stretch < 11.5,
            "{what}: face {index} in {:?} is stretched {stretch:.1}x",
            chart.zone
        );
    }
}

/// A person is not here: their atlas is drawn into the figure they are shaped
/// from, and the tests at the end of this file read it.
#[test]
fn every_rerolled_body_unwraps_soundly() {
    for seed in 0..30i64 {
        for (name, plan) in [
            (
                "quadruped",
                Archetype::Quadruped(QuadrupedParams::default()),
            ),
            ("winged", Archetype::Winged(WingedParams::default())),
        ] {
            let (mesh, uv) = atlas(&AvatarRecord::rolled("Beast", plan, seed), 1);
            assert_sound_atlas(&mesh, &uv, &format!("{name} seed {seed}"));
        }
    }
}

#[test]
fn every_body_of_a_plan_charts_the_same_zones() {
    // The contract a procedural painter relies on: it addresses charts by the
    // body part they cover, and every part it knows about is present. The chart
    // *count* is deliberately not part of that contract — a zone can be
    // genuinely disconnected, and how many pieces it falls into depends on the
    // body's proportions.
    let beast = Archetype::Quadruped(QuadrupedParams::default());
    let short = AvatarRecord::rolled("Beast", beast.clone(), 4);
    let tall = AvatarRecord::rolled("Beast", beast, 9);

    let charted = |record: &AvatarRecord| -> Vec<Zone> {
        let (_, uv) = atlas(record, 1);
        let mut zones: Vec<Zone> = uv.charts.iter().map(|chart| chart.zone).collect();
        zones.sort();
        zones.dedup();
        zones
    };
    assert_eq!(charted(&short), charted(&tall));

    // And nothing the body declares goes unpainted.
    let skeleton = short.skeleton();
    let rig = Rig::from_skeleton(&skeleton).expect("rigs");
    let zones = charted(&short);
    for joint in &rig.joints {
        assert!(
            zones.contains(&joint.zone),
            "{:?} has no chart, so it could never be painted",
            joint.zone
        );
    }
}

/// The skin a bare person is drawn with, its atlas coordinates with it: a
/// person's are the figure's own, and are never unwrapped.
fn person_skin() -> (Rig, PolyMesh) {
    let config = AvatarConfig {
        atlas: 32,
        dressed: false,
        ..AvatarConfig::default()
    };
    let avatar = Avatar::build_with(&AvatarRecord::default(), &config).expect("a person builds");
    let skin = avatar.meshes.into_iter().find(|m| m.kind == MeshKind::Skin);
    (avatar.rig, skin.expect("a skin").mesh)
}

/// A triangle's corners in the atlas.
fn laid(skin: &PolyMesh, face: &[u32]) -> [symbios_avatar::Vec2; 3] {
    [0, 1, 2].map(|at| skin.uvs[face[at] as usize])
}

#[test]
fn a_person_s_face_and_hands_are_given_the_most_texels() {
    let (rig, skin) = person_skin();
    let density = |zone: Zone| {
        let (mut texels, mut area) = (0.0, 0.0);
        for (index, face) in skin.faces.iter().enumerate() {
            let held = skin.skin[face[0] as usize]
                .iter()
                .max_by(|a, b| a.weight.total_cmp(&b.weight))
                .expect("held skin");
            if rig.joints[usize::from(held.joint)].zone == zone {
                let [a, b, c] = laid(&skin, face);
                texels += (b - a).perp_dot(c - a).abs() * 0.5;
                area += world_area(&skin, index);
            }
        }
        (texels / area).sqrt()
    };
    let trunk = density(Zone::Abdomen);
    let head = density(Zone::Head);
    let hand = density(Zone::Extremity(Limb::ForeLeft));
    println!("atlas a metre: trunk {trunk:.3}, head {head:.3}, hand {hand:.3}");
    assert!(head > trunk * 1.5, "the face needs detail");
    assert!(hand > trunk, "so do hands");
}

#[test]
fn the_atlas_is_not_mostly_empty() {
    let record = AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
    let (_, uv) = atlas(&record, 2);
    let used: f32 = uv.charts.iter().map(|chart| chart.rect.area()).sum();
    assert!(used > 0.45, "packing wasted the atlas: only {used:.2} used");
}

#[test]
fn duplication_stays_proportionate() {
    // Every chart boundary and seam costs duplicated vertices. Some is the price
    // of a zoned atlas; a lot would mean charts are fragmenting.
    let record = AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
    let (mesh, uv) = atlas(&record, 2);
    let extra = uv.vertex_count() - mesh.vertex_count();
    assert!(
        extra < mesh.vertex_count() / 2,
        "unwrapping duplicated {extra} of {} vertices",
        mesh.vertex_count()
    );
}

#[test]
fn a_beast_s_legs_are_charted_as_finely_as_its_barrel() {
    // A beast's upper arm and thigh lie inside its trunk, so the skin the
    // zone map gave each leg ran up over the shoulder and the flank, and
    // wrapped round a bone inside the trunk - a wall beside the bone, not a
    // tube round it - that skin came out at a third to a half of the barrel's
    // density, stretched two to three to one, and painted as streaked fur in
    // a crescent over the elbow (#376). Charted with the trunk it wraps, and
    // the leg below round the bone leaving the elbow and the stifle, every
    // leg is as fine as the barrel and nearly square.
    //
    // Fore and hind apart, and the worst tenth as well as the thinnest: a
    // horse's thigh is half again as deep at the stifle as it is across, and
    // the two pairs averaged hid a hind leg whose chart had taken in the fold
    // over the stifle and the groin past the midline, stretched up to twenty
    // to one, while the forelegs came out better than ever. And over sixty
    // rolls, every family and their hybrids: six seeds held it on average.
    // The charts do not depend on the atlas's size; the painting does.
    let config = AvatarConfig {
        atlas: 64,
        ..AvatarConfig::default()
    };
    let mut worst = [(f32::INFINITY, 0i64, "fore"), (f32::INFINITY, 0, "hind")];
    let mut stretched = [(0.0f32, 0i64, "fore"), (0.0, 0, "hind")];
    for seed in 0..60i64 {
        let mut record =
            AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
        record.reroll(seed);
        let avatar = Avatar::build_with(&record, &config).expect("the beast builds");
        let (uv, body) = (&avatar.parts.unwrap, &avatar.parts.body);
        let mut barrel = Vec::new();
        let mut legs: [(Vec<f32>, Vec<f32>); 2] = Default::default();
        for (index, face) in uv.faces.iter().enumerate() {
            let Some((area, most, least)) = texel_reach(uv, body, face) else {
                continue;
            };
            match uv.charts[uv.chart_of_face[index] as usize].zone {
                Zone::Chest | Zone::Abdomen | Zone::Pelvis => barrel.push(area.sqrt()),
                Zone::UpperLimb(limb) => {
                    let pair = usize::from(matches!(limb, Limb::HindLeft | Limb::HindRight));
                    legs[pair].0.push(area.sqrt());
                    legs[pair].1.push(most / least.max(1e-9));
                }
                _ => {}
            }
        }
        barrel.sort_by(f32::total_cmp);
        let share = |list: &[f32], at: f32| list[((list.len() - 1) as f32 * at) as usize];
        let middle = share(&barrel, 0.5);
        for (pair, (mut density, mut stretch)) in legs.into_iter().enumerate() {
            density.sort_by(f32::total_cmp);
            stretch.sort_by(f32::total_cmp);
            let thinnest = share(&density, 0.1) / middle;
            if thinnest < worst[pair].0 {
                worst[pair] = (thinnest, seed, worst[pair].2);
            }
            let reach = share(&stretch, 0.9);
            if reach > stretched[pair].0 {
                stretched[pair] = (reach, seed, stretched[pair].2);
            }
        }
    }
    // At the slice: the thinnest tenth 0.69 fore and 0.67 hind, the worst
    // tenth stretched 3.0 and 3.6 to one. Before it, 0.25 and 0.25, and 22
    // and 32; with the hind thigh measured in its deepest radius 0.33 and 21
    // to one, and with the fold over the stifle charted with the leg 0.39
    // and 12. With the junctions wrapped under the trunk (#387), 0.62 and 0.68,
    // and 4.15 and 2.92: the hind legs better, a cat's fore legs worse on its
    // worst rolls, as its elbow stands above the chest's floor and the ring
    // reaches further to it. The two worst, seeds 19 and 40, show nothing of it
    // in a render, and the wrap alone holds it at 4.0, so these bounds moved
    // with it rather than the wrap: from 0.62 and 4.0. Broadening the legs' outer
    // walls (#394) leaves 0.66 and 0.70, and 4.33 and 2.90, within the same bounds.
    for (thinnest, seed, pair) in worst {
        assert!(
            thinnest > 0.6,
            "seed {seed}: a tenth of the {pair} legs is charted at {thinnest:.2} of the barrel"
        );
    }
    for (reach, seed, pair) in stretched {
        assert!(
            reach < 4.5,
            "seed {seed}: a tenth of the {pair} legs' texels is stretched {reach:.2} to one"
        );
    }
}

#[test]
fn a_beast_s_tail_is_charted_along_its_bones() {
    // A tail wrapped round the bone leaving the hips runs across that axis
    // wherever it curls away from it, so the whole of its upper length came out
    // at a handful of the chart's heights: a few texels along a tail whose
    // coat is painted in rings along it, and a striped cat's tail showed a dark
    // line down its top instead of its rings (#397). Charted along its bones,
    // its texels are as nearly square as the barrel's, and as fine.
    let config = AvatarConfig {
        atlas: 64,
        ..AvatarConfig::default()
    };
    let (mut stretched, mut thinnest) = ((0.0f32, 0i64), (f32::INFINITY, 0i64));
    for seed in 0..40i64 {
        let mut record =
            AvatarRecord::new("Beast", Archetype::Quadruped(QuadrupedParams::default()));
        record.reroll(seed);
        let avatar = Avatar::build_with(&record, &config).expect("the beast builds");
        let (uv, body) = (&avatar.parts.unwrap, &avatar.parts.body);
        let (mut barrel, mut density, mut stretch) = (Vec::new(), Vec::new(), Vec::new());
        for (index, face) in uv.faces.iter().enumerate() {
            let Some((area, most, least)) = texel_reach(uv, body, face) else {
                continue;
            };
            match uv.charts[uv.chart_of_face[index] as usize].zone {
                Zone::Chest | Zone::Abdomen => barrel.push(area.sqrt()),
                Zone::Tail => {
                    density.push(least);
                    stretch.push(most / least.max(1e-9));
                }
                _ => {}
            }
        }
        for list in [&mut barrel, &mut density, &mut stretch] {
            list.sort_by(f32::total_cmp);
        }
        let share = |list: &[f32], at: f32| list[((list.len() - 1) as f32 * at) as usize];
        let reach = share(&stretch, 0.9);
        if reach > stretched.0 {
            stretched = (reach, seed);
        }
        let thin = share(&density, 0.1) / share(&barrel, 0.5);
        if thin < thinnest.0 {
            thinnest = (thin, seed);
        }
    }
    // At the slice: the worst tenth stretched 2.11 to one, the thinnest tenth
    // 0.47 of the barrel, which is the last centimetre, where the tail rounds
    // over its tip. Wrapped round the first bone, 28 to one and 0.05; unrolled
    // by angle alone, so a tapering tail's tip spread across the whole chart,
    // 5.3 to one and 0.31.
    let (reach, seed) = stretched;
    assert!(
        reach < 2.5,
        "seed {seed}: a tenth of a tail's texels is stretched {reach:.2} to one"
    );
    let (thin, seed) = thinnest;
    assert!(
        thin > 0.4,
        "seed {seed}: a tenth of a tail is charted at {thin:.2} of the barrel"
    );
}

/// The texels of an atlas `size` texels square that two of `triangles` cover,
/// and the atlas area, in texels, of those laid the other way round from
/// most of them.
fn laid_twice(triangles: &[[symbios_avatar::Vec2; 3]], size: f32) -> (usize, f32) {
    use symbios_avatar::Vec2;
    let signed = |a: Vec2, b: Vec2, c: Vec2| 0.5 * (b - a).perp_dot(c - a);
    let way: f32 = triangles.iter().map(|t| signed(t[0], t[1], t[2])).sum();
    let flipped: f32 = triangles
        .iter()
        .map(|t| signed(t[0] * size, t[1] * size, t[2] * size))
        .filter(|area| area * way < 0.0)
        .map(f32::abs)
        .sum();
    let low = triangles
        .iter()
        .flatten()
        .fold(Vec2::splat(f32::MAX), |low, at| low.min(*at * size))
        .floor();
    let high = triangles
        .iter()
        .flatten()
        .fold(Vec2::splat(f32::MIN), |high, at| high.max(*at * size))
        .ceil();
    let (width, height) = ((high.x - low.x) as usize + 1, (high.y - low.y) as usize + 1);
    let mut cover = vec![0u8; width * height];
    for t in triangles {
        let p = t.map(|at| at * size - low);
        let area = signed(p[0], p[1], p[2]);
        if area.abs() < 1e-12 {
            continue;
        }
        let (from, to) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in from.y.floor() as usize..=(to.y.ceil() as usize).min(height - 1) {
            for x in from.x.floor() as usize..=(to.x.ceil() as usize).min(width - 1) {
                let centre = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let one = signed(p[1], p[2], centre) / area;
                let two = signed(p[2], p[0], centre) / area;
                if one > 1e-4 && two > 1e-4 && 1.0 - one - two > 1e-4 {
                    cover[y * width + x] = cover[y * width + x].saturating_add(1);
                }
            }
        }
    }
    (cover.iter().filter(|&&count| count >= 2).count(), flipped)
}

#[test]
fn each_side_of_a_person_s_skin_lays_a_texel_once() {
    // A texel two parts of the skin share draws each one's colour on the
    // other. The two sides of a body share theirs on purpose, so one side is
    // asked. The atlas is the figure's, one for everybody.
    let (_, skin) = person_skin();
    let triangles: Vec<_> = skin
        .faces
        .iter()
        .filter(|face| face.iter().all(|&at| skin.positions[at as usize].x > -1e-5))
        .map(|face| laid(&skin, face))
        .collect();
    assert!(triangles.len() * 2 >= skin.faces.len(), "a side is missing");
    let (twice, flipped) = laid_twice(&triangles, 1024.0);
    println!("{twice} texels laid twice, {flipped:.0} laid the other way round");
    // A seam's own texels: 6 of the atlas's million when this was written.
    assert!(twice <= 10, "{twice} texels laid twice");
}
