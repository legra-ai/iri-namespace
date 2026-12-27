//! The `.namespaces` text format: a project's own prefix table.

mod context;
mod error;
mod line;
mod table;

pub use context::LocalContext;
pub use error::{NamespacesEditError, NamespacesError, NamespacesErrorKind};
pub use table::NamespacesTable;

#[cfg(test)]
mod tests;
