//! rdf-toolkit 2.0's names in RDF/XML. The expected names were observed with
//! its released jar.

use iri_namespace::{PrefixLabel, RdfToolkitNameError, RdfToolkitPrefixes};
use iri_rfc3987::IriRef;

fn table(bindings: &[(&str, &str)]) -> RdfToolkitPrefixes {
    bindings
        .iter()
        .map(|(label, namespace)| {
            (
                PrefixLabel::try_new((*label).to_owned()).unwrap(),
                IriRef::parse_owned((*namespace).to_owned()).unwrap(),
            )
        })
        .collect()
}

fn attribute(table: &RdfToolkitPrefixes, iri: &str) -> Option<String> {
    table
        .attribute(iri)
        .unwrap()
        .map(|name| format!("&{};{}", name.prefix(), name.local()))
}

#[test]
fn the_longest_namespace_counts_even_when_it_leaves_no_local_part() {
    let table = table(&[("a", "http://e.x/"), ("b", "http://e.x/long/")]);
    assert_eq!(
        attribute(&table, "http://e.x/long/n").as_deref(),
        Some("&b;n")
    );
    assert_eq!(attribute(&table, "http://e.x/long/ab/c"), None);
    // The namespace itself falls back to the shorter one.
    assert_eq!(attribute(&table, "http://e.x/n").as_deref(), Some("&a;n"));
    assert_eq!(attribute(&table, "http://e.x/"), None);
}

#[test]
fn of_two_prefixes_of_a_namespace_the_last_counts() {
    let table = table(&[
        ("b", "http://e.x/o#"),
        ("", "http://e.x/o#"),
        ("a", "http://e.x/o#"),
    ]);
    assert_eq!(attribute(&table, "http://e.x/o#A").as_deref(), Some("&b;A"));
    assert_eq!(table.element("http://e.x/o#p").unwrap().prefix(), "b");
}

#[test]
fn the_second_character_of_a_local_part_is_not_checked() {
    let table = table(&[("p", "http://e.x/p/")]);
    assert_eq!(
        attribute(&table, "http://e.x/p/a/b").as_deref(),
        Some("&p;a/b")
    );
    assert_eq!(attribute(&table, "http://e.x/p/ab/b"), None);
    assert_eq!(
        attribute(&table, "http://e.x/p/123").as_deref(),
        Some("&p;123")
    );
    assert_eq!(attribute(&table, "http://e.x/p/\u{10400}"), None);
}

#[test]
fn a_subject_whose_name_would_change_is_refused() {
    let table = table(&[("foo", "http://e.x/foo-"), ("p", "http://e.x/p/")]);
    assert_eq!(
        attribute(&table, "http://e.x/foo-bar").as_deref(),
        Some("&foo;bar")
    );
    for (iri, written) in [
        ("http://e.x/foo-bar", "http://e.x/foo-foo-bar"),
        ("http://e.x/p/a/b", "http://e.x/p/b"),
    ] {
        assert_eq!(
            table.subject(iri).unwrap_err(),
            RdfToolkitNameError::ChangesIri {
                written: written.to_owned()
            }
        );
    }
    assert_eq!(
        table.subject("http://e.x/p/b").unwrap().unwrap().local(),
        "b"
    );
}

#[test]
fn an_iri_that_looks_like_a_prefixed_name_is_refused() {
    let table = table(&[("urn", "http://e.x/")]);
    assert!(matches!(
        table.attribute("urn:x"),
        Err(RdfToolkitNameError::ChangesIri { written }) if written == "http://e.x/x"
    ));
}

#[test]
fn element_names_are_legal_xml_names() {
    let prefixes = table(&[("p", "http://e.x/p/"), ("", "http://e.x/d#")]);
    assert_eq!(prefixes.element("http://e.x/p/q").unwrap().local(), "q");
    assert_eq!(
        prefixes.element("http://o.x/q"),
        Err(RdfToolkitNameError::NoPrefix)
    );
    assert_eq!(
        prefixes.element("http://e.x/d#q"),
        Err(RdfToolkitNameError::DefaultNamespace)
    );
    for illegal in ["http://e.x/p/1", "http://e.x/p/a:b"] {
        assert!(matches!(
            prefixes.element(illegal),
            Err(RdfToolkitNameError::ElementName(_))
        ));
    }
    assert_eq!(attribute(&prefixes, "http://e.x/d#q"), None);
}

#[test]
fn a_property_without_prefix_gets_its_namespace_from_the_last_separator() {
    let of = RdfToolkitPrefixes::property_namespace;
    assert_eq!(of("http://e.x/a#b"), Some("http://e.x/a#"));
    assert_eq!(of("http://e.x/a#b/c"), Some("http://e.x/a#b/"));
    assert_eq!(of("urn:a:b"), None);
}
