//! Where the colours of an animal with its bones outside lie: patches said by the
//! piece they are on, how far along it and how far round it.

use glam::{Vec2, Vec3};

use super::super::coat::step;
use super::super::marks::Own;
use super::net::Piece;

/// A patch of one, or what a place of it is like. How far along is a share of the
/// piece, a leg's four pieces a quarter each; how far round is in half turns from
/// the top, or from what lies outward on a leg.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Patch {
    /// All of a piece.
    All(Piece),
    /// All its legs, and the limbs before them, from this far down them on.
    Legs(f32),
    /// A piece from one place along it to another.
    Along(Piece, f32, f32),
    /// Bands round a piece, evenly from one place along it to another: how many,
    /// and what share of the way to the next each takes.
    Bands(Piece, f32, f32, f32, f32),
    /// Rings round each piece of every leg, at its far end: how wide.
    Knees(f32),
    /// The underside of a piece from this far round on.
    Below(Piece, f32),
    /// A line along a piece this far round it, and half how wide.
    Line(Piece, f32, f32),
    /// Round spots on a piece: where along it and round it, and how large against
    /// the piece's length.
    Spots(Piece, &'static [[f32; 3]]),
    /// Lumps of no shape on a piece: how large, and what share of it they take.
    Mottle(Piece, f32, f32),
    /// The veins of the wings, this wide.
    Veins(f32),
    /// The margin of the wings from this far out on.
    Margin(f32),
    /// Light dots in the margin of the wings, in this many rows.
    Dots(f32),
    /// An eye on a wing, fore or hind on both its sides, or two more for its
    /// underside alone: across it, out, and how large. Its middle
    /// from this share of it inward, or a ring from there outward where that is
    /// below nought.
    Eyed(u8, [f32; 4]),
    /// How much a piece shines as metal does, whatever ink it names.
    Metal(Piece),
}

/// A place on one.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub piece: Piece,
    /// How far along the piece, and how far round it from its top.
    pub on: Vec2,
    /// How long the piece is and how far it is round half of it.
    pub size: Vec2,
    /// Which side of it, for what is not the same on both.
    pub side: f32,
    /// How many veins a wing has.
    pub veins: f32,
}

impl Piece {
    fn is_limb(self) -> bool {
        matches!(self, Self::Leg(_) | Self::Arm)
    }

    /// Which of the wings, if it is one.
    fn wing(self) -> Option<u8> {
        match self {
            Self::Upper(k) | Self::Lower(k) => Some(k),
            _ => None,
        }
    }
}

/// How much of something is in a band this wide round `at`, soft over `soft`.
fn within(far: f32, half: f32, soft: f32) -> f32 {
    step(half + soft, half - soft, far)
}

impl Patch {
    /// How much of it there is at a place.
    pub(super) fn on(self, spot: &Spot, own: &Own) -> f32 {
        let Spot {
            piece, on, size, ..
        } = *spot;
        let ragged = |fine: f32| {
            own.noise(Vec3::new(
                on.x * size.x * fine,
                on.y * size.y * fine,
                piece_number(piece),
            )) - 0.5
        };
        let is = |which: Piece| f32::from(which == piece);
        match self {
            Self::All(which) => is(which),
            Self::Legs(from) => {
                f32::from(piece.is_limb()) * step(from - 0.02, from + 0.02, on.x + 1e-3)
            }
            Self::Along(which, from, to) => {
                let at = on.x + 0.02 * ragged(26.0);
                is(which) * step(from - 0.02, from + 0.02, at) * step(to + 0.02, to - 0.02, at)
            }
            Self::Bands(which, from, to, many, share) => {
                if which != piece {
                    return 0.0;
                }
                let at = on.x + 0.035 * ragged(30.0) / many.max(1.0) * 4.0;
                let turn = (at - from) / (to - from) * many;
                if !(0.0..=many).contains(&turn) {
                    return 0.0;
                }
                let near = (turn - turn.floor() - 0.5).abs() * 2.0;
                within(near, share, 0.10)
            }
            Self::Knees(wide) => {
                let far = 1.0 - (on.x * 4.0).fract();
                f32::from(piece.is_limb()) * within(far, wide, 0.05)
            }
            Self::Below(which, from) => is(which) * step(from - 0.05, from + 0.05, on.y),
            Self::Line(which, round, half) => is(which) * within((on.y - round).abs(), half, 0.015),
            Self::Spots(which, spots) => {
                if which != piece {
                    return 0.0;
                }
                let at = on * size;
                spots
                    .iter()
                    .map(|&[along, round, wide]| {
                        let far = at.distance(Vec2::new(along, round) * size) / size.x;
                        within(far, wide, 0.012)
                    })
                    .fold(0.0, f32::max)
            }
            Self::Mottle(which, large, share) => {
                let at = Vec3::new(on.x * size.x, on.y * size.y, 7.0 * piece_number(piece)) / large;
                let lump = 0.7 * own.noise(at) + 0.3 * own.noise(at * 2.7);
                is(which) * step(1.0 - share + 0.06, 1.0 - share - 0.02 + 0.10, lump)
            }
            Self::Veins(wide) => {
                if piece.wing().is_none() {
                    return 0.0;
                }
                let turn = on.x * spot.veins;
                // Near the hinge, where they run together, they are finer.
                let far = (turn - turn.round()).abs() * size.y / spot.veins * on.y;
                let wide = wide * step(-0.1, 0.8, on.y);
                within(far, wide, wide * 0.4)
            }
            Self::Margin(from) => {
                let edge = on.x.min(1.0 - on.x);
                let lead = step(0.05, 0.02, edge) * step(0.1, 0.3, on.y);
                let out = step(from - 0.03, from + 0.03, on.y + 0.03 * ragged(20.0));
                f32::from(piece.wing().is_some()) * out.max(lead)
            }
            Self::Dots(rows) => {
                if piece.wing().is_none() {
                    return 0.0;
                }
                let turn = on.x * spot.veins;
                let across = (turn.fract() - 0.5) * size.y / spot.veins;
                (0..rows as usize)
                    .map(|row| {
                        let out = (on.y - 0.945 + 0.05 * row as f32) * size.x;
                        within(
                            Vec2::new(across, out).length(),
                            0.016 * size.x,
                            0.004 * size.x,
                        )
                    })
                    .fold(0.0, f32::max)
            }
            Self::Eyed(which, [across, out, wide, inner]) => {
                let here = match piece {
                    Piece::Upper(k) => k == which,
                    Piece::Lower(k) => k == which || k + 2 == which,
                    _ => false,
                };
                if !here {
                    return 0.0;
                }
                let off = Vec2::new(
                    (on.y - out) * size.x,
                    (on.x - across) * size.y * out.max(0.2),
                );
                let far = off.length() / (wide * size.x);
                if inner < 0.0 {
                    step(1.06, 0.98, far) * step(-inner - 0.05, -inner + 0.03, far)
                } else {
                    step(inner + 0.05, inner - 0.03, far)
                }
            }
            Self::Metal(which) => is(which),
        }
    }
}

/// A number of the piece's own, to look its lumps up by.
fn piece_number(piece: Piece) -> f32 {
    match piece {
        Piece::Hind => 0.0,
        Piece::Chest => 1.0,
        Piece::Head => 2.0,
        Piece::Cases => 3.0,
        Piece::Leg(k) => 4.0 + f32::from(k),
        Piece::Arm => 9.0,
        Piece::Feeler => 10.0,
        Piece::Jaw => 11.0,
        Piece::Horn => 12.0,
        Piece::Tail => 13.0,
        Piece::Upper(k) => 14.0 + f32::from(k),
        Piece::Lower(k) => 17.0 + f32::from(k),
    }
}
