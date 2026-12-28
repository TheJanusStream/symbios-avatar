//! The skin a bat or a glider has between its limbs: [`crate::wing`] spans it on
//! the legs this animal has, and here it is coloured and put on.

use glam::Vec3;

use super::build::Animal;
use super::skin::Skin;
use crate::human::extras::make::ramp;
use crate::human::extras::{Finish, Grown, Hold};
use crate::mesh::PolyMesh;
use crate::plan::{Limb, WingedFamily, Zone};
use crate::rig::{Rig, SkinWeights};
use crate::texture::shade;
use crate::wing::{self, Charted, charted};

/// Bare and a little shiny, and furred.
const BARE: Finish = Finish::dull(0.74);
const FURRED: Finish = Finish::dull(0.92);

/// How thick an upper arm and a forearm are taken to be, in the withers' height:
/// within the first of each pair a point is the arm's, past the second it is not.
const ARMS: [[f32; 2]; 2] = [[0.085, 0.165], [0.070, 0.130]];

/// Lets the breast go from the arms. Where an animal only walks, its breast goes a
/// little with the legs; an arm that opens a quarter round to the side would draw
/// it out into a sleeve.
pub(super) fn free(animal: &Animal, skin: &mut Skin, rig: &Rig) {
    if animal.family.webbed().is_none() {
        return;
    }
    let at = |joint: usize| rig.joints[joint].position;
    for limb in [Limb::ForeLeft, Limb::ForeRight] {
        let upper = rig.in_zone(Zone::UpperLimb(limb));
        let lower = rig.in_zone(Zone::LowerLimb(limb));
        let (&[.., blade, shoulder, elbow], Some(&wrist)) = (&upper[..], lower.first()) else {
            continue;
        };
        // From the hand in, so what the forearm lets go the upper arm may too.
        for (bone, above, end, [near, far]) in [
            (elbow, shoulder, wrist, ARMS[1]),
            (shoulder, blade, elbow, ARMS[0]),
        ] {
            let (from, run) = (at(bone), at(end) - at(bone));
            for (point, hold) in skin.points.iter().zip(&mut skin.holds) {
                let Some(own) = hold
                    .iter()
                    .position(|own| usize::from(own.joint) == bone && own.weight > 0.0)
                else {
                    continue;
                };
                let along = ((*point - from).dot(run) / run.length_squared()).clamp(0.0, 1.0);
                let off = point.distance(from + run * along) / animal.tall;
                let gives = hold[own].weight * ramp(near, far, off);
                if gives <= 0.0 {
                    continue;
                }
                hold[own].weight -= gives;
                let to = hold
                    .iter()
                    .position(|own| usize::from(own.joint) == above && own.weight > 0.0)
                    .or_else(|| hold.iter().position(|own| own.weight <= 1e-4))
                    .unwrap_or(own);
                if usize::from(hold[to].joint) != above {
                    hold[to].joint = above as u16;
                    // With no room for one more it goes over whole.
                    let kept = if to == own { hold[to].weight } else { 0.0 };
                    hold[to].weight = kept;
                }
                hold[to].weight += gives;
            }
        }
    }
}

/// Spans it. Nothing on an animal that has none.
pub(super) fn grow(
    animal: &Animal,
    body: &PolyMesh,
    weights: &SkinWeights,
    rig: &mut Rig,
    grown: &mut Grown,
) -> Option<()> {
    let Some(family) = animal.family.webbed() else {
        return Some(());
    };
    let mut skin = wing::skins(rig, body, weights, family)?;
    let ink = |k: usize| -> Vec3 { shade::srgb(animal.coat.inks[k].into()) };
    let bat = family == WingedFamily::Bat;
    let colours = skin
        .uvs
        .iter()
        .zip(&skin.normals)
        .map(|(&uv, out)| match charted(uv, bat) {
            Charted::Digit => ink(1).lerp(ink(4), 0.35) * 1.15,
            // Thin at its free edge, where light comes through.
            Charted::Sheet { edge } if bat => {
                let bare = ink(1).lerp(ink(4), 0.5) * (0.92 + 0.38 * ramp(0.55, 1.0, edge));
                // The back's fur runs out over the root of the sheet beside it, the
                // first of three: without it one sees where the skin goes in.
                let furred = if uv.x < 1.0 / 3.0 {
                    1.0 - ramp(0.16, 0.46, edge)
                } else {
                    0.0
                };
                bare.lerp(ink(0) * 0.68, furred)
            }
            // Furred as the back is above and the belly below, with a pale hem.
            Charted::Sheet { edge } => {
                let above = ramp(-0.3, 0.3, out.y);
                let own = ink(2).lerp(ink(0) * 0.72, above);
                own.lerp(ink(2), ramp(0.86, 0.97, edge))
            }
        })
        .collect();
    skin.set_colours(colours);
    let holds = std::mem::take(&mut skin.skin);
    grown.add(skin, if bat { BARE } else { FURRED }, &Hold::Each(holds));
    Some(())
}
