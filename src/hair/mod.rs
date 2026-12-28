//! What a record says about hair, and a beast's long fur.
//!
//! A person grows hair in five places - the scalp, the brows, the upper lip,
//! the chin and the jaw's flanks - and a record says each of them apart
//! ([`style`]): which [`Style`], how it is cut ([`Cut`]), two colours faded
//! along the lock, and how much hair is painted into the skin under it
//! ([`painted`]). The axes of [`follicle`] say where each may grow. What that
//! looks like on a head is drawn elsewhere: `human::hair` grows the locks and
//! `human::paint` paints the skin.
//!
//! A beast grows none of it: its coat stands on its own skin (`animal::pelt`).
//!
//! Every lock of every avatar is drawn through one image, the [`StrandMask`],
//! which carries the single hairs along it (#340).

pub mod follicle;
pub mod mask;
pub mod painted;
pub mod style;

pub use follicle::FollicleParams;
pub use mask::{StrandMask, strand_mask};
pub use painted::{Paint, PaintedHair};
pub use style::{
    BrowStyle, ChinStyle, Cut, FlankStyle, HairRecord, MoustacheStyle, ScalpStyle, Style, Tress,
};
