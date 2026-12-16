//! `RDFa` 1.1 CURIE references (`reference ::= irelative-ref`).

use iri_rfc3987::{Iri, IriRef};

use super::{LocalGrammar, LocalNameError};

/// The `RDFa` CURIE `reference` production.
pub(super) struct CurieReference;

impl CurieReference {
    const GRAMMAR: LocalGrammar = LocalGrammar::CurieReference;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
        if lexical.starts_with("//") || Iri::parse(lexical).is_ok() {
            return Err(LocalNameError::AmbiguousWithIri {
                grammar: Self::GRAMMAR,
            });
        }
        IriRef::parse(lexical).map(|_| ()).map_err(|e| {
            let (position, character) = lexical
                .char_indices()
                .take_while(|(at, _)| *at <= e.index())
                .last()
                .unwrap_or((0, '\0'));
            LocalNameError::InvalidCharacter {
                grammar: Self::GRAMMAR,
                position,
                character,
            }
        })
    }
}
