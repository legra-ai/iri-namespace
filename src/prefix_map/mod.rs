//! [`PrefixMap`] — ordered prefix → namespace bindings with expansion and
//! per-syntax abbreviation.

mod abbreviate;
mod abbreviation;
mod base;
mod binding;
mod error;
mod expand;
mod label_index;
mod map;
mod namespace_index;

pub use abbreviation::{Abbreviation, AbbreviationPolicy, FullIriReason};
pub use base::BaseIri;
pub use binding::{JsonLdPrefixFlag, PrefixBinding};
pub use error::{ExpansionError, PrefixMapError};
pub use map::{Declaration, PrefixMap, RedeclarationPolicy};
