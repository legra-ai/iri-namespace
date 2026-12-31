//! Longest-prefix index over namespace IRIs: binding indices sorted by
//! (namespace, declaration order), searched in place over the entries' own
//! text, so the index costs four bytes per binding.
//!
//! The predecessor of a key in namespace order either is the key's longest
//! matching namespace or shares a prefix with the key that contains that
//! namespace. A lookup therefore searches for the key, and while the
//! predecessor does not match, searches again for the common prefix of the
//! two; every round strictly shortens the key.

use super::binding::PrefixBinding;

/// Index of a binding in the map's declaration-ordered entries.
pub(super) type BindingIndex = u32;

/// Namespace bytes of the map's entries, addressed by binding index.
#[derive(Clone, Copy)]
pub(super) struct Namespaces<'a>(pub(super) &'a [PrefixBinding]);

impl<'a> Namespaces<'a> {
    fn bytes(self, binding: BindingIndex) -> &'a [u8] {
        #[cfg(test)]
        tests::LOOKUPS.set(tests::LOOKUPS.get() + 1);
        self.0[binding as usize].namespace().as_str().as_bytes()
    }
}

/// The namespace index.
#[derive(Debug, Clone, Default)]
pub(super) struct NamespaceIndex {
    // bounded: one entry per declared prefix, ordered by (namespace, index).
    sorted: Vec<BindingIndex>,
}

impl NamespaceIndex {
    /// Index every entry, in declaration order.
    pub(super) fn rebuild(entries: &[PrefixBinding]) -> Self {
        let mut sorted: Vec<BindingIndex> = (0..entries.len())
            .map(|binding| BindingIndex::try_from(binding).expect("prefix count fits u32"))
            .collect();
        // Stable, so bindings of one namespace stay in declaration order.
        sorted.sort_by_key(|&binding| Namespaces(entries).bytes(binding));
        Self { sorted }
    }

    /// Index `binding`, which is not indexed.
    pub(super) fn insert(&mut self, namespaces: Namespaces<'_>, binding: BindingIndex) {
        let at = self.place(namespaces, binding);
        self.sorted.insert(at, binding);
    }

    /// Forget `binding`, which is indexed and still has the same namespace.
    pub(super) fn remove(&mut self, namespaces: Namespaces<'_>, binding: BindingIndex) {
        let at = self.place(namespaces, binding);
        let removed = self.sorted.remove(at);
        debug_assert_eq!(removed, binding, "the index is sorted");
    }

    /// The slot of `binding`, or where it belongs.
    fn place(&self, namespaces: Namespaces<'_>, binding: BindingIndex) -> usize {
        let key = (namespaces.bytes(binding), binding);
        self.sorted
            .partition_point(|&other| (namespaces.bytes(other), other) < key)
    }

    /// The first slot whose namespace sorts after `key`.
    fn successor(&self, namespaces: Namespaces<'_>, key: &[u8]) -> usize {
        self.sorted
            .partition_point(|&other| namespaces.bytes(other) <= key)
    }

    /// Whether an indexed namespace is longer than `namespace` and starts with
    /// it. The first one that sorts after it then does.
    pub(super) fn extends(&self, namespaces: Namespaces<'_>, namespace: &str) -> bool {
        let namespace = namespace.as_bytes();
        self.sorted
            .get(self.successor(namespaces, namespace))
            .is_some_and(|&next| namespaces.bytes(next).starts_with(namespace))
    }

    /// The deepest namespace that is a prefix of `iri` and no longer than
    /// `limit` bytes, with its bindings in declaration order.
    pub(super) fn deepest(
        &self,
        namespaces: Namespaces<'_>,
        iri: &str,
        limit: usize,
    ) -> Option<(usize, &[BindingIndex])> {
        let mut key = &iri.as_bytes()[..limit.min(iri.len())];
        loop {
            let end = self.successor(namespaces, key);
            let namespace = namespaces.bytes(*self.sorted[..end].last()?);
            if key.starts_with(namespace) {
                let group = self.sorted[..end]
                    .iter()
                    .rev()
                    .take_while(|&&other| namespaces.bytes(other) == namespace)
                    .count();
                return Some((namespace.len(), &self.sorted[end - group..end]));
            }
            let shared = key
                .iter()
                .zip(namespace)
                .take_while(|(a, b)| a == b)
                .count();
            key = &key[..shared];
        }
    }
}

#[cfg(test)]
mod tests;
