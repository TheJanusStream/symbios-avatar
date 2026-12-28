//! A person's atlas.
//!
//! A UV defect is invisible until something is painted on the body, and then it
//! is catastrophic and hard to trace: a texel two parts share puts one part's
//! texture on another. It is cheap to check here and expensive to find later. An
//! animal's is looked after where it is laid out (`animal::skin`, `animal::bird`).

use symbios_avatar::{Avatar, AvatarConfig, AvatarRecord, Limb, MeshKind, PolyMesh, Rig, Zone};

/// Area a face covers on the body.
fn world_area(mesh: &PolyMesh, face_index: usize) -> f32 {
    let face = &mesh.faces[face_index];
    if face.len() < 3 {
        return 0.0;
    }
    let anchor = mesh.positions[face[0] as usize];
    (1..face.len() - 1)
        .map(|corner| {
            let a = mesh.positions[face[corner] as usize] - anchor;
            let b = mesh.positions[face[corner + 1] as usize] - anchor;
            a.cross(b).length() * 0.5
        })
        .sum()
}

/// The skin a bare person is drawn with, its atlas coordinates with it: a
/// person's are the figure's own, and are never unwrapped.
fn person_skin() -> (Rig, PolyMesh) {
    let config = AvatarConfig {
        atlas: 32,
        dressed: false,
        ..AvatarConfig::default()
    };
    let avatar = Avatar::build_with(&AvatarRecord::default(), &config).expect("a person builds");
    let skin = avatar.meshes.into_iter().find(|m| m.kind == MeshKind::Skin);
    (avatar.rig, skin.expect("a skin").mesh)
}

/// A triangle's corners in the atlas.
fn laid(skin: &PolyMesh, face: &[u32]) -> [symbios_avatar::Vec2; 3] {
    [0, 1, 2].map(|at| skin.uvs[face[at] as usize])
}

#[test]
fn a_person_s_face_and_hands_are_given_the_most_texels() {
    let (rig, skin) = person_skin();
    let density = |zone: Zone| {
        let (mut texels, mut area) = (0.0, 0.0);
        for (index, face) in skin.faces.iter().enumerate() {
            let held = skin.skin[face[0] as usize]
                .iter()
                .max_by(|a, b| a.weight.total_cmp(&b.weight))
                .expect("held skin");
            if rig.joints[usize::from(held.joint)].zone == zone {
                let [a, b, c] = laid(&skin, face);
                texels += (b - a).perp_dot(c - a).abs() * 0.5;
                area += world_area(&skin, index);
            }
        }
        (texels / area).sqrt()
    };
    let trunk = density(Zone::Abdomen);
    let head = density(Zone::Head);
    let hand = density(Zone::Extremity(Limb::ForeLeft));
    println!("atlas a metre: trunk {trunk:.3}, head {head:.3}, hand {hand:.3}");
    assert!(head > trunk * 1.5, "the face needs detail");
    assert!(hand > trunk, "so do hands");
}

/// The texels of an atlas `size` texels square that two of `triangles` cover,
/// and the atlas area, in texels, of those laid the other way round from
/// most of them.
fn laid_twice(triangles: &[[symbios_avatar::Vec2; 3]], size: f32) -> (usize, f32) {
    use symbios_avatar::Vec2;
    let signed = |a: Vec2, b: Vec2, c: Vec2| 0.5 * (b - a).perp_dot(c - a);
    let way: f32 = triangles.iter().map(|t| signed(t[0], t[1], t[2])).sum();
    let flipped: f32 = triangles
        .iter()
        .map(|t| signed(t[0] * size, t[1] * size, t[2] * size))
        .filter(|area| area * way < 0.0)
        .map(f32::abs)
        .sum();
    let low = triangles
        .iter()
        .flatten()
        .fold(Vec2::splat(f32::MAX), |low, at| low.min(*at * size))
        .floor();
    let high = triangles
        .iter()
        .flatten()
        .fold(Vec2::splat(f32::MIN), |high, at| high.max(*at * size))
        .ceil();
    let (width, height) = ((high.x - low.x) as usize + 1, (high.y - low.y) as usize + 1);
    let mut cover = vec![0u8; width * height];
    for t in triangles {
        let p = t.map(|at| at * size - low);
        let area = signed(p[0], p[1], p[2]);
        if area.abs() < 1e-12 {
            continue;
        }
        let (from, to) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        for y in from.y.floor() as usize..=(to.y.ceil() as usize).min(height - 1) {
            for x in from.x.floor() as usize..=(to.x.ceil() as usize).min(width - 1) {
                let centre = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let one = signed(p[1], p[2], centre) / area;
                let two = signed(p[2], p[0], centre) / area;
                if one > 1e-4 && two > 1e-4 && 1.0 - one - two > 1e-4 {
                    cover[y * width + x] = cover[y * width + x].saturating_add(1);
                }
            }
        }
    }
    (cover.iter().filter(|&&count| count >= 2).count(), flipped)
}

#[test]
fn each_side_of_a_person_s_skin_lays_a_texel_once() {
    // A texel two parts of the skin share draws each one's colour on the
    // other. The two sides of a body share theirs on purpose, so one side is
    // asked. The atlas is the figure's, one for everybody.
    let (_, skin) = person_skin();
    let triangles: Vec<_> = skin
        .faces
        .iter()
        .filter(|face| face.iter().all(|&at| skin.positions[at as usize].x > -1e-5))
        .map(|face| laid(&skin, face))
        .collect();
    assert!(triangles.len() * 2 >= skin.faces.len(), "a side is missing");
    let (twice, flipped) = laid_twice(&triangles, 1024.0);
    println!("{twice} texels laid twice, {flipped:.0} laid the other way round");
    // A seam's own texels: 6 of the atlas's million when this was written.
    assert!(twice <= 10, "{twice} texels laid twice");
}
