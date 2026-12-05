//! The face's shine (#504), on real builds.

use std::collections::BTreeMap;

use glam::Vec3;

use super::lines::Lines;
use super::shine::{self, FACTOR, Shine};
use crate::face::guides::Gloss;
use crate::plan::{Archetype, Zone};
use crate::texture::bake::{AtlasGeometry, Footprints, bake_measured};
use crate::texture::occlusion::Occlusion;
use crate::texture::skin::{Condition, Measured, paint_skin_measured};
use crate::{Avatar, AvatarConfig, AvatarRecord, PolyMesh, QuadrupedParams, WingedParams};

/// The default person, the body every skin audit of milestone #24 reads.
fn person() -> AvatarRecord {
    AvatarRecord::new("Shine", Archetype::default())
}

/// A person built, with the shine its build laid.
fn built(record: &AvatarRecord) -> (Avatar, Shine) {
    let _ = shine::last();
    let avatar = Avatar::build(record).expect("a person builds");
    let shine = shine::last().expect("a person's build lays a shine");
    (avatar, shine)
}

/// The face whose lids rest shut.
///
/// **Its lower lids' patch peaks at 0.78 on the painted texels, not at one.**
/// The patch's line is laid on the lid's shell just under its lower margin,
/// and with the lids shut the margin rises over the eye: the line then
/// stands about 2.8 mm off the nearest texel of skin (where the fade gives
/// 0.78, past a 1.1 mm core with a 5 mm fade), so the skin under a shut eye
/// takes a little over three quarters of the lids' smoothing.
const SHUT: &str = "the lids shut";

/// Faces at the ends of the sliders the patches are read off: the default,
/// every face axis at its floor and at its ceiling, the lids shut and wide,
/// the head's breadth and length at both ends, and two rerolled bodies.
fn faces() -> Vec<(String, AvatarRecord)> {
    let mut faces = vec![("the default".to_string(), person())];
    for end in [0.0f32, 1.0] {
        let mut record = person();
        record.face.nose = end;
        record.face.nose_width = end;
        record.face.brow = end;
        record.face.mouth = end;
        record.face.mouth_width = end;
        record.face.ears = end;
        record.sanitize();
        faces.push((format!("every face axis at {end}"), record));
    }
    // The lower lids' patch is laid along the lids' own margin, which the
    // aperture moves.
    for (label, aperture) in [(SHUT, 0.0f32), ("the lids wide", 1.0)] {
        let mut record = person();
        record.eyes.aperture = aperture;
        record.sanitize();
        faces.push((label.to_string(), record));
    }
    for end in [-1.0f32, 1.0] {
        let mut record = person();
        if let Archetype::Humanoid(params) = &mut record.archetype {
            params.head_breadth = end;
            params.face_length = end;
        }
        record.sanitize();
        faces.push((format!("head breadth and length at {end}"), record));
    }
    for seed in [7i64, 23] {
        let mut record = person();
        record.reroll(seed);
        faces.push((format!("seed {seed}"), record));
    }
    faces
}

/// The attached parts of `avatar`, placed in body space as its build bakes
/// them.
fn placed(avatar: &Avatar) -> Vec<(PolyMesh, Zone, Vec<f32>)> {
    let parts = &avatar.parts;
    crate::avatar::attached_in_body(
        &avatar.rig,
        &parts.features,
        &parts.extremities,
        &parts.eyes,
        &parts.beast,
        &parts.wings,
    )
}

/// `avatar`'s atlas baked at `size`, with what the bake measures beside it.
fn baked(avatar: &Avatar, size: u32) -> (AtlasGeometry, Footprints, Occlusion) {
    let placed = placed(avatar);
    let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
        .collect();
    let parts = &avatar.parts;
    bake_measured(&parts.body, &parts.unwrap, &borrowed, &[], size)
}

#[test]
fn two_builds_of_one_record_lay_the_same_shine() {
    // **A texture that must rebuild identically from its record**: the
    // patches are cast with arithmetic and square roots alone, in a fixed
    // order, and nothing is hashed.
    let record = person();
    let (first, shine) = built(&record);
    let (second, again) = built(&record);
    assert!(shine == again, "the shine differs between two builds");
    assert_eq!(
        first.skin.roughness, second.skin.roughness,
        "ORM bytes differ"
    );
    println!("segments by kind {:?} of {:?}", shine.counts(), Gloss::ALL);
    for (kind, count) in Gloss::ALL.into_iter().zip(shine.counts()) {
        assert!(count > 0, "no {kind:?} laid");
    }
}

#[test]
fn the_shine_is_found_on_every_face_and_lands_on_its_feature() {
    // **Read off the face build, so it lands right on every face the sliders
    // make.** On each face every kind is laid, reaches nearly its full mask
    // on some of the head's texels (the lids' core is a millimetre, about a
    // texel; see [`SHUT`] for the one face where it does not), and its texels
    // stand in the order the features
    // do down a face: the T-zone's above the lower lids', the lids' above the
    // nose's tip, the tip's above the lips'; the cheekbone's between the lids
    // and the lips and out beside the nose, the lips' and the tip's on the
    // midline. Each read as the mask-weighted mean of the texels it reaches.
    for (label, record) in faces() {
        let (avatar, shine) = built(&record);
        let middle = shine.middle();
        let (geometry, ..) = baked(&avatar, AvatarConfig::default().atlas);
        let mut sum = [Vec3::ZERO; Gloss::ALL.len()];
        let mut weight = [0.0f32; Gloss::ALL.len()];
        let mut most = [0.0f32; Gloss::ALL.len()];
        for texel in geometry.texels.iter().flatten() {
            let masks = shine.masks(texel.position);
            for (slot, &mask) in masks.iter().enumerate() {
                if mask > 0.0 {
                    assert_eq!(
                        texel.zone,
                        Zone::Head,
                        "{label}: {:?} reaches a {:?} texel",
                        Gloss::ALL[slot],
                        texel.zone
                    );
                }
                let at = texel.position;
                let folded = Vec3::new((at.x - middle).abs(), at.y, at.z);
                sum[slot] += folded * mask;
                weight[slot] += mask;
                most[slot] = most[slot].max(mask);
            }
        }
        let mean: Vec<Vec3> = (0..Gloss::ALL.len())
            .map(|slot| sum[slot] / weight[slot].max(f32::EPSILON))
            .collect();
        println!("{label}: peaks {most:.3?}; means (x off the midline, y, z) {mean:.4?}");
        for (slot, kind) in Gloss::ALL.into_iter().enumerate() {
            let full = if label == SHUT && kind == Gloss::Lids {
                0.75
            } else {
                0.95
            };
            assert!(
                most[slot] > full,
                "{label}: {kind:?} never reaches its full mask ({})",
                most[slot]
            );
        }
        let [tzone, tip, lips, lids, cheeks] = [0, 1, 2, 3, 4].map(|slot| mean[slot]);
        assert!(tzone.y > lids.y, "{label}: the T-zone is under the lids");
        assert!(lids.y > tip.y, "{label}: the lids are under the nose's tip");
        assert!(tip.y > lips.y, "{label}: the nose's tip is under the lips");
        assert!(
            lids.y > cheeks.y && cheeks.y > lips.y,
            "{label}: the cheekbone is not between the lids and the lips"
        );
        assert!(
            cheeks.x > tip.x + 0.015 && lids.x > tip.x + 0.015,
            "{label}: the cheekbone or the lid is not out beside the nose"
        );
        assert!(
            tip.x < 0.006 && lips.x < 0.015,
            "{label}: the tip or the lips stand off the midline"
        );
    }
}

#[test]
fn the_shine_mirrors_and_is_smooth() {
    // **Left and right are one mask read twice**: a point and its mirror
    // image take the same masks, to rounding. **And no mask steps**: along
    // lines through the face at a quarter of a millimetre no mask changes
    // by more than its steepest slope allows over the step - the fade's
    // slope over the narrowest falloff and a weight's change along its
    // segment - and over the atlas's own neighbouring texels the roughness
    // share changes by no more than that slope over their distance, at the
    // largest factor any kind takes off.
    let (avatar, shine) = built(&person());
    let middle = shine.middle();
    let steepest = shine.steepest();
    println!("the steepest a mask can change: {steepest:.1} a metre");
    let (geometry, ..) = baked(&avatar, AvatarConfig::default().atlas);
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let mut worst_mirror = 0.0f32;
    for texel in geometry.texels.iter().flatten() {
        let at = texel.position;
        let masks = shine.masks(at);
        if masks.iter().all(|&mask| mask == 0.0) {
            continue;
        }
        lo = lo.min(at);
        hi = hi.max(at);
        let twin = shine.masks(Vec3::new(2.0 * middle - at.x, at.y, at.z));
        for (mask, twin) in masks.into_iter().zip(twin) {
            worst_mirror = worst_mirror.max((mask - twin).abs());
        }
    }
    assert!(
        worst_mirror < 1e-4,
        "a point and its mirror differ by {worst_mirror}"
    );

    let step = 0.000_25;
    let bound = steepest * step * 1.01 + 1e-6;
    let mut worst_line = 0.0f32;
    let rows = 40;
    for (row, depth) in (0..=rows).flat_map(|row| [0.25f32, 0.5, 0.75].map(|depth| (row, depth))) {
        let share = row as f32 / rows as f32;
        let z = lo.z + (hi.z - lo.z) * depth;
        for (from, to) in [
            (
                Vec3::new(lo.x, lo.y + (hi.y - lo.y) * share, z),
                Vec3::new(hi.x, lo.y + (hi.y - lo.y) * share, z),
            ),
            (
                Vec3::new(lo.x + (hi.x - lo.x) * share, lo.y, z),
                Vec3::new(lo.x + (hi.x - lo.x) * share, hi.y, z),
            ),
        ] {
            let count = ((to - from).length() / step).ceil() as usize;
            let mut last = shine.masks(from);
            for at in 1..=count {
                let here = shine.masks(from.lerp(to, at as f32 / count as f32));
                for (now, was) in here.into_iter().zip(last) {
                    worst_line = worst_line.max((now - was).abs());
                }
                last = here;
            }
        }
    }
    println!("the largest change over {step} m: {worst_line:.4} of a bound {bound:.4}");
    assert!(
        worst_line <= bound,
        "a mask jumps {worst_line} over {step} m"
    );

    let deepest = FACTOR
        .iter()
        .map(|factor| 1.0 - factor)
        .fold(0.0f32, f32::max);
    let width = geometry.width as usize;
    let mut worst_texel = 0.0f32;
    let mut pairs = 0usize;
    for (index, sample) in geometry.texels.iter().enumerate() {
        let Some(texel) = sample else { continue };
        for other in [index + 1, index + width] {
            let Some(Some(neighbour)) = geometry.texels.get(other) else {
                continue;
            };
            let apart = texel.position.distance(neighbour.position);
            if apart > 0.004 {
                continue;
            }
            let (here, there) = (shine.scale(texel.position), shine.scale(neighbour.position));
            if here == 1.0 && there == 1.0 {
                continue;
            }
            pairs += 1;
            let change = (here - there).abs();
            let allowed = deepest * steepest * apart * 1.01 + 1e-6;
            worst_texel = worst_texel.max(change / allowed);
        }
    }
    println!(
        "{pairs} neighbouring texels the shine reaches; the worst at {worst_texel:.3} of its bound"
    );
    assert!(pairs > 1000, "only {pairs} neighbouring texels measured");
    assert!(
        worst_texel <= 1.0,
        "two neighbouring texels jump {worst_texel} of the bound"
    );
}

#[test]
fn the_shine_only_smooths_the_roughness_inside_its_clamp() {
    // **Only the ORM map's green changes**: the albedo, the occlusion in the
    // red, the blue and the alpha, and the normal map are the same bytes with
    // the shine or without it. The green only falls, only on the head's
    // skin, and stays inside the painter's clamp, 0.25 to 0.85. On the
    // lightest complexion and on the deepest.
    for melanin in [0.0, 1.0] {
        let mut record = person();
        record.skin.melanin = melanin;
        let (avatar, shine) = built(&record);
        let (geometry, footprints, occlusion) = baked(&avatar, AvatarConfig::default().atlas);
        let paint = |shine: Option<&Shine>| {
            paint_skin_measured(
                &geometry,
                &Measured {
                    footprints: Some(&footprints),
                    occlusion: Some(&occlusion),
                    lines: None,
                    shine,
                },
                &avatar.rig,
                &record.skin,
                &Condition::of(&record.composites),
                None,
            )
        };
        let (with, without) = (paint(Some(&shine)), paint(None));
        assert_eq!(
            with.albedo, without.albedo,
            "melanin {melanin}: the albedo moved"
        );
        assert_eq!(
            with.normal, without.normal,
            "melanin {melanin}: the normal map moved"
        );
        let (low, high) = ((0.25f32 * 255.0) as u8, (0.85f32 * 255.0) as u8);
        let mut changed = 0usize;
        let mut lowest = u8::MAX;
        for (index, (a, b)) in with
            .roughness
            .as_chunks::<4>()
            .0
            .iter()
            .zip(without.roughness.as_chunks::<4>().0)
            .enumerate()
        {
            assert_eq!(
                [a[0], a[2], a[3]],
                [b[0], b[2], b[3]],
                "melanin {melanin}: ORM red, blue or alpha moved at {index}"
            );
            if a[1] != b[1] {
                changed += 1;
                let texel = geometry.texels[index].as_ref().expect("a painted texel");
                assert_eq!(
                    texel.zone,
                    Zone::Head,
                    "the shine reached a {:?}",
                    texel.zone
                );
                assert!(a[1] < b[1], "the shine roughened texel {index}");
                lowest = lowest.min(a[1]);
            }
            if geometry.texels[index].is_some() {
                assert!(
                    (low..=high).contains(&a[1]),
                    "melanin {melanin}: roughness {} outside the clamp at {index}",
                    a[1]
                );
            }
        }
        println!("melanin {melanin}: {changed} texels smoother, the smoothest at {lowest}");
        assert!(changed > 1000, "the shine changed only {changed} texels");
    }
}

#[test]
fn beasts_lay_no_shine() {
    // **Persons only**: a beast's and a winged body's faces are not built
    // from the person's landmarks, and their coats are not the skin's
    // painter, so nothing is laid on them.
    for archetype in [
        Archetype::Quadruped(QuadrupedParams::default()),
        Archetype::Winged(WingedParams::default()),
    ] {
        let _ = shine::last();
        let record = AvatarRecord::new("Beast", archetype);
        Avatar::build(&record).expect("a beast builds");
        assert!(shine::last().is_none(), "a beast laid a shine");
    }
}

#[test]
fn the_roughness_runs_on_from_the_head_to_the_neck() {
    // **No step where the head's zone meets the neck's** (#504): the head's
    // own roughness constant, 0.08 of the axis, drew that boundary as a
    // jagged step down the neck, and it went with the shine. Painted texels
    // of the two zones within 2 mm of each other on the body hold their
    // roughness within a few bytes. The lines are left out: the jaw's border
    // is one, and a line steps by design.
    const REACH: f32 = 0.002;
    let record = person();
    let (avatar, shine) = built(&record);
    let (geometry, footprints, occlusion) = baked(&avatar, AvatarConfig::default().atlas);
    let map = paint_skin_measured(
        &geometry,
        &Measured {
            footprints: Some(&footprints),
            occlusion: Some(&occlusion),
            lines: None,
            shine: Some(&shine),
        },
        &avatar.rig,
        &record.skin,
        &Condition::of(&record.composites),
        None,
    );
    let cell = |p: Vec3| (p / REACH).floor().as_ivec3().to_array();
    let mut necks: BTreeMap<[i32; 3], Vec<usize>> = BTreeMap::new();
    for (index, texel) in geometry.texels.iter().enumerate() {
        if let Some(texel) = texel.as_ref().filter(|texel| texel.zone == Zone::Neck) {
            necks.entry(cell(texel.position)).or_default().push(index);
        }
    }
    let green = |index: usize| i32::from(map.roughness[index * 4 + 1]);
    let (mut pairs, mut worst) = (0usize, 0i32);
    for (index, texel) in geometry.texels.iter().enumerate() {
        let Some(texel) = texel.as_ref().filter(|texel| texel.zone == Zone::Head) else {
            continue;
        };
        let [x, y, z] = cell(texel.position);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    for &other in necks.get(&[x + dx, y + dy, z + dz]).into_iter().flatten() {
                        let neck = geometry.texels[other].as_ref().expect("a neck texel");
                        if neck.position.distance(texel.position) <= REACH {
                            pairs += 1;
                            worst = worst.max((green(index) - green(other)).abs());
                        }
                    }
                }
            }
        }
    }
    println!("{pairs} head and neck texel pairs within 2 mm; the largest step {worst} bytes");
    assert!(
        pairs > 100,
        "only {pairs} head and neck texel pairs within 2 mm"
    );
    assert!(
        worst <= 3,
        "the roughness steps {worst} bytes from the head to the neck"
    );
}

#[test]
fn the_lines_and_the_shine_paint_together() {
    // **Each keeps to its own share with the other laid** (#504): the shine
    // only smooths the ORM map's green and the lines only roughen it, so
    // with both laid a texel's roughness sits between the shine's alone and
    // the lines' alone. The albedo is the lines' alone, and the occlusion,
    // the blue, the alpha and the normal map are the bytes neither lays.
    let record = person();
    let (avatar, shine) = built(&record);
    let lines = super::lines::last().expect("a person's build draws lines");
    let (geometry, footprints, occlusion) = baked(&avatar, AvatarConfig::default().atlas);
    let paint = |lines: Option<&Lines>, shine: Option<&Shine>| {
        paint_skin_measured(
            &geometry,
            &Measured {
                footprints: Some(&footprints),
                occlusion: Some(&occlusion),
                lines,
                shine,
            },
            &avatar.rig,
            &record.skin,
            &Condition::of(&record.composites),
            None,
        )
    };
    let both = paint(Some(&lines), Some(&shine));
    let only_lines = paint(Some(&lines), None);
    let only_shine = paint(None, Some(&shine));
    let neither = paint(None, None);
    assert_eq!(both.albedo, only_lines.albedo, "the shine moved the albedo");
    assert_eq!(both.normal, neither.normal, "the normal map moved");
    let (b, l, s, n) = (
        &both.roughness,
        &only_lines.roughness,
        &only_shine.roughness,
        &neither.roughness,
    );
    let mut overlap = 0usize;
    for at in (0..b.len()).step_by(4) {
        assert_eq!(
            [b[at], b[at + 2], b[at + 3]],
            [n[at], n[at + 2], n[at + 3]],
            "ORM red, blue or alpha moved at texel {}",
            at / 4
        );
        assert!(
            s[at + 1] <= b[at + 1] && b[at + 1] <= l[at + 1],
            "texel {}: roughness {} outside the shine's {} and the lines' {}",
            at / 4,
            b[at + 1],
            s[at + 1],
            l[at + 1]
        );
        if s[at + 1] < b[at + 1] && b[at + 1] < l[at + 1] {
            overlap += 1;
        }
    }
    println!("{overlap} texels both smoothed by the shine and roughened by a line");
}
