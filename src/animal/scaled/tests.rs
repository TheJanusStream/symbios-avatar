use crate::anim::Pose;
use crate::animal::species::{Species, scaled};
use crate::animal::{Animal, Traits, coats};
use crate::avatar::{Avatar, AvatarConfig};
use crate::rig::Stirring;

fn small() -> AvatarConfig {
    AvatarConfig {
        atlas: 16,
        ..AvatarConfig::default()
    }
}

fn own(species: &Species) -> Animal {
    Animal::of(species, &species.coats[0])
}

fn named(name: &str) -> &'static Species {
    scaled()
        .find(|species| species.name == name)
        .expect("a species with scales")
}

fn built(animal: &Animal) -> Avatar {
    animal.build(&small()).expect("an animal builds")
}

#[test]
fn every_coat_is_worn_and_every_one_has_two() {
    let worn: Vec<_> = scaled()
        .flat_map(|own| own.coats)
        .map(|coat| coat.name)
        .collect();
    let first = scaled().next().expect("somebody with scales");
    let listed: Vec<_> = coats::fitting(first).iter().map(|own| own.name).collect();
    assert_eq!(worn, listed, "the coats, in the order of the species");
    for species in scaled() {
        assert!(species.coats.len() > 1, "{} has one coat", species.name);
        assert!(species.family.is_scaled(), "{}", species.name);
    }
}

/// How many triangles one may have.
fn most(species: &Species) -> usize {
    if species.heads > 1 { 32_000 } else { 24_000 }
}

#[test]
fn a_skin_is_one_sheet_of_whole_triangles_within_its_measure() {
    for species in scaled() {
        let avatar = built(&own(species));
        let mesh = &avatar.meshes[0].mesh;
        assert!(mesh.positions.iter().all(|at| at.is_finite()));
        assert!(mesh.normals.iter().all(|at| at.is_finite()));
        let whole = |t: &[u32; 3]| t[0] != t[1] && t[1] != t[2] && t[2] != t[0];
        assert!(mesh.triangulated().iter().all(whole), "{}", species.name);
        for uv in &mesh.uvs {
            assert!(
                (0.0..=1.0).contains(&uv.x) && (0.0..=1.0).contains(&uv.y),
                "{}: {uv} is off the sheet",
                species.name
            );
        }
        let tris = avatar.budget.tris;
        println!("{}: {tris} triangles", species.name);
        assert!(
            tris <= most(species),
            "{} costs {tris} triangles",
            species.name
        );
    }
}

#[test]
fn every_one_stands_whole_at_the_ends_of_its_sliders() {
    let none = Traits::default;
    let ends = [
        Traits {
            young: 1.0,
            ..none()
        },
        Traits {
            legs: -1.0,
            heft: 1.0,
            long: 1.0,
            head: 1.0,
            tail: 1.0,
            eyes: 1.0,
            ..none()
        },
        Traits {
            legs: 1.0,
            heft: -1.0,
            long: -1.0,
            neck: 1.0,
            muzzle: 1.0,
            size: 1.0,
            ..none()
        },
        Traits {
            neck: -1.0,
            head: -1.0,
            muzzle: -1.0,
            tail: -1.0,
            size: -1.0,
            ..none()
        },
    ];
    let mut wrong = Vec::new();
    for species in scaled() {
        for (k, traits) in ends.iter().enumerate() {
            let animal = own(species).bent(traits);
            let avatar = built(&animal);
            let tris = avatar.budget.tris;
            if tris > most(species) {
                wrong.push(format!("{} at {k} costs {tris} triangles", species.name));
            }
            let at = &avatar.meshes[0].mesh.positions;
            assert!(at.iter().all(|at| at.is_finite()), "{} {k}", species.name);
            let low = at.iter().map(|at| at.y).fold(f32::MAX, f32::min) / animal.tall;
            if !(-0.022..0.018).contains(&low) {
                wrong.push(format!(
                    "{} at {k} stands {low} off the ground",
                    species.name
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_hatchling_has_small_wings_and_no_large_horns() {
    let wide = |young: f32| {
        let animal = own(named("dragon")).bent(&Traits {
            young,
            ..Traits::default()
        });
        let avatar = built(&animal);
        let mut pose = Pose::rest(&avatar.rig);
        avatar.rig.stir(
            &mut pose,
            &Stirring {
                air: 1.0,
                ..Stirring::default()
            },
        );
        let drawn = pose
            .forward(&avatar.rig)
            .deform_mesh(&avatar.rig, &avatar.meshes[0].mesh);
        drawn.positions.iter().map(|at| at.x).fold(0.0, f32::max) / animal.tall
    };
    let (old, young) = (wide(0.0), wide(1.0));
    assert!(old > 1.1, "a wing of {old} withers' heights carries nobody");
    assert!(young < 0.75 * old, "{young} against {old} grown up");
}

#[test]
fn a_family_crosses_and_what_it_cannot_share_is_one_of_twos() {
    let (dragon, wood) = (own(named("dragon")), own(named("wood dragon")));
    let half = dragon.crossed(&wood, 0.6);
    let of = |animal: &Animal| animal.scaled.expect("scales");
    let blade = of(&dragon).blade * 0.4 + of(&wood).blade * 0.6;
    assert!((of(&half).blade - blade).abs() < 1e-6);
    assert_eq!(of(&half).frills, of(&wood).frills);
    for a in scaled() {
        for b in scaled().filter(|b| b.family == a.family) {
            built(&own(a).crossed(&own(b), 0.5));
        }
    }
}

#[test]
fn two_of_one_coat_wear_their_marks_elsewhere() {
    let sheet = |marks: u16| {
        let animal = Animal {
            marks,
            ..own(named("gecko"))
        };
        let config = AvatarConfig {
            atlas: 128,
            ..AvatarConfig::default()
        };
        animal.build(&config).expect("a gecko").skin.albedo
    };
    let (shown, again, other) = (sheet(0), sheet(0), sheet(4711));
    assert_eq!(shown, again, "one animal is painted one way");
    let differs = shown
        .iter()
        .zip(&other)
        .filter(|(a, b)| a.abs_diff(**b) > 40);
    assert!(differs.count() > shown.len() / 50);
}
