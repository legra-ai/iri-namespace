//! JSON-LD 1.1 compact IRI suffixes (§4.4).

use super::{LocalGrammar, LocalNameError};

/// A compact IRI suffix: non-empty and not starting with `//`, which
/// would make `prefix://…` an absolute IRI.
pub(super) struct JsonLdSuffix;

impl JsonLdSuffix {
    const GRAMMAR: LocalGrammar = LocalGrammar::JsonLdSuffix;

    pub(super) fn validate(lexical: &str) -> Result<(), LocalNameError> {
        if lexical.is_empty() {
            return Err(LocalNameError::Empty {
                grammar: Self::GRAMMAR,
            });
        }
        if lexical.starts_with("//") {
            return Err(LocalNameError::AmbiguousWithIri {
                grammar: Self::GRAMMAR,
            });
        }
        Ok(())
    }
}
