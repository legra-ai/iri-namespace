//! OWL 2 Functional, Manchester and OWL/XML `abbreviatedIRI`: SPARQL 1.0
//! `PNAME_LN` (no `:`/`%`/escapes in the local part, never empty).

use iri_namespace::{LocalGrammar, NameSyntax};

mod common;
use common::{iri, map};

const G: LocalGrammar = LocalGrammar::PnLocalSparql10;

#[test]
fn owl_syntaxes_use_sparql10_pn_local() {
    for syntax in [
        NameSyntax::OwlFunctional,
        NameSyntax::OwlManchester,
        NameSyntax::OwlXml,
    ] {
        assert_eq!(syntax.local_grammar(), Some(G));
    }
}

#[test]
fn sparql10_grammar() {
    for ok in ["Person", "_a", "1st", "a.b", "a-b", "hasPart\u{B7}x", "é"] {
        assert_eq!(G.validate(ok), Ok(()), "{ok:?}");
    }
    for bad in ["", "a.", "-a", "a:b", "a%20", "a\\.b", "a/b", "a#b", ".a"] {
        assert!(G.validate(bad).is_err(), "{bad:?}");
    }
    assert!(G.escape("a/b").is_err(), "no escapes in SPARQL 1.0");
}

#[test]
fn manchester_and_functional_fall_back_to_full_iri() {
    let m = map(&[
        ("ex", "http://example.org/"),
        ("", "http://example.org/default#"),
    ]);
    let a_iri = iri("http://example.org/Person");
    let a = m.abbreviate(&a_iri, NameSyntax::OwlManchester);
    assert_eq!(a.render(NameSyntax::OwlManchester), "ex:Person");
    let d_iri = iri("http://example.org/default#Thing");
    let d = m.abbreviate(&d_iri, NameSyntax::OwlFunctional);
    assert_eq!(d.render(NameSyntax::OwlFunctional), ":Thing");
    let full_iri = iri("http://example.org/a/b");
    let full = m.abbreviate(&full_iri, NameSyntax::OwlFunctional);
    assert_eq!(
        full.render(NameSyntax::OwlFunctional),
        "<http://example.org/a/b>"
    );
    let ns_iri = iri("http://example.org/");
    let ns = m.abbreviate(&ns_iri, NameSyntax::OwlManchester);
    assert_eq!(
        ns.render(NameSyntax::OwlManchester),
        "<http://example.org/>"
    );
    let xml_iri = iri("http://example.org/a/b");
    let xml = m.abbreviate(&xml_iri, NameSyntax::OwlXml);
    assert_eq!(xml.render(NameSyntax::OwlXml), "http://example.org/a/b");
}
