//! Generating a readable, deterministic prefix for a namespace.

mod candidate;
mod climb;
mod difference;
mod host;
mod namer;
mod rules;
mod shape;
mod words;

pub(crate) use climb::{Climber, LabelAssigner};
pub use difference::{NamespaceDifference, NamespaceDifferences};
pub use namer::PrefixNamer;
pub use rules::PrefixRules;
pub(crate) use shape::NamespaceShape;

#[cfg(test)]
mod tests;
