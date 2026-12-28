//! Painting must hold across the whole parameter space.
//!
//! A texture defect is the most expensive kind to find late: it shows up only
//! once something is rendered, and by then it could be the mesher, the unwrap,
//! the bake, or the paint. These checks pin the properties that must hold for
//! any body and any complexion, so a failure names its own layer.

use symbios_avatar::{Archetype, Avatar, AvatarConfig, AvatarRecord, MeshKind, SkinParams, Zone};

#[test]
fn every_rerolled_body_paints_soundly() {
    let config = AvatarConfig {
        atlas: 256,
        ..AvatarConfig::default()
    };
    for seed in 0..12i64 {
        for plan in [
            Archetype::default(),
            crate::kinds::animal("wolf").archetype,
            crate::kinds::animal("raven").archetype,
        ] {
            let record = AvatarRecord::rolled("Painted", plan, seed);
            let avatar = Avatar::build_with(&record, &config).expect("a body builds");
            let map = &avatar.skin;
            for (name, own) in [
                ("albedo", &map.albedo),
                ("roughness", &map.roughness),
                ("normal", &map.normal),
            ] {
                assert!(own.len() >= map.base_len(), "seed {seed}: {name}");
            }
            // Every texel a corner of the skin reads is painted: one left out
            // is black, which reads as a hole in the body.
            let skin = avatar
                .meshes
                .iter()
                .find(|mesh| mesh.kind == MeshKind::Skin);
            let side = map.width as usize;
            for uv in &skin.expect("a skin").mesh.uvs {
                let at = |t: f32| ((t * side as f32) as usize).min(side - 1);
                let texel = (at(uv.y) * side + at(uv.x)) * 4;
                let [red, green, blue, cover] = [0, 1, 2, 3].map(|c| map.albedo[texel + c]);
                assert!(
                    red > 0 || green > 0 || blue > 0,
                    "seed {seed}: nothing is painted at {uv:?}"
                );
                // An animal's sheet carries the depth of its coat there.
                if matches!(record.archetype, Archetype::Humanoid(_)) {
                    assert_eq!(cover, 255, "seed {seed}: albedo must be opaque");
                }
            }
        }
    }
}

#[test]
fn a_person_s_skin_stays_near_its_own_tone() {
    // A term that steps between two parts of the body draws a line across a
    // jaw or a wrist, and one that runs away reads as banding. Read over the
    // body below the head, whose lips and blush are meant to differ.
    for melanin in [0.05, 0.5, 0.95] {
        let mut record = AvatarRecord::new("Toned", Archetype::default());
        record.skin.melanin = melanin;
        let config = AvatarConfig {
            dressed: false,
            ..AvatarConfig::default()
        };
        let avatar = Avatar::build_with(&record, &config).expect("a person builds");
        let map = &avatar.skin;
        let drawn = avatar.meshes.iter().find(|m| m.kind == MeshKind::Skin);
        let skin = &drawn.expect("a skin").mesh;
        let side = map.width as usize;
        let mut reds: Vec<f32> = Vec::new();
        for (uv, held) in skin.uvs.iter().zip(&skin.skin) {
            if held.iter().any(|one| {
                one.weight > 0.0 && avatar.rig.joints[usize::from(one.joint)].zone == Zone::Head
            }) {
                continue;
            }
            let on = |t: f32| ((t * side as f32) as usize).min(side - 1);
            let texel = (on(uv.y) * side + on(uv.x)) * 4;
            // Red less green tracks how much blood is showing.
            reds.push(f32::from(map.albedo[texel]) - f32::from(map.albedo[texel + 1]));
        }
        reds.sort_by(f32::total_cmp);
        let spread = reds[reds.len() * 19 / 20] - reds[reds.len() / 20];
        println!("melanin {melanin}: spread {spread}");
        assert!(spread < 45.0, "melanin {melanin}: tone varies by {spread}");
    }
}

#[test]
fn a_complexion_survives_a_share_code() {
    let mut source = AvatarRecord {
        skin: SkinParams {
            melanin: 0.8,
            undertone: -0.6,
            blush: 0.7,
            freckles: 0.4,
        },
        ..Default::default()
    };
    source.sanitize();

    let copy = AvatarRecord::from_share_code("Copy", &source.share_code()).expect("decodes");
    let delta = |a: f32, b: f32| (a - b).abs();
    assert!(delta(copy.skin.melanin, source.skin.melanin) < 0.01);
    assert!(delta(copy.skin.undertone, source.skin.undertone) < 0.01);
    assert!(delta(copy.skin.blush, source.skin.blush) < 0.01);
    assert!(delta(copy.skin.freckles, source.skin.freckles) < 0.01);
}

#[test]
fn a_record_carries_its_complexion_through_json() {
    let mut record = AvatarRecord::default();
    record.reroll(17);
    let json = serde_json::to_string(&record).expect("serialises");
    let back: AvatarRecord = serde_json::from_str(&json).expect("deserialises");
    assert_eq!(record.skin, back.skin);

    // And a record written before skin existed still loads, taking the default.
    let older = r#"{"name":"Older","archetype":{"$type":"network.symbios.avatar.defs#humanoid","height":1750}}"#;
    let loaded: AvatarRecord = serde_json::from_str(older).expect("older records still load");
    assert_eq!(loaded.skin, SkinParams::default());
}

#[test]
fn a_record_stays_small() {
    // A ratchet on what a record should stay, not its budget, which is
    // `RECORD_BUDGET_BYTES` and many times further off. The most of it is the
    // hair's five regions and the outfit; an extra or a woven cloth adds its
    // own on top.
    let sizes: Vec<usize> = (0..200)
        .map(|seed| {
            let record = AvatarRecord::rolled("Small", Archetype::default(), seed);
            assert!(record.fits_budget());
            record.serialized_size().expect("serialises")
        })
        .collect();
    let (mean, most) = (
        sizes.iter().sum::<usize>() / sizes.len(),
        sizes.iter().max().expect("a population"),
    );
    println!("a rolled person's record: {mean} bytes, {most} at most");
    assert!(mean < 2_900, "a rolled person's record is {mean} bytes");
}
