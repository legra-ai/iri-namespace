//! Choosing one prefix for every namespace of a document.

mod declared;
mod finding;
mod precedence;
mod resolution;
mod resolver;
mod source;

pub use finding::PrefixFinding;
pub use precedence::PrefixPrecedence;
pub use resolution::{PrefixResolution, ResolvedPrefix};
pub use resolver::PrefixResolver;
pub use source::{PrefixOrigin, PrefixSource, TableDistance};
