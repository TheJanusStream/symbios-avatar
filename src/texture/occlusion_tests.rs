//! The occlusion baked into the skin's ORM red (#501), on real builds.

use glam::Vec3;

use super::*;
use crate::plan::{Archetype, Limb, Zone};
use crate::rig::Role;
use crate::texture::bake::{bake_measured, occluders};
use crate::texture::skin::{Condition, paint_skin_with};
use crate::{Avatar, AvatarConfig, AvatarRecord, PolyMesh};

/// The default person, the body every skin audit of milestone #24 reads.
fn person() -> AvatarRecord {
    AvatarRecord::new("Skin", Archetype::default())
}

/// The attached parts of `avatar`, placed in body space as its build bakes
/// them.
fn placed(avatar: &Avatar) -> Vec<(PolyMesh, Zone, Vec<f32>)> {
    let parts = &avatar.parts;
    crate::avatar::attached_in_body(
        &avatar.rig,
        &parts.features,
        &parts.extremities,
        &parts.eyes,
        &parts.beast,
        &parts.wings,
    )
}

/// The median of `values`, or `None` if there are none.
fn median(mut values: Vec<f32>) -> Option<f32> {
    values.sort_by(f32::total_cmp);
    values.get(values.len() / 2).copied()
}

/// The vertices of `mesh` on an edge only one of its faces uses: a welded
/// hand's open weld ring, which [`crate::extremity::Hand`] leaves uncapped.
fn rim(mesh: &PolyMesh) -> Vec<u32> {
    let mut edges = std::collections::BTreeMap::<(u32, u32), usize>::new();
    for face in &mesh.faces {
        for (corner, &from) in face.iter().enumerate() {
            let to = face[(corner + 1) % face.len()];
            *edges.entry((from.min(to), from.max(to))).or_default() += 1;
        }
    }
    let mut rim: Vec<u32> = edges
        .into_iter()
        .filter(|&(_, faces)| faces == 1)
        .flat_map(|((from, to), _)| [from, to])
        .collect();
    rim.sort_unstable();
    rim.dedup();
    rim
}

#[test]
fn two_builds_of_one_record_paint_the_same_orm() {
    // **A texture that must rebuild identically from its record** (#501's
    // done-when): no seeds, no threads, no hashed order, and arithmetic and
    // square roots only.
    let record = person();
    let first = Avatar::build(&record).expect("a person builds");
    let second = Avatar::build(&record).expect("a person builds");
    assert_eq!(
        first.skin.roughness, second.skin.roughness,
        "ORM bytes differ"
    );
    assert_eq!(first.skin.albedo, second.skin.albedo, "albedo bytes differ");

    // **And the build paints with it**, or the two would agree with nothing
    // measured at all. The crease alone never takes the red under about 201
    // (#501's baseline: 201 at the minimum, 221 at the first percentile of
    // the covered texels); with the occlusion the first percentile reads 155
    // (#501). A covered texel is one the painter wrote, its alpha 255.
    let mut red: Vec<u8> = first
        .skin
        .roughness
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|orm| orm[3] == u8::MAX)
        .map(|orm| orm[0])
        .collect();
    red.sort_unstable();
    let low = red[red.len() / 100];
    println!("ORM red at the first percentile of the covered texels: {low}");
    assert!(
        low < 200,
        "the build's ORM red reads {low} at the first percentile: no occlusion"
    );
}

#[test]
fn a_hands_occlusion_is_the_same_whichever_side_is_drawn_first() {
    // **The palm and the back of a welded hand share their texels**
    // (`extremity::hand::planar_uvs`), and a texel two triangles tie for
    // keeps the lighter occlusion of the two (`bake::rasterize`). Taken from
    // whichever was drawn last, it read as dark lines along the knuckles,
    // where the palm's rows and the back's fall a texel apart (#501's
    // critic): baked with the hand's faces drawn in the opposite order, the
    // table moved at most of the hand's texels, by up to a sixth of the sky.
    let record = person();
    let avatar = Avatar::build(&record).expect("a person builds");
    let parts = &avatar.parts;
    let placed = placed(&avatar);
    let hand = placed
        .iter()
        .position(|(_, zone, _)| *zone == Zone::Extremity(Limb::ForeLeft))
        .expect("a person has a left hand");
    let mut turned = placed.clone();
    turned[hand].0.faces.reverse();
    let atlas = AvatarConfig::default().atlas;
    let bake = |placed: &[(PolyMesh, Zone, Vec<f32>)]| {
        let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
            .iter()
            .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
            .collect();
        bake_measured(&parts.body, &parts.unwrap, &borrowed, &[], atlas)
    };
    let (geometry, _, drawn) = bake(&placed);
    let (_, _, reversed) = bake(&turned);
    // The hand's own texels: those inside one of its triangles in the atlas.
    let scale = atlas as f32;
    let mut texels = std::collections::BTreeSet::new();
    let mesh = &placed[hand].0;
    for face in &mesh.faces {
        for corner in 1..face.len().saturating_sub(1) {
            let [a, b, c] = [face[0], face[corner], face[corner + 1]]
                .map(|vertex| mesh.uvs[vertex as usize] * scale);
            let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
            for y in lo.y.floor() as u32..hi.y.ceil() as u32 {
                for x in lo.x.floor() as u32..hi.x.ceil() as u32 {
                    let p = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let side = |u: glam::Vec2, v: glam::Vec2| (v - u).perp_dot(p - u);
                    let sides = [side(a, b), side(b, c), side(c, a)];
                    if sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0) {
                        texels.insert((y * atlas + x) as usize);
                    }
                }
            }
        }
    }
    assert!(texels.len() > 1000, "only {} hand texels", texels.len());
    let worst = texels
        .iter()
        .filter(|&&at| geometry.texels[at].is_some())
        .map(|&at| drawn.byte(at).abs_diff(reversed.byte(at)))
        .max()
        .unwrap_or(0);
    println!("{} hand texels, at most {worst} apart", texels.len());
    // A byte's rounding: the disks' areas sum the faces round each vertex in
    // the order they are drawn.
    assert!(
        worst <= 1,
        "the hand's occlusion moved by {worst} with the draw order"
    );
}

#[test]
fn the_wrist_ring_is_not_shaded_by_the_stub_the_weld_cuts() {
    // **The skin a welded hand replaces casts nothing** (`bake::occluders`):
    // the body still carries the wrist's stub where the hand is baked, and
    // the hand's open weld ring sits inside it. Cast, the stub and the arm's
    // rim six millimetres off held the ring at 0.18 to 0.31 of the sky
    // (#501's builder); the ring is open skin round a wrist.
    let record = person();
    let avatar = Avatar::build(&record).expect("a person builds");
    let measured = last_measured().expect("the build measures its occlusion");
    let parts = placed(&avatar);
    let at = parts
        .iter()
        .position(|(_, zone, _)| *zone == Zone::Extremity(Limb::ForeLeft))
        .expect("a person has a left hand");
    let start: usize = measured.counts[..=at].iter().sum();
    let ring = rim(&parts[at].0);
    assert!(ring.len() >= 8, "a weld ring of {} vertices", ring.len());
    let open: Vec<f32> = ring
        .iter()
        .map(|&vertex| measured.open[start + vertex as usize])
        .collect();
    let lowest = open.iter().copied().fold(1.0f32, f32::min);
    let middle = median(open).expect("a ring");
    println!(
        "the left wrist's ring of {} vertices: {middle:.3} of the sky at the median, \
         {lowest:.3} at the least",
        ring.len()
    );
    assert!(
        middle > 0.95,
        "the wrist ring reads {middle:.3} at the median"
    );
    assert!(
        lowest > 0.8,
        "the wrist ring reads {lowest:.3} at the least"
    );
}

#[test]
fn the_folds_are_darker_than_open_skin() {
    // **Where #64 found no occlusion at all**: the body is a smooth blend of
    // swept capsules, so the crease measure finds no cavity in the armpit,
    // under the chin and the jaw or between the fingers. Each place is found
    // from the rig's joints and read as the median of the disks round it,
    // against open skin found the same way: the front of the chest and the
    // back of the hand.
    //
    // Measured at #501, the share of the sky with the two passes averaged:
    // armpit 0.732, under the chin 0.851, under the jaw 0.804, between the
    // fingers 0.751, against 1.000 on the chest and the back of the hand. The
    // first pass alone read 0.704, 0.844, 0.786 and 0.693, the second 0.760,
    // 0.858, 0.822 and 0.809.
    let record = person();
    let avatar = Avatar::build(&record).expect("a person builds");
    let measured = last_measured().expect("the build measures its occlusion");
    let rig = &avatar.rig;
    let parts = placed(&avatar);
    assert_eq!(measured.counts.len(), parts.len() + 1);
    let body = 0..measured.counts[0];
    // The left hand's disks: its part's run.
    let hand = {
        let at = parts
            .iter()
            .position(|(_, zone, _)| *zone == Zone::Extremity(Limb::ForeLeft))
            .expect("a person has a left hand");
        let start: usize = measured.counts[..=at].iter().sum();
        start..start + measured.counts[at + 1]
    };
    // The median open share of the disks in `range` within `radius` of
    // `centre` whose normal passes `facing`.
    let around = |range: std::ops::Range<usize>,
                  centre: Vec3,
                  radius: f32,
                  facing: &dyn Fn(Vec3) -> bool| {
        median(
            range
                .filter(|&disk| {
                    measured.positions[disk].distance(centre) <= radius
                        && facing(measured.normals[disk])
                })
                .map(|disk| measured.open[disk])
                .collect(),
        )
    };
    let any = |_: Vec3| true;

    // The left shoulder: the first joint of the left arm, hung on the chest.
    let shoulder = (0..rig.joints.len())
        .find(|&joint| {
            rig.joints[joint].zone == Zone::UpperLimb(Limb::ForeLeft)
                && rig.joints[joint]
                    .parent
                    .is_some_and(|parent| rig.joints[parent].zone == Zone::Chest)
        })
        .expect("a person has a left shoulder");
    let shoulder = &rig.joints[shoulder];
    // The armpit: under the shoulder joint by a little more than the arm's
    // own radius, where the arm's underside meets the side of the chest.
    let armpit = around(
        body.clone(),
        shoulder.position - Vec3::Y * shoulder.radius * 1.3,
        0.03,
        &any,
    )
    .expect("skin in the armpit");

    // The front of the chest at the armpit's height, the open skin the armpit
    // is read against.
    let chest = body
        .clone()
        .filter(|&disk| {
            let p = measured.positions[disk];
            p.x.abs() < 0.03 && (p.y - shoulder.position.y + shoulder.radius).abs() < 0.03
        })
        .max_by(|&a, &b| measured.positions[a].z.total_cmp(&measured.positions[b].z))
        .expect("a front to the chest");
    let chest = around(body.clone(), measured.positions[chest], 0.03, &any).expect("chest skin");

    // The chin: the head's foremost joint, the jaw's tip. Under it, the skin
    // facing down behind the tip; under the jaw, the same off to one side.
    let chin = rig
        .in_zone(Zone::Head)
        .into_iter()
        .max_by(|&a, &b| {
            rig.joints[a]
                .position
                .z
                .total_cmp(&rig.joints[b].position.z)
        })
        .map(|joint| rig.joints[joint].position)
        .expect("a head");
    let down = |normal: Vec3| normal.y < -0.5;
    let under_chin = around(
        body.clone(),
        chin + Vec3::new(0.0, -0.02, -0.04),
        0.03,
        &down,
    )
    .expect("skin under the chin");
    let under_jaw = around(
        body.clone(),
        chin + Vec3::new(0.045, -0.01, -0.06),
        0.03,
        &down,
    )
    .expect("skin under the jaw");

    // The left hand's fingers: the digits hung on the hand's own joint, less
    // the thumb, the one nearest it.
    let wrist = (0..rig.joints.len())
        .find(|&joint| {
            rig.joints[joint].zone == Zone::Extremity(Limb::ForeLeft)
                && rig.joints[joint].role != Role::Digit
        })
        .expect("a person has a left hand joint");
    let at = rig.joints[wrist].position;
    let mut roots: Vec<usize> = (0..rig.joints.len())
        .filter(|&joint| {
            rig.joints[joint].parent == Some(wrist) && rig.joints[joint].role == Role::Digit
        })
        .collect();
    roots.sort_by(|&a, &b| {
        rig.joints[a]
            .position
            .distance(at)
            .total_cmp(&rig.joints[b].position.distance(at))
    });
    let fingers = &mut roots[1..];
    assert_eq!(fingers.len(), 4, "four fingers and a thumb");
    fingers.sort_by(|&a, &b| {
        rig.joints[a]
            .position
            .z
            .total_cmp(&rig.joints[b].position.z)
    });
    // Between the middle two fingers, at the middle of their first bones.
    let first_bone = |root: usize| {
        let next = (0..rig.joints.len())
            .find(|&joint| rig.joints[joint].parent == Some(root))
            .expect("a finger has a second joint");
        (rig.joints[root].position + rig.joints[next].position) * 0.5
    };
    let between = (first_bone(fingers[1]) + first_bone(fingers[2])) * 0.5;
    let mut nearest: Vec<usize> = hand.clone().collect();
    nearest.sort_by(|&a, &b| {
        measured.positions[a]
            .distance(between)
            .total_cmp(&measured.positions[b].distance(between))
    });
    let between_fingers = median(
        nearest[..6]
            .iter()
            .map(|&disk| measured.open[disk])
            .collect(),
    )
    .expect("skin between the fingers");
    // The back of the hand: over the knuckles' middle, the side that faces
    // away from the body.
    let knuckles = fingers
        .iter()
        .fold(Vec3::ZERO, |sum, &root| sum + rig.joints[root].position)
        / 4.0;
    let along = (knuckles - at).normalize();
    let across = (rig.joints[fingers[3]].position - rig.joints[fingers[0]].position).normalize();
    let mut back = along.cross(across).normalize();
    if back.x * at.x < 0.0 {
        back = -back;
    }
    let back_of_hand = around(
        hand.clone(),
        (at + knuckles) * 0.5,
        0.02,
        &|normal: Vec3| normal.dot(back) > 0.6,
    )
    .expect("skin on the back of the hand");

    println!(
        "open share at the median: armpit {armpit:.3}, chest {chest:.3}, under the chin \
         {under_chin:.3}, under the jaw {under_jaw:.3}; between the fingers \
         {between_fingers:.3}, back of the hand {back_of_hand:.3}"
    );
    assert!(
        armpit < chest - 0.1,
        "armpit {armpit:.3} against chest {chest:.3}"
    );
    assert!(
        under_chin < chest - 0.1,
        "under the chin {under_chin:.3} against chest {chest:.3}"
    );
    assert!(
        under_jaw < chest - 0.1,
        "under the jaw {under_jaw:.3} against chest {chest:.3}"
    );
    assert!(
        between_fingers < back_of_hand - 0.1,
        "between the fingers {between_fingers:.3} against the back of the hand {back_of_hand:.3}"
    );
}

#[test]
fn the_table_only_darkens_orm_red() {
    // **Albedo, roughness and the normal map are the same bytes with the
    // table or without it** (#501): it multiplies the ORM's red and nothing
    // else, and only ever darkens it.
    let record = person();
    let avatar = Avatar::build(&record).expect("a person builds");
    let parts = &avatar.parts;
    let body = &parts.body;
    let placed = placed(&avatar);
    let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
        .collect();
    let atlas = AvatarConfig::default().atlas;
    let (geometry, footprints, occlusion) =
        bake_measured(body, &parts.unwrap, &borrowed, &[], atlas);
    let size = atlas as usize * atlas as usize;
    println!("the occlusion table holds {} bytes", occlusion.heap());
    assert_eq!(occlusion.heap(), size, "one byte a texel");
    let paint = |occlusion: Option<&Occlusion>| {
        paint_skin_with(
            &geometry,
            Some(&footprints),
            occlusion,
            &avatar.rig,
            &record.skin,
            &Condition::of(&record.composites),
            None,
        )
    };
    let (with, without) = (paint(Some(&occlusion)), paint(None));
    assert_eq!(with.albedo, without.albedo, "the albedo moved");
    assert_eq!(with.normal, without.normal, "the normal map moved");
    let (mut darker, mut covered) = (0usize, 0usize);
    for (texel, (lit, bare)) in with
        .roughness
        .as_chunks::<4>()
        .0
        .iter()
        .zip(without.roughness.as_chunks::<4>().0)
        .enumerate()
    {
        assert_eq!(
            lit[1..],
            bare[1..],
            "texel {texel}: roughness, metallic or alpha moved"
        );
        assert!(
            lit[0] <= bare[0],
            "texel {texel}: ORM red rose from {} to {}",
            bare[0],
            lit[0]
        );
        darker += usize::from(lit[0] < bare[0]);
        covered += usize::from(geometry.texels[texel].is_some());
    }
    println!("{darker} of {covered} covered texels darker");
    assert!(
        darker * 10 > covered,
        "only {darker} of {covered} texels darkened"
    );
}

#[test]
fn the_hierarchy_agrees_with_the_disks_one_by_one() {
    // **The clusters stand in for their disks closely enough** that the
    // shortcut shows nowhere: on the default person, both passes and their
    // average read with every disk one by one, against the octree's clusters
    // at [`OPEN`].
    let record = person();
    let avatar = Avatar::build(&record).expect("a person builds");
    let parts = &avatar.parts;
    let body = &parts.body;
    let placed = placed(&avatar);
    let borrowed: Vec<(&PolyMesh, Zone, &[f32])> = placed
        .iter()
        .map(|(mesh, zone, mouth)| (mesh, *zone, mouth.as_slice()))
        .collect();
    let normals = body.vertex_normals();
    let part_normals: Vec<Vec<Vec3>> = placed
        .iter()
        .map(|(mesh, _, _)| mesh.shading_normals())
        .collect();
    let surfaces = occluders(body, &normals, &parts.unwrap, &borrowed, &part_normals);
    let disks = Disks::of(&surfaces);
    let tree = Tree::of(&disks);
    let two = |opening: f32| {
        let start = std::time::Instant::now();
        let open = tree.open(&disks, opening);
        (open, start.elapsed())
    };
    let (exact, slow) = two(f32::INFINITY);
    let (clustered, fast) = two(OPEN);
    let mut gaps: Vec<f32> = exact
        .iter()
        .zip(&clustered)
        .map(|(a, b)| (a - b).abs())
        .collect();
    gaps.sort_by(f32::total_cmp);
    let count = gaps.len();
    println!(
        "{count} disks, {} nodes: clustered {fast:?}, one by one {slow:?}; apart {:.4} at the \
         median, {:.4} at the 99th percentile, {:.4} at most",
        tree.nodes.len(),
        gaps[count / 2],
        gaps[count * 99 / 100],
        gaps[count - 1]
    );
    // Measured at #501: 0.0116 at the 99th percentile and 0.0176 at most,
    // about three and four and a half steps of a byte. The bounds are about
    // four and eight.
    assert!(
        gaps[count * 99 / 100] < 0.016,
        "the clusters drift at the 99th percentile"
    );
    assert!(gaps[count - 1] < 0.032, "the clusters drift at worst");
}

#[test]
fn a_roof_shades_within_the_reach_and_not_beyond_it() {
    // A floor facing up under a roof facing down: shaded where the roof is
    // near, and not at all once the roof is past [`REACH`], where every
    // disk's shadow has faded to nothing. A roof turned the other way, facing
    // up, casts nothing: of a closed surface's two sides only the one facing
    // the receiver is counted.
    //
    // **The two passes averaged** (see `Tree::open`): the floor shades the
    // roof as much as the roof shades the floor, so the second pass alone,
    // which weights the roof by its own open share, left the floor 0.725 of
    // the sky under a roof 4 cm up, the chapter's caveat about its correction
    // for double shadowing at its plainest. Averaged with the first, measured
    // at #501: 0.580. The bound holds the average: the second pass alone fails
    // it.
    const SIDE: usize = 21;
    let grid = |height: f32| {
        let positions: Vec<Vec3> = (0..SIDE * SIDE)
            .map(|at| {
                Vec3::new(
                    (at % SIDE) as f32 * 0.01 - 0.1,
                    height,
                    (at / SIDE) as f32 * 0.01 - 0.1,
                )
            })
            .collect();
        let faces: Vec<Vec<u32>> = (0..SIDE - 1)
            .flat_map(|row| {
                (0..SIDE - 1).map(move |column| {
                    let at = (row * SIDE + column) as u32;
                    let side = SIDE as u32;
                    vec![at, at + side, at + side + 1, at + 1]
                })
            })
            .collect();
        (positions, faces)
    };
    let up = vec![Vec3::Y; SIDE * SIDE];
    let down = vec![-Vec3::Y; SIDE * SIDE];
    let middle = SIDE / 2 * SIDE + SIDE / 2;
    let open_under = |height: f32, roof_normals: &[Vec3]| {
        let (floor, floor_faces) = grid(0.0);
        let (roof, roof_faces) = grid(height);
        let surfaces = [
            Surface {
                positions: &floor,
                normals: &up,
                faces: floor_faces.iter().map(Vec::as_slice).collect(),
                silent: Vec::new(),
            },
            Surface {
                positions: &roof,
                normals: roof_normals,
                faces: roof_faces.iter().map(Vec::as_slice).collect(),
                silent: Vec::new(),
            },
        ];
        let disks = Disks::of(&surfaces);
        let tree = Tree::of(&disks);
        tree.open(&disks, OPEN)[middle]
    };
    let (near, far) = (open_under(0.04, &down), open_under(REACH + 0.01, &down));
    let turned = open_under(0.04, &up);
    println!("under a roof 4 cm up {near:.3}, past the reach {far:.3}, turned away {turned:.3}");
    assert!(near < 0.65, "a roof 4 cm up leaves {near:.3} of the sky");
    assert_eq!(far, 1.0, "a roof past the reach still shades");
    assert_eq!(turned, 1.0, "a roof turned away shades");
}

#[test]
fn the_sky_darkens_only_skin_facing_down_and_below_the_waist() {
    // The owner's condition: weak, and easy to turn off. Open skin facing
    // sideways or up above the waist keeps all of its ambient light.
    let sky = Sky {
        feet: 0.0,
        stature: 2.0,
    };
    assert_eq!(sky.at(Vec3::new(0.0, 1.5, 0.0), Vec3::Y), 1.0);
    assert_eq!(sky.at(Vec3::new(0.0, 1.5, 0.0), Vec3::X), 1.0);
    assert_eq!(sky.at(Vec3::new(0.0, 1.0, 0.0), Vec3::Z), 1.0);
    let chin = sky.at(Vec3::new(0.0, 1.5, 0.0), -Vec3::Y);
    let sole = sky.at(Vec3::ZERO, -Vec3::Y);
    assert!((chin - (1.0 - SKY_FACING)).abs() < 1e-6);
    assert!((sole - (1.0 - SKY_FACING) * (1.0 - SKY_HEIGHT)).abs() < 1e-6);
}
