//! XML `NCName` local parts (RDF/XML `QName`).

use super::{LocalGrammar, LocalNameError};
use crate::ascii_class::AsciiClass;
use crate::chars::CharClass;

/// The XML Namespaces `NCName` production.
pub(super) struct NcNameLocal;

impl NcNameLocal {
    const GRAMMAR: LocalGrammar = LocalGrammar::NcName;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
        if lexical.is_ascii() {
            Self::validate_ascii(lexical.as_bytes())
        } else {
            Self::validate_unicode(lexical)
        }
    }

    /// The byte-table path for an all-ASCII name; the same verdict as
    /// [`Self::validate_unicode`].
    fn validate_ascii(bytes: &[u8]) -> Result<(), LocalNameError> {
        let Some((&first, rest)) = bytes.split_first() else {
            return Err(LocalNameError::Empty {
                grammar: Self::GRAMMAR,
            });
        };
        if !AsciiClass::of(first).is_start() {
            return Err(Self::invalid(0, char::from(first)));
        }
        match rest
            .iter()
            .position(|&byte| byte != b'.' && !AsciiClass::of(byte).is_name())
        {
            Some(at) => Err(Self::invalid(at + 1, char::from(rest[at]))),
            None => Ok(()),
        }
    }

    fn invalid(position: usize, character: char) -> LocalNameError {
        LocalNameError::InvalidCharacter {
            grammar: Self::GRAMMAR,
            position,
            character,
        }
    }

    /// The reference check, one Unicode character at a time.
    pub(super) fn validate_unicode(lexical: &str) -> Result<(), LocalNameError> {
        if lexical.is_empty() {
            return Err(LocalNameError::Empty {
                grammar: Self::GRAMMAR,
            });
        }
        for (at, c) in lexical.char_indices() {
            let ok = if at == 0 {
                CharClass::is_base_or_underscore(c)
            } else {
                CharClass::is_ncname_char(c)
            };
            if !ok {
                return Err(Self::invalid(at, c));
            }
        }
        Ok(())
    }
}
