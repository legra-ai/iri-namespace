//! [`RdfToolkitNameError`] — names that rdf-toolkit cannot write faithfully.

use crate::local_name::LocalNameError;

/// Why rdf-toolkit's abbreviation of an IRI is not a faithful name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdfToolkitNameError {
    /// No declared namespace covers the IRI, or the longest one that does
    /// leaves a rest that is not a local name.
    NoPrefix,
    /// Only the default namespace covers the IRI, and the document declares
    /// no default namespace.
    DefaultNamespace,
    /// The local part is not an XML `NCName`, so it cannot be part of an
    /// element name.
    ElementName(LocalNameError),
    /// The abbreviation stands for another IRI.
    ChangesIri {
        /// The IRI that a reader would get.
        written: String,
    },
}

impl core::fmt::Display for RdfToolkitNameError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoPrefix => f.write_str("no declared prefix abbreviates the IRI"),
            Self::DefaultNamespace => {
                f.write_str("only the default namespace covers the IRI, and it is not written")
            }
            Self::ElementName(error) => write!(f, "not an XML element name: {error}"),
            Self::ChangesIri { written } => {
                write!(f, "the abbreviation would stand for <{written}>")
            }
        }
    }
}

impl core::error::Error for RdfToolkitNameError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::ElementName(error) => Some(error),
            _ => None,
        }
    }
}
