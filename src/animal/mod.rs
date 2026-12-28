//! Animals: families of species, each species a page of numbers.
//!
//! One sculpt ([`sculpt`]) stands for every animal on four legs, and a species
//! is what it is read off ([`page`], [`kinds`]).

pub mod beak;
pub mod bones;
mod build;
pub mod coat;
pub mod coats;
pub mod face;
mod fit;
mod form;
pub mod hide;
pub mod kinds;
pub mod mane;
mod marks;
mod more;
mod mouth;
pub mod page;
mod paint;
pub mod parts;
pub mod pelt;
mod plumes;
pub mod sculpt;
mod sizes;
pub mod skin;
pub mod species;
mod traits;
pub mod whiskers;

pub use build::{Animal, SWING, UNDER, build};
pub use coat::Coat;
pub use face::Face;
pub use fit::Fitted;
pub use hide::Hide;
pub use more::{HEADS, TAILS_MOST};
pub use page::Page;
pub use pelt::Pelt;
pub use sculpt::{HeadFrame, Sculpt};
pub use species::Species;
pub use traits::{HEIGHTS, Traits};

#[cfg(test)]
mod worn_tests;
