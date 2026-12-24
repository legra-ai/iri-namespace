//! Splitting at the last separator, and the policy that abbreviates there.

use iri_namespace::{
    Abbreviation, AbbreviationPolicy, FullIriReason, IriSplit, NameSyntax, PrefixLabel, QNameSplit,
};

mod common;
use common::{iri, map};

const SPLIT: AbbreviationPolicy = AbbreviationPolicy::SplitAtSeparator;

#[test]
fn an_iri_is_split_after_its_last_hash_or_else_its_last_slash() {
    for (text, namespace, local) in [
        ("http://e.org/a/b#C", "http://e.org/a/b#", "C"),
        ("http://e.org/a/b", "http://e.org/a/", "b"),
        ("http://e.org/a", "http://e.org/", "a"),
        ("http://e.org/a/1st", "http://e.org/a/", "1st"),
        ("http://e.org/a:b", "http://e.org/", "a:b"),
        ("http://e.org/a.b-c", "http://e.org/", "a.b-c"),
        ("http://e.org/漢字", "http://e.org/", "漢字"),
        ("urn:example:x#C", "urn:example:x#", "C"),
        ("urn:example:x/C", "urn:example:x/", "C"),
        ("file:///home/onto", "file:///home/", "onto"),
    ] {
        let split = IriSplit::of_str(text).unwrap();
        assert_eq!((split.namespace(), split.local()), (namespace, local));
    }
}

#[test]
fn other_iris_are_written_in_full_for_a_stated_reason() {
    use FullIriReason::{EmptyLocalName, LocalNameNeedsEscape, NoSeparator};
    for (text, reason) in [
        ("urn:uuid:f81d4fae-7dec-11d0-a765-00a0c91e6bf6", NoSeparator),
        ("mailto:someone@e.org", NoSeparator),
        ("http://e.org", NoSeparator),
        ("http://e.org?q", NoSeparator),
        ("http://e.org/", EmptyLocalName),
        ("http://e.org/a#", EmptyLocalName),
        ("http://e.org/a#b/c", LocalNameNeedsEscape),
        ("http://e.org/a#b%20c", LocalNameNeedsEscape),
        ("http://e.org/a(b)", LocalNameNeedsEscape),
        ("http://e.org/a?b=c", LocalNameNeedsEscape),
        ("http://e.org/a.", LocalNameNeedsEscape),
        ("http://e.org/-a", LocalNameNeedsEscape),
        // Turtle cannot write this one in a local name at all.
        ("http://e.org/\u{2665}", LocalNameNeedsEscape),
    ] {
        assert_eq!(IriSplit::of_str(text), Err(reason), "{text}");
        let term = iri(text);
        let found = map(&[("e", "http://e.org/")])
            .abbreviate_with(&term, NameSyntax::Turtle, SPLIT)
            .render(NameSyntax::Turtle);
        assert_eq!(found, format!("<{text}>"));
    }
}

#[test]
fn the_policy_ignores_namespaces_that_end_elsewhere() {
    let prefixes = map(&[("e", "http://e.org/"), ("a", "http://e.org/a/x")]);
    let term = iri("http://e.org/a/xy");
    let render = |policy| {
        prefixes
            .abbreviate_with(&term, NameSyntax::Turtle, policy)
            .render(NameSyntax::Turtle)
    };
    assert_eq!(render(AbbreviationPolicy::default()), "a:y");
    assert_eq!(render(SPLIT), "<http://e.org/a/xy>");
    assert!(matches!(
        prefixes.abbreviate_with(&term, NameSyntax::Turtle, SPLIT),
        Abbreviation::Full {
            reason: FullIriReason::NoMatchingNamespace,
            ..
        }
    ));
}

#[test]
fn the_policy_writes_no_relative_reference_and_keeps_to_the_syntax() {
    let mut prefixes = map(&[("e", "http://e.org/")]);
    prefixes.set_base(Some(iri("http://e.org/doc")));
    let reason = |text: &str, syntax| match prefixes.abbreviate_with(&iri(text), syntax, SPLIT) {
        Abbreviation::Full { reason, .. } => Some(reason),
        Abbreviation::Prefixed { .. } => None,
        Abbreviation::Relative(reference) => panic!("relative {reference}"),
    };
    let term = "http://e.org/1a";
    assert_eq!(reason(term, NameSyntax::Turtle), None);
    assert_eq!(
        reason(term, NameSyntax::RdfXml),
        Some(FullIriReason::LocalNameNotRepresentable)
    );
    assert_eq!(
        reason(term, NameSyntax::NTriples),
        Some(FullIriReason::NoPrefixedNames)
    );
    assert_eq!(
        reason("http://e.org/doc#x", NameSyntax::Turtle),
        Some(FullIriReason::NoMatchingNamespace)
    );
}

/// The RDF/XML split keeps its own rule; see `IriSplit`.
#[test]
fn the_qname_split_differs_where_it_must() {
    let parts = |text| QNameSplit::of(text).map(|split| (split.namespace(), split.local()));
    assert_eq!(parts("http://e.org/1st"), Some(("http://e.org/1", "st")));
    assert_eq!(parts("http://e.org/a:b"), Some(("http://e.org/a:", "b")));
    assert_eq!(parts("urn:uuid:x"), Some(("urn:uuid:", "x")));
}

#[test]
fn a_prefix_block_is_ordered_by_length_and_then_code_point() {
    let prefixes = map(&[
        ("rdfs", "http://1/"),
        ("owl", "http://2/"),
        ("é", "http://3/"),
        ("Rdf", "http://4/"),
        ("", "http://5/"),
        ("z", "http://6/"),
        ("acme", "http://7/"),
    ]);
    let labels: Vec<&str> = prefixes
        .in_block_order()
        .into_iter()
        .map(|binding| binding.label().as_str())
        .collect();
    assert_eq!(labels, ["", "z", "é", "Rdf", "owl", "acme", "rdfs"]);
    let label = |text| PrefixLabel::try_new(text).unwrap();
    assert!(label("é").block_order(&label("ab")).is_lt());
}
