//! Turtle 1.1 / SPARQL 1.1 `PN_LOCAL` cases, from the grammar and the
//! W3C Turtle test suite (`localName_with_*`, `prefix_reassigned…`).

use iri_namespace::{LocalGrammar, LocalNameError, NameSyntax};

const G: LocalGrammar = LocalGrammar::PnLocal;

#[test]
fn turtle_and_sparql_share_pn_local() {
    for syntax in [NameSyntax::Turtle, NameSyntax::TriG, NameSyntax::Sparql] {
        assert_eq!(syntax.local_grammar(), Some(G));
    }
}

#[test]
fn valid_lexical_forms() {
    for ok in [
        "",
        "a",
        "_a",
        "0a",
        "123",
        ":a",
        "a:b:",
        "a.b",
        "a-b",
        "a\u{B7}b",
        "é",
        "a%20b",
        "a\\~b",
        "\\.a",
        "a\\.",
        "\\-a",
        "a\\%b",
        "a\\#b",
        "\u{10000}",
    ] {
        assert_eq!(G.validate(ok), Ok(()), "{ok:?}");
    }
}

#[test]
fn invalid_lexical_forms() {
    for bad in [
        "a.", ".a", "-a", "a b", "a%2", "a%zz", "a\\x", "a\\", "a<b", "\u{B7}a", "a/b",
    ] {
        assert!(G.validate(bad).is_err(), "{bad:?}");
    }
    assert_eq!(
        G.validate("a\\x"),
        Err(LocalNameError::InvalidEscape { position: 1 })
    );
}

#[test]
fn escaping_iri_suffixes() {
    let cases = [
        ("Person", "Person"),
        ("a/b", "a\\/b"),
        ("a.", "a\\."),
        (".a", "\\.a"),
        ("a.b", "a.b"),
        ("-a", "\\-a"),
        ("a-b", "a-b"),
        ("a%20b", "a%20b"),
        ("100%", "100\\%"),
        ("a%zz", "a\\%zz"),
        ("q?x=1&y", "q\\?x\\=1\\&y"),
        ("a#b", "a\\#b"),
        ("x(1)", "x\\(1\\)"),
        ("~user", "\\~user"),
    ];
    for (suffix, lexical) in cases {
        let escaped = G.escape(suffix).expect(suffix);
        assert_eq!(escaped.as_str(), lexical, "{suffix:?}");
        assert_eq!(escaped.is_escaped(), suffix != lexical);
        assert_eq!(
            G.unescape(lexical).unwrap().as_str(),
            suffix,
            "round trip {lexical:?}"
        );
    }
}

#[test]
fn unrepresentable_suffixes() {
    for suffix in ["a b", "a<b", "a\"b", "\u{B7}a", "a{b}", "a|b", "a^b", "a`b"] {
        assert!(G.escape(suffix).is_err(), "{suffix:?}");
    }
}

#[test]
fn percent_sequences_are_kept_not_decoded() {
    assert_eq!(G.unescape("a%3Ab").unwrap().as_str(), "a%3Ab");
}
