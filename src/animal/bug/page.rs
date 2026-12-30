//! The measures of an animal with its bones outside: an insect's, a spider's, a
//! scorpion's. All of them in lengths of one, whatever that is: the body is made
//! as high as its species stands when it is built.

/// At how many places along a lobe it is measured.
pub const ROWS: usize = 7;
/// How many pairs of legs there are at most.
pub const PAIRS: usize = 4;

/// One of the balls its body is made of: the hind part, the middle, the head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lobe {
    /// Where its middle line begins behind: how high, and how far to the front.
    pub from: [f32; 2],
    /// Where that line ends before.
    pub to: [f32; 2],
    /// How far the middle of the line is lifted over the straight one.
    pub bow: f32,
    /// How far it reaches up, down and to a side, from behind to before.
    pub rows: [[f32; 3]; ROWS],
    /// How much of its length either end takes to close.
    pub ends: [f32; 2],
    /// How square it is across: two is round, more is a box.
    pub square: f32,
}

/// A leg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leg {
    /// Where it leaves the body, its hip, its knee, its ankle and its tip: aside,
    /// up, to the front.
    pub at: [[f32; 3]; 5],
    /// How thick it is, half through: at the body, at the hip, where the thigh is
    /// thickest, at the knee, at the ankle and at the tip.
    pub thick: [f32; 6],
    /// How long its claws are.
    pub claws: f32,
    /// How long the thorns of its shin are.
    pub thorns: f32,
}

/// What a limb before the legs ends in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    /// A tip, as a leg has: a spider's feelers.
    Tip,
    /// A shin that shuts on the thigh like a pocket knife, thorns on both, these
    /// long.
    Scythe(f32),
    /// Two fingers and the palm they stand on: how long all of it is, how wide
    /// the palm.
    Pincer([f32; 2]),
}

/// A pair of limbs before the legs, which carries nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arm {
    /// Its bones.
    pub leg: Leg,
    /// What it ends in.
    pub hand: Hand,
}

/// What a feeler ends in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// Nothing.
    Plain,
    /// A knob, this thick.
    Knob(f32),
    /// Leaves side by side: how many, and how long.
    Leaves(u8, f32),
    /// The teeth of a comb down both sides, these long: a moth's.
    Comb(f32),
}

/// A feeler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feeler {
    /// Where it runs.
    pub at: [[f32; 3]; 4],
    /// How thick it is at its root and at its tip.
    pub thick: [f32; 2],
    /// What is at the tip.
    pub end: End,
}

/// A jaw, one of two that shut from the sides, or a fang.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jaw {
    /// Where it runs.
    pub at: [[f32; 3]; 4],
    /// How thick it is at its root, in the middle and at the tip.
    pub thick: [f32; 3],
    /// Its teeth: how far along it, how long, and how thick.
    pub teeth: &'static [[f32; 3]],
}

/// A horn in the middle of the head or of the back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horn {
    /// Whether it stands on the head, or else on the middle of the body.
    pub on_head: bool,
    /// Where it runs: up, and to the front.
    pub at: [[f32; 2]; 4],
    /// How thick it is at its root, in the middle and at the tip.
    pub thick: [f32; 3],
    /// How long the two ends are it parts into.
    pub fork: f32,
}

/// A tail in joints over the back, with a sting: a scorpion's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tail {
    /// Where its joints lie, the last the root of the sting: up, and to the front.
    pub at: [[f32; 2]; 6],
    /// Where the sting's tip is.
    pub tip: [f32; 2],
    /// How thick it is at the root, before the sting, and the sting's bulb.
    pub thick: [f32; 3],
}

/// The hard fore wings of a beetle, which lie shut over its back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cases {
    /// Their shape, as one ball.
    pub lobe: Lobe,
    /// How far round they reach, in half turns from the back.
    pub edge: f32,
    /// How thick they are.
    pub thick: f32,
}

/// The cut of a wing: see `wing.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    /// A bee's fore wing.
    Bee,
    /// Its hind one.
    BeeHind,
    /// A dragonfly's fore wing.
    Dragonfly,
    /// Its hind one.
    DragonflyHind,
    /// A butterfly's fore wing.
    Butterfly,
    /// Its hind one.
    ButterflyHind,
    /// A moth's fore wing.
    Moth,
    /// Its hind one.
    MothHind,
    /// The narrow leathery one of a grasshopper or a mantis.
    Leaf,
    /// The fan that lies folded under that.
    Fan,
}

/// A pair of wings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wing {
    /// Its outline.
    pub cut: Cut,
    /// Where it is hinged: aside, up, to the front.
    pub hinge: [f32; 3],
    /// How long it is, and how broad against the outline.
    pub size: [f32; 2],
    /// How it lies at rest, in turns of a circle: how far it is swept back from
    /// straight aside, how far it is raised, and how far it is rolled about itself.
    pub rest: [f32; 3],
    /// The same as it is spread in the air.
    pub spread: [f32; 3],
    /// Whether light passes through it.
    pub clear: bool,
    /// Whether its outer half lies folded under the inner one, as a beetle's does
    /// to fit under the cases.
    pub folded: bool,
}

/// An eye: where it is, half how large it is along the three axes, and how it is
/// turned outward.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// Where its middle is: aside, up, to the front.
    pub at: [f32; 3],
    /// Half how wide, high and long it is.
    pub size: [f32; 3],
}

/// As many of something as a body has, up to `N`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Few<T, const N: usize>([Option<T>; N]);

impl<T: Copy, const N: usize> Few<T, N> {
    /// These.
    #[must_use]
    pub const fn of(these: &[T]) -> Self {
        let mut all = [None; N];
        let mut k = 0;
        while k < these.len() {
            all[k] = Some(these[k]);
            k += 1;
        }
        Self(all)
    }

    /// Each of them.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter().flatten()
    }

    /// Each of them, to be changed.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.0.iter_mut().flatten()
    }

    /// The one in this place, if there are so many.
    #[must_use]
    pub fn get(&self, k: usize) -> Option<&T> {
        self.0.get(k)?.as_ref()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get(0).is_none()
    }
}

/// All of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    /// The hind part.
    pub hind: Lobe,
    /// How many joints that bends in.
    pub bends: u8,
    /// The middle, which the legs stand on.
    pub chest: Lobe,
    /// The head, unless it is one with the middle.
    pub head: Option<Lobe>,
    /// Its legs, from the front, of which this many pairs are there.
    pub legs: [Leg; PAIRS],
    /// How many pairs.
    pub pairs: u8,
    /// What it has before the legs.
    pub arm: Option<Arm>,
    /// Its feelers.
    pub feeler: Option<Feeler>,
    /// Its jaws.
    pub jaw: Option<Jaw>,
    /// Its horns.
    pub horns: Few<Horn, 2>,
    /// Its tail.
    pub tail: Option<Tail>,
    /// The hard cases of its wings.
    pub cases: Option<Cases>,
    /// Its wings, the fore ones first.
    pub wings: Few<Wing, 2>,
    /// Its eyes on the left, the largest first.
    pub eyes: Few<Eye, 4>,
}
