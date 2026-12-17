#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod ascii_class;
mod chars;
mod error;
mod kind;
mod local_name;
mod name_block;
mod name_syntax;
mod namespace;
mod prefix;
mod prefix_label;
mod prefix_map;
mod prefixed;
mod qname_split;
mod scan;
mod syntax;

#[cfg(test)]
mod tests;

pub use chars::CharClass;
pub use error::NamespaceError;
pub use kind::NamespaceKind;
pub use local_name::{EscapedLocalName, IriSuffix, LocalGrammar, LocalNameError};
pub use name_syntax::{CandidateSelection, NameSyntax};
pub use namespace::Namespace;
pub use prefix::Prefix;
pub use prefix_label::{PrefixLabel, PrefixLabelError};
pub use prefix_map::{
    Abbreviation, BaseIri, Declaration, ExpansionError, FullIriReason, JsonLdPrefixFlag,
    PrefixBinding, PrefixMap, PrefixMapError, RedeclarationPolicy,
};
pub use prefixed::PrefixedNamespace;
pub use qname_split::QNameSplit;
pub use scan::{NameProduction, NameScan};
pub use syntax::{CurieSyntax, PrefixSyntax};
