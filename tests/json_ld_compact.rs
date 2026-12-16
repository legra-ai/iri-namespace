//! JSON-LD 1.1 compact IRIs (§4.4 and IRI Compaction): gen-delim rule,
//! `@prefix` flag, `//` suffixes, and shortest-candidate selection.

use iri_namespace::{
    ExpansionError, JsonLdPrefixFlag, NameSyntax, PrefixBinding, PrefixMap, RedeclarationPolicy,
};

mod common;
use common::{iri, label, map};

const J: NameSyntax = NameSyntax::JsonLd;

#[test]
fn gen_delim_rule_and_prefix_flag() {
    let mut m = map(&[
        ("schema", "http://schema.org/"),
        ("ex", "http://example.org/term"),
    ]);
    assert_eq!(
        m.abbreviate(&iri("http://schema.org/name"), J).render(J),
        "schema:name"
    );
    let not_delim_iri = iri("http://example.org/termX");
    let not_delim = m.abbreviate(&not_delim_iri, J);
    assert!(
        !not_delim.is_prefixed(),
        "ex IRI does not end in a gen-delim"
    );
    m.declare_binding(
        PrefixBinding::new(label("t"), iri("http://example.org/term"))
            .with_json_ld_prefix(JsonLdPrefixFlag::Enabled),
    )
    .unwrap();
    assert_eq!(
        m.abbreviate(&iri("http://example.org/termX"), J).render(J),
        "t:X"
    );
    assert_eq!(
        m.expand("ex", "X", J),
        Err(ExpansionError::PrefixNotUsable {
            prefix: "ex".into(),
            syntax: J
        })
    );
    assert_eq!(
        m.expand("t", "X", J).unwrap().as_str(),
        "http://example.org/termX"
    );
}

#[test]
fn prefix_flag_false_disables() {
    let mut m = PrefixMap::new(RedeclarationPolicy::Reject);
    m.declare_binding(
        PrefixBinding::new(label("s"), iri("http://schema.org/"))
            .with_json_ld_prefix(JsonLdPrefixFlag::Disabled),
    )
    .unwrap();
    assert!(
        !m.abbreviate(&iri("http://schema.org/name"), J)
            .is_prefixed()
    );
    assert!(
        m.abbreviate(&iri("http://schema.org/name"), NameSyntax::Turtle)
            .is_prefixed()
    );
}

#[test]
fn shortest_compact_iri_wins_then_lexicographic() {
    let m = map(&[
        ("averyverylongprefix", "http://example.org/a/"),
        ("b", "http://example.org/"),
        ("z", "http://example.org/a/"),
        ("y", "http://example.org/a/"),
    ]);
    let a_iri = iri("http://example.org/a/b");
    let a = m.abbreviate(&a_iri, J);
    assert_eq!(a.render(J), "y:b", "shortest, then lexicographically least");
    let t_iri = iri("http://example.org/a/b");
    let t = m.abbreviate(&t_iri, NameSyntax::Turtle);
    assert_eq!(
        t.render(NameSyntax::Turtle),
        "averyverylongprefix:b",
        "longest namespace"
    );
}

#[test]
fn suffix_starting_with_double_slash_is_not_compacted() {
    let m = map(&[("ex", "http://example.org/")]);
    assert!(
        !m.abbreviate(&iri("http://example.org///x"), J)
            .is_prefixed()
    );
    assert_eq!(
        m.expand_prefixed_name("_:b0", J),
        Err(ExpansionError::BlankNode { label: "b0".into() })
    );
}
