//! The `.namespaces` text format: a project's own prefix table.

mod error;
mod line;
mod table;

pub use error::{NamespacesEditError, NamespacesError, NamespacesErrorKind};
pub use table::NamespacesTable;

#[cfg(test)]
mod tests;
