//! The feet of beasts and birds: a beast's shaped out of its body's own skin
//! ([`beast`]), a bird's and a bat's toes grown as parts of their own.

pub mod beast;
pub(crate) mod toes;

use crate::mesh::PolyMesh;
use crate::plan::Limb;

/// A part built and placed in its joint's local space.
#[derive(Clone, Debug, PartialEq)]
pub struct Attached {
    /// Which limb it finishes.
    pub limb: Limb,
    /// The joint it is parented to.
    pub joint: usize,
    /// Its geometry, in that joint's local space.
    pub mesh: PolyMesh,
    /// How far it extends from the joint, in metres.
    pub reach: f32,
}
