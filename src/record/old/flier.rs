//! An old body with wings: a bird's, a bat's or a glider's, or a cross of two.

use serde::Deserialize;

use super::coat::{Coat, Pigment};
use super::plumage::{BirdKind, Plumage};
use super::{HEADS, Middle, NO_CROSS, SURFACES, choice, crossed, signed, skip, take};
use crate::plan::{
    PlanDecodeError, explore_range, sanitize_axis, scaled, take_byte, take_length, take_unit,
};

/// Which kind of animal an old winged body was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Order {
    /// A bird, and what a name nobody knows reads as.
    #[default]
    Bird,
    /// A bat.
    Bat,
    /// A sugar glider.
    Glider,
}

choice!(Order: Bird => "bird", Bat => "bat", Glider => "glider");

impl Order {
    /// The coat one of this order wore until its record named another: a bat near
    /// black and a glider grey. A bird's was that of its bare toes.
    pub(in super::super) fn default_coat(self) -> Coat {
        let mut coat = Coat {
            pigment: Pigment::Black,
            ..Coat::default()
        };
        if self == Self::Glider {
            coat.dilute = true;
            coat.colours.dark = Some([0.30, 0.31, 0.33]);
        }
        coat
    }
}

/// An old body with wings.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in super::super) struct Flier {
    /// Its length from the bill or the nose to the root of the tail, in metres.
    #[serde(with = "scaled")]
    pub size: f32,
    #[serde(with = "scaled")]
    pub neck_length: f32,
    #[serde(with = "scaled")]
    pub leg_length: f32,
    #[serde(with = "scaled")]
    pub tail_length: f32,
    #[serde(with = "scaled")]
    pub head_size: f32,
    /// How young it was drawn.
    #[serde(with = "scaled")]
    pub appeal: f32,
    #[serde(with = "scaled")]
    pub beak_length: f32,
    #[serde(with = "scaled")]
    beak_hook: f32,
    #[serde(with = "scaled")]
    facial_disc: f32,
    /// Its order, the second one of a cross, and how far toward that.
    family: Order,
    hybrid: Option<Order>,
    #[serde(with = "scaled")]
    blend: f32,
    pub plumage: Plumage,
    /// The coat of a bat or a glider, if it had one of its own.
    pub coat: Option<Coat>,
}

/// The size a record that says none has, in metres.
const SIZE: f32 = 0.60;

/// The sizes a record may have.
fn sizes() -> (f32, f32) {
    let raw = explore_range(SIZE, (0.35, 1.2));
    (raw.0.max(0.05), raw.1)
}

impl Default for Flier {
    fn default() -> Self {
        Self {
            size: SIZE,
            neck_length: 0.0,
            leg_length: 0.0,
            tail_length: 0.0,
            head_size: 0.0,
            appeal: 0.0,
            beak_length: 0.0,
            beak_hook: 0.0,
            facial_disc: 0.0,
            family: Order::Bird,
            hybrid: None,
            blend: 0.0,
            plumage: Plumage::default(),
            coat: None,
        }
    }
}

impl Flier {
    /// It out of a record's fields.
    pub(super) fn read(fields: serde_json::Value) -> Option<Self> {
        let mut old: Self = serde_json::from_value(fields).ok()?;
        old.sanitize();
        Some(old)
    }

    fn sanitize(&mut self) {
        self.size = sanitize_axis(self.size, SIZE, sizes());
        for axis in [
            &mut self.neck_length,
            &mut self.leg_length,
            &mut self.tail_length,
            &mut self.head_size,
            &mut self.appeal,
            &mut self.beak_length,
            &mut self.beak_hook,
            &mut self.facial_disc,
        ] {
            *axis = sanitize_axis(*axis, 0.0, signed());
        }
        self.plumage.sanitize();
        if let Some(coat) = &mut self.coat {
            coat.sanitize();
        }
        (self.hybrid, self.blend) = crossed(&self.family, self.hybrid, self.blend);
    }

    /// It off a share code.
    pub(super) fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let size = take_length(bytes)?;
        // How long its wings were.
        skip(bytes, 1)?;
        let mut old = Self {
            size,
            neck_length: take(bytes)?,
            leg_length: take(bytes)?,
            tail_length: take(bytes)?,
            head_size: take(bytes)?,
            appeal: take(bytes)?,
            family: Order::from_code(take_byte(bytes)?),
            ..Self::default()
        };
        let hybrid = take_byte(bytes)?;
        old.hybrid = (hybrid != NO_CROSS).then(|| Order::from_code(hybrid));
        old.blend = take_unit(bytes)?;
        old.sanitize();
        Ok(old)
    }

    /// What stands after the complexion: its head, then its feathers and its coat.
    pub(super) fn decode_rest(
        &mut self,
        version: u8,
        bytes: &mut &[u8],
    ) -> Result<(), PlanDecodeError> {
        if version >= HEADS {
            self.beak_length = take(bytes)?;
            self.beak_hook = take(bytes)?;
            self.facial_disc = take(bytes)?;
        }
        if version >= SURFACES {
            let follow = take_byte(bytes)?;
            if follow & 1 != 0 {
                self.plumage = Plumage::decode(bytes)?;
            }
            if follow & 2 != 0 {
                let mut coat = Coat::decode(bytes)?;
                coat.decode_colours(bytes)?;
                self.coat = Some(coat);
            }
        }
        self.sanitize();
        Ok(())
    }

    /// The order it leaned to.
    pub(in super::super) fn leading(&self) -> Order {
        match self.hybrid {
            Some(other) if self.blend >= 0.5 => other,
            _ => self.family,
        }
    }

    /// The kind of bird its head was: an owl's if it had a disc, and otherwise the
    /// one its beak was nearest.
    pub(in super::super) fn bird_kind(&self) -> BirdKind {
        BirdKind::of_head([self.beak_length, self.beak_hook, self.facial_disc])
    }

    /// The middle of the kind it was rolled as; its beak's is that of the kind of
    /// bird its head was.
    pub(in super::super) fn middle(&self) -> Middle {
        let beak = (self.bird_kind().axes()[0], 0.25);
        let own = middle(self.family, beak);
        match self.hybrid {
            Some(other) => own.toward(middle(other, beak), self.blend),
            None => own,
        }
    }

    /// How young it was, on the new slider.
    pub(in super::super) fn young(&self) -> f32 {
        super::young(self.appeal)
    }

    /// The iris a winged body was given until a creator or a roll painted it: an
    /// owl's gold, a parrot's straw, and the dark brown of all others.
    pub(in super::super) fn given_iris(&self) -> [f32; 3] {
        // A third of the way along the ramp of its kind.
        const SHADE: f32 = 0.33;
        let (from, to, along) = match (self.leading(), self.bird_kind()) {
            (Order::Bird, BirdKind::Owl) => ([0.72, 0.38, 0.12], [0.86, 0.66, 0.18], SHADE / 0.35),
            (Order::Bird, BirdKind::Parrot) => ([0.80, 0.78, 0.68], [0.93, 0.82, 0.40], SHADE),
            _ => ([0.14, 0.09, 0.05], [0.30, 0.18, 0.09], SHADE / 0.9),
        };
        std::array::from_fn(|i| from[i] + (to[i] - from[i]) * along)
    }
}

/// The middle of the rolls of an order, with a beak's own.
fn middle(order: Order, beak: (f32, f32)) -> Middle {
    let of = |neck, leg, tail, head, mass| Middle {
        neck_length: (0.0, neck),
        leg_length: (0.0, leg),
        tail_length: (0.0, tail),
        head_size: (0.0, head),
        muzzle_length: beak,
        mass: (0.0, mass),
        // Nothing it had an axis for.
        body_length: (0.0, 1.0),
        ear_size: (0.0, 1.0),
    };
    match order {
        Order::Bird => of(0.5, 0.45, 0.55, 0.4, 0.5),
        Order::Bat | Order::Glider => of(0.25, 0.25, 0.3, 0.3, 0.4),
    }
}
