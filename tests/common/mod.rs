//! Shared fixtures for the prefix-map tests.
#![allow(dead_code)]

use iri_namespace::{PrefixLabel, PrefixMap, RedeclarationPolicy};
use iri_rfc3987::Iri;

pub fn iri(text: &str) -> Iri<String> {
    Iri::parse_owned(text.to_owned()).expect("valid IRI")
}

pub fn label(text: &str) -> PrefixLabel<String> {
    PrefixLabel::try_new(text.to_owned()).expect("valid label")
}

pub fn map(bindings: &[(&str, &str)]) -> PrefixMap {
    let mut map = PrefixMap::new(RedeclarationPolicy::Reject);
    for (l, ns) in bindings {
        map.declare(label(l), iri(ns)).expect("unique prefix");
    }
    map
}
