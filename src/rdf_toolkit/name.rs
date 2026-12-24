//! [`RdfToolkitName`] — one abbreviated IRI.

/// An IRI as rdf-toolkit abbreviates it: `prefix:local` as an element name,
/// `&prefix;local` in an attribute value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RdfToolkitName<'a> {
    prefix: &'a str,
    local: &'a str,
}

impl<'a> RdfToolkitName<'a> {
    pub(super) const fn new(prefix: &'a str, local: &'a str) -> Self {
        Self { prefix, local }
    }

    /// The prefix, never empty.
    #[must_use]
    pub const fn prefix(&self) -> &'a str {
        self.prefix
    }

    /// The local part, exactly the rest of the IRI.
    #[must_use]
    pub const fn local(&self) -> &'a str {
        self.local
    }
}
