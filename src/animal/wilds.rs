//! The painted places of the other mammals: a badger's stripes, a raccoon's
//! mask and rings, a giraffe's tiles, and the folds of a skin that has no hair.
//!
//! Laid out on the neutral animal as every [`Place`] is: see [`super::marks`].

use glam::Vec3;

use super::coat::{Coat, Ink, Place, Seen, Spot, noise, step};
use super::hide::NEUTRAL;
use super::parts::Part;
use crate::det::DetMath;

/// How far round the head a place lies, in degrees: nought at the side of the
/// middle, a quarter turn on the crown.
fn round_the_head(face: Vec3) -> f32 {
    let [_, middle, ..] = NEUTRAL.skull_at(face.z);
    (face.y - middle).det_atan2(face.x).to_degrees()
}

/// How much of one of this file's places a spot is.
pub(super) fn much(place: Place, seen: &Seen) -> f32 {
    let Seen {
        spot,
        face,
        head,
        wander,
        ..
    } = *seen;
    let Spot { part, on, .. } = spot;
    match place {
        Place::EarTips(from) => {
            if part != Part::Ear {
                return 0.0;
            }
            // The rim is dark further down than the middle.
            let up = on.x + 0.10 * on.y.abs() + wander * 0.05;
            step(from - 0.05, from + 0.05, up)
        }
        Place::EyeStripes => {
            if part == Part::Ear {
                return step(0.72, 0.60, on.x) * (1.0 - on.z);
            }
            let round = round_the_head(face);
            // Narrow at the nose, over the eye and as wide as the ear behind it.
            let middle = 34.0 - 8.0 * step(0.75, 0.45, face.z);
            let half = 15.0 + 9.0 * step(0.80, 0.40, face.z);
            let ends = step(-0.30, -0.18, face.z) * step(0.94, 0.86, face.z);
            let near = ((round - middle).abs() + wander * 5.0) / half;
            step(1.10, 0.92, near) * ends * step(0.10, 0.45, head)
        }
        Place::Bandit => {
            // Round both eyes, back and down over the cheek.
            let (back, up) = (0.50 - face.z, face.y - 0.055);
            let up = up + 0.34 * back.max(0.0);
            let long = if back > 0.0 { 0.27 } else { 0.13 };
            let near = Vec3::new(back / long, up / 0.072, 0.0).length();
            // Over the nose it is a line that goes on to the nose.
            let gap = step(0.030, 0.060, face.x);
            head * step(1.10, 0.90, near + wander * 0.15) * gap
        }
        Place::Rings(many) => {
            if part != Part::Tail {
                return 0.0;
            }
            let wave = (on.x * many * std::f32::consts::TAU - 0.6).det_sin();
            step(-0.05, 0.30, wave + wander * 0.5).max(step(0.93, 0.97, on.x))
        }
        Place::Folds => folds(seen)[0],
        _ => 0.0,
    }
}

/// How deep in a crease a spot lies, where they lie side by side, one to each
/// whole `phase`: long lines that begin and end by themselves. What `phase` is
/// drawn from has to run on one way all over, or the lines close into rings.
fn creases(phase: f32, at: Vec3) -> f32 {
    let own = phase.round();
    // Each has its own places where it is there.
    let alive = step(0.40, 0.72, noise(at * 6.0 + Vec3::splat(own * 17.3)));
    step(0.05 + 0.13 * alive, 0.0, (phase - own).abs()) * alive
}

/// How deep in a crease of bare skin a spot lies, and how high the skin stands
/// between two of them.
fn folds(seen: &Seen) -> [f32; 2] {
    let Spot { part, on, at, out } = seen.spot;
    if part == Part::Foot && on.x > 0.5 {
        return [0.0, 0.0];
    }
    let bent = 1.1 * (noise(at * 7.0) - 0.5) + 0.25 * (noise(at * 31.0) - 0.5);
    // Skin creases across the way it bends: round a leg and a tail, and slanting
    // down a flank and a neck.
    let round = |fine: f32| creases(at.y * 21.0 * fine + bent * fine.sqrt(), at * fine);
    let aslant = |fine: f32, lean: f32| {
        creases(
            (at.z + lean * at.y) * 17.0 * fine + bent * fine.sqrt(),
            at * fine,
        )
    };
    let deep = match part {
        // Rings all the way down, broad above and close below.
        Part::Trunk => {
            let ring = (on.x * (52.0 + 30.0 * on.x) * std::f32::consts::TAU / 2.0
                + 3.0 * (noise(at * 22.0) - 0.5))
                .det_sin();
            0.80 * step(0.35, 0.95, ring) * step(-1.0, 0.2, on.y + 0.6)
        }
        Part::Ear => 0.45 * aslant(1.6, 0.8),
        Part::Tail => round(2.4),
        _ => {
            let leg = step(0.60, 0.44, at.y);
            let across = round(1.0).max(0.55 * round(2.6)) * leg;
            let down = aslant(1.0, 0.55)
                .max(0.50 * aslant(2.7, 0.35))
                .max(0.35 * aslant(2.3, -1.1));
            // The back is drawn tight.
            across.max(down * (1.0 - leg) * (1.0 - 0.5 * step(0.70, 1.0, out.y)))
        }
    };
    [deep, 1.0 - deep]
}

/// How a coat's skin stands by itself, and how much of its hair is left to
/// see: nothing for one that has none of the places that do.
pub(super) fn relief(coat: &Coat, seen: &Seen) -> Option<f32> {
    let folded = coat.strokes.iter().any(|own| own.place == Place::Folds);
    folded.then(|| folds(seen)[1])
}

/// Which ink rims the scales of a coat, and how much, if it has scales where
/// another animal has feathers.
pub(super) fn mail(coat: &Coat) -> Option<(Ink, f32)> {
    let own = coat.strokes.iter().find(|own| own.place == Place::Mail)?;
    Some((own.ink, own.much))
}
