//! Reading, writing and changing `.namespaces` texts.

use iri_rfc3987::Iri;
use proptest::prelude::*;

use super::{NamespacesEditError, NamespacesErrorKind, NamespacesTable};
use crate::PrefixLabel;

fn table(text: &str) -> NamespacesTable {
    text.parse().expect("well-formed table")
}

fn insert(table: &mut NamespacesTable, label: &str) -> Result<(), NamespacesEditError> {
    let label = PrefixLabel::try_new(label.to_owned()).unwrap();
    table.insert(label, Iri::<String>::known("http://new.example/"))
}

#[test]
fn unchanged_tables_are_written_byte_for_byte() {
    for text in [
        "",
        "\n",
        "a http://a/",
        "a http://a/\n",
        "a \t http://a/ \t\r\n\r\n   \n# c é\n#\n!x/** \n!\ty\nb http://b#\n\n\n",
        "  indented http://a/\n",
        "@context  http://c/v1 \t my contexts/v1.jsonld \r\na http://a/",
    ] {
        assert_eq!(table(text).to_string(), text);
    }
}

#[test]
fn lines_are_understood() {
    let table = table("# c d\nb\thttp://b#  \r\n!v/**/x y\n\n a http://a/");
    let bindings: Vec<_> = table
        .bindings()
        .map(|b| (b.label().as_str(), b.namespace().as_str()))
        .collect();
    assert_eq!(bindings, [("b", "http://b#"), ("a", "http://a/")]);
    assert!(table.exclusions().eq(["v/**/x y"]));
}

#[test]
fn a_context_has_a_local_copy() {
    let text = "a http://a/\n@context http://c/v1 contexts/v 1.jsonld\t\n \
                @context\turn:c\t../c.json\n@context  http://c/v1  contexts/v 1.jsonld";
    let mut table = table(text);
    let contexts: Vec<_> = table
        .contexts()
        .map(|it| (it.iri().as_str(), it.file()))
        .collect();
    let v1 = ("http://c/v1", "contexts/v 1.jsonld");
    assert_eq!(contexts, [v1, ("urn:c", "../c.json"), v1]);
    assert_eq!(table.bindings().count(), 1);
    // A change of the prefixes leaves them alone.
    assert!(table.remove("a"));
    insert(&mut table, "n").unwrap();
    assert_eq!(table.contexts().count(), 3);
}

#[test]
fn one_context_in_two_files_names_both_lines() {
    let error = "@context http://c/ a.jsonld\n\n@context http://c/ b.jsonld\n"
        .parse::<NamespacesTable>()
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "line 3: the context <http://c/> is in \"b.jsonld\" here but in \"a.jsonld\" on line 1"
    );
}

#[test]
fn malformed_lines_are_reported_with_their_number() {
    let kind = |line: &str| {
        let error = format!("# one\n\n{line}\nok http://ok/")
            .parse::<NamespacesTable>()
            .unwrap_err();
        assert_eq!(error.line().get(), 3, "{line}");
        error.kind().clone()
    };
    assert_eq!(kind("shop"), NamespacesErrorKind::MissingNamespace);
    assert_eq!(kind("!  "), NamespacesErrorKind::EmptyExclusion);
    assert_eq!(kind("@context "), NamespacesErrorKind::MissingContext);
    for line in ["@context http://c/", "@context http://c/  "] {
        assert_eq!(kind(line), NamespacesErrorKind::MissingContextFile);
    }
    assert!(matches!(
        kind("@context c.jsonld http://c/"),
        NamespacesErrorKind::InvalidContext { text, .. } if text == "c.jsonld"
    ));
    let trailing = NamespacesErrorKind::TrailingText { text: "#".into() };
    assert_eq!(kind("a http://a/ # note"), trailing);
    for prefix in ["a:", ":", "1a", "_a", "a.", "<a>", "@contexts", "@base"] {
        let expected = NamespacesErrorKind::InvalidPrefix {
            text: prefix.into(),
        };
        assert_eq!(kind(&format!("{prefix} http://a/")), expected);
    }
    // A comment starts at the start of the line.
    assert!(matches!(
        kind("  # note"),
        NamespacesErrorKind::InvalidPrefix { .. }
    ));
    for namespace in ["<http://a/>", "a/b#"] {
        assert!(matches!(
            kind(&format!("a {namespace}")),
            NamespacesErrorKind::InvalidNamespace { .. }
        ));
    }
    let mark = "\u{FEFF}a http://a/"
        .parse::<NamespacesTable>()
        .unwrap_err();
    assert_eq!(mark.kind(), &NamespacesErrorKind::ByteOrderMark);
    assert_eq!(mark.line().get(), 1);
}

#[test]
fn one_prefix_for_two_namespaces_names_both_lines() {
    let error = "a http://a/\n# c\nb http://b/\na http://c/\n"
        .parse::<NamespacesTable>()
        .unwrap_err();
    assert_eq!(error.line().get(), 4);
    assert!(matches!(
        error.kind(),
        NamespacesErrorKind::ConflictingPrefix { first_line, .. } if first_line.get() == 1
    ));
    assert_eq!(
        error.to_string(),
        "line 4: prefix 'a:' is <http://c/> here but <http://a/> on line 1"
    );
    // Repeating a line, or giving a namespace a second prefix, is no conflict.
    let text = "a http://a/\na  http://a/\nb http://a/\n";
    assert_eq!(table(text).to_string(), text);
}

#[test]
fn a_carriage_return_inside_a_line_is_malformed() {
    let error = "a http://a/\rb http://b/\n"
        .parse::<NamespacesTable>()
        .unwrap_err();
    assert!(matches!(
        error.kind(),
        NamespacesErrorKind::InvalidNamespace { .. }
    ));
}

#[test]
fn changes_touch_only_their_own_line() {
    let mut table = table("# c\r\na   http://a/\r\nb http://b/");
    insert(&mut table, "n").unwrap();
    assert_eq!(
        table.to_string(),
        "# c\r\na   http://a/\r\nb http://b/\r\nn http://new.example/\r\n"
    );
    assert!(table.remove("a"));
    assert!(!table.remove("a"));
    assert_eq!(
        table.to_string(),
        "# c\r\nb http://b/\r\nn http://new.example/\r\n"
    );
    assert!(matches!(
        insert(&mut table, "b"),
        Err(NamespacesEditError::DuplicatePrefix { line, .. }) if line.get() == 2
    ));
    for label in ["", "_a"] {
        assert!(matches!(
            insert(&mut table, label),
            Err(NamespacesEditError::UnwritablePrefix { .. })
        ));
    }
}

#[test]
fn an_empty_table_can_be_filled() {
    let mut table = NamespacesTable::default();
    insert(&mut table, "n").unwrap();
    assert_eq!(table.to_string(), "n http://new.example/\n");
}

proptest! {
    #[test]
    fn whatever_is_read_is_written_back(
        lines in proptest::collection::vec(
            (
                prop_oneof![
                    "#[ -~é]{0,12}",
                    "![a-z*/]{1,9}[ \t]{0,2}",
                    "[ \t]{0,3}",
                    "[ \t]{0,2}p-[a-z0-9-]{0,5}[ \t]{1,3}http://[a-z]{1,5}/[a-z]{0,4}#?[ \t]{0,2}",
                ],
                prop_oneof![Just("\n"), Just("\r\n")],
            ),
            0..12,
        ),
        tail in prop_oneof![Just(""), Just("# end"), Just("z http://z/")],
    ) {
        let mut text = String::new();
        for (at, (line, end)) in lines.iter().enumerate() {
            // The number keeps the prefixes of different lines apart.
            text.push_str(&line.replacen('p', &format!("p{at}"), 1));
            text.push_str(end);
        }
        text.push_str(tail);
        prop_assert_eq!(text.parse::<NamespacesTable>().unwrap().to_string(), text);
    }

    #[test]
    fn any_text_is_read_back_exactly_or_refused(text in any::<String>()) {
        if let Ok(table) = text.parse::<NamespacesTable>() {
            prop_assert_eq!(table.to_string(), text);
        }
    }
}
