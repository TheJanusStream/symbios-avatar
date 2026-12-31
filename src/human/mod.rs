//! People, built from a measured figure.
//!
//! A beast is grown from a cage its plan declares. A person is not: a human
//! body and face are what everybody can judge, and they come from a statistical
//! model of real scans - Google's GNM, see `assets/NOTICE-GNM.md` - reduced
//! to a game mesh, styled, and turned into sliders ([`template`]). What the record
//! asks for is a weighted sum of those ([`shape`]), standing on the same rig
//! every clip and every solver of this crate already drives.

pub(crate) mod extras;
pub(crate) use extras::whole as thin_whole;
pub(crate) mod hair;
pub(crate) mod hat;
pub(crate) mod marks;
pub(crate) mod paint;
mod seats;
pub(crate) mod shape;
pub(crate) mod template;
#[cfg(test)]
mod tests;
mod wardrobe;
mod wear;

use glam::Vec3;

use crate::avatar::{Avatar, AvatarConfig, AvatarMesh, Budget, MeshKind, Parts};
use crate::det::{DetMath, Rot};
use crate::face::Eyes;
use crate::mesh::{PolyMesh, VertexSkin};
use crate::plan::HumanoidParams;
use crate::record::AvatarRecord;
use crate::rig::{Build, Rig, Role, SkinWeights, Surface};
use crate::texture::shade::srgb;
use crate::uv::UvUnwrap;
use shape::Shaped;
use template::{FIRST_DIGIT, FIRST_JAW_CORNER, FIRST_LID, Template};

/// Builds a person.
pub(crate) fn build(
    record: &AvatarRecord,
    params: &HumanoidParams,
    config: &AvatarConfig,
) -> Option<Avatar> {
    let template = Template::get();
    let mut shaped = Shaped::of(record, params);
    extras::bend(&record.extras, &mut shaped);
    let outfit = config
        .dressed
        .then(|| extras::fitted(&record.extras, &record.outfit))
        .map(|mut outfit| {
            // What the application hangs on the head is worn instead.
            if config.hat.is_some() {
                outfit.head.style = crate::dress::NONE.to_owned();
            }
            outfit
        });
    let outfit = outfit.as_ref();
    if let Some(outfit) = outfit {
        wear::stand(outfit, &mut shaped);
    }
    // Shoes raise whoever stands in them.
    let lift = outfit.map_or(0.0, |outfit| wear::lift(outfit, &shaped));
    shaped
        .points
        .iter_mut()
        .chain(&mut shaped.joints)
        .for_each(|at| at.y += lift);
    let mut rig = rig(record, &shaped)?;
    rig.arm_drop = arm_drop(&shaped, template);
    rig.build = Some(build_of(record, &shaped, template));
    let mut eyes = eyes(record, &shaped, &rig, template);
    eyes.rig(&mut rig);
    if let Some(build) = &mut rig.build {
        build.eyes = (eyes.left.pivot + eyes.right.pivot) * 0.5;
    }
    for side in 0..2 {
        let corner = rig.attach(JAW, shaped.joints[FIRST_JAW_CORNER + side], Role::Deform)?;
        rig.joints[corner].marker = true;
    }
    debug_assert_eq!(rig.len(), template::JOINTS);

    let complexion = config.complexion.unwrap_or(record.skin);
    let own = marks::Coat::hide_of(&record.extras);
    let tone = own.map_or_else(|| paint::tone(&complexion), |hide| hide.tone);
    // Dressed first: some pieces are strapped on over the clothes.
    let mut dress = outfit.and_then(|outfit| wear::dress(outfit, &shaped, config.atlas));
    if let Some(dress) = &mut dress {
        dress.hang(&mut rig, &shaped);
    }
    let over = dress.as_ref().map(|dress| &dress.over[..]);
    let worn = extras::grow(&record.extras, &shaped, &mut rig, srgb(tone), over);
    shaped.pull(template, &worn.moved);
    rig.moving.clone_from(&worn.moving);
    let (more, finish) = worn.drawn();
    let starts = worn.starts;
    for (eye, replaced) in [&mut eyes.left, &mut eyes.right].into_iter().zip(worn.eyes) {
        if replaced {
            eye.globe = PolyMesh::new();
        }
    }

    let body = PolyMesh {
        positions: shaped.points.clone(),
        faces: template
            .triangles
            .iter()
            .map(|corners| {
                corners
                    .map(|corner| u32::from(template.corners[corner as usize].point))
                    .to_vec()
            })
            .collect(),
        ..PolyMesh::default()
    };
    let weights = SkinWeights {
        vertices: template.skin.clone(),
    };
    let mut surface = Surface::measure(&body, &rig);
    let zones = weights.zone_map(&body, &rig);
    let hair = config.hair.as_ref().unwrap_or(&record.hair);
    let veiled = outfit.is_some_and(|outfit| wear::veils(&outfit.head.style));
    let hair = &*extras::shorn(&record.extras, veiled, hair);
    let skin = paint::paint(
        &complexion,
        &record.composites,
        hair,
        &record.extras,
        outfit.is_some_and(wear::bares_neck),
        config.atlas.max(1),
    );
    let over = dress.as_ref().map(|dress| &dress.over[..]);
    let around = hair::Around {
        pieces: &more,
        over,
        hat: config.hat,
        worn: dress.as_ref().and_then(|dress| dress.hat.as_ref()),
    };
    let mut locks = hair::grow(hair, &shaped, around, config.far_hair);
    locks.hang(&mut rig, &shaped, over);
    let mut hidden = worn.hidden;
    let (mut clothes, mut cloth) = (None, None);
    if let Some(dress) = dress {
        hidden.extend((0..dress.hidden.len()).filter(|&point| dress.hidden[point]));
        clothes = Some(AvatarMesh {
            kind: MeshKind::Cloth,
            mesh: dress.mesh,
        });
        cloth = Some(dress.cloth);
    }
    surface.seats = seats::measure(&rig, &body, clothes.as_ref().map(|clothes| &clothes.mesh));
    let mut avatar = Avatar {
        rig,
        meshes: std::iter::once(skin_mesh(template, &shaped, &hidden))
            .chain(clothes)
            .chain(locks.near)
            .chain(more)
            .collect(),
        skin,
        cloth,
        finish,
        budget: Budget::default(),
        far_hair: locks.far,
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
    // Whatever is asked for, there is an end to what is drawn.
    let over = avatar.budget.tris.saturating_sub(extras::CEILING);
    if over > 0 {
        extras::thin(&mut avatar.meshes, &starts, over);
        avatar.budget = avatar.measure();
    }
    crate::anim::winged::person::fledge(&mut avatar, params.height);
    Some(avatar)
}

/// The rig every clip and solver of this crate drives, standing in this
/// person's own joints.
fn rig(record: &AvatarRecord, shaped: &Shaped) -> Option<Rig> {
    let mut rig = Rig::from_skeleton(&record.skeleton()).ok()?;
    if rig.len() != FIRST_DIGIT {
        return None;
    }
    for (joint, &at) in rig.joints.iter_mut().zip(&shaped.joints) {
        joint.position = at;
    }
    // Five digits of four joints on each hand, the left hand's first, each
    // chain from its knuckle out.
    for (hand, first) in [(HANDS[0], FIRST_DIGIT), (HANDS[1], FIRST_DIGIT + 20)] {
        for digit in 0..5 {
            let mut parent = hand;
            for link in 0..4 {
                parent =
                    rig.attach(parent, shaped.joints[first + digit * 4 + link], Role::Digit)?;
            }
        }
    }
    Some(rig)
}

/// The joints the left and the right hand's fingers hang from.
const HANDS: [usize; 2] = [36, 35];

/// The left arm's joints: shoulder, elbow and wrist.
const ARM: [usize; 3] = [17, 29, 34];

/// How far off plumb an arm hangs beside a body that leaves it room, in
/// radians.
const PLUMB: f32 = 0.075;

/// The air between a hanging forearm and the hip beside it, as a share of
/// height.
const BESIDE: f32 = 0.006;

/// How far an upper arm may press into the chest beside it, as a share of
/// height: flesh gives, and a heavy person's arms rest on their sides.
const PRESSED: f32 = 0.040;

/// How far this person's arms drop to hang at the sides: to nearly plumb, or
/// until the forearm or the hand comes near the hip, the belly or the thigh.
fn arm_drop(shaped: &Shaped, template: &Template) -> f32 {
    /// How many bands the body's outline is read in, from the soles up.
    const BANDS: usize = 96;
    let [shoulder, elbow, wrist] = ARM.map(|joint| shaped.joints[joint]);
    let tall = shaped.points.iter().fold(0.0f32, |tall, at| tall.max(at.y));
    let band = |y: f32| ((y / tall * BANDS as f32) as usize).min(BANDS - 1);
    let held = |skin: &VertexSkin| -> f32 {
        let of = |joint: u16| {
            let joint = usize::from(joint);
            joint == HANDS[0]
                || (FIRST_DIGIT..FIRST_DIGIT + 20).contains(&joint)
                || ARM.contains(&joint)
        };
        skin.iter()
            .filter(|influence| of(influence.joint))
            .map(|influence| influence.weight)
            .sum()
    };
    let mut outline = [0.0f32; BANDS];
    let mut arm = Vec::new();
    let upper = shoulder.distance(elbow);
    for (point, skin) in shaped.points.iter().zip(&template.skin) {
        if point.x <= 0.0 {
            continue;
        }
        let share = held(skin);
        if share > 0.5 {
            let along = point.distance(shoulder) / upper;
            if along > 0.5 {
                let give = ((1.45 - along) * 1.3).clamp(0.0, 1.0);
                arm.push((*point - shoulder, BESIDE - (BESIDE + PRESSED) * give));
            }
        } else if share < 0.01 {
            let at = band(point.y);
            outline[at] = outline[at].max(point.x);
        }
    }
    let run = wrist - shoulder;
    let most = (run.x.det_atan2(-run.y) - PLUMB).max(0.0);
    let clears = |drop: f32| {
        let turn = Rot::z(-drop);
        arm.iter().all(|&(at, room)| {
            let at = shoulder + turn * at;
            at.x >= outline[band(at.y.max(0.0))] + room * tall
        })
    };
    if clears(most) {
        return most;
    }
    let (mut free, mut stuck) = (0.0, most);
    for _ in 0..10 {
        let middle = (free + stuck) * 0.5;
        if clears(middle) {
            free = middle;
        } else {
            stuck = middle;
        }
    }
    free
}

/// The joint the jaw swings on.
pub(crate) const JAW: usize = 23;

/// The left ankle, whose skin the whole foot is, and the ball's joint.
const FOOT: [usize; 2] = [9, 21];

/// What this person's own build asks of the way they stand and move.
fn build_of(record: &AvatarRecord, shaped: &Shaped, template: &Template) -> Build {
    let composites = &record.composites;
    let ankle = shaped.joints[FOOT[0]];
    let (mut heel, mut instep) = (0.0f32, 0.0f32);
    for (point, skin) in shaped.points.iter().zip(&template.skin) {
        let held = |influence: &crate::rig::Influence| {
            FOOT.contains(&usize::from(influence.joint)) && influence.weight > 0.5
        };
        if point.x > 0.0 && skin.iter().any(held) {
            heel = heel.max(ankle.z - point.z);
            instep = instep.max(ankle.x - point.x);
        }
    }
    Build {
        femininity: composites.femininity.clamp(-1.0, 1.0),
        heft: ((composites.body_fat - 0.27) / 0.18).clamp(0.0, 1.0),
        heel,
        instep,
        eyes: Vec3::ZERO,
    }
}

/// The joint a skull is.
pub(crate) const HEAD: usize = 15;

fn eyes(record: &AvatarRecord, shaped: &Shaped, rig: &Rig, template: &Template) -> Eyes {
    let head = rig.joints[HEAD].position;
    let at = |joint: usize| -> Vec3 { shaped.joints[joint] - head };
    Eyes::set(
        HEAD,
        [at(FIRST_LID), at(FIRST_LID + 2)],
        shaped.globe,
        template.swing,
        &record.eyes,
    )
}

/// The skin as it is drawn: a vertex per corner, so a seam may carry two
/// places in the atlas, shaded across it as one surface. A triangle whose
/// three points are all `hidden` is left out.
fn skin_mesh(template: &Template, shaped: &Shaped, hidden: &[usize]) -> AvatarMesh {
    let of = |corner: &template::Corner| corner.point as usize;
    let mut gone = vec![false; shaped.points.len()];
    for &point in hidden {
        gone[point] = true;
    }
    let shown = |triangle: &&[u32; 3]| {
        !triangle
            .iter()
            .all(|&corner| gone[of(&template.corners[corner as usize])])
    };
    let mut faces: Vec<Vec<u32>> = template
        .triangles
        .iter()
        .filter(shown)
        .map(|triangle| triangle.to_vec())
        .collect();
    // Only the corners something draws, in their own order.
    let mut place = vec![u32::MAX; template.corners.len()];
    for &corner in faces.iter().flatten() {
        place[corner as usize] = 0;
    }
    let mut corners = Vec::with_capacity(template.corners.len());
    for (corner, place) in template.corners.iter().zip(&mut place) {
        if *place == 0 {
            *place = corners.len() as u32;
            corners.push(corner);
        }
    }
    for corner in faces.iter_mut().flatten() {
        *corner = place[*corner as usize];
    }
    let mut mesh = PolyMesh {
        positions: corners.iter().map(|at| shaped.points[of(at)]).collect(),
        faces,
        ..PolyMesh::default()
    };
    mesh.set_uvs(corners.iter().map(|at| at.uv).collect());
    mesh.set_normals(corners.iter().map(|at| shaped.normals[of(at)]).collect());
    mesh.set_skin(corners.iter().map(|at| template.skin[of(at)]).collect());
    mesh.paint(Vec3::ONE);
    AvatarMesh {
        kind: MeshKind::Skin,
        mesh,
    }
}
