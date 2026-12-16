//! [`QNameSplit`] — splitting an IRI into namespace + `NCName` for
//! RDF/XML element and attribute names.

use crate::chars::CharClass;

/// An IRI split as `namespace` + `local`, where `local` is the longest
/// `NCName` suffix.
///
/// RDF/XML writes predicates and typed-node types as XML element names,
/// which have no full-IRI form. When [`Self::of`] returns `None` (the
/// IRI ends in `/`, `#`, a digit-led segment such as `…/123`, or any
/// other non-`NCName` character), the IRI cannot be serialized as a
/// predicate in RDF/XML at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QNameSplit<'a> {
    namespace: &'a str,
    local: &'a str,
}

impl<'a> QNameSplit<'a> {
    /// Split `iri` at the start of its longest `NCName` suffix.
    #[must_use]
    pub fn of(iri: &'a str) -> Option<Self> {
        let mut tail_start = iri.len();
        for (at, c) in iri.char_indices().rev() {
            if !CharClass::is_ncname_char(c) {
                break;
            }
            tail_start = at;
        }
        let split = iri[tail_start..]
            .char_indices()
            .map(|(offset, c)| (tail_start + offset, c))
            .find(|&(at, c)| CharClass::is_base_or_underscore(c) && !Self::inside_percent(iri, at))?
            .0;
        (split > 0).then(|| Self {
            namespace: &iri[..split],
            local: &iri[split..],
        })
    }

    /// Whether a split at `at` would cut a `%XX` triplet.
    fn inside_percent(iri: &str, at: usize) -> bool {
        let bytes = iri.as_bytes();
        (at >= 1 && bytes[at - 1] == b'%') || (at >= 2 && bytes[at - 2] == b'%')
    }

    /// The namespace part (to be bound with `xmlns:prefix`).
    #[must_use]
    pub fn namespace(&self) -> &'a str {
        self.namespace
    }

    /// The `NCName` local part.
    #[must_use]
    pub fn local(&self) -> &'a str {
        self.local
    }
}
