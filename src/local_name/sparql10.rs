//! SPARQL 1.0 `PN_LOCAL` (referenced by OWL 2 for `abbreviatedIRI`):
//!
//! ```text
//! PN_LOCAL ::= (PN_CHARS_U | [0-9]) ((PN_CHARS | '.')* PN_CHARS)?
//! ```

use super::{LocalGrammar, LocalNameError};
#[cfg(test)]
use crate::chars::CharClass;
use crate::scan::NameProduction;

/// The SPARQL 1.0 `PN_LOCAL` production.
pub(super) struct PnLocal10;

impl PnLocal10 {
    const GRAMMAR: LocalGrammar = LocalGrammar::PnLocalSparql10;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
        let production = NameProduction::PnLocalSparql10;
        if lexical.is_ascii() && production.accepts_ascii_text(lexical.as_bytes()) == Some(true) {
            return Ok(());
        }
        LocalNameError::from_scan(Self::GRAMMAR, lexical, production)
    }

    /// The reference check, one Unicode character at a time.
    #[cfg(test)]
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

    #[cfg(test)]
    fn invalid(position: usize, character: char) -> LocalNameError {
        LocalNameError::InvalidCharacter {
            grammar: Self::GRAMMAR,
            position,
            character,
        }
    }
}
