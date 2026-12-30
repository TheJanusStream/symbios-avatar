//! The wild mammals, small, large and fabled: their pages, their coats and their
//! species, for the lists of [`super::species::ALL`] and [`super::coats::ALL`].

pub mod coats;
pub mod fabled;
pub mod large;
pub mod small;
pub mod species;

#[cfg(test)]
mod tests {
    use crate::anim::Ground;
    use crate::anim::driver::{Driver, Inputs, level_ground};
    use crate::animal::species::{ALL, Species};
    use crate::animal::{Animal, Traits};
    use crate::avatar::{Avatar, AvatarConfig};
    use crate::plan::Zone;
    use glam::Vec3;

    /// The species of this module, which end the list.
    fn own() -> impl Iterator<Item = &'static Species> {
        ALL.iter().skip_while(|own| own.name != "hare")
    }

    fn built(species: &Species, young: f32) -> Avatar {
        let config = AvatarConfig {
            atlas: 16,
            ..AvatarConfig::default()
        };
        let by = Traits {
            young,
            ..Traits::default()
        };
        Animal::of(species, &species.coats[0])
            .bent(&by)
            .build(&config)
            .expect("it builds")
    }

    #[test]
    fn no_name_is_there_twice_and_every_one_keeps_its_budget() {
        let names: Vec<&str> = ALL.iter().map(|own| own.name).collect();
        for (i, name) in names.iter().enumerate() {
            assert!(!names[..i].contains(name), "two are called {name}");
        }
        for species in own() {
            let avatar = built(species, 0.0);
            let whole = avatar.budget.tris;
            assert!(whole <= 27_000, "{}: {whole} triangles", species.name);
        }
    }

    #[test]
    fn each_sits_on_its_feet_and_lies_on_the_ground() {
        // An otter stood on its elbows with its feet in the air, and an elephant
        // lay on the tip of its trunk.
        let mut wrong = Vec::new();
        for species in own() {
            for young in [0.0, 1.0] {
                let avatar = built(species, young);
                let mesh = &avatar.meshes[0].mesh;
                let paw = |own: &[crate::rig::skin::Influence]| {
                    let most = own.iter().max_by(|a, b| a.weight.total_cmp(&b.weight))?;
                    match avatar.rig.joints[usize::from(most.joint)].zone {
                        Zone::Extremity(limb) => Some(limb as usize),
                        _ => None,
                    }
                };
                // The hands of one on its hind legs are up where they belong.
                let stood_on = avatar.rig.ground_contacts();
                let stood_on: Vec<usize> = stood_on.into_iter().map(|own| own as usize).collect();
                for gesture in ["Sit", "Lie Down"] {
                    let mut driver = Driver::seeded(3);
                    let mut held = None;
                    for frame in 0..300 {
                        let inputs = Inputs {
                            delta: 1.0 / 60.0,
                            gesture: (frame == 0).then_some(gesture),
                            ..Inputs::default()
                        };
                        held = driver.drive(&avatar.rig, &inputs, level_ground);
                    }
                    let held = held.expect("an animal is posed");
                    let skin = held
                        .pose
                        .forward(&avatar.rig)
                        .deform_mesh(&avatar.rig, mesh);
                    let mut low = f32::MAX;
                    let mut paws = std::collections::BTreeMap::new();
                    for (at, own) in skin.positions.iter().zip(&mesh.skin) {
                        let high = at.y / species.tall;
                        low = low.min(high);
                        if let Some(limb) = paw(own).filter(|limb| stood_on.contains(limb)) {
                            let own = paws.entry(limb).or_insert(f32::MAX);
                            *own = own.min(high);
                        }
                    }
                    let most = paws.values().copied().fold(0.0, f32::max);
                    let up = gesture == "Sit" && most > 0.07;
                    if up || !(-0.03..0.03).contains(&low) {
                        wrong.push(format!(
                            "{} {young} young, {gesture}: lowest {low:.3}, a paw {most:.3} up",
                            species.name
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn none_goes_into_the_ground_at_any_speed() {
        // Walking, running and as fast as it can: over a second of each, no
        // point of its skin is further under the floor than a hair's breadth of
        // its height. A trunk is a spring and has the same floor.
        let mut wrong = Vec::new();
        for species in own() {
            for young in [0.0, 1.0] {
                let avatar = built(species, young);
                let tall = species.tall;
                for froude in [0.2f32, 0.9, 3.0] {
                    let speed = (froude * 9.81 * tall * 0.8).sqrt();
                    let mut driver = Driver::seeded(3);
                    let mut at = Vec3::ZERO;
                    let mut deepest = 0.0f32;
                    for frame in 0..180 {
                        let velocity = Vec3::Z * speed;
                        at += velocity / 60.0;
                        let inputs = Inputs {
                            delta: 1.0 / 60.0,
                            velocity,
                            at,
                            ..Inputs::default()
                        };
                        let ground = |at: Vec3| -> Option<Ground> { level_ground(at) };
                        let driven = driver
                            .drive(&avatar.rig, &inputs, ground)
                            .expect("an animal is posed");
                        if frame < 120 || frame % 4 != 0 {
                            continue;
                        }
                        let skin = driven
                            .pose
                            .forward(&avatar.rig)
                            .deform_mesh(&avatar.rig, &avatar.meshes[0].mesh);
                        let low = skin.positions.iter().map(|at| at.y).fold(0.0, f32::min);
                        deepest = deepest.min(low / tall);
                    }
                    if deepest < -0.03 {
                        wrong.push(format!(
                            "{} at {froude}, {young} young: {deepest:.3} of its height",
                            species.name
                        ));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
