//! RDF/XML `QName`s: `NCName` prefix and local part; split points for
//! predicates.

use iri_namespace::{FullIriReason, LocalGrammar, NameSyntax, QNameSplit};

mod common;
use common::{iri, label, map};

#[test]
fn ncname_local_parts() {
    let g = LocalGrammar::NcName;
    for ok in ["a", "_a", "a.b", "a-b", "a1", "é\u{300}"] {
        assert_eq!(g.validate(ok), Ok(()), "{ok:?}");
    }
    for bad in ["", "1a", "-a", ".a", "a:b", "a/b", "a b", "a%20"] {
        assert!(g.validate(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn reserved_and_empty_prefixes_are_not_written() {
    assert!(!NameSyntax::RdfXml.accepts_prefix(&label("")));
    assert!(!NameSyntax::RdfXml.accepts_prefix(&label("xmlFoo")));
    assert!(!NameSyntax::RdfXml.accepts_prefix(&label("XML")));
    assert!(NameSyntax::RdfXml.accepts_prefix(&label("_a")));
    assert!(
        !NameSyntax::Turtle.accepts_prefix(&label("_a")),
        "PN_PREFIX cannot start with _"
    );
}

#[test]
fn qname_abbreviation_and_unsplittable_predicates() {
    let m = map(&[("ex", "http://example.org/")]);
    let a_iri = iri("http://example.org/name");
    let a = m.abbreviate(&a_iri, NameSyntax::RdfXml);
    assert_eq!(a.render(NameSyntax::RdfXml), "ex:name");
    let b_iri = iri("http://example.org/123");
    let b = m.abbreviate(&b_iri, NameSyntax::RdfXml);
    assert!(matches!(
        b,
        iri_namespace::Abbreviation::Full {
            reason: FullIriReason::LocalNameNotRepresentable,
            ..
        }
    ));
}

#[test]
fn qname_split() {
    let s = QNameSplit::of("http://example.org/ns#hasPart").unwrap();
    assert_eq!(
        (s.namespace(), s.local()),
        ("http://example.org/ns#", "hasPart")
    );
    let s = QNameSplit::of("http://example.org/a1b").unwrap();
    assert_eq!((s.namespace(), s.local()), ("http://example.org/", "a1b"));
    let s = QNameSplit::of("http://example.org/v1.2-x").unwrap();
    assert_eq!(s.local(), "v1.2-x");
    let s = QNameSplit::of("http://example.org/123abc").unwrap();
    assert_eq!(s.local(), "abc");
    assert_eq!(QNameSplit::of("http://example.org/123"), None);
    assert_eq!(QNameSplit::of("http://example.org/"), None);
    assert_eq!(QNameSplit::of("abc"), None, "namespace must be non-empty");
}
