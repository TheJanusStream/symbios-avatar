//! The skin's tone between the albedo floor and ceiling (#503), on real
//! builds.

use super::lines::{self, Lines};
use crate::plan::{Archetype, Zone};
use crate::texture::bake::bake_measured;
use crate::texture::skin::{Condition, Measured, paint_skin_measured};
use crate::{Avatar, AvatarConfig, AvatarRecord, PolyMesh};

/// The albedo floor and ceiling a skin texel keeps to, in sRGB bytes
/// (`texture::shade`'s `FLOOR` and `CEILING`).
const FLOOR: u8 = 30;
const CEILING: u8 = 240;

/// The bodies the bounds are checked on: the default person, an old one, a
/// lean one, a freckled one, and the default at full blush with the coolest
/// and the warmest undertone, which push the blood's lift and the hue's room.
fn bodies() -> Vec<(&'static str, AvatarRecord)> {
    let person = || AvatarRecord::new("Skin", Archetype::default());
    let mut old = person();
    old.composites.age = 80;
    old.composites.sanitize();
    let mut lean = person();
    lean.composites.body_fat = crate::plan::BODY_FAT_RANGE.0;
    lean.composites.sanitize();
    let mut freckled = person();
    freckled.skin.freckles = 1.0;
    freckled.skin.sanitize();
    let flushed = |undertone: f32| {
        let mut record = person();
        record.skin.blush = 1.0;
        record.skin.undertone = undertone;
        record.skin.sanitize();
        record
    };
    vec![
        ("default", person()),
        ("old", old),
        ("lean", lean),
        ("freckled", freckled),
        ("flushed and cool", flushed(-1.0)),
        ("flushed and warm", flushed(1.0)),
    ]
}

#[test]
fn no_skin_texel_leaves_the_albedo_range() {
    // **No texel of head skin or body under sRGB 30 or over 240 in any
    // channel**, at the palest complexion and at the deepest, on bodies that
    // each push a different term: the composition's band (old and lean), the
    // freckles, the blood at full blush, and the lines every person has. Skin as
    // `examples/skinaudit` counts it: painted with no hair layer, and never
    // inside the mouth, whose interior is a palette of its own.
    for (name, mut record) in bodies() {
        for melanin in [0.0, 1.0] {
            record.skin.melanin = melanin;
            let condition = Condition::of(&record.composites);
            if name == "old" {
                assert!(
                    condition.ageing > 0.5,
                    "an old body ages {}",
                    condition.ageing
                );
            }
            if name == "lean" {
                assert!(
                    condition.definition > 0.5,
                    "a lean body reads {}",
                    condition.definition
                );
            }
            let (under, over, counted, mouth) = out_of_range(&record);
            println!(
                "{name} at melanin {melanin}: {counted} skin texels, {under} under {FLOOR}, \
                 {over} over {CEILING}; {mouth} inside the mouth left out"
            );
            assert!(counted > 100_000, "{name}: only {counted} skin texels");
            assert!(mouth > 0, "{name}: no texel inside the mouth");
            assert_eq!((under, over), (0, 0), "{name} at melanin {melanin}");
        }
    }
}

/// How many of `record`'s skin texels have a channel under the floor, how
/// many one over the ceiling, how many were counted, and how many inside the
/// mouth were left out.
fn out_of_range(record: &AvatarRecord) -> (usize, usize, usize, usize) {
    let _ = lines::last();
    let avatar = Avatar::build(record).expect("a person builds");
    let drawn: Option<Lines> = lines::last();
    assert!(drawn.is_some(), "a person's build draws lines");
    let parts = &avatar.parts;
    let placed = crate::avatar::attached_in_body(
        &avatar.rig,
        &parts.features,
        &parts.extremities,
        &parts.eyes,
        &parts.beast,
        &parts.wings,
    );
    let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
        .collect();
    // The mouth's channel as the build bakes it (#154): the pocket's roof
    // and floor at one, the teeth at a half, so the painter paints its
    // interior and the count below can leave it out.
    let mut inside = vec![0.0f32; parts.body.vertex_count()];
    if let Some(mouth) = &parts.mouth {
        for &vertex in mouth.roof.iter().chain(&mouth.floor) {
            inside[vertex as usize] = 1.0;
        }
        for &vertex in &mouth.teeth {
            inside[vertex as usize] = 0.5;
        }
    }
    let atlas = AvatarConfig::default().atlas;
    let (geometry, footprints, occlusion) =
        bake_measured(&parts.body, &parts.unwrap, &borrowed, &inside, atlas);
    let map = paint_skin_measured(
        &geometry,
        &Measured {
            footprints: Some(&footprints),
            occlusion: Some(&occlusion),
            lines: drawn.as_ref(),
            shine: None,
        },
        &avatar.rig,
        &record.skin,
        &Condition::of(&record.composites),
        None,
    );
    let (mut under, mut over, mut counted, mut mouth) = (0, 0, 0, 0);
    for (texel, rgba) in geometry.texels.iter().zip(map.albedo.as_chunks::<4>().0) {
        let Some(texel) = texel else { continue };
        if texel.mouth > 0.05 {
            mouth += 1;
            continue;
        }
        counted += 1;
        under += usize::from(rgba[..3].iter().any(|&channel| channel < FLOOR));
        over += usize::from(rgba[..3].iter().any(|&channel| channel > CEILING));
    }
    (under, over, counted, mouth)
}
