//! `PrefixMap`: declaration policy, expansion, abbreviation, base IRIs.

use iri_namespace::{
    Abbreviation, Declaration, ExpansionError, FullIriReason, NameSyntax, PrefixMap,
    PrefixMapError, RedeclarationPolicy,
};

mod common;
use common::{iri, label, map};

const T: NameSyntax = NameSyntax::Turtle;

#[test]
fn duplicates_are_rejected_or_reported() {
    let mut strict = map(&[("ex", "http://example.org/")]);
    assert_eq!(
        strict.declare(label("ex"), iri("http://example.org/")),
        Ok(Declaration::Unchanged)
    );
    assert_eq!(
        strict.declare(label("ex"), iri("http://other.org/")),
        Err(PrefixMapError::DuplicatePrefix {
            label: "ex".into(),
            existing: "http://example.org/".into(),
            attempted: "http://other.org/".into(),
        })
    );
    let mut turtle = PrefixMap::new(RedeclarationPolicy::Replace);
    turtle
        .declare(label("ex"), iri("http://example.org/"))
        .unwrap();
    assert_eq!(
        turtle.declare(label("ex"), iri("http://other.org/")),
        Ok(Declaration::Replaced {
            previous: iri("http://example.org/").into()
        })
    );
    assert!(
        !turtle
            .abbreviate(&iri("http://example.org/a"), T)
            .is_prefixed()
    );
    assert_eq!(
        turtle.abbreviate(&iri("http://other.org/a"), T).render(T),
        "ex:a"
    );
    assert_eq!(turtle.len(), 1);
}

#[test]
fn declaration_order_is_kept() {
    let m = map(&[("b", "http://b/"), ("a", "http://a/"), ("c", "http://c/")]);
    let labels: Vec<&str> = m.iter().map(|b| b.label().as_str()).collect();
    assert_eq!(labels, ["b", "a", "c"]);
}

#[test]
fn longest_namespace_with_valid_local_wins() {
    let m = map(&[
        ("ex", "http://example.org/"),
        ("exa", "http://example.org/a/"),
    ]);
    assert_eq!(
        m.abbreviate(&iri("http://example.org/a/b"), T).render(T),
        "exa:b"
    );
    assert_eq!(
        m.abbreviate_str("http://example.org/a/b c", T).render(T),
        "<http://example.org/a/b c>"
    );
    let m = map(&[
        ("ex", "http://example.org/"),
        ("x", "http://example.org/a/"),
    ]);
    let fallback_iri = iri("http://example.org/a/");
    let fallback = m.abbreviate(&fallback_iri, NameSyntax::OwlFunctional);
    assert_eq!(
        fallback.render(NameSyntax::OwlFunctional),
        "<http://example.org/a/>"
    );
    let shorter_iri = iri("http://example.org/a/");
    let shorter = m.abbreviate(&shorter_iri, T);
    assert_eq!(
        shorter.render(T),
        "x:",
        "empty local name is valid in Turtle"
    );
}

#[test]
fn full_iri_reasons() {
    let m = map(&[("ex", "http://example.org/")]);
    let reason = |a: Abbreviation<'_>| match a {
        Abbreviation::Full { reason, .. } => Some(reason),
        _ => None,
    };
    assert_eq!(
        reason(m.abbreviate(&iri("http://x/"), T)),
        Some(FullIriReason::NoMatchingNamespace)
    );
    assert_eq!(
        reason(m.abbreviate_str("http://example.org/a{b}", T)),
        Some(FullIriReason::LocalNameNotRepresentable)
    );
    assert_eq!(
        reason(m.abbreviate(&iri("http://example.org/a"), NameSyntax::NTriples)),
        Some(FullIriReason::NoPrefixedNames)
    );
}

#[test]
fn expansion_unescapes_and_validates() {
    let m = map(&[("ex", "http://example.org/"), ("", "http://default.org/#")]);
    assert_eq!(
        m.expand_prefixed_name("ex:a\\/b", T).unwrap().as_str(),
        "http://example.org/a/b"
    );
    assert_eq!(
        m.expand_prefixed_name(":x", T).unwrap().as_str(),
        "http://default.org/#x"
    );
    assert_eq!(
        m.expand_prefixed_name("ex:", T).unwrap().as_str(),
        "http://example.org/"
    );
    assert_eq!(
        m.expand_prefixed_name("nope:a", T),
        Err(ExpansionError::UnknownPrefix {
            prefix: "nope".into()
        })
    );
    assert!(matches!(
        m.expand_prefixed_name("ex:a.", T),
        Err(ExpansionError::InvalidLocalName(_))
    ));
    assert_eq!(
        m.expand_prefixed_name("exa", T),
        Err(ExpansionError::MissingColon)
    );
    assert!(matches!(
        m.expand("ex", "a", NameSyntax::NQuads),
        Err(ExpansionError::NoPrefixedNames { .. })
    ));
}

#[test]
fn base_relative_iris() {
    let mut m = map(&[("ex", "http://example.org/vocab#")]);
    m.set_base(Some(iri("http://example.org/data/doc.ttl#top")));
    let rel = |s: &str, syntax| m.abbreviate(&iri(s), syntax).render(syntax);
    assert_eq!(rel("http://example.org/data/doc.ttl#me", T), "<#me>");
    assert_eq!(rel("http://example.org/data/item/1", T), "<item/1>");
    assert_eq!(rel("http://example.org/vocab#Person", T), "ex:Person");
    assert_eq!(
        rel("http://example.org/other", T),
        "<http://example.org/other>"
    );
    assert_eq!(
        rel("http://example.org/data/a:b", T),
        "<http://example.org/data/a:b>"
    );
    assert_eq!(
        rel("http://example.org/data/item/1", NameSyntax::OwlFunctional),
        "<http://example.org/data/item/1>"
    );
    assert_eq!(
        rel("http://example.org/data/item/1", NameSyntax::JsonLd),
        "item/1"
    );
    assert_eq!(
        m.resolve("item/1").unwrap().as_str(),
        "http://example.org/data/item/1"
    );
    assert_eq!(
        m.resolve("#x").unwrap().as_str(),
        "http://example.org/data/doc.ttl#x"
    );
}
