//! Label → binding lookup: an open-addressing table of binding indices
//! hashed with `FxHash`, probing the entries' own labels, so the map keeps
//! no second copy of any label.
//!
//! `FxHash` has no secret, so a document can choose labels that share a
//! slot. A probe therefore ends after [`LabelIndex::MAX_PROBE`] slots, and a
//! label that finds no free slot within them goes to a list sorted by label.
//! A lookup compares at most `MAX_PROBE` labels plus a binary search of that
//! list, whatever the labels are, and needs no randomness.

use core::hash::Hasher;

use rustc_hash::FxHasher;

use super::binding::PrefixBinding;
use super::namespace_index::BindingIndex;

/// Marks an unused slot.
const EMPTY: BindingIndex = BindingIndex::MAX;

/// The label index.
#[derive(Debug, Clone, Default)]
pub(super) struct LabelIndex {
    // bounded: a power of two at most four times the declared prefixes.
    slots: Vec<BindingIndex>,
    /// The bindings whose probe found no free slot, sorted by label.
    // bounded: at most one entry per declared prefix.
    crowded: Vec<BindingIndex>,
    len: usize,
}

impl LabelIndex {
    /// The fewest slots a non-empty table has.
    const MIN_SLOTS: usize = 8;

    /// The most slots a label is looked for in. In a table at most half
    /// full, labels that were not chosen to collide practically always
    /// find a free slot within them.
    const MAX_PROBE: usize = 16;

    /// Index every entry.
    pub(super) fn rebuild(entries: &[PrefixBinding]) -> Self {
        if entries.is_empty() {
            return Self::default();
        }
        // Keep the load factor at or below one half.
        let size = (entries.len() * 2).next_power_of_two().max(Self::MIN_SLOTS);
        let mut index = Self {
            slots: vec![EMPTY; size],
            crowded: Vec::new(),
            len: entries.len(),
        };
        for (binding, entry) in entries.iter().enumerate() {
            let binding = BindingIndex::try_from(binding).expect("prefix count fits u32");
            if !index.place(entry.label().as_str(), binding) {
                index.crowded.push(binding);
            }
        }
        // Sorting once keeps a rebuild from shifting the list per label.
        index
            .crowded
            .sort_unstable_by_key(|&binding| Self::label(entries, binding));
        index
    }

    fn label(entries: &[PrefixBinding], binding: BindingIndex) -> &str {
        entries[binding as usize].label().as_str()
    }

    fn hash(label: &str) -> usize {
        let mut hasher = FxHasher::default();
        hasher.write(label.as_bytes());
        // Truncation keeps the low bits the mask selects.
        #[allow(clippy::cast_possible_truncation)]
        let hash = hasher.finish() as usize;
        hash
    }

    /// Slots probed for `label`, starting at its home slot. A table with
    /// fewer than [`Self::MAX_PROBE`] slots is half empty, so its probe ends
    /// before it comes round.
    fn probe(&self, label: &str) -> impl Iterator<Item = usize> {
        let mask = self.slots.len() - 1;
        let home = Self::hash(label) & mask;
        (0..Self::MAX_PROBE).map(move |step| (home + step) & mask)
    }

    /// The binding labelled `label`.
    pub(super) fn get(&self, entries: &[PrefixBinding], label: &str) -> Option<BindingIndex> {
        self.find(label, |binding| Self::label(entries, binding))
    }

    /// The binding labelled `label`, reading each label it is compared with
    /// from `label_of`.
    fn find<'a>(
        &self,
        label: &str,
        label_of: impl Fn(BindingIndex) -> &'a str,
    ) -> Option<BindingIndex> {
        if self.slots.is_empty() {
            return None;
        }
        for slot in self.probe(label) {
            let binding = self.slots[slot];
            if binding == EMPTY {
                return None;
            }
            if label_of(binding) == label {
                return Some(binding);
            }
        }
        self.find_crowded(label, label_of)
    }

    #[cold]
    fn find_crowded<'a>(
        &self,
        label: &str,
        label_of: impl Fn(BindingIndex) -> &'a str,
    ) -> Option<BindingIndex> {
        self.crowded
            .binary_search_by(|&binding| label_of(binding).cmp(label))
            .ok()
            .map(|at| self.crowded[at])
    }

    /// Index `binding`, the last of `entries`, whose label is not yet
    /// indexed.
    pub(super) fn insert(&mut self, entries: &[PrefixBinding], binding: BindingIndex) {
        if (self.len + 1) * 2 > self.slots.len() {
            *self = Self::rebuild(entries);
            return;
        }
        self.len += 1;
        let label = Self::label(entries, binding);
        if !self.place(label, binding) {
            let at = self
                .crowded
                .partition_point(|&other| Self::label(entries, other) < label);
            self.crowded.insert(at, binding);
        }
    }

    /// Put `binding` in the first free slot probed for `label`, if any.
    fn place(&mut self, label: &str, binding: BindingIndex) -> bool {
        let free = self.probe(label).find(|&slot| self.slots[slot] == EMPTY);
        if let Some(slot) = free {
            self.slots[slot] = binding;
        }
        free.is_some()
    }
}

#[cfg(test)]
mod tests;
