//! What a record says about hair, region by region.
//!
//! Five regions, two layers, one entry each. A [`Tress`] is everything about
//! what grows in one region: which base style, how it is cut, the two colours it
//! fades between, and the paint under it.
//!
//! # Why the styles are five types and not one
//!
//! A bob is not a thing a chin can have. One `Style` enum covering every region
//! would make that representable, and every reader would then carry a match arm
//! for a case that cannot happen - which is how a match arm ends up doing
//! something arbitrary instead of nothing. Each region gets its own enum, and
//! [`Tress`] is generic over it so there is still only one shape of entry.
//!
//! # A name from a newer build draws nothing
//!
//! The catalogues grow additively on the wire, so a record can name a style
//! this build has never heard of. It reads as that region's `None` and the name
//! is written back unchanged ([`HairRecord`], `wire`, #351) - where 0.8.1
//! refused the whole avatar.

use std::f32::consts::TAU;

use serde::{Deserialize, Serialize};

use super::follicle::FollicleParams;
use super::painted::Paint;

pub mod brows;
pub mod chin;
pub mod flanks;
pub mod moustache;
pub mod scalp;
mod wire;

pub use brows::BrowStyle;
pub use chin::ChinStyle;
pub use flanks::FlankStyle;
pub use moustache::MoustacheStyle;
pub use scalp::ScalpStyle;
pub use wire::Unrecognised;

/// How the locks of one region are cut.
///
/// Normalised rather than metric: `0` to `1` on every axis, turned into
/// millimetres by whichever style reads them. A length in metres would mean a
/// different haircut on a child and an adult, and a record that stores metres
/// has to be migrated every time a head changes size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Cut {
    /// How long the locks are.
    #[serde(with = "crate::plan::scaled")]
    pub length: f32,
    /// How thick each lock is, `0` fine and `1` coarse.
    #[serde(with = "crate::plan::scaled")]
    pub thickness: f32,
    /// How many of them there are.
    #[serde(with = "crate::plan::scaled")]
    pub density: f32,
    /// How far they hang, `0` standing off the head and `1` falling with the
    /// ground.
    #[serde(with = "crate::plan::scaled")]
    pub droop: f32,
}

impl Default for Cut {
    fn default() -> Self {
        Self {
            length: 0.35,
            thickness: 0.5,
            density: 0.6,
            droop: 0.5,
        }
    }
}

impl Cut {
    /// Clamps and quantises every axis. Idempotent.
    pub fn sanitize(&mut self) {
        use crate::plan::scaled::quantize;
        self.length = quantize(self.length.clamp(0.0, 1.0));
        self.thickness = quantize(self.thickness.clamp(0.0, 1.0));
        self.density = quantize(self.density.clamp(0.0, 1.0));
        self.droop = quantize(self.droop.clamp(0.0, 1.0));
    }
}

/// What one region grows, both layers of it.
///
/// Generic over the region's own style enum, so the five entries are one type
/// with five parameters rather than five near-identical structs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tress<S> {
    /// Which base style, if any geometry grows here at all.
    pub style: S,
    /// How its locks are cut.
    pub cut: Cut,
    /// The colour at the roots, in sRGB.
    #[serde(with = "crate::plan::scaled::triple")]
    pub roots: [f32; 3],
    /// The colour at the tips, likewise.
    ///
    /// Two colours with a fade between them is the whole colour model, and the
    /// fade costs nothing because it is vertex colour.
    #[serde(with = "crate::plan::scaled::triple")]
    pub tips: [f32; 3],
    /// The hair painted into the skin of this region.
    pub skin: Paint,
}

impl<S: Style> Tress<S> {
    /// Clamps and quantises everything. Idempotent.
    pub fn sanitize(&mut self) {
        use crate::plan::scaled::quantize;
        self.style.sanitize();
        self.cut.sanitize();
        for channel in self.roots.iter_mut().chain(self.tips.iter_mut()) {
            *channel = quantize(channel.clamp(0.0, 1.0));
        }
        self.skin.sanitize();
    }

    /// The paint this tress lays down, raised to its style's own floor.
    ///
    /// The roots' colour where the floor bites, not the record's paint colour:
    /// where the paint was not asked for at all its colour is whatever a default
    /// left there, and a shave or a beard's underpaint is the same hair as the
    /// geometry above it (#347, #349).
    #[must_use]
    pub fn floored(&self) -> Paint {
        let mut paint = self.skin;
        if let Some(floor) = self.style.paint_floor()
            && paint.density < floor
        {
            paint.density = floor;
            paint.colour = self.roots;
        }
        paint
    }
}

/// What a region's style enum has to be able to say.
pub trait Style: Copy + Default {
    /// Whether this style grows any geometry at all.
    ///
    /// `None` variants answer `false`, which is how a record asks for a region
    /// that is painted and not grown - a shaved jaw, a drawn-on brow.
    fn grows(&self) -> bool;

    /// Clamps and quantises whatever axes the style itself carries. Idempotent.
    ///
    /// Most styles carry none, so this does nothing by default.
    fn sanitize(&mut self) {}

    /// The least painted density this style guarantees on its region, if it
    /// guarantees one.
    ///
    /// **A style may raise the floor under its own paint and may not lower it**
    /// (#347's crest, and #349's sculpted facial styles): see
    /// [`HairRecord::painted`]. `None` for every style that leaves the paint to
    /// the record.
    fn paint_floor(&self) -> Option<f32> {
        None
    }
}

/// The painted density a sculpted facial style floors its region at: full, so
/// no skin shows at a solid's rim (#349).
const SCULPTED_PAINT: f32 = 1.0;

/// A natural hair colour, along a melanin ramp.
///
/// Dark hair is very dark - the common mistake is a
/// mid-brown that reads as dusty - and the ramp reddens through the middle
/// before it lightens, because that is the order melanin actually gives up.
///
/// The ramp is not the only colour a record can
/// ask for. A record stores two sRGB colours per region and this is one
/// convenient way to pick a plausible pair, used by `reroll` and by any editor
/// preset that wants a natural head; nothing is confined to it. Its light end is
/// a warm blonde, so it cannot say grey - which is exactly why grey takes the
/// free colours rather than another point on this line.
///
/// Provenance: **carried**, unchanged, from the single colour axis this crate's
/// hair once was.
#[must_use]
pub fn melanin(shade: f32) -> [f32; 3] {
    const RAMP: [[f32; 3]; 5] = [
        [0.021, 0.017, 0.014],
        [0.098, 0.055, 0.036],
        [0.275, 0.148, 0.070],
        [0.545, 0.355, 0.140],
        [0.820, 0.660, 0.350],
    ];
    let along = shade.clamp(0.0, 1.0) * (RAMP.len() - 1) as f32;
    let stop = (along.floor() as usize).min(RAMP.len() - 2);
    let blend = along - stop as f32;
    let (low, high) = (RAMP[stop], RAMP[stop + 1]);
    [
        low[0] + (high[0] - low[0]) * blend,
        low[1] + (high[1] - low[1]) * blend,
        low[2] + (high[2] - low[2]) * blend,
    ]
}

/// Hair the melanin ramp cannot reach: a dye, from a hue and a lightness.
///
/// **The ramp is a ramp of one pigment and that is its whole virtue** - it goes
/// black, brown, red, blonde because that is the order melanin gives up, and no
/// point on it is green. A record stores free sRGB precisely so a head can be,
/// and this is the one convenient way to ask for it, as [`melanin`] is for the
/// natural end.
///
/// A cosine wheel, like `dress::dye`, and deliberately NOT that function: cloth
/// is held short of full saturation because a saturated garment reads as plastic
/// beside skin that never is, and dyed hair is the opposite case. Somebody who
/// has dyed their hair green has dyed it green. The ceiling here is high enough
/// to say so and still short of the corner of the gamut, which nothing lit
/// stays inside.
///
/// Provenance: **derived** from `dress::dye`'s wheel, **loosened** for a dye
/// rather than a cloth.
#[must_use]
pub fn dyed(hue: f32, shade: f32) -> [f32; 3] {
    let turn = hue.clamp(0.0, 1.0) * TAU;
    let level = 0.16 + 0.52 * shade.clamp(0.0, 1.0);
    let spread = 0.62 * (1.0 - (level - 0.42).abs());
    let wheel = |offset: f32| level + spread * (turn + offset).cos();
    [
        wheel(0.0).clamp(0.0, 1.0),
        wheel(2.094).clamp(0.0, 1.0),
        wheel(4.189).clamp(0.0, 1.0),
    ]
}

/// What grey the hair has gone, mixed into a colour.
///
/// **Grey is not a point on the melanin ramp and it never could be** - the
/// ramp's light end is a warm blonde, which is what pale hair with pigment in it
/// looks like, and grey hair is hair with the pigment gone; the free colours
/// are what let a record say so at all.
///
/// A straight mix toward a warm white rather than a desaturation, because that
/// is physically what is being drawn: a greying head is a MIXTURE of white
/// hairs and pigmented ones, and at any distance a person is judged from, a
/// mixture is what a mix reads as. Salt and pepper averages to grey without
/// anything having to be grey.
///
/// Warm rather than neutral: white hair keratin is faintly yellow, and a
/// neutral grey beside skin reads as blue.
///
/// Provenance: **looked up** for the direction, **tuned by render**.
#[must_use]
pub fn greyed(colour: [f32; 3], grey: f32) -> [f32; 3] {
    const WHITE: [f32; 3] = [0.760, 0.748, 0.716];
    let grey = grey.clamp(0.0, 1.0);
    [
        colour[0] + (WHITE[0] - colour[0]) * grey,
        colour[1] + (WHITE[1] - colour[1]) * grey,
        colour[2] + (WHITE[2] - colour[2]) * grey,
    ]
}

/// Everything a record says about one head of hair.
///
/// **A style name this build does not know draws nothing, and survives a
/// rewrite** (#351). The catalogues grow additively - #346 to #349 added eleven
/// names without a generation bump - so a record written by a newer build can
/// name a style this one has never heard of. It is read as that region's
/// `None`, which is what the lexicon asks of a reader ("draw nothing rather
/// than substitute another style"), with the region's cut, colours and paint
/// kept, and the style object is held verbatim in [`Self::unrecognised`] and
/// written back in its place for as long as the region still wears `None`. So
/// an older client editing somebody's avatar neither refuses it nor deletes a
/// haircut it could not draw.
///
/// **Builds before 0.9.0 do not do this.** A 0.8 reader REFUSES THE WHOLE
/// RECORD when any region names a style it does not know (measured on the
/// published 0.8.1: serde reports an unknown variant, and the avatar fails to
/// load). Every helmet and sculpted name is new in 0.9.0, so a record wearing
/// one does not load on a 0.8 client at all.
///
/// Not `Copy` since #351, because the kept style objects are not.
#[derive(Clone, Debug, PartialEq)]
pub struct HairRecord {
    /// Where each kind of hair may grow, which both layers obey.
    ///
    /// Kept beside the five rather than inside them because it is not a style:
    /// a hairline is a property of the head, and it stays where it is when
    /// somebody changes their haircut.
    pub regions: FollicleParams,
    /// The hair of the head.
    pub scalp: Tress<ScalpStyle>,
    /// The eyebrows.
    pub brows: Tress<BrowStyle>,
    /// The upper lip.
    pub moustache: Tress<MoustacheStyle>,
    /// The chin.
    pub chin: Tress<ChinStyle>,
    /// The jaw's flanks.
    pub flanks: Tress<FlankStyle>,
    /// The style objects this record named that this build does not know, by
    /// region, each read as that region's `None`.
    ///
    /// Never written as a field of its own: serialising puts each back as its
    /// region's style while that region's style is still `None`, and drops it
    /// once somebody has chosen a style there. Empty on every record this
    /// build wrote itself.
    pub unrecognised: Unrecognised,
}

impl Default for HairRecord {
    /// A person with hair on their head and eyebrows, and no facial hair.
    ///
    /// **Not the all-`None` record the derive would give**, which is a bald
    /// mannequin - and a default that has to be edited before it looks like
    /// anybody is a default in name only. This is also what a record with no
    /// `hair` block at all reads as, so an old or partial record arrives as a
    /// person rather than as a cue ball.
    ///
    /// Facial hair stays off, because it is the one part of this a body should
    /// not be given without asking: `reroll` gates it on the composites and a
    /// creator picks it deliberately.
    fn default() -> Self {
        // Generic over the style so the two grown regions are written once; a
        // closure cannot be, since each region's style is its own type.
        fn hair<S>(style: S) -> Tress<S> {
            Tress {
                style,
                cut: Cut::default(),
                roots: melanin(0.3),
                tips: melanin(0.3),
                skin: Paint {
                    density: 0.85,
                    colour: melanin(0.3),
                },
            }
        }
        Self {
            regions: FollicleParams::default(),
            scalp: hair(ScalpStyle::Crop),
            // A full brow rather than the shared default's six tenths (#205).
            brows: Tress {
                cut: Cut {
                    density: 1.0,
                    ..Cut::default()
                },
                ..hair(BrowStyle::Natural)
            },
            moustache: Tress::default(),
            chin: Tress::default(),
            flanks: Tress::default(),
            unrecognised: Unrecognised::default(),
        }
    }
}

impl HairRecord {
    /// A head with nothing grown or painted anywhere: the record's way of
    /// saying bald.
    ///
    /// Every style `None` and every paint at zero. What
    /// [`ScalpStyle::None`] and its siblings are for, in one call, because
    /// "bald" is asked for often enough - a judgement render, a helmet, a
    /// record that means it - that five assignments at each call site is how
    /// one of them gets forgotten.
    #[must_use]
    pub fn bald() -> Self {
        Self {
            regions: FollicleParams::default(),
            scalp: Tress::default(),
            brows: Tress::default(),
            moustache: Tress::default(),
            chin: Tress::default(),
            flanks: Tress::default(),
            unrecognised: Unrecognised::default(),
        }
    }

    /// Clamps and quantises everything. Idempotent.
    pub fn sanitize(&mut self) {
        self.regions.sanitize();
        self.scalp.sanitize();
        self.brows.sanitize();
        self.moustache.sanitize();
        self.chin.sanitize();
        self.flanks.sanitize();
    }

    /// The painted layer this record describes.
    ///
    /// **A style may raise the floor under its own region's paint, and may not
    /// lower it** (#347). A crest is shaved at the sides, and what is left there
    /// is stubble, not bare skin - so the style says so, through
    /// [`Style::paint_floor`], rather than leaning on a record having asked for
    /// stubble. The floor is in the tress's own roots
    /// colour, and a record already painting denser keeps exactly what it
    /// asked for: a style may describe its own shave and may not overrule an
    /// owner who wanted more.
    ///
    /// Nothing on the wire changes - the record still carries the paint it
    /// carried, and this is read on the way to the painter.
    #[must_use]
    pub fn painted(&self) -> super::painted::PaintedHair {
        super::painted::PaintedHair {
            scalp: self.scalp.floored(),
            brows: self.brows.floored(),
            moustache: self.moustache.floored(),
            chin: self.chin.floored(),
            flanks: self.flanks.floored(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_clamps_and_is_idempotent() {
        let mut record = HairRecord {
            scalp: Tress {
                style: ScalpStyle::Crop,
                cut: Cut {
                    length: 9.0,
                    thickness: -3.0,
                    density: 0.5,
                    droop: 0.5,
                },
                roots: [2.0, -1.0, 0.5],
                tips: [0.5, 0.5, 0.5],
                skin: Paint {
                    density: 4.0,
                    colour: [0.1, 0.1, 0.1],
                },
            },
            ..HairRecord::default()
        };
        record.sanitize();
        let once = record.clone();
        record.sanitize();
        assert_eq!(
            once, record,
            "sanitize moved a record it had already cleaned"
        );
        assert_eq!(record.scalp.cut.length, 1.0);
        assert_eq!(record.scalp.cut.thickness, 0.0);
        assert_eq!(record.scalp.roots[0], 1.0);
        assert_eq!(record.scalp.roots[1], 0.0);
        assert_eq!(record.scalp.skin.density, 1.0);
    }

    #[test]
    fn a_style_may_raise_the_floor_under_its_paint_and_not_lower_it() {
        let mut record = HairRecord::bald();
        record.scalp.style = ScalpStyle::Crest { height: 0.5 };
        record.scalp.roots = [0.2, 0.1, 0.05];
        let shaved = record.painted().scalp;
        assert!(shaved.density > 0.0, "a crest's shaved sides are bare skin");
        assert_eq!(shaved.colour, record.scalp.roots);
        record.scalp.skin = Paint {
            density: 0.9,
            colour: [0.5; 3],
        };
        assert_eq!(record.painted().scalp, record.scalp.skin);
        assert!(!HairRecord::bald().painted().scalp.shows());
    }
}
