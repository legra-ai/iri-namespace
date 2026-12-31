//! What a redeclaration costs, and that the index stays sorted.

use std::cell::Cell;

use iri_rfc3987::IriRef;

use super::{BindingIndex, NamespaceIndex};
use crate::prefix_label::PrefixLabel;
use crate::prefix_map::{Declaration, PrefixMap, RedeclarationPolicy};

thread_local! {
    /// How often a namespace was looked up to compare it.
    pub(super) static LOOKUPS: Cell<usize> = const { Cell::new(0) };
}

fn declare(map: &mut PrefixMap, label: usize, namespace: &str) -> Declaration {
    let label = PrefixLabel::try_new(format!("p{label}")).unwrap();
    let namespace = IriRef::parse_owned(namespace.to_owned()).unwrap();
    map.declare(label, namespace).unwrap()
}

#[test]
fn a_redeclaration_compares_as_often_as_a_search() {
    for (prefixes, most) in [(100, 20), (1_000, 26), (16_000, 34)] {
        let mut map = PrefixMap::new(RedeclarationPolicy::Replace);
        for label in 0..prefixes {
            declare(&mut map, label, &format!("urn:{label}:"));
        }
        for label in (0..prefixes).step_by(97) {
            LOOKUPS.set(0);
            let declared = declare(&mut map, label, &format!("urn:again:{label}:"));
            assert!(matches!(declared, Declaration::Replaced { .. }));
            let lookups = LOOKUPS.get();
            assert!(lookups <= most, "{lookups} of {prefixes} prefixes");
        }
    }
}

/// After every step, the index is the one that is built from scratch. A few
/// namespaces are shared by many labels, which stay in declaration order.
#[test]
fn redeclarations_keep_the_index_sorted() {
    let mut map = PrefixMap::new(RedeclarationPolicy::Replace);
    let mut random = 7_u64;
    for _ in 0..3_000 {
        random = random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let label = (random >> 33) as usize % 40;
        let namespace = "urn:abc:".get(..4 + (random >> 50) as usize % 5).unwrap();
        declare(&mut map, label, namespace);
        let rebuilt: Vec<BindingIndex> = NamespaceIndex::rebuild(&map.entries).sorted;
        assert_eq!(map.namespaces.sorted, rebuilt);
    }
}
