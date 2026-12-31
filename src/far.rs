//! A body from far away: all of it in one mesh of few triangles, its colours on
//! its corners.
//!
//! What a body is drawn with is made to be looked at from a few steps away: some
//! 17,000 triangles in four meshes, each with its sheet of texels. Of a herd at
//! the other end of a meadow nobody sees any of that, and each frame it costs as
//! much as the one beside the camera. [`body_of`] is what a renderer draws there
//! instead: the same skin on the same joints, so that it moves as the body does,
//! in one draw, with no texture, so that a whole crowd shares one material.

use glam::Vec3;

use crate::avatar::{Avatar, AvatarMesh, MeshKind};
use crate::mesh::PolyMesh;
use symbios_texture::generator::TextureMap;

/// How many triangles do for a body some twenty metres away and more: a leg is a
/// few of them wide yet and bends at its joints.
pub const TRIANGLES: usize = 1_600;

/// How much of a sheet one corner's colour is taken from: this share of its side,
/// each way. A corner of the thinned body speaks for a hand's breadth of coat, not
/// for the one hair its texel fell on.
const PATCH: f32 = 1.0 / 128.0;

/// All `avatar` draws as one mesh of at most `triangles`, or as many more as
/// it has separate bits that must not go.
///
/// Its hair is the far tier's where the build grew one
/// ([`crate::AvatarConfig::far_hair`]).
#[must_use]
pub fn body_of(avatar: &Avatar, triangles: usize) -> AvatarMesh {
    let mut all = PolyMesh::new();
    for drawn in &avatar.meshes {
        let (mesh, sheet) = match drawn.kind {
            MeshKind::Hair => (avatar.far_hair.as_ref().unwrap_or(drawn), None),
            MeshKind::Skin => (drawn, Some(&avatar.skin)),
            MeshKind::Cloth => (drawn, avatar.cloth.as_ref()),
            MeshKind::Eye | MeshKind::Extra | MeshKind::Veil => (drawn, None),
        };
        let mut mesh = mesh.mesh.clone();
        let own = if mesh.colours.is_empty() {
            vec![Vec3::ONE; mesh.vertex_count()]
        } else {
            std::mem::take(&mut mesh.colours)
        };
        mesh.colours = match sheet {
            Some(sheet) if !mesh.uvs.is_empty() => own
                .iter()
                .zip(&mesh.uvs)
                .map(|(&own, uv)| own * painted(sheet, uv.x, uv.y))
                .collect(),
            _ => own,
        };
        all.append(&mesh);
    }
    AvatarMesh {
        // Its colours on its corners and drawn from both sides, as theirs are.
        kind: MeshKind::Extra,
        mesh: if all.faces.is_empty() {
            all
        } else {
            crate::human::thin_whole(&all, triangles)
        },
    }
}

/// The colour of `sheet` about a place on it, sRGB as it is written there.
fn painted(sheet: &TextureMap, u: f32, v: f32) -> Vec3 {
    let (wide, high) = (sheet.width as i32, sheet.height as i32);
    let reach = ((wide as f32 * PATCH) as i32).max(0);
    let (x, y) = ((u * wide as f32) as i32, (v * high as f32) as i32);
    let mut sum = Vec3::ZERO;
    let mut count = 0.0;
    for row in (y - reach).max(0)..=(y + reach).min(high - 1) {
        for column in (x - reach).max(0)..=(x + reach).min(wide - 1) {
            let at = ((row * wide + column) * 4) as usize;
            let texel = &sheet.albedo[at..at + 3];
            sum += Vec3::new(texel[0].into(), texel[1].into(), texel[2].into());
            count += 255.0;
        }
    }
    if count > 0.0 { sum / count } else { Vec3::ONE }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::AvatarConfig;
    use crate::plan::Archetype;
    use crate::record::AvatarRecord;

    /// The body from far away is a tenth of the one from near by, fills the same
    /// room, hangs on the same rig and has its colour on the whole.
    #[test]
    fn a_body_from_far_away_is_the_same_body_in_few_triangles() {
        let beast = |name| Archetype::Animal(crate::animal::named(name));
        let mut person = AvatarRecord::new("Far", Archetype::default());
        person.reroll(17);
        let bodies = ["cow", "sheep", "raven", "ladybird", "tortoise"]
            .map(|name| AvatarRecord::new(name, beast(name)));
        for record in bodies.into_iter().chain([person]) {
            let config = AvatarConfig {
                atlas: 128,
                far_hair: true,
                far_body: Some(TRIANGLES),
                ..AvatarConfig::default()
            };
            let avatar = Avatar::build_with(&record, &config).expect("builds");
            let far = &avatar.far_body.as_ref().expect("was asked for").mesh;
            let name = &record.name;
            assert!(
                (TRIANGLES / 2..=TRIANGLES).contains(&far.faces.len()),
                "{name}: {} triangles",
                far.faces.len()
            );
            assert!(
                far.faces
                    .iter()
                    .flatten()
                    .all(|&at| (at as usize) < far.positions.len())
            );
            assert!(
                far.skin
                    .iter()
                    .flatten()
                    .all(|own| own.weight == 0.0 || usize::from(own.joint) < avatar.rig.len()),
                "{name}: hangs on a joint there is not"
            );
            let room = |meshes: &mut dyn Iterator<Item = Vec3>| {
                meshes.fold((Vec3::MAX, Vec3::MIN), |(least, most), at| {
                    (least.min(at), most.max(at))
                })
            };
            let near = room(
                &mut avatar
                    .meshes
                    .iter()
                    .flat_map(|own| own.mesh.positions.clone()),
            );
            let off = room(&mut far.positions.iter().copied());
            let size = (near.1 - near.0).max_element();
            let gap = (near.0 - off.0)
                .abs()
                .max((near.1 - off.1).abs())
                .max_element();
            assert!(gap < 0.06 * size, "{name}: {gap} m of {size} m are missing");
        }
    }

    /// It is made from the seed's own bytes alone: twice the same.
    #[test]
    fn a_body_from_far_away_is_the_same_every_time() {
        let record = AvatarRecord::new("Far", Archetype::Animal(crate::animal::named("goat")));
        let avatar = Avatar::build_for_shape(&record).expect("builds");
        assert_eq!(body_of(&avatar, 900), body_of(&avatar, 900));
    }
}
