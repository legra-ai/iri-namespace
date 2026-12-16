//! [`LocalNameError`] — typed local-name grammar failures.

use super::LocalGrammar;

/// Why a string is not a valid local name (lexical form) or why an IRI
/// suffix cannot be written as one, for a given [`LocalGrammar`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalNameError {
    /// The grammar requires a non-empty local name.
    Empty {
        /// The grammar that was applied.
        grammar: LocalGrammar,
    },
    /// A character is not allowed at this position and cannot be escaped.
    InvalidCharacter {
        /// The grammar that was applied.
        grammar: LocalGrammar,
        /// Byte offset of the character.
        position: usize,
        /// The offending character.
        character: char,
    },
    /// A backslash is not followed by a `PN_LOCAL_ESC` character.
    InvalidEscape {
        /// Byte offset of the backslash.
        position: usize,
    },
    /// The text would be read as an absolute or network-path IRI rather
    /// than as a compact IRI (JSON-LD `prefix://…`, `RDFa` `//…`, or an
    /// `RDFa` reference that is itself an absolute IRI).
    AmbiguousWithIri {
        /// The grammar that was applied.
        grammar: LocalGrammar,
    },
}

impl core::fmt::Display for LocalNameError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Empty { grammar } => write!(f, "{grammar:?} local name must not be empty"),
            Self::InvalidCharacter {
                grammar,
                position,
                character,
            } => write!(
                f,
                "{grammar:?} local name cannot contain {character:?} at byte {position}",
            ),
            Self::InvalidEscape { position } => {
                write!(f, "invalid PN_LOCAL_ESC escape at byte {position}")
            }
            Self::AmbiguousWithIri { grammar } => {
                write!(f, "{grammar:?} local name would be read as an IRI")
            }
        }
    }
}

impl core::error::Error for LocalNameError {}
