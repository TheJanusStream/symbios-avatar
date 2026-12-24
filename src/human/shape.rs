//! One person's own figure: the template moved along its directions.

use glam::Vec3;

use super::template::{Cover, FIRST_JAW_CORNER, JOINTS, Lips, MIRROR, Template, mirrored_joint};
use super::{HEAD, template::FIRST_LID};
use crate::det::DetMath;
use crate::plan::{Composites, HumanoidParams};
use crate::record::AvatarRecord;

/// How many years past thirty one step of `age` stands for.
const YEARS: f32 = 34.0;

/// What one step of the record's own fat share is, around its neutral.
const FAT: (f32, f32) = (0.22, 0.085);

/// How many steps of missing muscle and fat together a slender person has.
const SLENDER: f32 = 1.4;

/// What each step past [`SLENDER`] still takes, as a share.
const PAST_SLENDER: f32 = 0.42;

/// The left and the right joints a mouth's corners turn on: the head's pair and
/// the jaw's.
const CORNERS: [(usize, usize); 2] = [(26, 27), (FIRST_JAW_CORNER, FIRST_JAW_CORNER + 1)];

/// How near the midline those may come, in metres.
const BESIDE_MIDLINE: f32 = 0.0015;

/// The least flesh between a tooth and the air in front of it, in metres.
const LIP: f32 = 0.0035;

/// How far behind the skin a front tooth lies at most, in metres.
const FRONT: f32 = 0.012;

/// How many steps shorter than the scans' mean a man's chin is drawn, and how
/// many less deep his eyes lie: the measured mean, seen from a game's camera
/// and under its sun, is all jaw and shaded brow.
const SHORTER_CHIN: f32 = 1.7;
const OPENER_EYES: f32 = 0.35;

/// How strongly a seed's own likeness shows, in standard deviations.
const LIKENESS: f32 = 0.85;

/// How much of the way the lips lie over each other at the least, as a share
/// of how they do on the template.
const SEALED: f32 = 0.7;

/// How far along the mouth one parted place closes what is beside it.
const ALONG: f32 = 0.004;

/// Brings the lips together where a person's own measures left them apart: a
/// mouth at rest is shut, whatever the face.
fn close_lips(points: &mut [Vec3], lips: &Lips) {
    let parted: Vec<(f32, f32)> = lips
        .met
        .iter()
        .filter_map(|&(up, low, over)| {
            let (up, low) = (points[usize::from(up)], points[usize::from(low)]);
            let short = over * SEALED - (low.y - up.y);
            (short > 0.0).then_some((up.x, short))
        })
        .collect();
    if parted.is_empty() {
        return;
    }
    for &(point, share) in &lips.round {
        let own = &mut points[usize::from(point)];
        let near = |&(x, short): &(f32, f32)| {
            let away = (own.x - x) / ALONG;
            short * (-0.5 * away * away).det_exp()
        };
        let short = parted.iter().map(near).fold(0.0, f32::max);
        own.y += 0.5 * short * share;
    }
}

/// A person's points and joints, in metres, standing on the ground.
#[derive(Clone, Debug)]
pub(crate) struct Shaped {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub joints: [Vec3; JOINTS],
    /// The radius of an eye's globe.
    pub globe: f32,
}

/// How a slider answers past its ordinary range.
///
/// Between `-1` and `1` a slider moves a body the way people differ. Past that
/// it grows, so its ends leave the ordinary far behind: a head half as large
/// again, a nose a hand long. The gains are how many times an ordinary step
/// the last one is, less one, at `-3` and at `3`.
#[derive(Clone, Copy)]
struct Reach(f32, f32);

impl Reach {
    /// Kept as it is: a slider whose step already spans what can be built.
    const EVEN: Self = Self(0.0, 0.0);
    /// Proportions, and features that only grow or shrink.
    const FAR: Self = Self(2.2, 3.4);
    /// Features that a face must still close around.
    const SOME: Self = Self(0.8, 1.4);

    fn steps(self, asked: f32) -> f32 {
        let past = ((asked.abs() - 1.0) * 0.5).max(0.0);
        let gain = if asked < 0.0 { self.0 } else { self.1 };
        asked * (1.0 + gain * past * past)
    }
}

/// How much of a man's difference his face shows, of what the measured men's
/// did. On the whole of it a drawn face, whose lower half is larger already,
/// was all jaw and long chin (#571). Provenance: **chosen by render**, over
/// sheets of rolled men.
const MAN_FACE: f32 = 0.55;

/// Whether a joint is the skull's or one of its face's.
fn of_head(joint: usize) -> bool {
    joint == HEAD || (22..29).contains(&joint) || joint >= FIRST_LID
}

/// How much of each point the head carries.
fn on_head(template: &Template) -> &'static [f32] {
    static HELD: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
    HELD.get_or_init(|| {
        let held = |skin: &[crate::rig::Influence; crate::rig::MAX_INFLUENCES]| {
            let of = skin.iter().filter(|one| of_head(usize::from(one.joint)));
            of.map(|one| one.weight).sum::<f32>()
        };
        template.skin[..template.half].iter().map(held).collect()
    })
}

/// How far each slider of the template is pushed for a record, by name.
fn sliders(record: &AvatarRecord, params: &HumanoidParams) -> Vec<(&'static str, f32)> {
    let Composites {
        femininity,
        mass,
        body_fat,
        age,
        ..
    } = record.composites;
    let face = &record.face;
    let eyes = &record.eyes;
    // Little muscle and little fat add up. Past what an ordinary slender person
    // has, each further step takes less, or nothing is left but bone.
    let (mut brawn, mut fat) = (Reach(0.0, 0.7).steps(mass), (body_fat - FAT.0) / FAT.1);
    let lean = -(brawn.min(0.0) + fat.min(0.0));
    if lean > SLENDER {
        let kept = (SLENDER + (lean - SLENDER) * PAST_SLENDER) / lean;
        brawn = if brawn < 0.0 { brawn * kept } else { brawn };
        fat = if fat < 0.0 { fat * kept } else { fat };
    }
    let man = (-femininity).clamp(0.0, 1.0);
    // Some of a face's axes rest at one half and reach from -1 to 2.
    let about = |value: f32| (value - 0.5) * 2.0;
    [
        ("femininity", femininity, Reach::EVEN),
        ("mass", brawn, Reach::EVEN),
        ("fat", fat, Reach::EVEN),
        ("age", age.saturating_sub(30) as f32 / YEARS, Reach::EVEN),
        ("shoulders", params.shoulder_width, Reach(0.6, 2.0)),
        ("hips", params.hip_width, Reach(0.4, 1.6)),
        ("limbs", params.limb_length, Reach(1.2, 2.0)),
        ("neck", params.neck_length, Reach(0.6, 2.4)),
        ("head", params.head_size, Reach::FAR),
        ("head_breadth", params.head_breadth, Reach(1.0, 2.0)),
        ("face_length", params.face_length, Reach(0.6, 1.8)),
        ("ends", params.extremity_size, Reach::FAR),
        ("chest_volume", params.chest_volume, Reach(0.0, 0.8)),
        ("chest_projection", params.chest_projection, Reach(0.0, 0.8)),
        ("chest_lift", params.chest_lift, Reach::EVEN),
        ("chest_spacing", params.chest_spacing, Reach::EVEN),
        ("chest_fullness", params.chest_fullness, Reach::EVEN),
        ("nose", about(face.nose), Reach(0.6, 3.4)),
        ("nose_width", about(face.nose_width), Reach(0.3, 1.6)),
        ("nose_length", face.nose_length, Reach(0.4, 1.4)),
        ("brow_ridge", about(face.brow), Reach(0.4, 1.4)),
        ("brow_height", face.brow_height, Reach(0.0, 0.8)),
        ("lips", about(face.mouth), Reach(0.0, 1.6)),
        ("mouth_width", about(face.mouth_width), Reach::SOME),
        ("ears", about(face.ears), Reach::FAR),
        ("jaw", face.jaw, Reach(0.3, 1.6)),
        ("chin", face.chin, Reach(0.3, 2.0)),
        (
            "chin_length",
            Reach(0.5, 1.8).steps(face.chin_length) - SHORTER_CHIN * man,
            Reach::EVEN,
        ),
        ("cheekbones", face.cheekbones, Reach::SOME),
        ("cheeks", face.cheeks, Reach(0.2, 1.4)),
        ("eye_size", about(eyes.size), Reach(1.2, 1.8)),
        ("eye_spacing", eyes.spacing, Reach(0.2, 0.8)),
        ("eye_depth", eyes.depth - OPENER_EYES * man, Reach::EVEN),
        ("eye_tilt", eyes.tilt, Reach::SOME),
        ("eye_open", (eyes.aperture - 0.8) * 2.0, Reach::EVEN),
        ("style_real", -face.style.min(0.0), Reach::EVEN),
        ("style_drawn", face.style.max(0.0), Reach(0.0, 0.4)),
    ]
    .into_iter()
    .map(|(name, asked, reach)| (name, reach.steps(asked)))
    .collect()
}

/// A draw from the bell curve, the same on every machine: twelve even draws
/// summed, which is as near as a likeness needs.
fn bell(seed: i64, at: u64) -> f32 {
    let mut state = (seed.cast_unsigned() ^ 0x9E37_79B9_7F4A_7C15)
        .wrapping_add(at.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    let mut sum = 0.0f32;
    for _ in 0..12 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        sum += ((mixed ^ (mixed >> 31)) >> 40) as f32 / (1u64 << 24) as f32;
    }
    sum - 6.0
}

impl Shaped {
    /// The figure a record asks for.
    pub fn of(record: &AvatarRecord, params: &HumanoidParams) -> Self {
        let template = Template::get();
        let asked = sliders(record, params);
        let half = template.half;
        let mut points = template.points[..half].to_vec();
        let mut joints = template.joints;
        let mut globe = template.globe;
        let mut likeness = 0;
        for direction in &template.directions {
            let steps = if direction.name.starts_with("like") {
                likeness += 1;
                bell(record.seed, likeness) * LIKENESS * record.face.likeness
            } else {
                asked
                    .iter()
                    .find(|(name, _)| *name == direction.name)
                    .map_or(0.0, |&(_, steps)| steps)
            };
            if steps == 0.0 || !steps.is_finite() {
                continue;
            }
            globe += steps * direction.globe;
            let scale = steps * direction.step;
            for (point, moved) in points.iter_mut().zip(&direction.moves) {
                *point += Vec3::from(moved.map(f32::from)) * scale;
            }
            for (joint, moved) in joints.iter_mut().zip(&direction.joints) {
                *joint += *moved * steps;
            }
            if direction.name == "femininity" && steps < 0.0 {
                // The head goes where the neck under it went, and its face
                // only so far of its own way.
                let kept = (1.0 - MAN_FACE) * steps;
                let whole = direction.joints[HEAD];
                globe -= kept * direction.globe;
                for ((point, moved), &held) in points
                    .iter_mut()
                    .zip(&direction.moves)
                    .zip(on_head(template))
                {
                    let own = Vec3::from(moved.map(f32::from)) * direction.step - whole;
                    *point -= own * (kept * held);
                }
                for joint in (0..JOINTS).filter(|&joint| of_head(joint)) {
                    joints[joint] -= (direction.joints[joint] - whole) * kept;
                }
            }
        }
        points.reserve(template.image_of.len());
        for &source in &template.image_of {
            points.push(points[source as usize] * MIRROR);
        }
        // The likeness is a face's, and a real face's two sides differ; the
        // joints follow the mean of the two.
        let sides = joints;
        for (at, joint) in joints.iter_mut().enumerate() {
            *joint = (*joint + sides[mirrored_joint(at)] * MIRROR) * 0.5;
        }

        close_lips(&mut points, &template.lips);

        // Teeth do not follow the lips and the chin over them, so each row is
        // brought to where they went: as far up or down as they moved, and
        // back until a small mouth or a receding chin covers it again.
        for teeth in &template.teeth {
            let gap = |cover: &Cover| -> Vec3 {
                let of = cover.skin.iter().zip(cover.shares);
                of.map(|(&point, share)| points[usize::from(point)] * share)
                    .sum::<Vec3>()
                    - points[usize::from(cover.tooth)]
            };
            let front = |cover: &&Cover| cover.room < FRONT;
            let count = teeth.covers.iter().filter(front).count().max(1) as f32;
            let moved = teeth
                .covers
                .iter()
                .filter(front)
                .map(|cover| gap(cover).y)
                .sum::<f32>()
                / count;
            let back = teeth.covers.iter().fold(0.0f32, |back, cover| {
                back.max(cover.room.min(LIP) - gap(cover).z)
            });
            for &point in &teeth.points {
                points[usize::from(point)] += Vec3::new(0.0, moved, -back);
            }
        }

        // A corner of the mouth turns about a point near the midline, and in a
        // narrow mouth that would cross it. Its side is how a pose knows it.
        for (left, right) in CORNERS {
            joints[left].x = joints[left].x.max(BESIDE_MIDLINE);
            joints[right].x = joints[right].x.min(-BESIDE_MIDLINE);
        }

        // As tall as the record says, soles on the ground.
        let (low, high) = points
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), point| {
                (low.min(point.y), high.max(point.y))
            });
        let scale = params.height / (high - low).max(f32::EPSILON);
        let place = |point: &mut Vec3| *point = (*point - Vec3::Y * low) * scale;
        points.iter_mut().for_each(place);
        joints.iter_mut().for_each(place);
        let globe = globe * scale;
        let normals = shading(template, &points);
        Self {
            points,
            normals,
            joints,
            globe,
        }
    }

    /// Moves single points, and shades the figure anew.
    pub fn pull(&mut self, template: &Template, moved: &[(usize, Vec3)]) {
        if moved.is_empty() {
            return;
        }
        for &(point, by) in moved {
            self.points[point] += by;
        }
        self.normals = shading(template, &self.points);
    }
}

/// The figure's normals: its own triangles', turned by what the fine scan
/// knows and a reduced mesh does not.
fn shading(template: &Template, points: &[Vec3]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; points.len()];
    for triangle in &template.triangles {
        let [a, b, c] = triangle.map(|corner| template.corners[corner as usize].point as usize);
        let facing = (points[b] - points[a]).cross(points[c] - points[a]);
        for at in [a, b, c] {
            normals[at] += facing;
        }
    }
    normals
        .iter()
        .zip(&template.turn)
        .map(|(normal, turn)| {
            let normal = normal.normalize_or(Vec3::Y);
            (normal + turn.cross(normal)).normalize_or(Vec3::Y)
        })
        .collect()
}
