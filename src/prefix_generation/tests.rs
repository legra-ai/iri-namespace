//! The frozen rules: every documented example, and near-duplicates.

use iri_rfc3987::Iri;

use super::candidate::{Candidate, Candidates};
use super::{NamespaceDifference, NamespaceDifferences, PrefixRules};

fn label(namespace: &str) -> String {
    PrefixRules::label(&Iri::parse(namespace).expect("valid IRI"))
        .as_str()
        .to_owned()
}

fn steps(namespace: &str) -> Vec<String> {
    (0..99)
        .map(|step| Candidates::of(namespace).readable(step))
        .take_while(|candidate| *candidate != Candidate::Exhausted)
        .map(|candidate| match candidate {
            Candidate::Label(label) => label,
            _ => "-".to_owned(),
        })
        .collect()
}

#[test]
fn a_label_is_the_last_word_that_carries_meaning() {
    for (namespace, expected) in [
        ("https://example.com/vocab/shipping/", "shipping"),
        (
            "https://spec.edmcouncil.org/fibo/ontology/FND/Utilities/Analytics/",
            "analytics",
        ),
        ("https://data.acme.org/ns/", "acme"),
        ("http://example.org/2024/v2/parties#", "parties"),
        (
            "http://example.org/parties/1.0/20240101/2024Q1/V3#",
            "parties",
        ),
        ("http://example.org/parties/2024-01-01/v1_2-3/", "parties"),
        ("http://www.w3.org/2004/02/skos/core#", "skos"),
        ("http://purl.org/dc/terms/", "dc"),
        (
            "http://www.w3.org/1999/02/22-rdf-syntax-ns#",
            "rdf-syntax-ns",
        ),
        // `xml…` is reserved.
        ("http://www.w3.org/2001/XMLSchema#", "w3-xml-schema"),
        ("http://example.org/a%20b(c)~d/", "abcd"),
        ("http://example.org/Größe/", "größe"),
        ("http://example.org/_x./", "x"),
        ("http://example.org/v2x/", "v2x"),
        ("http://example.org/2024q5/", "q5"),
        ("urn:example:datatype:", "datatype"),
        ("urn:example:ns:", "example"),
        ("file:///home/me/onto#", "onto"),
        ("http://localhost:8080/", "localhost"),
    ] {
        assert_eq!(label(namespace), expected, "{namespace}");
    }
}

#[test]
fn a_name_in_mixed_case_is_divided_into_its_words() {
    for (segment, expected) in [
        (
            "MetadataFBCDebtAndEquities",
            "metadata-fbc-debt-and-equities",
        ),
        ("LoansGeneral", "loans-general"),
        ("ISO20022Codes", "iso20022-codes"),
        ("OpenAPIs", "open-apis"),
        ("APIsAndURLs", "apis-and-urls"),
        ("rdfSchema", "rdf-schema"),
        ("FBC", "fbc"),
        ("already-Hyphenated", "already-hyphenated"),
        ("GrößeÄndern", "größe-ändern"),
        ("Two%20Words", "two-words"),
    ] {
        let namespace = format!("http://example.org/{segment}/");
        assert_eq!(label(&namespace), expected, "{segment}");
    }
    // Letter case in a host name means nothing.
    assert_eq!(label("http://DataAcme.org/"), "dataacme");
}

#[test]
fn a_namespace_without_words_is_called_ns_and_a_digest() {
    // The digits also freeze the hash.
    assert_eq!(label("http://127.0.0.1/2024/"), "ns-4d0384cb");
}

#[test]
fn the_main_label_of_a_host_stands_before_its_top_level_domain() {
    for (namespace, expected) in [
        ("http://acme.org/", "acme"),
        ("http://www.data.acme.org./", "acme"),
        ("http://user@ACME.org:81/", "acme"),
        ("http://www.acme.co.uk/", "acme"),
        ("http://www.acme.com.au/", "acme"),
        ("http://co.uk/", "co"),
        // Not a country, and not a registry.
        ("http://www.org.example/", "org"),
        ("http://www.acme.de/", "acme"),
        ("http://acme.github.io/", "github"),
    ] {
        assert_eq!(label(namespace), expected, "{namespace}");
    }
}

#[test]
fn the_steps_go_left_then_to_the_host_then_to_everything() {
    assert_eq!(
        steps("https://data.acme.org:81/x/vocab/v2/shipping/"),
        [
            "shipping",
            "x-shipping",
            "acme-x-shipping",
            "acme-x-vocab-v2-shipping",
            "data-acme-org-81-x-vocab-v2-shipping",
        ]
    );
    assert_eq!(steps("http://10.0.0.1/a/"), ["a", "a", "a", "a"]);
    let deep = steps("http://acme.org/a/b/c/d/e/f/g/h/i/j/");
    assert_eq!(deep.len(), PrefixRules::MAX_SEGMENTS + 3);
    assert_eq!(deep[7], "c-d-e-f-g-h-i-j");
    assert_eq!(deep[8], "acme-c-d-e-f-g-h-i-j");
    assert_eq!(deep[9], "acme-a-b-c-d-e-f-g-h-i-j");
}

#[test]
fn the_word_lists_are_frozen() {
    assert_eq!(
        PrefixRules::GENERIC_SEGMENTS,
        ["ontology", "ns", "vocab", "schema", "core", "terms", "def"]
    );
    assert_eq!(
        PrefixRules::COUNTRY_REGISTRY_LABELS,
        [
            "ac", "co", "com", "edu", "go", "gob", "gov", "mil", "net", "or", "org"
        ]
    );
    assert_eq!(PrefixRules::MAX_SEGMENTS, 8);
}

fn differences(a: &str, b: &str) -> Option<Vec<NamespaceDifference>> {
    let (a, b) = (Iri::parse(a).unwrap(), Iri::parse(b).unwrap());
    let found = NamespaceDifferences::between(&a, &b);
    assert_eq!(found, NamespaceDifferences::between(&b, &a), "symmetric");
    found.map(|found| found.iter().collect())
}

#[test]
fn every_kind_of_near_duplicate_is_found() {
    use NamespaceDifference::{HostCase, MissingSeparator, Scheme, SeparatorKind, Www};
    let known = "http://example.org/ns/skos#";
    for (other, expected) in [
        ("https://example.org/ns/skos#", vec![Scheme]),
        ("http://example.org/ns/skos/", vec![SeparatorKind]),
        ("http://example.org/ns/skos", vec![MissingSeparator]),
        ("http://example.org/ns/skos/#", vec![MissingSeparator]),
        ("http://www.example.org/ns/skos#", vec![Www]),
        ("http://Example.ORG/ns/skos#", vec![HostCase]),
        (
            "https://WWW.Example.org/ns/skos/",
            vec![Scheme, SeparatorKind, Www, HostCase],
        ),
    ] {
        assert_eq!(differences(known, other), Some(expected), "{other}");
    }
    assert_eq!(
        differences("http://example.org", "http://example.org/"),
        Some(vec![MissingSeparator])
    );
}

#[test]
fn other_differences_are_not_near_duplicates() {
    for (a, b) in [
        ("http://example.org/a#", "http://example.org/a#"),
        ("http://example.org/a#", "http://example.org/A#"),
        ("http://example.org/a#", "http://example.org/b#"),
        ("http://example.org/a#", "http://example.com/a#"),
        ("http://example.org/a#", "http://example.org:80/a#"),
        ("http://example.org/a#", "http://me@example.org/a#"),
        ("http://example.org/a#", "ftp://example.org/a#"),
        ("http://example.org/a/", "http://example.org/a//"),
        ("http://example.org/a#", "http://example.org/a?#"),
        ("http://example.org/a#", "http://data.example.org/a#"),
        ("http://example.org/a#", "http://wwwexample.org/a#"),
        ("http://www.org/a#", "http://org/a#"),
        ("http://example.org/a1/", "http://example.org/a2/"),
        ("urn:example:a#", "urn:Example:a#"),
        ("http:a/", "https:a/"),
    ] {
        assert_eq!(differences(a, b), None, "{a} {b}");
    }
}
