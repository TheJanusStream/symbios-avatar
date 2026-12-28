//! More heads than one, and more tails.
//!
//! A further head is the neck and the head of the hide once more, turned aside
//! and held by joints of its own, whose root is sunk in the chest; a further
//! tail is the tail once more, in a fan. Each joint is the twin of the one it
//! was copied from ([`Twin`]), so every gait, glance, yawn and blink moves all of
//! them, and each hangs on a joint that sways by itself, so no two do the same.

use glam::{Quat, Vec3};

use super::bones::{CRANIUM, TAILS};
use super::hide::{Corner, JAW, LIDS};
use super::parts::Part;
use super::skin::Skin;
use crate::avatar::AvatarMesh;
use crate::det::Rot;
use crate::mesh::PolyMesh;
use crate::rig::skin::Influence;
use crate::rig::{Moving, Rig, Role, Twin};

/// The most heads an animal may have.
pub const HEADS: u8 = 5;
/// The most tails an animal may have.
pub const TAILS_MOST: u8 = 9;

/// The most joints a body may have. Graphics that hand them over as one block
/// have room for no more, and a hair's shell keeps their numbers in a byte.
pub const JOINTS_MOST: usize = 256;

/// The joints of the first head and its neck, from the root.
const FIRST: [usize; 6] = [21, 24, 27, CRANIUM, 33, 36];

/// Where a copy stands beside what it was copied from.
#[derive(Clone, Copy, Debug)]
struct Stand {
    /// What it turns about: the root of the first neck or tail.
    root: Vec3,
    turn: Quat,
    off: Vec3,
    size: f32,
    /// Its place among the others, from -1 to 1.
    among: f32,
}

impl Stand {
    fn at(&self, at: Vec3) -> Vec3 {
        self.root + self.off + self.turn * ((at - self.root) * self.size)
    }
}

/// From -1 to 1 for each of `many`, evenly.
fn among(many: u8) -> impl Iterator<Item = f32> {
    let last = f32::from(many.max(2) - 1);
    (0..many).map(move |k| f32::from(k) * 2.0 / last - 1.0)
}

/// Which corner of the skin a further one is a copy of, and how it was turned
/// and sized by it.
pub(super) type Copied = Vec<(usize, Quat, f32)>;

/// Puts a body's further heads and tails on, `tall` at the withers. `eyes` is
/// what the first head has in the eyes' draw; what the others have there is
/// returned, and whether the first one's own stays. Each head gets the horns
/// the first one has among what is `worn`.
pub(super) fn put_on(
    rig: &mut Rig,
    skin: &mut Skin,
    [heads, tails]: [u8; 2],
    tall: f32,
    eyes: Option<&PolyMesh>,
    worn: &mut [AvatarMesh],
) -> (Copied, PolyMesh, bool) {
    let headed = headed(rig);
    let [heads, tails] = with_room(rig.joints.len(), headed.len(), [heads, tails]);
    let mut copied = Copied::new();
    // What the skin is held by so far: no copy's joints.
    let first = rig.joints.len();
    let mut beside = PolyMesh::new();
    // An even number has none in the middle, where the first one stands.
    let stays = heads < 2 || heads % 2 == 1;
    if tails > 1 {
        let root = rig.joints[TAILS[0]].position;
        let share = f32::from(tails - 1) / f32::from(TAILS_MOST - 1);
        let wide = 90.0 * share.sqrt();
        let up = 22.0 + 46.0 * share;
        for (k, among) in among(tails).enumerate() {
            let stand = Stand {
                root,
                turn: Rot::z((-among * wide).to_radians())
                    * Rot::x((up - 14.0 * among * among).to_radians()),
                off: Vec3::new(among * 0.035, -0.02 * among * among, 0.0) * tall,
                size: 1.0 - 0.10 * among.abs(),
                among,
            };
            let own = tail_joints(rig, &stand, k);
            let part = |part: Part, _: &[Influence; 4]| f32::from(u8::from(part == Part::Tail));
            copy(skin, &mut copied, &stand, (&own, first), part);
        }
        drop_first(skin, first, |part, _| part == Part::Tail);
    }
    if heads > 1 {
        let root = rig.joints[FIRST[0]].position;
        let share = f32::from(heads - 1) / f32::from(HEADS - 1);
        let wide = 24.0 + 44.0 * share;
        let horns: Vec<PolyMesh> = worn
            .iter()
            .map(|own| held(&own.mesh, &headed, true))
            .collect();
        let part = |_: Part, hold: &[Influence; 4]| {
            hold.iter()
                .filter(|own| own.weight > 0.0 && headed.contains(&usize::from(own.joint)))
                .map(|own| own.weight)
                .sum::<f32>()
        };
        for (k, among) in among(heads).enumerate() {
            if among.abs() < 0.01 {
                continue;
            }
            let stand = Stand {
                root,
                turn: Rot::y((among * wide).to_radians())
                    * Rot::x((6.0 * among.abs()).to_radians()),
                off: Vec3::new(among * (0.05 + 0.05 * share), -0.02 * among.abs(), -0.01) * tall,
                size: 1.0 - 0.07 * among.abs(),
                among,
            };
            let own = head_joints(rig, &stand, &headed, k);
            copy(skin, &mut copied, &stand, (&own, first), part);
            if let Some(eyes) = eyes {
                beside.append(&moved(eyes, &stand, &own));
            }
            for (own_mesh, horns) in worn.iter_mut().zip(&horns) {
                own_mesh.mesh.append(&moved(horns, &stand, &own));
            }
        }
        if !stays {
            drop_first(skin, first, |own, hold| part(own, hold) > 0.6);
            for own in worn {
                own.mesh = held(&own.mesh, &headed, false);
            }
        }
    }
    (copied, beside, stays)
}

/// The joints of the first head: its neck, its face, its ears, and what its horns
/// and feelers hang on.
fn headed(rig: &Rig) -> Vec<usize> {
    let mut headed: Vec<usize> = FIRST.into_iter().chain(LIDS..JAW + EARS_AFTER).collect();
    for (joint, own) in rig.joints.iter().enumerate().skip(JAW + EARS_AFTER) {
        if own.parent.is_some_and(|parent| headed.contains(&parent)) {
            headed.push(joint);
        }
    }
    headed
}

/// As many of the `heads` and the `tails` asked for as a body of `own` joints,
/// `headed` of them its first head's, has room for: a griffin has wings to pay
/// for too. Tails go before heads.
fn with_room(own: usize, headed: usize, [mut heads, mut tails]: [u8; 2]) -> [u8; 2] {
    // Each hangs on joints that sway: a head on one, a tail on three.
    let copies = |many: u8| usize::from(if many < 2 { 0 } else { many & !1 });
    let all = |heads: u8, tails: u8| {
        let tails = if tails < 2 { 0 } else { usize::from(tails) };
        own + copies(heads) * (headed + 1) + tails * (TAILS.len() + 3)
    };
    while tails > 1 && all(heads, tails) > JOINTS_MOST {
        tails -= 1;
    }
    while heads > 1 && all(heads, tails) > JOINTS_MOST {
        heads -= 1;
    }
    [heads, tails]
}

/// The chest's last joint, which the first neck hangs on.
const CHEST: usize = 17;
/// The joints a head has from the jaw on: jaw, tongue, and two to an ear.
const EARS_AFTER: usize = 6;

/// Copies the joints `from`, the first of them hung on `root` and every other
/// where it hung before, and notes in `own` what each became.
fn joints_of(rig: &mut Rig, stand: &Stand, from: &[usize], own: &mut [Option<u16>], root: usize) {
    for (k, &joint) in from.iter().enumerate() {
        let parent = rig.joints[joint]
            .parent
            .filter(|_| k > 0)
            .and_then(|parent| own[parent])
            .map_or(root, usize::from);
        let at = stand.at(rig.joints[joint].position);
        let role = match rig.joints[joint].role {
            Role::Spring => Role::Helper,
            role => role,
        };
        let radius = rig.joints[joint].radius;
        let new = rig.attach(parent, at, role).expect("its parent is there");
        rig.joints[new].radius = radius * stand.size;
        rig.joints[new].marker = true;
        rig.twins.push(Twin {
            joint: new,
            of: joint,
            turn: stand.turn,
        });
        own[joint] = Some(new as u16);
    }
}

fn tail_joints(rig: &mut Rig, stand: &Stand, k: usize) -> Vec<Option<u16>> {
    let mut own = vec![None; rig.joints.len()];
    let mut root = 0;
    let (level, up) = (stand.turn * Vec3::Y, stand.turn * Vec3::X);
    let phase = 0.37 * k as f32 + 0.2 * stand.among;
    let rate = 0.21 + 0.017 * (k * 5 % 9) as f32;
    for (part, swing) in [
        (&TAILS[..2], 0.055),
        (&TAILS[2..4], 0.13),
        (&TAILS[4..], 0.20),
    ] {
        let at = stand.at(rig.joints[part[0]].position);
        let sways = rig
            .attach(root, at, Role::Helper)
            .expect("its parent is there");
        // The end comes after the root, or it would swing like a stick.
        let late = phase - swing * 1.1;
        rig.moving
            .push(Moving::swinging(sways, level, rate, swing, late));
        rig.moving.push(Moving::swinging(
            sways,
            up,
            rate * 0.61,
            swing * 0.7,
            late + 0.3,
        ));
        joints_of(rig, stand, part, &mut own, sways);
        root = usize::from(own[part[part.len() - 1]].expect("just put on"));
    }
    own
}

fn head_joints(rig: &mut Rig, stand: &Stand, from: &[usize], k: usize) -> Vec<Option<u16>> {
    let mut own = vec![None; rig.joints.len()];
    let sways = rig
        .attach(CHEST, stand.at(stand.root), Role::Helper)
        .expect("a chest is there");
    let phase = 0.41 * k as f32;
    rig.moving
        .push(Moving::swinging(sways, Vec3::Y, 0.061, 0.085, phase));
    rig.moving.push(Moving::swinging(
        sways,
        stand.turn * Vec3::X,
        0.097,
        0.045,
        phase + 0.2,
    ));
    joints_of(rig, stand, from, &mut own, sways);
    // What the chest held of it is sunk in the chest with its root.
    for joint in &mut own {
        joint.get_or_insert(sways as u16);
    }
    own
}

/// Puts on a copy of what `part` gives a share of, held by the joints `own`.
fn copy(
    skin: &mut Skin,
    copied: &mut Copied,
    stand: &Stand,
    (own, first): (&[Option<u16>], usize),
    part: impl Fn(Part, &[Influence; 4]) -> f32,
) {
    let shares: Vec<f32> = skin
        .at
        .iter()
        .zip(&skin.holds)
        .map(|((of, _), hold)| {
            if firsts(hold, first) {
                part(*of, hold)
            } else {
                0.0
            }
        })
        .collect();
    let mut point_of = vec![u16::MAX; skin.points.len()];
    let mut corner_of = vec![u32::MAX; skin.corners.len()];
    for t in 0..skin.triangles.len() {
        let triangle = skin.triangles[t];
        let points = skin.points_of(triangle);
        if points
            .iter()
            .any(|&point| point >= shares.len() || shares[point] < 0.04)
        {
            continue;
        }
        let new = triangle.map(|corner| {
            let corner = corner as usize;
            if corner_of[corner] == u32::MAX {
                let point = usize::from(skin.corners[corner].point);
                if point_of[point] == u16::MAX {
                    point_of[point] = skin.points.len() as u16;
                    // Where the neck runs out into the chest it draws in, so
                    // that its open end stays inside.
                    let share = shares[point];
                    let within = ((0.75 - share) / 0.7).clamp(0.0, 1.0);
                    let to = stand.at(skin.points[point]);
                    let sunken = stand.at(stand.root);
                    skin.points.push(to.lerp(sunken, within * 0.55));
                    skin.normals.push(stand.turn * skin.normals[point]);
                    skin.at.push(skin.at[point]);
                    let hold = skin.holds[point].map(|own_hold| Influence {
                        joint: own[usize::from(own_hold.joint)].unwrap_or(own_hold.joint),
                        ..own_hold
                    });
                    skin.holds.push(hold);
                }
                corner_of[corner] = skin.corners.len() as u32;
                skin.corners.push(Corner {
                    point: point_of[point],
                    uv: skin.corners[corner].uv,
                });
                copied.push((corner, stand.turn, stand.size));
            }
            corner_of[corner]
        });
        skin.triangles.push(new);
    }
    // The coarse net names some of the same corners, so whatever of it lies
    // wholly on what was copied goes along.
    for t in 0..skin.coarse.len() {
        let new = skin.coarse[t].map(|corner| corner_of[corner as usize]);
        if !new.contains(&u32::MAX) {
            skin.coarse.push(new);
        }
    }
}

/// Whether it is the body's own joints that hold a point, and no copy's.
fn firsts(hold: &[Influence; 4], first: usize) -> bool {
    hold.iter()
        .all(|own| own.weight == 0.0 || usize::from(own.joint) < first)
}

/// Takes the first one off, once every copy is made of it.
fn drop_first(skin: &mut Skin, first: usize, part: impl Fn(Part, &[Influence; 4]) -> bool) {
    let gone: Vec<bool> = skin
        .at
        .iter()
        .zip(&skin.holds)
        .map(|((of, _), hold)| firsts(hold, first) && part(*of, hold))
        .collect();
    let corners = &skin.corners;
    skin.triangles.retain(|triangle| {
        !triangle
            .iter()
            .all(|&corner| gone[usize::from(corners[corner as usize].point)])
    });
    // Of the coarse net, whose triangles reach further, what still has skin
    // under all its corners.
    let mut there = vec![false; corners.len()];
    for &corner in skin.triangles.iter().flatten() {
        there[corner as usize] = true;
    }
    skin.coarse
        .retain(|triangle| triangle.iter().all(|&corner| there[corner as usize]));
}

/// What of a mesh the joints `by` hold, or what they do not.
fn held(mesh: &PolyMesh, by: &[usize], wanted: bool) -> PolyMesh {
    let mut mesh = mesh.clone();
    let holds: Vec<bool> = mesh
        .skin
        .iter()
        .map(|hold| {
            let held = hold
                .iter()
                .filter(|own| by.contains(&usize::from(own.joint)))
                .map(|own| own.weight)
                .sum::<f32>();
            held > 0.5
        })
        .collect();
    mesh.faces
        .retain(|face| face.iter().all(|&at| holds[at as usize]) == wanted);
    mesh.compact();
    mesh
}

/// What the first head has in the eyes' draw or on its brow, on another.
fn moved(mesh: &PolyMesh, stand: &Stand, own: &[Option<u16>]) -> PolyMesh {
    let mut mesh = mesh.clone();
    for at in &mut mesh.positions {
        *at = stand.at(*at);
    }
    for normal in &mut mesh.normals {
        *normal = stand.turn * *normal;
    }
    for hold in &mut mesh.skin {
        for own_hold in hold {
            own_hold.joint = own[usize::from(own_hold.joint)].unwrap_or(own_hold.joint);
        }
    }
    mesh
}
