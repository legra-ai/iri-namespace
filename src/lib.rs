#![doc = include_str!("../README.md")]
#![deny(missing_docs)]

mod abbreviator;
mod ascii_class;
mod built_in_prefixes;
mod chars;
mod error;
mod iri_split;
mod kind;
mod local_name;
mod name_syntax;
mod namespace;
mod namespaces_table;
mod prefix;
mod prefix_generation;
mod prefix_label;
mod prefix_map;
mod prefix_resolution;
mod prefixed;
mod qname_split;
mod rdf_toolkit;
mod scan;
mod standard_prefix;
mod syntax;

#[cfg(test)]
mod tests;

pub use abbreviator::{
    Abbreviator, IriForm, IriPlace, PrefixAdmission, PrefixCandidate, PrefixedName,
};
pub use built_in_prefixes::BuiltInPrefixes;
pub use chars::CharClass;
pub use error::NamespaceError;
pub use iri_split::IriSplit;
pub use kind::NamespaceKind;
pub use local_name::{EscapedLocalName, IriSuffix, LocalGrammar, LocalNameError};
pub use name_syntax::{CandidateSelection, NameSyntax};
pub use namespace::Namespace;
pub use namespaces_table::{
    LocalContext, NamespacesEditError, NamespacesError, NamespacesErrorKind, NamespacesTable,
};
pub use prefix::Prefix;
pub use prefix_generation::{NamespaceDifference, NamespaceDifferences, PrefixNamer, PrefixRules};
pub use prefix_label::{PrefixLabel, PrefixLabelError};
pub use prefix_map::{
    Abbreviation, AbbreviationPolicy, BaseIri, Declaration, ExpansionError, FullIriReason,
    JsonLdPrefixFlag, PrefixBinding, PrefixMap, PrefixMapError, RedeclarationPolicy,
};
pub use prefix_resolution::{
    PrefixFinding, PrefixOrigin, PrefixPrecedence, PrefixResolution, PrefixResolver, PrefixSource,
    ResolvedPrefix, TableDistance,
};
pub use prefixed::PrefixedNamespace;
pub use qname_split::QNameSplit;
pub use rdf_toolkit::{RdfToolkitName, RdfToolkitNameError, RdfToolkitPrefixes};
pub use scan::{NameProduction, NameScan};
pub use standard_prefix::StandardPrefix;
pub use syntax::{CurieSyntax, PrefixSyntax};
