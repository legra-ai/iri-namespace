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

#[test]
fn rdf_xml_reading_gaps() {
    let mut m = map(&[
        ("", "http://default.example/"),
        ("xml", "http://www.w3.org/XML/1998/namespace"),
    ]);
    let x = NameSyntax::RdfXml;
    assert_eq!(
        m.expand("", "a", x).unwrap().as_str(),
        "http://default.example/a"
    );
    assert_eq!(
        m.expand("xml", "lang", x).unwrap().as_str(),
        "http://www.w3.org/XML/1998/namespacelang"
    );
    assert!(
        !m.abbreviate(&iri("http://default.example/a"), x)
            .is_prefixed(),
        "writing never uses the default"
    );
    assert!(m.undeclare("").is_some());
    assert!(m.expand("", "a", x).is_err());
    assert_eq!(m.len(), 1);
    assert_eq!(
        m.expand("xml", "base", x).unwrap().as_str(),
        "http://www.w3.org/XML/1998/namespacebase"
    );
}

#[test]
fn qname_split_never_cuts_percent_triplets() {
    let s = QNameSplit::of("http://example.org/%C3%A9name").unwrap();
    assert_eq!(s.namespace(), "http://example.org/%C3%A9");
    assert_eq!(s.local(), "name");
    assert_eq!(QNameSplit::of("http://example.org/%AB"), None);
}

#[test]
fn declarations_are_escaped() {
    use iri_namespace::PrefixSyntax;
    assert_eq!(
        PrefixSyntax::RdfXml.format_declaration("p", "http://x/?a=1&b"),
        "xmlns:p=\"http://x/?a=1&amp;b\""
    );
    assert_eq!(
        PrefixSyntax::RdfXml.format_declaration("", "http://x/"),
        "xmlns=\"http://x/\""
    );
    assert_eq!(
        PrefixSyntax::JsonLd.format_declaration("p", "http://x/\"q"),
        "\"p\": \"http://x/\\\"q\""
    );
}
