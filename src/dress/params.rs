//! What a record asks an outfit to be.
//!
//! Four slots: a top, what is worn over it, trousers, and shoes. Each names a
//! style ([`TOPS`], [`OVERS`], [`TROUSERS`], [`SHOES`]), an explicit colour, a
//! second colour for the part that has one, how far down the limbs it runs,
//! and optionally a texture to be made of. The colour and the length used to
//! be something else, there used to be two slots of one style each, and this
//! module reads records written either way.
//!
//! ## Styles
//!
//! An open list of names. A name this build does not know is kept as it was
//! written and worn as the slot's first style: somebody in a garment of a
//! newer build is dressed, if not in the right thing. `none` leaves a slot
//! empty, down to the painted vest and shorts every skin has. A record
//! written before there were styles wears the default's in the slots it does
//! not mention, so it comes back in a whole outfit in its own colours.
//!
//! A few styles change what the other slots show. A dress is worn without
//! trousers whatever that slot says, and a tank top or a dress leaves the
//! arms bare, so the painted vest under it loses its sleeves.
//!
//! ## Colour
//!
//! An sRGB triple, as hair and irises already are. It used to be a hue and a
//! shade fed through [`dye`], which never reaches black, white or a saturated
//! colour, so an outfit could not be the one thing somebody had in mind.
//!
//! ## Length
//!
//! A share of the limb, continuous. **`0` is the limb's root, `½` its middle
//! joint and `1` its end** — sleeveless, elbow, wrist for a top; hip, knee,
//! ankle for trousers — so a value names the same landmark on every body
//! whatever its proportions. Each half is a share of that segment's own bone,
//! and the hem is a ring square to the bone it crosses.
//!
//! Lengths used to be three named cuts each, on the argument that a slider
//! would spend most of its range on hems that look like mistakes. The owner
//! asked for any length (symbios-avatar #356). Trousers still stop short of
//! the crotch at [`SHORTS`]: shorter than that is what bared it before
//! (#314), so the old shortest cut is the floor.
//!
//! ## Records written before 0.10
//!
//! Carried `sleeve` and `leg` as names and `topHue`, `topShade`, `legHue` and
//! `legShade` as axes. They read here as the lengths those names stood for and
//! the colours [`dye`] made of those axes, so every published avatar keeps its
//! colours to the thousandth and its cuts to within a row of faces. A hem is
//! a ring at its length now, where it used to sit on whichever ring of faces
//! the cut stopped at: `shorts` and `calf` land where their shares always
//! said, a little below where their hems used to sit, and `forearm` — which
//! was the whole upper-arm zone, a boundary that wanders past the elbow — is a
//! ring at [`FOREARM`], its measured average. Nothing writes the old fields
//! any more.

use serde::de::Deserializer;
use serde::ser::{SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::dye;
use super::surface::GarmentTexture;

/// How far a top's sleeves may run: from none at all to the wrist.
pub const SLEEVE_RANGE: (f32, f32) = (0.0, 1.0);

/// A short sleeve: half way down the upper arm.
pub const SHORT_SLEEVE: f32 = 0.28;

/// How far what is worn over a top may run: its sleeves as a top's do, and
/// the hem of a coat, a robe or a cloak from its shortest at `0` to its
/// longest at `1`: the knee for a coat, the ankle for the others.
pub const OVER_RANGE: (f32, f32) = (0.0, 1.0);

/// How far trousers may run: from [`SHORTS`] to the ankle.
pub const TROUSER_RANGE: (f32, f32) = (SHORTS, 1.0);

/// The shortest trousers: a third of the way down the thigh.
///
/// The old `shorts` cut, which is where #314 put it: shorts that ended at the
/// pelvis zone's own boundary left the crotch bare between the hem and the
/// trunk, and a third of the thigh clears the crotch by a hand and sits well
/// above the knee on every body the envelope produces. In the length's own
/// units that is `0.35` of the upper half.
///
/// **It does not clear the crotch on every body** (#281): the crotch's skin
/// hangs below and inside the hip, and read along the thigh's bone it lies at
/// 0.17 to 0.21 of the leg on seed 9. What covers it is the claim, which takes
/// a face touching the pelvis at any length, not this.
///
/// Provenance: **measured** at #314, as the thigh share it was.
pub const SHORTS: f32 = 0.35 * 0.5;

/// Mid-calf: the old `calf` cut, which took the thigh and 55% of the shin.
pub const CALF: f32 = 0.5 + 0.55 * 0.5;

/// Where the old `forearm` sleeve read to, and the top's default length.
///
/// That cut took the whole upper-arm zone, and the zone's edge is a
/// nearest-bone boundary that runs past the elbow and wanders. **Measured**
/// on seeds 1 and 9 as a position along the arm (#356): the old hem ran from
/// the elbow, at 0.50 and 0.50, to 0.75 on both, and sat at 0.62 and 0.60 on
/// average. A ring a fifth of the way down the forearm is that average, and
/// it is what a record naming the old cut reads as.
pub const FOREARM: f32 = 0.5 + 0.2 * 0.5;

/// The colour of a top when a record does not say: the old default's hue and
/// shade, dyed.
const TOP_DYE: (f32, f32) = (0.04, 0.62);

/// The colour of trousers when a record does not say, likewise.
const TROUSER_DYE: (f32, f32) = (0.61, 0.20);

/// The styles a top comes in. The first is what an unknown name is worn as.
/// A dress is one: its length is its skirt's.
pub const TOPS: [&str; 7] = ["tee", "top", "sweater", "tank", "tunic", "dress", NONE];

/// The styles of what is worn over a top.
pub const OVERS: [&str; 11] = [
    "jacket",
    "shirt",
    "coat",
    "overcoat",
    "hoodie",
    "waistcoat",
    "robe",
    "cloak",
    "breastplate",
    "suit",
    NONE,
];

/// The styles of trousers, and what is worn instead of them.
pub const TROUSERS: [&str; 6] = ["jeans", "slims", "cargo", "skirt", "longskirt", NONE];

/// The styles of shoes.
pub const SHOES: [&str; 6] = [
    "sneakers",
    "boots",
    "tallboots",
    "sandals",
    "techboots",
    NONE,
];

/// The style of an empty slot.
pub const NONE: &str = "none";

/// Longest style name kept, in bytes.
const LONGEST_NAME: usize = 64;

/// One garment, as a record describes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GarmentParams {
    /// Which garment it is: one of its slot's names, or one this build does
    /// not know, kept as it was read.
    pub style: String,
    /// The colour it is dyed, in sRGB.
    ///
    /// Free rather than a point on a ramp, as hair and irises are, and sRGB
    /// on both sides of every picker so nothing converts. A texture is
    /// multiplied by it, so white shows a texture as its generator paints it.
    #[serde(with = "crate::plan::scaled::triple")]
    pub colour: [f32; 3],
    /// The colour of its second part, in sRGB: a collar band, a lining, a
    /// belt, a heel. `None` takes one that goes with [`Self::colour`].
    #[serde(with = "accent", skip_serializing_if = "Option::is_none")]
    pub accent: Option<[f32; 3]>,
    /// How far down the limbs it runs: `0` the root, `½` the middle joint,
    /// `1` the end — see the module documentation.
    #[serde(with = "crate::plan::scaled")]
    pub length: f32,
    /// What it is made of, if not plain dyed cloth.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture: Option<GarmentTexture>,
}

impl GarmentParams {
    /// Clamps every field into range, onto the wire's grid. Idempotent.
    ///
    /// `range` is the garment's own — a top and a pair of trousers do not
    /// share one — and `fallback` is what a length with no position on the
    /// axis at all becomes.
    pub fn sanitize(&mut self, range: (f32, f32), fallback: &GarmentParams) {
        use crate::plan::scaled::quantize;
        for (channel, &default) in self.colour.iter_mut().zip(&fallback.colour) {
            // A channel with no position on the axis takes the garment's own
            // default rather than zero: a black shirt is a choice.
            *channel = quantize(if channel.is_finite() {
                channel.clamp(0.0, 1.0)
            } else {
                default
            });
        }
        if let Some(accent) = &mut self.accent {
            for (channel, &default) in accent.iter_mut().zip(&fallback.colour) {
                *channel = quantize(if channel.is_finite() {
                    channel.clamp(0.0, 1.0)
                } else {
                    default
                });
            }
        }
        if self.style.is_empty() || self.style.len() > LONGEST_NAME {
            self.style.clone_from(&fallback.style);
        }
        self.length = crate::plan::sanitize_axis(self.length, fallback.length, range);
        if let Some(texture) = &mut self.texture {
            texture.sanitize();
        }
    }

    /// The style as this build wears it: its own if it is one of `styles`,
    /// else the first of them.
    #[must_use]
    pub fn worn<'a>(&'a self, styles: &[&'a str]) -> &'a str {
        styles
            .iter()
            .copied()
            .find(|style| *style == self.style)
            .unwrap_or(styles[0])
    }
}

/// An accent on the wire: thousandths, as every colour is.
mod accent {
    use serde::{Serialize as _, Serializer};

    #[allow(clippy::ref_option, reason = "the signature serde asks for")]
    pub fn serialize<S: Serializer>(
        accent: &Option<[f32; 3]>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        accent
            .map(|colour| colour.map(|channel| (channel * 1000.0).round() as i64))
            .serialize(serializer)
    }
}

/// What a body is wearing.
///
/// Not `Copy`: a texture carries a whole generator config.
#[derive(Clone, Debug, PartialEq)]
pub struct OutfitParams {
    /// The top: its sleeves are its length.
    pub top: GarmentParams,
    /// What is worn over it: the sleeves of a jacket or a shirt, the hem of a
    /// coat are its length.
    pub over: GarmentParams,
    /// The trousers: their legs are their length.
    pub trousers: GarmentParams,
    /// The shoes. They have one length, whatever theirs says.
    pub shoes: GarmentParams,
}

impl Default for OutfitParams {
    fn default() -> Self {
        let plain = |style: &str, colour: [f32; 3], length: f32| GarmentParams {
            style: style.to_owned(),
            colour: colour.map(crate::plan::scaled::quantize),
            accent: None,
            length,
            texture: None,
        };
        Self {
            top: plain("tee", [0.88, 0.86, 0.82], SHORT_SLEEVE),
            over: plain("jacket", [0.10, 0.24, 0.26], OVER_RANGE.1),
            trousers: plain("jeans", [0.23, 0.29, 0.38], TROUSER_RANGE.1),
            shoes: plain("sneakers", [0.82, 0.80, 0.77], 1.0),
        }
    }
}

impl OutfitParams {
    /// Clamps every field into range. Idempotent.
    pub fn sanitize(&mut self) {
        let defaults = Self::default();
        self.top.sanitize(SLEEVE_RANGE, &defaults.top);
        self.over.sanitize(OVER_RANGE, &defaults.over);
        self.trousers.sanitize(TROUSER_RANGE, &defaults.trousers);
        self.shoes.sanitize((0.0, 1.0), &defaults.shoes);
    }

    /// The four slots, from the skin out as far as a top goes under a jacket.
    #[must_use]
    pub fn slots(&self) -> [&GarmentParams; 4] {
        [&self.top, &self.over, &self.trousers, &self.shoes]
    }

    /// Whether any of its garments asks for a texture this build can draw.
    #[must_use]
    pub fn is_textured(&self) -> bool {
        self.slots().into_iter().any(|garment| {
            garment
                .texture
                .as_ref()
                .is_some_and(|texture| texture.surface.is_known())
        })
    }
}

/// A hue and a shade, dyed and put on the wire's grid.
fn dyed((hue, shade): (f32, f32)) -> [f32; 3] {
    dye(hue, shade).map(crate::plan::scaled::quantize)
}

impl Serialize for OutfitParams {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut outfit = serializer.serialize_struct("OutfitParams", 4)?;
        outfit.serialize_field("top", &self.top)?;
        outfit.serialize_field("over", &self.over)?;
        outfit.serialize_field("trousers", &self.trousers)?;
        outfit.serialize_field("shoes", &self.shoes)?;
        outfit.end()
    }
}

/// An outfit exactly as the wire may carry it: both shapes at once.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Wire {
    top: Option<GarmentWire>,
    over: Option<GarmentWire>,
    trousers: Option<GarmentWire>,
    shoes: Option<GarmentWire>,
    // Written before 0.10: see the module documentation.
    sleeve: Option<Value>,
    leg: Option<Value>,
    top_hue: Option<i64>,
    top_shade: Option<i64>,
    leg_hue: Option<i64>,
    leg_shade: Option<i64>,
}

/// One garment as the wire carries it, every field optional so that a
/// partial object keeps the defaults of what it leaves out — the rule the
/// record module states for every block.
#[derive(Default, Deserialize)]
#[serde(default)]
struct GarmentWire {
    style: Option<String>,
    colour: Option<[i64; 3]>,
    accent: Option<[i64; 3]>,
    length: Option<i64>,
    texture: Option<Value>,
}

impl GarmentWire {
    /// This garment laid over its defaults.
    ///
    /// Read wide and clamped by `sanitize` later, as every axis is. A texture
    /// that is not one — no surface in it — is dropped; see
    /// [`GarmentTexture::from_wire`].
    fn onto(self, default: GarmentParams) -> GarmentParams {
        GarmentParams {
            style: self.style.unwrap_or(default.style),
            accent: self.accent.map(|raw| raw.map(thousandths)),
            colour: self
                .colour
                .map_or(default.colour, |raw| raw.map(thousandths)),
            length: self.length.map_or(default.length, thousandths),
            texture: self.texture.as_ref().and_then(GarmentTexture::from_wire),
        }
    }
}

/// A wire integer in thousandths, as the axis it encodes.
#[allow(
    clippy::cast_precision_loss,
    reason = "a thousandth of any value sanitize keeps is exact"
)]
fn thousandths(raw: i64) -> f32 {
    raw as f32 / 1000.0
}

/// A pre-0.10 garment, from the names and axes it was written with.
///
/// `lengths` is the old cut vocabulary for this garment; a name outside it —
/// one a newer build of the old scheme might have added — reads as `default`'s
/// length, which is what the old reader wore it as.
fn legacy(
    cut: Option<&Value>,
    lengths: &[(&str, f32)],
    hue: Option<i64>,
    shade: Option<i64>,
    (default_hue, default_shade): (f32, f32),
    default: GarmentParams,
) -> GarmentParams {
    let length = cut
        .and_then(Value::as_str)
        .and_then(|name| lengths.iter().find(|(known, _)| *known == name))
        .map_or(default.length, |&(_, length)| length);
    let hue = hue.map_or(default_hue, thousandths);
    let shade = shade.map_or(default_shade, thousandths);
    GarmentParams {
        colour: dyed((hue, shade)),
        length,
        texture: None,
        ..default
    }
}

/// The old sleeve cuts, as lengths.
const SLEEVES: [(&str, f32); 3] = [("bare", 0.0), ("forearm", FOREARM), ("wrist", 1.0)];

/// The old trouser cuts, as lengths.
const LEGS: [(&str, f32); 3] = [("shorts", SHORTS), ("calf", CALF), ("ankle", 1.0)];

impl<'de> Deserialize<'de> for OutfitParams {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let wire = Wire::deserialize(deserializer)?;
        let defaults = OutfitParams::default();
        // A garment block wins over the old fields: a record carrying both
        // was written by this build, which never writes the old ones, so the
        // block is the newer of the two.
        let of_two = wire.top.is_some()
            || wire.trousers.is_some()
            || wire.sleeve.is_some()
            || wire.leg.is_some()
            || wire.top_hue.is_some()
            || wire.top_shade.is_some()
            || wire.leg_hue.is_some()
            || wire.leg_shade.is_some();
        let top = match wire.top {
            Some(top) => top.onto(defaults.top),
            None if wire.sleeve.is_some() || wire.top_hue.is_some() || wire.top_shade.is_some() => {
                legacy(
                    wire.sleeve.as_ref(),
                    &SLEEVES,
                    wire.top_hue,
                    wire.top_shade,
                    TOP_DYE,
                    defaults.top,
                )
            }
            None => defaults.top,
        };
        let trousers = match wire.trousers {
            Some(trousers) => trousers.onto(defaults.trousers),
            None if wire.leg.is_some() || wire.leg_hue.is_some() || wire.leg_shade.is_some() => {
                legacy(
                    wire.leg.as_ref(),
                    &LEGS,
                    wire.leg_hue,
                    wire.leg_shade,
                    TROUSER_DYE,
                    defaults.trousers,
                )
            }
            None => defaults.trousers,
        };
        Ok(Self {
            top,
            over: match wire.over {
                Some(over) => over.onto(defaults.over),
                // A record of two garments was seen in those two, and its top
                // is not to vanish under a jacket nobody chose.
                None if of_two => GarmentParams {
                    style: NONE.to_owned(),
                    ..defaults.over
                },
                None => defaults.over,
            },
            trousers,
            shoes: match wire.shoes {
                Some(shoes) => shoes.onto(defaults.shoes),
                None => defaults.shoes,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dress::SurfaceConfig;

    #[test]
    fn a_record_of_two_garments_comes_back_in_a_whole_outfit() {
        // Written before there were styles: it keeps its colours, gets shoes,
        // and no jacket nobody chose is put over its top.
        let json = r#"{"top":{"colour":[900,100,100],"length":600},"trousers":{"colour":[100,100,900],"length":1000}}"#;
        let outfit: OutfitParams = serde_json::from_str(json).expect("reads");
        assert_eq!(outfit.top.worn(&TOPS), "tee");
        assert_eq!(outfit.top.colour, [0.9, 0.1, 0.1]);
        assert_eq!(outfit.over.worn(&OVERS), NONE);
        assert_eq!(outfit.trousers.worn(&TROUSERS), "jeans");
        assert_eq!(outfit.shoes.worn(&SHOES), "sneakers");
        // With no outfit at all, it is the default's.
        let none: OutfitParams = serde_json::from_str("{}").expect("reads");
        assert_eq!(none, OutfitParams::default());
        // Any one of the oldest fields says as much.
        for old in ["sleeve", "leg", "topHue", "topShade", "legHue", "legShade"] {
            let value = if old == "sleeve" || old == "leg" {
                serde_json::json!("full")
            } else {
                serde_json::json!(800)
            };
            let outfit: OutfitParams =
                serde_json::from_value(serde_json::json!({ old: value })).expect("reads");
            assert_eq!(outfit.over.worn(&OVERS), NONE, "{old}");
        }
    }

    #[test]
    fn a_style_of_a_newer_build_is_kept_and_worn_as_the_first() {
        let json = r#"{"over":{"style":"cape","accent":[1,2,3]}}"#;
        let mut outfit: OutfitParams = serde_json::from_str(json).expect("reads");
        outfit.sanitize();
        assert_eq!(outfit.over.worn(&OVERS), OVERS[0]);
        let back = serde_json::to_value(&outfit).expect("writes");
        assert_eq!(back["over"]["style"], "cape");
        assert_eq!(back["over"]["accent"], serde_json::json!([1, 2, 3]));
    }

    #[test]
    fn an_outfit_survives_a_round_trip_through_json() {
        let mut outfit = OutfitParams::default();
        outfit.top.colour = [0.9, 0.1, 0.25];
        outfit.top.length = 0.3;
        outfit.trousers.texture = Some(GarmentTexture::new(
            SurfaceConfig::named("Fabric").expect("a surface"),
        ));
        outfit.sanitize();
        let text = serde_json::to_string(&outfit).expect("serialises");
        let back: OutfitParams = serde_json::from_str(&text).expect("deserialises");
        assert_eq!(back, outfit);
        // The new shape only: nothing writes the old fields.
        let json: Value = serde_json::from_str(&text).expect("json");
        assert!(json.get("sleeve").is_none() && json.get("topHue").is_none());
        assert_eq!(json["top"]["length"], 300);
        assert_eq!(json["top"]["colour"], serde_json::json!([900, 100, 250]));
        assert!(json["top"].get("texture").is_none(), "no texture, no key");
        assert_eq!(json["trousers"]["texture"]["surface"]["$type"], "Fabric");
    }

    #[test]
    fn a_record_written_before_0_10_keeps_its_colours_and_its_cuts() {
        let json = r#"{"sleeve":"wrist","leg":"calf","topHue":300,"topShade":800,"legHue":0,"legShade":100}"#;
        let outfit: OutfitParams = serde_json::from_str(json).expect("the old shape reads");
        let old = |hue: f32, shade: f32| dye(hue, shade).map(crate::plan::scaled::quantize);
        assert_eq!(outfit.top.colour, old(0.3, 0.8));
        assert_eq!(outfit.trousers.colour, old(0.0, 0.1));
        assert_eq!(outfit.top.length, 1.0);
        assert_eq!(outfit.trousers.length, CALF);

        for (name, length) in SLEEVES {
            let outfit: OutfitParams =
                serde_json::from_str(&format!(r#"{{"sleeve":"{name}"}}"#)).expect("reads");
            assert_eq!(outfit.top.length, length, "{name}");
            // A garment named without its colours keeps the old default dye.
            assert_eq!(outfit.top.colour, old(TOP_DYE.0, TOP_DYE.1));
        }
        for (name, length) in LEGS {
            let outfit: OutfitParams =
                serde_json::from_str(&format!(r#"{{"leg":"{name}"}}"#)).expect("reads");
            assert_eq!(outfit.trousers.length, length, "{name}");
        }
    }

    #[test]
    fn an_old_cut_this_build_never_knew_reads_as_the_default_length() {
        let json = r#"{"sleeve":"cape","leg":"culottes"}"#;
        let outfit: OutfitParams = serde_json::from_str(json).expect("unknown names load");
        let defaults = OutfitParams::default();
        assert_eq!(outfit.top.length, defaults.top.length);
        assert_eq!(outfit.trousers.length, defaults.trousers.length);
    }

    #[test]
    fn a_partial_garment_keeps_the_defaults_of_the_fields_it_omits() {
        // The record module's rule, at the garment's level: a top that names
        // only its length must not take a black shirt with it.
        let json = r#"{"top":{"length":250},"trousers":{"colour":[10,20,30]}}"#;
        let outfit: OutfitParams = serde_json::from_str(json).expect("reads");
        let defaults = OutfitParams::default();
        assert_eq!(outfit.top.length, 0.25);
        assert_eq!(outfit.top.colour, defaults.top.colour);
        assert_eq!(outfit.trousers.colour, [0.01, 0.02, 0.03]);
        assert_eq!(outfit.trousers.length, defaults.trousers.length);
    }

    #[test]
    fn sanitize_clamps_each_garment_to_its_own_range_and_is_idempotent() {
        let mut outfit = OutfitParams::default();
        outfit.top.length = -3.0;
        outfit.top.colour = [9.0, -1.0, f32::NAN];
        outfit.trousers.length = 0.0;
        outfit.sanitize();
        assert_eq!(outfit.top.length, SLEEVE_RANGE.0);
        assert_eq!(outfit.top.colour[0], 1.0);
        assert_eq!(outfit.top.colour[1], 0.0);
        assert_eq!(
            outfit.top.colour[2],
            OutfitParams::default().top.colour[2],
            "a channel with no value takes the garment's default"
        );
        assert_eq!(
            outfit.trousers.length, SHORTS,
            "trousers stop short of the crotch"
        );

        let once = outfit.clone();
        outfit.sanitize();
        assert_eq!(once, outfit, "sanitize must reach a fixpoint");
    }

    #[test]
    fn a_texture_named_by_a_newer_build_survives_a_round_trip() {
        let json = r#"{"top":{"texture":{"surface":{"$type":"Tartan","sett":4},"scale":2000,"rotation":0}}}"#;
        let mut outfit: OutfitParams = serde_json::from_str(json).expect("reads");
        outfit.sanitize();
        let texture = outfit.top.texture.as_ref().expect("kept");
        assert!(!texture.surface.is_known());
        assert!(!outfit.is_textured(), "nothing this build can draw");
        let back = serde_json::to_value(&outfit).expect("writes");
        assert_eq!(back["top"]["texture"]["surface"]["$type"], "Tartan");
        assert_eq!(back["top"]["texture"]["surface"]["sett"], 4);
    }
}
