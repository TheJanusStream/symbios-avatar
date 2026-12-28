//! Wings a four-legged animal folds: a griffin's, a pegasus's, or a fox's that
//! wears a pair.
//!
//! The same wing a bird has ([`super::pinion`]), laid closed on the flank the
//! animal has and hung on its back. It lies there as long as the animal stands,
//! and opens and beats when it leaves the ground: the rig's folds
//! ([`Rig::folds`]) and its self-moving joints do both, so whatever moves the
//! four legs need not know of it.

use glam::Vec3;

use super::pinion::{Build, Card, Kind, Pinion};
use crate::det::DetMath;
use crate::extras::{Extra, Slider};
use crate::human::extras::make::{chance, mirrored, ramp};
use crate::human::extras::{Finish, Grown, Hold, MAKERS, Piece};
use crate::mesh::PolyMesh;
use crate::plan::Zone;
use crate::rig::{Moving, Rig, Role};
use crate::wing::Drive;

/// How a style of feathers looks.
struct Look {
    pointed: f32,
    fingers: f32,
    /// How dark the bars across the flight feathers are, and their tips.
    bars: f32,
    tips: f32,
    /// How far a covert's edge goes toward the second colour.
    edge: f32,
    motley: f32,
    finish: Finish,
}

fn look(style: &str) -> Option<Look> {
    let plain = Look {
        pointed: 0.25,
        fingers: 0.45,
        bars: 0.0,
        tips: 0.0,
        edge: 0.35,
        motley: 0.05,
        finish: Finish::FEATHER,
    };
    Some(match style {
        "angel" => plain,
        "raven" => Look {
            fingers: 0.8,
            motley: 0.18,
            finish: Finish::dull(0.52),
            ..plain
        },
        "hawk" => Look {
            fingers: 0.85,
            bars: 0.35,
            tips: 0.55,
            edge: 0.55,
            motley: 0.12,
            ..plain
        },
        "phoenix" => Look {
            pointed: 0.4,
            fingers: 0.7,
            edge: 0.7,
            motley: 0.12,
            finish: Finish::dull(0.70),
            ..plain
        },
        _ => return None,
    })
}

/// The pair among `extras` an animal folds, if it wears one of feathers.
pub(super) fn asked(extras: &[Extra]) -> Option<Piece<'_>> {
    let maker = MAKERS.iter().find(|maker| maker.kind.name == "wings")?;
    let last = extras.iter().rev().find(|extra| extra.kind == "wings")?;
    Piece::of(last, &maker.kind).filter(|piece| look(piece.style.name).is_some())
}

/// Whether this is a pair of wings, of whatever kind, that beats.
pub(super) fn beats(extra: &Extra) -> bool {
    MAKERS
        .iter()
        .find(|maker| maker.kind.name == "wings" && extra.kind == "wings")
        .is_some_and(|maker| Piece::of(extra, &maker.kind).is_some())
}

/// The strokes in the air: how many a second, and how far to either side the wing,
/// the forearm and the hand go, in radians. Provenance: **chosen by render**.
const BEATS: f32 = 1.7;
const STROKE: [(f32, f32); 3] = [(0.62, 0.5), (0.20, 0.38), (0.26, 0.28)];

/// Folds a pair of wings on the flanks of `body`, whose places lie in `zones`.
/// Gives how the rig is to open them.
pub(super) fn grow(
    piece: &Piece,
    body: &PolyMesh,
    zones: &[Zone],
    rig: &mut Rig,
    grown: &mut Grown,
) -> Option<Vec<Drive>> {
    let look = look(piece.style.name)?;
    let trunk = |at: usize| {
        !matches!(
            zones[at],
            Zone::Head | Zone::Neck | Zone::Tail | Zone::LowerLimb(_) | Zone::Extremity(_)
        )
    };
    let flank: Vec<[Vec3; 3]> = body
        .triangulated()
        .into_iter()
        .map(|face| face.map(|at| at as usize))
        .filter(|face| face.iter().all(|&at| trunk(at)))
        .map(|face| face.map(|at| body.positions[at]))
        .filter(|face| face.iter().any(|at| at.x > 0.0))
        .collect();
    let (from, to) = flank
        .iter()
        .flatten()
        .fold((f32::MAX, f32::MIN), |(a, b), at| {
            (a.min(at.z), b.max(at.z))
        });
    let long = to - from;
    if long <= 0.0 {
        return None;
    }
    // Behind the shoulder blade, high up on the side.
    let z = to - 0.27 * long + 0.04 * long * piece.extra.lean;
    let (low, high) = flank
        .iter()
        .flatten()
        .filter(|at| (at.z - z).abs() < 0.06 * long)
        .fold((f32::MAX, f32::MIN), |(a, b), at| {
            (a.min(at.y), b.max(at.y))
        });
    let place = 0.74 + 0.05 * piece.extra.place;
    let shoulder = Vec3::new(0.0, low + (high - low) * place, z);
    let unit = 0.86 * long * piece.grown(Slider::Size, 1.0, 0.16);
    let feathers = piece.grown(Slider::Length, 1.0, 0.16);
    let build = Build {
        along: Vec3::Z,
        up: Vec3::Y,
        shoulder,
        folds: [12.0f32, 30.0].map(f32::to_radians),
        bones: [0.36, 0.44, 0.22, 0.11].map(|bone| bone * unit),
        lean: 44.0f32.to_radians(),
        quills: [1.02 * unit * feathers, 0.64 * unit * feathers],
        pointed: look.pointed,
        fingers: look.fingers,
        broad: piece.grown(Slider::Width, 1.05, 0.12),
        rise: 0.16 + 0.06 * piece.extra.curve,
        paddle: false,
        unit,
    };
    let wing = Pinion::of(build, flank.iter().copied());

    let chest = rig.in_zone(Zone::Chest).first().copied()?;
    let [_, joints @ ..] = wing.joints();
    let mut arms = [[0usize; 5]; 2];
    for (side, arm) in arms.iter_mut().enumerate() {
        let own = |at: Vec3| {
            if side == 0 {
                at
            } else {
                Vec3::new(-at.x, at.y, at.z)
            }
        };
        // The whole wing beats about a joint of its own, so the strokes go about
        // the back's line however far the arm has unfolded.
        let mut above = rig.attach(chest, own(joints[0]), Role::Helper)?;
        let mirror = if side == 0 { 1.0 } else { -1.0 };
        let (far, phase) = STROKE[0];
        grown
            .moving
            .push(Moving::beating(above, Vec3::Z * mirror, BEATS, far, phase));
        for (slot, &at) in arm.iter_mut().zip(&joints) {
            above = rig.attach(above, own(at), Role::Helper)?;
            *slot = above;
        }
    }
    let (quills, drives) = wing.hang(rig, arms, 1.0, &mut Vec::new())?;
    let [left, right] = &drives;
    for (side, drives) in [left, right].into_iter().enumerate() {
        let mirror = if side == 0 { 1.0 } else { -1.0 };
        // The forearm and the hand follow the stroke late, about the same line as
        // the open wing has it.
        for (bone, (far, phase)) in [(1, STROKE[1]), (2, STROKE[2])] {
            let axis = drives[bone].spread.inverse() * (Vec3::Z * mirror);
            grown
                .moving
                .push(Moving::beating(drives[bone].joint, axis, BEATS, far, phase));
        }
    }

    for card in &wing.cards() {
        // The breast's own feathers are an animal's fur.
        if card.kind == Kind::Side {
            continue;
        }
        let mesh = feather(card, unit, |t, across, under| {
            shade(piece, &look, card, t, across, under)
        });
        let hold = card
            .quill
            .map_or([chest; 2], |k| [quills[k], quills[k] + 1]);
        grown.add(mirrored(&mesh), look.finish, &Hold::Joint(hold[1]));
        grown.add(mesh, look.finish, &Hold::Joint(hold[0]));
    }
    Some(drives.into_iter().flatten().collect())
}

/// A feather's two sides, or the one that is seen.
fn feather(card: &Card, unit: f32, shade: impl Fn(f32, f32, bool) -> Vec3) -> PolyMesh {
    let mut whole = PolyMesh::new();
    let lining = card.kind == Kind::Lining;
    for under in [false, true] {
        if !card.both && under != lining {
            continue;
        }
        let mut mesh = PolyMesh::new();
        let mut colours = Vec::with_capacity(24);
        for &(t, row) in &card.rows {
            for (k, at) in row.into_iter().enumerate() {
                let down = if under { 0.0011 * unit } else { 0.0 };
                mesh.push_vertex(at - card.out * down);
                colours.push(shade(t, k as f32 - 1.0, under));
            }
        }
        for row in 1..card.rows.len() as u32 {
            for k in 0..2 {
                let (a, b) = ((row - 1) * 3 + k, row * 3 + k);
                let face = if under {
                    // Cut along the same diagonal as the upper side, or where a
                    // feather is wound the two run through each other.
                    vec![b, a, a + 1, b + 1]
                } else {
                    vec![b, b + 1, a + 1, a]
                };
                mesh.push_face(face);
            }
        }
        mesh.set_colours(colours);
        // A vane this thin has one way it faces, but for its two halves.
        let normals = mesh.vertex_normals();
        mesh.set_normals(normals);
        whole.append(&mesh);
    }
    whole
}

/// The colour of a place on a feather.
fn shade(piece: &Piece, look: &Look, card: &Card, t: f32, across: f32, under: bool) -> Vec3 {
    let seed = card.index + 40 * card.kind as usize;
    let own = 1.0 + look.motley * (chance(seed) * 2.0 - 1.0);
    let flight = matches!(
        card.kind,
        Kind::Hand | Kind::Fore | Kind::Inner | Kind::Thumb
    );
    let base = if card.kind == Kind::Lining {
        piece.shade(0.6) * 0.92
    } else if flight {
        let bar = (t * 13.0).det_sin().max(0.0) * ramp(0.25, 0.4, t);
        let dark = 1.0 - look.bars * bar;
        let hand = if card.kind == Kind::Hand { 1.0 } else { 0.35 };
        let tips = 1.0 - look.tips * hand * ramp(0.45, 0.85, t);
        let pale = if under { 0.65 } else { ramp(0.4, 1.0, t) * 0.8 };
        piece.shade(pale) * (dark * tips * (0.70 + 0.30 * ramp(0.1, 0.6, t)))
    } else {
        // The edge of each row stands out from the next, or a wing in one colour
        // is one lump.
        let rim = ramp(0.72, 1.0, t) * look.edge;
        piece.shade(rim) * (0.70 + 0.32 * ramp(0.2, 0.8, t))
    };
    // The trailing half lies under the next feather and so in its shade, as far as
    // it is seen at all.
    base * own * (1.0 - 0.06 * (1.0 - across.abs()) - 0.32 * across.max(0.0))
}
