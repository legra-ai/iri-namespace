//! Per-syntax local-name grammars: validation, escaping, unescaping.

mod error;
mod grammar;
mod json_ld;
mod ncname;
mod pn_local;
mod rdfa;
mod scanned;
mod sparql10;
mod value;

pub use error::LocalNameError;
pub use grammar::LocalGrammar;
pub use value::{EscapedLocalName, IriSuffix};

#[cfg(test)]
mod tests;
