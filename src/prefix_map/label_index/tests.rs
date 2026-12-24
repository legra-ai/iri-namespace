//! The label index counts what a lookup costs in labels compared, so that
//! the bound holds on every machine.

use core::cell::Cell;

use iri_rfc3987::Iri;

use super::LabelIndex;
use crate::prefix_label::PrefixLabel;
use crate::prefix_map::binding::PrefixBinding;
use crate::prefix_map::{PrefixMap, RedeclarationPolicy};

const LABELS: usize = 4096;

/// The slots of a table of [`LABELS`] labels.
const SLOTS: usize = 2 * LABELS;

fn binding(label: String) -> PrefixBinding {
    let namespace = Iri::parse_owned(format!("http://example.org/{label}#")).expect("namespace");
    PrefixBinding::new(PrefixLabel::try_new(label).expect("label"), namespace)
}

fn ordinary() -> impl Iterator<Item = String> {
    (0..).map(|number| format!("p{number}"))
}

/// Labels whose home slots all lie in the first sixteenth of the table, so
/// that an unbounded probe walks one run of nearly all of them.
fn colliding() -> impl Iterator<Item = String> {
    ordinary().filter(|label| LabelIndex::hash(label) % SLOTS < SLOTS / 16)
}

/// How many labels finding `label` compares, and whether it is found.
fn comparisons(index: &LabelIndex, entries: &[PrefixBinding], label: &str) -> (usize, bool) {
    let count = Cell::new(0);
    let found = index.find(label, |binding| {
        count.set(count.get() + 1);
        LabelIndex::label(entries, binding)
    });
    let found = found.map(|binding| LabelIndex::label(entries, binding));
    assert!(found.is_none_or(|found| found == label));
    (count.get(), found.is_some())
}

/// The index built one declaration at a time.
fn declared(entries: &[PrefixBinding]) -> LabelIndex {
    let mut index = LabelIndex::default();
    for count in 1..=entries.len() {
        let last = u32::try_from(count - 1).expect("few labels");
        index.insert(&entries[..count], last);
    }
    index
}

#[test]
fn colliding_labels_cost_a_bounded_number_of_comparisons() {
    let mut labels = colliding();
    let entries: Vec<_> = labels.by_ref().take(LABELS).map(binding).collect();
    let most = LabelIndex::MAX_PROBE + LABELS.ilog2() as usize + 1;
    for index in [declared(&entries), LabelIndex::rebuild(&entries)] {
        assert_eq!(index.slots.len(), SLOTS);
        assert!(index.crowded.len() > LABELS / 2, "the labels collide");
        for entry in &entries {
            let (count, found) = comparisons(&index, &entries, entry.label().as_str());
            assert!(found && count <= most, "{count} comparisons, {found}");
        }
    }
    let index = declared(&entries);
    for label in labels.take(LABELS) {
        let (count, found) = comparisons(&index, &entries, &label);
        assert!(!found && count <= most, "{count} comparisons, {found}");
    }
}

#[test]
fn ordinary_labels_need_no_sorted_list() {
    let entries: Vec<_> = ordinary().take(LABELS).map(binding).collect();
    for count in [1, 4, 5, 32, 1000, LABELS] {
        let index = declared(&entries[..count]);
        assert_eq!(index.crowded.capacity(), 0, "{count} labels");
        assert!(index.slots.len() <= (4 * count).max(LabelIndex::MIN_SLOTS));
    }
}

#[test]
fn a_map_of_colliding_labels_keeps_its_order_and_bindings() {
    let labels: Vec<_> = colliding().take(1000).collect();
    let mut map = PrefixMap::new(RedeclarationPolicy::Reject);
    for label in &labels {
        map.declare_binding(binding(label.clone())).expect("new");
    }
    let removed = &labels[500];
    assert!(map.undeclare(removed).is_some());
    assert!(map.get(removed).is_none());
    let kept: Vec<_> = labels.iter().filter(|label| *label != removed).collect();
    assert!(
        map.iter()
            .map(|entry| entry.label().as_str())
            .eq(kept.iter().copied())
    );
    for label in kept {
        let namespace = map.get(label).expect("declared").namespace().as_str();
        assert_eq!(namespace, format!("http://example.org/{label}#"));
    }
}
