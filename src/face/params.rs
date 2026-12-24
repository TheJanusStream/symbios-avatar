//! What a record says about a person's face: how prominent each feature is and
//! how the whole of it is drawn. `human::shape` turns it into a face.

use serde::{Deserialize, Serialize};

/// How prominent each feature is, and how wide.
///
/// Stored as scaled integers like every other parameter block here: the AT
/// Protocol data model has no floating-point type, and a record that writes one
/// is a record other readers cannot round-trip.
///
/// The skull's own breadth and the face's length are
/// [`crate::plan::HumanoidParams`] axes and not here. All of these fall under
/// the `Features` lock.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FaceParams {
    /// How far the nose stands out, `0` flat and `1` prominent.
    #[serde(with = "crate::plan::scaled")]
    pub nose: f32,
    /// How wide the nose is across the wings, `0` narrow and `1` broad.
    ///
    /// Independent of [`Self::nose`], which is how far it stands off the face.
    /// A narrow prominent nose and a broad flat one are different faces and the
    /// record could say neither.
    #[serde(with = "crate::plan::scaled")]
    pub nose_width: f32,
    /// How heavy the brow ridge is.
    #[serde(with = "crate::plan::scaled")]
    pub brow: f32,
    /// How full the lips are.
    #[serde(with = "crate::plan::scaled")]
    pub mouth: f32,
    /// How wide the mouth is, corner to corner.
    ///
    /// **A separate axis, not a gain on [`Self::mouth`].** Fullness that
    /// widened the mouth as well as plumping it would fold two independent
    /// choices into one: a wide thin mouth and a small full one are two
    /// records, not one impossible one.
    #[serde(with = "crate::plan::scaled")]
    pub mouth_width: f32,
    /// How far the ears stand out from the head.
    #[serde(with = "crate::plan::scaled")]
    pub ears: f32,
    /// How far down the nose reaches: below zero short and turned up, above it long.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub nose_length: f32,
    /// How high the brows sit over the eyes.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub brow_height: f32,
    /// How broad the jaw is at its corners: below zero narrow, above it square.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub jaw: f32,
    /// How far the chin stands out: below zero receding, above it strong.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub chin: f32,
    /// How long the chin is, from the lower lip down.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub chin_length: f32,
    /// How broad and high the cheekbones are.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub cheekbones: f32,
    /// How full the cheeks are: below zero hollow, above it round.
    ///
    /// `0` is the body's own; `-1` to `1` is where most faces are.
    #[serde(with = "crate::plan::scaled")]
    pub cheeks: f32,
    /// How the face is drawn: `-1` as real as the scans it comes from, `0`
    /// this crate's own look, `1` clearly stylised, and on to `3`, a cartoon.
    #[serde(with = "crate::plan::scaled")]
    pub style: f32,
    /// How strongly the seed's own likeness shows: `0` is the face the other
    /// axes describe and nobody in particular, `1` a person, more a character.
    #[serde(with = "crate::plan::scaled")]
    pub likeness: f32,
}

impl Default for FaceParams {
    fn default() -> Self {
        Self {
            nose: 0.5,
            nose_width: 0.5,
            brow: 0.5,
            mouth: 0.5,
            mouth_width: 0.5,
            ears: 0.5,
            nose_length: 0.0,
            brow_height: 0.0,
            jaw: 0.0,
            chin: 0.0,
            chin_length: 0.0,
            cheekbones: 0.0,
            cheeks: 0.0,
            style: 0.0,
            likeness: 1.0,
        }
    }
}

impl FaceParams {
    /// Clamps every axis into range. Idempotent.
    ///
    /// An axis that is not a finite number falls back to its default.
    pub fn sanitize(&mut self) {
        let default = Self::default();
        for (axis, fallback) in [
            (&mut self.nose, default.nose),
            (&mut self.nose_width, default.nose_width),
            (&mut self.brow, default.brow),
            (&mut self.mouth, default.mouth),
            (&mut self.mouth_width, default.mouth_width),
            (&mut self.ears, default.ears),
        ] {
            // Quantised as well as clamped, so a record equals itself after a
            // round trip through the thousandths the wire carries. The range
            // is the exploration envelope (#160): the conservative `0..1`
            // stretched about each axis's own default, so a stored value
            // keeps its meaning and a slider can go on past the old ends.
            *axis = crate::plan::sanitize_axis(
                *axis,
                fallback,
                crate::plan::explore_range(fallback, (0.0, 1.0)),
            );
        }
        let signed = crate::plan::explore_range(0.0, (-1.0, 1.0));
        for axis in [
            &mut self.nose_length,
            &mut self.brow_height,
            &mut self.jaw,
            &mut self.chin,
            &mut self.chin_length,
            &mut self.cheekbones,
            &mut self.cheeks,
        ] {
            *axis = crate::plan::sanitize_axis(*axis, 0.0, signed);
        }
        self.style = crate::plan::sanitize_axis(self.style, default.style, STYLE_RANGE);
        self.likeness = crate::plan::sanitize_axis(self.likeness, default.likeness, LIKENESS_RANGE);
    }
}

/// How far [`FaceParams::style`] reaches: from the scans' own faces to a
/// cartoon's.
pub const STYLE_RANGE: (f32, f32) = (-1.0, 3.0);

/// How far [`FaceParams::likeness`] reaches.
pub const LIKENESS_RANGE: (f32, f32) = (0.0, 3.0);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_survives_a_round_trip_through_json() {
        let params = FaceParams::default();
        let text = serde_json::to_string(&params).expect("serialises");
        assert_eq!(
            params,
            serde_json::from_str::<FaceParams>(&text).expect("deserialises")
        );
        // Thousandths, not floating point: the wire format has no floats.
        assert!(text.contains("500"), "{text}");
        assert!(!text.contains('.'), "{text}");
    }

    #[test]
    fn sanitize_clamps_and_is_idempotent() {
        let mut params = FaceParams {
            nose: 4.0,
            nose_width: -0.5,
            brow: -2.0,
            mouth: f32::NAN,
            mouth_width: f32::NEG_INFINITY,
            ears: 3.0,
            ..FaceParams::default()
        };
        params.sanitize();
        // Bounds are the exploration envelope (#160): `0..1` stretched about
        // the 0.5 default reaches -1..2.
        assert_eq!(params.nose, 2.0);
        assert_eq!(params.nose_width, -0.5);
        assert_eq!(params.brow, -1.0);
        assert_eq!(params.ears, 2.0);
        // **A non-finite value takes the DEFAULT, not the near bound**, and this
        // file used to do the second for infinities and the first for `NaN`
        // alone. A slider cannot produce an infinity; an arithmetic accident
        // upstream can, and answering it with a mouth of zero width is a worse
        // guess than answering with a neutral one. See
        // [`crate::plan::sanitize_axis`], which is where the rule lives now.
        assert_eq!(params.mouth, 0.5);
        assert_eq!(params.mouth_width, 0.5);

        let once = params;
        params.sanitize();
        assert_eq!(once, params);
    }
}
