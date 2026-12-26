//! What is remembered of earlier IRIs. The entries reuse their strings.

use super::text_eq::TextEq as _;
use crate::prefix_map::FullIriReason;

/// A namespace that no other one extends, so that it is the longest match of
/// every IRI that starts with it.
#[derive(Debug, Clone, Default)]
pub(super) struct Leaf {
    namespace: String,
    /// The prefix label and its `:`, to be written in one copy.
    head: String,
}

impl Leaf {
    pub(super) fn set(&mut self, namespace: &str, head: &str) {
        self.namespace.clear();
        self.namespace.push_str(namespace);
        self.head.clear();
        self.head.push_str(head);
    }

    #[inline]
    pub(super) fn namespace(&self) -> &str {
        &self.namespace
    }

    #[inline]
    pub(super) fn head(&self) -> &str {
        &self.head
    }

    /// Whether `iri` starts with the namespace. The byte where the namespace
    /// ends tells most of the others apart.
    #[inline]
    pub(super) fn starts(&self, iri: &str) -> bool {
        let namespace = self.namespace.as_bytes();
        namespace
            .last()
            .is_none_or(|last| iri.as_bytes().get(namespace.len() - 1) == Some(last))
            && iri.text_starts_with(&self.namespace)
    }
}

/// An IRI that is written in full.
#[derive(Debug, Clone)]
pub(super) struct FullIri {
    iri: String,
    reason: FullIriReason,
}

impl FullIri {
    #[inline]
    pub(super) const fn new(reason: FullIriReason) -> Self {
        Self {
            iri: String::new(),
            reason,
        }
    }

    #[inline]
    pub(super) fn set(&mut self, iri: &str, reason: FullIriReason) {
        self.iri.clear();
        self.iri.push_str(iri);
        self.reason = reason;
    }

    pub(super) fn iri(&self) -> &str {
        &self.iri
    }

    #[inline]
    pub(super) const fn reason(&self) -> FullIriReason {
        self.reason
    }

    #[inline]
    pub(super) fn is(&self, iri: &str) -> bool {
        self.iri.len() == iri.len()
            && self.iri.as_bytes().last() == iri.as_bytes().last()
            && self.iri.text_eq(iri)
    }
}
