//! Painting a body.
//!
//! A person's skin is painted by the place on the measured figure
//! (`human::paint`), from the complexion a record says ([`SkinParams`]).
//!
//! A beast's or a bird's atlas is painted in two steps (#368): [`bake()`]
//! rasterises the unwrapped body into texture space, answering "where on the
//! body is this texel?" once, and `coat` then runs as a function of one
//! texel's sample, its colours derived from the coat's loci or the plumage.
//!
//! Output is a [`symbios_texture::generator::TextureMap`] - the same container
//! every other symbios generator produces - so an avatar's skin travels through
//! the ecosystem's existing image-conversion and upload path unchanged.

#[cfg(feature = "serde-avatar")]
pub mod atlas_serde;
pub mod bake;
pub(crate) mod coat;
pub(crate) mod shade;
mod skin;

pub use bake::{AtlasGeometry, Texel, bake};
pub use coat::{coat_colour, coat_swatches};
pub use skin::SkinParams;
