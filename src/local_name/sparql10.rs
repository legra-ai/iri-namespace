//! SPARQL 1.0 `PN_LOCAL` (referenced by OWL 2 for `abbreviatedIRI`):
//!
//! ```text
//! PN_LOCAL ::= (PN_CHARS_U | [0-9]) ((PN_CHARS | '.')* PN_CHARS)?
//! ```

use super::{LocalGrammar, LocalNameError};
use crate::ascii_class::AsciiClass;
use crate::chars::CharClass;

/// The SPARQL 1.0 `PN_LOCAL` production.
pub(super) struct PnLocal10;

impl PnLocal10 {
    const GRAMMAR: LocalGrammar = LocalGrammar::PnLocalSparql10;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
        if lexical.is_ascii() {
            Self::validate_ascii(lexical.as_bytes())
        } else {
            Self::validate_unicode(lexical)
        }
    }

    /// The byte-table path for an all-ASCII local name; the same verdict as
    /// [`Self::validate_unicode`].
    fn validate_ascii(bytes: &[u8]) -> Result<(), LocalNameError> {
        let Some((&first, rest)) = bytes.split_first() else {
            return Err(LocalNameError::Empty {
                grammar: Self::GRAMMAR,
            });
        };
        let class = AsciiClass::of(first);
        if !(class.is_start() || class.is_digit()) {
            return Err(Self::invalid(0, char::from(first)));
        }
        for (at, &byte) in rest.iter().enumerate() {
            if byte != b'.' && !AsciiClass::of(byte).is_name() {
                return Err(Self::invalid(at + 1, char::from(byte)));
            }
        }
        match bytes.last() {
            Some(b'.') => Err(Self::invalid(bytes.len() - 1, '.')),
            _ => Ok(()),
        }
    }

    /// The reference check, one Unicode character at a time.
    pub(super) fn validate_unicode(lexical: &str) -> Result<(), LocalNameError> {
        let mut last = None;
        for (at, c) in lexical.char_indices() {
            let ok = if at == 0 {
                CharClass::is_base_or_underscore(c) || c.is_ascii_digit()
            } else {
                c == '.' || CharClass::is_name_char(c)
            };
            if !ok {
                return Err(Self::invalid(at, c));
            }
            last = Some((at, c));
        }
        match last {
            None => Err(LocalNameError::Empty {
                grammar: Self::GRAMMAR,
            }),
            Some((at, '.')) => Err(Self::invalid(at, '.')),
            Some(_) => Ok(()),
        }
    }

    fn invalid(position: usize, character: char) -> LocalNameError {
        LocalNameError::InvalidCharacter {
            grammar: Self::GRAMMAR,
            position,
            character,
        }
    }
}
