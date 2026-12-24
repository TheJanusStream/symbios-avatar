//! What must hold for everything worn on the head and the face (#573): whole
//! on every head and at every slider's end, facing outward, inside its budget,
//! the same each time.

use symbios_avatar::extras::{MOST, Slider, kinds};
use symbios_avatar::{Avatar, AvatarConfig, AvatarRecord, Extra, MeshKind, PolyMesh, Vec3};

const KINDS: [&str; 12] = [
    "horns", "antlers", "unicorn", "crystals", "antennae", "ears", "teeth", "brow", "halo",
    "crown", "tech", "mask",
];

/// The most triangles any one style of a kind takes as designed.
fn budget(kind: &str) -> usize {
    match kind {
        "unicorn" | "crystals" => 1_000,
        "brow" => 1_100,
        "ears" | "horns" | "antennae" | "halo" | "teeth" => 1_500,
        "tech" => 1_700,
        "crown" => 2_000,
        "antlers" | "mask" => 2_500,
        _ => 1_500,
    }
}

/// A plain person, and heads as unlike it as the sliders make them.
fn people() -> Vec<AvatarRecord> {
    let person = |set: &[(&str, i64)]| {
        let mut wire = serde_json::to_value(AvatarRecord::default()).expect("a record writes");
        for (path, to) in set {
            let slot = path
                .split('.')
                .try_fold(&mut wire, |at, key| at.get_mut(key));
            *slot.expect("an axis") = serde_json::json!(to * 1000);
        }
        let mut record: AvatarRecord = serde_json::from_value(wire).expect("it reads back");
        record.sanitize();
        record
    };
    vec![
        person(&[]),
        person(&[("composites.femininity", 1)]),
        person(&[("composites.femininity", -1)]),
        person(&[("archetype.headBreadth", 3)]),
        person(&[("archetype.headBreadth", -3)]),
        person(&[("archetype.headSize", 3), ("face.style", 1)]),
        person(&[("archetype.headSize", -3)]),
    ]
}

fn wearing(record: &AvatarRecord, extras: &[Extra]) -> Avatar {
    let mut record = record.clone();
    record.extras = extras.to_vec();
    let config = AvatarConfig {
        atlas: 64,
        ..AvatarConfig::default()
    };
    Avatar::build_with(&record, &config).expect("a person builds")
}

fn worn(avatar: &Avatar) -> impl Iterator<Item = &PolyMesh> {
    avatar
        .meshes
        .iter()
        .filter(|part| matches!(part.kind, MeshKind::Extra | MeshKind::Veil))
        .map(|part| &part.mesh)
}

fn skin(avatar: &Avatar) -> &PolyMesh {
    let part = avatar
        .meshes
        .iter()
        .find(|part| part.kind == MeshKind::Skin);
    &part.expect("a body").mesh
}

fn styles() -> impl Iterator<Item = (&'static str, &'static str)> {
    kinds()
        .filter(|kind| KINDS.contains(&kind.name))
        .flat_map(|kind| kind.styles.iter().map(|style| (kind.name, style.name)))
}

/// Every slider set by its number; one that means nothing to a style is idle.
fn pushed(kind: &str, style: &str, to: impl Fn(usize) -> f32) -> Extra {
    let mut extra = Extra::new(kind, style);
    for (which, slider) in Slider::ALL.into_iter().enumerate() {
        *extra.at_mut(slider) = to(which);
    }
    extra
}

fn triangles(avatar: &Avatar) -> usize {
    worn(avatar).map(|mesh| mesh.triangulated().len()).sum()
}

/// How much of a mesh faces the way its normals say, by area.
fn agreeing(mesh: &PolyMesh) -> f32 {
    let (mut good, mut all) = (0.0, 0.0);
    for corners in mesh.triangulated() {
        let [a, b, c] = corners.map(|at| at as usize);
        let at = |at: usize| mesh.positions[at];
        let area = (at(b) - at(a)).cross(at(c) - at(a));
        all += area.length();
        if area.dot(mesh.normals[a] + mesh.normals[b] + mesh.normals[c]) > 0.0 {
            good += area.length();
        }
    }
    if all > 0.0 { good / all } else { 1.0 }
}

/// Six times the room a mesh encloses: below zero it is inside out.
fn room(mesh: &PolyMesh) -> f32 {
    let middle = mesh.positions.iter().sum::<Vec3>() / mesh.vertex_count().max(1) as f32;
    let corners = mesh.triangulated();
    let cells = corners.iter().map(|corners| {
        let [a, b, c] = corners.map(|at| mesh.positions[at as usize] - middle);
        a.dot(b.cross(c))
    });
    cells.sum()
}

fn sound(avatar: &Avatar, what: &str) {
    assert!(
        skin(avatar).positions.iter().all(|at| at.is_finite()),
        "{what}: the skin is torn"
    );
    for mesh in worn(avatar) {
        assert!(mesh.channels_are_consistent(), "{what}: a channel is short");
        let near = |at: &Vec3| at.is_finite() && at.length() < 6.0;
        assert!(mesh.positions.iter().all(near), "{what}: a place is lost");
        let unit = |out: &Vec3| (out.length() - 1.0).abs() < 0.02;
        assert!(
            mesh.normals.iter().all(unit),
            "{what}: a normal is no direction"
        );
        assert!(
            mesh.colours.iter().all(|own| own.is_finite()),
            "{what}: a colour is lost"
        );
        for skin in &mesh.skin {
            let joints = avatar.rig.len();
            assert!(
                skin.iter().all(|bone| usize::from(bone.joint) < joints),
                "{what}: no such joint"
            );
            let whole: f32 = skin.iter().map(|bone| bone.weight).sum();
            assert!((whole - 1.0).abs() < 1.0e-3, "{what}: carried by {whole}");
        }
    }
}

#[test]
fn every_style_is_whole_on_every_head() {
    let people = people();
    let mut faults = Vec::new();
    for (kind, style) in styles() {
        let mut most = 0;
        for (who, record) in people.iter().enumerate() {
            let avatar = wearing(record, &[Extra::new(kind, style)]);
            let what = format!("{kind}/{style} on {who}");
            sound(&avatar, &what);
            most = most.max(triangles(&avatar));
            let Some(mesh) = worn(&avatar).next() else {
                assert!(matches!(style, "elf" | "goblin"), "{what}: nothing grew");
                continue;
            };
            let (agree, room) = (agreeing(mesh), room(mesh));
            if agree < 0.97 || room <= 0.0 {
                faults.push(format!(
                    "{what}: {agree:.3} of it faces out, room {room:.2e}"
                ));
            }
        }
        println!("{kind}/{style}: {most} triangles");
        if most > budget(kind) {
            faults.push(format!("{kind}/{style}: {most} triangles"));
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn styles_stay_sound_at_their_wild_ends() {
    let people = people();
    for (kind, style) in styles() {
        let ends = [
            pushed(kind, style, |_| 3.0),
            pushed(kind, style, |_| -3.0),
            pushed(kind, style, |which| if which % 2 == 0 { 3.0 } else { -3.0 }),
            pushed(kind, style, |which| if which % 2 == 0 { -3.0 } else { 3.0 }),
        ];
        for (end, extra) in ends.iter().enumerate() {
            for who in [0, 3, 5, 6] {
                let avatar = wearing(&people[who], std::slice::from_ref(extra));
                sound(&avatar, &format!("{kind}/{style}, end {end}, on {who}"));
            }
        }
    }
}

#[test]
fn a_head_with_everything_on_stays_under_the_joint_limit() {
    let record = &people()[0];
    let everything = KINDS.map(|kind| Extra::new(kind, ""));
    assert_eq!(everything.len(), MOST);
    let avatar = wearing(record, &everything);
    sound(&avatar, "everything");
    // The worst list: twelve pairs that each hang four joints of their own.
    let worst = wearing(record, &vec![Extra::new("ears", "rabbit"); MOST]);
    println!(
        "joints: {} with one of each, {} at worst",
        avatar.rig.len(),
        worst.rig.len()
    );
    assert!(worst.rig.len() <= 256, "{} joints", worst.rig.len());
}

#[test]
fn unknown_pieces_draw_nothing() {
    let record = &people()[0];
    let bare = wearing(record, &[]);
    for (kind, style) in [("third_arm", ""), ("horns", "teapot"), ("ears", "teapot")] {
        let avatar = wearing(record, &[Extra::new(kind, style)]);
        assert_eq!(worn(&avatar).count(), 0, "{kind}/{style}");
        assert_eq!(avatar.rig.len(), bare.rig.len());
        assert_eq!(skin(&avatar).positions, skin(&bare).positions);
        assert_eq!(skin(&avatar).faces, skin(&bare).faces);
    }
}

#[test]
fn the_same_pieces_come_out_the_same() {
    let record = &people()[1];
    for (kind, style) in styles() {
        let extra = [pushed(kind, style, |which| which as f32 * 0.4 - 1.5)];
        let (one, two) = (wearing(record, &extra), wearing(record, &extra));
        for (one, two) in worn(&one).zip(worn(&two)) {
            assert_eq!(one.positions, two.positions, "{kind}/{style}");
            assert_eq!(one.colours, two.colours, "{kind}/{style}");
        }
        assert_eq!(skin(&one).positions, skin(&two).positions, "{kind}/{style}");
    }
}

#[test]
fn an_elf_keeps_its_ears_and_a_cat_does_not() {
    let record = &people()[1];
    let bare = wearing(record, &[]);
    let elf = wearing(record, &[Extra::new("ears", "elf")]);
    let cat = wearing(record, &[Extra::new("ears", "cat")]);
    let highest = |avatar: &Avatar| {
        // The furthest out to the side at the height of the head.
        let at = skin(avatar)
            .positions
            .iter()
            .filter(|at| at.y > 1.3 && at.y < 2.2);
        at.map(|at| at.x)
            .filter(|x| *x < 0.2)
            .fold(0.0f32, f32::max)
    };
    assert_eq!(triangles(&elf), 0, "an elf's ears are its own");
    let moved = skin(&elf).positions.iter().zip(&skin(&bare).positions);
    let most = moved
        .map(|(to, from)| to.distance(*from))
        .fold(0.0, f32::max);
    assert!(most > 0.03, "drawn out by {most}, to {}", highest(&elf));
    let faces = |avatar: &Avatar| skin(avatar).triangulated().len();
    assert!(faces(&cat) < faces(&bare), "a cat's replace the person's");
}

/// Prints what each style costs; run it alone, with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn what_head_pieces_cost() {
    let record = &people()[0];
    let time = |extras: &[Extra]| {
        let runs = (0..15).map(|_| {
            let from = std::time::Instant::now();
            std::hint::black_box(wearing(record, extras));
            from.elapsed().as_secs_f64() * 1000.0
        });
        // The quickest is the one nothing else on the machine got into.
        runs.fold(f64::MAX, f64::min)
    };
    time(&[]);
    let bare = time(&[]);
    println!("a person with a 64 texel atlas: {bare:.2} ms");
    for (kind, style) in styles() {
        println!(
            "{kind}/{style}: +{:.2} ms",
            time(&[Extra::new(kind, style)]) - bare
        );
    }
    let everything = KINDS.map(|kind| Extra::new(kind, ""));
    println!("one of each: +{:.2} ms", time(&everything) - bare);
}
