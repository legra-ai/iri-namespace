//! Prefix-map declaration and expansion errors.

use crate::local_name::LocalNameError;
use crate::name_syntax::NameSyntax;

/// A rejected prefix declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrefixMapError {
    /// The label is already bound to a different namespace and the map's
    /// [`RedeclarationPolicy`](crate::RedeclarationPolicy) is `Reject`.
    DuplicatePrefix {
        /// The label.
        label: String,
        /// The namespace it is bound to.
        existing: String,
        /// The namespace the declaration attempted.
        attempted: String,
    },
}

impl core::fmt::Display for PrefixMapError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::DuplicatePrefix {
                label,
                existing,
                attempted,
            } => write!(
                f,
                "prefix {label:?} is already bound to <{existing}>, cannot rebind to <{attempted}>",
            ),
        }
    }
}

impl core::error::Error for PrefixMapError {}

/// Why a prefixed name could not be expanded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpansionError {
    /// The syntax has no prefixed names.
    NoPrefixedNames {
        /// The syntax.
        syntax: NameSyntax,
    },
    /// The text has no `:` separator.
    MissingColon,
    /// The text is not wrapped in `[` … `]` (safe CURIE).
    NotSafeCurie,
    /// The `_` prefix denotes a blank node, not an IRI.
    BlankNode {
        /// The blank-node label after `_:`.
        label: String,
    },
    /// The prefix is not declared.
    UnknownPrefix {
        /// The prefix.
        prefix: String,
    },
    /// The prefix is declared but may not be used as a prefix in this
    /// syntax (label grammar or JSON-LD `@prefix` rule).
    PrefixNotUsable {
        /// The prefix.
        prefix: String,
        /// The syntax.
        syntax: NameSyntax,
    },
    /// The local part violates the syntax's grammar.
    InvalidLocalName(LocalNameError),
    /// Namespace + local part is not a valid IRI.
    InvalidIri {
        /// The concatenated text.
        text: String,
    },
}

impl core::fmt::Display for ExpansionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoPrefixedNames { syntax } => write!(f, "{syntax:?} has no prefixed names"),
            Self::MissingColon => f.write_str("prefixed name has no ':'"),
            Self::NotSafeCurie => f.write_str("safe CURIE must be wrapped in '[' and ']'"),
            Self::BlankNode { label } => write!(f, "'_:{label}' is a blank node, not an IRI"),
            Self::UnknownPrefix { prefix } => write!(f, "prefix {prefix:?} is not declared"),
            Self::PrefixNotUsable { prefix, syntax } => {
                write!(
                    f,
                    "prefix {prefix:?} cannot be used as a prefix in {syntax:?}"
                )
            }
            Self::InvalidLocalName(e) => write!(f, "{e}"),
            Self::InvalidIri { text } => write!(f, "expanded name is not a valid IRI: {text:?}"),
        }
    }
}

impl core::error::Error for ExpansionError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::InvalidLocalName(e) => Some(e),
            _ => None,
        }
    }
}

impl From<LocalNameError> for ExpansionError {
    fn from(e: LocalNameError) -> Self {
        Self::InvalidLocalName(e)
    }
}
