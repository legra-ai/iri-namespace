//! Validation of the scanned local-name grammars through
//! [`NameProduction::scan`], so the character rules live in one place.

use super::{LocalGrammar, LocalNameError};
use crate::scan::{NameProduction, NameScan};

impl LocalNameError {
    /// The verdict for `lexical` from its scan under `grammar`.
    pub(super) fn from_scan(
        grammar: LocalGrammar,
        lexical: &str,
        production: NameProduction,
    ) -> Result<(), Self> {
        let scan: NameScan = production.scan(lexical.as_bytes());
        let length = lexical.len();
        if scan.length() == length {
            if length == 0 && !grammar.allows_empty() {
                return Err(Self::Empty { grammar });
            }
            return Ok(());
        }
        let stop = scan.stop();
        let Some(character) = lexical[stop..].chars().next() else {
            // Every unit was read: the name ends in `.`.
            return Err(Self::InvalidCharacter {
                grammar,
                position: length - 1,
                character: '.',
            });
        };
        if character == '\\' && grammar == LocalGrammar::PnLocal {
            return Err(Self::InvalidEscape { position: stop });
        }
        Err(Self::InvalidCharacter {
            grammar,
            position: stop,
            character,
        })
    }
}
