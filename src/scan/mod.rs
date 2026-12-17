//! Streaming name scanning: how much of a byte window is a name.
//!
//! A lexer that reads a name token from a partial buffer needs the
//! longest prefix of the buffer that is a valid name, and whether the
//! buffer ended inside the production (so more bytes may extend it).
//! [`NameProduction::scan`] answers both in one pass, with the same
//! character rules the [`LocalGrammar`](crate::LocalGrammar) validators
//! use.

mod production;
mod unit;

#[cfg(test)]
mod tests;

pub use production::{NameProduction, NameScan};
#[cfg(test)]
mod reference_tests;
