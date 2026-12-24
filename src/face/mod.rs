//! A body's face: what a record says of one, and what moves in it.
//!
//! - [`eye`] is the pair of eyes and their lids; [`Blink`] and [`Saccades`]
//!   decide when the lids and the globes move.
//! - [`expression`], [`viseme`] and [`Talk`] move the brows, the jaw and the
//!   mouth's corners, as poses rather than geometry.
//! - [`beast`] shapes a beast's or a bird's head onto the one its plan declares
//!   (#367), with its ears, its jaw and what it wears.
//!
//! A person's face itself comes from the measured figure (`human::shape`), asked
//! for through [`FaceParams`].

pub mod beast;
pub mod blink;
pub mod expression;
pub mod eye;
mod params;
pub mod saccade;
pub mod talk;
pub mod viseme;

pub use blink::Blink;
pub use expression::Expression;
pub use eye::{Aperture, Eye, EyeParams, Eyes};
pub use params::{FaceParams, LIKENESS_RANGE, STYLE_RANGE};
pub use saccade::{SaccadeConfig, Saccaded, Saccades};
pub use talk::{Talk, TalkConfig};
pub use viseme::Viseme;

/// Smoothstep, clamped, for fading a field in and out without leaving a crease
/// where it starts or ends.
pub(crate) fn smooth(at: f32) -> f32 {
    let at = at.clamp(0.0, 1.0);
    at * at * (3.0 - 2.0 * at)
}

/// A smooth step of `at` from nothing at `from` to all of it at `to`,
/// clamped: rising when `to` is the higher, falling when it is the lower.
pub(crate) fn step(from: f32, to: f32, at: f32) -> f32 {
    let span = to - from;
    if span.abs() < f32::EPSILON {
        return if (at - from) * span.signum() >= 0.0 {
            1.0
        } else {
            0.0
        };
    }
    smooth((at - from) / span)
}
