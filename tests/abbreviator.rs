//! An `Abbreviator` answers as `PrefixMap::abbreviate_str` does, whatever it
//! remembers.

use iri_namespace::{
    Abbreviation, Abbreviator, IriForm, IriPlace, NameSyntax, PrefixAdmission, PrefixBinding,
    PrefixCandidate, PrefixMap, RedeclarationPolicy,
};
use proptest::prelude::*;

mod common;
use common::{iri, label};

/// Some extend others, and some are the same but for the end.
const NAMESPACES: [&str; 10] = [
    "http://a.example/",
    "http://a.example/x",
    "http://a.example/x/",
    "http://a.example/x/y#",
    "http://a.example/x/yy/",
    "http://b.example/",
    "http://b.example/v#",
    "http://b.example/w#",
    "urn:c:",
    "urn:c:d:",
];
/// `x.` is no prefix in Turtle, and the empty one is none in RDF/XML.
const LABELS: [&str; 8] = ["", "a", "b", "c", "d", "e", "xmlf", "x."];
/// Plain names, names with escapes, no name, and a longer namespace.
const SUFFIXES: [&str; 16] = [
    "", "T", "name-1", "-a", "1", "a/b", "y/z", "a.b", "a.", ".a", "é", "%41b", "a%20", "(x)",
    "a:b", "x/y#T",
];
const PLACES: [IriPlace; 5] = [
    IriPlace::Subject,
    IriPlace::Predicate,
    IriPlace::Object,
    IriPlace::Datatype,
    IriPlace::Graph,
];

#[derive(Clone, Debug)]
enum Step {
    Declare { label: usize, namespace: usize },
    Abbreviate { iri: String, place: usize },
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    let declare = (0..LABELS.len(), 0..NAMESPACES.len())
        .prop_map(|(label, namespace)| Step::Declare { label, namespace });
    let abbreviate = (0..NAMESPACES.len(), 0..SUFFIXES.len(), 0..PLACES.len()).prop_map(
        |(namespace, suffix, place)| Step::Abbreviate {
            iri: format!("{}{}", NAMESPACES[namespace], SUFFIXES[suffix]),
            place,
        },
    );
    prop::collection::vec(prop_oneof![1 => declare, 8 => abbreviate], 1..150)
}

fn binding(prefix: &str, namespace: &str) -> PrefixBinding {
    PrefixBinding::new(label(prefix), iri(namespace))
}

fn agrees(form: &IriForm<'_>, expected: &Abbreviation<'_>) -> bool {
    match (form, expected) {
        (IriForm::Prefixed(name), Abbreviation::Prefixed { prefix, local }) => {
            name.prefix() == prefix.as_str()
                && name.head() == format!("{}:", prefix.as_str())
                && name.local() == local
        }
        (IriForm::Relative(form), Abbreviation::Relative(expected)) => form == expected,
        (IriForm::Full(form), Abbreviation::Full { reason, .. }) => form == reason,
        _ => false,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn it_answers_as_the_map_does(steps in steps(), replace: bool, with_base: bool) {
        let policy = if replace { RedeclarationPolicy::Replace } else { RedeclarationPolicy::Reject };
        for syntax in NameSyntax::ALL {
            let mut map = PrefixMap::new(policy);
            map.set_base(with_base.then(|| iri("http://a.example/x/")));
            let mut names = Abbreviator::new(map.clone(), syntax);
            for step in &steps {
                match step {
                    Step::Declare { label, namespace } => {
                        let binding = binding(LABELS[*label], NAMESPACES[*namespace]);
                        prop_assert_eq!(
                            names.declare_binding(binding.clone()),
                            map.declare_binding(binding)
                        );
                    }
                    Step::Abbreviate { iri, place } => {
                        let expected = map.abbreviate_str(iri, syntax);
                        let form = names.abbreviate(iri, PLACES[*place]);
                        prop_assert!(
                            agrees(&form, &expected),
                            "{syntax:?} {iri}: {form:?} for {expected:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_appended_name_is_the_rendered_one(steps in steps()) {
        let mut names = Abbreviator::new(
            PrefixMap::new(RedeclarationPolicy::Replace),
            NameSyntax::Turtle,
        );
        for step in &steps {
            match step {
                Step::Declare { label, namespace } => {
                    let binding = binding(LABELS[*label], NAMESPACES[*namespace]);
                    names.declare_binding(binding).unwrap();
                }
                Step::Abbreviate { iri, place } => {
                    let expected = names.prefixes().abbreviate_str(iri, NameSyntax::Turtle);
                    let expected = expected
                        .is_prefixed()
                        .then(|| expected.render(NameSyntax::Turtle));
                    let mut text = b"before ".to_vec();
                    let appended = names.append_name(iri, PLACES[*place], &mut text);
                    prop_assert_eq!(appended, expected.is_some());
                    let expected = format!("before {}", expected.unwrap_or_default());
                    prop_assert_eq!(String::from_utf8(text).unwrap(), expected);
                }
            }
        }
    }
}

/// Admits the prefixes in `admitted`, and notes what it is asked.
#[derive(Default)]
struct Noting {
    admitted: Vec<&'static str>,
    keeps_full: bool,
    asked: Vec<String>,
}

impl PrefixAdmission for Noting {
    fn admits(&mut self, candidate: PrefixCandidate<'_>) -> bool {
        assert_eq!(
            [candidate.namespace(), candidate.suffix()].concat(),
            candidate.iri()
        );
        self.asked
            .push(format!("{}:{}", candidate.prefix(), candidate.suffix()));
        self.admitted.contains(&candidate.prefix())
    }

    fn stays_full(&mut self, iri: &str) -> bool {
        self.asked.push(iri.to_owned());
        self.keeps_full
    }
}

impl Noting {
    fn ask(&mut self, names: &mut Abbreviator, iri: &str) -> String {
        let text = match names.abbreviate_if(iri, IriPlace::Subject, self) {
            IriForm::Prefixed(name) => name.to_string(),
            IriForm::NotAdmitted => "not admitted".to_owned(),
            form => format!("{form:?}"),
        };
        format!("{text} {:?}", std::mem::take(&mut self.asked))
    }
}

fn turtle(bindings: &[(&str, &str)]) -> Abbreviator {
    Abbreviator::new(common::map(bindings), NameSyntax::Turtle)
}

#[test]
fn a_prefix_is_admitted_once() {
    let mut names = turtle(&[("a", "urn:a:"), ("b", "urn:b:")]);
    let mut noting = Noting {
        admitted: vec!["a"],
        ..Noting::default()
    };
    assert_eq!(noting.ask(&mut names, "urn:a:x"), r#"a:x ["a:x"]"#);
    assert_eq!(noting.ask(&mut names, "urn:a:y"), "a:y []");
    // A name with an escape is asked about each time.
    assert_eq!(noting.ask(&mut names, "urn:a:y/z"), r#"a:y\/z ["a:y/z"]"#);
    assert_eq!(noting.ask(&mut names, "urn:a:y/z"), r#"a:y\/z ["a:y/z"]"#);
    // So is a prefix that was refused.
    for _ in 0..2 {
        assert_eq!(noting.ask(&mut names, "urn:b:x"), r#"not admitted ["b:x"]"#);
    }
    noting.admitted = vec!["b"];
    assert_eq!(noting.ask(&mut names, "urn:b:x"), r#"b:x ["b:x"]"#);
    names.forget();
    assert_eq!(noting.ask(&mut names, "urn:a:x"), r#"not admitted ["a:x"]"#);
}

#[test]
fn a_full_iri_is_asked_about_until_it_stays() {
    let mut names = turtle(&[("a", "urn:a:")]);
    let mut noting = Noting::default();
    let full = "Full(NoMatchingNamespace)";
    for _ in 0..2 {
        assert_eq!(
            noting.ask(&mut names, "urn:b"),
            format!(r#"{full} ["urn:b"]"#)
        );
    }
    noting.keeps_full = true;
    assert_eq!(
        noting.ask(&mut names, "urn:b"),
        format!(r#"{full} ["urn:b"]"#)
    );
    assert_eq!(noting.ask(&mut names, "urn:b"), format!("{full} []"));
    noting.admitted = vec!["u"];
    names.declare_binding(binding("u", "urn:")).unwrap();
    assert_eq!(noting.ask(&mut names, "urn:b"), r#"u:b ["u:b"]"#);
}

/// `TriG` has the names of Turtle, so one abbreviator serves both.
#[test]
fn turtle_and_trig_have_the_same_names() {
    let mut turtle = turtle(&[
        ("a", NAMESPACES[0]),
        ("x.", NAMESPACES[2]),
        ("", NAMESPACES[8]),
    ]);
    let mut trig = Abbreviator::new(turtle.prefixes().clone(), NameSyntax::TriG);
    for namespace in NAMESPACES {
        for suffix in SUFFIXES {
            let iri = format!("{namespace}{suffix}");
            assert_eq!(
                turtle.abbreviate(&iri, IriPlace::Object),
                trig.abbreviate(&iri, IriPlace::Object)
            );
        }
    }
}
