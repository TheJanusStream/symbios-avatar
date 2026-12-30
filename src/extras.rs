//! What nobody is born with: horns and halos, wings and tails, fangs and
//! antennae, for people who want to be more than human (#573).
//!
//! An [`Extra`] is one piece a record wears: its `kind` (`horns`), one of that
//! kind's `style`s (`ram`), and a handful of sliders and colours every piece
//! understands in its own way. A record holds a list of them, so a body may
//! wear a halo over two pairs of horns.
//!
//! **The catalogue is data** ([`kinds`]): every kind says which styles it has,
//! what each is called and which sliders mean something to it, so an editor can
//! offer all of them without knowing any. Both names are open strings: a kind
//! or a style this build does not know draws nothing and is kept as it was
//! written.
//!
//! What a piece looks like is `crate::human::extras`'s business.

pub(crate) mod kin;

use serde::{Deserialize, Deserializer, Serialize};

use crate::plan::sanitize_axis;
use crate::plan::scaled::quantize;

/// The most pieces one record wears; a reader drops what comes after.
pub const MOST: usize = 12;

/// How far every slider goes: `0` is the piece as it was designed, `-1` to `1`
/// an ordinary difference, and the ends are meant to be too much.
pub const REACH: (f32, f32) = (-3.0, 3.0);

/// One piece a body wears that no body grows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Extra {
    /// What it is, by the name the catalogue gives it.
    pub kind: String,
    /// Which one of its kind.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub style: String,
    /// How large it is altogether.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub size: f32,
    /// How long it is for its size.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub length: f32,
    /// How thick or broad it is for its size.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub width: f32,
    /// How much it bends.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub curve: f32,
    /// How much it winds.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub twist: f32,
    /// How far a pair stands apart, or how wide a set is opened.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub spread: f32,
    /// How far it leans, forward above zero.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub lean: f32,
    /// Where it sits, higher or further forward above zero.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub place: f32,
    /// How rich it is: more branches, feathers, spikes, rings.
    #[serde(default, with = "crate::plan::scaled", skip_serializing_if = "plain")]
    pub detail: f32,
    /// Its colour in sRGB, or the style's own.
    #[serde(
        default,
        with = "crate::plan::scaled::chosen",
        skip_serializing_if = "Option::is_none"
    )]
    pub colour: Option<[f32; 3]>,
    /// The colour it runs to at its tips, or its second one, in sRGB; or the
    /// style's own.
    #[serde(
        default,
        with = "crate::plan::scaled::chosen",
        skip_serializing_if = "Option::is_none"
    )]
    pub tip: Option<[f32; 3]>,
    /// How brightly it shines of itself, `0` to `1`, or the style's own.
    #[serde(
        default,
        with = "crate::plan::scaled::chosen_one",
        skip_serializing_if = "Option::is_none"
    )]
    pub glow: Option<f32>,
}

/// Reads the pieces of a record one by one: whatever is not a piece is left
/// out, and the avatar still comes with the others.
pub(crate) fn legible<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Extra>, D::Error> {
    Ok(match serde_json::Value::deserialize(from)? {
        serde_json::Value::Array(all) => all
            .into_iter()
            .filter_map(|one| serde_json::from_value(one).ok())
            .collect(),
        _ => Vec::new(),
    })
}

/// Whether a slider rests where the design left it, which a record leaves out.
fn plain(value: &f32) -> bool {
    *value == 0.0
}

/// One of the sliders of an [`Extra`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slider {
    /// [`Extra::size`].
    Size,
    /// [`Extra::length`].
    Length,
    /// [`Extra::width`].
    Width,
    /// [`Extra::curve`].
    Curve,
    /// [`Extra::twist`].
    Twist,
    /// [`Extra::spread`].
    Spread,
    /// [`Extra::lean`].
    Lean,
    /// [`Extra::place`].
    Place,
    /// [`Extra::detail`].
    Detail,
}

impl Slider {
    /// Every slider, in the order an editor lists them.
    pub const ALL: [Self; 9] = [
        Self::Size,
        Self::Length,
        Self::Width,
        Self::Curve,
        Self::Twist,
        Self::Spread,
        Self::Lean,
        Self::Place,
        Self::Detail,
    ];
}

/// One design of a kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Its name on a record.
    pub name: &'static str,
    /// Its name for a person.
    pub label: &'static str,
    /// Its own colour, in sRGB.
    pub colour: [f32; 3],
    /// Its own second colour.
    pub tip: [f32; 3],
    /// How brightly it shines by itself.
    pub glow: f32,
    /// The sliders it answers to, each with what it does here in a word or
    /// two: `(Slider::Curve, "Curl")`.
    pub sliders: &'static [(Slider, &'static str)],
}

/// One kind of piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    /// Its name on a record.
    pub name: &'static str,
    /// Its name for a person.
    pub label: &'static str,
    /// Where it belongs, for grouping: `Head`, `Face`, `Back`, `Body`,
    /// `Skin`, `Eyes`.
    pub group: &'static str,
    /// Its designs. The first is what a piece starts as.
    pub styles: &'static [Style],
}

impl Kind {
    /// The design called `name`.
    #[must_use]
    pub fn style(&self, name: &str) -> Option<&'static Style> {
        self.styles.iter().find(|style| style.name == name)
    }

    /// Whether an animal can wear it. The others belong on a person's face, limbs
    /// or clothes.
    #[must_use]
    pub fn fits_animals(&self) -> bool {
        matches!(
            self.name,
            "horns" | "antlers" | "unicorn" | "crystals" | "antennae" | "halo" | "wings" | "spines"
        )
    }

    /// Whether a design is put on over the clothes, and so sits on a sleeve
    /// where there is one. Everything else grows out of the skin, and comes
    /// through whatever is worn there.
    #[must_use]
    pub fn over_clothes(&self, style: &str) -> bool {
        match self.name {
            "shoulders" | "machines" | "cape" => true,
            // A spur is bone, a bracer is strapped on.
            "limbs" => style != "spurs",
            // The anklet that carries a pair of small wings.
            "fins" => style == "hermes",
            _ => false,
        }
    }
}

/// Every kind of piece this build can draw, in the order an editor offers them.
pub fn kinds() -> impl Iterator<Item = &'static Kind> {
    let grown = crate::human::extras::KINDS;
    grown.iter().chain(crate::human::marks::KINDS)
}

/// The style that says an animal has none of a kind it is born with: no design
/// is called so, and a piece without a design is not drawn but still stands in
/// for the animal's own.
pub const NONE: &str = "none";

/// Every kind of piece an animal can have, in the order an editor offers them:
/// what of a person's fits one, and what only an animal has.
pub fn animal_kinds() -> impl Iterator<Item = &'static Kind> {
    let own = [
        &crate::animal::mane::MANE,
        &crate::animal::mane::BRUSH,
        &crate::animal::beak::BEAK,
        &crate::animal::whiskers::WHISKERS,
        &crate::animal::quills::QUILLS,
        &crate::animal::trunk::TRUNK,
        &crate::animal::tusks::TUSKS,
        &crate::animal::tusks::NOSE_HORN,
        &crate::animal::tusks::TAIL_END,
    ];
    kinds().filter(|kind| kind.fits_animals()).chain(own)
}

impl Extra {
    /// Whether it takes up the back, where a cloak or a hood would lie.
    pub(crate) fn on_the_back(&self) -> bool {
        matches!(self.kind.as_str(), "wings" | "cape" | "spines" | "machines")
    }

    /// Whether it stands on the crown of the head, where a hat would go.
    pub(crate) fn on_the_head(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "horns" | "antlers" | "ears" | "unicorn" | "antennae" | "crown" | "halo" | "spell"
        ) && !(self.kind == "ears" && self.style == "elf")
    }

    /// A piece as it was designed.
    #[must_use]
    pub fn new(kind: &str, style: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            style: style.to_owned(),
            size: 0.0,
            length: 0.0,
            width: 0.0,
            curve: 0.0,
            twist: 0.0,
            spread: 0.0,
            lean: 0.0,
            place: 0.0,
            detail: 0.0,
            colour: None,
            tip: None,
            glow: None,
        }
    }

    /// What one of its sliders stands at.
    #[must_use]
    pub fn at(&self, slider: Slider) -> f32 {
        match slider {
            Slider::Size => self.size,
            Slider::Length => self.length,
            Slider::Width => self.width,
            Slider::Curve => self.curve,
            Slider::Twist => self.twist,
            Slider::Spread => self.spread,
            Slider::Lean => self.lean,
            Slider::Place => self.place,
            Slider::Detail => self.detail,
        }
    }

    /// One of its sliders, to be set.
    pub fn at_mut(&mut self, slider: Slider) -> &mut f32 {
        match slider {
            Slider::Size => &mut self.size,
            Slider::Length => &mut self.length,
            Slider::Width => &mut self.width,
            Slider::Curve => &mut self.curve,
            Slider::Twist => &mut self.twist,
            Slider::Spread => &mut self.spread,
            Slider::Lean => &mut self.lean,
            Slider::Place => &mut self.place,
            Slider::Detail => &mut self.detail,
        }
    }

    /// Clamps every field into range, onto the wire's grid. Idempotent.
    pub fn sanitize(&mut self) {
        for name in [&mut self.kind, &mut self.style] {
            if name.len() > 64 {
                *name = name.chars().take(32).collect();
            }
        }
        for slider in Slider::ALL {
            let value = self.at_mut(slider);
            *value = sanitize_axis(*value, 0.0, REACH);
        }
        for colour in [&mut self.colour, &mut self.tip].into_iter().flatten() {
            for channel in colour {
                let safe = if channel.is_finite() { *channel } else { 0.0 };
                *channel = quantize(safe.clamp(0.0, 1.0));
            }
        }
        if let Some(glow) = &mut self.glow {
            let safe = if glow.is_finite() { *glow } else { 0.0 };
            *glow = quantize(safe.clamp(0.0, 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::AvatarRecord;

    #[test]
    fn what_is_no_piece_costs_nobody_the_avatar() {
        let read = |extras: serde_json::Value| -> Vec<String> {
            let mut wire = serde_json::to_value(AvatarRecord::default()).expect("writes");
            wire["extras"] = extras;
            let record: AvatarRecord = serde_json::from_value(wire).expect("the avatar reads");
            record.extras.into_iter().map(|one| one.kind).collect()
        };
        let horns = serde_json::json!({ "kind": "horns", "style": "ram", "size": 500 });
        for odd in [
            serde_json::json!({}),
            serde_json::json!(null),
            serde_json::json!("horns"),
            serde_json::json!({ "kind": "horns", "size": null }),
            serde_json::json!({ "kind": "horns", "colour": [1, 2] }),
        ] {
            assert_eq!(read(serde_json::json!([odd, horns])), ["horns"], "{odd}");
        }
        for odd in [serde_json::json!(null), horns, serde_json::json!(3)] {
            assert!(read(odd).is_empty());
        }
    }
}
