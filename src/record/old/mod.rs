//! The records of the two body plans animals had before they had species: a
//! dog, a cat or a horse bent by many axes, and a bird, a bat or a glider.
//!
//! **Data and nothing else.** No body is built from them any more; they are read
//! for [`super::renew`], which makes each the nearest animal of a species. So
//! only what that asks for is kept, and only the way in: a field that no species
//! has anything like is skipped in a record and stepped over in a share code.
//!
//! **What was published is read for good.** The `$type`s, the names, the bytes
//! and their order here are those of records and codes people hold, and none of
//! them may change.

mod beast;
mod coat;
mod flier;
mod plumage;

pub(super) use beast::{Beast, Family, Fur, Horn};
pub(super) use coat::{Agouti, Coat, Fantasy, Pattern, Pigment, White};
pub(super) use flier::{Flier, Order};
pub(super) use plumage::{BirdKind, Plumage};
#[cfg(test)]
pub(super) use {beast::Antlers, plumage::palettes};

use crate::plan::{PlanDecodeError, explore_range, sanitize_axis, take_byte, take_span};

/// The `$type` a four-legged body was written under.
const BEAST_TYPE: &str = "network.symbios.avatar.defs#quadruped";
/// The `$type` a winged one was.
const FLIER_TYPE: &str = "network.symbios.avatar.defs#winged";

/// The tag a four-legged body has in a share code.
const BEAST_TAG: u8 = 2;
/// The tag a winged one has.
const FLIER_TAG: u8 = 3;

/// The byte a share code has for "no cross".
const NO_CROSS: u8 = 255;

/// An old body.
#[derive(Clone, Copy, Debug)]
pub(super) enum Old {
    /// One on four legs.
    Beast(Beast),
    /// One with wings.
    Flier(Flier),
}

impl Old {
    /// The old body a record's archetype holds, or `None` if it is no old one or
    /// its fields do not read.
    pub(super) fn read(
        type_name: &str,
        fields: &serde_json::Map<String, serde_json::Value>,
    ) -> Option<Self> {
        let fields = || serde_json::Value::Object(fields.clone());
        match type_name {
            BEAST_TYPE => Beast::read(fields()).map(Self::Beast),
            FLIER_TYPE => Flier::read(fields()).map(Self::Flier),
            _ => None,
        }
    }

    /// The old body a share code of format `version` begins with, or `None` if it
    /// begins with none and nothing was taken off it.
    ///
    /// # Errors
    ///
    /// [`PlanDecodeError`] when the code ends before the body does, or has a body
    /// that its version had no layout for.
    pub(super) fn decode(version: u8, bytes: &mut &[u8]) -> Result<Option<Self>, PlanDecodeError> {
        let tag = bytes.first().copied();
        let mut rest = bytes.get(1..).unwrap_or_default();
        let old = match tag {
            Some(BEAST_TAG) => Self::Beast(Beast::decode(version, &mut rest)?),
            Some(FLIER_TAG) if version < FAMILIES => {
                return Err(PlanDecodeError::UnknownArchetype(FLIER_TAG));
            }
            Some(FLIER_TAG) => Self::Flier(Flier::decode(&mut rest)?),
            _ => return Ok(None),
        };
        *bytes = rest;
        Ok(Some(old))
    }

    /// Reads what a later format appended after the complexion.
    ///
    /// # Errors
    ///
    /// [`PlanDecodeError`] when the code ends before what its version says follows.
    pub(super) fn decode_rest(
        &mut self,
        version: u8,
        bytes: &mut &[u8],
    ) -> Result<(), PlanDecodeError> {
        match self {
            Self::Beast(old) => old.decode_rest(version, bytes),
            Self::Flier(old) => old.decode_rest(version, bytes),
        }
    }
}

/// The first format whose codes name a body's family: before it a four-legged
/// body was the neutral dog, and there was no winged one.
const FAMILIES: u8 = 10;

/// The first format that ends a four-legged code with its mane's stiffness.
const STIFFNESS: u8 = 11;

/// The first that goes on with its coat's picked colours and its horns.
const COLOURS: u8 = 12;

/// The first that ends a winged code with its head's three axes.
const HEADS: u8 = 13;

/// The first that goes on with its feathers and its coat.
const SURFACES: u8 = 14;

/// The last format whose axes were stored in the narrow spans.
const NARROW: u8 = 3;

/// The span of every signed axis.
fn signed() -> (f32, f32) {
    explore_range(0.0, (-1.0, 1.0))
}

/// A signed axis off a share code.
fn take(bytes: &mut &[u8]) -> Result<f32, PlanDecodeError> {
    take_span(bytes, signed())
}

/// Steps over `count` bytes nothing asks for.
fn skip(bytes: &mut &[u8], count: usize) -> Result<(), PlanDecodeError> {
    for _ in 0..count {
        take_byte(bytes)?;
    }
    Ok(())
}

/// A cross as it was kept: none with its own family, and blended only if it is one.
fn crossed<K: PartialEq>(family: &K, hybrid: Option<K>, blend: f32) -> (Option<K>, f32) {
    let hybrid = hybrid.filter(|other| other != family);
    let blend = if hybrid.is_some() {
        sanitize_axis(blend, 0.5, (0.0, 1.0))
    } else {
        0.0
    };
    (hybrid, blend)
}

/// The middle of an old roll and its spread, on every measure a slider of a
/// species has: what an old body is held against.
#[derive(Clone, Copy, Debug)]
pub(super) struct Middle {
    pub body_length: (f32, f32),
    pub leg_length: (f32, f32),
    pub neck_length: (f32, f32),
    pub head_size: (f32, f32),
    pub tail_length: (f32, f32),
    /// A beast's muzzle or a bird's beak.
    pub muzzle_length: (f32, f32),
    pub ear_size: (f32, f32),
    pub mass: (f32, f32),
}

/// Where every family's rolls centred `appeal`: well toward the young.
const CUTE: f32 = 1.0;

impl Middle {
    /// That of a cross, `share` of the way to `other`: centred between its
    /// families, spread as widely as the wider of the two.
    fn toward(self, other: Self, share: f32) -> Self {
        let mix = |own: (f32, f32), other: (f32, f32)| {
            (own.0 + (other.0 - own.0) * share, own.1.max(other.1))
        };
        Self {
            body_length: mix(self.body_length, other.body_length),
            leg_length: mix(self.leg_length, other.leg_length),
            neck_length: mix(self.neck_length, other.neck_length),
            head_size: mix(self.head_size, other.head_size),
            tail_length: mix(self.tail_length, other.tail_length),
            muzzle_length: mix(self.muzzle_length, other.muzzle_length),
            ear_size: mix(self.ear_size, other.ear_size),
            mass: mix(self.mass, other.mass),
        }
    }
}

/// How young an old body was drawn, on the new slider. Half of all rolls were
/// drawn as cute as a cub's head on a grown animal: only what was cuter than
/// those is a young one.
fn young(appeal: f32) -> f32 {
    ((appeal - CUTE) * 0.55).clamp(0.0, 1.0)
}

/// What a record and a share code say by a name and by a byte: a name or a byte
/// this build does not know reads as the default.
macro_rules! choice {
    ($kind:ident: $($variant:ident => $name:literal),+ $(,)?) => {
        impl $kind {
            /// Every choice and its name, in the order of their bytes.
            const ALL: &'static [(Self, &'static str)] = &[$((Self::$variant, $name)),+];

            /// The choice a share code's byte says.
            fn from_code(code: u8) -> Self {
                Self::ALL.get(code as usize).map_or_else(Self::default, |own| own.0)
            }
        }

        impl<'de> serde::Deserialize<'de> for $kind {
            fn deserialize<D: serde::Deserializer<'de>>(reader: D) -> Result<Self, D::Error> {
                let name = String::deserialize(reader)?;
                let own = Self::ALL.iter().find(|own| own.1 == name);
                Ok(own.map_or_else(Self::default, |own| own.0))
            }
        }
    };
}
use choice;
