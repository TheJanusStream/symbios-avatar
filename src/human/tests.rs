//! What a person's joints carry: the jaw, the brows, the mouth's corners, the
//! head and the fingers, each its own skin and nobody else's.

use glam::{Quat, Vec3};

use super::template::{FIRST_DIGIT, Template};
use super::{HEAD, JAW};
use crate::anim::Pose;
use crate::rig::skin::{brow_joints, mouth_corners, turn_corners};
use crate::{Archetype, Avatar, AvatarRecord};

fn people() -> Vec<Avatar> {
    [None, Some(3), Some(8), Some(21)]
        .into_iter()
        .map(|seed| {
            let record = seed.map_or_else(AvatarRecord::default, |seed| {
                AvatarRecord::rolled("Posed", Archetype::default(), seed)
            });
            Avatar::build_for_shape(&record).expect("a person builds")
        })
        .collect()
}

/// How far each point of the body goes in `pose`.
fn travel(avatar: &Avatar, pose: &Pose) -> Vec<Vec3> {
    let body = &avatar.parts.body.positions;
    pose.forward(&avatar.rig)
        .deform(&avatar.rig, body, &avatar.parts.weights)
        .iter()
        .zip(body)
        .map(|(to, from)| *to - *from)
        .collect()
}

/// The top of the skull, by point.
fn crown(avatar: &Avatar) -> usize {
    let height = |at: &usize| avatar.parts.body.positions[*at].y;
    (0..avatar.parts.body.vertex_count())
        .max_by(|a, b| height(a).total_cmp(&height(b)))
        .expect("a body")
}

#[test]
fn an_open_jaw_takes_the_lower_lip_and_nothing_above_the_mouth() {
    let template = Template::get();
    for avatar in people() {
        let mut pose = Pose::rest(&avatar.rig);
        pose.rotations[JAW] = Quat::from_rotation_x(20f32.to_radians());
        let moved = travel(&avatar, &pose);
        let far = |name: &str| moved[template.mark(name)].length() * 1000.0;
        let (low, top) = (far("lip_bottom"), far("lip_top"));
        println!("jaw: lower lip {low:.1} mm, upper {top:.1}");
        assert!(low > 10.0, "the lower lip goes {low} mm with the jaw");
        assert!(top < 0.1 * low, "the upper lip goes {top} mm with the jaw");
        assert!(far("nose_tip") < 1.0 && far("eye_left_in") < 0.5);
        assert!(moved[crown(&avatar)].length() < 1.0e-5);
    }
}

#[test]
fn raised_brows_leave_the_eyes_and_the_crown_alone() {
    let template = Template::get();
    for avatar in people() {
        let brows = brow_joints(&avatar.rig);
        assert_eq!(brows.len(), 2, "one brow joint a side");
        let mut pose = Pose::rest(&avatar.rig);
        for (joint, _) in brows {
            pose.rotations[joint] = Quat::from_rotation_x(-10f32.to_radians());
        }
        let moved = travel(&avatar, &pose);
        let brow = moved[template.mark("brow_left_mid")] * 1000.0;
        let lid = moved[template.mark("eye_left_in")].length() * 1000.0;
        println!("brows: up {:.1} mm, the eye's corner {lid:.2}", brow.y);
        assert!(brow.y > 3.0, "the brow rises {} mm", brow.y);
        assert!(lid < 1.0, "the eye's corner goes {lid} mm with the brow");
        assert!(moved[crown(&avatar)].length() < 1.0e-3);
        assert!(moved[template.mark("mouth_left")].length() < 1.0e-5);
    }
}

#[test]
fn a_smile_draws_both_corners_up_and_nothing_else() {
    let template = Template::get();
    for avatar in people() {
        assert_eq!(mouth_corners(&avatar.rig).len(), 2);
        let mut pose = Pose::rest(&avatar.rig);
        turn_corners(&avatar.rig, &mut pose, 15.0);
        let moved = travel(&avatar, &pose);
        for (corner, out) in [("mouth_left", -1.0), ("mouth_right", 1.0)] {
            let point = template.mark(corner);
            let side = avatar.parts.body.positions[point].x.signum();
            let went = moved[point] * 1000.0;
            println!("smile: {corner} ({out}) goes {went:.1} mm");
            assert!(went.y > 2.0, "{corner} rises {} mm", went.y);
            assert!(went.x * side > 0.0, "{corner} is drawn in by {} mm", went.x);
        }
        for still in ["nose_tip", "lip_top", "brow_left_mid", "eye_left_in"] {
            let went = moved[template.mark(still)].length() * 1000.0;
            assert!(went < 1.0, "a smile takes {still} along by {went} mm");
        }
    }
}

#[test]
fn a_face_turns_with_its_head_and_the_neck_eases_it() {
    let template = Template::get();
    for avatar in people() {
        let turn = Quat::from_rotation_y(30f32.to_radians());
        let mut pose = Pose::rest(&avatar.rig);
        pose.rotations[HEAD] = turn;
        let moved = travel(&avatar, &pose);
        let centre = avatar.rig.joints[HEAD].position;
        let mut neck = 0;
        for (point, place) in template.places.iter().enumerate() {
            let at = avatar.parts.body.positions[point];
            let left = (centre + turn * (at - centre) - at - moved[point]).length();
            // The face, from its cheeks forward: behind them, under the ears,
            // the angle of the jaw eases into the neck.
            if place.head && at.z > centre.z + 0.06 && at.y > centre.y {
                assert!(left < 5.0e-4, "{at} stays {left} m behind the head");
            }
            neck += usize::from(left > 1.0e-3 && moved[point].length() > 1.0e-3);
        }
        assert!(neck > 20, "only {neck} points ease the turn into the neck");
    }
}

#[test]
fn a_finger_holds_nothing_above_the_wrist() {
    for avatar in people() {
        let rig = &avatar.rig;
        let mut held = 0;
        for (at, influences) in avatar
            .parts
            .body
            .positions
            .iter()
            .zip(&avatar.parts.weights.vertices)
        {
            for one in influences.iter().filter(|one| one.weight > 0.0) {
                let joint = one.joint as usize;
                if !(FIRST_DIGIT..FIRST_DIGIT + 40).contains(&joint) {
                    continue;
                }
                held += 1;
                // Down the chain to the palm, and to the wrist under it.
                let mut palm = joint;
                while (FIRST_DIGIT..FIRST_DIGIT + 40).contains(&palm) {
                    palm = rig.joints[palm].parent.expect("a finger grows on a hand");
                }
                let wrist = rig.joints[palm].parent.expect("a hand on an arm");
                let (palm, wrist) = (rig.joints[palm].position, rig.joints[wrist].position);
                let past = (*at - wrist).dot((palm - wrist).normalize());
                assert!(
                    past > 0.0,
                    "joint {joint} holds skin {past} m past the wrist"
                );
            }
        }
        assert!(held > 500, "the fingers hold {held} points");
    }
}
