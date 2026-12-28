//! The per-frame bounds a winged body's motion is held to (#424), shared by
//! `winged_flight`, `winged_rests`, `winged_motion` and `winged_life`: how far its joints move
//! into a frame and how far they turn, where a frame pops against its
//! neighbours, and how low its whole drawn body and its drawn toes reach.

use symbios_avatar::{Avatar, MeshKind, Pose, Quat, Vec3, Zone};

/// How far a joint turned from `before` to `now`, in radians, read on the
/// rotations normalised (#458): the driver hands back rotations up to about
/// a thousandth off unit length, and `Quat::angle_between` takes twice the
/// arccosine of their dot product as it stands, so a length that alternates
/// read as up to 0.07 rad a frame that alternates on a joint that never
/// turned.
pub fn turn_between(before: Quat, now: Quat) -> f32 {
    now.normalize().angle_between(before.normalize())
}

/// How far each joint moved from `before` to `now`, the most of them.
pub fn furthest(before: &[Vec3], now: &[Vec3]) -> f32 {
    now.iter()
        .zip(before)
        .map(|(a, b)| a.distance(*b))
        .fold(0.0, f32::max)
}

/// Every frame at which some joint moved more than twice the most it moved
/// in the four frames either side, and `slack`: a pop, there or back,
/// wherever in a run of even frames it falls. Each is the frame, how far it
/// moved and the most around it.
pub fn pops(joints: &[Vec<Vec3>], slack: f32) -> Vec<(usize, f32, f32)> {
    pops_over(joints, &vec![1.0; joints.len()], 1.0, slack)
}

/// [`pops`] over frames of uneven length, `deltas` each frame's: every
/// frame's travel read as a `reference` frame's at the speed it moved, so a
/// long frame among short ones is held to what its neighbours move in as
/// long, and `slack` is a reference frame's. Over even frames of the
/// reference's length it is [`pops`] to the bit.
pub fn pops_over(
    joints: &[Vec<Vec3>],
    deltas: &[f32],
    reference: f32,
    slack: f32,
) -> Vec<(usize, f32, f32)> {
    let steps: Vec<f32> = (1..joints.len())
        .map(|at| {
            let moved = furthest(&joints[at - 1], &joints[at]);
            if deltas[at] == reference {
                moved
            } else {
                moved * reference / deltas[at]
            }
        })
        .collect();
    (4..steps.len().saturating_sub(4))
        .filter_map(|at| {
            let around = (at - 4..at)
                .chain(at + 1..=at + 4)
                .map(|frame| steps[frame])
                .fold(0.0f32, f32::max);
            (steps[at] > around * 2.0 + slack).then_some((at + 1, steps[at], around))
        })
        .collect()
}

/// The lowest point of everything drawn of the body that can meet the
/// ground - its skin with its toes and membrane, and its flight feathers -
/// in `pose`, in metres above the ground.
pub fn lowest_drawn(avatar: &Avatar, pose: &Pose) -> f32 {
    lowest_drawn_over(avatar, pose, Vec3::ZERO)
}

/// [`lowest_drawn`] over a plane through the body's origin rising by `rise`
/// along each axis (#441) - the ground a slope's host hands the driver, in
/// the frame the body is posed in: how far over it, straight up, the lowest
/// drawn point stands.
pub fn lowest_drawn_over(avatar: &Avatar, pose: &Pose, rise: Vec3) -> f32 {
    let rig = &avatar.rig;
    let posed = pose.forward(rig);
    let mut low = f32::MAX;
    for mesh in avatar
        .meshes
        .iter()
        .filter(|mesh| mesh.kind == MeshKind::Skin)
    {
        let moved = posed.deform_mesh(rig, &mesh.mesh);
        low = moved
            .positions
            .iter()
            .map(|at| at.y - (rise.x * at.x + rise.z * at.z))
            .fold(low, f32::min);
    }
    low
}

/// How far below the ground, past whatever stood below it before the motion
/// began, any drawn point may go: a few millimetres.
pub const UNDER_GROUND: f32 = 0.006;

/// How far into the ground its claws may go as a body goes, in metres: the points a
/// bird or a bat pushes off with, which `animal.rs` lets in too, and as deep as they
/// are long on it (30 mm on a raven half a metre tall, starting and stopping).
pub fn claws(avatar: &Avatar) -> f32 {
    let (low, high) = avatar.parts.body.bounds();
    UNDER_GROUND.max(0.075 * (high.y - low.y))
}

/// The lowest point of every drawn foot, posed, over the level ground: of the skin
/// a foot's own joints hold, which a wing's grown out of it are not.
pub fn lowest_toe(avatar: &Avatar, pose: &Pose) -> f32 {
    let rig = &avatar.rig;
    let wings = rig.wings.as_ref();
    lowest_of(avatar, pose, |joint| {
        matches!(rig.joints[joint].zone, Zone::Extremity(_))
            && !wings.is_some_and(|wings| wings.owns(joint))
    })
}

/// The lowest point of the skin its first joint is one `held` picks, posed, over the
/// level ground.
pub fn lowest_of(avatar: &Avatar, pose: &Pose, held: impl Fn(usize) -> bool) -> f32 {
    let rig = &avatar.rig;
    let posed = pose.forward(rig);
    avatar
        .meshes
        .iter()
        .filter(|mesh| mesh.kind == MeshKind::Skin)
        .flat_map(|mesh| {
            let drawn = posed.deform_mesh(rig, &mesh.mesh);
            let low = |by: &[symbios_avatar::Influence; 4]| held(usize::from(by[0].joint));
            drawn
                .positions
                .iter()
                .zip(&mesh.mesh.skin)
                .filter(|(_, by)| low(by))
                .map(|(at, _)| at.y)
                .collect::<Vec<_>>()
        })
        .fold(f32::MAX, f32::min)
}
