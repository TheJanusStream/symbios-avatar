//! Where the colours of an animal with scales lie: patches said by how far along
//! it and how far round it they are, so a band is a band and a belly ends where
//! the belly's shields do.

use glam::{Vec2, Vec3};

use super::super::coat::step;
use super::super::marks::Own;
use super::net::Part;

/// A patch of a scaled skin. How far along is said in the numbers of the line:
/// nought the tail's tip, one its root, two the shoulders' end, three the back of
/// the skull, four the nose. How far round is in half girths from the back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Patch {
    /// The belly from this far round on, the underside of the tail and the throat,
    /// and the inside of the legs.
    Belly(f32),
    /// The back down to this far round, running out softly.
    Back(f32),
    /// Bands round it from one place along it to another: how many, and what share
    /// of the way to the next each takes.
    Bands(f32, f32, f32, f32),
    /// Lumps of no shape: how large, and what share of the skin they take.
    Mottle(f32, f32),
    /// Round spots: how large, and what share of them there is.
    Spots(f32, f32),
    /// Rings, each round a spot of what lies under it.
    Rings(f32, f32),
    /// A net of lines with meshes this large, and how wide its lines are.
    Net(f32, f32),
    /// A line along the side this far round, this half wide, from one place along
    /// it to another.
    Stripe(f32, f32, f32, f32),
    /// Everything between two places along it.
    Between(f32, f32),
    /// The crown and the bridge of the nose.
    Crown,
    /// From behind the eye to the corner of the mouth and the neck.
    Mask,
    /// The lips and the snout.
    Lips,
    /// Under the jaw.
    Throat,
    /// The legs from this far down them on.
    Legs(f32),
    /// The crest, the plates and the spines, from this share of their height on.
    Shields(f32),
    /// The rear edge of every scale.
    Edges,
    /// The keel down the middle of every scale.
    Keels,
    /// One scale here and there: what share.
    Flecks(f32),
    /// A dinosaur's bony frill from this share of the way to its rim on.
    Rim(f32),
    /// A round mark on either side of that frill: how far round from its top, how
    /// far from the skull to the rim, and how large, each in shares.
    Eyes(f32, f32, f32),
    /// Its horns, spikes and studs from this share of their length on.
    Horns(f32),
    /// Its beak.
    Beaks,
    /// No mark: that it is a coat of feathers, on a kind that has them.
    Feathers,
    /// No mark either: that its upper teeth show past the lips, as films have it.
    Bared,
    /// Its long feathers from this share of their length on.
    Plumes(f32),
    /// Bars across them, this many.
    Barred(f32),
}

/// A place on a scaled skin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub part: Part,
    /// The place's own numbers: see [`Part`].
    pub on: Vec3,
    /// Along the animal and round it from the middle of its back in withers'
    /// heights, and which of its parts: what lumps are looked up by.
    pub lay: Vec3,
    /// Where it is, in withers' heights: what runs over from the body onto a leg is
    /// looked up by.
    pub at: Vec3,
    /// How far along its own scale it lies, from the root to the free edge, and how
    /// far off the scale's middle.
    pub scale: [f32; 2],
    /// A number of that scale's own.
    pub own: f32,
    /// How far the skin there looks inward, to the other side of the body.
    pub inward: f32,
}

/// How near the nearest seed of a loose grid is, in shares of its mesh: to the
/// first and to the second, and a number of the first's.
pub(in crate::animal) fn seeds(own: &Own, at: Vec3, loose: f32) -> [f32; 3] {
    let floor = at.floor();
    let mut near = [f32::MAX, f32::MAX, 0.0];
    for dx in -1..=1 {
        for dy in -1..=1 {
            let (x, y) = (floor.x as i32 + dx, floor.y as i32 + dy);
            let off = |z: i32| 0.5 + (own.cell(x, y, z) - 0.5) * loose;
            let seed = Vec3::new(x as f32 + off(5), y as f32 + off(9), at.z);
            let far = at.distance(seed);
            if far < near[0] {
                near = [far, near[0], own.cell(x, y, 17)];
            } else if far < near[1] {
                near[1] = far;
            }
        }
    }
    near
}

/// How far down a scale's free edge runs at `x` across it from its middle.
pub(super) fn leaf(x: f32) -> f32 {
    let x = x.abs();
    1.0 - 0.45 * x * x.sqrt()
}

impl Patch {
    /// Whether it lies on a part of every scale, and not on some scales whole.
    pub(super) fn within(self) -> bool {
        matches!(self, Self::Edges | Self::Keels)
    }

    /// How much of the patch a spot is.
    pub(super) fn much(self, spot: &Spot, own: &Own) -> f32 {
        let Spot { part, on, lay, .. } = *spot;
        let leg = matches!(part, Part::Leg | Part::Toe);
        match self {
            Self::Edges => return step(0.66, 0.92, spot.scale[0]),
            Self::Keels => {
                return step(0.20, 0.06, spot.scale[1].abs()) * step(0.15, 0.4, spot.scale[0]);
            }
            Self::Flecks(share) => return f32::from(u8::from(spot.own < share)),
            Self::Shields(from) if part == Part::Shield => {
                return step(from - 0.05, from + 0.25, on.x);
            }
            Self::Shields(_) => return 0.0,
            Self::Horns(from) => {
                let own = part == Part::Horn;
                return f32::from(u8::from(own)) * step(from - 0.12, from + 0.12, on.x);
            }
            Self::Beaks => return f32::from(u8::from(part == Part::Beak)),
            Self::Feathers | Self::Bared => return 0.0,
            Self::Plumes(from) => {
                let own = part == Part::Plume;
                return f32::from(u8::from(own)) * step(from - 0.10, from + 0.10, on.x);
            }
            Self::Barred(many) => {
                let own = part == Part::Plume && on.x > 0.12;
                let bar = (on.x * many + 0.35 * on.y * on.y + on.z).fract();
                return f32::from(u8::from(own)) * step(0.40, 0.30, (bar - 0.5).abs() + 0.12);
            }
            Self::Rim(_) | Self::Eyes(..) if part != Part::Frill => return 0.0,
            Self::Legs(from) if leg => {
                let down = if part == Part::Toe { 2.0 } else { on.x };
                return step(
                    from - 0.15,
                    from + 0.15,
                    down + (own.noise(lay * 3.1) - 0.5) * 0.3,
                );
            }
            Self::Legs(_) => return 0.0,
            _ => {}
        }
        if leg {
            self.on_leg(spot, own)
        } else if part == Part::Body {
            self.on_body(spot, own)
        } else if part == Part::Frill {
            self.on_frill(spot, own)
        } else {
            0.0
        }
    }

    /// Marks that lie anywhere, `small` times as close as on the flank.
    fn strewn(self, spot: &Spot, own: &Own, small: f32) -> f32 {
        let lay = spot.lay;
        match self {
            Self::Mottle(size, share) => {
                let at = spot.at / size;
                let lump = own.noise(at) * 0.66 + own.noise(at * 2.3) * 0.34;
                let edge = 0.74 - share * 0.52;
                step(edge - 0.035, edge + 0.035, lump)
            }
            Self::Spots(size, share) | Self::Rings(size, share) => {
                let [near, _, chance] = seeds(own, lay * small / size, 0.55);
                if chance > share {
                    return 0.0;
                }
                let r = 0.24 + 0.13 * chance / share.max(0.01);
                let full = step(r + 0.05, r - 0.05, near);
                if matches!(self, Self::Rings(..)) {
                    full * step(r * 0.50 - 0.05, r * 0.50 + 0.05, near)
                } else {
                    full
                }
            }
            Self::Net(size, wide) => {
                let [first, second, _] = seeds(own, lay * small / size, 0.8);
                step(wide * 1.3, wide * 0.6, second - first)
            }
            _ => 0.0,
        }
    }

    fn on_frill(self, spot: &Spot, own: &Own) -> f32 {
        let Spot { on, lay, .. } = *spot;
        let wander = own.noise(lay * 6.1) - 0.5;
        match self {
            Self::Rim(from) => step(from - 0.05, from + 0.05, on.x + wander * 0.12),
            Self::Eyes(round, out, size) => {
                let far = Vec2::new((on.y - round) * 1.7, on.x - out).length();
                step(size * 1.06, size * 0.94, far + wander * 0.05)
            }
            Self::Mottle(..) | Self::Spots(..) | Self::Rings(..) | Self::Net(..) => {
                self.strewn(spot, own, 1.6)
            }
            _ => 0.0,
        }
    }

    fn on_leg(self, spot: &Spot, own: &Own) -> f32 {
        let on = spot.on;
        match self {
            // The side of the leg that looks at the other one.
            Self::Belly(_) => 0.8 * step(0.15, 0.55, spot.inward) * step(1.7, 1.0, on.x),
            Self::Back(_) => 0.0,
            _ => self.strewn(spot, own, 1.5),
        }
    }

    fn on_body(self, spot: &Spot, own: &Own) -> f32 {
        let Spot { on, lay, .. } = *spot;
        let wander = own.noise(lay * 3.1) - 0.5;
        let between = |from: f32, to: f32, soft: f32| {
            step(from - soft, from + soft, on.x) * step(to + soft, to - soft, on.x)
        };
        match self {
            Self::Belly(from) => step(from - 0.03, from + 0.03, on.y + wander * 0.02),
            Self::Back(to) => step(to * 1.25, to * 0.55, on.y + wander * 0.16),
            Self::Bands(from, to, many, wide) => {
                let run = (on.x - from) / (to - from) * many + wander * 0.25 + own.turn() * 0.6;
                let off = (run - run.floor() - 0.5).abs() * 2.0;
                let half = wide * (1.0 + (own.noise(lay * 5.3) - 0.5) * 0.7);
                step(half + 0.10, half - 0.10, off) * between(from, to, 0.02)
            }
            Self::Stripe(at, half, from, to) => {
                step(half * 1.3, half * 0.7, (on.y - at + wander * 0.05).abs())
                    * between(from, to, 0.05)
            }
            Self::Between(from, to) => between(from - wander * 0.05, to - wander * 0.05, 0.04),
            Self::Crown => step(2.85, 3.05, on.x) * step(0.36, 0.20, on.y + wander * 0.06),
            Self::Mask => {
                let line = 0.34 + 0.10 * step(3.5, 2.8, on.x);
                step(0.10, 0.05, (on.y - line).abs()) * between(2.55, 3.56, 0.08)
            }
            Self::Lips => step(3.20, 3.45, on.x) * step(0.36, 0.46, on.y),
            Self::Throat => step(2.35, 2.75, on.x) * step(0.60, 0.72, on.y + wander * 0.05),
            // A head wears no large marks at full size. They change over at once: drawn
            // closer little by little, they would be pressed into lines.
            _ => self.strewn(spot, own, if on.x > 2.92 { 1.9 } else { 1.0 }),
        }
    }
}
