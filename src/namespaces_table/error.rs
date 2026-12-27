//! Errors of reading and changing a [`NamespacesTable`](super::NamespacesTable).

use core::num::NonZeroUsize;

use iri_rfc3987::IriParseError;

use super::context::LocalContext;
use crate::prefix_label::PrefixLabel;

/// A malformed line of a `.namespaces` text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamespacesError {
    line: NonZeroUsize,
    kind: NamespacesErrorKind,
}

impl NamespacesError {
    pub(super) const fn new(line: NonZeroUsize, kind: NamespacesErrorKind) -> Self {
        Self { line, kind }
    }

    /// The number of the line, counting from 1.
    #[must_use]
    pub const fn line(&self) -> NonZeroUsize {
        self.line
    }

    /// What is wrong with it.
    #[must_use]
    pub const fn kind(&self) -> &NamespacesErrorKind {
        &self.kind
    }
}

impl core::fmt::Display for NamespacesError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind)
    }
}

impl core::error::Error for NamespacesError {}

/// What is wrong with a line of a `.namespaces` text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamespacesErrorKind {
    /// The text starts with a byte order mark.
    ByteOrderMark,
    /// The line has a prefix but no namespace.
    MissingNamespace,
    /// Something follows the namespace. A comment needs a line of its own.
    TrailingText {
        /// The first word after the namespace.
        text: String,
    },
    /// The first word cannot be a prefix in Turtle.
    InvalidPrefix {
        /// The word.
        text: String,
    },
    /// The second word is not an absolute IRI.
    InvalidNamespace {
        /// The word.
        text: String,
        /// Why it is not an IRI.
        error: IriParseError,
    },
    /// An earlier line gives the prefix to another namespace.
    ConflictingPrefix {
        /// The prefix.
        prefix: PrefixLabel<String>,
        /// The namespace on this line.
        namespace: String,
        /// The number of the earlier line, counting from 1.
        first_line: NonZeroUsize,
        /// The namespace on the earlier line.
        first_namespace: String,
    },
    /// Nothing follows the `!` of a path exclusion.
    EmptyExclusion,
    /// Nothing follows `@context`.
    MissingContext,
    /// The word after `@context` is not an absolute IRI.
    InvalidContext {
        /// The word.
        text: String,
        /// Why it is not an IRI.
        error: IriParseError,
    },
    /// A context has no file.
    MissingContextFile,
    /// An earlier line gives the context another file.
    ConflictingContext {
        /// The context on this line.
        context: Box<LocalContext>,
        /// The number of the earlier line, counting from 1.
        first_line: NonZeroUsize,
        /// The file on the earlier line.
        first_file: String,
    },
}

impl core::fmt::Display for NamespacesErrorKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ByteOrderMark => f.write_str("the text starts with a byte order mark"),
            Self::MissingNamespace => f.write_str("the prefix has no namespace"),
            Self::TrailingText { text } => write!(f, "unexpected {text:?} after the namespace"),
            Self::InvalidPrefix { text } => write!(f, "{text:?} is not a prefix"),
            Self::InvalidNamespace { text, error } => {
                write!(f, "{text:?} is not an absolute IRI: {error}")
            }
            Self::ConflictingPrefix {
                prefix,
                namespace,
                first_line,
                first_namespace,
            } => write!(
                f,
                "prefix '{prefix}:' is <{namespace}> here but <{first_namespace}> on line {first_line}"
            ),
            Self::EmptyExclusion => f.write_str("'!' is not followed by a path pattern"),
            Self::MissingContext => f.write_str("'@context' is not followed by an IRI and a file"),
            Self::InvalidContext { text, error } => {
                write!(f, "the context {text:?} is not an absolute IRI: {error}")
            }
            Self::MissingContextFile => f.write_str("the context has no file"),
            Self::ConflictingContext {
                context,
                first_line,
                first_file,
            } => write!(
                f,
                "the context <{}> is in {:?} here but in {first_file:?} on line {first_line}",
                context.iri(),
                context.file()
            ),
        }
    }
}

/// Why a prefix cannot be added to a [`NamespacesTable`](super::NamespacesTable).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamespacesEditError {
    /// The label is empty, or not a prefix in Turtle; a line cannot hold it.
    UnwritablePrefix {
        /// The label.
        label: PrefixLabel<String>,
    },
    /// The table already has this prefix.
    DuplicatePrefix {
        /// The label.
        label: PrefixLabel<String>,
        /// The line that has it, counting from 1.
        line: NonZeroUsize,
    },
}

impl core::fmt::Display for NamespacesEditError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnwritablePrefix { label } => {
                write!(f, "a line cannot hold the prefix '{label}:'")
            }
            Self::DuplicatePrefix { label, line } => {
                write!(f, "line {line} already has the prefix '{label}:'")
            }
        }
    }
}

impl core::error::Error for NamespacesEditError {}
