//! What must hold of the hair a person is built with. What one cut does is
//! asked beside the cuts, in `src/human/hair`.

use symbios_avatar::hair::HairRecord;
use symbios_avatar::hair::mask::{LANES, StrandMask};
use symbios_avatar::{Archetype, Avatar, AvatarConfig, AvatarRecord, MeshKind};

use crate::budget::scalp_catalogue;

fn rolled(seed: i64) -> AvatarRecord {
    AvatarRecord::rolled("Haired", Archetype::default(), seed)
}

/// Built with the hair a distant viewer is shown as well.
fn with_far(record: &AvatarRecord) -> Avatar {
    let config = AvatarConfig {
        atlas: 32,
        far_hair: true,
        ..AvatarConfig::default()
    };
    Avatar::build_with(record, &config).expect("a person builds")
}

#[test]
fn every_scalp_style_grows_hair_and_a_bald_head_grows_none() {
    let mut record = rolled(3);
    record.hair = HairRecord::bald();
    for (name, style) in scalp_catalogue() {
        let mut record = record.clone();
        record.hair.scalp.style = style;
        let avatar = Avatar::build_for_shape(&record).expect("a person builds");
        let grown = avatar.meshes.iter().any(|m| m.kind == MeshKind::Hair);
        assert!(grown, "{name} grew nothing");
    }
    let avatar = Avatar::build_for_shape(&record).expect("a person builds");
    assert!(avatar.meshes.iter().all(|m| m.kind != MeshKind::Hair));
}

#[test]
fn every_lock_reads_one_lane_of_the_strand_mask() {
    // The image holds four locks' hairs side by side with a gutter between them; a
    // lock whose triangle reads across one draws a neighbour's along its edge.
    let spans: Vec<(f32, f32)> = (0..LANES).map(StrandMask::lane_span).collect();
    for seed in 0..8 {
        let avatar = Avatar::build_for_shape(&rolled(seed)).expect("a person builds");
        for hair in avatar.meshes.iter().filter(|m| m.kind == MeshKind::Hair) {
            for face in &hair.mesh.faces {
                let across = face.iter().map(|&at| hair.mesh.uvs[at as usize].x);
                let (low, high) =
                    across.fold((f32::MAX, f32::MIN), |(lo, hi), u| (lo.min(u), hi.max(u)));
                assert!(
                    spans
                        .iter()
                        .any(|(from, to)| low >= from - 1e-4 && high <= to + 1e-4),
                    "seed {seed}: a lock reads the mask from {low} to {high}"
                );
            }
        }
    }
}

#[test]
fn the_near_hair_is_the_same_whether_or_not_the_far_is_asked_for() {
    for seed in 0..6 {
        let record = rolled(seed);
        let alone = Avatar::build_for_shape(&record).expect("a person builds");
        let both = with_far(&record);
        assert!(alone.far_hair.is_none());
        assert_eq!(alone.meshes.len(), both.meshes.len());
        for (one, other) in alone.meshes.iter().zip(&both.meshes) {
            assert_eq!(one.kind, other.kind);
            assert_eq!(one.mesh.positions, other.mesh.positions, "seed {seed}");
            assert_eq!(one.mesh.faces, other.mesh.faces, "seed {seed}");
        }
    }
}

#[test]
fn far_hair_costs_less_than_the_hair_it_stands_for_and_draws_beside_nothing() {
    let mut record = rolled(3);
    for (name, style) in scalp_catalogue() {
        record.hair.scalp.style = style;
        let avatar = with_far(&record);
        let near: Vec<_> = avatar
            .drawn(0.0)
            .into_iter()
            .filter(|mesh| mesh.kind == MeshKind::Hair)
            .collect();
        assert!(near.len() <= 1, "{name}: far hair was drawn with the near");
        let (Some(near), Some(far)) = (near.first(), &avatar.far_hair) else {
            assert_eq!(near.is_empty(), avatar.far_hair.is_none(), "{name}");
            continue;
        };
        assert_eq!(far.kind, MeshKind::Hair);
        assert!(far.mesh.channels_are_consistent());
        assert_eq!(far.mesh.skin.len(), far.mesh.vertex_count());
        let (near, far) = (
            near.mesh.triangulated().len(),
            far.mesh.triangulated().len(),
        );
        assert!(far <= near, "{name}: {far} triangles far, {near} near");
    }
}
