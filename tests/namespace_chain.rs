//! Longest-namespace selection over nested namespaces, whatever the
//! declaration order: the index must agree with a brute-force scan.

use iri_namespace::{Abbreviation, NameSyntax, PrefixMap};

mod common;
use common::{iri, label, map};

/// Nested namespaces: each is a proper prefix of some later one.
const NAMESPACES: [&str; 8] = [
    "http://a.example/",
    "http://a.example/x",
    "http://a.example/x/",
    "http://a.example/x/y#",
    "http://a.example/xz/",
    "http://a.example/x/yy/",
    "http://b.example/",
    "http://a.example/w/",
];

const IRIS: [&str; 10] = [
    "http://a.example/x/y#T",
    "http://a.example/x/yy/T",
    "http://a.example/x/yz",
    "http://a.example/xz/T",
    "http://a.example/xy",
    "http://a.example/x",
    "http://a.example/v",
    "http://b.example/T",
    "http://c.example/T",
    "http://a.example/w/T",
];

fn brute_force(order: &[usize], target: &str) -> Option<String> {
    order
        .iter()
        .map(|&at| NAMESPACES[at])
        .filter(|namespace| target.starts_with(namespace))
        .max_by_key(|namespace| namespace.len())
        .map(|namespace| {
            format!(
                "p{}",
                NAMESPACES.iter().position(|n| n == &namespace).unwrap()
            )
        })
}

fn chosen(prefixes: &PrefixMap, target: &str) -> Option<String> {
    match prefixes.abbreviate(&iri(target), NameSyntax::Turtle) {
        Abbreviation::Prefixed { prefix, .. } => Some(prefix.as_str().to_owned()),
        _ => None,
    }
}

/// Every rotation and its reverse of the declaration order.
fn orders() -> impl Iterator<Item = Vec<usize>> {
    (0..NAMESPACES.len()).flat_map(|shift| {
        let forward: Vec<usize> = (0..NAMESPACES.len())
            .map(|at| (at + shift) % NAMESPACES.len())
            .collect();
        let backward = forward.iter().rev().copied().collect();
        [forward, backward]
    })
}

#[test]
fn nested_namespaces_resolve_in_any_declaration_order() {
    for order in orders() {
        let mut prefixes = map(&[]);
        for &at in &order {
            prefixes
                .declare(label(&format!("p{at}")), iri(NAMESPACES[at]))
                .unwrap();
        }
        for target in IRIS {
            assert_eq!(
                chosen(&prefixes, target),
                brute_force(&order, target),
                "{target} under order {order:?}"
            );
        }
    }
}

#[test]
fn undeclaring_a_middle_namespace_falls_back_to_its_parent() {
    let mut prefixes = map(&[]);
    for (at, namespace) in NAMESPACES.iter().enumerate() {
        prefixes
            .declare(label(&format!("p{at}")), iri(namespace))
            .unwrap();
    }
    prefixes.undeclare("p2").unwrap();
    assert_eq!(
        chosen(&prefixes, "http://a.example/x/z").as_deref(),
        Some("p1")
    );
    prefixes.undeclare("p1").unwrap();
    assert_eq!(
        chosen(&prefixes, "http://a.example/x/z").as_deref(),
        Some("p0")
    );
}
