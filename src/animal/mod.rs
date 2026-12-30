//! Animals: families of species, each species a page of numbers.
//!
//! One sculpt ([`sculpt`]) stands for every animal on four legs, and a species
//! is what it is read off ([`page`], [`kinds`]).

pub mod beak;
pub mod bird;
pub mod bones;
pub mod bug;
mod build;
pub mod coat;
pub mod coats;
pub mod face;
mod fit;
mod form;
pub mod hide;
pub mod kinds;
pub mod mammals;
pub mod mane;
mod marks;
mod more;
mod mouth;
pub mod page;
mod paint;
pub mod parts;
pub mod pelt;
mod pinion;
mod pinions;
mod plumes;
pub mod quills;
pub mod scaled;
pub mod sculpt;
mod sizes;
pub mod skin;
mod soles;
pub mod species;
mod still;
mod traits;
pub mod trunk;
pub mod tusks;
pub mod webbed;
mod webs;
pub mod whiskers;
mod wilds;

pub use build::{Animal, SWING, UNDER, build};
pub use coat::Coat;
pub use face::Face;
pub use fit::Fitted;
pub use hide::Hide;
pub use more::{HEADS, JOINTS_MOST, TAILS_MOST};
pub use page::Page;
pub use pelt::Pelt;
pub use sculpt::{HeadFrame, Sculpt};
pub use species::Species;
pub use traits::{HEIGHTS, Traits};

#[cfg(test)]
mod worn_tests;

/// An animal of a species, as it is, for the tests that want a body on four legs or
/// one that flies.
#[cfg(test)]
pub(crate) fn named(name: &str) -> crate::AnimalParams {
    crate::AnimalParams::of(species::named(name).expect("a species"))
}
