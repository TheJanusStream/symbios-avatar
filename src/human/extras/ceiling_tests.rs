//! No mix of pieces, hair and clothes draws more than a person may.

use glam::Vec3;

use super::{CEILING, MAKERS, grow, thin};
use crate::avatar::{Avatar, AvatarConfig, MeshKind};
use crate::extras::{Extra, MOST};
use crate::plan::{Archetype, HumanoidParams};
use crate::record::AvatarRecord;

fn built(record: &AvatarRecord) -> Avatar {
    let config = AvatarConfig {
        atlas: 16,
        ..AvatarConfig::default()
    };
    Avatar::build_with(record, &config).expect("a person")
}

/// How many triangles all pieces of a record come to before any thinning.
fn asked(extras: &[Extra]) -> usize {
    let record = AvatarRecord::default();
    let Archetype::Humanoid(params) = record.archetype.clone() else {
        panic!("a person");
    };
    let shaped = crate::human::shape::Shaped::of(&record, &params);
    let mut rig = crate::human::rig(&record, &shaped).expect("a rig");
    while rig.len() < crate::human::template::JOINTS {
        rig.attach(15, Vec3::Y, crate::rig::Role::Helper)
            .expect("a joint");
    }
    let grown = grow(extras, &shaped, &mut rig, Vec3::splat(0.6), None);
    [&grown.solid, &grown.veil]
        .iter()
        .map(|mesh| mesh.triangulated().len())
        .sum()
}

/// Every design with every slider that makes it richer at its end, the dearest
/// first.
fn dearest() -> Vec<(usize, Extra)> {
    let mut all: Vec<(usize, Extra)> = MAKERS
        .iter()
        .flat_map(|maker| {
            maker
                .kind
                .styles
                .iter()
                .map(|style| (maker.kind.name, style.name))
        })
        .map(|(kind, style)| {
            let mut extra = Extra::new(kind, style);
            extra.detail = 3.0;
            extra.spread = 3.0;
            (asked(std::slice::from_ref(&extra)), extra)
        })
        .collect();
    all.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
    all
}

/// The mixes that ask for the most: the dearest pieces there are, twelve times
/// the dearest one, one of every dear kind, and the many small bits of scales
/// and fur.
fn mixes() -> Vec<(&'static str, Vec<Extra>)> {
    let all = dearest();
    let first: Vec<Extra> = all
        .iter()
        .take(MOST)
        .map(|(_, extra)| extra.clone())
        .collect();
    let mut kinds: Vec<Extra> = Vec::new();
    for (_, extra) in &all {
        if kinds.len() < MOST && kinds.iter().all(|known| known.kind != extra.kind) {
            kinds.push(extra.clone());
        }
    }
    // Nobody has two pairs of feet; anything else may be worn over and over.
    let twice = &all
        .iter()
        .find(|(_, extra)| extra.kind != "feet")
        .expect("one")
        .1;
    vec![
        ("the dearest", first.clone()),
        ("one twelve times", vec![twice.clone(); MOST]),
        ("one of a kind", kinds),
    ]
}

#[test]
fn nobody_draws_more_than_the_ceiling() {
    // The most hair and the most clothes of many rolled people.
    let people: Vec<AvatarRecord> = (0..24)
        .map(|seed| {
            let kind = Archetype::Humanoid(HumanoidParams::default());
            let mut record = AvatarRecord::rolled("anybody", kind, seed);
            record.extras.clear();
            record
        })
        .collect();
    let fullest = people
        .iter()
        .max_by_key(|record| built(record).budget.tris)
        .expect("somebody");
    let mut coat = fullest.clone();
    coat.outfit.over.style = "overcoat".into();
    coat.outfit.top.style = "tee".into();
    coat.outfit.trousers.style = "jeans".into();
    coat.outfit.shoes.style = "boots".into();
    let mut bare = fullest.clone();
    for worn in [
        &mut bare.outfit.over,
        &mut bare.outfit.top,
        &mut bare.outfit.trousers,
        &mut bare.outfit.shoes,
    ] {
        worn.style = crate::dress::NONE.into();
    }
    for (what, extras) in mixes() {
        for (who, on) in [("rolled", fullest), ("in a coat", &coat), ("bare", &bare)] {
            let mut record = on.clone();
            record.extras.clone_from(&extras);
            let start = std::time::Instant::now();
            let avatar = built(&record);
            let drawn = avatar.budget.tris;
            println!(
                "{what}, {who}: {} of pieces asked for, {drawn} drawn in all, {:.0} ms",
                asked(&extras),
                start.elapsed().as_secs_f32() * 1000.0
            );
            assert!(drawn <= CEILING, "{what}, {who}: {drawn} triangles");
            assert!(drawn + 3 > CEILING, "{what}, {who}: thinned to {drawn}");
            for mesh in &avatar.meshes {
                let mesh = &mesh.mesh;
                let count = mesh.vertex_count();
                assert!(mesh.normals.iter().all(|normal| normal.is_finite()));
                assert!(mesh.faces.iter().flatten().all(|&at| (at as usize) < count));
                assert_eq!([mesh.skin.len(), mesh.uvs.len()], [count; 2]);
            }
        }
    }
}

#[test]
fn a_thinned_piece_is_still_there_and_still_as_large() {
    let extras = mixes().remove(2).1;
    let mut record = AvatarRecord::default();
    record.extras.clone_from(&extras);
    let Archetype::Humanoid(params) = record.archetype.clone() else {
        panic!("a person");
    };
    let shaped = crate::human::shape::Shaped::of(&record, &params);
    let mut rig = crate::human::rig(&record, &shaped).expect("a rig");
    while rig.len() < crate::human::template::JOINTS {
        rig.attach(15, Vec3::Y, crate::rig::Role::Helper)
            .expect("a joint");
    }
    let mut grown = grow(&extras, &shaped, &mut rig, Vec3::splat(0.6), None);
    // Each piece in a colour of its own, to be told apart afterwards.
    let starts = grown.starts.clone();
    let tone = |piece: usize| Vec3::splat((piece + 1) as f32 / 16.0);
    for (which, mesh) in [&mut grown.solid, &mut grown.veil].into_iter().enumerate() {
        for (vertex, colour) in mesh.colours.iter_mut().enumerate() {
            let piece = starts.iter().rposition(|start| start[which] <= vertex);
            *colour = tone(piece.expect("a piece"));
        }
    }
    let (mut meshes, _) = grown.drawn();
    let bounds = |meshes: &[crate::avatar::AvatarMesh], piece: usize| {
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for mesh in meshes.iter().map(|mesh| &mesh.mesh) {
            for corner in mesh.faces.iter().flatten().map(|&at| at as usize) {
                if mesh.colours[corner] == tone(piece) {
                    low = low.min(mesh.positions[corner]);
                    high = high.max(mesh.positions[corner]);
                }
            }
        }
        high - low
    };
    let count = |meshes: &[crate::avatar::AvatarMesh]| -> usize {
        meshes
            .iter()
            .map(|mesh| mesh.mesh.triangulated().len())
            .sum()
    };
    let was: Vec<Vec3> = (0..extras.len())
        .map(|piece| bounds(&meshes, piece))
        .collect();
    let all = count(&meshes);
    assert!(meshes.iter().any(|mesh| mesh.kind == MeshKind::Extra));
    let over = all - 6_500;
    let start = std::time::Instant::now();
    thin(&mut meshes, &starts, over);
    println!("{all} to {} in {:?}", count(&meshes), start.elapsed());
    assert!(count(&meshes) <= 6_500);
    for (piece, was) in was.into_iter().enumerate() {
        let now = bounds(&meshes, piece);
        assert!(
            now.max_element() > 0.8 * was.max_element(),
            "{} went from {was} to {now}",
            extras[piece].kind
        );
    }
}

#[test]
fn a_rolled_person_is_left_as_made() {
    // Everybody the dice make is well under it: nothing of theirs is thinned.
    for seed in 0..60 {
        let kind = Archetype::Humanoid(HumanoidParams::default());
        let record = AvatarRecord::rolled("anybody", kind, seed);
        let drawn = built(&record).budget.tris;
        assert!(drawn < CEILING - 500, "seed {seed} draws {drawn}");
    }
}
