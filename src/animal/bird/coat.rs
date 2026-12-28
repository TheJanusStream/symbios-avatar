//! What a bird wears: where on it which feathers are, and how each is marked.
//!
//! A bird is painted feather by feather, so a stroke says two things: which
//! feathers ([`Where`]), and what of each ([`How`]) - the whole of it, its edge,
//! bars across it, a drop at its end. A kestrel's back and a peacock's train are
//! the same two words with other names in them. The five inks of a coat go round
//! as on every animal; a colour none of them has is said by the stroke itself
//! ([`dyed`]).

use super::super::coat::{Ink, Place, Stroke};
use super::super::pinion::Kind;
use super::net::Part;

/// Which feathers, or what of a bird that has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Where {
    /// All of it.
    All,
    /// Head and neck down to so far along: one is where the neck begins, two the
    /// back of the skull.
    Hood(f32),
    /// The top of the head, so far round from its middle, in half turns.
    Crown(f32),
    /// The back of the neck, so far round.
    Nape(f32),
    /// The face from so far along the head on: nought its back, one the beak.
    Face(f32),
    /// Under the beak and down the front of the neck, as far down as that.
    Throat(f32),
    /// A ring round the neck there, so wide.
    Collar(f32, f32),
    /// A stripe through the eye: from how far behind it to how far before it, and
    /// how wide, in radii of the eye.
    Stripe(f32, f32, f32),
    /// A stripe down from the eye, so long and so wide: a falcon's.
    Moustache(f32, f32),
    /// The bare rim of the lids.
    Lids,
    /// Round the eye, as far as that many of its radii.
    Eye(f32),
    /// Before the eye, to the beak.
    Lores,
    /// The cheek under and behind the eye, so large.
    Cheek(f32),
    /// A patch behind and under the eye, over the ear, so large.
    Ear(f32),
    /// An owl's face round each eye, so large; and the rim of it, so wide.
    Disc(f32),
    Rim(f32, f32),
    /// The front from the neck down to so far along the trunk.
    Breast(f32),
    /// The underside, up to so far round from the belly.
    Belly(f32),
    /// The upper side of the trunk and what lies over the shoulder.
    Back,
    /// What lies over the shoulder alone.
    Shoulder,
    /// The end of the trunk over the tail, and under it.
    Rump,
    Vent,
    /// The sides under the closed wing.
    Flank,
    /// The feathered part of the legs.
    Thigh,
    /// All feathers of the wing seen from above, and those of the body between.
    Upper,
    /// The coverts of the wing; the large ones, the middle ones, the small ones.
    Coverts,
    Greater,
    Median,
    Lesser,
    /// The flight feathers; those of the hand, of the forearm, those by the body.
    Flight,
    Hand,
    Fore,
    Inner,
    /// The wing from below.
    Lining,
    /// The tail, and the feathers over its root and under it.
    Tail,
    Outer,
    TailCoverts,
    /// The painted feather of that number of crests and trains, and all of them.
    Plume(usize),
    Plumes,
    /// Comb and wattles.
    Flesh,
    /// The bare legs, the claws, the web.
    Shank,
    Claws,
    /// The beak, its upper half, its lower one, and its end from so far on.
    Beak,
    UpperBeak,
    LowerBeak,
    BeakFrom(f32),
    /// The soft skin at its root, so far.
    Cere(f32),
}

/// What of each feather.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// The whole of it.
    Whole,
    /// Every other one, about that share of them, here and there.
    Some(f32),
    /// Its rim, so wide.
    Edge(f32),
    /// All but its rim.
    Heart(f32),
    /// Its end from so far on.
    Tip(f32),
    /// Its root up to there.
    Root(f32),
    /// So many bars across it, and how much of it they take.
    Bars(f32, f32),
    /// A line down its middle, so wide.
    Streak(f32),
    /// A drop near its end, so large.
    Drop(f32),
    /// Two spots beside its shaft.
    Pearls(f32),
    /// Fine wavy lines across it.
    Vermicule,
    /// A band across it: from where to where.
    Band(f32, f32),
    /// A round spot on its shaft so far along, so large in shares of its width.
    Spot(f32, f32),
    /// The half of it toward the leading edge.
    Lead,
    /// A soft wander over all of it.
    Cloudy,
    /// It shines: no colour, but how smooth it is.
    Sheen,
    /// It glows of itself.
    Glow,
    /// It glows from its root to its end, the more the nearer the end.
    Ember,
}

/// A stroke in one of the coat's inks.
pub(super) const fn on(at: Where, how: How, ink: Ink, much: f32) -> Stroke {
    Stroke {
        place: Place::Plume(at, how, None),
        ink,
        much,
    }
}

/// A stroke in a colour of its own, in linear light.
pub(super) const fn dyed(at: Where, how: How, colour: [f32; 3], much: f32) -> Stroke {
    Stroke {
        place: Place::Plume(at, how, Some(colour)),
        ink: Ink::Ground,
        much,
    }
}

/// A feather's seat, or a spot of the bare skin.
#[derive(Clone, Copy, Debug)]
pub(super) struct Seat {
    pub part: Part,
    /// How far along the line it is, and how far round from the back: see
    /// [`Part::Body`]; of another part its own two measures.
    pub way: f32,
    pub round: f32,
    /// Of a feather of the wing or the tail its kind, which of them it is, and
    /// whether it is seen from below.
    pub quill: Option<(Kind, usize, bool)>,
    /// Where it lies from the eye: along the head, up it and across, in radii of
    /// the eye.
    pub eye: [f32; 3],
    /// A slow wander about nought, and a number of its own from nought to one.
    pub wander: f32,
    pub own: f32,
}

pub(super) fn step(from: f32, to: f32, at: f32) -> f32 {
    super::super::coat::step(from, to, at)
}

impl Where {
    /// How much of a seat belongs there.
    pub(super) fn holds(self, seat: &Seat) -> f32 {
        let body = seat.part == Part::Body;
        let (way, round) = (
            seat.way + seat.wander * 0.10,
            seat.round + seat.wander * 0.05,
        );
        let kind = seat.quill.map(|own| own.0);
        let under = seat.quill.is_some_and(|own| own.2);
        let yes = |own: bool| f32::from(u8::from(own));
        let trunk = |much: f32| if body { much } else { 0.0 };
        let is = |all: &[Kind]| yes(!under && kind.is_some_and(|own| all.contains(&own)));
        let [ahead, up, _] = seat.eye;
        let head = step(1.80, 2.05, seat.way);
        match self {
            Self::All => 1.0,
            Self::Hood(from) => trunk(step(from - 0.05, from + 0.05, way)),
            Self::Crown(wide) => {
                trunk(step(1.95, 2.15, way) * step(wide + 0.04, wide - 0.04, round))
            }
            Self::Nape(wide) => trunk(
                step(0.86, 1.0, way) * step(2.5, 2.3, way) * step(wide + 0.05, wide - 0.05, round),
            ),
            Self::Face(from) => trunk(step(1.97 + from, 2.07 + from, way)),
            Self::Throat(down) => {
                trunk(step(down - 0.08, down + 0.08, way) * step(0.62, 0.74, round))
            }
            Self::Collar(at, wide) => {
                trunk(step(wide * 0.5 + 0.02, wide * 0.5 - 0.02, (way - at).abs()))
            }
            Self::Stripe(behind, before, wide) => trunk(
                head * step(-behind - 0.4, -behind + 0.4, ahead)
                    * step(before + 0.4, before - 0.4, ahead)
                    * step(wide + 0.25, wide - 0.25, up.abs()),
            ),
            Self::Moustache(long, wide) => trunk(
                head * step(0.0, -0.5, up)
                    * step(-long - 0.5, -long + 0.5, up)
                    * step(wide + 0.3, wide - 0.3, (ahead + 0.12 * up).abs()),
            ),
            Self::Lids => 0.0,
            Self::Eye(far) => {
                let off = ahead.hypot(up).max(0.0);
                trunk(head * step(far + 0.15, far - 0.15, off))
            }
            Self::Lores => trunk(step(0.3, 1.0, ahead) * step(1.5, 0.9, up.abs()) * head),
            Self::Cheek(large) => {
                let off = ((ahead + 0.9).powi(2) + (up + 1.9).powi(2)).sqrt();
                trunk(head * step(large + 0.3, large - 0.3, off))
            }
            Self::Ear(large) => {
                let off = ((ahead + 3.4).powi(2) + ((up + 1.6) * 0.75).powi(2)).sqrt();
                trunk(step(1.4, 1.7, way) * step(large + 0.3, large - 0.3, off))
            }
            Self::Disc(large) => {
                let off = ahead.hypot(up * 0.92 + 0.2);
                trunk(head * step(large + 0.25, large - 0.25, off + seat.wander * 0.3))
            }
            Self::Rim(large, wide) => {
                let off = ahead.hypot(up * 0.92 + 0.2) + seat.wander * 0.3;
                trunk(head * step(wide + 0.25, wide - 0.15, (off - large).abs()))
            }
            Self::Breast(to) => trunk(
                step(to - 0.08, to + 0.08, way) * step(1.5, 1.2, way) * step(0.42, 0.56, round),
            ),
            Self::Belly(wide) => {
                let own = step(1.0 - wide - 0.06, 1.0 - wide + 0.06, round) * step(1.35, 1.10, way);
                trunk(own)
            }
            Self::Back => {
                trunk(step(0.46, 0.34, round) * step(1.30, 1.05, way)).max(is(&[Kind::Scapular]))
            }
            Self::Shoulder => is(&[Kind::Scapular]),
            Self::Rump => trunk(step(0.46, 0.36, round) * step(0.34, 0.20, way)),
            Self::Vent => trunk(step(0.54, 0.64, round) * step(0.30, 0.18, way))
                .max(yes(under && kind == Some(Kind::TailCovert))),
            Self::Flank => {
                trunk(step(0.36, 0.46, round) * step(0.76, 0.66, round) * step(1.0, 0.85, way))
            }
            Self::Thigh => yes(seat.part == Part::Leg),
            Self::Upper => trunk(step(0.52, 0.40, round) * step(1.25, 1.0, way)).max(yes(!under
                && kind.is_some_and(|own| {
                    !matches!(
                        own,
                        Kind::Tail | Kind::TailCovert | Kind::Lining | Kind::Plume
                    )
                }))),
            Self::Coverts => is(&[
                Kind::Greater,
                Kind::HandCovert,
                Kind::Median,
                Kind::Lesser,
                Kind::Thumb,
            ]),
            Self::Greater => is(&[Kind::Greater]),
            Self::Median => is(&[Kind::Median]),
            Self::Lesser => is(&[Kind::Lesser]),
            Self::Flight => is(&[Kind::Hand, Kind::Fore, Kind::Inner, Kind::Thumb]),
            Self::Hand => is(&[Kind::Hand, Kind::HandCovert, Kind::Thumb]),
            Self::Fore => is(&[Kind::Fore]),
            Self::Inner => is(&[Kind::Inner]),
            Self::Lining => yes(kind == Some(Kind::Lining)
                || under
                    && kind != Some(Kind::Tail)
                    && kind != Some(Kind::Plume)
                    && kind != Some(Kind::TailCovert)),
            Self::Tail => yes(kind == Some(Kind::Tail)),
            Self::Outer => yes(seat
                .quill
                .is_some_and(|own| own.0 == Kind::Tail && own.1 >= 4)),
            Self::TailCoverts => yes(kind == Some(Kind::TailCovert)),
            Self::Plume(which) => yes(seat
                .quill
                .is_some_and(|own| own.0 == Kind::Plume && own.1 == which)),
            Self::Plumes => yes(kind == Some(Kind::Plume)),
            Self::Flesh => yes(seat.part == Part::Flesh),
            Self::Shank => yes(matches!(seat.part, Part::Leg | Part::Toe | Part::Web)),
            Self::Claws => yes(seat.part == Part::Toe && seat.way > 1.04),
            Self::Beak => yes(matches!(seat.part, Part::Beak | Part::Chin)),
            Self::UpperBeak => yes(seat.part == Part::Beak),
            Self::LowerBeak => yes(seat.part == Part::Chin),
            Self::BeakFrom(from) => {
                step(from - 0.04, from + 0.04, seat.way) * Self::Beak.holds(seat)
            }
            Self::Cere(to) => step(to + 0.03, to - 0.03, seat.way) * Self::UpperBeak.holds(seat),
        }
    }
}

/// A place on a feather: how far along it and how far aside, how fine a drawing
/// it can bear, and the number of its own.
#[derive(Clone, Copy, Debug)]
pub(super) struct Vane {
    pub along: f32,
    /// From minus one, the leading edge, to one.
    pub aside: f32,
    pub own: f32,
    /// Two slow noises over the feather.
    pub wander: f32,
    /// How long it is against its width.
    pub slim: f32,
}

impl How {
    /// How much of a place on a feather it takes.
    pub(super) fn takes(self, on: &Vane) -> f32 {
        let Vane {
            along,
            aside,
            own,
            wander,
            slim,
        } = *on;
        let edge = aside.abs();
        // How near the rim it is, nought there: a feather's end is round.
        let rim = (1.0 - edge).min((1.0 - along) * slim);
        match self {
            Self::Whole | Self::Sheen | Self::Glow => 1.0,
            Self::Ember => along * along,
            Self::Some(share) => step(share + 0.03, share - 0.03, own),
            Self::Spot(at, large) => {
                let off = ((along - at) * slim).hypot(aside);
                step(large + 0.06, large - 0.06, off)
            }
            Self::Edge(wide) => step(wide, wide * 0.5, rim),
            Self::Heart(wide) => step(wide * 0.5, wide, rim),
            Self::Tip(from) => step(
                from - 0.02,
                from + 0.02,
                along + 0.05 * edge * edge + wander * 0.02,
            ),
            Self::Root(to) => step(to + 0.05, to - 0.05, along + wander * 0.05),
            Self::Bars(many, wide) => {
                let at = (along + 0.05 * edge + wander * 0.02) * many + own * 0.5;
                let near = (at - at.floor() - 0.5).abs() * 2.0;
                step(wide + 0.12, wide - 0.12, near) * step(0.02, 0.10, along)
            }
            Self::Streak(wide) => {
                step(wide, wide * 0.55, edge * (0.8 + 0.6 * along)) * step(1.02, 0.86, along)
            }
            Self::Drop(large) => {
                let off = ((along - 0.80) * slim).hypot(aside);
                step(large, large * 0.7, off)
            }
            Self::Pearls(large) => {
                let off = ((along - 0.72) * slim).hypot(edge - 0.52);
                step(large, large * 0.7, off)
            }
            Self::Vermicule => {
                let at = along * slim * 3.2 + wander * 1.4 + edge * 0.6;
                let near = (at - at.floor() - 0.5).abs() * 2.0;
                step(0.55, 0.35, near)
            }
            Self::Band(from, to) => {
                let at = along + 0.04 * edge * edge + wander * 0.02;
                step(from - 0.02, from + 0.02, at) * step(to + 0.02, to - 0.02, at)
            }
            Self::Lead => step(0.10, -0.10, aside),
            Self::Cloudy => step(-0.2, 0.5, wander),
        }
    }
}
