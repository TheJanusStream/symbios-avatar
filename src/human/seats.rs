//! Where a worn thing first sits on a person: a satchel on the hip, a pendant
//! on the chest, a lantern in the hand.
//!
//! Measured on what is really there, the skin and whatever is worn over it, by
//! looking straight out of the body from inside it. The thickness round a bone
//! that [`crate::rig::Surface`] goes by is one number for the whole way round,
//! and a hip is twice as wide as it is deep: a satchel hung a hand's breadth
//! off a slender one.

use glam::Vec3;

use super::template::FIRST_DIGIT;
use crate::mesh::PolyMesh;
use crate::rig::{Rig, Socket};

/// A place on the outside of a dressed person, and which way is out there.
pub(crate) type Seat = [Vec3; 2];

/// How far off the skin, or off the layer below it, cloth still counts as worn
/// at a place, in metres.
///
/// Before and behind the trunk whatever hangs there is worn there, however wide
/// a coat is: a pack goes on over it. Out to the side an arm hangs in its
/// sleeve. And at the neck lies a hood that is down, which a necklace goes
/// under.
const fn close(socket: Socket) -> f32 {
    match socket {
        Socket::Chest | Socket::Back | Socket::Waist | Socket::Hips => f32::MAX,
        Socket::LeftHip | Socket::RightHip | Socket::LeftShoulder | Socket::RightShoulder => 0.16,
        _ => 0.07,
    }
}

/// How high over the sole a foot is looked out of, in metres.
const TOE: f32 = 0.025;

/// The outermost triangle straight out of the body from `from`: the skin, and
/// then each layer of cloth that lies within `close` of what is under it.
fn outermost(
    skin: &PolyMesh,
    cloth: Option<(&PolyMesh, f32)>,
    from: Vec3,
    out: Vec3,
) -> Option<Vec3> {
    // The two halves meet in the middle, and a line along a seam may miss both.
    let beside = from + Vec3::X * 0.0004;
    let mut far = hits(skin, beside, out).into_iter().reduce(f32::min)?;
    if let Some((cloth, close)) = cloth {
        let mut layers = hits(cloth, beside, out);
        layers.sort_by(f32::total_cmp);
        for layer in layers {
            if layer > far && layer - far < close {
                far = layer;
            }
        }
    }
    Some(from + out * far)
}

/// How far along a line each triangle of a mesh is met that it leaves by.
fn hits(mesh: &PolyMesh, from: Vec3, out: Vec3) -> Vec<f32> {
    let mut met = Vec::new();
    for face in &mesh.faces {
        let &[a, b, c] = face.as_slice() else {
            continue;
        };
        let [a, b, c] = [a, b, c].map(|at| mesh.positions[at as usize]);
        // Most lines looked along are level.
        let level = out.y == 0.0;
        if level && (a.y.min(b.y).min(c.y) > from.y || a.y.max(b.y).max(c.y) < from.y) {
            continue;
        }
        let (ab, ac) = (b - a, c - a);
        let facing = ab.cross(ac);
        let leaves = facing.dot(out);
        if leaves <= 0.0 {
            continue;
        }
        let far = (a - from).dot(facing) / leaves;
        let hit = from + out * far - a;
        let all = facing.length_squared();
        let (v, w) = (
            hit.cross(ac).dot(facing) / all,
            ab.cross(hit).dot(facing) / all,
        );
        if far > 0.0 && v >= 0.0 && w >= 0.0 && v + w <= 1.0 {
            met.push(far);
        }
    }
    met
}

/// The seats of a person in their resting pose, in the order of
/// [`Socket::ALL`]. A place that nothing is met at has none, and is left to
/// what the rig alone can say.
pub(super) fn measure(
    rig: &Rig,
    skin: &PolyMesh,
    cloth: Option<&PolyMesh>,
) -> [Option<Seat>; Socket::ALL.len()] {
    Socket::ALL.map(|socket| {
        let joint = rig.joints[socket.joint(rig)?];
        let over = |high: f32| joint.position + Vec3::Y * joint.radius * high;
        let side = Vec3::X * joint.position.x.signum();
        let (from, out) = match socket {
            Socket::Crown => (over(1.0), Vec3::Z),
            Socket::Face => (joint.position + Vec3::Y * rig.build?.eyes.y, Vec3::Z),
            Socket::Neck => (over(1.0), Vec3::NEG_Z),
            Socket::Chest => (over(0.0), Vec3::Z),
            Socket::Back => (over(0.0), Vec3::NEG_Z),
            Socket::Waist | Socket::Hips => (over(1.0), Vec3::Z),
            Socket::LeftShoulder | Socket::RightShoulder => (over(0.0), side),
            Socket::LeftHip | Socket::RightHip => (over(-0.4), side),
            Socket::LeftHand | Socket::RightHand => return grip(rig, skin, socket),
            Socket::LeftFoot | Socket::RightFoot => {
                let toes = socket.anchor(rig)?.position;
                let sole = skin.positions.iter().map(|at| at.y).reduce(f32::min)?;
                (Vec3::new(toes.x, sole + TOE, joint.position.z), Vec3::Z)
            }
            Socket::Tail => return None,
        };
        let cloth = cloth.map(|cloth| (cloth, close(socket)));
        Some([outermost(skin, cloth, from, out)?, out])
    })
}

/// The middle of what a hand holds: under the roots of the fingers, on the
/// side they close to.
fn grip(rig: &Rig, skin: &PolyMesh, socket: Socket) -> Option<Seat> {
    let first = FIRST_DIGIT + if socket == Socket::LeftHand { 0 } else { 20 };
    // The four fingers' roots and tips, without the thumb.
    let at = |digit: usize, link: usize| Some(rig.joints.get(first + digit * 4 + link)?.position);
    let mean = |link: usize| -> Option<Vec3> {
        (1..5).try_fold(Vec3::ZERO, |sum, digit| Some(sum + at(digit, link)? * 0.25))
    };
    let wrist = rig.joints[socket.joint(rig)?].position;
    let (roots, tips) = (mean(0)?, mean(3)?);
    let across = at(4, 0)? - at(1, 0)?;
    let palm = across.cross(roots - wrist).normalize_or_zero();
    // Fingers at rest are a little closed, and that is the palm's side.
    let palm = palm * palm.dot(tips - roots).signum();
    Some([outermost(skin, None, wrist.lerp(roots, 0.92), palm)?, palm])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::avatar::{Avatar, AvatarConfig, MeshKind};
    use crate::plan::Archetype;
    use crate::record::AvatarRecord;

    #[test]
    fn a_worn_thing_lies_on_the_person_and_not_in_or_off_them() {
        const MARGIN: f32 = 0.02;
        let config = AvatarConfig {
            atlas: 64,
            ..AvatarConfig::default()
        };
        for seed in 0..12 {
            let record = AvatarRecord::rolled("Laden", Archetype::default(), seed);
            let avatar = Avatar::build_with(&record, &config).expect("a person builds");
            let clothes = avatar
                .meshes
                .iter()
                .filter(|drawn| drawn.kind == MeshKind::Cloth)
                .map(|drawn| &drawn.mesh);
            // Points all over the skin and the clothes, a triangle's width of
            // some being more than the distances asked for.
            let mut all: Vec<Vec3> = Vec::new();
            for mesh in std::iter::once(&avatar.parts.body).chain(clothes) {
                for face in &mesh.faces {
                    let [a, b, c] =
                        [face[0], face[1], face[2]].map(|at| mesh.positions[at as usize]);
                    for v in 0..=4 {
                        for w in 0..=4 - v {
                            let [v, w] = [v, w].map(|share: u8| f32::from(share) / 4.0);
                            all.push(a + (b - a) * v + (c - a) * w);
                        }
                    }
                }
            }
            for socket in Socket::ALL {
                let seat = socket.seat(&avatar.rig, &avatar.parts.surface, MARGIN);
                let Some(seat) = seat else {
                    assert_eq!(socket, Socket::Tail, "seed {seed}");
                    continue;
                };
                let off = all
                    .iter()
                    .map(|at| at.distance(seat.position))
                    .fold(f32::MAX, f32::min);
                assert!(
                    (MARGIN * 0.05..MARGIN * 2.5).contains(&off),
                    "seed {seed}: a thing at the {} is {off:.3} m off",
                    socket.name()
                );
            }
        }
    }

    #[test]
    fn a_pack_goes_on_over_the_widest_coat() {
        let config = AvatarConfig {
            atlas: 16,
            ..AvatarConfig::default()
        };
        let wide = [
            "parka", "coat", "overcoat", "poncho", "cardigan", "denim", "cloak", "hoodie",
            "raincoat", "plate",
        ];
        for (seed, style) in (0..).zip(wide) {
            let mut record = AvatarRecord::rolled("Laden", Archetype::default(), seed);
            record.extras.clear();
            record.outfit.over.style = style.to_owned();
            record.outfit.over.fit = 1.0;
            let avatar = Avatar::build_with(&record, &config).expect("a person builds");
            for (socket, out) in [
                (Socket::Chest, Vec3::Z),
                (Socket::Back, Vec3::NEG_Z),
                (Socket::Waist, Vec3::Z),
                (Socket::Hips, Vec3::Z),
            ] {
                let seat = socket
                    .seat(&avatar.rig, &avatar.parts.surface, 0.02)
                    .expect("a person has one");
                for drawn in &avatar.meshes {
                    if matches!(drawn.kind, MeshKind::Skin | MeshKind::Cloth) {
                        let beside = seat.position + Vec3::X * 0.0004;
                        assert_eq!(
                            hits(&drawn.mesh, beside, out),
                            [0.0; 0],
                            "a wide {style} lies over what is at the {}",
                            socket.name()
                        );
                    }
                }
            }
        }
    }
}
