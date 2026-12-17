//! Label → binding lookup: an open-addressing table of binding indices
//! hashed with `FxHash`, probing the entries' own labels, so the map keeps
//! no second copy of any label.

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
    len: usize,
}

impl LabelIndex {
    /// The fewest slots a non-empty table has.
    const MIN_SLOTS: usize = 8;

    /// Index every entry.
    pub(super) fn rebuild(entries: &[PrefixBinding]) -> Self {
        let mut index = Self::default();
        for binding in 0..entries.len() {
            let binding = BindingIndex::try_from(binding).expect("prefix count fits u32");
            index.insert(entries, binding);
        }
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

    /// Slots probed for `label`, starting at its home slot.
    fn probe(&self, label: &str) -> impl Iterator<Item = usize> {
        let mask = self.slots.len() - 1;
        let home = Self::hash(label) & mask;
        (0..self.slots.len()).map(move |step| (home + step) & mask)
    }

    /// The binding labelled `label`.
    pub(super) fn get(&self, entries: &[PrefixBinding], label: &str) -> Option<BindingIndex> {
        if self.slots.is_empty() {
            return None;
        }
        for slot in self.probe(label) {
            let binding = self.slots[slot];
            if binding == EMPTY {
                return None;
            }
            if Self::label(entries, binding) == label {
                return Some(binding);
            }
        }
        None
    }

    /// Index `binding`, whose label is not yet indexed.
    pub(super) fn insert(&mut self, entries: &[PrefixBinding], binding: BindingIndex) {
        // Keep the load factor at or below one half.
        if (self.len + 1) * 2 > self.slots.len() {
            self.grow(entries);
        }
        let label = Self::label(entries, binding);
        let slot = self
            .probe(label)
            .find(|&slot| self.slots[slot] == EMPTY)
            .expect("a half-empty table has a free slot");
        self.slots[slot] = binding;
        self.len += 1;
    }

    fn grow(&mut self, entries: &[PrefixBinding]) {
        let size = (self.slots.len() * 2).max(Self::MIN_SLOTS);
        let old = core::mem::replace(&mut self.slots, vec![EMPTY; size]);
        self.len = 0;
        for binding in old.into_iter().filter(|&binding| binding != EMPTY) {
            self.insert(entries, binding);
        }
    }
}
