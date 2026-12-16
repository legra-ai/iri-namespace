//! `RDFa` 1.1 CURIEs and safe CURIEs.

use iri_namespace::{ExpansionError, LocalGrammar, NameSyntax};

mod common;
use common::{iri, map};

#[test]
fn curie_reference_is_irelative_ref() {
    let g = LocalGrammar::CurieReference;
    for ok in ["", "name", "a/b?c=d#e", "a%20b", "~x", "(x)"] {
        assert_eq!(g.validate(ok), Ok(()), "{ok:?}");
    }
    for bad in ["//host", "a b", "a<b", "a%zz", "http:x"] {
        assert!(g.validate(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn plain_and_safe_curies() {
    let m = map(&[
        ("foaf", "http://xmlns.com/foaf/0.1/"),
        ("", "http://www.w3.org/1999/xhtml/vocab#"),
    ]);
    let target = iri("http://xmlns.com/foaf/0.1/name");
    assert_eq!(
        m.abbreviate(&target, NameSyntax::Rdfa)
            .render(NameSyntax::Rdfa),
        "foaf:name"
    );
    let safe = NameSyntax::RdfaSafeCurie;
    assert_eq!(m.abbreviate(&target, safe).render(safe), "[foaf:name]");
    assert_eq!(m.expand_prefixed_name("[foaf:name]", safe).unwrap(), target);
    assert_eq!(
        m.expand_prefixed_name("foaf:name", safe),
        Err(ExpansionError::NotSafeCurie)
    );
    assert_eq!(
        m.expand_prefixed_name(":next", NameSyntax::Rdfa)
            .unwrap()
            .as_str(),
        "http://www.w3.org/1999/xhtml/vocab#next"
    );
    let deep = iri("http://xmlns.com/foaf/0.1/a/b");
    assert_eq!(
        m.abbreviate(&deep, NameSyntax::Rdfa)
            .render(NameSyntax::Rdfa),
        "foaf:a/b"
    );
}
