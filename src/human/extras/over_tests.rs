//! What sits on the clothes, and what stands in the place of the feet.

use glam::Vec3;

use crate::avatar::{Avatar, AvatarConfig, MeshKind};
use crate::extras::Extra;
use crate::record::AvatarRecord;

fn built(record: &AvatarRecord) -> Avatar {
    let config = AvatarConfig {
        atlas: 16,
        ..AvatarConfig::default()
    };
    Avatar::build_with(record, &config).expect("a person")
}

fn wearing(over: &str, extras: &[&str]) -> AvatarRecord {
    let mut record = AvatarRecord::default();
    record.outfit.over.style = over.into();
    record.outfit.shoes.style = "boots".into();
    record.extras = extras
        .iter()
        .map(|name| {
            let (kind, style) = name.split_once('/').expect("a kind and a style");
            Extra::new(kind, style)
        })
        .collect();
    record
}

/// Where the points of all pieces lie.
fn pieces(avatar: &Avatar) -> Vec<Vec3> {
    let worn = |kind: &MeshKind| matches!(kind, MeshKind::Extra | MeshKind::Veil);
    (avatar.meshes.iter())
        .filter(|own| worn(&own.kind))
        .flat_map(|own| own.mesh.positions.iter().copied())
        .collect()
}

/// How far a piece lies from the line between the left elbow and wrist.
fn off_the_arm(avatar: &Avatar) -> f32 {
    let [elbow, wrist] = [29, 34].map(|joint: usize| avatar.rig.joints[joint].position);
    let along = (wrist - elbow).normalize();
    let far: Vec<f32> = pieces(avatar)
        .into_iter()
        .filter(|at| (0.0..1.0).contains(&((*at - elbow).dot(along) / elbow.distance(wrist))))
        .map(|at| (at - elbow).reject_from_normalized(along).length())
        .filter(|far| *far < 0.2)
        .collect();
    far.iter().sum::<f32>() / far.len().max(1) as f32
}

#[test]
fn a_bracer_goes_over_the_sleeve_and_a_spur_grows_out_of_the_skin() {
    for (style, out) in [("limbs/bracers", true), ("limbs/spurs", false)] {
        let bare = off_the_arm(&built(&wearing(crate::dress::NONE, &[style])));
        let clad = off_the_arm(&built(&wearing("overcoat", &[style])));
        assert!(bare > 0.01, "{style} is not on the arm");
        if out {
            assert!(
                clad > bare + 0.004,
                "{style}: {bare} bare, {clad} in a coat"
            );
        } else {
            assert!(
                (clad - bare).abs() < 1.0e-4,
                "{style}: {bare} bare, {clad} in a coat"
            );
        }
    }
}

#[test]
fn whoever_has_hooves_wears_no_shoes_and_stands_on_the_floor() {
    let plain = built(&wearing(crate::dress::NONE, &[]));
    let mut barefoot = wearing(crate::dress::NONE, &[]);
    barefoot.outfit.shoes.style = crate::dress::NONE.into();
    let barefoot = built(&barefoot);
    // Boots lift their wearer; the others stand as high as with bare feet.
    let hip = |avatar: &Avatar| avatar.rig.joints[0].position.y;
    assert!(hip(&plain) > hip(&barefoot) + 0.005);
    let kind = crate::extras::kinds()
        .find(|kind| kind.name == "feet")
        .expect("feet");
    for style in kind.styles {
        let name = format!("feet/{}", style.name);
        let one = built(&wearing(crate::dress::NONE, &[&name]));
        assert!(
            (hip(&one) - hip(&barefoot)).abs() < 1.0e-4,
            "{name} is lifted"
        );
        let low = pieces(&one).iter().fold(f32::MAX, |low, at| low.min(at.y));
        assert!(
            (-0.003..0.006).contains(&low),
            "the sole of {name} is at {low}"
        );
        // Nothing of the skin shows under it, and no toe through it.
        let skin = &one
            .meshes
            .iter()
            .find(|own| own.kind == MeshKind::Skin)
            .expect("skin")
            .mesh;
        let drawn = skin
            .faces
            .iter()
            .flatten()
            .map(|&at| skin.positions[at as usize]);
        let lowest = drawn.fold(f32::MAX, |low, at| low.min(at.y));
        assert!(lowest > 0.02, "{name}: skin down to {lowest}");
        // Nobody has two pairs.
        let two = built(&wearing(crate::dress::NONE, &[&name, "feet/horse"]));
        assert_eq!(pieces(&one).len(), pieces(&two).len(), "{name}");
    }
}

#[test]
fn a_burning_head_has_no_hair() {
    let mut record = wearing(crate::dress::NONE, &[]);
    record.hair = AvatarRecord::rolled(
        "anybody",
        crate::plan::Archetype::Humanoid(crate::plan::HumanoidParams::default()),
        3,
    )
    .hair;
    let hairs = |record: &AvatarRecord| {
        let avatar = built(record);
        let of = avatar
            .meshes
            .iter()
            .filter(|own| own.kind == MeshKind::Hair);
        of.map(|own| own.mesh.vertex_count()).sum::<usize>()
    };
    let before = hairs(&record);
    record.extras = vec![Extra::new("flames", "spirit")];
    assert!(
        before > 500 && hairs(&record) < before / 2,
        "{before} and {}",
        hairs(&record)
    );
}
