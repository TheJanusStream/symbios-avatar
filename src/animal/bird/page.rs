//! **A bird is a page of numbers too**, but not a four-legged animal's: it has
//! two legs under its middle, a neck that bends any way, wings for arms and a
//! beak for a muzzle.
//!
//! Lengths are shares of the trunk's length, from the root of the tail to the
//! front of the breast, so an owl and a heron are written in the same terms.
//! `z` runs forward and `y` up. The trunk is written lying level and is carried
//! as steeply as [`Page::pitch`] says; everything else is written as it stands.

/// How many sections a trunk has, tail to breast.
pub const TRUNK: usize = 8;
/// How many sections a neck has, breast to skull.
pub const NECK: usize = 5;
/// How many sections a skull has, back to beak.
pub const SKULL: usize = 6;

/// One bird's measures. See the module's notes for the units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    /// Sections of the trunk from the tail to the breast: z, top, bottom, half
    /// width, and where between bottom and top it is widest.
    pub trunk: [[f32; 5]; TRUNK],
    /// How steeply the trunk is carried, in degrees.
    pub pitch: f32,
    /// The neck from the breast to the skull: y and z from the middle of the
    /// trunk's last section, reach to the nape, reach to the throat, half width.
    pub neck: [[f32; 5]; NECK],
    /// Where the back of the skull stands (y, z, from the same place), how far
    /// the head dips in degrees, and its length without the beak.
    pub head: [f32; 4],
    /// Sections of the skull in shares of the head's length: how far along, the
    /// middle's height, reach up, reach down, half width, and squareness (2 is
    /// an ellipse).
    pub skull: [[f32; 6]; SKULL],
    /// The eye: how far along the skin from the back of the skull to the beak,
    /// how far round from the crown in degrees, how deep its middle lies under
    /// the skin in shares of its radius, its radius in shares of the head, and
    /// how far it looks outward and up, in degrees.
    pub eye: [f32; 6],
    /// How strong the brow over the eye is, how full the cheek, and how deep the
    /// disc of feathers round an owl's face.
    pub face: [f32; 3],
    /// The beak: its length in shares of the head's, the upper half's height, the
    /// lower's, the half width; how wide it is at its end against that; how far
    /// it points down from the head, and how far it bends down evenly and in a
    /// hook, in degrees; where along it the hook begins; how long it keeps its
    /// height, how blunt it ends; how long the lower half is against the upper;
    /// and how high a knob stands on its root.
    pub beak: [f32; 13],
    /// Where on the trunk lying level the hip lies: z and y.
    pub seat: [f32; 2],
    /// The leg as it stands: hip, knee, ankle and the ball of the foot, each y,
    /// z and how far out.
    pub leg: [[f32; 3]; 4],
    /// Radii of the thigh where it leaves the body, of the shin's middle, the
    /// ankle, the shank and the ball of the foot.
    pub girth: [f32; 5],
    /// The toes: length of the middle one, radius, how far they spread in
    /// degrees, the claws' length in shares of the toe's, the hind toe's, and how
    /// far the web between them reaches.
    pub toes: [f32; 6],
    /// The wing's bones: upper arm, forearm, hand and finger; where its shoulder
    /// lies on the trunk lying level (z, y); how far up from straight back the
    /// closed upper arm runs and how far down the forearm comes forward again, and
    /// how far the closed wing leans in over the back, all in degrees.
    pub arm: [f32; 9],
    /// The flight feathers: the longest of the hand, those of the forearm, how
    /// pointed the wing is, how far its tips stand apart like fingers, how broad
    /// the feathers are, and how far up the closed wing's tips are carried.
    pub quills: [f32; 6],
    /// The tail: length of the middle feathers and of the outer, how broad each
    /// is, how far it is spread closed and open, in degrees, and how far it
    /// is carried up from the trunk's line, in degrees; how far its feathers
    /// bow down toward their tips, and how far it is roofed, in degrees.
    pub tail: [f32; 8],
}

impl Page {
    /// Every number of the page, in one order.
    fn numbers(&mut self) -> impl Iterator<Item = &mut f32> {
        self.trunk
            .iter_mut()
            .flatten()
            .chain([&mut self.pitch])
            .chain(self.neck.iter_mut().flatten())
            .chain(&mut self.head)
            .chain(self.skull.iter_mut().flatten())
            .chain(&mut self.eye)
            .chain(&mut self.face)
            .chain(&mut self.beak)
            .chain(&mut self.seat)
            .chain(self.leg.iter_mut().flatten())
            .chain(&mut self.girth)
            .chain(&mut self.toes)
            .chain(&mut self.arm)
            .chain(&mut self.quills)
            .chain(&mut self.tail)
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
}

#[cfg(test)]
mod tests {
    use super::super::kinds;

    #[test]
    fn every_number_of_a_page_is_mixed() {
        let mut page = kinds::EAGLE;
        assert_eq!(
            page.numbers().count() * size_of::<f32>(),
            size_of::<super::Page>()
        );
    }
}
