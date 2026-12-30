//! What an animal wears: where which colour lies, and how long the hair is.
//!
//! Everything is laid out on the neutral animal, whose skin every other's was
//! stretched from: a mask over the eyes is a mask over any animal's eyes. A
//! coat is a ground and a list of strokes over it, each a [`Place`] in one of
//! the coat's five [`Ink`]s, so changing five colours recolours an animal and
//! any pattern can lie on any species.

use glam::Vec3;

use super::bird::coat::{How, Where};
use super::face::Face;
use super::hide::NEUTRAL;
use super::marks::{self, Own};
use super::parts::{Nose, Part};
use super::sculpt::{HeadFrame, nose_at};
use crate::det::DetMath;

/// One of a coat's own colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    /// What most of it is.
    Ground,
    /// Its shade: a saddle, a mask, a stripe.
    Dark,
    /// Its light: a belly, a cheek, a bib.
    Light,
    /// A second colour: patches, a warm tone.
    Warm,
    /// Bare skin: the nose, the lips, the rims of the eyes.
    Leather,
}

/// Where a stroke lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// A patch of an animal with scales, by its own measure; nothing on any other.
    Scaly(super::scaled::coat::Patch),
    /// A patch of an animal with its bones outside, by its own measure; nothing on
    /// any other.
    Shell(super::bug::coat::Patch),
    /// What faces up.
    Back,
    /// A cape over the back and the flanks, down to this height.
    Saddle(f32),
    /// A line along the spine, this half wide.
    Spine(f32),
    /// The belly, the inside of the legs and the throat.
    Under,
    /// The breast.
    Bib,
    /// A ring round the neck.
    Collar,
    /// The legs below this height.
    Socks(f32),
    /// The sides and the underside of the face.
    Cheeks,
    /// The forehead down to the eyes.
    Mask,
    /// The upper side of the muzzle.
    Bridge,
    /// The whole muzzle before the eyes.
    Muzzle,
    /// A stripe down the middle of the face, this half wide.
    Blaze(f32),
    /// A spot over each eye.
    Brows,
    /// Round the eyes.
    Rims,
    /// The back of the ears.
    Ears,
    /// The inside of the ears.
    EarsWithin,
    /// The tail from this share of it on.
    TailFrom(f32),
    /// The upper side of the tail.
    TailTop,
    /// Patches over this share of the body.
    Patches(f32),
    /// Round spots.
    Spots,
    /// A cat's stripes.
    Stripes,
    /// Hair by hair among the others.
    Ticks,
    /// Where a lion's mane is, on whoever has one.
    Mane,
    /// The head and the upper neck: an eagle's white one.
    Hood,
    /// Wherever it has feathers.
    Plumes,
    /// A bird's bare skin: the toes and the shank over them.
    Scales,
    /// The belly, the throat and the inside of the legs as short hair shows them:
    /// [`Self::Under`] with a cleaner border, and not under the tail.
    Below,
    /// A tiger's stripes: long, sparse and pointed.
    Slashes,
    /// A zebra's: broad and all the way round.
    Bands,
    /// A leopard's broken rings, and full spots on its legs and its face.
    Rosettes,
    /// What is within those rings.
    RosetteHearts,
    /// A snow leopard's: larger, softer, further apart.
    Clouds,
    /// What is within those.
    CloudHearts,
    /// A fawn's small spots over the back and the flanks.
    Dots,
    /// Pale rounds, close to each other, as a grey horse has.
    Dapples,
    /// A few large patches with a clear edge, over this share of the body. Another
    /// share lays them elsewhere.
    Pied(f32),
    /// Patches that lie elsewhere than [`Self::Patches`], for a third colour.
    Blotches(f32),
    /// A patch round each eye, drawn out and down.
    Goggles,
    /// A band over the shoulders and the whole forelegs.
    Yoke,
    /// The hind legs below this height.
    Hindlegs(f32),
    /// Round the root of the tail as far as this, and under the tail.
    Rump(f32),
    /// A line over the withers and down each shoulder, this half wide.
    Cross(f32),
    /// The line a mane stands on, from the withers to the brow, this half wide.
    Crest(f32),
    /// The neck.
    Neck,
    /// The face from this share of the head on to the nose.
    Snout(f32),
    /// A band low along the flank.
    Flank,
    /// A belt round the trunk, this far from the withers; one over the shoulders
    /// takes the forelegs in.
    Belt(f32),
    /// A spot on the back of each ear.
    EarSpots,
    /// Lines along the body, as young boars have.
    Lines,
    /// A bird's: which of its feathers, what of each, and a colour of its own in
    /// the ink's stead. It lies nowhere on any other animal.
    Plume(Where, How, Option<[f32; 3]>),
    /// The ears from this share of them to their tips.
    EarTips(f32),
    /// A stripe from the nose over each eye and the ear behind it: a badger's.
    EyeStripes,
    /// A raccoon's mask: over both eyes and down the cheeks.
    Bandit,
    /// So many rings round the tail, and its tip.
    Rings(f32),
    /// The creases of a skin that has no hair, which stands in folds with it.
    Folds,
    /// Large patches with a net of light lines between them: a giraffe's.
    Tiles,
    /// The rim of every scale, on an animal whose feathers this makes scales: a
    /// qilin's.
    Mail,
}

/// One colour laid over what lies under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// Where.
    pub place: Place,
    /// In which colour.
    pub ink: Ink,
    /// How much of it.
    pub much: f32,
}

/// How long the hair is, in shares of the withers' height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hair {
    /// Over the trunk.
    pub body: f32,
    /// Round the neck and over the shoulders.
    pub ruff: f32,
    /// Under the belly and behind the legs.
    pub belly: f32,
    /// On the tail.
    pub tail: f32,
    /// On the legs.
    pub legs: f32,
    /// On the face.
    pub face: f32,
    /// On the ears.
    pub ears: f32,
    /// A lion's mane: round the face, over the neck and down the chest. An
    /// animal that has none has nought.
    pub mane: f32,
    /// How far back from the beak it has feathers and not hair, in shares of
    /// the withers' height: to the end of the neck at 0.4, to the last ribs at
    /// one. An animal that has none has nought.
    pub plumes: f32,
    /// How high its fore legs are bare and scaled, a bird's: in shares of the
    /// withers' height.
    pub scaled: f32,
}

/// A coat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    /// What it is called.
    pub name: &'static str,
    /// Its colours in linear light, in the order of [`Ink`].
    pub inks: [[f32; 3]; 5],
    /// What lies on the ground, first to last.
    pub strokes: &'static [Stroke],
}

/// A spot of the skin, by where it is on the neutral animal.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    /// What it is a place of.
    pub(super) part: Part,
    /// Where on the part, by its own measure.
    pub(super) on: Vec3,
    /// Where on the neutral animal.
    pub(super) at: Vec3,
    /// Which way the skin faces there.
    pub(super) out: Vec3,
}

pub(super) fn step(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A number between nought and one for a cell of a grid.
pub(super) fn cell(x: i32, y: i32, z: i32) -> f32 {
    let mut h =
        (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ z.wrapping_mul(1_274_126_177))
            .cast_unsigned();
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Soft noise between nought and one, a lump to a unit.
pub(super) fn noise(at: Vec3) -> f32 {
    let floor = at.floor();
    let share = at - floor;
    let share = share * share * (Vec3::splat(3.0) - 2.0 * share);
    let (x, y, z) = (floor.x as i32, floor.y as i32, floor.z as i32);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let row = |y: i32, z: i32| mix(cell(x, y, z), cell(x + 1, y, z), share.x);
    mix(
        mix(row(y, z), row(y + 1, z), share.y),
        mix(row(y, z + 1), row(y + 1, z + 1), share.y),
        share.z,
    )
}

/// The landmarks of the neutral animal every stroke is laid out by.
pub(super) struct Chart {
    head: HeadFrame,
    face: Face,
    /// The middle of the eye x is above nought on, and its globe's radius.
    eye: Vec3,
    globe: f32,
    /// The nose's middle, in shares of the head.
    nose: [f32; 2],
    /// What the hair says of them: [`Hair::mane`], [`Hair::plumes`] and
    /// [`Hair::scaled`].
    mane: f32,
    plumes: f32,
    scaled: f32,
    kind: Nose,
    own: Own,
}

/// What is known of a spot before any stroke is asked for.
pub(super) struct Seen {
    pub(super) spot: Spot,
    /// In shares of the head: across from the middle, up, along.
    pub(super) face: Vec3,
    /// How much of the spot belongs to the head.
    pub(super) head: f32,
    /// A slow wander, about nought.
    pub(super) wander: f32,
    /// How far from the middle of the nearer eye, in radii of its globe.
    eye: f32,
}

impl Chart {
    /// The chart of an animal with this hair and nose, whose marks lie where
    /// this number of its own puts them.
    pub(super) fn new(hair: &Hair, kind: Nose, marks: u16) -> Self {
        let head = HeadFrame::of(&NEUTRAL);
        let [along, _, up, radius, _] = NEUTRAL.eye;
        Self {
            head,
            face: Face::of(&NEUTRAL),
            eye: head.at(NEUTRAL.eye_out(), up, along),
            globe: radius * NEUTRAL.head[3],
            nose: nose_at(&NEUTRAL),
            mane: hair.mane,
            plumes: hair.plumes,
            scaled: hair.scaled,
            kind,
            own: Own::of(marks),
        }
    }

    pub(super) fn see(&self, spot: Spot) -> Seen {
        let at = spot.at;
        let one = Vec3::new(at.x.abs(), at.y, at.z);
        let mut face = self.head.local(one);
        if spot.part == Part::Trunk {
            // All of a trunk is the upper side of the muzzle it grows out of.
            face = Vec3::new(0.02 * face.x.signum(), 0.02 + 0.10 * spot.on.y, 0.72);
        }
        let head = if spot.part == Part::Hide {
            step(-0.22, 0.06, face.z) * step(-0.62, -0.40, face.y)
        } else if spot.part == Part::Trunk {
            1.0
        } else {
            0.0
        };
        Seen {
            spot,
            face,
            head,
            wander: noise(at * 14.0) - 0.5,
            eye: (one - self.eye).length() / self.globe,
        }
    }

    /// How much of a spot lies under a lion's mane.
    pub(super) fn mane(&self, seen: &Seen) -> f32 {
        let Spot { part, at, .. } = seen.spot;
        if self.mane <= 0.0 || part != Part::Hide {
            return 0.0;
        }
        // It frames the face: from the brow behind the eyes and under the jaw.
        let [up, along] = [seen.face.y, seen.face.z];
        let rim = 0.20 + 0.10 * step(-0.02, -0.16, up) - 0.05 * step(0.05, 0.20, up);
        let face = step(rim + 0.05, rim - 0.04, along + seen.wander * 0.04);
        // Behind it ends over the shoulders, below at the elbows.
        let back = at.z + (at.y - 0.8) * 0.30 + seen.wander * 0.10;
        let trunk = step(-0.10, 0.06, back) * step(0.44, 0.58, at.y);
        let leg = step(0.62, 0.52, at.y) * step(0.05, 0.08, at.x.abs());
        trunk * (1.0 - leg) * (1.0 - seen.head * (1.0 - face))
    }

    /// Whether the animal has any feathers.
    pub(super) fn feathered(&self) -> bool {
        self.plumes > 0.0
    }

    /// How much of a spot has feathers.
    pub(super) fn plumed(&self, seen: &Seen) -> f32 {
        let Spot { part, on, at, out } = seen.spot;
        if !self.feathered() || part != Part::Hide || on.x < -0.0004 {
            return 0.0;
        }
        let end = 0.42 - self.plumes - 0.10 * (at.y - 0.8);
        // A hind leg is behind it all, a fore leg feathered as far as it is
        // not scaled.
        let back = step(end - 0.03, end + 0.03, at.z + seen.wander * 0.10);
        let bare = self.scales(seen);
        // It has none on its lids and round the slit of its mouth.
        let eye = step(1.08, 1.22, seen.eye);
        let under = step(-0.98, -0.80, out.y).max(step(0.02, 0.10, at.z));
        back * (1.0 - bare) * eye * under
    }

    /// How much of a spot is a bird's bare, scaled skin.
    pub(super) fn scales(&self, seen: &Seen) -> f32 {
        let Spot { part, on, at, .. } = seen.spot;
        match part {
            Part::Foot => on.y * (1.0 - on.x),
            Part::Hide if self.scaled > 0.0 && at.z > -0.35 => step(
                self.scaled + 0.004,
                self.scaled - 0.004,
                at.y + seen.wander * 0.02,
            ),
            _ => 0.0,
        }
    }

    /// Where a spot lies seen from the middle of the nose, in the radii its
    /// leather has on the neutral animal: across, up, and to the front.
    fn off_nose(&self, seen: &Seen) -> Vec3 {
        let [up, along] = self.nose;
        Vec3::new(
            seen.face.x / 0.066,
            (seen.face.y - up) / 0.047,
            (seen.face.z - along) / 0.062,
        )
    }

    /// How much of the nose's leather a spot is.
    pub(super) fn nose(&self, seen: &Seen) -> f32 {
        if seen.head == 0.0 || seen.face.z < 0.8 {
            return 0.0;
        }
        let off = self.off_nose(seen);
        match self.kind {
            Nose::Button => step(1.10, 0.96, off.length()),
            Nose::Triangle => {
                // Wide above, and drawn in to the line that splits the lip.
                let low = ((0.50 - off.y) / 1.30).clamp(0.0, 1.0);
                let half = 0.86 - 0.66 * low * low.sqrt();
                let side = step(half + 0.10, half - 0.02, off.x);
                let above = step(0.66, 0.54, off.y + 0.22 * off.x * off.x);
                side * above * step(-0.98, -0.86, off.y) * step(-0.25, 0.0, off.z)
            }
            Nose::Plate => {
                let [x, y] = [off.x / 1.04, off.y / 1.02].map(|own| own * own * own.abs());
                step(1.08, 0.90, x.abs() + y.abs()) * step(-0.45, -0.20, off.z)
            }
            Nose::Soft => 0.0,
            Nose::Wet => {
                // Broad between the nostrils, and narrower down to the lip.
                let line = (seen.face.y - self.face.line(seen.face.z)) / 0.047;
                let low = (-off.y / 1.6).clamp(0.0, 1.0);
                let half = 1.0 - 0.62 * low.sqrt() * low;
                let side = step(half + 0.10, half - 0.04, off.x + 0.25 * off.y.max(0.0));
                side * step(0.98, 0.84, off.y) * step(-0.05, 0.10, line) * step(-0.35, -0.10, off.z)
            }
        }
    }

    /// How deep in a nostril it is.
    pub(super) fn nostril(&self, seen: &Seen) -> f32 {
        if seen.head == 0.0 || seen.face.z < 0.88 {
            return 0.0;
        }
        let off = self.off_nose(seen);
        // Where one lies, how large it is, and how far its slit runs back.
        let (at, wide) = match self.kind {
            Nose::Button => (Vec3::new(0.44, -0.085, 0.355), Vec3::new(0.24, 0.28, 0.48)),
            Nose::Triangle => (Vec3::new(0.40, -0.24, 0.80), Vec3::new(0.21, 0.13, 0.60)),
            Nose::Plate => (Vec3::new(0.46, -0.12, 0.70), Vec3::new(0.27, 0.27, 0.60)),
            Nose::Soft => (Vec3::new(0.68, 0.10, 0.45), Vec3::new(0.30, 0.62, 0.75)),
            Nose::Wet => (Vec3::new(0.74, 0.02, 0.45), Vec3::new(0.21, 0.40, 0.70)),
        };
        step(1.15, 0.60, ((off - at) / wide).length())
    }

    /// How much of a dark spot a whisker grows from it is, on a cat's lips.
    pub(super) fn whisker(&self, seen: &Seen) -> f32 {
        if self.kind != Nose::Triangle || seen.head < 0.5 || seen.face.z < 0.76 {
            return 0.0;
        }
        const APART: [f32; 2] = [0.030, 0.021];
        let up = (seen.face.y - self.face.line(seen.face.z) - 0.018) / APART[1];
        let row = up.round();
        // Every other row stands between the spots of its neighbours.
        let on = (seen.face.z - 0.785) / APART[0] + 0.5 * row;
        if !(0.0..=2.0).contains(&row) || seen.face.x < 0.030 || seen.face.z > 0.99 {
            return 0.0;
        }
        let off = Vec3::new((on - on.round()) * APART[0], (up - row) * APART[1], 0.0);
        step(0.0080, 0.0030, off.length())
    }

    /// How dusky the soft skin round a horse's nostrils and lips is, where the
    /// hair is too short to hide it.
    pub(super) fn dusk(&self, seen: &Seen) -> f32 {
        if self.kind != Nose::Soft {
            return 0.0;
        }
        seen.head * step(0.78, 0.93, seen.face.z + seen.wander * 0.06)
    }

    /// How much of the inside of the mouth, of the lids or of the lips it is.
    pub(super) fn within(&self, seen: &Seen) -> f32 {
        if seen.spot.part != Part::Hide {
            return 0.0;
        }
        step(-0.0012, -0.0050, seen.spot.on.x)
    }

    /// How near the slit between the lips it is.
    pub(super) fn lips(&self, seen: &Seen) -> f32 {
        if seen.head < 0.5 || seen.face.z < 0.55 {
            return 0.0;
        }
        // It runs out to a point at their corner.
        let ends = step(-0.012, 0.09, seen.face.z - self.face.corner());
        let lips = step(
            0.006 + 0.006 * ends,
            0.003 + 0.003 * ends,
            self.face.from_line(seen.face),
        );
        lips.max(self.split(seen))
    }

    /// How near the line it is that splits an upper lip up to the nose.
    fn split(&self, seen: &Seen) -> f32 {
        if self.kind != Nose::Triangle || seen.face.z < 0.9 {
            return 0.0;
        }
        let above = seen.face.y > self.face.line(seen.face.z);
        let off = self.off_nose(seen);
        if above && off.y < -0.5 {
            step(0.0070, 0.0025, seen.face.x)
        } else {
            0.0
        }
    }

    /// How near the rim of the lids it is.
    pub(super) fn rims(&self, seen: &Seen) -> f32 {
        if seen.head < 0.5 {
            return 0.0;
        }
        if seen.eye > 2.0 {
            return 0.0;
        }
        let own = self.face.from_eye(seen.spot.at);
        let [_, y, high] = Face::slit(own);
        step(0.17, 0.07, y.abs() - high) * step(-0.6, -0.2, own.z)
    }

    /// How much of a place a spot is.
    pub(super) fn much(&self, place: Place, seen: &Seen) -> f32 {
        let Seen {
            spot,
            face,
            head,
            wander,
            eye,
        } = *seen;
        let Spot { part, on, at, out } = spot;
        let body = if part == Part::Hide { 1.0 - head } else { 0.0 };
        let leg = |high: f32, soft: f32| step(high + soft, high - soft, at.y + wander * 0.05);
        let tail = part == Part::Tail;
        let ear = part == Part::Ear;
        match place {
            Place::Back => {
                if tail {
                    return step(0.0, 0.8, on.y + wander * 0.4);
                }
                body * step(0.30, 0.85, out.y + wander * 0.4) * step(0.55, 0.70, at.y)
            }
            Place::Saddle(low) => {
                let ends = step(-0.93, -0.80, at.z) * step(0.34, 0.16, at.z - (at.y - 0.9) * 0.3);
                body * step(low - 0.03, low + 0.05, at.y + wander * 0.10) * ends
            }
            Place::Spine(wide) => {
                if tail {
                    return step(0.55, 0.9, on.y);
                }
                body * step(wide * 1.5, wide * 0.6, at.x.abs() + wander * 0.02)
                    * step(0.2, 0.6, out.y)
            }
            Place::Under => {
                let inward = -out.x * at.x.signum();
                let legs = step(0.15, 0.75, inward + wander * 0.3) * step(0.66, 0.52, at.y);
                let belly =
                    step(0.15, -0.55, out.y + wander * 0.4) * step(0.70, 0.60, at.y + at.z * 0.1);
                let throat = step(-0.05, -0.70, out.y + wander * 0.3) * step(0.05, 0.16, at.z);
                let under = if tail { step(0.1, -0.7, on.y) } else { 0.0 };
                (body * legs.max(belly).max(throat)).max(under)
            }
            Place::Bib => {
                body * step(0.06, 0.18, at.z + wander * 0.05)
                    * step(0.50, 0.58, at.y)
                    * step(0.35, -0.25, out.y + wander * 0.3)
            }
            Place::Collar => {
                let along = at.z - (at.y - 0.9) * 0.55;
                body * step(0.02, 0.07, along + wander * 0.05)
                    * step(0.25, 0.19, along + wander * 0.05)
                    * step(0.55, 0.62, at.y)
            }
            Place::Socks(high) => {
                if part == Part::Foot {
                    return 1.0;
                }
                body * leg(high, 0.045)
            }
            Place::Cheeks => {
                head * step(0.05, -0.08, face.y + wander * 0.04) * step(-0.02, 0.16, face.z)
            }
            Place::Mask => {
                head * step(0.09, 0.16, face.y + wander * 0.03) * step(0.62, 0.42, face.z)
            }
            Place::Bridge => {
                head * step(0.50, 0.66, face.z) * step(0.35, 0.75, out.y + 0.25 * out.z)
            }
            Place::Muzzle => head * step(0.52, 0.66, face.z + wander * 0.05),
            Place::Blaze(wide) => {
                head * step(wide * 1.4, wide * 0.7, face.x + wander * 0.02)
                    * step(0.10, 0.25, face.z)
                    * step(-0.05, 0.02, face.y)
            }
            Place::Brows => {
                let off = Vec3::new(face.x - 0.10, face.y - 0.165, (face.z - 0.47) * 0.7);
                head * step(0.075, 0.020, off.length() + wander * 0.02)
            }
            Place::Rims => head * step(1.75, 1.25, eye + wander * 0.3),
            Place::Ears => {
                if ear {
                    (1.0 - on.z) * step(0.0, 0.25, on.x + wander * 0.2)
                } else {
                    0.0
                }
            }
            Place::EarsWithin => {
                if ear {
                    on.z * step(1.05, 0.80, on.y.abs())
                } else {
                    0.0
                }
            }
            Place::TailFrom(share) => {
                if tail {
                    step(share - 0.05, share + 0.05, on.x + wander * 0.06)
                } else {
                    0.0
                }
            }
            Place::TailTop => {
                if tail {
                    step(0.1, 0.8, on.y + wander * 0.3)
                } else {
                    0.0
                }
            }
            Place::Patches(share) => {
                let at = Vec3::new(at.x * 1.2 + 3.1, at.y * 1.1, at.z);
                let lump = self.own.noise(at * 4.2) * 0.72 + self.own.noise(at * 9.0) * 0.28;
                step(0.70 - share * 0.5 - 0.025, 0.70 - share * 0.5 + 0.025, lump)
            }
            Place::Spots => {
                let own = at * 11.0;
                let floor = own.floor();
                let mut near = f32::MAX;
                for k in 0..27 {
                    let c = floor + Vec3::new((k % 3) as f32, (k / 3 % 3) as f32, (k / 9) as f32)
                        - Vec3::ONE;
                    let (x, y, z) = (c.x as i32, c.y as i32, c.z as i32);
                    let chance = |x, y, z| self.own.cell(x, y, z);
                    let seed = c + Vec3::new(chance(x, y, z), chance(y, z, x), chance(z, x, y));
                    let size = 0.30 + 0.24 * chance(x + 7, y, z);
                    near = near.min((own - seed).length() - size);
                }
                step(0.06, -0.06, near + wander * 0.2)
            }
            Place::Stripes => self.stripes(seen),
            Place::Ticks => 1.0,
            Place::Mane => self.mane(seen),
            Place::Hood => {
                let along = at.z + (at.y - 0.9) * 0.45 + wander * 0.06;
                if ear {
                    1.0
                } else {
                    head.max(body * step(0.20, 0.23, along))
                }
            }
            Place::Plumes => self.plumed(seen),
            Place::Scales => self.scales(seen),
            Place::Scaly(_) | Place::Shell(_) => 0.0,
            _ => marks::much(place, seen, &self.own),
        }
    }

    /// A tabby's: over the ribs, round the legs and the tail, an M on the brow
    /// and a line back from each eye.
    fn stripes(&self, seen: &Seen) -> f32 {
        let Seen {
            spot: Spot { part, on, at, .. },
            face,
            head,
            wander,
            ..
        } = *seen;
        let turn = self.own.turn() * std::f32::consts::TAU;
        let wave = match part {
            Part::Tail => (on.x * 44.0).det_sin(),
            Part::Ear | Part::Foot | Part::Trunk => -1.0,
            Part::Hide if head > 0.5 => {
                // Lines up the forehead, and from the eye back over the cheek.
                (face.x * 62.0 + wander * 0.6).det_cos() * step(0.12, 0.2, face.y)
                    + (face.y * 46.0 - face.z * 18.0).det_sin()
                        * step(0.13, 0.22, face.x)
                        * step(0.62, 0.45, face.z)
                        * 0.8
            }
            Part::Hide if at.y < 0.46 => (at.y * 62.0 + wander * 2.0 + turn).det_sin(),
            Part::Hide => {
                // Where they begin and how they sway is each cat's own.
                let sway = (at.y * 6.0 + turn).det_sin() * 1.4;
                (at.z * 58.0 + wander * 6.0 + sway + turn).det_sin()
            }
        };
        step(0.10, 0.75, wave)
    }

    /// How long the hair is at a spot, in shares of the withers' height.
    pub(super) fn length(&self, hair: &Hair, seen: &Seen) -> f32 {
        let Seen {
            spot: Spot { part, on, at, out },
            face,
            head,
            eye,
            ..
        } = *seen;
        match part {
            Part::Foot => return hair.legs * 0.35 * (1.0 - on.x) * (1.0 - on.y),
            Part::Ear => {
                let rim = step(0.95, 0.60, on.y.abs());
                return hair.ears * step(1.0, 0.6, on.x) * rim * (1.0 - 0.4 * on.z);
            }
            // Bristles, and none at its end.
            Part::Trunk => return hair.face * 0.45 * step(0.95, 0.70, on.x),
            Part::Tail if on.x < 0.0 => return 0.0,
            Part::Tail => return hair.tail * (0.35 + 0.65 * step(0.0, 0.30, on.x)),
            Part::Hide => {}
        }
        let bare = 1.0 - step(-0.0004, -0.0022, on.x);
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let ruff = step(-0.42, 0.14, at.z + (at.y - 0.8) * 0.25) * step(0.50, 0.72, at.y);
        let low = step(0.05, -0.6, out.y) * step(0.68, 0.55, at.y);
        // From the hip and the elbow down it gets shorter all the way to the
        // hock and the wrist.
        let leg = step(0.72, 0.30, at.y) * step(0.045, 0.085, at.x.abs());
        let mut long = mix(hair.body, hair.ruff, ruff);
        long = mix(long, hair.belly, low);
        // Longer behind a leg than before it.
        long = mix(long, hair.legs * (0.8 + 0.6 * step(0.2, -0.8, out.z)), leg);
        // The face is short before the ears, and shorter to the nose, but the
        // ruff comes forward under the cheeks.
        let front = step(-0.10, 0.30, face.z - (0.05 - face.y).max(0.0) * 0.55);
        let own = hair.face
            * (1.0 - 0.55 * step(0.55, 0.80, face.z))
            * step(1.05, 2.3, eye)
            * (1.0 - self.nose(seen))
            * (1.0 - self.lips(seen));
        long = mix(long, own, head * front);
        // Shorter at the brow than down the neck and the chest.
        let mane = hair.mane * (0.62 + 0.38 * step(0.10, -0.25, face.z));
        mix(long, mane, self.mane(seen)) * bare * (1.0 - self.scales(seen))
    }

    /// Which way the hair lies on the neutral animal, along its skin.
    pub(super) fn lie(&self, spot: &Spot) -> Vec3 {
        let Spot { part, at, out, .. } = *spot;
        let back = -self.head.forward();
        let run = match part {
            Part::Foot => Vec3::new(0.0, -1.0, 0.35),
            Part::Ear => Vec3::new(at.x.signum() * 0.25, 1.0, 0.0),
            Part::Trunk => Vec3::new(0.0, -1.0, 0.15),
            Part::Tail => {
                let [mut run, mut near] = [Vec3::NEG_Y, Vec3::MAX];
                for pair in NEUTRAL.tail.windows(2) {
                    let [a, b] = [pair[0], pair[1]].map(|[y, z, _]| Vec3::new(0.0, y, z));
                    let off = at - (a + b) * 0.5;
                    if off.length_squared() < near.length_squared() {
                        (run, near) = ((b - a).normalize(), off);
                    }
                }
                run
            }
            Part::Hide => {
                let leg = step(0.62, 0.42, at.y);
                let trunk = Vec3::new(0.0, -0.40 - 0.6 * step(0.0, 0.25, at.z), -1.0).normalize();
                let on = trunk.lerp(Vec3::new(0.0, -1.0, -0.25), leg);
                let face = self.head.local(at);
                let head = step(-0.35, 0.10, face.z) * step(-0.9, -0.5, face.y);
                // Over the cheeks it fans down and back.
                let fan = Vec3::new(0.0, -0.5 * step(0.05, -0.15, face.y), 0.0);
                on.lerp(back + fan, head)
            }
        };
        (run - out * run.dot(out)).normalize_or_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animal::Hide;

    #[test]
    fn every_kind_of_nose_has_its_own_leather_with_the_nostrils_on_it() {
        let seen = |chart: &Chart, at: Vec3| {
            chart.see(Spot {
                part: Part::Hide,
                on: Vec3::ZERO,
                at,
                out: Vec3::Z,
            })
        };
        let hide = Hide::get();
        let skin: Vec<Vec3> = (0..hide.points.len())
            .filter(|&point| hide.level[point] == 0.0)
            .map(|point| hide.points[point])
            .collect();
        for kind in [
            Nose::Button,
            Nose::Triangle,
            Nose::Plate,
            Nose::Soft,
            Nose::Wet,
        ] {
            let chart = Chart::new(&super::super::species::GREY_WOLF.hair, kind, 0);
            let count = |of: &dyn Fn(&Seen) -> f32| {
                skin.iter()
                    .filter(|&&at| of(&seen(&chart, at)) > 0.5)
                    .count()
            };
            let leather = count(&|own| chart.nose(own));
            let holes = count(&|own| chart.nostril(own));
            assert_eq!(leather == 0, kind == Nose::Soft, "{kind:?}: {leather}");
            assert!(holes <= leather.max(40), "{kind:?}: {holes} on {leather}");
            for &at in &skin {
                let own = seen(&chart, at);
                let under = chart.nose(&own).max(chart.dusk(&own));
                assert!(
                    chart.nostril(&own) < 0.6 || under > 0.4,
                    "{kind:?}: a nostril at {at} beside the nose"
                );
            }
        }
    }
}
