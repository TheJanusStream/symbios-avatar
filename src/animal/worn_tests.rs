//! What grows on an animal besides its hide: horns, wings, manes, beaks.

use super::species::{self, GREY_WOLF, RED_FOX, Species, beasts};
use super::{Animal, Traits};
use crate::avatar::{Avatar, AvatarConfig, MeshKind};
use crate::extras::{Extra, animal_kinds};
use crate::mesh::PolyMesh;
use crate::rig::Moving;
use glam::Vec3;

fn small() -> AvatarConfig {
    AvatarConfig {
        atlas: 16,
        ..AvatarConfig::default()
    }
}

fn worn(species: &Species, extras: &[Extra]) -> Avatar {
    Animal::of(species, &species.coats[0])
        .build_with(extras, &small())
        .unwrap_or_else(|| panic!("a {} with {extras:?}", species.name))
}

fn named(name: &str) -> &'static Species {
    species::named(name).unwrap_or_else(|| panic!("no {name}"))
}

/// Everything drawn but the hide.
fn pieces(avatar: &Avatar) -> impl Iterator<Item = &PolyMesh> {
    avatar.meshes[1..].iter().map(|own| &own.mesh)
}

fn triangles(avatar: &Avatar) -> usize {
    pieces(avatar).map(|mesh| mesh.triangulated().len()).sum()
}

fn whole(avatar: &Avatar, tall: f32, what: &str) {
    let joints = avatar.rig.joints.len();
    for own in &avatar.meshes {
        let mesh = &own.mesh;
        let count = mesh.positions.len();
        assert_eq!(mesh.normals.len(), count, "{what}: normals");
        assert_eq!(mesh.skin.len(), count, "{what}: what holds it");
        for (k, at) in mesh.positions.iter().enumerate() {
            // Two wings are as long as three animals are high, no more.
            assert!(at.is_finite() && at.length() < 3.5 * tall, "{what}: {at}");
            let normal = mesh.normals[k].length();
            assert!(
                (normal - 1.0).abs() < 0.05,
                "{what}: a normal {normal} long"
            );
            let held: f32 = mesh.skin[k].iter().map(|own| own.weight).sum();
            assert!((held - 1.0).abs() < 1e-3, "{what}: held by {held}");
            assert!(
                mesh.skin[k]
                    .iter()
                    .all(|own| own.weight == 0.0 || usize::from(own.joint) < joints),
                "{what}: held by a joint there is none of"
            );
        }
        let last = mesh.faces.iter().flatten().max();
        assert!(last.is_none_or(|&at| (at as usize) < count), "{what}");
    }
    for own in &avatar.rig.moving {
        assert!((own.axis.length() - 1.0).abs() < 1e-3, "{what}: {own:?}");
    }
}

#[test]
fn every_piece_there_is_grows_on_every_kind_of_body() {
    let bodies: Vec<&Species> = beasts().collect();
    let mut at = 0;
    for kind in animal_kinds() {
        for style in kind.styles {
            for turn in 0..2 {
                at += 1;
                let species = bodies[(at * 5 + turn * 7) % bodies.len()];
                let bare: Vec<Extra> = species
                    .born
                    .iter()
                    .map(|born| Extra::new(born.kind, crate::extras::NONE))
                    .collect();
                let mut extra = Extra::new(kind.name, style.name);
                // Its sliders at one end or the other.
                for (k, &(slider, _)) in style.sliders.iter().enumerate() {
                    *extra.at_mut(slider) = if (at + k) % 2 == 0 { 1.2 } else { -1.2 };
                }
                let mut extras = bare.clone();
                extras.push(extra);
                let what = format!("a {} with {} {}", species.name, style.name, kind.name);
                // Whiskers are drawn with the eyes and the teeth.
                let drawn = |avatar: &Avatar| {
                    let beside = avatar
                        .parts
                        .beside
                        .as_ref()
                        .map_or(0, |own| own.faces.len());
                    // A trunk is skin.
                    triangles(avatar) + beside + avatar.meshes[0].mesh.faces.len()
                };
                let bald = worn(species, &bare);
                let without = drawn(&bald);
                let avatar = worn(species, &extras);
                whole(&avatar, species.tall, &what);
                // A paddle is the tail itself, spread.
                let skin = |avatar: &Avatar| avatar.meshes[0].mesh.positions.clone();
                assert!(
                    drawn(&avatar) > without || skin(&avatar) != skin(&bald),
                    "{what}: nothing grew"
                );
            }
        }
    }
}

#[test]
fn a_species_has_what_it_is_born_with_until_its_record_says_otherwise() {
    let griffin = named("griffin");
    let own = triangles(&worn(griffin, &[]));
    let none: Vec<Extra> = ["wings", "beak", "brush"]
        .map(|kind| Extra::new(kind, crate::extras::NONE))
        .into();
    let bald = worn(griffin, &none);
    let without = triangles(&bald);
    assert!(own > without + 1000, "{own} against {without}");
    assert!(bald.rig.moving.is_empty(), "wings that are gone still beat");
    assert!(bald.rig.folds.is_empty(), "wings that are gone still fold");
    // Another pair takes the place of its own and does not stand beside it.
    let other = worn(griffin, &[Extra::new("wings", "hawk")]);
    assert_eq!(triangles(&other), own);
}

#[test]
fn each_further_head_has_its_own_horns() {
    let hound = named("three-headed hound");
    let horned = |species| {
        triangles(&worn(species, &[Extra::new("horns", "ram")])) - triangles(&worn(species, &[]))
    };
    assert_eq!(horned(hound), 3 * horned(&GREY_WOLF));
}

#[test]
fn wings_beat_about_the_length_of_the_body_and_mirror_each_other() {
    let avatar = worn(&RED_FOX, &[Extra::new("wings", "raven")]);
    let beating = |own: &&Moving| own.beat.is_some();
    // Shoulder, elbow and wrist of either wing.
    assert_eq!(avatar.rig.moving.iter().filter(beating).count(), 6);
    for own in avatar.rig.moving.iter().filter(beating) {
        // The arm's own joints beat as the open wing stands, not the closed one.
        let open = avatar.rig.folds.iter().find(|fold| fold.joint == own.joint);
        let axis = open.map_or(own.axis, |fold| fold.spread * own.axis);
        assert!(
            axis.z.abs() > 0.9,
            "a wing beats about {axis:?} and not about the back"
        );
    }
    let sum: f32 = pieces(&avatar)
        .flat_map(|mesh| &mesh.positions)
        .map(|at| at.x)
        .sum();
    assert!(sum.abs() < 0.5, "one wing is larger: {sum}");
}

#[test]
fn an_animals_wings_lie_closed_until_it_leaves_the_ground() {
    for name in ["griffin", "pegasus", "hippogriff"] {
        let avatar = worn(named(name), &[]);
        let wide = |air: f32| {
            let mut pose = crate::anim::Pose::rest(&avatar.rig);
            let at = crate::rig::Stirring {
                air,
                ..Default::default()
            };
            avatar.rig.stir(&mut pose, &at);
            let posed = avatar.posed(&pose, 0.0);
            let all = posed.iter().flat_map(|own| &own.mesh.positions);
            all.map(|at| at.x.abs()).fold(0.0, f32::max)
        };
        let (closed, open) = (wide(0.0), wide(1.0));
        let tall = named(name).tall;
        assert!(closed < 0.35 * tall, "{name}: {closed} m out, closed");
        assert!(open > 0.9 * tall, "{name}: {open} m out, open");
    }
}

#[test]
fn hair_faces_the_way_it_is_shaded() {
    for (species, extra) in [
        ("lioness", Extra::new("mane", "collar")),
        ("horse", Extra::new("mane", "falling")),
        ("horse", Extra::new("mane", "standing")),
        ("horse", Extra::new("brush", "flowing")),
    ] {
        let avatar = worn(named(species), std::slice::from_ref(&extra));
        let hair = avatar.meshes.iter().find(|own| own.kind == MeshKind::Hair);
        let mesh = &hair.expect("hair").mesh;
        for face in &mesh.faces {
            let [a, b, c] = [0, 1, 2].map(|k| face[k] as usize);
            let [p, q, r] = [a, b, c].map(|at| mesh.positions[at]);
            let shaded: Vec3 = mesh.normals[a] + mesh.normals[b] + mesh.normals[c];
            assert!(
                (q - p).cross(r - p).dot(shaded) >= -1e-9,
                "{species} {extra:?}: a face turned over"
            );
        }
    }
}

#[test]
fn a_dressed_animal_stays_light_enough_to_draw() {
    // The heaviest an animal is born: hide, wings, mane and tail.
    for species in species::ALL.iter().filter(|own| own.heads == 1) {
        let avatar = worn(species, &[]);
        let count: usize = avatar
            .meshes
            .iter()
            .map(|own| own.mesh.triangulated().len())
            .sum();
        assert!(count < 27_000, "a {} has {count} triangles", species.name);
    }
}

#[test]
fn a_griffins_fore_legs_are_a_birds_and_its_hind_legs_a_lions() {
    use super::parts::Foot;
    let griffin = Animal::of(named("griffin"), &named("griffin").coats[0]);
    assert_eq!(griffin.feet(), [Foot::Paw, Foot::Talons]);
    let wolf = Animal::of(&GREY_WOLF, &GREY_WOLF.coats[0]);
    assert_eq!(wolf.feet(), [Foot::Paw, Foot::Paw]);
    // Longer hair makes no more feathers of it.
    let shaggy = griffin.bent(&Traits {
        fur: 1.0,
        ..Traits::default()
    });
    assert_eq!(shaggy.hair.plumes.to_bits(), griffin.hair.plumes.to_bits());
    assert!(shaggy.hair.body > griffin.hair.body);
}

/// A fawn has no antlers and a calf small horns; a cub has no mane yet. What a
/// record names itself is worn at any age.
#[test]
fn what_an_animal_is_born_with_grows_with_it() {
    let size = |species: &Species, young: f32| {
        let own = species.born[0].grown(young)?;
        Some(own.size)
    };
    assert_eq!(size(&species::RED_DEER, 0.0), Some(0.0));
    assert!(size(&species::RED_DEER, 0.4).is_some_and(|size| size < -0.4));
    assert_eq!(size(&species::RED_DEER, 0.9), None);
    assert!(size(&species::COW, 0.6).is_some_and(|size| size < -0.5));
    assert_eq!(size(&species::COW, 1.0), None);

    let cub = Traits {
        young: 1.0,
        ..Traits::default()
    };
    let bent = |species: &Species| Animal::of(species, &species.coats[0]).bent(&cub);
    assert!(bent(&species::LION).hair.mane < 0.01 * species::LION.hair.mane);

    let config = AvatarConfig {
        atlas: 64,
        ..Default::default()
    };
    let fawn = bent(&species::RED_DEER);
    let plain = fawn.build(&config).expect("builds").budget.tris;
    let crowned = [Extra::new("antlers", "stag")];
    let crowned = fawn.build_with(&crowned, &config).expect("builds");
    assert!(crowned.budget.tris > plain + 200);
}
