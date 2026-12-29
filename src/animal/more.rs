//! More heads than one, and more tails.
//!
//! A further head is the neck and the head of the hide once more, turned aside
//! and held by joints of its own, whose root is sunk in the chest; a further
//! tail is the tail once more, in a fan. Each joint is the twin of the one it
//! was copied from ([`Twin`]), so every gait, glance, yawn and blink moves all of
//! them, and each hangs on a joint that sways by itself, so no two do the same.

use std::f32::consts::FRAC_PI_2;

use glam::{Mat3, Quat, Vec3};

use super::bones::{CRANIUM, TAILS};
use super::hide::{Corner, JAW, LIDS};
use super::parts::Part;
use super::skin::Skin;
use crate::avatar::AvatarMesh;
use crate::det::{self, Rot};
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

/// Which corners of the skin face another way than they did, and by how much
/// they were turned.
pub(super) type Turned = Vec<(usize, Quat)>;

/// What [`put_on`] did besides putting them on.
pub(super) struct Put {
    /// The skin's new corners.
    pub copied: Copied,
    /// Its old ones that now face another way.
    pub turned: Turned,
    /// What the further heads have in the eyes' draw.
    pub beside: PolyMesh,
    /// Whether the first head's own stays.
    pub stays: bool,
}

/// Puts a body's further heads and tails on, `tall` at the withers. `eyes` is
/// what the first head has in the eyes' draw. Each head gets the horns the first
/// one has among what is `worn`.
pub(super) fn put_on(
    rig: &mut Rig,
    skin: &mut Skin,
    [heads, tails]: [u8; 2],
    tall: f32,
    eyes: Option<&PolyMesh>,
    worn: &mut [AvatarMesh],
) -> Put {
    let headed = headed(rig);
    let [heads, tails] = with_room(rig.joints.len(), headed.len(), [heads, tails]);
    let (mut copied, mut turned) = (Copied::new(), Turned::new());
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
        // A tail set into the skin is all its own; one woven on begins where the
        // body lets go of it, and draws in there.
        let woven = woven_on(skin, Part::Tail);
        let part = |part: Part, hold: &[Influence; 4]| {
            if woven {
                share_of(hold, &TAILS)
            } else {
                f32::from(u8::from(part == Part::Tail))
            }
        };
        let ring = woven
            .then(|| Ring::of(rig, skin, &shares_of(skin, &TAILS), &TAILS))
            .flatten();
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
            copy(skin, &mut copied, &stand, (&own, first), ring, part);
        }
        if let Some(ring) = ring {
            turned = round_off(skin, first, &ring, &TAILS);
        } else {
            drop_first(skin, first, |part, _| part == Part::Tail);
        }
    }
    if heads > 1 {
        let root = rig.joints[FIRST[0]].position;
        let share = f32::from(heads - 1) / f32::from(HEADS - 1);
        let wide = 24.0 + 44.0 * share;
        let horns: Vec<PolyMesh> = worn
            .iter()
            .map(|own| held(&own.mesh, &headed, true))
            .collect();
        let part = |_: Part, hold: &[Influence; 4]| share_of(hold, &headed);
        let ring = Ring::of(rig, skin, &shares_of(skin, &headed), &headed);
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
            copy(skin, &mut copied, &stand, (&own, first), ring, part);
            if let Some(eyes) = eyes {
                beside.append(&moved(eyes, &stand, &own));
            }
            for (own_mesh, horns) in worn.iter_mut().zip(&horns) {
                own_mesh.mesh.append(&moved(horns, &stand, &own));
            }
        }
        if !stays {
            if let Some(ring) = ring {
                turned.extend(round_off(skin, first, &ring, &headed));
            }
            for own in worn {
                own.mesh = held(&own.mesh, &headed, false);
            }
        }
    }
    Put {
        copied,
        turned,
        beside,
        stays,
    }
}

/// How much of what holds a point is of the joints `headed`.
fn share_of(hold: &[Influence; 4], headed: &[usize]) -> f32 {
    hold.iter()
        .filter(|own| own.weight > 0.0 && headed.contains(&usize::from(own.joint)))
        .map(|own| own.weight)
        .sum()
}

/// The [`share_of`] every point of the `skin`.
fn shares_of(skin: &Skin, headed: &[usize]) -> Vec<f32> {
    let holds = skin.holds.iter();
    holds.map(|hold| share_of(hold, headed)).collect()
}

/// From which share of it on, and from which on wholly, the skin is evened out
/// where a neck was taken off, and how many times.
const EVENED: [f32; 2] = [0.15, 0.45];
const TIMES: usize = 20;

/// Evens out the skin round a rounded root: where a throat came forward at once,
/// as a pig's does, a fold was left standing before the round end. What is on
/// its `top` lies in one point, and stays there.
fn even_out(skin: &mut Skin, shares: &[f32], top: &[bool]) {
    for _ in 0..TIMES {
        let mut sums = vec![(Vec3::ZERO, 0.0f32); skin.points.len()];
        for &triangle in &skin.triangles {
            let t = skin.points_of(triangle);
            for (k, &point) in t.iter().enumerate() {
                if shares[point] > EVENED[0] && !top[point] {
                    let (sum, many) = &mut sums[point];
                    *sum += skin.points[t[(k + 1) % 3]] + skin.points[t[(k + 2) % 3]];
                    *many += 2.0;
                }
            }
        }
        for ((at, (sum, many)), share) in skin.points.iter_mut().zip(sums).zip(shares) {
            if many > 0.0 {
                let own = ((share - EVENED[0]) / (EVENED[1] - EVENED[0])).min(1.0);
                *at = at.lerp(sum / many, 0.5 * own);
            }
        }
    }
}

/// Whether a part is one skin with the body, and no piece of its own set into it.
fn woven_on(skin: &Skin, part: Part) -> bool {
    skin.triangles.iter().any(|&triangle| {
        let of = skin
            .points_of(triangle)
            .map(|point| skin.at[point].0 == part);
        of.contains(&true) && of.contains(&false)
    })
}

/// From which [`share_of`] it on a point is the first neck's, and no longer the
/// chest's, which stays where it is.
const HALF: f32 = 0.5;
/// How far the end of a neck that is taken off stands out, in half its width.
const STUMP: f32 = 0.6;

/// Where a neck or a woven tail leaves the body.
#[derive(Clone, Copy, Debug)]
struct Ring {
    /// The middle of it, and which way is out of the body there and which up it.
    middle: Vec3,
    out: Vec3,
    up: Vec3,
    /// Half as wide and half as high as it is.
    half: f32,
    tall: f32,
    /// How far out it runs, by how far up it one is and by that squared: a thin
    /// long neck's is bent like a saddle.
    bend: [f32; 2],
}

impl Ring {
    /// The ring of what the joints `of` hold, the first two of them its root's:
    /// where they come to hold half of the skin, by their `shares` of each point.
    fn of(rig: &Rig, skin: &Skin, shares: &[f32], of: &[usize]) -> Option<Self> {
        let [root, next] = [of[0], of[1]].map(|joint| rig.joints[joint].position);
        let along = (next - root).normalize_or(Vec3::Z);
        // From the top to the bottom of it.
        let across = Vec3::X.cross(along);
        let mut ring = Vec::new();
        for &triangle in &skin.triangles {
            let t = skin.points_of(triangle);
            for k in 0..3 {
                // Each edge once: its other triangle has it the other way round.
                let (one, other) = (t[k], t[(k + 1) % 3]);
                if shares[one] < HALF && shares[other] >= HALF {
                    let on = (HALF - shares[one]) / (shares[other] - shares[one]);
                    ring.push(skin.points[one].lerp(skin.points[other], on));
                }
            }
        }
        let by = |a: &&Vec3, b: &&Vec3| a.dot(across).total_cmp(&b.dot(across));
        let (one, other) = (*ring.iter().min_by(by)?, *ring.iter().max_by(by)?);
        let long = (other - one) * Vec3::new(0.0, 1.0, 1.0);
        let up = long.normalize_or(across);
        let out = up.cross(Vec3::X);
        let out = if out.dot(along) < 0.0 { -out } else { out };
        let middle = (one + other) * Vec3::new(0.0, 0.5, 0.5);
        let tall = (long.length() * 0.5).max(f32::EPSILON);
        // How far out it is at its middle, and how it runs from there: the
        // parabola nearest to all of it.
        let mut sums = [0.0f32; 5];
        let mut outs = [0.0f32; 3];
        for &at in &ring {
            let off = at - middle;
            let (s, far) = ((off.dot(up) / tall).clamp(-1.0, 1.0), off.dot(out));
            let powers = [1.0, s, s * s, s * s * s, s * s * s * s];
            for (sum, power) in sums.iter_mut().zip(powers) {
                *sum += power;
            }
            for (sum, power) in outs.iter_mut().zip(powers) {
                *sum += power * far;
            }
        }
        let [n, s1, s2, s3, s4] = sums;
        let least = Mat3::from_cols_array(&[n, s1, s2, s1, s2, s3, s2, s3, s4]);
        let fit = if least.determinant().abs() > 1e-3 * n {
            least.inverse() * Vec3::from(outs)
        } else {
            Vec3::X * (outs[0] / n)
        };
        Some(Self {
            middle: middle + out * fit.x,
            out,
            up,
            half: ring.iter().map(|at| at.x.abs()).fold(0.0, f32::max),
            tall,
            bend: [fit.y, fit.z],
        })
    }

    /// How far out it is `up` it.
    fn lies(&self, up: f32) -> f32 {
        let s = (up / self.tall).clamp(-1.0, 1.0);
        (self.bend[0] + self.bend[1] * s) * s
    }

    /// How far behind it a point is, in the body: from none to 1 at half its width.
    fn behind(&self, at: Vec3) -> f32 {
        let off = at - self.middle;
        let far = off.dot(self.out) - self.lies(off.dot(self.up));
        (-far / self.half.max(f32::EPSILON)).clamp(0.0, 1.0)
    }

    /// Inside the body, where the rims of all the copies meet.
    fn inside(&self) -> Vec3 {
        self.middle - self.out * (self.half * 0.8)
    }
}

/// Takes the first head or tail off, once every copy is made of it, and draws the
/// skin of its root in to a round end: what shows of the body between two necks
/// or under a fan of tails. Cut off, it stood open, and one saw into the body.
///
/// `of` are its joints, the first of them its root.
fn round_off(skin: &mut Skin, first: usize, ring: &Ring, of: &[usize]) -> Turned {
    let own_joints = |hold: &[Influence; 4], of: &[usize]| {
        if firsts(hold, first) {
            share_of(hold, of)
        } else {
            0.0
        }
    };
    let shares: Vec<f32> = skin.holds.iter().map(|hold| own_joints(hold, of)).collect();
    let out = ring.out;
    let high = ring.half * STUMP;
    // As long a piece of it as the round end is, from its foot to its top.
    let long = (high * FRAC_PI_2).max(f32::EPSILON);
    let mut top = vec![false; skin.points.len()];
    for (point, &share) in shares.iter().enumerate() {
        let off = skin.points[point] - ring.middle;
        let level = off - out * off.dot(out);
        let far = off.dot(out) - ring.lies(level.dot(ring.up));
        // What is held further on is all of it on the top, wherever it hangs: a
        // face, a trunk.
        let beyond = own_joints(&skin.holds[point], &of[2..]) * 2.0;
        let on = (far / long).max(beyond).clamp(0.0, 1.0);
        if share < HALF {
            continue;
        }
        let (sin, cos) = det::sin_cos(on * FRAC_PI_2);
        let level = level * cos;
        skin.points[point] =
            ring.middle + level + out * (ring.lies(level.dot(ring.up)) + high * sin);
        top[point] = on >= 1.0;
        // It goes with the root, whatever the rest does.
        for hold in &mut skin.holds[point] {
            if of.contains(&usize::from(hold.joint)) {
                hold.joint = of[0] as u16;
            }
        }
    }
    // What has two corners on the top has no room left. The coarse net reaches
    // over it as the skin does, or the hair had gaps there.
    let corners = &skin.corners;
    let has_room = |triangle: &[u32; 3]| {
        let on_top = |&&corner: &&u32| top[usize::from(corners[corner as usize].point)];
        triangle.iter().filter(on_top).count() < 2
    };
    skin.triangles.retain(has_room);
    skin.coarse.retain(has_room);
    // A corner on the top that no triangle of the skin has any more: another one
    // there stands for it.
    let mut there = vec![false; corners.len()];
    for &corner in skin.triangles.iter().flatten() {
        there[corner as usize] = true;
    }
    let on_top = |&corner: &usize| there[corner] && top[usize::from(corners[corner].point)];
    let ends: Vec<usize> = (0..corners.len()).filter(on_top).collect();
    for corner in skin.coarse.iter_mut().flatten() {
        let own = corners[*corner as usize];
        if !there[*corner as usize] && top[usize::from(own.point)] {
            let off = |&end: &usize| corners[end].uv.distance_squared(own.uv);
            let nearest = ends.iter().min_by(|a, b| off(a).total_cmp(&off(b)));
            *corner = nearest.map_or(*corner, |&end| end as u32);
        }
    }
    even_out(skin, &shares, &top);
    // Which way it faces now, and by how much its hair is turned with it.
    let mut facing = vec![Vec3::ZERO; skin.points.len()];
    for &triangle in &skin.triangles {
        let t = skin.points_of(triangle);
        if t.iter().any(|&point| shares[point] > EVENED[0]) {
            let [a, b, c] = t.map(|point| skin.points[point]);
            for point in t {
                facing[point] += (b - a).cross(c - a);
            }
        }
    }
    let mut turn = vec![None; skin.points.len()];
    for point in (0..facing.len()).filter(|&point| shares[point] > EVENED[0]) {
        let was = skin.normals[point];
        // The top is one place, and its hair would part between two ways out.
        let now = if top[point] {
            out
        } else {
            facing[point].normalize_or(was)
        };
        skin.normals[point] = now;
        turn[point] = Some(det::from_rotation_arc(was, now));
    }
    let turned = skin.corners.iter().enumerate();
    turned
        .filter_map(|(corner, own)| Some((corner, turn[usize::from(own.point)]?)))
        .collect()
}

/// Up to which [`share_of`] it a copy's skin is drawn wholly to the place inside
/// the body where they all meet, and from which on it stays where it is.
const SUNK: [f32; 2] = [0.10, 0.72];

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
    ring: Option<Ring>,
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
    let goes = |points: &[usize; 3]| {
        let own = |&point: &usize| point < shares.len() && shares[point] >= 0.04;
        points.iter().all(own)
    };
    // Its rim: what it shares with the skin it leaves behind.
    let mut rim = vec![false; skin.points.len()];
    for &triangle in &skin.triangles {
        let points = skin.points_of(triangle);
        if ring.is_some() && !goes(&points) {
            for point in points {
                rim[point] = true;
            }
        }
    }
    let mut point_of = vec![u16::MAX; skin.points.len()];
    let mut corner_of = vec![u32::MAX; skin.corners.len()];
    for t in 0..skin.triangles.len() {
        let triangle = skin.triangles[t];
        if !goes(&skin.points_of(triangle)) {
            continue;
        }
        let new = triangle.map(|corner| {
            let corner = corner as usize;
            if corner_of[corner] == u32::MAX {
                let point = usize::from(skin.corners[corner].point);
                if point_of[point] == u16::MAX {
                    point_of[point] = skin.points.len() as u16;
                    // Where the neck runs out into the chest it draws in, and
                    // its rim to one point, so that nowhere it stands open.
                    let share = shares[point];
                    let within = ((SUNK[1] - share) / (SUNK[1] - SUNK[0])).clamp(0.0, 1.0);
                    let to = stand.at(skin.points[point]);
                    let sunken = ring.map_or(stand.at(stand.root), |ring| ring.inside());
                    let behind = ring.map_or(0.0, |ring| ring.behind(skin.points[point]));
                    // A camel's neck hangs down before its chest, all its own.
                    let within = within.max(behind * ((0.9 - share) / 0.3).clamp(0.0, 1.0));
                    let drawn = if rim[point] { 1.0 } else { within * within };
                    skin.points.push(to.lerp(sunken, drawn));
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

/// What of a mesh the joints `by` hold, or what they do not: a face they hold a
/// corner of is neither's.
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
        .retain(|face| face.iter().all(|&at| holds[at as usize] == wanted));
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
