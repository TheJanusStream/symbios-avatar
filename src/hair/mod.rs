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
//! A beast grows none of it. Its ruff, its brush, its feathering and its ear
//! tufts are cards on its body's own zones, and its mane one closed solid
//! ([`fur`]); a bird's contour feathers are the same cards.
//!
//! Every card and lock of every avatar is cut out of one image, the
//! [`StrandMask`], so its end frays into strands rather than stopping on a line
//! (#340).

mod clump;
pub mod follicle;
pub mod fur;
pub mod mask;
pub mod painted;
pub mod style;

pub use follicle::FollicleParams;
pub use mask::{StrandMask, strand_mask};
pub use painted::{Paint, PaintedHair};
pub use style::{
    BrowStyle, ChinStyle, Cut, FlankStyle, HairRecord, MoustacheStyle, ScalpStyle, Style, Tress,
};
