//! Hair that is painted on rather than grown.
//!
//! The first of the two layers: hair drawn into the skin's own colour, at the
//! density and colour each region asks for. Geometry gives hair a silhouette
//! and catches light; paint gives it coverage, and is the whole of a shaved
//! jaw or a drawn-on brow.

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// How one region's painted hair looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Paint {
    /// How much of the skin it covers, `0` bare and `1` solid.
    ///
    /// Density rather than opacity: at `1` the skin under a full mask is that
    /// colour, and between the two the grain shows through, which is what
    /// stubble is.
    #[serde(with = "crate::plan::scaled")]
    pub density: f32,
    /// What colour, in sRGB.
    ///
    /// Stored as three scaled ints like every other colour a record carries, so
    /// the wire format has no floats in it.
    #[serde(with = "crate::plan::scaled::triple")]
    pub colour: [f32; 3],
}

impl Paint {
    /// Clamps the density and the colour into range. Idempotent.
    pub fn sanitize(&mut self) {
        use crate::plan::scaled::quantize;
        self.density = quantize(self.density.clamp(0.0, 1.0));
        for channel in &mut self.colour {
            *channel = quantize(channel.clamp(0.0, 1.0));
        }
    }

    /// Whether it would paint anything at all.
    #[must_use]
    pub fn shows(&self) -> bool {
        self.density > 0.0
    }

    /// Its colour as a vector.
    #[must_use]
    pub fn tone(&self) -> Vec3 {
        Vec3::from_array(self.colour)
    }
}

/// The painted layer of a whole head of hair: what each region paints.
///
/// What [`HairRecord::painted`](super::HairRecord::painted) answers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PaintedHair {
    /// Under the hair of the head, which is what stops a thin style reading as
    /// a bald one.
    pub scalp: Paint,
    /// The brows, which most faces want painted whether or not they are grown.
    pub brows: Paint,
    /// The upper lip.
    pub moustache: Paint,
    /// The chin.
    pub chin: Paint,
    /// The jaw's flanks.
    pub flanks: Paint,
}
