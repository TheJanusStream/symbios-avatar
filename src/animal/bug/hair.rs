//! The hair of a bumblebee, a moth, a tarantula: how long it stands where, and
//! which way it lies.

use glam::{Vec2, Vec3};

use super::super::UNDER;
use super::super::pelt::{self, Pelt};
use super::Bug;
use super::body::chart;
use super::net::{Net, Piece};

/// How long the hair is at each corner of the left half in lengths of the page, and
/// where on an endless fur that lies.
pub(super) fn laid(bug: &Bug, net: &Net) -> Vec<(f32, Vec2)> {
    if !bug.shell.is_furred() {
        return Vec::new();
    }
    let winged = bug.is_dusted();
    net.corners
        .iter()
        .map(|&(point, uv)| {
            let own = &net.points[usize::from(point)];
            let on = chart(own.piece, winged).on(uv).clamp(Vec2::ZERO, Vec2::ONE);
            let size = bug.measure(own.piece);
            let limb = matches!(own.piece, Piece::Leg(_) | Piece::Arm);
            let round = if limb { 2.0 } else { 1.0 };
            let strand = Vec2::new(on.x, on.y * round) * size;
            (
                bug.shell.hair_of(own.piece) * thins(bug, own.piece, on, own.at),
                strand,
            )
        })
        .collect()
}

/// What share of a piece's hair stands at a place: none round the eyes, little on
/// the feet and less beneath than above.
fn thins(bug: &Bug, piece: Piece, on: Vec2, at: Vec3) -> f32 {
    let step = super::super::coat::step;
    match piece {
        Piece::Leg(_) | Piece::Arm => {
            let foot = step(1.0, 0.72, on.x);
            let root = step(0.0, 0.12, on.x);
            foot * (0.35 + 0.65 * root)
        }
        Piece::Hind => 0.55 + 0.45 * step(1.0, 0.6, on.y),
        _ => {
            let near = bug
                .page
                .eyes
                .iter()
                .map(|eye| {
                    let far = (at - Vec3::from(eye.at)) / Vec3::from(eye.size);
                    step(1.05, 1.9, far.length())
                })
                .fold(1.0, f32::min);
            near * (0.55 + 0.45 * step(1.0, 0.6, on.y))
        }
    }
}

/// Lifts the skin of a whole net to where its hair is thick, and says what stands
/// over that.
pub(super) fn grow(net: &mut Net, laid: &[(f32, Vec2)], long: f32) -> Option<Pelt> {
    if laid.is_empty() {
        return None;
    }
    // A corner of the right half is the left one's across from it, in its order.
    let twins: Vec<usize> = {
        let mut next = 0;
        let count = laid.len();
        let middle = |k: usize| net.points[usize::from(net.corners[k].0)].at.x == 0.0;
        let right: Vec<usize> = (0..count).filter(|&k| !middle(k)).collect();
        (0..net.corners.len())
            .map(|k| {
                if k < count {
                    k
                } else {
                    next += 1;
                    right[next - 1]
                }
            })
            .collect()
    };
    let mut tall = vec![0.0f32; net.points.len()];
    for (&(point, _), &twin) in net.corners.iter().zip(&twins) {
        tall[usize::from(point)] = laid[twin].0;
    }
    for ((own, out), tall) in net.points.iter_mut().zip(&net.normals).zip(&tall) {
        own.at += *out * *tall * UNDER;
    }
    net.shade();
    let finer = pelt::finer(&tall, long);
    let of = |k: usize| usize::from(net.corners[k].0);
    let corners = 0..net.corners.len();
    Some(Pelt {
        long: corners
            .clone()
            .map(|k| tall[of(k)] * (1.0 - UNDER) * long)
            .collect(),
        lie: corners
            .clone()
            .map(|k| {
                let (lie, out) = (net.points[of(k)].lie, net.normals[of(k)]);
                (lie - out * lie.dot(out)).normalize_or_zero()
            })
            .collect(),
        strand: corners.map(|k| laid[twins[k]].1 * long * finer).collect(),
        net: Vec::new(),
    })
}
