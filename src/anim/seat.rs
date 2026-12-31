//! A person on a seat: a bench, a chair, the edge of a wall.
//!
//! [`super::gesture::sit`] sits a body down where it stands, one thigh lower with
//! its feet out ahead, which is right for the ground and for no piece of furniture:
//! a bench is as high as it is, and behind whoever sits down on it. Here the feet
//! stay where they stand and the rest of the body goes to the seat: back and down,
//! the trunk leaning ahead over the feet on the way as anybody's does, the hands to
//! the thighs at the end of it.
//!
//! So whoever sits stands before the seat all the while as far as anything else can
//! tell, [`Sit::BEFORE`] metres ahead of the middle of its board with their back to
//! it, and gets up by the same way.

use glam::Vec3;

use super::person::{self, LEGS, SIDES, Trunk};
use super::pose::Pose;
use crate::det::{DetMath, Rot};
use crate::rig::Rig;

/// How far the trunk leans over the feet half way down (rad).
const LEANS: f32 = 0.62;
/// How far it leans back once it is there (rad).
const RESTS: f32 = 0.09;
/// How far the knees of somebody sitting are apart from straight ahead (rad).
const KNEES: f32 = 0.13;
/// How much of a leg's length bears a foot that has come to the ground; past it
/// the seat is too high and the feet hang.
const BEARS: f32 = 0.93;
/// How far the toes of a foot that hangs are down (rad).
const TOES: f32 = 0.4;
/// The share of lying down that is spent sitting down first.
const EDGE: f32 = 0.42;

/// How one person sits on a seat of some height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sit {
    /// How high the hips' joints stand over the ground (m).
    hips: f32,
    /// How far the seat is behind the feet (m).
    back: f32,
}

impl Sit {
    /// How far before the middle of a seat's board one stands to sit down on it (m),
    /// at the size people are.
    pub const BEFORE: f32 = 0.46;

    /// How `rig` sits on a board `height` over the ground it stands on, `back` behind
    /// its feet, both in the body's own metres. `None` for whoever is no person.
    #[must_use]
    pub fn on(rig: &Rig, height: f32, back: f32) -> Option<Self> {
        let build = rig.build?;
        // What there is of somebody between the board and the joints of the hips.
        let under = (0.150 + 0.04 * build.heft) * rig.extent() / 1.74;
        Some(Self {
            hips: height + under,
            back,
        })
    }

    /// Sits down over `pose`, `through` of the way: `0` stood, `1` sat. The way there
    /// is eased here, so that a caller counts seconds.
    pub fn lay(&self, rig: &Rig, pose: &mut Pose, through: f32) {
        self.settle(rig, pose, through, 1.0);
    }

    /// [`Self::lay`], the hands `thighs` of the way to the thighs.
    fn settle(&self, rig: &Rig, pose: &mut Pose, through: f32, thighs: f32) {
        let through = through.clamp(0.0, 1.0);
        if through <= 0.0 || !pose.fits(rig) {
            return;
        }
        let legs = LEGS.map(|leg| rig.limb_chain(leg));
        let [Some(left), Some(right)] = legs else {
            return;
        };
        let stood = pose.forward(rig);
        let middle = |at: &[Vec3]| 0.5 * (at[left[0]] + at[right[0]]);
        let was = middle(&stood.positions);

        // Bent ahead while the weight is over the feet, upright once it is on the
        // seat; the hips lead and go back before they go down.
        let sat = person::ease(through);
        let behind = person::ease(through * 1.25);
        let swing = (through * std::f32::consts::PI).det_sin();
        let lean = LEANS * swing * swing - RESTS * sat;
        let trunk = Trunk {
            hips: Rot::x(0.55 * lean),
            chest: Rot::x(lean),
            // Whoever sits down looks ahead.
            head: Rot::x(0.4 * lean),
            ..Trunk::default()
        };
        if trunk.apply(rig, pose).is_none() {
            return;
        }
        let there = Vec3::new(
            was.x,
            was.y + (self.hips - was.y) * sat,
            was.z - self.back * behind,
        );
        pose.translation += there - middle(&pose.forward(rig).positions);

        let posed = pose.forward(rig);
        for (at, chain) in [left, right].into_iter().enumerate() {
            let [hip, knee, ankle] = chain;
            let [thigh, shank] = [[hip, knee], [knee, ankle]]
                .map(|[from, to]| rig.joints[from].position.distance(rig.joints[to].position));
            let from = posed.positions[hip];
            let mut goal = stood.positions[ankle];
            // On a seat too high for the legs that hang from it the feet do not get
            // down: the shins hang from the knees, a little ahead.
            let short = from.distance(goal) / ((thigh + shank) * BEARS);
            let mut hangs = 0.0;
            if self.hips > shank + stood.positions[ankle].y && short > 1.0 {
                let loose = from + Vec3::new(0.0, -0.98 * shank, 0.94 * thigh + 0.12 * shank);
                hangs = sat * person::ease((short - 1.0) / 0.12);
                goal = goal.lerp(Vec3::new(goal.x, loose.y.max(goal.y), loose.z), hangs);
            }
            let front = Rot::y(KNEES * SIDES[at] * sat) * Vec3::Z;
            person::bend_leg(rig, pose, chain, goal, front, thigh + shank, 0.0);
            let holds = pose.forward_to(rig, &[knee]).rotations[knee];
            pose.rotations[ankle] = holds.inverse() * Rot::x(TOES * hangs) * stood.rotations[ankle];
        }
        super::hands::on_thighs(rig, pose, thighs * person::ease(through * 1.6 - 0.6));
    }
}

/// How one person lies down on something that is as long as they are: a bed, a
/// lounger on the beach.
///
/// **From the side of it, as anybody does**: they stand beside it with their back to
/// it, sit down on its edge, and turn and go back as their legs come up. A bed's
/// foot may have a board to it, and its head has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lie {
    edge: Sit,
    /// How high the board is, and how far its middle line behind the feet (m).
    height: f32,
    across: f32,
    /// Whose hand the head comes to lie at: `1` the right, `-1` the left.
    head: f32,
}

impl Lie {
    /// How `rig` lies down on what is `height` over the ground, its middle line
    /// `across` behind the feet and its head to the right of whoever stands there, or
    /// to the left. `None` for whoever is no person.
    #[must_use]
    pub fn on(rig: &Rig, height: f32, across: f32, right: bool) -> Option<Self> {
        Some(Self {
            edge: Sit::on(rig, height, Sit::BEFORE.min(across))?,
            height,
            across,
            head: if right { 1.0 } else { -1.0 },
        })
    }

    /// Lies down over `pose`, `through` of the way, as [`Sit::lay`] does.
    pub fn lay(&self, rig: &Rig, pose: &mut Pose, through: f32) {
        let through = through.clamp(0.0, 1.0);
        let lies = ((through - EDGE) / (1.0 - EDGE)).max(0.0);
        self.edge
            .settle(rig, pose, through / EDGE, 1.0 - person::ease(lies * 2.0));
        let legs = LEGS.map(|leg| rig.limb_chain(leg));
        let ([Some(left), Some(right)], true) = (legs, lies > 0.0 && pose.fits(rig)) else {
            return;
        };
        let Some(root) = rig.joints.iter().position(|joint| joint.parent.is_none()) else {
            return;
        };
        let tall = rig.extent() / 1.74;
        let sat = pose.forward(rig);
        let middle = |at: &[Vec3]| 0.5 * (at[left[0]] + at[right[0]]);
        let was = middle(&sat.positions);
        let round = person::ease(lies * 1.25);
        let back = person::ease(lies * 1.1);
        let quarter = std::f32::consts::FRAC_PI_2;
        let turned = Rot::y(self.head * quarter * round) * Rot::x(-quarter * back);
        pose.rotations[root] = turned * pose.rotations[root];
        // What there is of somebody lying between the board and the hips' joints.
        let there = Vec3::new(0.0, self.height + 0.115 * tall, -self.across);
        let hips = was.lerp(there, back);
        pose.translation += hips - middle(&pose.forward(rig).positions);

        let posed = pose.forward(rig);
        // The way the legs come to lie, and which way their knees bend on it.
        let along = Rot::y(self.head * quarter * round) * Vec3::Z;
        for (at, chain) in [left, right].into_iter().enumerate() {
            let [hip, knee, ankle] = chain;
            let [thigh, shank] = [[hip, knee], [knee, ankle]]
                .map(|[from, to]| rig.joints[from].position.distance(rig.joints[to].position));
            let long = (thigh + shank) * 0.985;
            let apart = (Rot::y(self.head * quarter) * Vec3::X) * (SIDES[at] * 0.05 * tall);
            let laid = posed.positions[hip]
                + Rot::y(self.head * quarter) * Vec3::Z * long
                + apart
                + Vec3::Y * (self.height + 0.06 * tall - posed.positions[hip].y);
            // Up over the edge, one after the other, and out.
            let own = person::ease((lies * 1.35 - 0.2 * at as f32).clamp(0.0, 1.0));
            let mut goal = sat.positions[ankle].lerp(laid, own);
            goal.y += 0.16 * tall * (own * std::f32::consts::PI).det_sin();
            let front = along.lerp(Vec3::Y, own).normalize_or(Vec3::Y);
            person::bend_leg(rig, pose, chain, goal, front, thigh + shank, 0.0);
            let holds = pose.forward_to(rig, &[knee]).rotations[knee];
            let lying = Rot::y(self.head * quarter + 0.25 * SIDES[at])
                * Rot::x(-quarter * 0.86)
                * sat.rotations[ankle];
            pose.rotations[ankle] =
                holds.inverse() * crate::det::slerp(sat.rotations[ankle], lying, own);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::BodyPlan;
    use crate::{Archetype, Avatar, AvatarConfig, AvatarRecord, Composites};

    fn people() -> Vec<Rig> {
        let config = AvatarConfig {
            atlas: 64,
            dressed: false,
            ..AvatarConfig::default()
        };
        (0..16)
            .map(|seed| {
                let mut record = AvatarRecord::rolled("Person", Archetype::default(), seed);
                if let Archetype::Humanoid(params) = &mut record.archetype {
                    params.height = 1.45 + 0.04 * seed as f32;
                    params.limb_length = [0.94, 1.0, 1.06][seed as usize % 3];
                }
                let avatar = Avatar::build_with(&record, &config).expect("it builds");
                avatar.rig.clone()
            })
            .collect()
    }

    fn hips(rig: &Rig, at: &[Vec3]) -> Vec3 {
        let hip = |leg| at[rig.limb_chain(leg).expect("a leg")[0]];
        0.5 * (hip(LEGS[0]) + hip(LEGS[1]))
    }

    /// Whoever sits down has their hips over the board, and their feet where they
    /// stood for as long as the legs get down to the ground.
    #[test]
    fn the_hips_come_to_the_board_and_the_feet_stay() {
        for (who, rig) in people().iter().enumerate() {
            let tall = rig.extent() / 1.74;
            for height in [0.32, 0.45, 0.6].map(|height| height * tall) {
                let back = Sit::BEFORE * tall;
                let sit = Sit::on(rig, height, back).expect("a person");
                let stood = Pose::rest(rig).forward(rig);
                let was = hips(rig, &stood.positions);
                for through in [0.0, 0.3, 0.6, 1.0] {
                    let mut pose = Pose::rest(rig);
                    sit.lay(rig, &mut pose, through);
                    let posed = pose.forward(rig);
                    assert!(posed.positions.iter().all(|at| at.is_finite()), "{who}");
                    if height < 0.5 * tall {
                        for leg in LEGS {
                            let foot = rig.limb_chain(leg).expect("a leg")[2];
                            let off = posed.positions[foot].distance(stood.positions[foot]);
                            assert!(off < 0.03, "{who} at {height}, {through}: {off}");
                        }
                    }
                    if through >= 1.0 {
                        let at = hips(rig, &posed.positions);
                        assert!((at.y - height - 0.17 * tall).abs() < 0.03 * tall, "{who}");
                        assert!((was.z - at.z - back).abs() < 0.01, "{who}: {}", at.z);
                    }
                }
            }
        }
    }

    /// Nobody jumps on the way down, to a bench or into a bed: a joint goes no faster
    /// than an arm that is swung.
    #[test]
    fn nobody_jumps_on_the_way_down() {
        for (who, rig) in people().iter().enumerate() {
            let sit = Sit::on(rig, 0.45, Sit::BEFORE).expect("a person");
            let lie = Lie::on(rig, 0.5, 0.66, who % 2 == 0).expect("a person");
            let mut last: [Option<Vec<Vec3>>; 2] = [None, None];
            for k in 0..=200 {
                let through = k as f32 / 200.0;
                for (which, last) in last.iter_mut().enumerate() {
                    let mut pose = Pose::rest(rig);
                    if which == 0 {
                        sit.lay(rig, &mut pose, through);
                    } else {
                        lie.lay(rig, &mut pose, through);
                    }
                    let now = pose.forward(rig).positions;
                    if let Some(last) = last {
                        let step = now
                            .iter()
                            .zip(last.iter())
                            .map(|(a, b)| a.distance(*b))
                            .fold(0.0, f32::max);
                        assert!(step < 0.06, "{who}: {step} at {through} of {which}");
                    }
                    *last = Some(now);
                }
            }
        }
    }

    /// Whoever lies is level, on the board, and their head at the side it was said.
    #[test]
    fn whoever_lies_down_lies_level() {
        for (who, rig) in people().iter().enumerate() {
            for (right, side) in [(true, -1.0), (false, 1.0)] {
                let lie = Lie::on(rig, 0.5, 0.66, right).expect("a person");
                let mut pose = Pose::rest(rig);
                lie.lay(rig, &mut pose, 1.0);
                let posed = pose.forward(rig);
                let hips = hips(rig, &posed.positions);
                let (low, high) = posed
                    .positions
                    .iter()
                    .fold((f32::MAX, f32::MIN), |(low, high), at| {
                        (low.min(at.y), high.max(at.y))
                    });
                assert!(low > 0.45 && high < 0.95, "{who}: {low} to {high}");
                let head = posed
                    .positions
                    .iter()
                    .map(|at| (at.x - hips.x) * side)
                    .fold(f32::MIN, f32::max);
                let feet = LEGS.map(|leg| {
                    let foot = rig.limb_chain(leg).expect("a leg")[2];
                    (posed.positions[foot].x - hips.x) * side
                });
                assert!(head > 0.4, "{who}: {head}");
                assert!(feet.iter().all(|foot| *foot < -0.5), "{who}: {feet:?}");
            }
        }
    }

    /// No animal sits on a bench.
    #[test]
    fn a_cow_has_no_seat() {
        let cow = crate::animal::named("cow");
        let rig = Rig::from_skeleton(&cow.skeleton(&Composites::default())).expect("rigs");
        assert_eq!(Sit::on(&rig, 0.45, 0.5), None);
        assert_eq!(Lie::on(&rig, 0.45, 0.6, true), None);
    }
}
