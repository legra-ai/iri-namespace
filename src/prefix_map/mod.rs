//! [`PrefixMap`] — ordered prefix → namespace bindings with expansion and
//! per-syntax abbreviation.

mod abbreviate;
mod abbreviation;
mod base;
mod binding;
mod error;
mod expand;
mod map;
mod trie;

pub use abbreviation::{Abbreviation, FullIriReason};
pub use base::BaseIri;
pub use binding::{JsonLdPrefixFlag, PrefixBinding};
pub use error::{ExpansionError, PrefixMapError};
pub use map::{Declaration, PrefixMap, RedeclarationPolicy};
