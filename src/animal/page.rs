//! **A species is a page of numbers.**
//!
//! Every animal on four legs is the same sculpt ([`super::sculpt`]) read off a
//! different page. Lengths are shares of the height at the withers, so a mouse
//! and an elephant are written in the same terms; `z` runs to the nose with
//! nought under the withers, and a side part is given for the right side and
//! mirrored. Two pages of one family can be mixed number by number, and what
//! comes out is again an animal of that family: that is what a family is.

use crate::det::DetMath;

/// How many sections a trunk has, tail to chest.
pub const TRUNK: usize = 9;
/// How many sections a neck has, chest to skull.
pub const NECK: usize = 5;
/// How many sections a skull has, back to nose.
pub const SKULL: usize = 8;
/// How many points a tail has, root to tip.
pub const TAIL: usize = 7;

/// One animal's measures. See the module's notes for the units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    /// Sections of the trunk from the tail to the chest: z, top, bottom, half
    /// width, and where between bottom and top it is widest.
    pub trunk: [[f32; 5]; TRUNK],
    /// The neck from the chest to the skull: y, z, reach to the nape, reach to
    /// the throat, half width.
    pub neck: [[f32; 5]; NECK],
    /// Where the back of the skull stands (y, z), how far the head dips in
    /// degrees, and its length.
    pub head: [f32; 4],
    /// Sections of the skull with its jaw, in shares of the head's length: how
    /// far along, the middle's height, reach up, reach down, half width, and
    /// squareness (2 is an ellipse).
    pub skull: [[f32; 6]; SKULL],
    /// The eye in shares of the head: along, how deep it sits in shares of its
    /// radius, up, its radius, and how far it looks outward in degrees.
    pub eye: [f32; 5],
    /// How far the slit between the lids is turned up at its outer end, and how
    /// far the upper and the lower lid stand further open than a wolf's, in
    /// degrees.
    pub lids: [f32; 3],
    /// How strong the brow is.
    pub brow: f32,
    /// How full the cheek is.
    pub cheek: f32,
    /// How full the lips are.
    pub pads: f32,
    /// The nose's half width and half height, in shares of the head.
    pub nose: [f32; 2],
    /// The muzzle: how far the pads of the lips reach along it, how far behind
    /// its end their middle lies and how softly they run into it; how large the
    /// chin is; how far the nose stands out in shares of its height, nought for
    /// one that is no more than its nostrils; how large a nostril is cut in
    /// shares of that height, and how far to the side in shares of the nose's
    /// width; how far the line between the lips rises to it in the middle; and
    /// where the corner of the lips lies, as a share of the way from the eye to
    /// the muzzle's end.
    pub muzzle: [f32; 9],
    /// The ear's root (along, out, up), its length and half width in shares of
    /// the head, and how far it leans out and forward in degrees.
    pub ears: [f32; 7],
    /// The ear's lobe: how round it is, how narrow at its root like a leaf (both
    /// nought for a point), how far outward its mouth looks and how far it folds
    /// over, in degrees, and how far up it folds.
    pub lobe: [f32; 5],
    /// The foreleg: top of the blade, point of the shoulder, elbow, wrist and
    /// knuckle, each y, z and how far out.
    pub fore: [[f32; 3]; 5],
    /// The hind leg: hip, stifle, hock and knuckle, and last the seat bone.
    pub hind: [[f32; 3]; 5],
    /// Radii of forearm, wrist and cannon, and the size of the blade's and the
    /// upper arm's muscles.
    pub arm: [f32; 5],
    /// Radii of gaskin, hock and cannon, and the thigh fore and aft and across.
    pub leg: [f32; 5],
    /// The size of a foot: a paw's or a hoof's half width.
    pub foot: f32,
    /// The tail's points: y, z, radius.
    pub tail: [[f32; 3]; TAIL],
    /// How softly the masses run into each other: a bear's more than a cat's.
    pub soft: f32,
}

impl Page {
    /// Every number of the page, in one order.
    fn numbers(&mut self) -> impl Iterator<Item = &mut f32> {
        self.trunk
            .iter_mut()
            .flatten()
            .chain(self.neck.iter_mut().flatten())
            .chain(&mut self.head)
            .chain(self.skull.iter_mut().flatten())
            .chain(&mut self.eye)
            .chain(&mut self.lids)
            .chain([
                &mut self.brow,
                &mut self.cheek,
                &mut self.pads,
                &mut self.foot,
                &mut self.soft,
            ])
            .chain(&mut self.nose)
            .chain(&mut self.muzzle)
            .chain(&mut self.ears)
            .chain(&mut self.lobe)
            .chain(self.fore.iter_mut().flatten())
            .chain(self.hind.iter_mut().flatten())
            .chain(&mut self.arm)
            .chain(&mut self.leg)
            .chain(self.tail.iter_mut().flatten())
    }

    /// The page `share` of the way from this one to `other`.
    #[must_use]
    pub fn toward(&self, other: &Self, share: f32) -> Self {
        let (mut mixed, mut other) = (*self, *other);
        for (mine, theirs) in mixed.numbers().zip(other.numbers()) {
            *mine += (*theirs - *mine) * share;
        }
        mixed
    }

    /// Moves the whole animal `by` toward its nose.
    pub(super) fn shift(&mut self, by: f32) {
        for row in &mut self.trunk {
            row[0] += by;
        }
        for row in &mut self.neck {
            row[1] += by;
        }
        self.head[1] += by;
        for row in self
            .fore
            .iter_mut()
            .chain(&mut self.hind)
            .chain(&mut self.tail)
        {
            row[1] += by;
        }
    }

    /// The skull's section at `along`, a share of the head's length.
    #[must_use]
    pub fn skull_at(&self, along: f32) -> [f32; 6] {
        section(&self.skull, along, 0)
    }

    /// The trunk's section at `z`.
    #[must_use]
    pub fn trunk_at(&self, z: f32) -> [f32; 5] {
        section(&self.trunk, z, 0)
    }

    /// The tail at `at`, counted in its points from the root: y, z, radius.
    #[must_use]
    pub fn tail_at(&self, at: f32) -> [f32; 3] {
        let at = at.clamp(0.0, (TAIL - 1) as f32);
        let i = (at as usize).min(TAIL - 2);
        let share = at - i as f32;
        std::array::from_fn(|c| self.tail[i][c] + (self.tail[i + 1][c] - self.tail[i][c]) * share)
    }

    /// How far past its last section the skull's round end reaches, in shares
    /// of the head.
    #[must_use]
    pub fn snout(&self) -> f32 {
        let [_, _, up, down, wide, _] = self.skull[SKULL - 1];
        wide.min((up + down) * 0.5)
    }

    /// How far out of the skull's middle the eye's own middle lies, in shares
    /// of the head: the skull's wall at the eye's height, less how deep it sits.
    #[must_use]
    pub fn eye_out(&self) -> f32 {
        let [along, deep, up, radius, _] = self.eye;
        let [_, middle, above, below, wide, square] = self.skull_at(along);
        let reach = if up > middle { above } else { below };
        let share = ((up - middle) / reach).abs().min(0.98);
        wide * (1.0 - share.det_powf(square)).det_powf(1.0 / square) - radius * deep
    }
}

/// A row of a table of sections, read at `at` along the column `key`, straight
/// between the two rows round it.
fn section<const N: usize>(rows: &[[f32; N]], at: f32, key: usize) -> [f32; N] {
    let after = rows
        .iter()
        .position(|row| row[key] >= at)
        .unwrap_or(rows.len() - 1)
        .max(1);
    let (a, b) = (&rows[after - 1], &rows[after]);
    let share = ((at - a[key]) / (b[key] - a[key])).clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}

#[cfg(test)]
mod tests {
    use super::super::kinds;

    #[test]
    fn mixing_two_pages_reaches_both() {
        let (wolf, fox) = (kinds::WOLF, kinds::FOX);
        assert_eq!(wolf.toward(&fox, 0.0), wolf);
        let there = wolf.toward(&fox, 1.0);
        let (mut a, mut b) = (there, fox);
        for (a, b) in a.numbers().zip(b.numbers()) {
            assert!((*a - *b).abs() < 1e-5, "{a} against {b}");
        }
    }

    #[test]
    fn every_number_of_a_page_is_mixed() {
        let mut page = kinds::WOLF;
        assert_eq!(
            page.numbers().count() * size_of::<f32>(),
            size_of::<super::Page>()
        );
    }
}
