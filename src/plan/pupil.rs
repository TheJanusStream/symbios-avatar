//! The shape of an animal's pupils.

use serde::{Deserialize, Serialize};

/// The shape of a pupil: round on a dog, a vertical slit on a cat, a horizontal bar
/// on a horse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pupil {
    /// A dog's.
    #[default]
    Round,
    /// A cat's.
    Slit,
    /// A horse's.
    Bar,
}

named!(Pupil: Round => "round", Slit => "slit", Bar => "bar");
