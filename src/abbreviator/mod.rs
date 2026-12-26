//! [`Abbreviator`] — abbreviation that remembers what it found.

mod admission;
mod clock;
mod form;
mod memory;
mod place;
mod remembered;
mod text_eq;

pub use admission::{PrefixAdmission, PrefixCandidate};
pub use form::{IriForm, PrefixedName};
pub use memory::Abbreviator;
pub use place::IriPlace;
