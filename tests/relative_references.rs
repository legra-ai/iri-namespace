//! Every short form of an IRI resolves to that IRI.

use iri_namespace::BaseIri;
use iri_rfc3987::{Iri, IriRef};

/// `text` in the shortest form for `base`, and what that resolves to.
fn round_trip<'a>(base: &BaseIri, text: &'a str) -> Option<(&'a str, String)> {
    let reference = base.relativize(text)?;
    let resolved = IriRef::parse(reference)
        .unwrap()
        .resolve_against(base.document())
        .unwrap_or_else(|error| panic!("{reference} against {}: {error}", base.iri().as_str()));
    Some((reference, resolved.into_string()))
}

/// IRIs with every path of up to three of these segments.
fn iris() -> Vec<String> {
    const SEGMENTS: [&str; 10] = [
        "", ".", "..", "%2E", ".%2e", "%2E.", "a", "b:c", "...", "%2Ed",
    ];
    let mut paths = vec![String::new()];
    let mut last = paths.clone();
    for _ in 0..3 {
        last = last
            .iter()
            .flat_map(|path| SEGMENTS.map(|segment| format!("{path}/{segment}")))
            .collect();
        paths.extend(last.iter().cloned());
    }
    let mut iris = Vec::new();
    for path in &paths {
        for start in ["http://e.org", "file://", "file:", "urn:a"] {
            // Without an authority, a path cannot start with `//`.
            if start == "file:" && path.starts_with("//") {
                continue;
            }
            for end in ["", "?q/../r", "#f/../g"] {
                iris.push(format!("{start}{path}{end}"));
            }
        }
    }
    iris
}

#[test]
fn every_short_form_resolves_to_the_same_iri() {
    let iris = iris();
    // The fragment of a base has no part in resolution.
    let bases = iris.iter().filter(|text| !text.contains('#'));
    let mut short = 0;
    for base in bases {
        let directory = base.split(['?', '#']).next().unwrap();
        let directory = &directory[..=directory.rfind(['/', ':']).unwrap()];
        let base = BaseIri::new(Iri::parse_owned(base.clone()).unwrap());
        // No other IRI has a short form; all of them would take minutes.
        for text in iris.iter().filter(|text| text.starts_with(directory)) {
            if let Some((reference, resolved)) = round_trip(&base, text) {
                let base = base.iri().as_str();
                assert_eq!(&resolved, text, "{reference} against {base}");
                short += 1;
            }
        }
    }
    assert!(short > 10_000, "{short}");
}

#[test]
fn an_iri_with_dot_segments_is_written_in_full() {
    for (base, text) in [
        ("http://e.org/a/../b/c", "http://e.org/a/../b/x"),
        ("http://e.org/a/./c", "http://e.org/a/./x"),
        ("http://e.org/a/%2e%2E/c", "http://e.org/a/%2e%2E/x"),
        ("http://e.org/a/c", "http://e.org/a/b/%2E%2E/x"),
        ("http://e.org/a/c", "http://e.org/a/.%2E"),
        ("urn:a/b", "urn:a/x"),
    ] {
        let base = BaseIri::new(Iri::parse_owned(base.to_owned()).unwrap());
        assert_eq!(base.relativize(text), None);
        let itself = format!("{}#f", base.iri().as_str());
        assert_eq!(base.relativize(&itself), Some("#f"));
    }
}

#[test]
fn dots_that_are_no_dot_segment_stay_short() {
    for (base, text, expected) in [
        ("http://e.org/a/..", "http://e.org/a/x", "x"),
        ("http://e.org/a...b/c", "http://e.org/a...b/x.y", "x.y"),
        ("http://e.org/.../c", "http://e.org/.../...", "..."),
        ("http://e.org/a/c", "http://e.org/a/%2Ed?..", "%2Ed?.."),
        ("http://e.org/a/c?/../d", "http://e.org/a/x", "x"),
    ] {
        let base = BaseIri::new(Iri::parse_owned(base.to_owned()).unwrap());
        assert_eq!(round_trip(&base, text), Some((expected, text.to_owned())));
    }
}
