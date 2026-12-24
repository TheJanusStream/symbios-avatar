//! Where hair may grow, as five regions of the head.
//!
//! The scalp, the brows, the upper lip, the chin and the flanks of the jaw each
//! start and stop somewhere different and are shaped separately. A record
//! carries one set of axes for each; both the painted and the grown hair of a
//! person read them. They say where hair may grow, and nothing about what is
//! grown there.

use serde::{Deserialize, Serialize};

/// How the five regions are shaped on one head.
///
/// Kept apart from the styles: a hairline is a property of the head and stays
/// where it is when somebody changes their haircut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FollicleParams {
    /// The scalp's hairline.
    pub scalp: scalp::Params,
    /// The brows' patch.
    pub brows: brows::Params,
    /// The upper lip's patch.
    pub moustache: moustache::Params,
    /// The chin's patch.
    pub chin: chin::Params,
    /// The jaw flanks' patch.
    pub flanks: flanks::Params,
}

impl FollicleParams {
    /// Clamps every axis into the range its own region documents.
    ///
    /// Called by the record's own sanitize, and by anything that builds these
    /// from outside a record.
    pub fn sanitize(&mut self) {
        self.scalp.sanitize();
        self.brows.sanitize();
        self.moustache.sanitize();
        self.chin.sanitize();
        self.flanks.sanitize();
    }
}

/// The hair of the head, and the line it stops at.
pub mod scalp {
    use serde::{Deserialize, Serialize};

    /// How the hairline is shaped on one head.
    #[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
    pub struct Params {
        /// Where the hairline sits, `-1` receding and `+1` low on the brow.
        ///
        /// The whole curve moves together, which is what age does to it least, and
        /// what a low or high hairline is. The temples are the part that recedes on
        /// its own; see [`Self::temples`].
        #[serde(with = "crate::plan::scaled")]
        pub line: f32,
        /// How deeply the hairline notches back at the temples, `0` square across
        /// the brow and `1` two deep bays.
        ///
        /// **Separate from [`Self::line`] because recession is not a raised
        /// hairline.** A hairline that has moved up as a whole is a high forehead,
        /// which is a face somebody was born with; a hairline that has kept its
        /// midline peak while the corners went back is the pattern the word
        /// recession means. Drawing both with one axis makes every balding head
        /// look like a tall one.
        #[serde(with = "crate::plan::scaled")]
        pub temples: f32,
        /// Where the hair stops at the back, `-1` shaved high up the nape and `+1`
        /// low onto the neck.
        #[serde(with = "crate::plan::scaled")]
        pub nape: f32,
    }

    impl Default for Params {
        fn default() -> Self {
            Self {
                line: 0.0,
                temples: 0.25,
                nape: 0.0,
            }
        }
    }

    impl Params {
        /// Clamps each axis to the range its docstring promises.
        pub fn sanitize(&mut self) {
            use crate::plan::scaled::quantize;
            self.line = quantize(self.line.clamp(-1.0, 1.0));
            self.temples = quantize(self.temples.clamp(0.0, 1.0));
            self.nape = quantize(self.nape.clamp(-1.0, 1.0));
        }
    }
}

/// The eyebrows.
pub mod brows {
    use serde::{Deserialize, Serialize};

    /// How the brow patch is shaped on one head.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
    pub struct Params {
        /// How high the brow sits over the eye, `-1` low and heavy and `+1` high.
        #[serde(with = "crate::plan::scaled")]
        pub rise: f32,
        /// How far apart the two are, `-1` nearly meeting and `+1` well parted.
        #[serde(with = "crate::plan::scaled")]
        pub apart: f32,
        /// How far the tail runs past the eye's outer corner, `-1` short and `+1`
        /// long.
        #[serde(with = "crate::plan::scaled")]
        pub reach: f32,
        /// How much the brow arches, `-1` a straight bar and `+1` a high curve.
        /// Zero is the arch an ordinary brow has, not a flat one.
        #[serde(with = "crate::plan::scaled")]
        pub arch: f32,
    }

    impl Params {
        /// Clamps each axis to the range its docstring promises.
        pub fn sanitize(&mut self) {
            use crate::plan::scaled::quantize;
            self.rise = quantize(self.rise.clamp(-1.0, 1.0));
            self.apart = quantize(self.apart.clamp(-1.0, 1.0));
            self.reach = quantize(self.reach.clamp(-1.0, 1.0));
            self.arch = quantize(self.arch.clamp(-1.0, 1.0));
        }
    }
}

/// The upper lip, and on round the mouth.
pub mod moustache {
    use serde::{Deserialize, Serialize};

    /// How the upper-lip patch is shaped on one head.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
    pub struct Params {
        /// How far round the mouth it grows: `-1` a narrow patch under the nose
        /// (a Chaplin), `0` a moustache whose ends turn down at the mouth's
        /// corners, and `+1` ends that run down beside the mouth to the chin.
        #[serde(with = "crate::plan::scaled")]
        pub width: f32,
        /// How far down toward the vermilion it grows, `-1` shy of it and `+1` onto
        /// its border.
        #[serde(with = "crate::plan::scaled")]
        pub drop: f32,
    }

    impl Params {
        /// Clamps each axis to the range its docstring promises.
        pub fn sanitize(&mut self) {
            use crate::plan::scaled::quantize;
            self.width = quantize(self.width.clamp(-1.0, 1.0));
            self.drop = quantize(self.drop.clamp(-1.0, 1.0));
        }
    }
}

/// The chin, and the plane under it.
pub mod chin {
    use serde::{Deserialize, Serialize};

    /// How the chin patch is shaped on one head.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
    pub struct Params {
        /// How wide the patch is, `-1` a narrow tuft and `+1` the whole chin.
        #[serde(with = "crate::plan::scaled")]
        pub width: f32,
        /// How far under the jaw it reaches, `-1` the chin's front only and `+1`
        /// well back along the submental plane.
        #[serde(with = "crate::plan::scaled")]
        pub under: f32,
        /// How far up toward the lower lip it grows, `-1` low on the chin and `+1`
        /// to the lip's own border.
        #[serde(with = "crate::plan::scaled")]
        pub rise: f32,
    }

    impl Params {
        /// Clamps each axis to the range its docstring promises.
        pub fn sanitize(&mut self) {
            use crate::plan::scaled::quantize;
            self.width = quantize(self.width.clamp(-1.0, 1.0));
            self.under = quantize(self.under.clamp(-1.0, 1.0));
            self.rise = quantize(self.rise.clamp(-1.0, 1.0));
        }
    }
}

/// The flanks of the jaw: sideburn, cheek and jawline.
pub mod flanks {
    use serde::{Deserialize, Serialize};

    /// How the flank patch is shaped on one head.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
    pub struct Params {
        /// How high up the cheek it grows, `-1` a low beard line and `+1` high on
        /// the cheekbone.
        #[serde(with = "crate::plan::scaled")]
        pub cheek: f32,
        /// How far below the jawline it rides, `-1` stopping on the border and `+1`
        /// well down the neck.
        #[serde(with = "crate::plan::scaled")]
        pub under: f32,
        /// How far forward of the ear the sideburn begins, `-1` well back and `+1`
        /// onto the cheek.
        #[serde(with = "crate::plan::scaled")]
        pub sideburn: f32,
    }

    impl Params {
        /// Clamps each axis to the range its docstring promises.
        pub fn sanitize(&mut self) {
            use crate::plan::scaled::quantize;
            self.cheek = quantize(self.cheek.clamp(-1.0, 1.0));
            self.under = quantize(self.under.clamp(-1.0, 1.0));
            self.sideburn = quantize(self.sideburn.clamp(-1.0, 1.0));
        }
    }
}
