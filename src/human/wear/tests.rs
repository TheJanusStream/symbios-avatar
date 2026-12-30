//! What must hold of a dressed person, whoever they are.

use glam::Vec3;

use super::Wardrobe;
use crate::anim::{Ground, Pose};
use crate::avatar::{Avatar, AvatarConfig, MeshKind};
use crate::dress::{HANDS, HEADS, NECKS, NONE, OVERS, SHOES, TOPS, TROUSERS};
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

/// The same person with something on their hands and round their neck.
fn also(mut record: AvatarRecord, hands: &str, neck: &str) -> AvatarRecord {
    record.outfit.hands.style = hands.to_owned();
    record.outfit.neck.style = neck.to_owned();
    record.sanitize();
    record
}

/// The same, with something on the head.
fn hatted(mut record: AvatarRecord, head: &str) -> AvatarRecord {
    record.outfit.head.style = head.to_owned();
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
        // More for the legs, the feet, the hands and the neck.
        also(
            person(1.0, ["top", NONE, "wide", "heels"], |r| mass(r, 1.5, 0.4)),
            "gloves",
            "scarf",
        ),
        also(
            person(-1.0, ["tee", NONE, "dungarees", "loafers"], |r| {
                mass(r, 2.0, 0.4)
            }),
            "mittens",
            "bow",
        ),
        also(
            person(1.0, ["tee", "jacket", "pleated", "loafers"], |r| {
                mass(r, -2.0, 0.08)
            }),
            "gloves",
            "tie",
        ),
        also(
            person(-1.0, ["sweater", "overcoat", "kilt", "cowboy"], |_| {}),
            "mittens",
            "scarf",
        ),
        also(
            person(-1.0, ["tunic", "breastplate", "slims", "greaves"], |r| {
                limbs(r, [2.0, 0.0, -2.0, 2.5])
            }),
            "gauntlets",
            NONE,
        ),
        // Everyday, the second rack.
        person(1.0, ["turtleneck", "biker", "slims", "boots"], |r| {
            mass(r, 2.0, 0.45)
        }),
        person(-1.0, ["polo", "denim", "jeans", "sneakers"], |r| {
            mass(r, 2.2, 0.4)
        }),
        person(1.0, ["blouse", "trench", "skirt", "boots"], |_| {}),
        person(-1.0, ["turtleneck", "blazer", "slims", "boots"], |r| {
            mass(r, -2.0, 0.08)
        }),
        person(1.0, ["tee", "parka", "longskirt", "tallboots"], |_| {}),
        person(-1.0, ["blouse", "cardigan", "jeans", "sneakers"], |r| {
            limbs(r, [2.0, -1.0, 2.0, 1.0])
        }),
        person(0.0, ["polo", "puffer", "cargo", "sneakers"], |_| {}),
        // Of other times and places.
        person(1.0, ["tee", "kimono", "slims", "sandals"], |r| {
            mass(r, 1.5, 0.5)
        }),
        person(1.0, ["gown", NONE, NONE, "boots"], |r| mass(r, 1.0, 0.4)),
        person(-1.0, ["pirate", "poncho", "cargo", "boots"], |_| {}),
        person(-1.0, ["tunic", "mail", "slims", "tallboots"], |r| {
            mass(r, 2.0, 0.3)
        }),
        person(-1.0, ["pirate", "tailcoat", "jeans", "tallboots"], |r| {
            mass(r, -2.0, 0.08)
        }),
        person(1.0, ["sundress", "corset", NONE, "sandals"], |_| {}),
        person(-1.0, ["tee", "gi", "cargo", "sneakers"], |r| {
            limbs(r, [2.0, -1.0, 1.0, 1.0])
        }),
        person(1.0, ["top", "sari", "slims", "sandals"], |r| {
            mass(r, 1.0, 0.6)
        }),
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
        .chain(&HANDS)
        .chain(&NECKS)
        .chain(&HEADS)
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
        .chain(&HANDS)
        .chain(&NECKS)
        .chain(&HEADS)
        .filter(|s| **s != NONE)
    {
        let record = match *style {
            s if TOPS.contains(&s) => person(1.0, [s, NONE, NONE, NONE], |_| {}),
            s if OVERS.contains(&s) => person(1.0, [NONE, s, NONE, NONE], |_| {}),
            s if TROUSERS.contains(&s) => person(1.0, [NONE, NONE, s, NONE], |_| {}),
            s if SHOES.contains(&s) => person(1.0, [NONE, NONE, NONE, s], |_| {}),
            s if HANDS.contains(&s) => also(person(1.0, [NONE; 4], |_| {}), s, NONE),
            s if HEADS.contains(&s) => hatted(person(1.0, [NONE; 4], |_| {}), s),
            // A tie and a bow are worn with a tee, or not at all.
            s => also(person(1.0, ["tee", NONE, NONE, NONE], |_| {}), NONE, s),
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

/// Its net stands out from the hips: whoever sits has it lying on the lap, and
/// what is worn over it ends above it.
#[test]
fn no_leg_moves_a_tutu() {
    let alone = person(1.0, ["none", "none", "tutu", "none"], |_| {});
    let avatar = Avatar::build_with(&alone, &small()).unwrap();
    assert!(avatar.rig.drapes.is_empty(), "nothing of it swings");
    let net = cloth(&avatar).unwrap();
    for own in net.skin.iter().flatten().filter(|own| own.weight > 0.0) {
        assert!(
            !super::free::of_a_leg(own.joint),
            "joint {} holds {}",
            own.joint,
            own.weight
        );
    }
    let low = |over: &str| {
        let own = person(1.0, ["tank", over, "tutu", "none"], |_| {});
        let avatar = Avatar::build_with(&own, &small()).unwrap();
        let of = cloth(&avatar).unwrap().positions.iter();
        of.fold(f32::MAX, |low, at| low.min(at.y))
    };
    let bare = low("none");
    for over in ["coat", "raincoat", "cloak"] {
        assert!(low(over) > bare - 0.01, "{over} hangs through it");
    }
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
fn a_skirt_stays_under_a_cloak_in_motion() {
    // The back of the cloth at each place across and up, one for a cloak and
    // one for what is under it.
    let backs = |mesh: &PolyMesh, kept: &[usize]| {
        let mut cells: std::collections::BTreeMap<(i32, i32), f32> = Default::default();
        for &k in kept {
            let at = mesh.positions[k] / 0.04;
            let cell = (at.x.round() as i32, at.y.round() as i32);
            let back = cells.entry(cell).or_insert(f32::MAX);
            *back = back.min(mesh.positions[k].z);
        }
        cells
    };
    for styles in [
        ["tee", "cloak", "longskirt", "boots"],
        ["dress", "cloak", "none", "sandals"],
        ["tee", "cloak", "pleated", "sneakers"],
    ] {
        let avatar = Avatar::build_with(&person(-1.0, styles, |_| {}), &small()).unwrap();
        let [skirt, cloak] = &avatar.rig.drapes[..] else {
            panic!("a skirt and a cloak");
        };
        // What hangs on the panels of either.
        let hung = |drape: &crate::rig::Drape, mesh: &PolyMesh| -> Vec<usize> {
            let own = |joint: u16| {
                let joints = drape.panels.iter().flat_map(|panel| panel.joints);
                joints.into_iter().any(|one| one == usize::from(joint))
            };
            let held = |skin: &crate::mesh::VertexSkin| -> f32 {
                skin.iter()
                    .filter(|on| own(on.joint))
                    .map(|on| on.weight)
                    .sum()
            };
            (0..mesh.positions.len())
                .filter(|&k| held(&mesh.skin[k]) > 0.9)
                .collect()
        };
        let drawn = cloth(&avatar).unwrap();
        let [skirt, cloak] = [skirt, cloak].map(|drape| hung(drape, drawn));
        for speed in [1.4, 3.5] {
            let (mut out, mut all) = (0, 0);
            for pose in striding(&avatar, speed) {
                let posed = avatar.posed(&pose, 0.0);
                let mesh = &posed
                    .iter()
                    .find(|d| d.kind == MeshKind::Cloth)
                    .unwrap()
                    .mesh;
                let over = backs(mesh, &cloak);
                for (cell, back) in backs(mesh, &skirt) {
                    if let Some(cloak) = over.get(&cell) {
                        all += 1;
                        out += usize::from(back < cloak - 0.01);
                    }
                }
            }
            assert!(
                all > 100 && out * 50 <= all,
                "{styles:?} at {speed}: {out} of {all} places of the skirt are outside"
            );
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

/// How many triangles of cloth somebody wears.
fn worn(record: &AvatarRecord) -> usize {
    let avatar = Avatar::build_with(record, &small()).unwrap();
    cloth(&avatar).map_or(0, |mesh| mesh.faces.len())
}

#[test]
fn a_tie_is_worn_only_where_its_collar_closes() {
    for (top, over, seen) in [
        ("tee", NONE, true),
        ("tee", "waistcoat", true),
        ("tee", "jacket", true),
        ("sweater", NONE, false),
        ("tank", NONE, false),
        ("dress", NONE, false),
        ("tee", "hoodie", false),
        ("tee", "suit", false),
    ] {
        for neck in ["tie", "bow"] {
            let bare = person(0.0, [top, over, "jeans", "boots"], |_| {});
            let more = worn(&also(bare.clone(), NONE, neck)) > worn(&bare);
            assert_eq!(more, seen, "{neck} with {top} and {over}");
        }
    }
    // A scarf goes with everything.
    for (top, over) in [("sweater", NONE), ("dress", "coat"), (NONE, "robe")] {
        let bare = person(0.0, [top, over, "jeans", "boots"], |_| {});
        assert_ne!(worn(&also(bare.clone(), NONE, "scarf")), worn(&bare));
    }
}

/// Every finger of a glove moves with the finger in it, and not with the next.
#[test]
fn a_glove_follows_the_fingers() {
    for hands in ["gloves", "gauntlets"] {
        let avatar =
            Avatar::build_with(&also(person(0.0, [NONE; 4], |_| {}), hands, NONE), &small())
                .unwrap();
        let mesh = cloth(&avatar).unwrap();
        for finger in 0..5 {
            // The last joint but one of each finger of the left hand.
            let tip = 37 + 4 * finger + 2;
            let own = |skin: &crate::mesh::VertexSkin| -> f32 {
                let on = |joint: u16| (tip..=tip + 1).contains(&usize::from(joint));
                let held = skin.iter().filter(|by| on(by.joint));
                held.map(|by| by.weight).sum()
            };
            let firm = mesh.skin.iter().filter(|skin| own(skin) > 0.85).count();
            assert!(
                firm >= 4,
                "{hands}: {firm} points hold on to finger {finger}"
            );
        }
    }
}

/// The paint of somebody without gloves or a scarf is what it always was, and
/// a strip below it holds theirs.
#[test]
fn hands_and_neck_are_painted_below_the_rest() {
    let plain = person(0.0, ["tee", "jacket", "jeans", "boots"], |_| {});
    let size = |record: &AvatarRecord| {
        let config = AvatarConfig {
            atlas: 1024,
            ..AvatarConfig::default()
        };
        let cloth = Avatar::build_with(record, &config).unwrap().cloth.unwrap();
        (cloth.width, cloth.height)
    };
    let (wide, high) = size(&plain);
    assert_eq!(wide, 2 * high);
    assert_eq!(size(&also(plain, "gloves", "scarf")), (wide, high * 5 / 4));
}

/// A heel lifts the ankle, and the toes stay on the ground.
#[test]
fn heels_raise_the_ankle_and_leave_the_toes() {
    let foot = |shoes: &str| {
        let record = person(0.0, ["tee", NONE, "jeans", shoes], |_| {});
        let avatar = Avatar::build_with(&record, &small()).unwrap();
        let low = cloth(&avatar)
            .unwrap()
            .positions
            .iter()
            .fold(f32::MAX, |low, at| low.min(at.y));
        let [ankle, ball] = [9, 21].map(|k| avatar.rig.joints[k].position.y - low);
        ankle - ball
    };
    let (flat, heels, cowboy) = (foot("loafers"), foot("heels"), foot("cowboy"));
    assert!(heels > flat + 0.025, "{heels} against {flat}");
    assert!((flat + 0.008..heels).contains(&cowboy), "{cowboy}");
}

/// How far over and under both thighs the cloth is on somebody posed by a clip, at
/// `share` of the way from the hip to the knee: the furthest of either.
#[cfg(feature = "builtin-clips")]
fn over_and_under(styles: [&str; 4], clip: &str, share: f32) -> [f32; 2] {
    let library = crate::anim::ClipLibrary::builtin().unwrap();
    let avatar = Avatar::build_with(&person(1.0, styles, |_| {}), &small()).unwrap();
    let mut pose = library.get(clip).unwrap().pose(&avatar.rig, 1.0);
    avatar.rig.drape(&mut pose);
    let at = pose.forward(&avatar.rig).positions;
    let drawn = avatar.posed(&pose, 0.0);
    let cloth = drawn.iter().find(|d| d.kind == MeshKind::Cloth).unwrap();
    [Vec3::Y, Vec3::NEG_Y].map(|way| {
        avatar.rig.drapes[0]
            .legs
            .map(|[hip, knee, ..]| {
                let thigh = at[hip].lerp(at[knee], share);
                (0..60)
                    .map(|k| 0.60 - 0.01 * k as f32)
                    .find(|&far| meets(&cloth.mesh, thigh + way * far, -way, 0.0101))
                    .unwrap_or(f32::MAX)
            })
            .into_iter()
            .fold(0.0, f32::max)
    })
}

/// Whoever sits has the front of what hangs free in the lap, and sits on its back;
/// on whoever lies down it lies on the legs.
#[cfg(feature = "builtin-clips")]
#[test]
fn a_skirt_lies_in_the_lap_and_on_the_legs() {
    for styles in [
        ["tank", NONE, "skirt", "boots"],
        ["tank", NONE, "longskirt", "boots"],
        ["tank", NONE, "pleated", "sneakers"],
        ["tank", NONE, "kilt", "boots"],
        ["dress", NONE, NONE, "sneakers"],
        ["sundress", NONE, NONE, "sandals"],
        ["gown", NONE, NONE, "heels"],
    ] {
        let [over, under] = over_and_under(styles, "Sitting_Idle", 0.5);
        assert!(over < 0.16, "{styles:?} stands {over} m over the lap");
        assert!(under < 0.26, "{styles:?}: {under} m to what is sat on");
        let [over, _] = over_and_under(styles, "Sleeping", 0.8);
        assert!(over < 0.16, "{styles:?} stands {over} m over who lies");
    }
}
