//! XML `NCName` local parts (RDF/XML `QName`).

use super::{LocalGrammar, LocalNameError};
use crate::chars::CharClass;

/// The XML Namespaces `NCName` production.
pub(super) struct NcNameLocal;

impl NcNameLocal {
    const GRAMMAR: LocalGrammar = LocalGrammar::NcName;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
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
                return Err(LocalNameError::InvalidCharacter {
                    grammar: Self::GRAMMAR,
                    position: at,
                    character: c,
                });
            }
        }
        Ok(())
    }
}
