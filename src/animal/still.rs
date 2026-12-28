//! Keeps skin still that what was cut lets a joint take along from too far off:
//! round an eye, and on the flank behind a foreleg.
//!
//! **Round an eye.** What was cut holds the skin there by the neck as well, an eighth of it in
//! all. A walking animal turns its head back by as much as its neck goes down,
//! the skin lags behind the skull by a fifteenth of a turn's share, and the globe
//! of a large eye comes out through the lid's own skin.
//!
//! **On the flank.** How far back a foreleg holds the skin was cut on a body as
//! long as it is tall, and is drawn out with the body: a weasel's upper arm held
//! a third of the skin half way to its loins, and with each step back the flank
//! caved in as if there were nothing in it.

use super::bones::{ARMS, BODY, HEAD, SPINE};
use super::face::Face;
use super::page::Page;
use super::skin::Skin;
use super::species::Family;
use crate::rig::skin::Influence;

/// How far from the middle of the eye all of the skin is the head's, and from
/// how far on it is held as it was cut, in radii of the globe.
const NEAR: [f32; 2] = [1.8, 2.8];

/// From how far behind the elbow a foreleg lets go of the flank, and where it
/// holds none of it any more, in shares of the withers' height: a little further
/// than it holds one as long as it is tall, so that those stay as they were cut.
const FLANK: [f32; 2] = [0.10, 0.42];

/// Whether a family's flanks are let go of. The first seven are as they were cut.
fn asked(family: Family) -> bool {
    !matches!(
        family,
        Family::Dogs
            | Family::Cats
            | Family::Bears
            | Family::Horses
            | Family::Deer
            | Family::Cattle
            | Family::Pigs
    )
}

/// Gives what the neck holds of the skin round the eyes to the head.
pub(super) fn round_the_eyes(skin: &mut Skin, face: &Face) {
    for (at, hold) in skin.points.iter().zip(&mut skin.holds) {
        let far = face.from_eye(*at).length();
        let share = ((NEAR[1] - far) / (NEAR[1] - NEAR[0])).clamp(0.0, 1.0);
        if share > 0.0 {
            give(hold, share);
        }
    }
}

/// Lets a foreleg hold the flank behind it no further back than one as long as
/// it is tall has it.
/// What the trunk has no part in is the leg's own and stays as it is.
pub(super) fn the_flanks(skin: &mut Skin, page: &Page, family: Family) {
    if !asked(family) {
        return;
    }
    let elbow = page.fore[2][1];
    for (at, hold) in skin.points.iter().zip(&mut skin.holds) {
        let share = (elbow - at.z - FLANK[0]) / (FLANK[1] - FLANK[0]);
        if share > 0.0 {
            let share = share.min(1.0);
            let eased = share * share * (3.0 - 2.0 * share);
            let_go(hold, 1.0 - eased);
        }
    }
}

/// Leaves the forelegs no more than `most` of the hold, the rest to what the
/// spine has of it already.
fn let_go(hold: &mut [Influence], most: f32) {
    let sum = |of: &[usize], hold: &[Influence]| -> f32 {
        let own = |own: &&Influence| of.contains(&usize::from(own.joint));
        hold.iter().filter(own).map(|own| own.weight).sum()
    };
    let (arms, spine) = (sum(&ARMS, hold), sum(&SPINE, hold));
    if arms <= most || spine <= 0.0 {
        return;
    }
    let more = (spine + arms - most) / spine;
    for own in hold.iter_mut() {
        let joint = usize::from(own.joint);
        if ARMS.contains(&joint) {
            own.weight *= most / arms;
        } else if SPINE.contains(&joint) {
            own.weight *= more;
        }
    }
}

/// Gives this share of what other joints of the body hold to the head.
fn give(hold: &mut [Influence], share: f32) {
    let head = HEAD as u16;
    let others = |own: &Influence| usize::from(own.joint) < BODY && own.joint != head;
    let Some(into) = hold.iter().position(|own| own.joint == head) else {
        return;
    };
    let mut given = 0.0;
    for own in hold.iter_mut().filter(|own| others(own)) {
        given += own.weight * share;
        own.weight *= 1.0 - share;
    }
    hold[into].weight += given;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_given_is_not_lost_and_a_lid_keeps_its_own() {
        let own = |joint: usize, weight: f32| Influence {
            joint: joint as u16,
            weight,
        };
        let mut hold = [
            own(HEAD, 0.5),
            own(HEAD - 3, 0.2),
            own(BODY, 0.2),
            own(HEAD - 6, 0.1),
        ];
        give(&mut hold, 1.0);
        assert!((hold.iter().map(|own| own.weight).sum::<f32>() - 1.0).abs() < 1e-6);
        assert!((hold[0].weight - 0.8).abs() < 1e-6);
        assert!((hold[2].weight - 0.2).abs() < 1e-6);
    }

    #[test]
    fn a_leg_lets_go_of_the_flank_and_keeps_its_own() {
        let own = |joint: usize, weight: f32| Influence {
            joint: joint as u16,
            weight,
        };
        let sum = |hold: &[Influence]| hold.iter().map(|own| own.weight).sum::<f32>();
        let mut flank = [own(ARMS[0], 0.6), own(SPINE[3], 0.3), own(SPINE[2], 0.1)];
        let_go(&mut flank, 0.2);
        assert!((sum(&flank) - 1.0).abs() < 1e-6);
        assert!((flank[0].weight - 0.2).abs() < 1e-6);
        assert!((flank[1].weight - 0.6).abs() < 1e-6);
        let mut arm = [own(ARMS[0], 0.6), own(ARMS[2], 0.4)];
        let_go(&mut arm, 0.0);
        assert!((arm[0].weight - 0.6).abs() < 1e-6);
    }
}
