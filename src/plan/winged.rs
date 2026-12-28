//! The three ways an animal is winged.

use serde::{Deserialize, Serialize};

/// Which kind of winged animal a body is (#420): what it flies with, and with it
/// how it beats its wings, folds them, goes on the ground and rests. Which of them
/// a species is, its family says ([`crate::animal::species::Family::wings`]).
///
/// Written as its lowercase name. A name this build does not know - a family
/// a newer one added - reads as a bird rather than failing the record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WingedFamily {
    /// A bird, on feathers.
    #[default]
    Bird,
    /// A bat, on skin between its fingers.
    Bat,
    /// A sugar glider, on skin between its limbs.
    Glider,
}

named!(WingedFamily: Bird => "bird", Bat => "bat", Glider => "glider");
