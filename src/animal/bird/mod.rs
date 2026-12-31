//! Birds.
//!
//! A bird is no four-legged animal stretched: its skin is woven by code along one
//! line from the rump to the beak (`shape`, `body`), so a swan's neck may
//! fold back on itself and nothing has to be cut and shipped. What it shares
//! with every other animal is how it is handed over: one [`Avatar`] with a rig,
//! one skin on one sheet, eyes that blink and look.

mod beak;
mod body;
mod bones;
pub(super) mod coat;
pub mod coats;
mod dress;
mod foot;
pub mod kinds;
mod net;
pub mod page;
mod paint;
mod shape;
pub mod species;
#[cfg(test)]
mod tests;
mod traits;
mod wing;

use glam::Vec3;

use super::Animal;
use super::species::Family;
use crate::anim::winged::plumed;
use crate::avatar::{Avatar, AvatarConfig, AvatarMesh, Budget, MeshKind, Parts};
use crate::face::eye::{BIRD_EYE_RANGE, EyeParams, Eyes, Iris};
use crate::rig::skin::SkinWeights;
use crate::rig::{Outline, Rig, Role, Surface, Twin};
use crate::skeleton::Skeleton;
use crate::uv::UvUnwrap;
use crate::wing::{Aloft, Beak, Gaits};

pub use bones::{ANATOMY, JAW};
use bones::{Joints, LIDS};
pub use dress::{Comb, Spray, Stand};
pub use foot::Toes;
pub use page::Page;
use shape::Shape;

/// How a bird goes on the ground and carries itself in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ways {
    /// How far its head holds still and jumps on with every step, from nought to
    /// one.
    pub bob: f32,
    /// From which Froude number on it hops, or that it never does.
    pub hops: Option<f32>,
    /// How far its neck is stretched in the air: see [`crate::wing::Aloft`].
    pub aloft: f32,
    /// How far it is at home on the water: see [`Gaits::swims`].
    pub swims: f32,
}

/// What a species of bird is beside its height, its eyes and its coats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bird {
    /// Its measures.
    pub page: Page,
    /// How its toes stand.
    pub toes: Toes,
    /// How far down its legs are feathered: nought not at all, one to the ankle,
    /// two to the toes.
    pub trousers: f32,
    /// How it goes and how it flies.
    pub ways: Ways,
    /// Its crest, its train, and whatever else stands off it.
    pub sprays: &'static [Spray],
    /// How many times as long its crest is as its species has it, and its train.
    pub grown: [f32; 2],
    /// Whether a third leg stands between the two: a bird's out of a tale.
    pub third: bool,
    /// Its comb and its wattles.
    pub comb: Option<Comb>,
}

/// How high the crown of a page stands, in trunk lengths.
fn crown(shape: &Shape) -> f32 {
    let [_, from, to] = shape.marks();
    (0..=12)
        .map(|k| shape.at(from + (to - from) * k as f32 / 12.0, 0.0).y)
        .fold(0.0, f32::max)
}

/// The place in the middle of its head and how large that is, for a picture.
#[must_use]
pub fn face(animal: &Animal) -> Option<(Vec3, f32)> {
    let bird = animal.bird?;
    let shape = Shape::of(&bird.page);
    let long = animal.tall / crown(&shape);
    Some((
        shape.head.at(0.0, 0.0, 0.6) * long,
        shape.head.long * (1.0 + bird.page.beak[0]) * long,
    ))
}

/// The bones of a bird.
pub(super) fn skeleton(animal: &Animal, bird: &Bird) -> Skeleton {
    let shape = Shape::of(&bird.page);
    let arm = wing::arm(&wing::wing(&bird.page, &shape));
    bones::skeleton(&bird.page, &shape, &arm, animal.tall / crown(&shape))
}

/// Builds a bird.
pub(super) fn stand(animal: &Animal, bird: &Bird, config: &AvatarConfig) -> Option<Avatar> {
    let page = &bird.page;
    let shape = Shape::of(page);
    let long = animal.tall / crown(&shape);
    let wing = wing::wing(page, &shape);
    let arm = wing::arm(&wing);
    let mut rig = Rig::from_skeleton(&bones::skeleton(page, &shape, &arm, long)).ok()?;
    let joints = Joints::of(&rig)?;
    let mut eyes = eyes(animal, page, &shape, &rig, joints.head, long);
    eyes.rig(&mut rig);
    debug_assert_eq!(eyes.left.upper_joint, Some(LIDS));
    let hinge = shape.head.at(0.0, -0.12, 0.45) * long;
    let jaw = rig.attach(joints.head, hinge, Role::Facial)?;
    debug_assert_eq!(jaw, JAW);
    let mut pairs = across(&rig);
    let balls = [joints.leg[3], usize::from(pairs[joints.leg[3]])];
    let toes = foot::hang(&mut rig, page, bird.toes, balls, long, &mut pairs)?;

    let hung = wing::hang(&mut rig, &wing, page, &shape, long, &mut pairs)?;
    let sprays = dress::laid(&shape, bird.sprays, bird.grown);
    let holds = body::Holds::of(page, &shape, &joints);
    let mut shown = Vec::new();
    let dressed = sprays
        .iter()
        .map(|own| own.hang(&mut rig, &holds, &shape, long, &mut pairs, &mut shown))
        .collect::<Option<Vec<_>>>()?;
    let third = bird
        .third
        .then(|| third_leg(&mut rig, &joints, &toes, page, long, &mut pairs))
        .flatten();
    let tip_from = rig.joints[joints.head].position;
    let gape = beak::Gape::of(page, &shape);
    let tip = gape.at(1.0).0 * long - tip_from;
    let pecks = plumed::pecks_at(tip);
    let bend = beak::bend(&gape, |at| pecks * at) * long - tip_from;
    if let Some(wings) = &mut rig.wings {
        wings.shown = shown;
        wings.gaits = Gaits {
            bob: bird.ways.bob,
            hops_from: bird.ways.hops,
            swims: bird.ways.swims,
        };
        wings.aloft = Some(Aloft {
            neck: bird.ways.aloft,
            tail: hung.rises,
        });
        wings.beak = Some(Beak { jaw, tip, bend });
    }

    let mut net = net::Net::default();
    body::weave(&mut net, page, &shape, &joints);
    beak::weave(&mut net, page, &shape, joints.head);
    foot::weave(&mut net, page, bird.toes, joints.leg[3], &toes);
    let bare = net.clone();
    wing::weave(&mut net, &wing, page, &shape, &joints, &hung);
    for (own, joints) in sprays.iter().zip(&dressed) {
        own.weave(&mut net, joints);
    }
    if let Some(comb) = &bird.comb {
        dress::weave_comb(&mut net, comb, page, &shape, joints.head);
    }
    let sheet = paint::paint(
        animal,
        bird,
        &shape,
        &wing::sides(&wing, &shape),
        &net,
        config.atlas.max(1),
    );
    let finish = |mut net: net::Net| {
        net.mirror(&pairs);
        net.shade();
        net
    };
    // What the game takes for its body has no feathers standing off it.
    let (bare, net) = (finish(bare), finish(net));
    let net = match &third {
        Some(of) => {
            let mut net = net;
            net.again(
                &[net::Part::Leg, net::Part::Toe],
                THIRD - Vec3::X * page.leg[3][2],
                of,
            );
            net
        }
        None => net,
    };

    let body = bare.shape(long);
    let weights = SkinWeights {
        vertices: bare.points.iter().map(|own| own.hold).collect(),
    };
    rig.outline = Some(Outline::measure(&body, &weights));
    let surface = Surface::measure(&body, &rig);
    let zones = weights.zone_map(&body, &rig);
    let mut avatar = Avatar {
        rig,
        meshes: vec![AvatarMesh {
            kind: MeshKind::Skin,
            mesh: net.drawn(long),
        }],
        skin: sheet,
        cloth: None,
        finish: None,
        budget: Budget::default(),
        far_hair: None,
        far_body: None,
        pelt: None,
        parts: Parts {
            body,
            weights,
            zones,
            unwrap: UvUnwrap::default(),
            surface,
            eyes: Some(eyes),
            beside: None,
        },
    };
    avatar.budget = avatar.measure();
    Some(avatar)
}

/// Where a third leg stands beside the middle between the two.
const THIRD: Vec3 = Vec3::new(0.0, 0.0, -0.07);

/// Hangs a third leg's joints on the rig, each the twin of one of the left leg's,
/// so it steps with that one. Says which became which.
fn third_leg(
    rig: &mut Rig,
    joints: &Joints,
    toes: &[[usize; 3]],
    page: &Page,
    long: f32,
    pairs: &mut Vec<u16>,
) -> Option<Vec<(u16, u16)>> {
    let off = (THIRD - Vec3::X * page.leg[3][2]) * long;
    let mut of: Vec<(u16, u16)> = Vec::new();
    for joint in joints.leg.into_iter().chain(toes.iter().flatten().copied()) {
        let hung = rig.joints[joint].parent?;
        let above = of
            .iter()
            .find(|own| usize::from(own.0) == hung)
            .map_or(hung, |own| usize::from(own.1));
        let at = rig.joints[joint].position + off;
        let own = rig.attach(above, at, Role::Helper)?;
        rig.joints[own].radius = rig.joints[joint].radius;
        rig.joints[own].marker = true;
        rig.twins.push(Twin {
            joint: own,
            of: joint,
            turn: glam::Quat::IDENTITY,
        });
        pairs.push(own as u16);
        of.push((joint as u16, own as u16));
    }
    Some(of)
}

/// The joint across from each of the skeleton's, the eyes' and the beak's.
fn across(rig: &Rig) -> Vec<u16> {
    let twin = |joint: usize| {
        let own = &rig.joints[joint];
        let at = Vec3::new(-own.position.x, own.position.y, own.position.z);
        let far = |other: &usize| rig.joints[*other].position.distance_squared(at);
        (0..LIDS)
            .filter(|&other| own.position.x == 0.0 || rig.joints[other].position.x != 0.0)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .unwrap_or(joint)
    };
    (0..rig.len())
        .map(|joint| {
            let own = match joint {
                _ if joint < LIDS && rig.joints[joint].position.x == 0.0 => joint,
                _ if joint < LIDS => twin(joint),
                // Both lids of one eye, then both of the other; then the globes.
                _ if joint < LIDS + 2 => joint + 2,
                _ if joint < LIDS + 4 => joint - 2,
                _ if joint < JAW => LIDS + 4 + (joint - LIDS + 1) % 2,
                _ => joint,
            };
            own as u16
        })
        .collect()
}

fn eyes(animal: &Animal, page: &Page, shape: &Shape, rig: &Rig, head: usize, long: f32) -> Eyes {
    let own = body::Eye::of(page, shape);
    let origin = rig.joints[head].position;
    let at = own.at * long;
    let [inner, outer] = animal.iris;
    let params = EyeParams {
        inner,
        outer,
        ring: outer.map(|channel| channel * 0.25),
        ..EyeParams::default()
    };
    // An owl's barely turn, another bird's a little: the head does the looking.
    let owl = animal.family == Family::Owls;
    let mut eyes = Eyes::turned(
        head,
        [at - origin, Vec3::new(-at.x, at.y, at.z) - origin],
        [1.0, -1.0].map(|side| body::gaze(page, shape, side)),
        own.radius * long,
        body::SWING,
        Iris::animal(animal.pupil),
        &params,
    );
    eyes.range = Some(BIRD_EYE_RANGE[usize::from(!owl)]);
    eyes
}
