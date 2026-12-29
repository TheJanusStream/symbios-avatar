//! Long hair on the move: what lay on the back when it was grown still does.

use glam::{Quat, Vec3};

use super::*;
use crate::anim::Pose;
use crate::anim::driver::{Driver, Inputs, level_ground};
use crate::hair::ScalpStyle;
use crate::{Avatar, AvatarRecord, MeshKind};

/// Somebody with this hair, and this over their top.
fn person(seed: i64, style: ScalpStyle, over: &str) -> Avatar {
    let mut record = AvatarRecord::default();
    record.reroll(seed);
    record.extras.clear();
    record.hair.scalp.style = style;
    record.hair.chin.style = crate::hair::ChinStyle::None;
    record.hair.moustache.style = crate::hair::MoustacheStyle::None;
    record.hair.flanks.style = crate::hair::FlankStyle::None;
    over.clone_into(&mut record.outfit.over.style);
    record.sanitize();
    Avatar::build(&record).expect("a person")
}

/// The hair as this pose has it, and the skin and cloth with what faces out.
fn drawn(avatar: &Avatar, pose: &Pose) -> (Vec<Vec3>, Vec<(Vec3, Vec3)>) {
    let (mut hair, mut body) = (Vec::new(), Vec::new());
    for part in avatar.posed(pose, 0.0) {
        match part.kind {
            MeshKind::Hair => hair.extend(part.mesh.positions),
            MeshKind::Skin | MeshKind::Cloth => {
                body.extend(part.mesh.positions.into_iter().zip(part.mesh.normals));
            }
            _ => {}
        }
    }
    (hair, body)
}

/// How far a place is off the body, by the three places of it nearest.
fn off(at: Vec3, body: &[(Vec3, Vec3)], outside: &[usize]) -> f32 {
    let mut near = [(f32::MAX, 0usize); 3];
    for &k in outside {
        let far = body[k].0.distance_squared(at);
        if far < near[2].0 {
            near[2] = (far, k);
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
    let (sum, all) = near.iter().fold((0.0, 0.0), |(sum, all), &(far, k)| {
        let weight = 1.0 / (far + 1.0e-6);
        (sum + weight * (at - body[k].0).dot(body[k].1), all + weight)
    });
    sum / all
}

/// How much of the hair below the chin, seen as it was grown, has sunk into the
/// body in these poses, as a share.
fn sunk(avatar: &Avatar, poses: &[Pose]) -> f32 {
    let (hair, body) = drawn(avatar, &Pose::rest(&avatar.rig));
    let joints = &avatar.rig.joints[..crate::human::template::FIRST_DIGIT];
    let chin = joints[HEAD].position.y - 0.02;
    let outside: Vec<usize> = (0..body.len())
        .filter(|&k| {
            let (at, way) = body[k];
            let bone = joints
                .iter()
                .map(|joint| joint.position)
                .min_by(|a, b| a.distance_squared(at).total_cmp(&b.distance_squared(at)))
                .expect("joints");
            (chin - 0.75..chin + 0.12).contains(&at.y) && (at - bone).dot(way) > 0.0
        })
        .collect();
    let seen: Vec<usize> = (0..hair.len())
        .filter(|&k| hair[k].y < chin && off(hair[k], &body, &outside) > 0.0)
        .collect();
    assert!(seen.len() > 100, "no long hair: {}", seen.len());
    let gone: usize = poses
        .iter()
        .map(|pose| {
            let (hair, body) = drawn(avatar, pose);
            seen.iter()
                .filter(|&&k| off(hair[k], &body, &outside) < -0.003)
                .count()
        })
        .sum();
    gone as f32 / (seen.len() * poses.len()) as f32
}

/// Eight moments of somebody who runs.
fn runs(avatar: &Avatar) -> Vec<Pose> {
    let mut driver = Driver::seeded(7);
    let mut at = Vec3::ZERO;
    let mut out = Vec::new();
    for frame in 0..170 {
        let velocity = Vec3::Z * 5.0;
        at += velocity / 60.0;
        let inputs = Inputs {
            delta: 1.0 / 60.0,
            velocity,
            at,
            ..Inputs::default()
        };
        let driven = driver
            .drive(&avatar.rig, &inputs, level_ground)
            .expect("a person is posed");
        if frame >= 90 && frame % 10 == 0 {
            out.push(driven.pose.clone());
        }
    }
    out
}

#[test]
fn hair_hangs_as_it_was_grown_on_a_body_at_rest() {
    let avatar = person(11, ScalpStyle::Long { weight: 0.5 }, "jacket");
    let rig = &avatar.rig;
    let strands = &rig.tresses[0].strands;
    assert!(strands.len() >= 5, "{} strands", strands.len());
    let mut pose = Pose::rest(rig);
    rig.drape(&mut pose);
    for joint in rig.tresses[0].strands.iter().flat_map(|own| own.joints) {
        let turned = pose.rotations[joint].angle_between(Quat::IDENTITY);
        assert!(turned < 0.01, "joint {joint} turned by {turned} at rest");
    }
    // Twice is as good as once.
    let once = pose.clone();
    rig.drape(&mut pose);
    assert_eq!(once.rotations, pose.rotations);
}

#[test]
fn short_hair_goes_with_the_head() {
    for style in [ScalpStyle::Crop, ScalpStyle::Pixie, ScalpStyle::None] {
        let avatar = person(11, style, "none");
        let lowest = avatar
            .rig
            .tresses
            .iter()
            .flat_map(|t| &t.strands)
            .map(|s| s.end.y)
            .fold(f32::MAX, f32::min);
        assert!(
            avatar.rig.tresses.is_empty(),
            "{style:?} hangs free {lowest} {}",
            avatar.rig.joints[HEAD].position.y
        );
    }
}

#[test]
fn long_hair_stays_out_of_the_body_that_runs_and_looks_up() {
    // Hung on the head and the back alone, one point in eight was gone in a
    // run, and with the head laid back every second.
    for (seed, over) in [(11, "jacket"), (3, "none"), (14, "hoodie"), (5, "coat")] {
        let avatar = person(seed, ScalpStyle::Long { weight: 0.5 }, over);
        let run = sunk(&avatar, &runs(&avatar));
        assert!(run < 0.08, "{seed} in {over} runs: {run}");
        let mut up = Pose::rest(&avatar.rig);
        up.rotations[HEAD] = Quat::from_rotation_x(-0.5);
        let up = sunk(&avatar, &[up]);
        assert!(up < 0.18, "{seed} in {over} looks up: {up}");
    }
}

#[test]
fn hair_hangs_down_from_a_head_that_nods() {
    let avatar = person(3, ScalpStyle::Long { weight: 0.5 }, "none");
    let rig = &avatar.rig;
    let mut pose = Pose::rest(rig);
    pose.rotations[HEAD] = Quat::from_rotation_x(0.6);
    rig.drape(&mut pose);
    let posed = pose.forward(rig);
    // A strand at the front of the face falls away from it, straight down.
    let strand = &rig.tresses[0].strands[0];
    let [one, two] = strand.joints.map(|joint| posed.positions[joint]);
    let rest = strand.joints.map(|joint| rig.joints[joint].position);
    let lean = |way: Vec3| way.z.atan2(-way.y);
    let more = lean(two - one) - lean(rest[1] - rest[0]);
    assert!(more.abs() < 0.2, "it leans {more} with the head");
}
