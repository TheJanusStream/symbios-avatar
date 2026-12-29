//! What every bird has to be, whichever page it is read off.

use crate::animal::Animal;
use crate::animal::species::birds;
use crate::avatar::AvatarConfig;

fn small() -> AvatarConfig {
    AvatarConfig {
        atlas: 64,
        ..AvatarConfig::default()
    }
}

#[test]
fn every_bird_stands_whole() {
    for species in birds() {
        let avatar = Animal::of(species, &species.coats[0])
            .build(&small())
            .expect("a bird");
        let name = species.name;
        let mesh = &avatar.meshes[0].mesh;
        assert!(mesh.positions.iter().all(|at| at.is_finite()), "{name}");
        let lowest = |of: &[glam::Vec3]| of.iter().map(|at| at.y).fold(9.0, f32::min);
        let foot = lowest(&avatar.parts.body.positions);
        assert!(foot.abs() < 0.01 * species.tall, "{name} stands at {foot}");
        let tail = lowest(&mesh.positions);
        assert!(tail > -0.02 * species.tall, "{name} hangs to {tail}");
        let mut edges = std::collections::BTreeMap::new();
        for t in &avatar.parts.body.faces {
            for k in 0..3 {
                *edges.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
            }
        }
        // Open behind the eyes, as every animal's sockets are.
        let eyes = avatar.parts.eyes.as_ref().expect("eyes");
        let at_an_eye = |point: u32| {
            [&eyes.left, &eyes.right].iter().any(|eye| {
                let lid = eye.upper_joint.expect("a lid");
                let off =
                    avatar.parts.body.positions[point as usize] - avatar.rig.joints[lid].position;
                off.length() < 0.05 * species.tall
            })
        };
        let loose = edges
            .iter()
            .filter(|&(&(a, b), &many)| many != 1 || !edges.contains_key(&(b, a)))
            .filter(|&(&(a, b), _)| !(at_an_eye(a) && at_an_eye(b)))
            .count();
        assert_eq!(loose, 0, "{name}: its skin is not closed");
        for own in &avatar.parts.weights.vertices {
            let sum: f32 = own.iter().map(|by| by.weight).sum();
            assert!((sum - 1.0).abs() < 1e-3, "{name}: a point is held by {sum}");
        }
    }
}

fn named(name: &str) -> &'static crate::animal::Species {
    let own = birds().find(|species| species.name == name);
    own.expect("a bird of that name")
}

fn built(name: &str) -> crate::Avatar {
    let species = named(name);
    Animal::of(species, &species.coats[0])
        .build(&small())
        .expect("a bird")
}

#[test]
fn no_bird_costs_more_than_a_beast_may() {
    for species in birds() {
        let avatar = built(species.name);
        let all: usize = avatar
            .meshes
            .iter()
            .map(|own| own.mesh.triangulated().len())
            .sum();
        assert!(all <= 24_000, "{}: {all} triangles", species.name);
        let joints = avatar.rig.len();
        assert!(joints <= 200, "{}: {joints} joints", species.name);
    }
}

#[test]
fn every_slider_leaves_every_bird_whole() {
    use crate::animal::traits::Traits;
    let ends = [
        Traits {
            young: 1.0,
            ..Traits::default()
        },
        Traits {
            young: 1.0,
            head: 1.0,
            eyes: 1.0,
            neck: -1.0,
            legs: -1.0,
            heft: 1.0,
            ..Traits::default()
        },
        Traits {
            head: -1.0,
            neck: 1.0,
            legs: 1.0,
            heft: -1.0,
            long: 1.0,
            muzzle: 1.0,
            tail: 1.0,
            ears: 1.0,
            ..Traits::default()
        },
        Traits {
            long: -1.0,
            tail: -1.0,
            muzzle: -1.0,
            size: 1.0,
            ..Traits::default()
        },
    ];
    for species in birds() {
        for (k, traits) in ends.iter().enumerate() {
            let avatar = Animal::of(species, &species.coats[0])
                .bent(traits)
                .build(&small())
                .expect("a bird");
            let what = format!("{} at {k}", species.name);
            let mesh = &avatar.meshes[0].mesh;
            assert!(mesh.positions.iter().all(|at| at.is_finite()), "{what}");
            let low = mesh.positions.iter().map(|at| at.y).fold(9.0, f32::min);
            let high = mesh.positions.iter().map(|at| at.y).fold(0.0, f32::max);
            assert!(low > -0.03 * high, "{what} hangs {low} m to the ground");
        }
    }
}

#[test]
fn birds_of_a_family_cross_and_what_they_cannot_share_is_one_of_twos() {
    let (raven, magpie) = (named("raven"), named("magpie"));
    let own = |species: &crate::animal::Species| Animal::of(species, &species.coats[0]);
    let half = own(raven).crossed(&own(magpie), 0.6);
    let page = |animal: &Animal| animal.bird.expect("a bird").page;
    let (a, b, c) = (page(&own(raven)), page(&own(magpie)), page(&half));
    assert!((c.tail[0] - (a.tail[0] * 0.4 + b.tail[0] * 0.6)).abs() < 1e-5);
    assert_eq!(half.bird.expect("a bird").ways, magpie.bird.unwrap().ways);
    assert!(half.build(&small()).is_some());
}

#[test]
fn a_wing_closed_lies_on_the_flank_and_open_is_wider_than_the_bird_is_long() {
    for species in birds().filter(|own| own.name != "penguin") {
        let avatar = built(species.name);
        let wide = |open: f32| {
            let mut pose = crate::anim::Pose::rest(&avatar.rig);
            avatar.rig.spread_wings(&mut pose, open, open);
            let posed = pose
                .forward(&avatar.rig)
                .deform_mesh(&avatar.rig, &avatar.meshes[0].mesh);
            posed.positions.iter().map(|at| at.x).fold(0.0, f32::max)
        };
        let (closed, open) = (wide(0.0), wide(1.0));
        assert!(
            open > 2.2 * closed,
            "{}: {closed} m closed, {open} m open",
            species.name
        );
    }
}

#[test]
fn a_pecking_bird_has_its_beak_on_the_ground() {
    use crate::anim::winged::plumed;
    let mut wrong = Vec::new();
    for species in birds() {
        let avatar = built(species.name);
        let rig = &avatar.rig;
        let beak = rig.wings.as_ref().and_then(|own| own.beak).expect("a beak");
        let head = rig.in_zone(crate::plan::Zone::Head)[0];
        let mut pose = crate::anim::Pose::rest(rig);
        plumed::peck(rig, &mut pose, 1.0);
        let posed = pose.forward(rig);
        let high =
            |at: glam::Vec3| (posed.positions[head] + posed.rotations[head] * at).y / species.tall;
        // A hooked one's bend is there first, its tip close by.
        let (bend, tip) = (high(beak.bend), high(beak.tip));
        if bend.abs() > 0.05 || !(-0.01..0.12).contains(&tip) {
            wrong.push(format!("{} pecks at {bend}, its tip {tip}", species.name));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_hooked_beak_ends_in_a_point() {
    let mut blunt = Vec::new();
    for name in [
        "golden eagle",
        "white-headed eagle",
        "falcon",
        "barn owl",
        "eagle owl",
        "macaw",
        "cockatoo",
        "parrot",
        "phoenix",
        "thunderbird",
    ] {
        let avatar = built(name);
        let rig = &avatar.rig;
        let beak = rig.wings.as_ref().and_then(|own| own.beak).expect("a beak");
        let head = rig.in_zone(crate::plan::Zone::Head)[0];
        let tip = rig.joints[head].position + beak.tip;
        let long = (rig.joints[beak.jaw].position - tip).length();
        // How wide it is a twelfth of its length from the tip.
        let wide = avatar.parts.body.positions.iter();
        let wide = wide
            .filter(|at| at.distance(tip) < long / 12.0)
            .map(|at| at.x.abs())
            .fold(0.0, f32::max);
        if wide > 0.05 * long {
            blunt.push(format!("{name} {:.3}", wide / long));
        }
    }
    assert!(blunt.is_empty(), "round at the tip: {}", blunt.join(", "));
}

#[test]
fn a_standing_bird_holds_its_head_still_and_then_is_elsewhere() {
    use crate::anim::winged::plumed::About;
    let avatar = built("hen");
    let head = avatar.rig.in_zone(crate::plan::Zone::Head)[0];
    let mut about = About::seeded(7);
    let (mut still, mut turning, mut before) = (0, 0, None);
    for _ in 0..1800 {
        let mut pose = crate::anim::Pose::rest(&avatar.rig);
        assert!(about.look(&avatar.rig, &mut pose, 1.0 / 60.0));
        let now = pose.forward(&avatar.rig).rotations[head];
        if let Some(before) = before.replace(now) {
            if now.angle_between(before) < 1e-3 {
                still += 1;
            } else {
                turning += 1;
            }
        }
    }
    assert!(still > 5 * turning, "{still} frames still, {turning} not");
    assert!(turning > 60, "it looks about {turning} frames in 30 s");
}

#[test]
fn every_gesture_of_a_bird_goes_out_and_comes_back() {
    use crate::anim::gesture;
    let avatar = built("cockatoo");
    for name in gesture::roster(&avatar.rig) {
        let clip = gesture::for_body(&avatar.rig, name).expect("a gesture of its roster");
        let state = crate::anim::winged::rests::seconds(&avatar.rig, name).is_some();
        if !state && !clip.tracks.is_empty() {
            assert!(gesture::returns_to_rest(&clip), "{name} does not come back");
        }
    }
}

#[test]
fn two_birds_of_one_coat_carry_their_spots_elsewhere() {
    let species = named("barn owl");
    let sheet = |marks: u16| {
        let own = Animal {
            marks,
            ..Animal::of(species, &species.coats[0])
        };
        let config = AvatarConfig {
            atlas: 256,
            ..AvatarConfig::default()
        };
        own.build(&config).expect("a bird").skin.albedo
    };
    assert_eq!(sheet(0), sheet(0));
    assert_ne!(sheet(0), sheet(9));
}

#[test]
fn a_neck_is_as_many_joints_whatever_grows_on_it() {
    for species in birds() {
        let neck = built(species.name).rig.in_zone(crate::plan::Zone::Neck);
        assert_eq!(neck.len(), super::bones::NECKS, "{}", species.name);
    }
}

/// Every part that is a body and no sheet - beaks, toes, legs, combs, a penguin's
/// wings - shows its outer side: a renderer draws the other one not at all.
#[test]
fn every_part_of_a_bird_is_right_side_out() {
    let mut wrong = Vec::new();
    for species in birds() {
        let avatar = built(species.name);
        let mesh = &avatar.meshes[0].mesh;
        // What hangs together, by the places its corners share.
        let mut places = std::collections::BTreeMap::new();
        let of: Vec<usize> = mesh
            .positions
            .iter()
            .map(|at| {
                let next = places.len();
                *places
                    .entry(at.to_array().map(f32::to_bits))
                    .or_insert(next)
            })
            .collect();
        let mut above: Vec<usize> = (0..places.len()).collect();
        fn top(above: &mut [usize], mut at: usize) -> usize {
            while above[at] != at {
                above[at] = above[above[at]];
                at = above[at];
            }
            at
        }
        let triangles = mesh.triangulated();
        for t in &triangles {
            for k in 1..3 {
                let (a, b) = (of[t[0] as usize], of[t[k] as usize]);
                let (a, b) = (top(&mut above, a), top(&mut above, b));
                above[a] = b;
            }
        }
        let mut parts: std::collections::BTreeMap<usize, Vec<[glam::Vec3; 3]>> =
            std::collections::BTreeMap::new();
        let mut edges = std::collections::BTreeMap::new();
        for t in &triangles {
            let own = top(&mut above, of[t[0] as usize]);
            for k in 0..3 {
                let (a, b) = (of[t[k] as usize], of[t[(k + 1) % 3] as usize]);
                *edges.entry((own, a.min(b), a.max(b))).or_insert(0) += 1;
            }
            let at = t.map(|corner| mesh.positions[corner as usize]);
            parts.entry(own).or_default().push(at);
        }
        for (own, part) in &parts {
            // A feather is a sheet, most of it edge.
            let of_it = edges.range((*own, 0, 0)..(own + 1, 0, 0));
            if of_it.filter(|&(_, &many)| many == 1).count() * 4 > part.len() {
                continue;
            }
            let corners = part.iter().flatten().count() as f32;
            let middle = part.iter().flatten().sum::<glam::Vec3>() / corners;
            let (mut holds, mut covers) = (0.0, 0.0);
            for t in part {
                let [a, b, c] = t.map(|at| at - middle);
                holds += a.dot(b.cross(c)) / 6.0;
                covers += (b - a).cross(c - a).length() / 2.0;
            }
            // As a share of the ball that has as much skin.
            let full = holds / (covers.powi(3) / 113.1).sqrt().max(1e-12);
            if full < 0.0 {
                let many = part.len();
                wrong.push(format!(
                    "{} at {middle:.2?}, {many}: {full:.2}",
                    species.name
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
