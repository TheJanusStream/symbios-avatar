//! What is worn on the back and the body, checked on several people and at the
//! far ends of its sliders.

use glam::Vec3;

use super::{Grown, MAKERS, grow};
use crate::anim::{Gait, Ground, Idle, Pose, Stride, Walk};
use crate::extras::{Extra, Slider};
use crate::human::shape::Shaped;
use crate::human::template::{JOINTS, Template};
use crate::mesh::PolyMesh;
use crate::plan::Archetype;
use crate::record::AvatarRecord;
use crate::rig::{Rig, SkinWeights};

/// The kinds checked here, each with the most triangles a design of it may
/// cost.
const KINDS: [(&str, usize); 14] = [
    ("wings", 2_600),
    ("tail", 900),
    ("spines", 900),
    ("fins", 1_250),
    ("claws", 1_150),
    ("shoulders", 1_000),
    ("limbs", 1_700),
    ("machines", 1_550),
    ("aura", 400),
    ("feet", 3_950),
    ("cape", 1_900),
    ("flames", 3_200),
    ("spell", 1_900),
    ("familiar", 1_300),
];

/// The most joints a skinned mesh is drawn with where the engine keeps them in
/// one fixed block.
const MOST_JOINTS: usize = 256;

struct Person {
    name: &'static str,
    shaped: Shaped,
    rig: Rig,
}

fn person(name: &'static str, change: impl Fn(&mut AvatarRecord)) -> Person {
    let mut record = AvatarRecord::default();
    change(&mut record);
    let Archetype::Humanoid(params) = record.archetype.clone() else {
        panic!("a person");
    };
    let shaped = Shaped::of(&record, &params);
    let mut rig = crate::human::rig(&record, &shaped).expect("a rig");
    rig.arm_drop = crate::human::arm_drop(&shaped, Template::get());
    // The eyes and the mouth's corners add the rest of them.
    while rig.len() < JOINTS {
        rig.attach(15, shaped.joints[15], crate::rig::Role::Helper)
            .expect("a joint");
    }
    Person { name, shaped, rig }
}

fn tall(record: &mut AvatarRecord, height: f32) {
    if let Archetype::Humanoid(params) = &mut record.archetype {
        params.height = height;
    }
}

fn people() -> Vec<Person> {
    vec![
        person("woman", |of| of.composites.femininity = 1.0),
        person("man", |of| of.composites.femininity = -1.0),
        person("heavy", |of| of.composites.body_fat = 0.45),
        person("thin and tall", |of| {
            tall(of, 2.1);
            of.composites.body_fat = 0.08;
        }),
        person("small", |of| tall(of, 1.15)),
    ]
}

fn designs() -> impl Iterator<Item = (&'static str, &'static str, usize)> {
    KINDS.into_iter().flat_map(|(kind, most)| {
        let maker = MAKERS
            .iter()
            .find(|maker| maker.kind.name == kind)
            .expect("a kind");
        maker
            .kind
            .styles
            .iter()
            .map(move |style| (kind, style.name, most))
    })
}

fn set(extra: &mut Extra, slider: Slider, to: f32) {
    *match slider {
        Slider::Size => &mut extra.size,
        Slider::Length => &mut extra.length,
        Slider::Width => &mut extra.width,
        Slider::Curve => &mut extra.curve,
        Slider::Twist => &mut extra.twist,
        Slider::Spread => &mut extra.spread,
        Slider::Lean => &mut extra.lean,
        Slider::Place => &mut extra.place,
        Slider::Detail => &mut extra.detail,
    } = to;
}

/// The design, each slider alone at either end, and all of them together.
fn ends(kind: &str, style: &str) -> Vec<Extra> {
    let plain = Extra::new(kind, style);
    let mut all = vec![plain.clone()];
    for to in [-3.0, 3.0] {
        let mut every = plain.clone();
        for slider in Slider::ALL {
            let mut one = plain.clone();
            set(&mut one, slider, to);
            set(&mut every, slider, to);
            all.push(one);
        }
        all.push(every);
    }
    all
}

fn worn(on: &Person, extras: &[Extra]) -> (Grown, Rig) {
    let mut rig = on.rig.clone();
    let grown = grow(extras, &on.shaped, &mut rig, Vec3::splat(0.6), None);
    rig.moving.clone_from(&grown.moving);
    (grown, rig)
}

fn meshes(of: &Grown) -> [&PolyMesh; 2] {
    [&of.solid, &of.veil]
}

fn triangles(of: &Grown) -> usize {
    meshes(of)
        .iter()
        .map(|mesh| mesh.triangulated().len())
        .sum()
}

/// How many triangles face the other way than their corners' normals.
fn turned_wrong(mesh: &PolyMesh) -> usize {
    let normals = mesh.shading_normals();
    let wrong = |corners: &&[u32; 3]| {
        let at = corners.map(|corner| mesh.positions[corner as usize]);
        let out: Vec3 = corners.iter().map(|&corner| normals[corner as usize]).sum();
        (at[1] - at[0]).cross(at[2] - at[0]).dot(out) < -1.0e-9
    };
    mesh.triangulated().iter().filter(wrong).count()
}

/// How deep, at the most, a piece lies inside the limbs that `joints` carry.
fn depth_inside(on: &Person, rig: &Rig, pose: &Pose, grown: &Grown, joints: &[usize]) -> f32 {
    let template = Template::get();
    let weights = SkinWeights {
        vertices: template.skin.clone(),
    };
    let points = pose.forward(rig).deform(rig, &on.shaped.points, &weights);
    let faces = template
        .triangles
        .iter()
        .map(|corners| corners.map(|corner| template.corners[corner as usize].point));
    let mut normals = vec![Vec3::ZERO; points.len()];
    for face in faces {
        let at = face.map(|corner| points[corner as usize]);
        for corner in face {
            normals[corner as usize] += (at[1] - at[0]).cross(at[2] - at[0]);
        }
    }
    let limb: Vec<bool> = (template.skin.iter())
        .map(|skin| {
            let held = skin
                .iter()
                .filter(|held| joints.contains(&usize::from(held.joint)));
            held.map(|held| held.weight).sum::<f32>() > 0.6
        })
        .collect();
    let mut deepest = 0.0f32;
    for mesh in meshes(grown) {
        let posed = pose.forward(rig).deform_mesh(rig, mesh);
        for corners in posed.triangulated() {
            let at = corners.map(|corner| posed.positions[corner as usize]);
            for spot in [at[0], (at[0] + at[1] + at[2]) / 3.0] {
                let near =
                    (0..points.len()).map(|point| (points[point].distance_squared(spot), point));
                let Some((apart, point)) = near.min_by(|a, b| a.0.total_cmp(&b.0)) else {
                    continue;
                };
                let under = (points[point] - spot).dot(normals[point].normalize_or(Vec3::Y));
                if limb[point] && apart < 0.01 && under > 0.0 {
                    deepest = deepest.max(under);
                }
            }
        }
    }
    deepest
}

/// Standing, and through a stride.
fn stances(rig: &Rig) -> Vec<Pose> {
    let ground = |foot: Vec3| Some(Ground::level(Vec3::new(foot.x, 0.0, foot.z)));
    let mut stand = Pose::rest(rig);
    Idle::seeded(3).drive(rig, &mut stand, 0.4);
    let mut all = vec![stand];
    for step in 0..6 {
        let mut pose = Pose::rest(rig);
        let walk = Walk::at(step as f32 / 6.0);
        walk.drive(
            rig,
            &mut pose,
            &Gait::natural(rig),
            &Stride::for_body(rig, 1.0),
            ground,
        );
        all.push(pose);
    }
    for (at, pose) in all.iter_mut().enumerate() {
        rig.stir(pose, &crate::rig::Stirring::at(0.37 * at as f32));
    }
    all
}

/// Hands and arms; legs and feet.
fn arms() -> Vec<usize> {
    [16, 17, 28, 29, 33, 34, 35, 36]
        .into_iter()
        .chain(37..77)
        .collect()
}
const LEGS: [usize; 6] = [2, 3, 5, 6, 8, 9];

#[test]
fn every_piece_is_whole_at_every_end_on_everybody() {
    for on in &people() {
        for (kind, style, _) in designs() {
            for extra in ends(kind, style) {
                let (grown, rig) = worn(on, std::slice::from_ref(&extra));
                let what = format!("{extra:?} on {}", on.name);
                assert!(triangles(&grown) > 0, "nothing of {what}");
                // A cape hangs on three chains of five.
                let most = if kind == "cape" { 15 } else { 8 };
                assert!(
                    rig.len() - JOINTS <= most,
                    "{} joints of {what}",
                    rig.len() - JOINTS
                );
                for mesh in meshes(&grown) {
                    assert!(
                        mesh.positions
                            .iter()
                            .chain(&mesh.normals)
                            .chain(&mesh.colours)
                            .all(|at| at.is_finite()),
                        "{what}"
                    );
                    let long = mesh
                        .normals
                        .iter()
                        .all(|normal| (normal.length() - 1.0).abs() < 1.0e-3);
                    assert!(long, "a normal of no length on {what}");
                    let low = mesh
                        .positions
                        .iter()
                        .fold(f32::MAX, |low, at| low.min(at.y));
                    assert!(low > -0.004, "{low} under the floor: {what}");
                    let wrong = turned_wrong(mesh);
                    let all = mesh.triangulated().len();
                    // A sheet bent double at the end of a slider has a few
                    // corners whose smooth normal leaves their own side.
                    let most = if extra == Extra::new(kind, style) {
                        all / 50
                    } else {
                        all / 12
                    };
                    assert!(wrong <= most, "{wrong} of {all} inside out: {what}");
                    for skin in &mesh.skin {
                        let sum: f32 = skin.iter().map(|held| held.weight).sum();
                        assert!((sum - 1.0).abs() < 1.0e-3, "{what}");
                        assert!(
                            skin.iter().all(|held| usize::from(held.joint) < rig.len()),
                            "{what}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_design_keeps_to_its_budget() {
    let on = &people()[0];
    for (kind, style, most) in designs() {
        let cost = triangles(&worn(on, &[Extra::new(kind, style)]).0);
        assert!(cost <= most, "{kind}/{style}: {cost} of {most}");
    }
}

#[test]
fn a_person_with_everything_on_can_still_be_drawn() {
    let on = &people()[0];
    // What costs the most joints, as often as a record may ask for it.
    let greedy = [
        "cape/royal",
        "cape/scarf",
        "familiar/bat",
        "flames/spirit",
        "spell/fire",
        "wings/angel",
        "tail/fox",
        "machines/drones",
        "aura/leaves",
        "fins/hermes",
        "machines/orbs",
        "cape/hero",
    ];
    let extras: Vec<Extra> = greedy
        .iter()
        .cycle()
        .take(crate::extras::MOST)
        .map(|name| {
            let (kind, style) = name.split_once('/').expect("a kind and a style");
            let mut extra = Extra::new(kind, style);
            extra.detail = 3.0;
            extra
        })
        .collect();
    let (_, rig) = worn(on, &extras);
    assert!(rig.len() <= MOST_JOINTS, "{} joints", rig.len());
}

#[test]
fn the_same_record_grows_the_same_piece() {
    let on = &people()[1];
    for (kind, style, _) in designs() {
        let extra = [Extra::new(kind, style)];
        let (one, two) = (worn(on, &extra), worn(on, &extra));
        assert_eq!(one.0.solid, two.0.solid, "{kind}/{style}");
        assert_eq!(one.0.veil, two.0.veil, "{kind}/{style}");
        assert_eq!(one.0.moving, two.0.moving, "{kind}/{style}");
    }
}

#[test]
fn wings_clear_the_arms_and_tails_the_legs() {
    for on in &people() {
        for (kind, style, _) in designs()
            .filter(|(kind, style, _)| ["wings", "tail"].contains(kind) || *style == "hermes")
        {
            let (grown, rig) = worn(on, &[Extra::new(kind, style)]);
            for (at, pose) in stances(&rig).iter().enumerate() {
                let limbs = if kind == "wings" {
                    arms()
                } else {
                    LEGS.to_vec()
                };
                let deep = depth_inside(on, &rig, pose, &grown, &limbs);
                // What is strapped on starts a little inside the strap.
                let most = if style == "hermes" { 0.012 } else { 0.004 };
                assert!(
                    deep < most,
                    "{kind}/{style} is {deep} m inside a limb of the {} in stance {at}",
                    on.name
                );
            }
        }
    }
}

#[test]
fn what_is_worn_does_not_change_how_the_body_walks() {
    for on in &people() {
        let bare = stances(&on.rig);
        for (kind, style, _) in designs() {
            let (_, rig) = worn(on, &[Extra::new(kind, style)]);
            if rig.len() == on.rig.len() {
                continue;
            }
            for (at, (pose, bare)) in stances(&rig).iter().zip(&bare).enumerate() {
                for joint in 0..on.rig.len() {
                    let apart = pose.rotations[joint].angle_between(bare.rotations[joint]);
                    assert!(
                        apart < 0.03,
                        "{kind}/{style} turns joint {joint} of the {} by {apart} in stance {at}",
                        on.name
                    );
                }
            }
        }
    }
}

/// What each design costs and how it lies: `cargo test --release costs_of
/// -- --ignored --nocapture`.
#[test]
#[ignore = "prints a table"]
fn costs_of_every_design() {
    let everybody = people();
    for (kind, style, _) in designs() {
        let extra = [Extra::new(kind, style)];
        let (grown, rig) = worn(&everybody[0], &extra);
        let start = std::time::Instant::now();
        for _ in 0..20 {
            std::hint::black_box(worn(&everybody[0], &extra));
        }
        let spent = start.elapsed().as_secs_f32() * 50.0;
        let mut most = 0;
        let mut low = f32::MAX;
        let mut wrong = (0.0f32, String::new());
        for on in &everybody {
            for extra in ends(kind, style) {
                let grown = worn(on, std::slice::from_ref(&extra)).0;
                most = most.max(triangles(&grown));
                for mesh in meshes(&grown) {
                    low = mesh.positions.iter().fold(low, |low, at| low.min(at.y));
                    let share = turned_wrong(mesh) as f32 / mesh.triangulated().len().max(1) as f32;
                    if share > wrong.0 {
                        wrong = (share, format!("{} {extra:?}", on.name));
                    }
                }
            }
        }
        let mut deep = String::new();
        if ["wings", "tail", "fins"].contains(&kind) {
            for on in &everybody {
                let (grown, rig) = worn(on, &extra);
                let limbs = if kind == "wings" {
                    arms()
                } else {
                    LEGS.to_vec()
                };
                let each = stances(&rig)
                    .iter()
                    .map(|pose| depth_inside(on, &rig, pose, &grown, &limbs) * 1000.0)
                    .fold(0.0, f32::max);
                deep += &format!(" {each:.0}");
            }
        }
        println!(
            "{kind}/{style}: {} triangles (at most {most}), {} joints, {spent:.2} ms, lowest {low:.3}, inside out {:.3} {}, mm in limbs{deep}",
            triangles(&grown),
            rig.len() - JOINTS,
            wrong.0,
            if wrong.0 > 0.02 { wrong.1.as_str() } else { "" },
        );
    }
}
