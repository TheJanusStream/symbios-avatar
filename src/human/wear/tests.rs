//! What must hold of a dressed person, whoever they are.

use glam::Vec3;

use super::Wardrobe;
use crate::anim::{Ground, Pose};
use crate::avatar::{Avatar, AvatarConfig, MeshKind};
use crate::dress::{NONE, OVERS, SHOES, TOPS, TROUSERS};
use crate::human::template::Template;
use crate::mesh::PolyMesh;
use crate::plan::Archetype;
use crate::record::AvatarRecord;

/// A small atlas: these read shapes.
fn small() -> AvatarConfig {
    AvatarConfig {
        atlas: 64,
        ..AvatarConfig::default()
    }
}

fn person(femininity: f32, styles: [&str; 4], shape: impl Fn(&mut AvatarRecord)) -> AvatarRecord {
    let mut record = AvatarRecord::default();
    record.composites.femininity = femininity;
    let outfit = &mut record.outfit;
    for (worn, style) in [
        &mut outfit.top,
        &mut outfit.over,
        &mut outfit.trousers,
        &mut outfit.shoes,
    ]
    .into_iter()
    .zip(styles)
    {
        worn.style = style.to_owned();
        worn.length = 1.0;
    }
    shape(&mut record);
    record.sanitize();
    record
}

fn cloth(avatar: &Avatar) -> Option<&PolyMesh> {
    avatar
        .meshes
        .iter()
        .find(|m| m.kind == MeshKind::Cloth)
        .map(|m| &m.mesh)
}

/// Bodies as different as the record allows, or nearly.
fn bodies() -> Vec<AvatarRecord> {
    let limbs = |record: &mut AvatarRecord, to: [f32; 4]| {
        if let Archetype::Humanoid(own) = &mut record.archetype {
            [
                own.shoulder_width,
                own.hip_width,
                own.limb_length,
                own.extremity_size,
            ] = to;
        }
    };
    let mass = |record: &mut AvatarRecord, mass: f32, fat: f32| {
        record.composites.mass = mass;
        record.composites.body_fat = fat;
    };
    vec![
        person(1.0, ["top", "jacket", "slims", "boots"], |_| {}),
        person(-1.0, ["tee", "shirt", "jeans", "sneakers"], |_| {}),
        person(1.0, ["tee", "overcoat", "jeans", "sneakers"], |r| {
            mass(r, 2.5, 0.5)
        }),
        person(-1.0, ["tee", "coat", "slims", "boots"], |r| {
            mass(r, -2.2, 0.06)
        }),
        person(0.0, ["top", "jacket", "skirt", "boots"], |r| {
            limbs(r, [3.0, -2.0, 2.5, 3.0])
        }),
        person(1.0, ["tee", NONE, "jeans", "sneakers"], |r| {
            limbs(r, [-3.0, 3.0, -3.0, -2.0])
        }),
        person(1.0, ["dress", "cloak", NONE, "sandals"], |r| {
            mass(r, 1.0, 0.8)
        }),
        person(-1.0, ["tunic", "robe", "cargo", "tallboots"], |_| {}),
        person(1.0, ["sweater", "suit", "longskirt", "techboots"], |_| {}),
        person(-1.0, ["tunic", "breastplate", "slims", "tallboots"], |r| {
            mass(r, 2.0, 0.3)
        }),
        person(1.0, ["tank", "waistcoat", "cargo", "sandals"], |r| {
            limbs(r, [1.0, 2.0, 1.0, 1.0])
        }),
        person(-1.0, ["tee", "hoodie", "cargo", "sneakers"], |_| {}),
    ]
}

#[test]
fn the_wardrobe_holds_every_style_a_record_can_name() {
    let wardrobe = Wardrobe::get();
    let points = Template::get().skin.len();
    for style in TOPS
        .iter()
        .chain(&OVERS)
        .chain(&TROUSERS)
        .chain(&SHOES)
        .filter(|s| **s != NONE)
    {
        let garment = wardrobe
            .garment(style)
            .unwrap_or_else(|| panic!("no {style}"));
        for point in &garment.points {
            assert!(
                (point.share.iter().sum::<f32>() - 1.0).abs() < 0.01,
                "{style} hangs by its shares"
            );
            assert!(point.to.iter().all(|&to| usize::from(to) < points));
        }
        assert!(
            garment
                .triangles
                .iter()
                .flatten()
                .all(|&k| usize::from(k) < garment.corners.len())
        );
        assert_eq!(
            garment.sheet().region.len(),
            garment.size[0] * garment.size[1]
        );
    }
}

/// A reduction gone wrong leaves half a metre of cloth between two points,
/// and holes where the rest was.
#[test]
fn no_garment_has_lost_its_shape() {
    for style in TOPS
        .iter()
        .chain(&OVERS)
        .chain(&TROUSERS)
        .chain(&SHOES)
        .filter(|s| **s != NONE)
    {
        let record = match *style {
            s if TOPS.contains(&s) => person(1.0, [s, NONE, NONE, NONE], |_| {}),
            s if OVERS.contains(&s) => person(1.0, [NONE, s, NONE, NONE], |_| {}),
            s if TROUSERS.contains(&s) => person(1.0, [NONE, NONE, s, NONE], |_| {}),
            s => person(1.0, [NONE, NONE, NONE, s], |_| {}),
        };
        let avatar = Avatar::build_with(&record, &small()).unwrap();
        let mesh = cloth(&avatar).unwrap();
        let longest = mesh
            .faces
            .iter()
            .flat_map(|f| [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])])
            .map(|(a, b)| mesh.positions[a as usize].distance(mesh.positions[b as usize]))
            .fold(0.0, f32::max);
        assert!(longest < 0.40, "{style} has a side of {longest} m");
        assert!(mesh.faces.len() < 3_000, "{style}: {}", mesh.faces.len());
    }
}

#[test]
fn a_sleeve_ends_inside_the_one_worn_over_it() {
    let reach = |top: &str| {
        let record = person(1.0, [top, "jacket", "jeans", NONE], |_| {});
        let avatar = Avatar::build_with(&record, &small()).unwrap();
        cloth(&avatar)
            .unwrap()
            .positions
            .iter()
            .fold(0.0f32, |far, p| far.max(p.x))
    };
    assert_eq!(reach("tee"), reach(NONE), "the tee's cuff is out");
}

#[test]
fn no_trousers_are_worn_with_a_dress() {
    let count = |trousers: &str| {
        let record = person(1.0, ["dress", NONE, trousers, NONE], |_| {});
        let avatar = Avatar::build_with(&record, &small()).unwrap();
        cloth(&avatar).unwrap().faces.len()
    };
    assert_eq!(count("jeans"), count(NONE));
}

#[test]
fn any_body_is_dressed_within_its_budget() {
    for (who, record) in bodies().iter().enumerate() {
        let avatar = Avatar::build_with(record, &small()).expect("a person builds");
        let mesh = cloth(&avatar).expect("dressed");
        let skin = &mesh.skin;
        assert_eq!(skin.len(), mesh.positions.len());
        assert!(
            mesh.positions
                .iter()
                .chain(&mesh.normals)
                .all(|p| p.is_finite())
        );
        for own in skin {
            assert!((own.iter().map(|i| i.weight).sum::<f32>() - 1.0).abs() < 1e-3);
        }
        assert!(avatar.cloth.is_some());
        let all: usize = avatar.meshes.iter().map(|m| m.mesh.faces.len()).sum();
        // The rest is the eyes' and the hair's.
        assert!(all < 20_000, "{who}: {all} triangles");
        let again = Avatar::build_with(record, &small()).unwrap();
        assert_eq!(
            cloth(&again).unwrap().positions,
            mesh.positions,
            "{who} is dressed the same way twice"
        );
    }
}

/// How far along a ray the nearest triangle is.
fn meets(mesh: &PolyMesh, from: Vec3, way: Vec3, far: f32) -> bool {
    mesh.faces.iter().any(|face| {
        let [a, b, c] = [0, 1, 2].map(|k| mesh.positions[face[k] as usize]);
        let (ab, ac) = (b - a, c - a);
        let p = way.cross(ac);
        let det = ab.dot(p);
        if det.abs() < 1e-12 {
            return false;
        }
        let s = from - a;
        let u = s.dot(p) / det;
        let q = s.cross(ab);
        let v = way.dot(q) / det;
        u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..far).contains(&(ac.dot(q) / det))
    })
}

#[test]
fn no_skin_comes_through_the_cloth() {
    for (who, record) in bodies().iter().enumerate() {
        let avatar = Avatar::build_with(record, &small()).unwrap();
        let (skin, cloth) = (&avatar.meshes[0].mesh, cloth(&avatar).unwrap());
        // Cloth just under a drawn face of the skin that should lie over it.
        let through = skin
            .faces
            .iter()
            .filter(|face| {
                let [a, b, c] = [0, 1, 2].map(|k| skin.positions[face[k] as usize]);
                let out = (b - a).cross(c - a).normalize_or_zero();
                let middle = (a + b + c) / 3.0;
                meets(cloth, middle, -out, 0.006) && !meets(cloth, middle, out, 0.05)
            })
            .count();
        assert!(
            through * 150 < skin.faces.len(),
            "{who}: {through} of {} faces",
            skin.faces.len()
        );
    }
}

#[test]
fn a_length_ends_the_cloth_and_bares_the_skin() {
    let low = |mesh: &PolyMesh| mesh.positions.iter().fold(f32::MAX, |low, p| low.min(p.y));
    let build = |length: f32| {
        let mut record = person(1.0, ["tee", NONE, "jeans", NONE], |_| {});
        record.outfit.trousers.length = length;
        Avatar::build_with(&record, &small()).unwrap()
    };
    let (full, knee) = (build(1.0), build(0.5));
    let height = knee.meshes[0]
        .mesh
        .positions
        .iter()
        .fold(0.0f32, |high, p| high.max(p.y));
    assert!(low(cloth(&full).unwrap()) < 0.05 * height);
    let hem = low(cloth(&knee).unwrap()) / height;
    assert!(
        (0.2..0.36).contains(&hem),
        "the hem lies at {hem} of the height"
    );
    assert!(knee.meshes[0].mesh.faces.len() > full.meshes[0].mesh.faces.len());
}

#[test]
fn undressed_is_the_painted_vest_alone() {
    let record = &bodies()[0];
    let avatar = Avatar::build_with(
        record,
        &AvatarConfig {
            dressed: false,
            ..small()
        },
    )
    .unwrap();
    assert!(cloth(&avatar).is_none() && avatar.cloth.is_none());
}

/// Somebody at eight moments of a stride.
fn striding(avatar: &Avatar, speed: f32) -> Vec<Pose> {
    use crate::anim::driver::{Driver, Inputs};
    let mut driver = Driver::seeded(3);
    let inputs = Inputs {
        delta: 1.0 / 60.0,
        velocity: Vec3::Z * speed,
        ..Inputs::default()
    };
    let level = |at: Vec3| Some(Ground::level(at.with_y(0.0)));
    let mut step = || driver.drive(&avatar.rig, &inputs, level).unwrap().pose;
    for _ in 0..100 {
        step();
    }
    (0..64).map(|_| step()).step_by(8).collect()
}

#[test]
fn only_free_cloth_brings_joints_of_its_own() {
    let joints = |styles: [&str; 4]| {
        let avatar = Avatar::build_with(&person(1.0, styles, |_| {}), &small()).unwrap();
        let rest = Pose::rest(&avatar.rig);
        let mut draped = rest.clone();
        avatar.rig.drape(&mut draped);
        for (turn, still) in draped.rotations.iter().zip(&rest.rotations) {
            // A hundredth is a degree. Arms hold a cloak off a little.
            let most = if styles[1] == "cloak" { 0.08 } else { 0.01 };
            let off = (*turn - *still).length();
            assert!(off < most, "standing still, {styles:?} turns by {off}");
        }
        avatar.rig.len()
    };
    let plain = joints(["tee", "jacket", "jeans", "boots"]);
    assert_eq!(joints(["tee", "none", "longskirt", "boots"]), plain + 16);
    // A coat over a skirt hangs on the same panels.
    assert_eq!(joints(["tee", "coat", "longskirt", "boots"]), plain + 16);
    assert_eq!(joints(["tee", "cloak", "jeans", "boots"]), plain + 10);
}

#[test]
fn legs_stay_inside_a_skirt_in_motion() {
    // How far it is from `at` to the cloth along `way`.
    let far = |cloth: &[[Vec3; 3]], at: Vec3, way: Vec3| -> f32 {
        let hits = cloth.iter().filter_map(|[a, b, c]| {
            let (ab, ac) = (*b - *a, *c - *a);
            let p = way.cross(ac);
            let det = ab.dot(p);
            if det.abs() < 1e-14 {
                return None;
            }
            let s = at - *a;
            let (u, q) = (s.dot(p) / det, s.cross(ab));
            let (v, to) = (way.dot(q) / det, ac.dot(q) / det);
            (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && to > 0.0).then_some(to)
        });
        hits.fold(f32::MAX, f32::min)
    };
    let shapes: [fn(&mut AvatarRecord); 3] = [
        |_| {},
        |r| r.composites.body_fat = 0.5,
        |r| r.composites.body_fat = -0.3,
    ];
    for styles in [
        ["tank", "none", "longskirt", "boots"],
        ["dress", "none", "none", "sneakers"],
    ] {
        for shape in shapes {
            let avatar = Avatar::build_with(&person(1.0, styles, shape), &small()).unwrap();
            for speed in [1.4, 3.5] {
                let (mut out, mut all) = (0, 0);
                for pose in striding(&avatar, speed) {
                    let drawn = avatar.posed(&pose, 0.0);
                    let mesh = &drawn
                        .iter()
                        .find(|d| d.kind == MeshKind::Cloth)
                        .unwrap()
                        .mesh;
                    let shoe = |k: u32| {
                        let uv = mesh.uvs[k as usize];
                        uv.x < 0.5 && uv.y >= 0.75
                    };
                    let cloth: Vec<[Vec3; 3]> = mesh
                        .triangulated()
                        .into_iter()
                        .filter(|t| !shoe(t[0]))
                        .map(|t| t.map(|k| mesh.positions[k as usize]))
                        .collect();
                    let middle = pose.forward(&avatar.rig).positions[0];
                    for k in (0..mesh.positions.len())
                        .filter(|&k| shoe(k as u32))
                        .step_by(5)
                    {
                        let at = mesh.positions[k];
                        let way = (at - middle).with_y(0.0);
                        let (way, long) = (way.normalize(), way.length());
                        // Outside: no cloth further out, but some on the way in.
                        all += 1;
                        out += usize::from(
                            far(&cloth, at, way) == f32::MAX && far(&cloth, at, -way) < long,
                        );
                    }
                }
                assert!(
                    out * 100 <= all,
                    "{styles:?} at {speed}: {out} of {all} points of the shoes are outside"
                );
            }
        }
    }
}

#[test]
fn a_doll_is_dressed_as_a_grown_person_is() {
    // Against its height: the longest side of a triangle, and how far the
    // cloth reaches down and to the sides.
    let measures = |tall: f32, styles: [&str; 4]| -> [f32; 3] {
        let record = person(1.0, styles, |record| {
            let Archetype::Humanoid(own) = &mut record.archetype else {
                unreachable!()
            };
            own.height = tall;
        });
        let avatar = Avatar::build_with(&record, &small()).unwrap();
        let mesh = cloth(&avatar).unwrap();
        let side = mesh
            .faces
            .iter()
            .flat_map(|face| [(0, 1), (1, 2), (2, 0)].map(|(a, b)| (face[a], face[b])))
            .map(|(a, b)| mesh.positions[a as usize].distance(mesh.positions[b as usize]))
            .fold(0.0, f32::max);
        let low = mesh.positions.iter().fold(f32::MAX, |low, p| low.min(p.y));
        let wide = mesh.positions.iter().fold(0.0f32, |wide, p| wide.max(p.x));
        [side, low, wide].map(|own| own / tall)
    };
    for styles in [
        ["tunic", "cloak", "slims", "tallboots"],
        ["sweater", "coat", "longskirt", "boots"],
    ] {
        let grown = measures(1.75, styles);
        for tall in [0.1, 0.2, 0.45, 1.0, 1.19] {
            let own = measures(tall, styles);
            for (own, grown) in own.into_iter().zip(grown) {
                assert!(
                    (own - grown).abs() < 0.03,
                    "{styles:?} at {tall} m: {own} for {grown}"
                );
            }
        }
    }
}
