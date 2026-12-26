//! [`PrefixAdmission`] — a writer's say in which prefixes are used.

/// A prefix that fits an IRI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefixCandidate<'a> {
    prefix: &'a str,
    iri: &'a str,
    namespace_len: usize,
}

impl<'a> PrefixCandidate<'a> {
    pub(super) const fn new(prefix: &'a str, iri: &'a str, namespace_len: usize) -> Self {
        Self {
            prefix,
            iri,
            namespace_len,
        }
    }

    /// The prefix label.
    #[must_use]
    pub const fn prefix(&self) -> &'a str {
        self.prefix
    }

    /// The whole IRI.
    #[must_use]
    pub const fn iri(&self) -> &'a str {
        self.iri
    }

    /// The namespace of the prefix.
    #[must_use]
    pub fn namespace(&self) -> &'a str {
        &self.iri[..self.namespace_len]
    }

    /// The rest of the IRI, before any escape.
    #[must_use]
    pub fn suffix(&self) -> &'a str {
        &self.iri[self.namespace_len..]
    }
}

/// Decides, while a document is written, which prefixes it may use: for a
/// writer that declares a prefix when it is first used, that has a limit, or
/// that makes up prefixes.
///
/// It is asked only about what is not remembered, so it costs nothing for most
/// IRIs.
pub trait PrefixAdmission {
    /// Whether the name may use this prefix. After a yes it is not asked again
    /// for this prefix, except for a local name that needs an escape, and for a
    /// namespace that another one extends. After a no it is asked again for
    /// the next IRI.
    fn admits(&mut self, candidate: PrefixCandidate<'_>) -> bool;

    /// Whether `iri`, which no declared prefix fits, stays in full until the
    /// prefixes change. After a no it is asked again.
    fn stays_full(&mut self, iri: &str) -> bool;
}

/// Admits all prefixes.
pub(super) struct AllPrefixes;

impl PrefixAdmission for AllPrefixes {
    #[inline]
    fn admits(&mut self, _: PrefixCandidate<'_>) -> bool {
        true
    }

    #[inline]
    fn stays_full(&mut self, _: &str) -> bool {
        true
    }
}
