//! Where a worn thing sits on a body with its bones outside: on its head, on its
//! back, round its neck.
//!
//! The other bodies read these places off their joints. Here a joint says little of
//! the shell round it: a ladybird's head is a small ball under the edge of a dome, and
//! a spider has no neck but the stalk its hind part hangs on. The page knows the
//! shell, so the places are read off the page.

use glam::Vec3;

use super::bones::Joints;
use super::page::{Lobe, Page};
use crate::anim::crawl::Seat;
use crate::rig::landmark::{FORWARD, UP};

/// In how many steps the narrowest place between two parts is looked for.
const STEPS: u8 = 24;

/// What of the body a plane across its way cuts: where the middle of that is, and
/// half how wide and how high it is.
#[derive(Clone, Copy)]
struct Cut {
    middle: Vec3,
    across: [f32; 2],
}

impl Cut {
    /// What of these parts is `z` to the front, or `None` where none is.
    fn of(lobes: &[&Lobe], z: f32) -> Option<Self> {
        let mut own: Option<[f32; 3]> = None;
        for lobe in lobes {
            let [back, fore] = [lobe.from[1], lobe.to[1]];
            let t = (z - back) / (fore - back);
            if !(0.0..=1.0).contains(&t) {
                continue;
            }
            let ([up, down, wide], y) = (lobe.reach(t), lobe.middle(t).y);
            let [low, high, most] = own.unwrap_or([y - down, y + up, wide]);
            own = Some([low.min(y - down), high.max(y + up), most.max(wide)]);
        }
        let [low, high, wide] = own?;
        Some(Self {
            middle: Vec3::new(0.0, (low + high) * 0.5, z),
            across: [wide, (high - low) * 0.5],
        })
    }

    /// The narrowest between `from` and `to`, or the one in between where there is
    /// nothing at all: the thread a waist is.
    fn narrowest(lobes: &[&Lobe], from: Vec3, to: Vec3) -> Self {
        let mut best: Option<Self> = None;
        for k in 0..=STEPS {
            let at = from.lerp(to, f32::from(k) / f32::from(STEPS));
            let Some(own) = Self::of(lobes, at.z) else {
                continue;
            };
            let size = |cut: &Self| cut.across[0] + cut.across[1];
            if best.as_ref().is_none_or(|best| size(&own) < size(best)) {
                best = Some(own);
            }
        }
        best.unwrap_or(Self {
            middle: from.lerp(to, 0.5),
            across: [0.02; 2],
        })
    }

    /// Something worn round it, `along` its way: it rests on the skin at the bottom,
    /// or on top.
    fn ring(self, joint: usize, along: Vec3, hangs: bool) -> Seat {
        let out = if hangs { -UP } else { UP };
        Seat {
            joint,
            at: self.middle,
            along,
            across: self.across,
            skin: self.middle + out * self.across[1],
            out,
        }
    }
}

/// Something set down on a part, `t` along it and `round` half turns from its top. At
/// the very tip of a part it is as wide as it is a little way in: there is none there.
fn upon(joint: usize, lobe: &Lobe, t: f32, round: f32, out: Vec3) -> Seat {
    let [up, down, wide] = lobe.reach(t.clamp(0.15, 0.85));
    let skin = lobe.at(t, round, 0.0).with_x(0.0);
    Seat {
        joint,
        at: skin - out * wide,
        along: out,
        across: [wide, (up + down) * 0.5],
        skin,
        out,
    }
}

/// Where along a part it is highest, between these two.
fn highest(lobe: &Lobe, from: f32, to: f32) -> f32 {
    let high = |t: f32| lobe.at(t, 0.0, 0.0).y;
    (0..=STEPS)
        .map(|k| from + (to - from) * f32::from(k) / f32::from(STEPS))
        .fold(from, |best, t| if high(t) > high(best) { t } else { best })
}

/// The eight places on its trunk, in the order of [`crate::rig::Socket::ALL`],
/// `long` metres to a unit of the page.
pub(super) fn seats(page: &Page, joints: &Joints, long: f32) -> [Seat; 8] {
    let (chest, hind) = (&page.chest, &page.hind);
    let last = joints.hind.last().copied().unwrap_or(joints.trunk);
    // A head that is one with the middle does not turn: what is on it goes with that.
    let (head, bone) = page
        .head
        .as_ref()
        .map_or((chest, joints.trunk), |head| (head, joints.head));
    let ahead = chest.frame()[0];
    let waist = Cut::narrowest(&[hind, chest], hind.middle(0.75), chest.middle(0.3));
    let tail = page.tail.as_ref().map(|tail| {
        let [root, next] = [0, 1].map(|k| Vec3::new(0.0, tail.at[k][0], tail.at[k][1]));
        let cut = Cut {
            middle: root.lerp(next, 0.5),
            across: [tail.thick[0]; 2],
        };
        (cut, (next - root).normalize_or(-FORWARD))
    });
    let neck = match (&page.head, tail, joints.tail.first()) {
        (Some(head), ..) => Cut::narrowest(&[chest, head], chest.middle(0.75), head.middle(0.6))
            .ring(joints.trunk, ahead, true),
        // A scorpion is one broad piece from its mouth to its tail.
        (None, Some((cut, along)), Some(&joint)) => cut.ring(joint, along, false),
        // A spider's is the stalk between its two halves.
        _ => waist.ring(joints.trunk, ahead, true),
    };
    let widest = Cut::of(&[hind], hind.middle(0.5).z).unwrap_or(waist);
    let behind = -hind.frame()[0];
    let end = match (tail, joints.tail.first()) {
        (Some((cut, along)), Some(&joint)) => cut.ring(joint, along, false),
        _ => {
            let own = upon(last, hind, 0.02, 0.0, behind);
            // The cases hang over the end of what is under them.
            let over = page.cases.as_ref().map_or(0.0, |cases| {
                (cases.lobe.middle(0.0) - own.skin).dot(behind).max(0.0)
            });
            Seat {
                at: own.at + behind * over,
                skin: own.skin + behind * over,
                ..own
            }
        }
    };
    // Where the head is one with the middle, a hat takes the front of that, and the
    // broad hind part is the back.
    let (crown, back) = match page.head {
        Some(_) => (
            highest(head, 0.35, 0.8),
            upon(joints.trunk, chest, highest(chest, 0.3, 0.6), 0.0, UP),
        ),
        None => (
            highest(head, 0.66, 0.85),
            upon(
                joints.hind.first().copied().unwrap_or(joints.trunk),
                hind,
                highest(hind, 0.45, 0.7),
                0.0,
                UP,
            ),
        ),
    };
    // The breast looks to the front, and under a head past that.
    let breast = match page.head {
        Some(_) => (FORWARD - UP).normalize(),
        None => FORWARD,
    };
    [
        upon(bone, head, crown, 0.0, UP),
        upon(bone, head, 1.0, 0.0, FORWARD),
        neck,
        upon(joints.trunk, chest, 0.93, 1.0, breast),
        back,
        waist.ring(joints.trunk, ahead, false),
        widest.ring(
            joints.hind.first().copied().unwrap_or(joints.trunk),
            -behind,
            false,
        ),
        end,
    ]
    .map(|own| Seat {
        at: own.at * long,
        across: own.across.map(|own| own * long),
        skin: own.skin * long,
        ..own
    })
}
