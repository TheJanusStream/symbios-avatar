//! An old body on four legs: a dog's, a cat's or a horse's, or a cross of two.

use serde::Deserialize;

use super::coat::Coat;
use super::{
    COLOURS, FAMILIES, Middle, NARROW, NO_CROSS, STIFFNESS, choice, crossed, signed, skip, take,
};
use crate::plan::{
    PlanDecodeError, explore_range, sanitize_axis, scaled, take_byte, take_length, take_signed,
    take_span, take_unit,
};

/// Which kind of animal an old four-legged body was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in super::super) enum Family {
    /// A dog, and what a name nobody knows reads as.
    #[default]
    Dog,
    /// A cat.
    Cat,
    /// A horse.
    Horse,
}

choice!(Family: Dog => "dog", Cat => "cat", Horse => "horse");

/// An old body on four legs.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in super::super) struct Beast {
    /// How high its back was, in metres.
    #[serde(with = "scaled")]
    pub height: f32,
    #[serde(with = "scaled")]
    pub body_length: f32,
    #[serde(with = "scaled")]
    pub leg_length: f32,
    #[serde(with = "scaled")]
    pub neck_length: f32,
    #[serde(with = "scaled")]
    pub head_size: f32,
    #[serde(with = "scaled")]
    pub tail_length: f32,
    /// Its family, the second one of a cross, and how far toward that.
    pub family: Family,
    pub hybrid: Option<Family>,
    #[serde(with = "scaled")]
    pub blend: f32,
    #[serde(with = "scaled")]
    pub muzzle_length: f32,
    #[serde(with = "scaled")]
    pub muzzle_breadth: f32,
    #[serde(with = "scaled")]
    pub ear_size: f32,
    #[serde(with = "scaled")]
    pub ear_carriage: f32,
    /// How young it was drawn.
    #[serde(with = "scaled")]
    pub appeal: f32,
    /// The older key, for exactly a unicorn's horn.
    horn: OneHorn,
    pub ornaments: Ornaments,
    pub coat: Coat,
    pub fur: Fur,
}

impl Default for Beast {
    fn default() -> Self {
        Self {
            height: HEIGHT,
            body_length: 0.0,
            leg_length: 0.0,
            neck_length: 0.0,
            head_size: 0.0,
            tail_length: 0.0,
            family: Family::Dog,
            hybrid: None,
            blend: 0.0,
            muzzle_length: 0.0,
            muzzle_breadth: 0.0,
            ear_size: 0.0,
            ear_carriage: 0.0,
            appeal: 0.0,
            horn: OneHorn::None,
            ornaments: Ornaments::default(),
            coat: Coat::default(),
            fur: Fur::default(),
        }
    }
}

/// The height a record that says none has, in metres.
const HEIGHT: f32 = 0.58;

/// The heights a record may have.
fn heights() -> (f32, f32) {
    let raw = explore_range(HEIGHT, (0.25, 1.8));
    (raw.0.max(0.05), raw.1)
}

impl Beast {
    /// It out of a record's fields.
    pub(super) fn read(fields: serde_json::Value) -> Option<Self> {
        let mut old: Self = serde_json::from_value(fields).ok()?;
        old.wear_the_older_horn();
        old.sanitize();
        Some(old)
    }

    /// What the older key says goes for one whose ornaments name no horn.
    fn wear_the_older_horn(&mut self) {
        if self.horn == OneHorn::Unicorn && self.ornaments.horn.is_none() {
            self.ornaments.horn = Some(Horn::UNICORN);
        }
    }

    fn sanitize(&mut self) {
        self.height = sanitize_axis(self.height, HEIGHT, heights());
        for axis in [
            &mut self.body_length,
            &mut self.leg_length,
            &mut self.neck_length,
            &mut self.head_size,
            &mut self.tail_length,
            &mut self.muzzle_length,
            &mut self.muzzle_breadth,
            &mut self.ear_size,
            &mut self.ear_carriage,
            &mut self.appeal,
        ] {
            *axis = sanitize_axis(*axis, 0.0, signed());
        }
        self.coat.sanitize();
        self.fur.sanitize();
        self.ornaments.sanitize();
        (self.hybrid, self.blend) = crossed(&self.family, self.hybrid, self.blend);
    }

    /// It off a share code: the layout of its version.
    pub(super) fn decode(version: u8, bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let axis = |bytes: &mut &[u8]| {
            if version <= NARROW {
                take_signed(bytes)
            } else {
                take(bytes)
            }
        };
        let mut old = Self {
            height: take_length(bytes)?,
            body_length: axis(bytes)?,
            ..Self::default()
        };
        if version < FAMILIES {
            // How heavy it was and how muscled, before the composites said it.
            skip(bytes, 2)?;
        }
        old.leg_length = axis(bytes)?;
        old.neck_length = axis(bytes)?;
        old.head_size = axis(bytes)?;
        old.tail_length = axis(bytes)?;
        if version >= FAMILIES {
            old.family = Family::from_code(take_byte(bytes)?);
            let hybrid = take_byte(bytes)?;
            old.hybrid = (hybrid != NO_CROSS).then(|| Family::from_code(hybrid));
            old.blend = take_unit(bytes)?;
            old.muzzle_length = take(bytes)?;
            // Its stance, how it carried neck and tail, and how deep its chest was.
            skip(bytes, 4)?;
            old.appeal = take(bytes)?;
            old.muzzle_breadth = take(bytes)?;
            // Its brow, where its eyes sat and its pupils.
            skip(bytes, 3)?;
            old.ear_size = take(bytes)?;
            // How pointed they were.
            skip(bytes, 1)?;
            old.ear_carriage = take(bytes)?;
            // Its nose, its feet and its whiskers.
            skip(bytes, 3)?;
            old.horn = OneHorn::from_code(take_byte(bytes)?);
            old.wear_the_older_horn();
            old.coat = Coat::decode(bytes)?;
            old.fur = Fur::decode(bytes)?;
        }
        old.sanitize();
        Ok(old)
    }

    /// What stands after the complexion.
    pub(super) fn decode_rest(
        &mut self,
        version: u8,
        bytes: &mut &[u8],
    ) -> Result<(), PlanDecodeError> {
        if version >= STIFFNESS {
            skip(bytes, 1)?;
        }
        if version >= COLOURS {
            self.coat.decode_colours(bytes)?;
            self.ornaments.decode_over(bytes)?;
        }
        Ok(())
    }

    /// The middle of the kind it was rolled as.
    pub(in super::super) fn middle(&self) -> Middle {
        let own = middle(self.family);
        match self.hybrid {
            Some(other) => own.toward(middle(other), self.blend),
            None => own,
        }
    }

    /// How young it was, on the new slider.
    pub(in super::super) fn young(&self) -> f32 {
        super::young(self.appeal)
    }
}

/// The middle of a family's rolls.
fn middle(family: Family) -> Middle {
    match family {
        Family::Dog => Middle {
            body_length: (0.0, 0.4),
            leg_length: (0.0, 0.45),
            neck_length: (0.0, 0.4),
            head_size: (0.0, 0.35),
            tail_length: (0.0, 0.45),
            muzzle_length: (0.0, 0.45),
            ear_size: (0.0, 0.5),
            mass: (0.0, 0.6),
        },
        Family::Cat => Middle {
            body_length: (0.2, 0.25),
            leg_length: (-0.15, 0.25),
            neck_length: (-0.8, 0.2),
            head_size: (0.6, 0.25),
            tail_length: (0.9, 0.3),
            muzzle_length: (-0.85, 0.15),
            ear_size: (0.3, 0.25),
            mass: (-0.4, 0.4),
        },
        Family::Horse => Middle {
            body_length: (-1.0, 0.25),
            leg_length: (0.0, 0.2),
            neck_length: (0.85, 0.2),
            head_size: (-0.1, 0.2),
            tail_length: (-0.5, 0.25),
            muzzle_length: (0.75, 0.15),
            ear_size: (-0.2, 0.2),
            mass: (0.6, 0.35),
        },
    }
}

/// How long its hair grew in each zone, `0` none and `1` long.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in super::super) struct Fur {
    #[serde(with = "scaled")]
    pub mane: f32,
    #[serde(with = "scaled")]
    pub ruff: f32,
    #[serde(with = "scaled")]
    pub tail: f32,
    #[serde(with = "scaled")]
    pub feathering: f32,
}

impl Fur {
    fn span() -> (f32, f32) {
        explore_range(0.0, (0.0, 1.0))
    }

    fn sanitize(&mut self) {
        for zone in [
            &mut self.mane,
            &mut self.ruff,
            &mut self.tail,
            &mut self.feathering,
        ] {
            *zone = sanitize_axis(*zone, 0.0, Self::span());
        }
    }

    fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        let mut zone = || take_span(bytes, Self::span());
        let fur = Self {
            mane: zone()?,
            ruff: zone()?,
            tail: zone()?,
            feathering: zone()?,
        };
        // The tufts at its ears.
        skip(bytes, 1)?;
        Ok(fur)
    }
}

/// What the older key for a horn says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum OneHorn {
    #[default]
    None,
    Unicorn,
}

choice!(OneHorn: None => "none", Unicorn => "unicorn");

/// What it wore on its head, but for its fangs and tusks: a species has its own
/// teeth.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in super::super) struct Ornaments {
    /// One horn on the forehead.
    pub horn: Option<Horn>,
    /// One either side of the crown.
    pub paired_horns: Option<Horn>,
    pub antlers: Option<Antlers>,
}

/// A horn: how far it turned from its root to its tip, and its two colours.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(default)]
pub(in super::super) struct Horn {
    #[serde(with = "scaled")]
    pub curve: f32,
    #[serde(with = "scaled::triple")]
    pub base: [f32; 3],
    #[serde(with = "scaled::triple")]
    pub tip: [f32; 3],
}

impl Default for Horn {
    fn default() -> Self {
        Self::UNICORN
    }
}

impl Horn {
    /// A unicorn's: straight and ivory.
    pub(in super::super) const UNICORN: Self = Self {
        curve: 0.0,
        base: [0.96, 0.91, 0.80],
        tip: [0.96, 0.91, 0.80],
    };

    /// How far one may turn, in whole turns.
    const CURVES: (f32, f32) = (-1.5, 1.5);

    fn sanitize(&mut self) {
        self.curve = sanitize_axis(self.curve, 0.0, Self::CURVES);
        for colour in [&mut self.base, &mut self.tip] {
            *colour = colour.map(|part| sanitize_axis(part, 0.0, (0.0, 1.0)));
        }
    }

    fn decode(bytes: &mut &[u8]) -> Result<Self, PlanDecodeError> {
        // Its length, its thickness and its taper.
        skip(bytes, 3)?;
        let curve = take_span(bytes, Self::CURVES)?;
        // Its flutes, and how they turned about it.
        skip(bytes, 2)?;
        let mut colour = || Ok([take_unit(bytes)?, take_unit(bytes)?, take_unit(bytes)?]);
        Ok(Self {
            curve,
            base: colour()?,
            tip: colour()?,
        })
    }
}

/// A pair of antlers.
#[derive(Clone, Copy, Debug, Deserialize)]
pub(in super::super) struct Antlers {
    #[serde(flatten)]
    pub beam: Horn,
    /// How many points each ended in.
    #[serde(
        default = "Antlers::points",
        deserialize_with = "scaled::deserialize_count"
    )]
    pub points: u32,
}

impl Antlers {
    /// A stag's.
    fn points() -> u32 {
        5
    }

    fn sanitize(&mut self) {
        self.beam.sanitize();
        self.points = self.points.clamp(1, 8);
    }
}

impl Ornaments {
    fn sanitize(&mut self) {
        for horn in [&mut self.horn, &mut self.paired_horns]
            .into_iter()
            .flatten()
        {
            horn.sanitize();
        }
        if let Some(antlers) = &mut self.antlers {
            antlers.sanitize();
        }
    }

    /// What a share code's block says: a mask of which pieces follow, then each.
    /// A code that stops where the block would begin names none.
    fn decode_over(&mut self, bytes: &mut &[u8]) -> Result<(), PlanDecodeError> {
        let Ok(mask) = take_byte(bytes) else {
            return Ok(());
        };
        let worn = |bit: u8| mask & 1 << bit != 0;
        if worn(0) {
            self.horn = Some(Horn::decode(bytes)?);
        }
        if worn(1) {
            self.paired_horns = Some(Horn::decode(bytes)?);
        }
        // The fangs above, those below, and the tusks.
        for bit in 2..5 {
            if worn(bit) {
                Horn::decode(bytes)?;
            }
        }
        if worn(5) {
            let beam = Horn::decode(bytes)?;
            let points = u32::from(take_byte(bytes)?);
            self.antlers = Some(Antlers { beam, points });
            // How wide they forked.
            skip(bytes, 1)?;
        }
        self.sanitize();
        Ok(())
    }
}
