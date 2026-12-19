//! OWL 2 Functional, Manchester, OWL/XML and OWL/JSON `abbreviatedIRI`: SPARQL 1.0
//! `PNAME_LN` (no `:`/`%`/escapes in the local part, never empty).

use iri_namespace::{
    CandidateSelection, Declaration, ExpansionError, LocalGrammar, NameSyntax, PrefixLabel,
    PrefixMap, PrefixMapError, RedeclarationPolicy, StandardPrefix,
};

mod common;
use common::{iri, map};

const G: LocalGrammar = LocalGrammar::PnLocalSparql10;

#[test]
fn owl_syntaxes_use_sparql10_pn_local() {
    for syntax in [
        NameSyntax::OwlFunctional,
        NameSyntax::OwlManchester,
        NameSyntax::OwlXml,
        NameSyntax::OwlJson,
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

#[test]
fn owl_json_names_behave_as_in_functional_syntax() {
    let syntax = NameSyntax::OwlJson;
    assert!(NameSyntax::ALL.contains(&syntax));
    assert!(!syntax.allows_relative_iris());
    assert_eq!(
        syntax.candidate_selection(),
        CandidateSelection::LongestNamespace
    );
    assert!(syntax.accepts_prefix(&PrefixLabel::try_new("").unwrap()));
    assert!(syntax.accepts_prefix(&PrefixLabel::try_new("a.b").unwrap()));

    let m = map(&[
        ("", "http://example.org/"),
        ("long", "http://example.org/default#"),
    ]);
    for (text, written) in [
        ("http://example.org/default#Thing", "long:Thing"),
        ("http://example.org/Person", ":Person"),
        ("http://example.org/a/b", "<http://example.org/a/b>"),
        ("http://example.org/", "<http://example.org/>"),
        ("urn:other", "<urn:other>"),
    ] {
        let target = iri(text);
        assert_eq!(m.abbreviate(&target, syntax).render(syntax), written);
        if !written.starts_with('<') {
            assert_eq!(m.expand_prefixed_name(written, syntax), Ok(target));
        }
    }
    assert!(matches!(
        m.expand_prefixed_name("http:x", syntax),
        Err(ExpansionError::UnknownPrefix { .. })
    ));
    assert!(matches!(
        m.expand_prefixed_name(":", syntax),
        Err(ExpansionError::InvalidLocalName(_))
    ));
}

#[test]
fn standard_prefixes_are_bound_and_fixed() {
    let syntax = NameSyntax::OwlJson;
    let mut m = PrefixMap::with_standard_prefixes(syntax, RedeclarationPolicy::Reject);
    let label = || PrefixLabel::try_new("owl".to_owned()).unwrap();
    assert_eq!(m.len(), 4);
    assert_eq!(
        m.expand_prefixed_name("xsd:integer", syntax),
        Ok(iri("http://www.w3.org/2001/XMLSchema#integer"))
    );
    assert_eq!(
        m.declare(label(), iri("http://www.w3.org/2002/07/owl#")),
        Ok(Declaration::Unchanged)
    );
    assert!(matches!(
        m.declare(label(), iri("http://example.org/")),
        Err(PrefixMapError::DuplicatePrefix { .. })
    ));
    assert!(StandardPrefix::of(NameSyntax::Turtle).is_empty());
}
